//! Reads and validates plugin settings contributed via `settings.schema.json`.
//!
//! Settings are parsed without external JSON crates so the compiled WASM
//! component stays minimal. Invalid settings fall back to the defaults in
//! settings.schema.json, including language-aware hyphen handling.

use openidea_plugin::host;

use crate::core::{ConvertOptions, DigitModeSetting, Style};

/// Controls whether `-` counts as part of the word under an empty caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HyphenInWord {
    /// 兼容旧版，允许把单个词内连字符视为分隔符。
    Always,
    /// Include `-` in markup/config languages (CSS, HTML, YAML, JSON, ...),
    /// and stop at `-` in programming languages (Java, Rust, TS, ...) so
    /// unspaced subtraction like `a-b` is not mangled.
    #[default]
    Auto,
    /// Never treat `-` as a word character under an empty caret.
    Never,
}

impl HyphenInWord {
    /// 将设置值转换为取词策略，未识别的值交给调用方使用默认设置。
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "always" => Some(Self::Always),
            "never" => Some(Self::Never),
            _ => None,
        }
    }

    /// Returns whether `-` should be treated as a word character in `language_id`.
    pub fn includes_hyphen(self, language_id: &str) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => is_hyphen_friendly_language(language_id),
        }
    }
}

/// Complete runtime configuration for OiCamelCase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginConfig {
    pub convert: ConvertOptions,
    pub hyphen_in_word: HyphenInWord,
    /// Keeps surrounding quotes/brackets and trailing `;`/`,`/`:` on explicit selections.
    pub preserve_wrappers: bool,
    /// Shows an info notification when a command leaves text unchanged.
    pub notify_on_skip: bool,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            convert: ConvertOptions::default(),
            hyphen_in_word: HyphenInWord::default(),
            preserve_wrappers: true,
            notify_on_skip: false,
        }
    }
}

impl PluginConfig {
    /// Loads the effective plugin configuration from the OpenIDEA host.
    pub fn load() -> Self {
        let mut cfg = Self::default();

        if let Some(raw) = host::setting("cycleStyles") {
            let parsed: Vec<Style> = parse_json_string_array(&raw)
                .into_iter()
                .filter_map(|item| Style::from_key(&item))
                .collect();
            if !parsed.is_empty() {
                cfg.convert.styles = parsed;
            }
        }

        if let Some(raw) = host::setting_string("digitMode")
            && let Some(mode) = DigitModeSetting::from_key(&raw)
        {
            cfg.convert.digit_mode = mode;
        }

        if let Some(v) = host::setting_bool("preserveAffixes") {
            cfg.convert.preserve_affixes = v;
        }

        if let Some(raw) = host::setting("protectedWords") {
            cfg.convert.protected_words = parse_json_string_array(&raw)
                .into_iter()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect();
        }

        if let Some(raw) = host::setting_string("hyphenInWord")
            && let Some(mode) = HyphenInWord::from_key(&raw)
        {
            cfg.hyphen_in_word = mode;
        }

        if let Some(v) = host::setting_bool("preserveWrappers") {
            cfg.preserve_wrappers = v;
        }

        if let Some(v) = host::setting_bool("notifyOnSkip") {
            cfg.notify_on_skip = v;
        }

        cfg
    }
}

/// 仅在确认是配置、样式或文本时扩展取词，未知语言按代码处理。
pub(crate) fn is_hyphen_friendly_language(language_id: &str) -> bool {
    matches!(
        language_id.trim().to_ascii_lowercase().as_str(),
        "css"
            | "scss"
            | "sass"
            | "less"
            | "html"
            | "xml"
            | "svg"
            | "yaml"
            | "yml"
            | "toml"
            | "json"
            | "jsonc"
            | "markdown"
            | "md"
            | "properties"
            | "ini"
            | "dotenv"
            | "env"
            | "http"
            | "plaintext"
            | "text"
            | "txt"
    )
}

/// Parses a JSON array of strings (e.g. `["camel", "snake"]`).
///
/// Returns an empty vector if the input is not a valid JSON string array.
pub(crate) fn parse_json_string_array(raw: &str) -> Vec<String> {
    let bytes = raw.as_bytes();
    let mut i = skip_ws(bytes, 0);
    if bytes.get(i) != Some(&b'[') {
        return Vec::new();
    }
    i = skip_ws(bytes, i + 1);
    if bytes.get(i) == Some(&b']') {
        return Vec::new();
    }

    let mut out = Vec::new();
    loop {
        i = skip_ws(bytes, i);
        let Some((s, next)) = parse_json_string(raw, i) else {
            return Vec::new();
        };
        out.push(s);
        i = skip_ws(bytes, next);
        match bytes.get(i) {
            Some(&b',') => i += 1,
            Some(&b']') if skip_ws(bytes, i + 1) == bytes.len() => return out,
            _ => return Vec::new(),
        }
    }
}

/// 跳过 JSON 允许的空白，返回下一个待解析字节的偏移。
fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while matches!(bytes.get(i), Some(b' ' | b'\r' | b'\n' | b'\t')) {
        i += 1;
    }
    i
}

/// 校验字符串边界后使用 SDK 处理转义，返回解码内容和结束位置。
fn parse_json_string(raw: &str, start: usize) -> Option<(String, usize)> {
    let bytes = raw.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                return Some((
                    openidea_plugin::text::unescape_json(&raw[start + 1..i]),
                    i + 1,
                ));
            }
            0..=31 => return None,
            b'\\' => match *bytes.get(i + 1)? {
                b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => i += 2,
                b'u' if bytes.get(i + 2..i + 6)?.iter().all(u8::is_ascii_hexdigit) => i += 6,
                _ => return None,
            },
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_string_arrays() {
        assert_eq!(
            parse_json_string_array(r#"["camel", "snake"]"#),
            vec!["camel", "snake"]
        );
        assert_eq!(parse_json_string_array("[]"), Vec::<String>::new());
        assert_eq!(
            parse_json_string_array(r#"["MySQL","iOS"]"#),
            vec!["MySQL", "iOS"]
        );
        assert_eq!(
            parse_json_string_array(r#"["My\u0053QL","iOS"]"#),
            vec!["MySQL", "iOS"]
        );
        assert!(parse_json_string_array(r#"["x\u00ZZ"]"#).is_empty());
        assert!(parse_json_string_array("[\"raw\nline\"]").is_empty());
        assert_eq!(parse_json_string_array("not json"), Vec::<String>::new());
        assert_eq!(parse_json_string_array("[1, 2]"), Vec::<String>::new());
    }

    #[test]
    fn hyphen_auto_respects_language() {
        assert!(HyphenInWord::Auto.includes_hyphen("css"));
        assert!(HyphenInWord::Auto.includes_hyphen("yaml"));
        assert!(HyphenInWord::Auto.includes_hyphen("json"));
        assert!(!HyphenInWord::Auto.includes_hyphen("java"));
        assert!(!HyphenInWord::Auto.includes_hyphen("rust"));
        assert!(HyphenInWord::Always.includes_hyphen("java"));
        assert!(!HyphenInWord::Never.includes_hyphen("css"));
    }
}
