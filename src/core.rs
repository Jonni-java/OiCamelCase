//! Pure naming conversion logic.
//!
//! Nothing in this module talks to the editor: it handles identifier validation,
//! tokenization (including acronyms, digits, underscores, and protected words),
//! style conversion, cycle deduplication, preview generation, and batch
//! identifier replacement inside arbitrary code snippets.

use std::collections::HashMap;

/// The nine supported naming styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Camel,
    Pascal,
    Snake,
    ScreamingSnake,
    Kebab,
    Dot,
    Train,
    Space,
    Title,
}

impl Style {
    /// All supported styles in display order.
    pub const ALL: [Style; 9] = [
        Style::Camel,
        Style::Pascal,
        Style::Snake,
        Style::ScreamingSnake,
        Style::Kebab,
        Style::Dot,
        Style::Train,
        Style::Space,
        Style::Title,
    ];

    /// The five styles enabled in the default cycle (compatible with 0.1.0).
    pub const DEFAULT_CYCLE: [Style; 5] = [
        Style::Camel,
        Style::Pascal,
        Style::Snake,
        Style::ScreamingSnake,
        Style::Kebab,
    ];

    /// Parses a setting/command key into a [`Style`].
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "camel" | "camelcase" => Some(Self::Camel),
            "pascal" | "pascalcase" => Some(Self::Pascal),
            "snake" | "snake_case" => Some(Self::Snake),
            "screaming_snake"
            | "screaming-snake"
            | "screaming_snake_case"
            | "constant"
            | "constant_case" => Some(Self::ScreamingSnake),
            "kebab" | "kebab-case" => Some(Self::Kebab),
            "dot" | "dot.case" => Some(Self::Dot),
            "train" | "train-case" | "header" | "header-case" => Some(Self::Train),
            "space" | "space_case" | "space-case" | "space case" => Some(Self::Space),
            "title" | "title_case" | "title-case" | "title case" => Some(Self::Title),
            _ => None,
        }
    }

    /// Stable machine key used in settings and pick items.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Camel => "camel",
            Self::Pascal => "pascal",
            Self::Snake => "snake",
            Self::ScreamingSnake => "screaming_snake",
            Self::Kebab => "kebab",
            Self::Dot => "dot",
            Self::Train => "train",
            Self::Space => "space",
            Self::Title => "title",
        }
    }

    /// Human-readable style name for pick lists and UI labels.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Camel => "camelCase",
            Self::Pascal => "PascalCase",
            Self::Snake => "snake_case",
            Self::ScreamingSnake => "SCREAMING_SNAKE_CASE",
            Self::Kebab => "kebab-case",
            Self::Dot => "dot.case",
            Self::Train => "Train-Case",
            Self::Space => "space case",
            Self::Title => "Title Case",
        }
    }

    /// Separator character for delimiter-based styles, if any.
    const fn separator(self) -> Option<u8> {
        match self {
            Self::Snake | Self::ScreamingSnake => Some(b'_'),
            Self::Kebab | Self::Train => Some(b'-'),
            Self::Dot => Some(b'.'),
            Self::Space | Self::Title => Some(b' '),
            Self::Camel | Self::Pascal => None,
        }
    }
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

impl DigitMode {
    pub const ALL: [DigitMode; 3] = [DigitMode::Split, DigitMode::Previous, DigitMode::Next];

    /// Parses a setting/key into a [`DigitMode`].
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "split" => Some(Self::Split),
            "previous" => Some(Self::Previous),
            "next" => Some(Self::Next),
            _ => None,
        }
    }

    /// 返回设置和选择器共用的数字模式键。
    pub const fn key(self) -> &'static str {
        match self {
            Self::Split => "split",
            Self::Previous => "previous",
            Self::Next => "next",
        }
    }
}

/// Configured digit-handling strategy for cycling and direct conversions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum DigitModeSetting {
    /// Walk Split -> Previous -> Next inside every style (0.1.0 default).
    #[default]
    Cycle,
    /// Always use one fixed digit mode.
    Fixed(DigitMode),
}

impl DigitModeSetting {
    /// Parses a setting value into a [`DigitModeSetting`].
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "cycle" => Some(Self::Cycle),
            other => DigitMode::from_key(other).map(Self::Fixed),
        }
    }
}

/// Direction of a cycle step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Forward,
    Backward,
}

/// One step of the cycle: a base style plus a digit mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Variant {
    pub style: Style,
    pub digit: DigitMode,
}

/// Options controlling tokenization, style cycle, and affix preservation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConvertOptions {
    /// Ordered styles participating in `cycle` / `cycle_backward`.
    pub styles: Vec<Style>,
    /// Digit handling strategy during cycle and direct conversions.
    pub digit_mode: DigitModeSetting,
    /// Keeps leading/trailing underscores such as `_userName` or `__init__`.
    pub preserve_affixes: bool,
    /// 保护词按边界匹配，标题式位置恢复配置的拼写，例如 MySQL、OAuth 和 iOS。
    pub protected_words: Vec<String>,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            styles: Style::DEFAULT_CYCLE.to_vec(),
            digit_mode: DigitModeSetting::Cycle,
            preserve_affixes: true,
            protected_words: Vec::new(),
        }
    }
}

impl ConvertOptions {
    /// Returns a normalized, deduplicated non-empty style list.
    pub fn effective_styles(&self) -> Vec<Style> {
        let mut out = Vec::with_capacity(self.styles.len());
        for &style in &self.styles {
            if !out.contains(&style) {
                out.push(style);
            }
        }
        if out.is_empty() {
            out.extend_from_slice(&Style::DEFAULT_CYCLE);
        }
        out
    }

    /// 判断独立调用循环 API 时是否接收点号形式的输入。
    fn allows_dot(&self) -> bool {
        self.styles.contains(&Style::Dot)
    }

    /// 判断独立调用循环 API 时是否接收空格形式的输入。
    fn allows_space(&self) -> bool {
        self.styles.contains(&Style::Space) || self.styles.contains(&Style::Title)
    }
}

/// The fixed 0.1.0 cycle order: 5 styles × 3 digit modes.
pub const VARIANTS: [Variant; 15] = [
    Variant {
        style: Style::Camel,
        digit: DigitMode::Split,
    },
    Variant {
        style: Style::Camel,
        digit: DigitMode::Previous,
    },
    Variant {
        style: Style::Camel,
        digit: DigitMode::Next,
    },
    Variant {
        style: Style::Pascal,
        digit: DigitMode::Split,
    },
    Variant {
        style: Style::Pascal,
        digit: DigitMode::Previous,
    },
    Variant {
        style: Style::Pascal,
        digit: DigitMode::Next,
    },
    Variant {
        style: Style::Snake,
        digit: DigitMode::Split,
    },
    Variant {
        style: Style::Snake,
        digit: DigitMode::Previous,
    },
    Variant {
        style: Style::Snake,
        digit: DigitMode::Next,
    },
    Variant {
        style: Style::ScreamingSnake,
        digit: DigitMode::Split,
    },
    Variant {
        style: Style::ScreamingSnake,
        digit: DigitMode::Previous,
    },
    Variant {
        style: Style::ScreamingSnake,
        digit: DigitMode::Next,
    },
    Variant {
        style: Style::Kebab,
        digit: DigitMode::Split,
    },
    Variant {
        style: Style::Kebab,
        digit: DigitMode::Previous,
    },
    Variant {
        style: Style::Kebab,
        digit: DigitMode::Next,
    },
];

/// True when `text` is a plain ASCII identifier (`[A-Za-z0-9_-]+` with at least
/// one ASCII letter). Preserved for backwards compatibility.
pub fn is_identifier_like(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && text.bytes().any(|b| b.is_ascii_alphabetic())
}

/// True when `text` can be converted under the given delimiter allowances.
///
/// Always rejects non-ASCII, punctuation, pure digits, and mixed separators
/// (e.g. `user-_name`, `user.name_foo`). Dots and spaces are only accepted when
/// explicitly allowed and never at the start or end.
pub fn is_convertible_text(text: &str, allow_dot: bool, allow_space: bool) -> bool {
    if text.is_empty() || !text.bytes().any(|b| b.is_ascii_alphabetic()) {
        return false;
    }

    let mut has_underscore = false;
    let mut has_hyphen = false;
    let mut has_dot = false;
    let mut has_space = false;

    // Check separator mixing on the core inside leading/trailing underscores so
    // `_user-name`, `_user.name`, and `_user name` remain convertible when
    // preserving outer underscore affixes, while true mixed separators like
    // `user-_name` and `_user-_name` are still rejected.
    let (_, core, _) = split_underscore_affixes(text);
    if core.is_empty() || !core.bytes().any(|b| b.is_ascii_alphabetic()) {
        return false;
    }

    for b in core.bytes() {
        match b {
            b if b.is_ascii_alphanumeric() => {}
            b'_' => has_underscore = true,
            b'-' => has_hyphen = true,
            b'.' if allow_dot => has_dot = true,
            b' ' if allow_space => has_space = true,
            _ => return false,
        }
    }

    let sep_count = usize::from(has_underscore)
        + usize::from(has_hyphen)
        + usize::from(has_dot)
        + usize::from(has_space);
    if sep_count > 1 {
        return false;
    }

    // 负号、自减、CSS 自定义属性前缀和 SQL 注释均不能被当作词间分隔符消耗掉。
    if has_hyphen && (core.starts_with('-') || core.ends_with('-') || core.contains("--")) {
        return false;
    }
    // Leading/trailing dot or space (or consecutive dots/spaces) indicates code/prose, not a naming form.
    if has_dot && (core.starts_with('.') || core.ends_with('.') || core.contains("..")) {
        return false;
    }
    if has_space && (core.starts_with(' ') || core.ends_with(' ') || core.contains("  ")) {
        return false;
    }

    true
}

/// Converts `text` with one exact variant using default options (excluding
/// affix preservation if none exist). Kept compatible with 0.1.0 callers.
pub fn convert(text: &str, variant: Variant) -> String {
    convert_with_options(text, variant, &ConvertOptions::default())
}

/// 按明确的样式与数字模式转换合法名称，非法文本原样返回。
pub fn convert_with_options(text: &str, variant: Variant, options: &ConvertOptions) -> String {
    if !is_convertible_text(text, true, true) {
        return text.to_owned();
    }
    Converter::new(options).exact(text, variant)
}

/// 直达指定风格。固定模式优先，默认沿用输入的数字粘连方式；非法文本返回 None。
pub fn convert_to_style(
    text: &str,
    target: Style,
    options: &ConvertOptions,
) -> Option<(String, Variant)> {
    Converter::new(options).to_style(text, target)
}

/// 单次命令内共享保护词表和循环顺序，避免每个词、每种风格重复排序。
pub(crate) struct Converter<'a> {
    options: &'a ConvertOptions,
    protected: Vec<&'a str>,
    styles: Vec<Style>,
}

impl<'a> Converter<'a> {
    /// 借用配置并预处理词典，长词优先，避免短缩写抢先匹配。
    pub(crate) fn new(options: &'a ConvertOptions) -> Self {
        let mut protected: Vec<_> = options
            .protected_words
            .iter()
            .map(|word| word.trim())
            .filter(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric()))
            .collect();
        protected.sort_unstable_by_key(|word| (std::cmp::Reverse(word.len()), *word));
        protected.dedup();
        Self {
            options,
            protected,
            styles: options.effective_styles(),
        }
    }

    /// 保留词缀及原文切片，所有候选共享同一份分词结果。
    fn prepare<'s>(&'s self, text: &'s str) -> Name<'s> {
        let (prefix, core, suffix) = if self.options.preserve_affixes {
            split_underscore_affixes(text)
        } else {
            ("", text, "")
        };
        Name {
            prefix,
            suffix,
            words: tokenize(core, &self.protected),
        }
    }

    /// 连接词后，原先分开的首字母可能构成缩写，或跨越旧分隔符命中保护词。
    /// 预览和写入共用同一稳定拼写，重名检查据此在第一次转换前拦截冲突。
    fn render_target(&self, source: &str, name: &Name<'_>, variant: Variant) -> String {
        let mut rendered = name.render(variant);
        if rendered == source {
            return rendered;
        }
        // 普通字段清单不必逐项重新分词。带分隔符的非数字词不会丢失边界。
        let joins_initials = variant.style.separator().is_none()
            && rendered
                .as_bytes()
                .windows(2)
                .any(|pair| pair.iter().all(u8::is_ascii_uppercase));
        if self.protected.is_empty()
            && !joins_initials
            && !rendered.bytes().any(|b| b.is_ascii_digit())
        {
            return rendered;
        }
        // 通常第二次分词即可确定拼写。对相互覆盖的自定义词典限制迭代，
        // 始终未收敛则保留原文，避免产生需要用户多次执行才能确定的结果。
        for _ in 0..3 {
            let next = self.prepare(&rendered).render(variant);
            if next == rendered {
                return rendered;
            }
            rendered = next;
        }
        source.to_owned()
    }

    /// 输入已通过选区检查，按指定变体生成与预览一致的最终结果。
    pub(crate) fn exact(&self, text: &str, variant: Variant) -> String {
        self.render_target(text, &self.prepare(text), variant)
    }

    /// 转换一个完整的候选标识符，按设置推断或固定数字模式。
    pub(crate) fn to_style(&self, text: &str, target: Style) -> Option<(String, Variant)> {
        if !is_convertible_text(text, true, true) {
            return None;
        }
        let digit = if !text.bytes().any(|b| b.is_ascii_digit()) {
            DigitMode::Split
        } else {
            match self.options.digit_mode {
                DigitModeSetting::Fixed(mode) => mode,
                DigitModeSetting::Cycle => {
                    detect_with_affixes(text).map_or(DigitMode::Previous, |v| v.digit)
                }
            }
        };
        let variant = Variant {
            style: target,
            digit,
        };
        Some((self.exact(text, variant), variant))
    }

    /// 数字模式只有在输入含数字时才会形成不同的结果。
    fn digit_modes(&self, text: &str) -> &[DigitMode] {
        if !text.bytes().any(|b| b.is_ascii_digit()) {
            return &[DigitMode::Split];
        }
        match &self.options.digit_mode {
            DigitModeSetting::Cycle => &DigitMode::ALL,
            DigitModeSetting::Fixed(mode) => std::slice::from_ref(mode),
        }
    }

    /// 按样式顺序生成候选。单目标按显示结果去重，多目标保留每个独立的命令键。
    fn candidates(
        &self,
        text: &str,
        name: &Name<'_>,
        styles: &[Style],
        multi: bool,
    ) -> Vec<(String, Variant)> {
        let digits = self.digit_modes(text);
        let mut out = Vec::with_capacity(styles.len() * digits.len());
        for &style in styles {
            for &digit in digits {
                let variant = Variant { style, digit };
                let rendered = self.render_target(text, name, variant);
                if multi || !out.iter().any(|(existing, _)| existing == &rendered) {
                    out.push((rendered, variant));
                }
            }
        }
        out
    }

    /// 当前文本在环内时按可见结果移动；缩写等未规范化输入以检测到的变体定位。
    pub(crate) fn cycle(
        &self,
        text: &str,
        direction: Direction,
        hint: Option<Variant>,
    ) -> Option<(String, Variant)> {
        let name = self.prepare(text);
        let mut ring = self.candidates(text, &name, &self.styles, false);
        // 保护词的大小写可能还没有规范化。先定位同风格的可见结果，避免把数字
        // 模式中已去重的同一项再执行一次（getMysql2Connection 应直接进入 Pascal）。
        let current = ring.iter().position(|(rendered, _)| rendered == text);
        let current = current.or_else(|| {
            if !name.words.iter().any(|word| word.protected) {
                return None;
            }
            let style = hint.or_else(|| detect_with_affixes(text))?.style;
            ring.iter().position(|(rendered, variant)| {
                variant.style == style && rendered.eq_ignore_ascii_case(text)
            })
        });
        if let Some(index) = current {
            if ring.len() <= 1 {
                return None;
            }
            let next = match direction {
                Direction::Forward => (index + 1) % ring.len(),
                Direction::Backward => (index + ring.len() - 1) % ring.len(),
            };
            return Some(ring.swap_remove(next));
        }
        // 当前文本不在去重后的环中，下一个原始变体一定与当前文本不同。
        let digits = self.digit_modes(text);
        let count = self.styles.len() * digits.len();
        let anchor = hint
            .or_else(|| detect_with_affixes(text))
            .and_then(|current| {
                let style = self.styles.iter().position(|&s| s == current.style)?;
                let digit = digits.iter().position(|&d| d == current.digit).unwrap_or(0);
                Some(style * digits.len() + digit)
            });
        let next = match direction {
            Direction::Forward => anchor.map_or(0, |index| (index + 1) % count),
            Direction::Backward => (anchor.unwrap_or(0) + count - 1) % count,
        };
        let variant = Variant {
            style: self.styles[next / digits.len()],
            digit: digits[next % digits.len()],
        };
        if let Some(index) = ring.iter().position(|(_, v)| *v == variant) {
            return Some(ring.swap_remove(index));
        }
        Some((self.render_target(text, &name, variant), variant))
    }

    /// 选择器总是提供全部风格，先列用户配置的，再补齐其余风格。
    pub(crate) fn previews(&self, text: &str, multi: bool) -> Vec<(String, Variant)> {
        let mut styles = self.styles.clone();
        for style in Style::ALL {
            if !styles.contains(&style) {
                styles.push(style);
            }
        }
        self.candidates(text, &self.prepare(text), &styles, multi)
    }
}

/// Detects the current variant, if the text is unambiguous enough.
pub fn detect(text: &str) -> Option<Variant> {
    if !is_convertible_text(text, true, true) {
        return None;
    }
    detect_with_affixes(text)
}

/// 去除两端下划线后推断风格，混合分隔符无法可靠识别时返回 None。
fn detect_with_affixes(text: &str) -> Option<Variant> {
    let (_, core, _) = split_underscore_affixes(text);
    if core.is_empty() {
        return None;
    }

    let has_underscore = core.contains('_');
    let has_hyphen = core.contains('-');
    let has_dot = core.contains('.');
    let has_space = core.contains(' ');
    let sep_count = usize::from(has_underscore)
        + usize::from(has_hyphen)
        + usize::from(has_dot)
        + usize::from(has_space);
    if sep_count > 1 {
        return None;
    }

    let mut letters = core.bytes().filter(u8::is_ascii_alphabetic);
    let first = letters.next()?;
    let all_upper = first.is_ascii_uppercase() && letters.all(|b| b.is_ascii_uppercase());

    let style = if has_underscore {
        if all_upper {
            Style::ScreamingSnake
        } else {
            Style::Snake
        }
    } else if has_hyphen {
        if looks_title_cased(core, '-') {
            Style::Train
        } else {
            Style::Kebab
        }
    } else if has_dot {
        Style::Dot
    } else if has_space {
        if looks_title_cased(core, ' ') {
            Style::Title
        } else {
            Style::Space
        }
    } else if all_upper {
        Style::ScreamingSnake
    } else if first.is_ascii_lowercase() {
        Style::Camel
    } else {
        Style::Pascal
    };

    Some(Variant {
        style,
        digit: detect_digit_mode(core, style),
    })
}

/// 检查由指定分隔符分开的词是否逐词首字母大写。
fn looks_title_cased(text: &str, sep: char) -> bool {
    let mut saw_letter_word = false;
    for part in text.split(sep) {
        let mut letters = part.chars().filter(|c| c.is_ascii_alphabetic());
        if let Some(first) = letters.next() {
            saw_letter_word = true;
            if !first.is_ascii_uppercase() || letters.any(|c| c.is_ascii_uppercase()) {
                return false;
            }
        }
    }
    saw_letter_word
}

/// Produces the next variant using default options (0.1.0 compatible signature).
pub fn cycle(text: &str, hints: &HashMap<String, Variant>) -> Option<(String, Variant)> {
    cycle_with_options(text, Direction::Forward, &ConvertOptions::default(), hints)
}

/// Advances (or reverses) `text` by one unique visible step in the configured
/// cycle. Deduplicating the cycle ring guarantees that single words (`user`)
/// and trailing-digit identifiers (`base64`) never bounce back and forth within
/// the same cycle.
pub fn cycle_with_options(
    text: &str,
    direction: Direction,
    options: &ConvertOptions,
    hints: &HashMap<String, Variant>,
) -> Option<(String, Variant)> {
    if !is_convertible_text(text, options.allows_dot(), options.allows_space()) {
        return None;
    }

    Converter::new(options).cycle(text, direction, hints.get(text).copied())
}

/// 构建单一文本的去重预览，输入不符合命名规则时返回空列表。
pub fn preview_variants(text: &str, options: &ConvertOptions) -> Vec<(String, Variant)> {
    if !is_convertible_text(text, true, true) {
        return Vec::new();
    }
    Converter::new(options).previews(text, false)
}

/// 兼容旧调用方的整段转换。无语言信息时优先保护 SQL、JSON 和代码语法。
/// 返回转换后的文本及实际变化数量；不能安全转换时原样返回。
pub fn transform_identifiers_in_text(
    text: &str,
    target: Style,
    options: &ConvertOptions,
    include_hyphen: bool,
) -> (String, usize) {
    use crate::batch::{Language, replacements};
    let trimmed = text.trim_start();
    let language = if trimmed.starts_with(['{', '[']) {
        Language::Json
    } else if trimmed.split_whitespace().next().is_some_and(|word| {
        matches!(
            word.to_ascii_lowercase().as_str(),
            "select" | "update" | "insert" | "delete" | "with" | "create"
        )
    }) {
        Language::Sql
    } else if include_hyphen && !text.contains([';', '=', '{', '}']) {
        Language::Text
    } else {
        Language::Java
    };
    let whole = 0..text.len();
    let Ok(edits) = replacements(
        text,
        std::slice::from_ref(&whole),
        language,
        target,
        &Converter::new(options),
        include_hyphen,
    ) else {
        return (text.to_owned(), 0);
    };
    let mut result = String::with_capacity(text.len());
    let mut offset = 0;
    for (span, replacement) in &edits {
        result.push_str(&text[offset..span.start]);
        result.push_str(replacement);
        offset = span.end;
    }
    result.push_str(&text[offset..]);
    (result, edits.len())
}

/// Splits continuous leading and trailing `_` characters from `text`.
///
/// `_userName__` -> `("_", "userName", "__")`.
/// Pure underscores `___` -> `("___", "", "")`.
pub fn split_underscore_affixes(text: &str) -> (&str, &str, &str) {
    let lead = text.bytes().take_while(|&b| b == b'_').count();
    if lead == text.len() {
        return (text, "", "");
    }
    let trail = text.bytes().rev().take_while(|&b| b == b'_').count();
    (
        &text[..lead],
        &text[lead..text.len() - trail],
        &text[text.len() - trail..],
    )
}

/// 通过数字两侧的分隔符推断粘连方式，多个数字段冲突时沿用原风格默认值。
fn detect_digit_mode(text: &str, style: Style) -> DigitMode {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return DigitMode::Split;
    }

    let bytes = text.as_bytes();
    let separator = style.separator();
    let mut detected = None;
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

        let mode = if let Some(sep) = separator {
            match (before, after) {
                // 尾数后面没有字符，仍可根据前一侧判断是 user_name2 还是 user_name_2。
                (Some(b), None) if b != sep => DigitMode::Previous,
                (None, Some(a)) if a != sep => DigitMode::Next,
                (Some(b), Some(a)) if b == sep && a == sep => DigitMode::Split,
                (Some(b), Some(a)) if b != sep && a == sep => DigitMode::Previous,
                (Some(b), Some(a)) if b == sep && a != sep => DigitMode::Next,
                _ => DigitMode::Split,
            }
        } else if matches!(after, Some(b) if b.is_ascii_lowercase()) {
            DigitMode::Next
        } else {
            DigitMode::Previous
        };
        if detected.is_some_and(|previous| previous != mode) {
            return if separator.is_some() {
                DigitMode::Split
            } else {
                DigitMode::Previous
            };
        }
        detected = Some(mode);
    }
    detected.unwrap_or(DigitMode::Split)
}

/// 普通词借自原文，保护词直接借用词典拼写，不为每种候选重复查词。
#[derive(Clone, Copy)]
struct Word<'a> {
    text: &'a str,
    protected: bool,
}

/// 保留前后缀以及一次分词得到的所有片段。
struct Name<'a> {
    prefix: &'a str,
    suffix: &'a str,
    words: Vec<Word<'a>>,
}

impl Name<'_> {
    /// 逐组渲染，数字粘到上一词时省略分隔符，粘到下一词时沿用该组的大小写。
    fn render(&self, variant: Variant) -> String {
        let mut result = String::from(self.prefix);
        let mut words = self.words.iter().copied();
        let mut first = true;
        while let Some(mut word) = words.next() {
            let digits = word.text.as_bytes()[0].is_ascii_digit()
                && word.text.bytes().all(|b| b.is_ascii_digit());
            if digits && !first && variant.digit == DigitMode::Previous {
                result.push_str(word.text);
                continue;
            }
            if !first && let Some(separator) = variant.style.separator() {
                result.push(separator as char);
            }
            if digits
                && variant.digit == DigitMode::Next
                && let Some(next) = words.next()
            {
                result.push_str(word.text);
                word = next;
            }
            let title = match variant.style {
                Style::Camel => !first,
                Style::Pascal | Style::Train | Style::Title => true,
                _ => false,
            };
            // 小驼峰首词仍按小写输出；后续单词及 Pascal、Train、Title 恢复词典拼写。
            if title && word.protected {
                result.push_str(word.text);
                first = false;
                continue;
            }
            let mut capitalize = title;
            for byte in word.text.bytes() {
                let upper = variant.style == Style::ScreamingSnake || capitalize;
                let rendered = if upper {
                    byte.to_ascii_uppercase()
                } else {
                    byte.to_ascii_lowercase()
                };
                result.push(rendered as char);
                if byte.is_ascii_alphabetic() {
                    capitalize = false;
                }
            }
            first = false;
        }
        result.push_str(self.suffix);
        result
    }
}

/// 按分隔符拆段，命中保护词时单独保留该段，普通片段再按大小写和数字边界拆分。
fn tokenize<'a>(text: &'a str, protected: &[&'a str]) -> Vec<Word<'a>> {
    let mut words = Vec::new();
    for segment in text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
    {
        let mut start = 0;
        let mut pos = 0;
        while !protected.is_empty() && pos < segment.len() {
            if let Some(spelling) = find_protected_at(segment, pos, protected) {
                tokenize_alnum_segment(&segment[start..pos], &mut words);
                words.push(Word {
                    text: spelling,
                    protected: true,
                });
                pos += spelling.len();
                start = pos;
            } else {
                pos += 1;
            }
        }
        tokenize_alnum_segment(&segment[start..], &mut words);
    }
    words
}

/// Matches a protected word starting at `pos` only when both ends sit on valid
/// word boundaries, preventing accidental splits inside unrelated words
/// (e.g. `iOS` will not split `curios`).
fn find_protected_at<'a>(segment: &str, pos: usize, protected: &[&'a str]) -> Option<&'a str> {
    let bytes = segment.as_bytes();
    let rest = &segment[pos..];

    for &word in protected {
        let len = word.len();
        if rest.len() < len {
            continue;
        }
        let candidate = &rest[..len];
        if !candidate.eq_ignore_ascii_case(word) {
            continue;
        }

        // Exact case match (e.g. `iOS` in `myiOSApp` or `MySQL` in `getMySQLConn`)
        // or valid case/digit boundary match.
        let exact_case = candidate == word;
        let left_ok = if pos == 0 {
            true
        } else {
            let prev = bytes[pos - 1];
            let first = bytes[pos];
            prev.is_ascii_digit()
                || first.is_ascii_digit()
                || (prev.is_ascii_lowercase() && first.is_ascii_uppercase())
                || (exact_case && word.bytes().any(|b| b.is_ascii_uppercase()))
        };

        let end = pos + len;
        let right_ok = if end == bytes.len() {
            true
        } else {
            let last = bytes[end - 1];
            let next = bytes[end];
            next.is_ascii_digit() || last.is_ascii_digit() || next.is_ascii_uppercase()
        };

        if left_ok && right_ok {
            return Some(word);
        }
    }

    None
}

/// 拆分纯 ASCII 段。连续大写字母后接小写时，最后一个大写属于下一个词（HTTPUrl）。
fn tokenize_alnum_segment<'a>(segment: &'a str, words: &mut Vec<Word<'a>>) {
    let bytes = segment.as_bytes();
    let mut start = 0;
    for i in 1..bytes.len() {
        let previous = bytes[i - 1];
        let current = bytes[i];
        let boundary = previous.is_ascii_digit() != current.is_ascii_digit()
            || (current.is_ascii_uppercase()
                && (previous.is_ascii_lowercase()
                    || (previous.is_ascii_uppercase()
                        && bytes.get(i + 1).is_some_and(u8::is_ascii_lowercase))));
        if boundary {
            words.push(Word {
                text: &segment[start..i],
                protected: false,
            });
            start = i;
        }
    }
    if start < bytes.len() {
        words.push(Word {
            text: &segment[start..],
            protected: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试中也使用命令实际使用的保护词预处理规则。
    fn tokenize_with_protected(text: &str, words: &[String]) -> Vec<String> {
        let opts = ConvertOptions {
            protected_words: words.to_vec(),
            ..Default::default()
        };
        Converter::new(&opts)
            .prepare(text)
            .words
            .into_iter()
            .map(|w| w.text.to_owned())
            .collect()
    }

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

    fn sequence_with(
        start: &str,
        steps: usize,
        dir: Direction,
        options: &ConvertOptions,
    ) -> Vec<String> {
        let mut text = start.to_owned();
        let mut hints = HashMap::new();
        let mut out = vec![text.clone()];
        for _ in 0..steps {
            let (next, variant) =
                cycle_with_options(&text, dir, options, &hints).expect("text should convert");
            hints.insert(next.clone(), variant);
            text = next;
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
        assert_eq!(
            tokenize_with_protected("HTTPUrl", &[]).join(","),
            "HTTP,Url"
        );
        assert_eq!(
            tokenize_with_protected("XMLParser", &[]).join(","),
            "XML,Parser"
        );
        assert_eq!(
            tokenize_with_protected("user2Name", &[]).join(","),
            "user,2,Name"
        );
        assert_eq!(tokenize_with_protected("base64", &[]).join(","), "base,64");
        assert_eq!(tokenize_with_protected("HTTP2", &[]).join(","), "HTTP,2");
        assert_eq!(
            tokenize_with_protected("user__name", &[]).join(","),
            "user,name"
        );
    }

    #[test]
    fn tokenizes_protected_words_without_false_splits() {
        let words = vec![
            "MySQL".to_owned(),
            "OAuth".to_owned(),
            "iOS".to_owned(),
            "GraphQL".to_owned(),
        ];
        assert_eq!(
            tokenize_with_protected("MySQLClient", &words).join(","),
            "MySQL,Client"
        );
        assert_eq!(
            tokenize_with_protected("getMySQLConn", &words).join(","),
            "get,MySQL,Conn"
        );
        assert_eq!(
            tokenize_with_protected("OAuth2Token", &words).join(","),
            "OAuth,2,Token"
        );
        assert_eq!(
            tokenize_with_protected("iOSApp", &words).join(","),
            "iOS,App"
        );
        assert_eq!(
            tokenize_with_protected("GraphQLSchema", &words).join(","),
            "GraphQL,Schema"
        );
        // Must not break an unrelated word containing `ios` as an interior substring.
        assert_eq!(
            tokenize_with_protected("curiosValue", &words).join(","),
            "curios,Value"
        );
    }

    #[test]
    fn converts_all_nine_styles() {
        let opts = ConvertOptions::default();
        let cases = [
            (Style::Camel, "userName"),
            (Style::Pascal, "UserName"),
            (Style::Snake, "user_name"),
            (Style::ScreamingSnake, "USER_NAME"),
            (Style::Kebab, "user-name"),
            (Style::Dot, "user.name"),
            (Style::Train, "User-Name"),
            (Style::Space, "user name"),
            (Style::Title, "User Name"),
        ];
        for (style, expected) in cases {
            let out = convert_with_options(
                "userName",
                Variant {
                    style,
                    digit: DigitMode::Split,
                },
                &opts,
            );
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn converts_all_three_digit_modes() {
        let split = Variant {
            style: Style::Snake,
            digit: DigitMode::Split,
        };
        let previous = Variant {
            style: Style::Snake,
            digit: DigitMode::Previous,
        };
        let next = Variant {
            style: Style::Snake,
            digit: DigitMode::Next,
        };

        assert_eq!(convert("user2Name", split), "user_2_name");
        assert_eq!(convert("user2Name", previous), "user2_name");
        assert_eq!(convert("user2Name", next), "user_2name");
    }

    #[test]
    fn preserves_leading_and_trailing_underscores_when_enabled() {
        let opts = ConvertOptions::default();
        assert_eq!(
            convert_with_options(
                "_userName",
                Variant {
                    style: Style::Snake,
                    digit: DigitMode::Split
                },
                &opts
            ),
            "_user_name"
        );
        assert_eq!(
            convert_with_options(
                "__privateField__",
                Variant {
                    style: Style::ScreamingSnake,
                    digit: DigitMode::Split
                },
                &opts
            ),
            "__PRIVATE_FIELD__"
        );

        let no_affix = ConvertOptions {
            preserve_affixes: false,
            ..ConvertOptions::default()
        };
        assert_eq!(
            convert_with_options(
                "_userName",
                Variant {
                    style: Style::Snake,
                    digit: DigitMode::Split
                },
                &no_affix
            ),
            "user_name"
        );
    }

    #[test]
    fn detects_style_and_digit_mode() {
        assert_eq!(
            detect("user2Name"),
            Some(Variant {
                style: Style::Camel,
                digit: DigitMode::Previous
            })
        );
        assert_eq!(
            detect("user_2_name"),
            Some(Variant {
                style: Style::Snake,
                digit: DigitMode::Split
            })
        );
        assert_eq!(
            detect("user2_name"),
            Some(Variant {
                style: Style::Snake,
                digit: DigitMode::Previous
            })
        );
        assert_eq!(
            detect("user_2name"),
            Some(Variant {
                style: Style::Snake,
                digit: DigitMode::Next
            })
        );
        assert_eq!(
            detect("USER_2_NAME"),
            Some(Variant {
                style: Style::ScreamingSnake,
                digit: DigitMode::Split
            })
        );
        assert_eq!(
            detect("user.name"),
            Some(Variant {
                style: Style::Dot,
                digit: DigitMode::Split
            })
        );
        assert_eq!(
            detect("User-Name"),
            Some(Variant {
                style: Style::Train,
                digit: DigitMode::Split
            })
        );
        assert_eq!(
            detect("user name"),
            Some(Variant {
                style: Style::Space,
                digit: DigitMode::Split
            })
        );
        assert_eq!(
            detect("User Name"),
            Some(Variant {
                style: Style::Title,
                digit: DigitMode::Split
            })
        );
        assert_eq!(detect("123"), None);
        assert_eq!(detect("user-_name"), None);
    }

    #[test]
    fn cycles_the_five_base_styles_forward_and_backward() {
        assert_eq!(
            sequence("userName", 5).join(" "),
            "userName UserName user_name USER_NAME user-name userName"
        );
        assert_eq!(
            sequence_with(
                "userName",
                5,
                Direction::Backward,
                &ConvertOptions::default()
            )
            .join(" "),
            "userName user-name USER_NAME user_name UserName userName"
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
    fn fixed_digit_mode_reduces_cycle_to_five_steps() {
        let opts = ConvertOptions {
            digit_mode: DigitModeSetting::Fixed(DigitMode::Previous),
            ..ConvertOptions::default()
        };
        assert_eq!(
            sequence_with("user2Name", 5, Direction::Forward, &opts).join(" "),
            "user2Name User2Name user2_name USER2_NAME user2-name user2Name"
        );
    }

    #[test]
    fn deduplicates_trailing_digit_and_single_word_cycles() {
        // No more bouncing `base_64 <-> base64`!
        assert_eq!(
            sequence("base64", 6).join(" "),
            "base64 Base64 base_64 BASE_64 BASE64 base-64 base64"
        );
        // No more bouncing `user -> User -> user -> USER -> user`!
        assert_eq!(sequence("user", 3).join(" "), "user User USER user");
        assert_eq!(sequence("USER", 3).join(" "), "USER user User USER");
        assert_eq!(
            sequence("HTTP2", 6).join(" "),
            "HTTP2 http-2 http2 Http2 http_2 HTTP_2 HTTP2"
        );
    }

    #[test]
    fn fixed_targets_are_stable_after_retokenizing_and_match_the_preview() {
        for dictionary in [
            vec![],
            vec![
                "MySQL".into(),
                "iOS".into(),
                "OAuth".into(),
                "GraphQL".into(),
            ],
        ] {
            for mode in [
                DigitModeSetting::Cycle,
                DigitModeSetting::Fixed(DigitMode::Previous),
                DigitModeSetting::Fixed(DigitMode::Next),
                DigitModeSetting::Fixed(DigitMode::Split),
            ] {
                let options = ConvertOptions {
                    protected_words: dictionary.clone(),
                    digit_mode: mode,
                    ..Default::default()
                };
                let converter = Converter::new(&options);
                for input in [
                    "x_y_z",
                    "user_i_d",
                    "my_sql_client",
                    "get_my_sql_client",
                    "get_i_o_s",
                    "user_i_d_v2",
                    "__my_sql__",
                    "user_v_2_id",
                    "v2_url",
                    "user_2_3_name",
                    "3d_model",
                    "get_o_auth_token",
                    "get_graph_ql",
                ] {
                    let previews = converter.previews(input, true);
                    for target in Style::ALL {
                        let (first, variant) = converter.to_style(input, target).unwrap();
                        let (second, _) = converter.to_style(&first, target).unwrap();
                        assert_eq!(first, second, "{input} {mode:?} {target:?} {dictionary:?}");
                        assert!(
                            previews
                                .iter()
                                .any(|(label, v)| *v == variant && label == &first)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn normalises_acronyms() {
        assert_eq!(
            sequence("HTTPUrl", 5).join(" "),
            "HTTPUrl http_url HTTP_URL http-url httpUrl HttpUrl"
        );
        assert_eq!(
            sequence("XMLParser", 5).join(" "),
            "XMLParser xml_parser XML_PARSER xml-parser xmlParser XmlParser"
        );
    }

    #[test]
    fn custom_cycle_with_dot_and_space_styles() {
        let opts = ConvertOptions {
            styles: vec![Style::Camel, Style::Dot, Style::Title],
            ..ConvertOptions::default()
        };
        assert_eq!(
            sequence_with("userName", 3, Direction::Forward, &opts).join(" | "),
            "userName | user.name | User Name | userName"
        );
    }

    #[test]
    fn batch_transforms_identifiers_inside_code_snippet() {
        let opts = ConvertOptions::default();
        let input = "SELECT user_name, create_time FROM sys_user WHERE id = 1; -- 用户Name";
        let (out, changed) = transform_identifiers_in_text(input, Style::Camel, &opts, false);
        assert_eq!(
            out,
            "SELECT userName, createTime FROM sysUser WHERE id = 1; -- 用户Name"
        );
        assert_eq!(changed, 3);
    }

    #[test]
    fn preserves_leading_and_trailing_underscores_across_full_cycle() {
        let opts = ConvertOptions::default();
        // Regression test: cycling `_userName` past `_user-name` must not get
        // stuck thinking outer `_` + inner `-` are mixed separators.
        assert_eq!(
            sequence_with("_userName", 5, Direction::Forward, &opts).join(" "),
            "_userName _UserName _user_name _USER_NAME _user-name _userName"
        );
        assert_eq!(
            sequence_with("__userName__", 5, Direction::Backward, &opts).join(" "),
            "__userName__ __user-name__ __USER_NAME__ __user_name__ __UserName__ __userName__"
        );
        // True mixed separators inside affixes are still rejected.
        assert_eq!(
            cycle_with_options("_user-_name", Direction::Forward, &opts, &HashMap::new()),
            None
        );
    }

    #[test]
    fn forward_and_backward_cycles_are_exact_inverses() {
        let opts = ConvertOptions {
            styles: Style::ALL.to_vec(),
            ..ConvertOptions::default()
        };
        let mut hints = HashMap::new();
        let mut text = "user2Name".to_owned();
        for _ in 0..20 {
            let (next, variant) =
                cycle_with_options(&text, Direction::Forward, &opts, &hints).unwrap();
            hints.insert(next.clone(), variant);
            text = next;
        }
        for _ in 0..20 {
            let (prev, variant) =
                cycle_with_options(&text, Direction::Backward, &opts, &hints).unwrap();
            hints.insert(prev.clone(), variant);
            text = prev;
        }
        assert_eq!(text, "user2Name");
    }

    #[test]
    fn refuses_invalid_text() {
        let hints = HashMap::new();
        assert_eq!(cycle("123", &hints), None);
        assert_eq!(cycle("用户Name", &hints), None);
        assert_eq!(cycle("user_name;", &hints), None);
        assert_eq!(cycle("user-_name", &hints), None);
        assert_eq!(cycle("___", &hints), None);
    }
}
