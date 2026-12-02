//! Editor glue: selections, the word under the caret, multi-line whitespace,
//! and writing the result back as one undoable edit.

use std::collections::HashMap;

use openidea_plugin::text::{offset, position};
use openidea_plugin::{host, Error, LogLevel, Range, TextEdit, TextEditor};

use crate::core::{cycle, is_identifier_like, Variant};

/// Applies one cycle step to every selection/caret of the focused editor.
///
/// Errors are logged and swallowed: the command must never show a failure
/// notification for ordinary input such as an empty caret or a code line.
pub(crate) fn run(editor: &TextEditor, hints: &mut HashMap<String, Variant>) {
    let selections = match editor.selections() {
        Ok(selections) => selections,
        Err(error) => {
            log(format!("OiCamelCase: cannot read selections: {error}"));
            return;
        }
    };

    for _ in 0..2 {
        let document = match editor.document() {
            Ok(document) => document,
            Err(error) => {
                log(format!("OiCamelCase: cannot read the document: {error}"));
                return;
            }
        };

        let mut pending = Vec::new();
        for selection in &selections {
            let range = if selection.is_empty() {
                word_range(&document.text, *selection)
            } else {
                *selection
            };
            if range.is_empty() {
                continue;
            }
            let Some(old) = document.text_in(range) else {
                log("OiCamelCase: selection is outside the document");
                continue;
            };
            let result = transform_text(old, hints);
            if result.skipped > 0 {
                log(format!(
                    "OiCamelCase: left {} line(s) unchanged (not a plain identifier)",
                    result.skipped
                ));
            }
            if result.text != old {
                pending.push(PendingEdit { range, text: result.text, updates: result.updates });
            }
        }

        let pending = dedupe(pending);
        if pending.is_empty() {
            return;
        }

        let edits: Vec<TextEdit> =
            pending.iter().map(|edit| TextEdit { range: edit.range, text: edit.text.clone() }).collect();
        match editor.apply_edits(document.version, &edits) {
            Ok(_) => {
                for edit in &pending {
                    for (text, variant) in &edit.updates {
                        hints.insert(text.clone(), *variant);
                    }
                }
                if hints.len() > 2048 {
                    hints.clear();
                }
                return;
            }
            Err(Error::Stale) => continue,
            Err(error) => {
                log(format!("OiCamelCase: cannot apply edits: {error}"));
                return;
            }
        }
    }

    log("OiCamelCase: the document kept changing; nothing was applied");
}

struct PendingEdit {
    range: Range,
    text: String,
    updates: Vec<(String, Variant)>,
}

/// Sorts by range and drops edits that overlap an earlier one (two carets in
/// the same word, for example).
fn dedupe(mut edits: Vec<PendingEdit>) -> Vec<PendingEdit> {
    edits.sort_by_key(|edit| edit.range);
    let mut out: Vec<PendingEdit> = Vec::with_capacity(edits.len());
    for edit in edits {
        if let Some(last) = out.last() {
            if edit.range.start < last.range.end {
                continue;
            }
        }
        out.push(edit);
    }
    out
}

pub(crate) struct TransformResult {
    pub text: String,
    pub updates: Vec<(String, Variant)>,
    pub skipped: usize,
}

/// Transforms a selection line by line, keeping leading/trailing whitespace and
/// the original `\n` / `\r\n`. Each line advances independently.
pub(crate) fn transform_text(text: &str, hints: &HashMap<String, Variant>) -> TransformResult {
    let mut out = String::with_capacity(text.len());
    let mut updates = Vec::new();
    let mut skipped = 0;

    for segment in text.split_inclusive('\n') {
        let (body, eol) = split_eol(segment);
        let start = body.len() - body.trim_start().len();
        let end = body.trim_end().len();
        if start >= end {
            out.push_str(segment);
            continue;
        }

        let lead = &body[..start];
        let core = &body[start..end];
        let trail = &body[end..];

        if is_identifier_like(core) {
            if let Some((new_core, variant)) = cycle(core, hints) {
                out.push_str(lead);
                out.push_str(&new_core);
                out.push_str(trail);
                out.push_str(eol);
                updates.push((new_core, variant));
                continue;
            }
        }

        skipped += 1;
        out.push_str(segment);
    }

    TransformResult { text: out, updates, skipped }
}

fn split_eol(segment: &str) -> (&str, &str) {
    if let Some(body) = segment.strip_suffix("\r\n") {
        (body, "\r\n")
    } else if let Some(body) = segment.strip_suffix('\n') {
        (body, "\n")
    } else {
        (segment, "")
    }
}

/// Expands an empty caret to the word around it. Dots are not word characters,
/// so `foo.bar` with the caret in `bar` only touches `bar`.
fn word_range(text: &str, selection: Range) -> Range {
    if !selection.is_empty() {
        return selection;
    }
    let Some(at) = offset(text, selection.start) else {
        return selection;
    };

    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let start = text[..at]
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_word(*c))
        .last()
        .map_or(at, |(i, _)| i);
    let end =
        text[at..].char_indices().find(|(_, c)| !is_word(*c)).map_or(text.len(), |(i, _)| at + i);

    Range::new(position(text, start), position(text, end))
}

fn log(message: impl AsRef<str>) {
    host::log(LogLevel::Warn, message.as_ref());
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::Position;

    #[test]
    fn preserves_indentation_line_endings_and_independent_styles() {
        let hints = HashMap::new();
        let result = transform_text("    user_name\n    createTime", &hints);
        assert_eq!(result.text, "    USER_NAME\n    CreateTime");
        assert_eq!(result.updates.len(), 2);
        assert_eq!(result.skipped, 0);

        let result = transform_text("    user_name\r\n    createTime\r\n", &hints);
        assert_eq!(result.text, "    USER_NAME\r\n    CreateTime\r\n");
    }

    #[test]
    fn leaves_code_lines_alone() {
        let hints = HashMap::new();
        let result = transform_text("user_name;\nuser_name", &hints);
        assert_eq!(result.text, "user_name;\nUSER_NAME");
        assert_eq!(result.skipped, 1);
        assert_eq!(result.updates.len(), 1);
    }

    #[test]
    fn keeps_blank_lines() {
        let hints = HashMap::new();
        let result = transform_text("   \n\nuser_name\n", &hints);
        assert_eq!(result.text, "   \n\nUSER_NAME\n");
    }

    #[test]
    fn word_under_caret_stops_at_dots_and_spaces() {
        let text = "foo.bar user-name user_name";
        assert_eq!(
            word_range(text, Range::new(Position::new(0, 5), Position::new(0, 5))),
            Range::new(Position::new(0, 4), Position::new(0, 7))
        );
        assert_eq!(
            word_range(text, Range::new(Position::new(0, 10), Position::new(0, 10))),
            Range::new(Position::new(0, 8), Position::new(0, 17))
        );
        assert_eq!(
            word_range(text, Range::new(Position::new(0, 18), Position::new(0, 18))),
            Range::new(Position::new(0, 18), Position::new(0, 27))
        );
        assert_eq!(
            word_range(text, Range::new(Position::new(0, 3), Position::new(0, 3))),
            // The caret sits on the dot: the word to its left is selected.
            Range::new(Position::new(0, 0), Position::new(0, 3))
        );
        assert_eq!(
            word_range("...", Range::new(Position::new(0, 1), Position::new(0, 1))),
            Range::new(Position::new(0, 1), Position::new(0, 1))
        );
    }
}
