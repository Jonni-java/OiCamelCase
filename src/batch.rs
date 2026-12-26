//! 编辑命令共享的语言分类及 JSON 编辑校验。

use std::collections::HashMap;
use std::ops::Range;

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
}

/// 原始文档中的 UTF-8 字节范围和替换文本，按范围升序返回。
pub(crate) type Replacement = (Range<usize>, String);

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
    if (rest[0] == b'#' && matches!(language, Language::Python | Language::Sql | Language::Text))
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
