//! 批量转换只处理选区内的完整词。扫描从文档开头开始，以识别在选区之前
//! 打开的字符串和注释。这里不做符号解析，也不修改其他文件中的引用。

use std::collections::HashMap;
use std::ops::Range;

use crate::core::{Converter, Style};

mod code;
mod keywords;
use keywords::reserved;

/// 不同语言的字符串、注释和标识符边界。未知语法不套用其他语言的规则。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    Json,
    Sql,
    Sqlite,
    Postgres,
    Java,
    Kotlin,
    Scala,
    Script,
    Rust,
    Python,
    Text,
}

impl Language {
    /// 将 OpenIDEA 语言 ID 映射到可识别的批量语法，未支持的语言返回 None。
    pub(crate) fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "json" | "jsonc" => Self::Json,
            "sql" | "mysql" => Self::Sql,
            "sqlite" => Self::Sqlite,
            "postgresql" => Self::Postgres,
            "java" => Self::Java,
            "kotlin" => Self::Kotlin,
            "scala" => Self::Scala,
            "javascript" | "typescript" | "js" | "ts" => Self::Script,
            "rust" | "rs" => Self::Rust,
            "python" | "py" => Self::Python,
            "text" | "plaintext" | "txt" => Self::Text,
            _ => return None,
        })
    }

    /// 方言共享保留字和参数规则，字符串边界单独处理。
    fn is_sql(self) -> bool {
        matches!(self, Self::Sql | Self::Sqlite | Self::Postgres)
    }

    /// JVM 语言共用三引号识别，注释嵌套规则各自判断。
    fn is_jvm(self) -> bool {
        matches!(self, Self::Java | Self::Kotlin | Self::Scala)
    }

    /// 代码标识符不能插入点号、空格或减号。这些样式仍可用于 JSON 键和纯文本。
    pub(crate) fn supports(self, style: Style) -> bool {
        matches!(self, Self::Json | Self::Text)
            || matches!(
                style,
                Style::Camel | Style::Pascal | Style::Snake | Style::ScreamingSnake
            )
    }
}

/// 原始文档中的 UTF-8 字节范围和替换文本，按范围升序返回。
pub(crate) type Replacement = (Range<usize>, String);

/// 在已排序、互不重叠的选区中收集变更。遇到 JSON 键冲突等不安全情况，
/// 返回原因并整次取消，避免只写入一部分结果。
pub(crate) fn replacements(
    text: &str,
    selections: &[Range<usize>],
    language: Language,
    target: Style,
    converter: &Converter<'_>,
    include_hyphen: bool,
) -> Result<Vec<Replacement>, &'static str> {
    if !language.supports(target) {
        return Err("the chosen style is not a valid identifier in this language");
    }
    let mut selected = selections.iter().peekable();
    let mut contains = |span: &Range<usize>| {
        while selected.peek().is_some_and(|s| s.end <= span.start) {
            selected.next();
        }
        selected
            .peek()
            .is_some_and(|s| s.start <= span.start && span.end <= s.end)
    };
    if language == Language::Json {
        let mut edits = Vec::new();
        check_json_strings(text, |span, key, is_key| {
            if !is_key || !contains(&span) || key.contains('\\') {
                return Ok(None);
            }
            let proposed = converter
                .to_style(key, target)
                .map(|v| v.0)
                .filter(|new| new != key);
            if let Some(new) = &proposed {
                edits.push((span, new.clone()));
            }
            Ok(proposed)
        })?;
        return Ok(edits);
    }
    let mut sql = language.is_sql().then(code::SqlGuard::default);
    // 只有 SQL 要核对同一语句中选区外的列。其他源码不从未选中的引用推断改名意图。
    let selected_end = selections.last().map_or(0, |s| s.end);
    let end = if sql.is_some() {
        text.len()
    } else {
        selected_end
    };
    let mut edits = Vec::new();
    let mut pos = 0;
    let mut context = code::Context::default();
    let bytes = text.as_bytes();
    while pos < end {
        if let Some(sql) = &mut sql
            && matches!(bytes.get(pos..pos + 2), Some(b"#{" | b"${"))
        {
            // 先识别占位符，否则通用 SQL 会把 # 后的赋值项当成行注释。
            let next = sql_parameter_end(text, pos, |span| {
                if contains(&span)
                    && let Some((new, _)) = converter.to_style(&text[span.clone()], target)
                    && new != text[span.clone()]
                {
                    edits.push((span, new));
                }
            })?;
            sql.record(&mut context, &text[pos..next]);
            pos = next;
            continue;
        }
        if let Some(next) = skip_comment(bytes, pos, language)? {
            pos = next;
            continue;
        }
        if let Some(next) = skip_literal(text, pos, language, &context)? {
            let token = &text[pos..next];
            if let Some(sql) = &mut sql {
                if matches!(token.as_bytes()[0], b'"' | b'`' | b'[')
                    || (token.starts_with('\'')
                        && language != Language::Postgres
                        && sql.single_quoted_name(&context))
                {
                    let name = &token[1..token.len() - 1];
                    sql.column(&context, name, name)?;
                }
                sql.record(&mut context, token);
            } else if language == Language::Script {
                context.record(token);
            }
            pos = next;
            continue;
        }
        if !word_byte(bytes[pos]) || (sql.is_some() && bytes[pos] == b'$') {
            let next = punctuation_end(bytes, pos, language);
            if !bytes[pos].is_ascii_whitespace() {
                let token = &text[pos..next];
                if let Some(sql) = &mut sql {
                    if token == ";" && pos >= selected_end {
                        break;
                    }
                    sql.record(&mut context, token);
                } else if language == Language::Script {
                    context.record(token);
                }
            }
            pos = next;
            continue;
        }
        let start = pos;
        pos = word_end(bytes, pos, language == Language::Text && include_hyphen);
        let span = start..pos;
        let name = &text[span.clone()];
        let eligible = name.is_ascii() && !reserved(name, language);
        let proposed = (eligible && contains(&span))
            .then(|| converter.to_style(name, target))
            .flatten()
            .map(|v| v.0)
            .filter(|new| new != name && !reserved(new, language));
        if let Some(sql) = &mut sql {
            if eligible && context.is_column(next_token(text, pos, language)?) {
                sql.column(&context, name, proposed.as_deref().unwrap_or(name))?;
            }
            sql.record(&mut context, name);
        } else if language == Language::Script {
            context.record(name);
        }
        if let Some(new) = proposed {
            edits.push((span, new));
        }
    }
    Ok(edits)
}

/// 扫描 MyBatis 占位符，把参数路径中的名称交给回调，返回右花括号后的字节位置。
/// 引号内的键和逗号后的 jdbcType 等选项保持原样。边界不完整时取消整次操作。
fn sql_parameter_end(
    text: &str,
    start: usize,
    mut visit: impl FnMut(Range<usize>),
) -> Result<usize, &'static str> {
    let bytes = text.as_bytes();
    let mut pos = start + 2;
    let mut options = false;
    while pos < bytes.len() {
        match bytes[pos] {
            b'}' => return Ok(pos + 1),
            b'{' => break,
            b'\'' | b'"' => {
                pos = quoted_end(bytes, pos, bytes[pos], false).ok_or("unterminated literal")?;
            }
            b',' => {
                options = true;
                pos += 1;
            }
            byte if word_byte(byte) => {
                let next = word_end(bytes, pos, false);
                if !options && !byte.is_ascii_digit() {
                    visit(pos..next);
                }
                pos = next;
            }
            _ => pos += 1,
        }
    }
    Err("unterminated SQL parameter")
}

/// 将直达、预览和循环产生的局部编辑合成为完整键名。多个光标可以落在同一个键内。
/// 仍按原文的字节范围推进，避免前一个替换改变后面待检查的位置。
pub(crate) fn validate_json_edits(
    text: &str,
    mut changes: &[Replacement],
) -> Result<(), &'static str> {
    check_json_strings(text, |span, value, is_key| {
        let count = changes.partition_point(|(r, _)| r.start < span.end);
        if count == 0 {
            return Ok(None);
        }
        let (current, remaining) = changes.split_at(count);
        changes = remaining;
        // 任何未被字符串消费的编辑都可能落在数字、布尔值或 null 内，不允许部分提交。
        if current[0].0.start < span.start || current[count - 1].0.end > span.end {
            return Err("edit outside a JSON string");
        }
        if !is_key {
            check_json_escapes(text.as_bytes(), span, current)?;
            return Ok(None);
        }
        if value.contains('\\') {
            return Err("cannot edit escaped JSON keys");
        }
        let mut name = String::with_capacity(value.len());
        let mut offset = span.start;
        for (range, new) in current {
            name.push_str(&text[offset..range.start]);
            name.push_str(new);
            offset = range.end;
        }
        name.push_str(&text[offset..span.end]);
        Ok(Some(name))
    })?;
    if !changes.is_empty() {
        return Err("edit outside a JSON string");
    }
    Ok(())
}

/// 只保护转义占用的原始字节，紧邻转义之后显式选中的正常单词仍可编辑。
fn check_json_escapes(
    bytes: &[u8],
    span: Range<usize>,
    mut changes: &[Replacement],
) -> Result<(), &'static str> {
    let mut pos = span.start;
    while pos < span.end && !changes.is_empty() {
        if bytes[pos] != b'\\' {
            pos += 1;
            continue;
        }
        let end = pos
            + if bytes.get(pos + 1) == Some(&b'u') {
                6
            } else {
                2
            };
        changes = &changes[changes.partition_point(|(range, _)| range.end <= pos)..];
        if changes.first().is_some_and(|(range, _)| range.start < end) {
            return Err("cannot edit a JSON escape");
        }
        pos = end;
    }
    Ok(())
}

/// 回调按顺序检查每个字符串，并仅为变更的键返回新名称。旧数据中与本次编辑
/// 无关的重名不影响其他字段，数组中不同对象可以正常共用相同的字段名。
fn check_json_strings(
    text: &str,
    mut propose: impl FnMut(Range<usize>, &str, bool) -> Result<Option<String>, &'static str>,
) -> Result<(), &'static str> {
    let bytes = text.as_bytes();
    let mut objects = vec![HashMap::new()];
    let mut pos = 0;
    while pos < bytes.len() {
        match bytes[pos] {
            b'{' => objects.push(HashMap::new()),
            b'}' if objects.len() > 1 => {
                objects.pop();
            }
            b'"' => {
                let end = quoted_end(bytes, pos, b'"', false).ok_or("unterminated JSON string")?;
                let span = pos + 1..end - 1;
                pos = end;
                let is_key = followed_by_colon(bytes, end)?;
                let key = &text[span.clone()];
                let proposed = propose(span, key, is_key)?;
                if !is_key {
                    continue;
                }
                let changed = proposed.is_some();
                // \u0049 与 I 是同一个字符。不能因它们在文件中的写法不同而漏判。
                let final_name =
                    proposed.unwrap_or_else(|| openidea_plugin::text::unescape_json(key));
                if objects
                    .last_mut()
                    .expect("root key scope")
                    .insert(final_name, changed)
                    .is_some_and(|was_changed| was_changed || changed)
                {
                    return Err("duplicate JSON key after conversion");
                }
                continue;
            }
            b'/' if let Some(next) = skip_comment(bytes, pos, Language::Json)? => {
                pos = next;
                continue;
            }
            _ => {}
        }
        pos += 1;
    }
    Ok(())
}

/// JSONC 允许键和冒号之间出现注释，遗漏这种键会导致重名检查失效。
fn followed_by_colon(bytes: &[u8], mut pos: usize) -> Result<bool, &'static str> {
    while pos < bytes.len() {
        if bytes[pos].is_ascii_whitespace() {
            pos += 1;
        } else if let Some(end) = skip_comment(bytes, pos, Language::Json)? {
            pos = end;
        } else {
            return Ok(bytes[pos] == b':');
        }
    }
    Ok(false)
}

/// 识别完整的运算符。范围的末尾不能当作成员访问的点号。
fn punctuation_end(bytes: &[u8], pos: usize, language: Language) -> usize {
    let pair = bytes.get(pos..pos + 2);
    if language == Language::Script && bytes[pos..].starts_with(b"...") {
        pos + 3
    } else if matches!(pair, Some(b"++" | b"--" | b"==" | b"::" | b"->" | b"**"))
        || (matches!(language, Language::Rust | Language::Kotlin) && pair == Some(b".."))
    {
        pos + 2
    } else {
        pos + 1
    }
}

/// 把 UTF-8 多字节序列与相邻 ASCII 作为一个候选，整个跳过混合标识符。
fn word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') || !byte.is_ascii()
}

/// 仅纯文本允许词内单个连字符，代码中的减号始终是独立的运算符。
fn word_end(bytes: &[u8], mut pos: usize, hyphen: bool) -> usize {
    while pos < bytes.len() {
        if word_byte(bytes[pos])
            || (hyphen && bytes[pos] == b'-' && bytes.get(pos + 1).is_some_and(|&b| word_byte(b)))
        {
            pos += 1;
        } else {
            break;
        }
    }
    pos
}

/// 跳过不参与命名转换的词法区域。边界不确定时返回错误，避免部分写入。
fn skip_literal(
    text: &str,
    pos: usize,
    language: Language,
    context: &code::Context<'_>,
) -> Result<Option<usize>, &'static str> {
    let bytes = text.as_bytes();
    let byte = bytes[pos];
    if byte.is_ascii_digit() {
        return Ok(Some(number_end(bytes, pos)));
    }
    if language.is_sql() {
        if matches!(byte, b'e' | b'E' | b'N' | b'n' | b'X' | b'x' | b'b' | b'B')
            && bytes.get(pos + 1) == Some(&b'\'')
        {
            return sql_quoted_end(bytes, pos + 1, language).map(Some);
        }
        if byte == b'$' && language != Language::Sqlite {
            // PostgreSQL 的 $$...$$ 与 $tag$...$tag$ 可以跨行。
            let rest = &text[pos..];
            let tag_len = rest[1..]
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            if rest.as_bytes().get(tag_len + 1) == Some(&b'$') {
                let tag = &rest[..tag_len + 2];
                let offset = rest[tag.len()..].find(tag).ok_or("unterminated literal")?;
                return Ok(Some(pos + tag.len() * 2 + offset));
            }
        }
        if matches!(byte, b'\'' | b'"' | b'`') || (byte == b'[' && language != Language::Postgres) {
            let end = sql_quoted_end(bytes, pos, language)?;
            // PostgreSQL 的数组和下标用方括号。通用 SQL 无法确定方言时，括号内的
            // 字符串也可能包含右括号，不能把后续字符串内容暴露给标识符扫描。
            if language == Language::Sql
                && byte == b'['
                && text[pos + 1..end - 1].contains(['\'', '"', '`', '$', '['])
            {
                return Err("ambiguous SQL brackets");
            }
            return Ok(Some(end));
        }
    }
    if language == Language::Rust {
        // 原始标识符的 r# 和原始字符串的 r#" 共用前缀，只有前者后接名称。
        if bytes[pos..].starts_with(b"r#") && bytes.get(pos + 2).is_some_and(|&b| word_byte(b)) {
            return Ok(Some(pos + 2));
        }
        // 生命周期和循环标签没有闭合单引号，不能吞掉它们后面的变量引用。
        if byte == b'\'' && bytes.get(pos + 1).is_some_and(|&b| word_byte(b)) {
            let end = word_end(bytes, pos + 1, false);
            if bytes.get(end) != Some(&b'\'') {
                return Ok(Some(end));
            }
        }
        if matches!(byte, b'b' | b'c') && matches!(bytes.get(pos + 1), Some(b'\'' | b'"')) {
            return Ok(Some(pos + 1));
        }
        let start = pos + usize::from(bytes[pos..].starts_with(b"br"));
        if bytes[start] == b'r' {
            let hashes = bytes[start + 1..]
                .iter()
                .take_while(|&&b| b == b'#')
                .count();
            let quote = start + hashes + 1;
            if bytes.get(quote) == Some(&b'"') {
                let suffix = &text[quote + 1..];
                let closing = format!("\"{}", "#".repeat(hashes));
                let offset = suffix.find(&closing).ok_or("unterminated literal")?;
                return Ok(Some(quote + 1 + offset + closing.len()));
            }
        }
    }
    if language == Language::Python
        && matches!(byte.to_ascii_lowercase(), b'r' | b'f' | b'b' | b'u')
    {
        let end = word_end(bytes, pos, false);
        if end - pos <= 2 && matches!(bytes.get(end), Some(b'\'' | b'"')) {
            return Ok(Some(end));
        }
    }
    if language == Language::Script && byte == b'`' {
        return template_end(text, pos).map(Some);
    }
    if matches!(byte, b'\'' | b'"' | b'`') {
        let triple = (language == Language::Python || language.is_jvm())
            && bytes.get(pos..pos + 3) == Some(&[byte; 3]);
        return quoted_end(bytes, pos, byte, triple)
            .map(Some)
            .ok_or("unterminated literal");
    }
    if byte == b'/' && language == Language::Script && context.starts_regex()? {
        return regex_end(bytes, pos).map(Some);
    }
    Ok(None)
}

/// SQLite 和 PostgreSQL 的普通字符串用双写引号，PostgreSQL 的 E 前缀另支持反斜杠。
/// 通用 SQL 与 MySQL 无法得知连接的转义模式，若两种解释的结束位置不同则取消。
fn sql_quoted_end(bytes: &[u8], start: usize, language: Language) -> Result<usize, &'static str> {
    let quote = if bytes[start] == b'[' {
        b']'
    } else {
        bytes[start]
    };
    let escaped = language == Language::Postgres
        && quote == b'\''
        && start > 0
        && matches!(bytes[start - 1], b'E' | b'e')
        && (start == 1 || !word_byte(bytes[start - 2]));
    let mut pos = start + 1;
    while pos < bytes.len() {
        if bytes[pos] == quote {
            if bytes.get(pos + 1) != Some(&quote) || language == Language::Sqlite && quote == b']' {
                return Ok(pos + 1);
            }
            pos += 2;
        } else if bytes[pos] == b'\\' && (escaped || language == Language::Sql) {
            if !escaped && bytes.get(pos + 1) == Some(&quote) {
                return Err("ambiguous SQL escape");
            }
            pos += 2;
        } else {
            pos += 1;
        }
    }
    Err("unterminated literal")
}

/// 模板插值中可能嵌套模板。显式保存每层插值的花括号深度，避免递归耗尽 WASM 栈。
fn template_end(text: &str, start: usize) -> Result<usize, &'static str> {
    let bytes = text.as_bytes();
    let mut depths = vec![0usize];
    let mut context = code::Context::default();
    let mut pos = start + 1;
    while pos < bytes.len() {
        let Some(depth) = depths.last_mut() else {
            break;
        };
        if *depth == 0 {
            match bytes[pos] {
                b'\\' => pos += 1,
                b'`' => {
                    depths.pop();
                    context.record("`");
                }
                b'$' if bytes.get(pos + 1) == Some(&b'{') => {
                    *depth = 1;
                    context.record("{");
                    pos += 1;
                }
                _ => {}
            }
            pos += 1;
            continue;
        }
        if let Some(next) = skip_comment(bytes, pos, Language::Script)? {
            pos = next;
            continue;
        }
        let next = match bytes[pos] {
            b'{' => {
                *depth += 1;
                pos + 1
            }
            b'}' => {
                *depth -= 1;
                pos + 1
            }
            b'`' => {
                depths.push(0);
                pos + 1
            }
            b'\'' | b'"' => {
                quoted_end(bytes, pos, bytes[pos], false).ok_or("unterminated literal")?
            }
            b'/' if context.starts_regex()? => regex_end(bytes, pos)?,
            byte if word_byte(byte) => word_end(bytes, pos, false),
            _ => punctuation_end(bytes, pos, Language::Script),
        };
        if !bytes[pos].is_ascii_whitespace() {
            context.record(&text[pos..next]);
        }
        pos = next;
    }
    if depths.is_empty() {
        Ok(pos)
    } else {
        Err("unterminated literal")
    }
}

/// 仅在确定为正则后查找闭合斜杠，跳过字符类、转义和末尾标志。
fn regex_end(bytes: &[u8], start: usize) -> Result<usize, &'static str> {
    let mut pos = start + 1;
    let mut in_class = false;
    while pos < bytes.len() {
        match bytes[pos] {
            b'\n' | b'\r' => break,
            b'\\' => pos += 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            b'/' if !in_class => {
                pos += 1;
                while bytes.get(pos).is_some_and(u8::is_ascii_alphabetic) {
                    pos += 1;
                }
                return Ok(pos);
            }
            _ => {}
        }
        pos += 1;
    }
    Err("unterminated literal")
}

/// 返回下一个有效词法单元起始的切片。SQL 函数与括号之间的注释不应让函数名被计作列名。
fn next_token(text: &str, mut pos: usize, language: Language) -> Result<&str, &'static str> {
    while pos < text.len() {
        if text.as_bytes()[pos].is_ascii_whitespace() {
            pos += 1;
        } else if let Some(end) = skip_comment(text.as_bytes(), pos, language)? {
            pos = end;
        } else {
            break;
        }
    }
    Ok(&text[pos..])
}

/// JS 还把 U+2028 和 U+2029 视为行终止符。消费完整字符，避免拼接后面的变量名。
fn line_end(bytes: &[u8], mut pos: usize, language: Language) -> usize {
    while pos < bytes.len() {
        if matches!(bytes[pos], b'\n' | b'\r') {
            return pos + 1;
        }
        if language == Language::Script
            && matches!(
                bytes.get(pos..pos + 3),
                Some(b"\xe2\x80\xa8" | b"\xe2\x80\xa9")
            )
        {
            return pos + 3;
        }
        pos += 1;
    }
    pos
}

/// 识别行注释和块注释，按语言决定是否允许块注释嵌套。
fn skip_comment(
    bytes: &[u8],
    pos: usize,
    language: Language,
) -> Result<Option<usize>, &'static str> {
    let rest = &bytes[pos..];
    if (rest[0] == b'#'
        && (matches!(language, Language::Python | Language::Text)
            || (language == Language::Sql && !rest.starts_with(b"#{"))))
        || (rest.starts_with(b"--") && (language.is_sql() || language == Language::Text))
        || (rest.starts_with(b"//") && language != Language::Python)
    {
        return Ok(Some(line_end(bytes, pos, language)));
    }
    if !rest.starts_with(b"/*") || language == Language::Python {
        return Ok(None);
    }
    let mut depth = 1;
    let mut end = pos + 2;
    while end + 1 < bytes.len() {
        if bytes[end..].starts_with(b"*/") {
            depth -= 1;
            end += 2;
            if depth == 0 {
                return Ok(Some(end));
            }
        } else if matches!(
            language,
            Language::Rust
                | Language::Sql
                | Language::Postgres
                | Language::Kotlin
                | Language::Scala
        ) && bytes[end..].starts_with(b"/*")
        {
            depth += 1;
            end += 2;
        } else {
            end += 1;
        }
    }
    Err("unterminated literal")
}

/// 查找闭合引号，支持反斜杠转义和三引号。未闭合返回 None。
fn quoted_end(bytes: &[u8], start: usize, quote: u8, triple: bool) -> Option<usize> {
    let width = if triple { 3 } else { 1 };
    let mut pos = start + width;
    while pos < bytes.len() {
        if bytes[pos] == b'\\' {
            pos += 2;
        } else if bytes[pos] == quote && (!triple || bytes.get(pos..pos + 3) == Some(&[quote; 3])) {
            return Some(pos + width);
        } else {
            pos += 1;
        }
    }
    None
}

/// 只在有效指数后消费正负号。十六进制 FE 末尾的 E 属于数值，后面的加号是运算符。
/// 至多消费一个带数字的小数点，保留范围、成员访问和运算符右侧的完整引用。
fn number_end(bytes: &[u8], mut pos: usize) -> usize {
    let hex = matches!(bytes.get(pos..pos + 2), Some(b"0x" | b"0X"));
    let exponent = |b: &u8| b.eq_ignore_ascii_case(if hex { &b'p' } else { &b'e' });
    let digit = |b: &u8| b.is_ascii_digit() || (hex && b.is_ascii_hexdigit());
    if hex {
        pos += 2;
    }
    while bytes.get(pos).is_some_and(|b| digit(b) || *b == b'_') {
        pos += 1;
    }
    if bytes.get(pos) == Some(&b'.') && bytes.get(pos + 1).is_some_and(|b| digit(b) || exponent(b))
    {
        pos += 1;
        while bytes.get(pos).is_some_and(|b| digit(b) || *b == b'_') {
            pos += 1;
        }
    }
    if bytes.get(pos).is_some_and(exponent)
        && matches!(bytes.get(pos + 1), Some(b'-' | b'+'))
        && bytes.get(pos + 2).is_some_and(u8::is_ascii_digit)
    {
        pos += 2;
    }
    // 类型后缀（例如 1u32）、非十进制前缀和指数数字仍是数值的一部分。
    word_end(bytes, pos, false)
}
