//! Pure naming conversion logic.
//!
//! Nothing in this module talks to the editor: it only turns one identifier
//! into the next one in the cycle. This keeps the logic unit-testable and
//! reusable by the other SunCall Oi plugins.

use std::collections::HashMap;

/// The five base naming styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Camel,
    Pascal,
    Snake,
    ScreamingSnake,
    Kebab,
}

/// What happens to a run of ASCII digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DigitMode {
    /// `user2Name` -> `user_2_name`
    Split,
    /// `user2Name` -> `user2_name`
    Previous,
    /// `user2Name` -> `user_2name`
    Next,
}

/// One step of the cycle: a base style plus a digit mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Variant {
    pub style: Style,
    pub digit: DigitMode,
}

/// The fixed cycle order: style first, digit mode second.
pub const VARIANTS: [Variant; 15] = [
    Variant { style: Style::Camel, digit: DigitMode::Split },
    Variant { style: Style::Camel, digit: DigitMode::Previous },
    Variant { style: Style::Camel, digit: DigitMode::Next },
    Variant { style: Style::Pascal, digit: DigitMode::Split },
    Variant { style: Style::Pascal, digit: DigitMode::Previous },
    Variant { style: Style::Pascal, digit: DigitMode::Next },
    Variant { style: Style::Snake, digit: DigitMode::Split },
    Variant { style: Style::Snake, digit: DigitMode::Previous },
    Variant { style: Style::Snake, digit: DigitMode::Next },
    Variant { style: Style::ScreamingSnake, digit: DigitMode::Split },
    Variant { style: Style::ScreamingSnake, digit: DigitMode::Previous },
    Variant { style: Style::ScreamingSnake, digit: DigitMode::Next },
    Variant { style: Style::Kebab, digit: DigitMode::Split },
    Variant { style: Style::Kebab, digit: DigitMode::Previous },
    Variant { style: Style::Kebab, digit: DigitMode::Next },
];

/// True when `text` is something this plugin is willing to touch: ASCII
/// letters/digits plus `_`/`-`, and at least one letter. CJK, punctuation,
/// spaces, `$` and `.` are deliberately rejected in v1.
pub fn is_identifier_like(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && text.bytes().any(|b| b.is_ascii_alphabetic())
}

/// Converts `text` with one exact variant. No cycle, no skipping.
pub fn convert(text: &str, variant: Variant) -> String {
    let groups = apply_digit_mode(tokenize(text), variant.digit);
    if groups.is_empty() { text.to_owned() } else { join(&groups, variant.style) }
}

/// Detects the current variant, if the text is unambiguous enough.
///
/// Ambiguity is expected (for example a single lowercase word is both
/// camelCase and a one-word snake_case); [`cycle`] uses a session hint to
/// continue from the style it produced last time.
pub fn detect(text: &str) -> Option<Variant> {
    if !is_identifier_like(text) {
        return None;
    }
    let has_underscore = text.contains('_');
    let has_hyphen = text.contains('-');
    if has_underscore && has_hyphen {
        return None;
    }

    let letters: Vec<char> = text.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if letters.is_empty() {
        return None;
    }
    let all_upper = letters.iter().all(|c| c.is_ascii_uppercase());

    let style = if has_underscore {
        if all_upper { Style::ScreamingSnake } else { Style::Snake }
    } else if has_hyphen {
        Style::Kebab
    } else if all_upper {
        Style::ScreamingSnake
    } else if letters[0].is_ascii_lowercase() {
        Style::Camel
    } else {
        Style::Pascal
    };

    Some(Variant { style, digit: detect_digit_mode(text, style) })
}

/// Produces the next variant and its text, skipping variants whose output is
/// identical to `text`. `hints` maps a text produced by this plugin to the
/// variant that produced it, so ambiguous text keeps advancing.
pub fn cycle(text: &str, hints: &HashMap<String, Variant>) -> Option<(String, Variant)> {
    if !is_identifier_like(text) {
        return None;
    }
    let has_digits = text.bytes().any(|b| b.is_ascii_digit());
    let current = hints.get(text).copied().or_else(|| detect(text))?;
    let start = variant_index(current) + 1;

    for offset in 0..VARIANTS.len() {
        let variant = VARIANTS[(start + offset) % VARIANTS.len()];
        // Without digits the three digit modes are meaningless. Only the
        // canonical split mode participates, so acronyms do not get an extra
        // normalisation step for every mode.
        if !has_digits && variant.digit != DigitMode::Split {
            continue;
        }
        let out = convert(text, variant);
        if out != text {
            return Some((out, variant));
        }
    }
    None
}

fn variant_index(variant: Variant) -> usize {
    VARIANTS.iter().position(|v| *v == variant).expect("variant is in VARIANTS")
}

fn detect_digit_mode(text: &str, style: Style) -> DigitMode {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return DigitMode::Split;
    }

    let bytes = text.as_bytes();
    let separator_style = matches!(style, Style::Snake | Style::ScreamingSnake | Style::Kebab);
    let separator = if style == Style::Kebab { b'-' } else { b'_' };
    let mut modes = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let before = start.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(i).copied();

        let mode = if separator_style {
            match (before, after) {
                (Some(b), Some(a)) if b == separator && a == separator => DigitMode::Split,
                (Some(b), Some(a)) if b != separator && a == separator => DigitMode::Previous,
                (Some(b), Some(a)) if b == separator && a != separator => DigitMode::Next,
                // A digit at the very start/end has no word on one side.
                _ => DigitMode::Split,
            }
        } else if matches!(after, Some(b) if b.is_ascii_lowercase()) {
            // camelCase / PascalCase: a lowercase letter after the digits means
            // the digits were glued to the following word.
            DigitMode::Next
        } else {
            DigitMode::Previous
        };
        modes.push(mode);
    }

    if modes.is_empty() {
        DigitMode::Split
    } else if modes.iter().all(|m| *m == modes[0]) {
        modes[0]
    } else if separator_style {
        // Mixed adjacency in one identifier: fall back to the canonical mode.
        DigitMode::Split
    } else {
        DigitMode::Previous
    }
}

/// Splits on separators, case changes, and letter/digit boundaries.
///
/// `HTTPUrl` -> `[HTTP, Url]`, `user2Name` -> `[user, 2, Name]`,
/// `base64` -> `[base, 64]`.
fn tokenize(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut kind: Option<bool> = None; // Some(true) = digit, Some(false) = letter

    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            flush(&mut out, &mut current);
            kind = None;
            continue;
        }

        let is_digit = c.is_ascii_digit();
        let prev = i.checked_sub(1).map(|j| chars[j]);
        let next = chars.get(i + 1).copied();
        let boundary = match kind {
            Some(true) => !is_digit,
            Some(false) => {
                is_digit
                    || (c.is_ascii_uppercase()
                        && prev.is_some_and(|p| {
                            p.is_ascii_lowercase()
                                || p.is_ascii_digit()
                                || (p.is_ascii_uppercase() && next.is_some_and(|n| n.is_ascii_lowercase()))
                        }))
            }
            None => false,
        };

        if boundary {
            flush(&mut out, &mut current);
        }
        current.push(c);
        kind = Some(is_digit);
    }

    flush(&mut out, &mut current);
    out
}

fn flush(out: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        out.push(std::mem::take(current));
    }
}

fn apply_digit_mode(words: Vec<String>, mode: DigitMode) -> Vec<String> {
    match mode {
        DigitMode::Split => words,
        DigitMode::Previous => {
            let mut out: Vec<String> = Vec::with_capacity(words.len());
            for word in words {
                if is_digits(&word) && !out.is_empty() {
                    out.last_mut().expect("checked non-empty").push_str(&word);
                } else {
                    out.push(word);
                }
            }
            out
        }
        DigitMode::Next => {
            let mut out = Vec::with_capacity(words.len());
            let mut i = 0;
            while i < words.len() {
                if is_digits(&words[i]) && i + 1 < words.len() {
                    let mut merged = words[i].clone();
                    merged.push_str(&words[i + 1]);
                    out.push(merged);
                    i += 2;
                } else {
                    out.push(words[i].clone());
                    i += 1;
                }
            }
            out
        }
    }
}

fn is_digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

fn join(groups: &[String], style: Style) -> String {
    match style {
        Style::Camel => groups
            .iter()
            .enumerate()
            .map(|(i, group)| if i == 0 { group.to_ascii_lowercase() } else { capitalize(group) })
            .collect(),
        Style::Pascal => groups.iter().map(|group| capitalize(group)).collect(),
        Style::Snake => groups.iter().map(|group| group.to_ascii_lowercase()).collect::<Vec<_>>().join("_"),
        Style::ScreamingSnake => {
            groups.iter().map(|group| group.to_ascii_uppercase()).collect::<Vec<_>>().join("_")
        }
        Style::Kebab => groups.iter().map(|group| group.to_ascii_lowercase()).collect::<Vec<_>>().join("-"),
    }
}

/// Uppercases the first ASCII letter and lowercases the rest. Digits keep their
/// position, so `2Name` stays `2Name` and `USER` becomes `User`.
fn capitalize(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut seen_letter = false;
    for c in word.chars() {
        if c.is_ascii_alphabetic() {
            if seen_letter {
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c.to_ascii_uppercase());
                seen_letter = true;
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advance(text: &mut String, hints: &mut HashMap<String, Variant>) {
        let (next, variant) = cycle(text, hints).expect("text should convert");
        hints.insert(next.clone(), variant);
        *text = next;
    }

    fn sequence(start: &str, steps: usize) -> Vec<String> {
        let mut text = start.to_owned();
        let mut hints = HashMap::new();
        let mut out = vec![text.clone()];
        for _ in 0..steps {
            advance(&mut text, &mut hints);
            out.push(text.clone());
        }
        out
    }

    #[test]
    fn identifier_like_guards() {
        assert!(is_identifier_like("user_name"));
        assert!(is_identifier_like("_user_"));
        assert!(is_identifier_like("user-name"));
        assert!(is_identifier_like("user2Name"));
        assert!(!is_identifier_like(""));
        assert!(!is_identifier_like("123"));
        assert!(!is_identifier_like("user_name;"));
        assert!(!is_identifier_like("用户Name"));
        assert!(!is_identifier_like("user.name"));
        assert!(!is_identifier_like("user name"));
    }

    #[test]
    fn tokenizes_acronyms_digits_and_separators() {
        assert_eq!(tokenize("HTTPUrl").join(","), "HTTP,Url");
        assert_eq!(tokenize("XMLParser").join(","), "XML,Parser");
        assert_eq!(tokenize("user2Name").join(","), "user,2,Name");
        assert_eq!(tokenize("base64").join(","), "base,64");
        assert_eq!(tokenize("HTTP2").join(","), "HTTP,2");
        assert_eq!(tokenize("user__name").join(","), "user,name");
    }

    #[test]
    fn converts_all_three_digit_modes() {
        let split = Variant { style: Style::Snake, digit: DigitMode::Split };
        let previous = Variant { style: Style::Snake, digit: DigitMode::Previous };
        let next = Variant { style: Style::Snake, digit: DigitMode::Next };

        assert_eq!(convert("user2Name", split), "user_2_name");
        assert_eq!(convert("user2Name", previous), "user2_name");
        assert_eq!(convert("user2Name", next), "user_2name");
    }

    #[test]
    fn detects_style_and_digit_mode() {
        assert_eq!(detect("user2Name"), Some(Variant { style: Style::Camel, digit: DigitMode::Previous }));
        assert_eq!(detect("user_2_name"), Some(Variant { style: Style::Snake, digit: DigitMode::Split }));
        assert_eq!(detect("user2_name"), Some(Variant { style: Style::Snake, digit: DigitMode::Previous }));
        assert_eq!(detect("user_2name"), Some(Variant { style: Style::Snake, digit: DigitMode::Next }));
        assert_eq!(
            detect("USER_2_NAME"),
            Some(Variant { style: Style::ScreamingSnake, digit: DigitMode::Split })
        );
        assert_eq!(detect("123"), None);
        assert_eq!(detect("user-_name"), None);
    }

    #[test]
    fn cycles_the_five_base_styles_without_digits() {
        assert_eq!(
            sequence("userName", 5).join(" "),
            "userName UserName user_name USER_NAME user-name userName"
        );
    }

    #[test]
    fn cycles_the_fifteen_variants_with_digits() {
        assert_eq!(
            sequence("user2Name", 11).join(" "),
            "user2Name User2Name user_2_name user2_name user_2name USER_2_NAME USER2_NAME USER_2NAME user-2-name user2-name user-2name user2Name"
        );
    }

    #[test]
    fn handles_trailing_and_leading_digits() {
        assert_eq!(sequence("base64", 4).join(" "), "base64 Base64 base_64 base64 base_64");
        assert_eq!(sequence("HTTP2", 3).join(" "), "HTTP2 HTTP_2 http-2 http2");
    }

    #[test]
    fn normalises_acronyms() {
        assert_eq!(sequence("HTTPUrl", 5).join(" "), "HTTPUrl http_url HTTP_URL http-url httpUrl HttpUrl");
        assert_eq!(
            sequence("XMLParser", 5).join(" "),
            "XMLParser xml_parser XML_PARSER xml-parser xmlParser XmlParser"
        );
    }

    #[test]
    fn single_word_cycles_through_its_visible_forms() {
        assert_eq!(sequence("user", 4).join(" "), "user User user USER user");
        assert_eq!(sequence("USER", 3).join(" "), "USER user User user");
    }

    #[test]
    fn refuses_invalid_text() {
        let hints = HashMap::new();
        assert_eq!(cycle("123", &hints), None);
        assert_eq!(cycle("用户Name", &hints), None);
        assert_eq!(cycle("user_name;", &hints), None);
        assert_eq!(cycle("user-_name", &hints), None);
    }
}
