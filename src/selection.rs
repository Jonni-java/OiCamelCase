//! 一次命令内只用同一份文本换算坐标。SDK 使用 UTF-16 列，插件内部使用 UTF-8 字节范围。

use std::collections::BTreeMap;
use std::ops::Range as Span;

use openidea_plugin::{Error, Position, Range, TextEdit, text::position};

use crate::batch::Replacement;

// OpenIDEA API 1.19 的 apply_edits 限制针对整次提交中的替换字节和编辑条数。
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_EDITS: usize = 10_000;
pub(crate) const EDIT_LIMIT: &str = "editor edit limit exceeded";

/// 按位置顺序一次扫描各选区端点，避免每个光标从文件头重新计数。
/// 无法定位或列号位于代理对内部时拒绝整个操作。
pub(crate) fn selection_spans(text: &str, selections: &[Range]) -> Option<Vec<Span<usize>>> {
    let mut points = BTreeMap::new();
    for range in selections {
        points.insert(range.start, 0);
        points.insert(range.end, 0);
    }
    let mut offset = 0;
    let mut cursor = Position::default();
    for (point, byte) in &mut points {
        while cursor.line < point.line {
            offset += text[offset..].find('\n')? + 1;
            cursor.line += 1;
            cursor.character = 0;
        }
        while cursor.character < point.character {
            let ch = text[offset..].chars().next()?;
            if ch == '\n' {
                return None;
            }
            cursor.character += ch.len_utf16() as u32;
            offset += ch.len_utf8();
        }
        if cursor.character != point.character {
            return None;
        }
        *byte = offset;
    }
    Some(
        selections
            .iter()
            .map(|selection| {
                let start = points[&selection.start];
                let end = points[&selection.end];
                start.min(end)..start.max(end)
            })
            .collect(),
    )
}

/// 合并真正相交的选区。相邻选区仍保持独立，避免把两个半选词拼为一个完整词。
pub(crate) fn merge(mut spans: Vec<Span<usize>>) -> Vec<Span<usize>> {
    spans.sort_unstable_by_key(|span| (span.start, span.end));
    let mut merged: Vec<Span<usize>> = Vec::with_capacity(spans.len());
    for span in spans {
        if let Some(last) = merged.last_mut()
            && span.start < last.end
        {
            last.end = last.end.max(span.end);
        } else if !span.is_empty() {
            merged.push(span);
        }
    }
    merged
}

/// 根据相邻端点之间的文本增量累加行列，跨行时列号从零开始。
fn advance(position_before: Position, between: &str) -> Position {
    let delta = position(between, between.len());
    Position::new(
        position_before.line + delta.line,
        delta.character
            + if delta.line == 0 {
                position_before.character
            } else {
                0
            },
    )
}

/// 以光标右边的字母或数字为锚点。插入或删除分隔符时仍停在同一字符之前；
/// 词首、词尾与保留的下划线区域则维持原来的相对位置。转换词均为 ASCII。
fn caret_in_word(before: &str, after: &str, offset: usize) -> usize {
    if offset == 0 || offset == before.len() {
        return if offset == 0 { 0 } else { after.len() };
    }
    let letters = before[..offset]
        .bytes()
        .filter(u8::is_ascii_alphanumeric)
        .count();
    if letters == 0 {
        return offset.min(after.bytes().take_while(|b| *b == b'_').count());
    }
    let mut positions = after
        .bytes()
        .enumerate()
        .filter(|(_, b)| b.is_ascii_alphanumeric());
    if let Some((index, _)) = positions.nth(letters - 1) {
        if !before.as_bytes()[offset].is_ascii_alphanumeric() {
            let separators = before[..offset]
                .bytes()
                .rev()
                .take_while(|b| !b.is_ascii_alphanumeric())
                .count();
            return (index + 1 + separators).min(positions.next().map_or(after.len(), |(i, _)| i));
        }
        return positions.next().map_or(after.len(), |(i, _)| i);
    }
    after.len()
}

/// 用原文端点和有序替换计算新选区，按宿主的原始顺序返回。
/// 逐段推进 UTF-16 坐标，兼容多个光标、混合选区、跨行和前方词长变化。
pub(crate) fn mapped_selections(
    text: &str,
    selections: &[Span<usize>],
    mut changes: &[Replacement],
) -> Vec<Range> {
    let mut points = BTreeMap::new();
    for span in selections {
        points.insert(span.start, Position::default());
        points.insert(span.end, Position::default());
    }
    let mut offset = 0;
    let mut position = Position::default();
    for (&point, target) in &mut points {
        while let Some((span, new)) = changes.first()
            && span.end <= point
        {
            position = advance(advance(position, &text[offset..span.start]), new);
            offset = span.end;
            changes = &changes[1..];
        }
        if let Some((span, new)) = changes.first()
            && span.start < point
        {
            position = advance(position, &text[offset..span.start]);
            offset = span.start;
            let relative = caret_in_word(&text[span.clone()], new, point - offset);
            *target = advance(position, &new[..relative]);
        } else {
            position = advance(position, &text[offset..point]);
            offset = point;
            *target = position;
        }
    }
    selections
        .iter()
        .map(|span| Range::new(points[&span.start], points[&span.end]))
        .collect()
}

/// 以原光标为边界写入发生变化的片段，返回选区末尾的 UTF-16 位置。
/// 宿主在处理文本编辑时就会记录重做位置，事后设置光标无法改写这条记录。
/// 每个切点分别保存原文和结果中的字节位置，以适应分隔符增删。
fn append_edit(
    edits: &mut Vec<TextEdit>,
    mut start: Position,
    before: &str,
    after: String,
    cuts: &[(usize, usize)],
) -> Option<Position> {
    if cuts.is_empty() {
        let end = advance(start, before);
        edits.push(TextEdit {
            range: Range::new(start, end),
            text: after,
        });
        return Some(end);
    }
    let (mut old, mut new) = (0, 0);
    for (left, right) in cuts.iter().copied().chain([(before.len(), after.len())]) {
        let original = before.get(old..left)?;
        let replacement = after.get(new..right)?;
        let end = advance(start, original);
        if original != replacement {
            edits.push(TextEdit {
                range: Range::new(start, end),
                text: replacement.to_owned(),
            });
        }
        start = end;
        (old, new) = (left, right);
    }
    Some(start)
}

/// 校验所有替换都落在原选区内，返回每个编辑组的首个替换下标及末尾哨兵。
/// 默认只合并首末变更之间的内容。若超过字节预算，优先剔除最大的不变间隔，
/// 以最少的额外编辑条数满足宿主限制。不能在一次事务内完成时拒绝整次操作。
fn edit_groups(spans: &[Span<usize>], changes: &[Replacement]) -> Result<Vec<usize>, Error> {
    let mut starts = Vec::new();
    let mut total = 0usize;
    let mut index = 0;
    let invalid = || Error::Invalid("edit outside selection".into());
    for span in spans {
        let count = changes[index..].partition_point(|(token, _)| token.start < span.end);
        if count == 0 {
            continue;
        }
        starts.push(index);
        let mut offset = changes[index].0.start;
        if offset < span.start {
            return Err(invalid());
        }
        for (token, replacement) in &changes[index..index + count] {
            if token.start < offset || token.start >= token.end || token.end > span.end {
                return Err(invalid());
            }
            total = total
                .saturating_add(token.start - offset)
                .saturating_add(replacement.len());
            offset = token.end;
        }
        index += count;
    }
    if index != changes.len() {
        return Err(invalid());
    }
    if total > MAX_BYTES {
        let mut gaps: Vec<_> = (1..changes.len())
            .filter(|i| starts.binary_search(i).is_err())
            .map(|i| (changes[i].0.start - changes[i - 1].0.end, i))
            .filter(|(gap, _)| *gap > 0)
            .collect();
        gaps.sort_unstable_by_key(|&(gap, _)| std::cmp::Reverse(gap));
        for (gap, split) in gaps {
            if total <= MAX_BYTES || starts.len() >= MAX_EDITS {
                break;
            }
            starts.push(split);
            total -= gap;
        }
        starts.sort_unstable();
    }
    if total > MAX_BYTES || starts.len() > MAX_EDITS {
        return Err(Error::Invalid(EDIT_LIMIT.into()));
    }
    starts.push(index);
    Ok(starts)
}

/// 聚合相邻变更并在词内光标处拆分。任何范围错误或额度不足都在写入之前返回。
pub(crate) fn build_edits(
    text: &str,
    spans: &[Span<usize>],
    replacements: &[Replacement],
    selections: &[Span<usize>],
) -> Result<Vec<TextEdit>, Error> {
    let groups = edit_groups(spans, replacements)?;
    let invalid = || Error::Invalid("invalid edit range".into());
    let mut carets: Vec<_> = selections
        .iter()
        .filter(|s| s.is_empty())
        .map(|s| s.start)
        .collect();
    carets.sort_unstable();
    carets.dedup();
    let mut cuts = Vec::new();
    let mut edits = Vec::new();
    let mut previous = 0;
    let mut cursor = Position::default();
    for pair in groups.windows(2) {
        let group = &replacements[pair[0]..pair[1]];
        let span = group[0].0.start..group[group.len() - 1].0.end;
        let start = advance(cursor, text.get(previous..span.start).ok_or_else(invalid)?);
        let before = text.get(span.clone()).ok_or_else(invalid)?;
        let mut output = String::with_capacity(span.len());
        let mut offset = span.start;
        cuts.clear();
        for (token, new) in group {
            output.push_str(text.get(offset..token.start).ok_or_else(invalid)?);
            let first = carets.partition_point(|&at| at <= token.start);
            let last = carets.partition_point(|&at| at < token.end);
            for &at in &carets[first..last] {
                let original = text.get(token.clone()).ok_or_else(invalid)?;
                let mapped = caret_in_word(original, new, at - token.start);
                cuts.push((at - span.start, output.len() + mapped));
            }
            output.push_str(new);
            offset = token.end;
        }
        cursor = append_edit(&mut edits, start, before, output, &cuts).ok_or_else(invalid)?;
        previous = span.end;
    }
    if edits.len() > MAX_EDITS {
        return Err(Error::Invalid(EDIT_LIMIT.into()));
    }
    Ok(edits)
}

/// 只允许两侧均有词字符的单个连字符，负号、自减和 CSS 前缀留在范围外。
pub(crate) fn word_range(text: &str, at: usize, include_hyphen: bool) -> Span<usize> {
    let bytes = text.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let inside = |i: usize| {
        word(bytes[i])
            || (include_hyphen
                && bytes[i] == b'-'
                && i > 0
                && word(bytes[i - 1])
                && bytes.get(i + 1).is_some_and(|b| word(*b)))
    };
    let mut start = at;
    let mut end = at;
    while start > 0 && inside(start - 1) {
        start -= 1;
    }
    while end < bytes.len() && inside(end) {
        end += 1;
    }
    start..end
}

/// 防止只转换中文等 Unicode 标识符中的 ASCII 片段。
pub(crate) fn touches_unicode(text: &str, span: &Span<usize>) -> bool {
    let mixed = |c: char| {
        !c.is_ascii()
            && (c.is_alphanumeric() || matches!(c, '\u{300}'..='\u{36f}' | '\u{200c}' | '\u{200d}'))
    };
    text[..span.start].chars().next_back().is_some_and(mixed)
        || text[span.end..].chars().next().is_some_and(mixed)
}

/// 判断一个完整词是否紧贴配对引号，允许代码中的显式字符串转换。
pub(crate) fn is_quoted(text: &str, span: &Span<usize>) -> bool {
    let bytes = text.as_bytes();
    span.start > 0
        && span.end < text.len()
        && matches!(bytes[span.start - 1], b'"' | b'\'' | b'`')
        && bytes[span.start - 1] == bytes[span.end]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 核对真正提交给宿主的 UTF-16 范围。仅检查 set_selections 的结果会漏掉重做回退。
    fn word_edits(input: &str, output: &str, carets: &[usize]) -> Vec<(u32, u32, String)> {
        let range = 0..input.len();
        let points: Vec<_> = carets.iter().map(|&pos| pos..pos).collect();
        build_edits(
            input,
            std::slice::from_ref(&range),
            &[(range.clone(), output.into())],
            &points,
        )
        .unwrap()
        .into_iter()
        .map(|edit| {
            (
                edit.range.start.character,
                edit.range.end.character,
                edit.text,
            )
        })
        .collect()
    }

    #[test]
    fn large_sparse_changes_exclude_unchanged_prefix_gaps_and_suffix() {
        let large = "x".repeat(8 * 1024 * 1024);
        let text = format!("😀 user_id {large} more_id end");
        let whole = 0..text.len();
        let first = text.find("user_id").unwrap();
        let last = text.find("more_id").unwrap();
        let edits = build_edits(
            &text,
            std::slice::from_ref(&whole),
            &[
                (first..first + 7, "userId".into()),
                (last..last + 7, "moreId".into()),
            ],
            &[],
        )
        .unwrap();
        assert_eq!(edits.len(), 2);
        assert_eq!(edits[0].text, "userId");
        assert_eq!(edits[0].range.start, Position::new(0, 3));
        assert_eq!(edits[1].text, "moreId");
        assert_eq!(
            edits[1].range.start,
            Position::new(0, large.len() as u32 + 12)
        );
    }

    #[test]
    fn edits_cannot_extend_past_selection_or_commit_partial_changes() {
        let whole = 0..6;
        let edits = build_edits(
            "fooBar",
            std::slice::from_ref(&whole),
            &[(0..3, "Foo".into()), (4..7, "Bar".into())],
            &[],
        );
        assert!(matches!(edits, Err(Error::Invalid(_))));
    }

    #[test]
    fn redo_keeps_caret_after_inserted_or_removed_separator() {
        assert_eq!(
            word_edits("user2Name", "user2_name", &[6]),
            [(0, 6, "user2_n".into())]
        );
        assert_eq!(
            word_edits("user2_name", "user2Name", &[7]),
            [(0, 7, "user2N".into())]
        );
        assert_eq!(
            word_edits("user2Name", "user2_name", &[3]),
            [(3, 9, "r2_name".into())]
        );
    }

    #[test]
    fn redo_preserves_all_caret_boundaries_in_one_word() {
        assert_eq!(
            word_edits("userName", "USER_NAME", &[8, 6, 4, 4, 0]),
            [
                (0, 4, "USER_".into()),
                (4, 6, "NA".into()),
                (6, 8, "ME".into())
            ]
        );
        assert_eq!(
            word_edits("user_name", "userName", &[4, 5]),
            [(4, 5, String::new()), (5, 9, "Name".into())]
        );
        assert_eq!(
            word_edits("userName", "user_name", &[]),
            [(0, 8, "user_name".into())]
        );
    }
}
