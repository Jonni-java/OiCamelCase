//! SQL 语句内的列名冲突检查，以及区分脚本正则与除法所需的词法上下文。

use std::collections::HashMap;

/// SQL 允许同一列重复出现。只阻止同一语句中不同来源被合并，不影响其他语句。
#[derive(Default)]
pub(super) struct SqlGuard<'a> {
    names: HashMap<String, SqlOrigins<'a>>,
    write: WriteClause,
}

/// SQLite 在写入目标位置接受单引号列名，VALUES 和赋值右侧的同样写法则是字符串。
#[derive(Default, PartialEq, Eq)]
enum WriteClause {
    #[default]
    Other,
    Into,
    Columns,
    Set,
    SetColumns,
}

/// 未限定列可能来自任一表。两个显式且不同的表别名则可以拥有同名字段。
#[derive(Default)]
struct SqlOrigins<'a> {
    plain: Option<&'a str>,
    qualified: HashMap<String, &'a str>,
    alias: Option<&'a str>,
}

impl<'a> SqlGuard<'a> {
    /// 根据有效词法单元跟踪写入目标。分号结束当前语句，后续名称独立检查。
    pub(super) fn record(&mut self, context: &mut Context<'a>, token: &'a str) {
        const END_WRITE: &[&str] = &[
            "values",
            "select",
            "where",
            "from",
            "returning",
            "order",
            "limit",
        ];
        if token == ";" {
            self.names.clear();
            self.write = WriteClause::Other;
        } else if context.brackets.is_empty() {
            if token.eq_ignore_ascii_case("into") {
                self.write = WriteClause::Into;
            } else if token.eq_ignore_ascii_case("set") {
                self.write = WriteClause::Set;
            } else if token == "(" && self.write == WriteClause::Into {
                self.write = WriteClause::Columns;
            } else if token == "(" && self.set_target(context) {
                self.write = WriteClause::SetColumns;
            } else if self.write != WriteClause::Other
                && END_WRITE
                    .iter()
                    .any(|word| token.eq_ignore_ascii_case(word))
            {
                self.write = WriteClause::Other;
            }
        } else if token == ")" && context.brackets.len() == 1 {
            match self.write {
                WriteClause::Columns => self.write = WriteClause::Other,
                WriteClause::SetColumns => self.write = WriteClause::Set,
                _ => {}
            }
        }
        context.record(token);
    }

    /// SET 只在外层赋值项起始处接受列名，函数参数中的逗号不能开启下一项。
    fn set_target(&self, context: &Context<'_>) -> bool {
        self.write == WriteClause::Set
            && context.brackets.is_empty()
            && (context.last.eq_ignore_ascii_case("set") || context.last == ",")
    }

    /// 只把列清单、SET 左侧或 AS 后的单引号内容登记为固定名称，不改动引号内文本。
    pub(super) fn single_quoted_name(&self, context: &Context<'_>) -> bool {
        context.last.eq_ignore_ascii_case("as")
            || matches!(self.write, WriteClause::Columns | WriteClause::SetColumns)
            || self.set_target(context)
    }

    /// 按最终拼写登记选中和未选中的列，保守地按不区分 ASCII 大小写比较。
    /// 别名也参与检查，避免 ORDER BY 在转换后引用了另一个结果列。
    pub(super) fn column(
        &mut self,
        context: &Context<'_>,
        source: &'a str,
        target: &str,
    ) -> Result<(), &'static str> {
        let key = target.to_ascii_lowercase();
        let origins = self.names.entry(key).or_default();
        if context.last.eq_ignore_ascii_case("as") {
            if let Some(alias) = origins.alias.replace(source)
                && !alias.eq_ignore_ascii_case(source)
            {
                return Err("different SQL names would collide");
            }
            // SELECT user_id AS userId 的别名本来就是目标拼写，保留来源列的登记，
            // 让随后重复引用 user_id 仍可转换，同时继续检查其他列及别名。
            if source == target
                && origins
                    .plain
                    .iter()
                    .chain(origins.qualified.values())
                    .any(|old| old.eq_ignore_ascii_case(context.previous))
            {
                return Ok(());
            }
        }
        let conflict = if let Some(existing) = origins.plain {
            !existing.eq_ignore_ascii_case(source)
        } else if context.last == "." {
            let qualifier = context
                .previous
                .trim_matches(['"', '`', '[', ']'])
                .to_ascii_lowercase();
            let existing = origins.qualified.entry(qualifier).or_insert(source);
            !existing.eq_ignore_ascii_case(source)
        } else {
            origins.plain = Some(source);
            origins
                .qualified
                .values()
                .any(|old| !old.eq_ignore_ascii_case(source))
        };
        if conflict {
            return Err("different SQL names would collide");
        }
        Ok(())
    }
}

/// 只记录有效词法单元。括号栈用于区分条件语句之后的正则和表达式之后的除法。
#[derive(Default)]
pub(super) struct Context<'a> {
    previous: &'a str,
    last: &'a str,
    brackets: Vec<&'a str>,
    after_condition: bool,
}

impl<'a> Context<'a> {
    /// 参数、调用名和表限定符可以转换，但不应和列名争用同一个名称。
    pub(super) fn is_column(&self, following: &str) -> bool {
        !matches!(self.last, ":" | "@" | "$" | "::")
            && !following.starts_with(['(', '.'])
            && !["from", "join", "into", "update", "table", "references"]
                .iter()
                .any(|word| self.last.eq_ignore_ascii_case(word))
    }

    /// 按扫描顺序接收非空白、非注释的完整词法单元。
    pub(super) fn record(&mut self, token: &'a str) {
        self.after_condition = false;
        match token {
            "(" if self.previous != "."
                && matches!(
                    self.last,
                    "if" | "while" | "for" | "with" | "catch" | "switch"
                ) =>
            {
                self.brackets.push("condition")
            }
            "(" | "{" | "[" => self.brackets.push(token),
            ")" | "}" | "]" => {
                self.after_condition = self.brackets.pop() == Some("condition");
            }
            _ => {}
        }
        self.previous = self.last;
        self.last = token;
    }

    /// 斜杠可以出现在值之后，或引入一个正则。块结尾和对象结尾无法区分时不猜测。
    pub(super) fn starts_regex(&self) -> Result<bool, &'static str> {
        match self.last {
            "}" => Err("ambiguous script slash"),
            ")" => Ok(self.after_condition),
            "]" | "++" | "--" => Ok(false),
            "return" | "throw" | "case" | "yield" | "await" | "typeof" | "void" | "in" | "of"
            | "else" | "do" | "instanceof" | "delete"
                if self.previous != "." =>
            {
                Ok(true)
            }
            token => Ok(!token.as_bytes().first().is_some_and(|&b| {
                super::word_byte(b)
                    || matches!(b, b'\'' | b'"' | b'`')
                    || (b == b'/' && token.len() > 1)
            })),
        }
    }
}
