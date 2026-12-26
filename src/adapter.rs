//! 编辑器与纯转换逻辑之间的边界。预览、取词和提交始终引用同一份文档快照。

use std::ops::Range;

use openidea_plugin::{Document, Error, LogLevel, NotificationLevel, PickItem, TextEditor, host};

use crate::batch::{self, Language, Replacement};
use crate::config::{HyphenInWord, PluginConfig, is_hyphen_friendly_language};
use crate::core::{Converter, DigitMode, Direction, Style, Variant, is_convertible_text};
use crate::selection::{
    EDIT_LIMIT, build_edits, is_quoted, mapped_selections, merge, selection_spans, touches_unicode,
    word_range,
};

#[derive(Clone, Copy)]
pub(crate) enum Command {
    Cycle(Direction),
    ToStyle(Style),
    Pick,
    Batch,
}

impl Command {
    /// 只接受插件清单中注册的命令 ID。
    pub(crate) fn parse(id: &str) -> Option<Self> {
        Some(match id {
            "cycle" | "cycle-legacy" => Self::Cycle(Direction::Forward),
            "cycle-backward" => Self::Cycle(Direction::Backward),
            "pick" => Self::Pick,
            "convert-selection-identifiers" => Self::Batch,
            "to-camel" => Self::ToStyle(Style::Camel),
            "to-pascal" => Self::ToStyle(Style::Pascal),
            "to-snake" => Self::ToStyle(Style::Snake),
            "to-screaming-snake" => Self::ToStyle(Style::ScreamingSnake),
            "to-kebab" => Self::ToStyle(Style::Kebab),
            "to-dot" => Self::ToStyle(Style::Dot),
            "to-train" => Self::ToStyle(Style::Train),
            "to-space" => Self::ToStyle(Style::Space),
            "to-title" => Self::ToStyle(Style::Title),
            _ => return None,
        })
    }
}

/// 只对上一次提交生成的原位置放宽取词，不能靠同名文本判断减法或成员访问。
#[derive(Default)]
pub(crate) struct RecentEdits {
    path: String,
    version: u64,
    words: Vec<Replacement>,
}

impl RecentEdits {
    /// 在新文档坐标中记录复合词。前面的编辑即使不需要缓存，也会改变后续偏移量。
    fn remember(&mut self, path: &str, version: u64, replacements: Vec<Replacement>) {
        self.path = path.to_owned();
        self.version = version;
        self.words.clear();
        let mut delta = 0isize;
        for (span, new) in replacements {
            let start = span.start.saturating_add_signed(delta);
            delta += new.len() as isize - span.len() as isize;
            if new.contains(['-', '.', ' ']) {
                self.words.push((start..start + new.len(), new));
            }
        }
    }

    /// 版本、路径、光标位置和完整内容都匹配时才能延续上一轮。
    fn at(&self, snapshot: &Snapshot, caret: usize) -> Option<Range<usize>> {
        if self.path != snapshot.path || self.version != snapshot.document.version {
            return None;
        }
        let index = self.words.partition_point(|(span, _)| span.end < caret);
        let (span, word) = self.words.get(index)?;
        (span.start <= caret && snapshot.document.text.get(span.clone()) == Some(word.as_str()))
            .then(|| span.clone())
    }
}

struct Snapshot {
    path: String,
    language: String,
    document: Document,
    selections: Vec<Range<usize>>,
}

impl Snapshot {
    /// 选区来自调用时的编辑器，不能在弹窗关闭后使用新文档解释旧坐标。
    fn read(editor: &TextEditor) -> Result<Self, Error> {
        let document = editor.document()?;
        let selections = selection_spans(&document.text, &editor.selections()?)
            .ok_or_else(|| Error::Invalid("invalid selection coordinates".into()))?;
        Ok(Self {
            path: editor.path(),
            language: editor.language().trim().to_ascii_lowercase(),
            document,
            selections,
        })
    }

    /// 用户指定 never 时绝不跨连字符；auto 在代码里只放行刚生成的词和引号内的词。
    fn caret_span(&self, at: usize, policy: HyphenInWord, recent: &RecentEdits) -> Range<usize> {
        let text = &self.document.text;
        if let Some(span) = recent.at(self, at)
            && (policy != HyphenInWord::Never || !text[span.clone()].contains('-'))
        {
            return span;
        }
        if policy == HyphenInWord::Never {
            return word_range(text, at, false);
        }
        let candidate = word_range(text, at, true);
        if policy.includes_hyphen(&self.language)
            || !text[candidate.clone()].contains('-')
            || is_quoted(text, &candidate)
        {
            return candidate;
        }
        word_range(text, at, false)
    }

    /// 先展开光标再合并范围，批量命令只处理非空显式选区。
    fn regions(
        &self,
        command: Command,
        config: &PluginConfig,
        recent: &RecentEdits,
    ) -> Vec<Range<usize>> {
        let spans = self
            .selections
            .iter()
            .map(|span| {
                if span.is_empty() && !matches!(command, Command::Batch) {
                    self.caret_span(span.start, config.hyphen_in_word, recent)
                } else {
                    span.clone()
                }
            })
            .collect();
        merge(spans)
    }

    /// 选择器和实际编辑共用候选范围，避免预览通过而提交时解释为另一类文本。
    fn tokens(
        &self,
        regions: &[Range<usize>],
        config: &PluginConfig,
        recent: &RecentEdits,
    ) -> Vec<Range<usize>> {
        let text = &self.document.text;
        let compound = is_hyphen_friendly_language(&self.language);
        let mut tokens = Vec::new();
        let mut skipped = 0;
        for region in regions {
            let mut line_start = region.start;
            for line in text[region.clone()].split_inclusive('\n') {
                let trimmed = line.trim();
                let start = line_start + line.len() - line.trim_start().len();
                line_start += line.len();
                if trimmed.is_empty() {
                    continue;
                }
                let (prefix, core, _) = if config.preserve_wrappers {
                    strip_wrappers(trimmed)
                } else {
                    ("", trimmed, "")
                };
                let start = start + prefix.len();
                let span = start..start + core.len();
                // 代码里不能把 return value、obj.field 或 a-b 当作英文短语。
                let named = compound
                    || is_quoted(text, &span)
                    || recent.at(self, start).as_ref() == Some(&span);
                if !is_convertible_text(core, named, named)
                    || touches_unicode(text, &span)
                    || (!named
                        && (core.as_bytes()[0].is_ascii_digit()
                            || (core.contains('-')
                                && config.hyphen_in_word != HyphenInWord::Always)))
                {
                    skipped += 1;
                    continue;
                }
                tokens.push(span);
            }
        }
        if skipped > 0 {
            log(format!(
                "OiCamelCase: left {skipped} line(s) unchanged (not a plain identifier)"
            ));
        }
        tokens
    }
}

/// 读取快照并执行一次命令，失败时沿用插件的日志反馈策略。
pub(crate) fn run(
    editor: &TextEditor,
    command: Command,
    config: &PluginConfig,
    recent: &mut RecentEdits,
) {
    let result = Snapshot::read(editor)
        .and_then(|snapshot| execute(editor, &snapshot, command, config, recent));
    match result {
        Ok(()) => {}
        Err(Error::Stale) => {
            *recent = RecentEdits::default();
            notify_or_log_skip(
                config,
                if is_zh_locale() {
                    "文档已改变，请重新选择并执行命令"
                } else {
                    "document changed; reselect the text and try again"
                },
            );
        }
        Err(Error::Invalid(reason))
            if reason == EDIT_LIMIT
                || reason == "edits too large"
                || reason == "more than 10000 edits" =>
        {
            log(format!("OiCamelCase: {reason}"));
            // 超限属于整次写入失败。即使关闭普通跳过提示，也要告知用户原文未变。
            let body = if is_zh_locale() {
                "本次编辑超过 8 MiB 或 10,000 处的限制，未修改原文。请缩小选区后重试。"
            } else {
                "This edit exceeds 8 MiB or 10,000 edits. Nothing was changed. Select a smaller range and retry."
            };
            host::notify(NotificationLevel::Warning, "OiCamelCase", body);
        }
        Err(error) => log(format!("OiCamelCase: command failed: {error}")),
    }
}

/// 用同一版本提交所有变更。Stale 必须直接向上传递，禁止重试旧坐标。
fn execute(
    editor: &TextEditor,
    snapshot: &Snapshot,
    command: Command,
    config: &PluginConfig,
    recent: &mut RecentEdits,
) -> Result<(), Error> {
    let regions = snapshot.regions(command, config, recent);
    if matches!(command, Command::Batch) {
        return run_batch(editor, snapshot, &regions, config, recent);
    }
    let tokens = snapshot.tokens(&regions, config, recent);
    if tokens.is_empty() {
        notify_or_log_skip(config, "no convertible identifier found");
        return Ok(());
    }
    let text = &snapshot.document.text;
    let converter = Converter::new(&config.convert);
    let action = match command {
        Command::Cycle(direction) => TransformAction::Cycle(direction),
        Command::ToStyle(style) => TransformAction::ToStyle(style),
        Command::Pick => {
            // 优先以带数字的目标作为样本，避免首行不含数字时漏掉其他行的数字模式。
            let sample = tokens
                .iter()
                .map(|span| &text[span.clone()])
                .find(|value| value.bytes().any(|b| b.is_ascii_digit()))
                .unwrap_or(&text[tokens[0].clone()]);
            let Some(variant) = pick_variant(sample, &converter, tokens.len() > 1)? else {
                return Ok(());
            };
            TransformAction::Exact(variant)
        }
        Command::Batch => unreachable!("batch conversion handled separately"),
    };
    let changes = convert_tokens(snapshot, tokens, action, &converter);
    if !changes.is_empty() {
        if Language::from_id(&snapshot.language) == Some(Language::Json)
            && let Err(reason) = batch::validate_json_edits(text, &changes)
        {
            notify_or_log_skip(config, reason);
            return Ok(());
        }
        // 宿主仅接受最多 1000 个选区。超过该范围时继续按区域聚合，避免拆分超出编辑上限。
        let selections = if snapshot.selections.len() <= 1000 {
            snapshot.selections.as_slice()
        } else {
            &[]
        };
        let version = commit_edits(editor, &snapshot.document, &regions, &changes, selections)?;
        // 文本编辑已经保留重做边界，仍显式同步当前光标及混合选区的顺序。
        // 写入已成功，恢复光标失败也不能重试写入或重复产生撤销记录。
        if selections.iter().any(Range::is_empty) {
            let ranges = mapped_selections(text, selections, &changes);
            if let Err(error) = editor.set_selections(&ranges) {
                log(format!("OiCamelCase: unable to restore carets: {error}"));
            }
        }
        recent.remember(&snapshot.path, version, changes);
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum TransformAction {
    Cycle(Direction),
    ToStyle(Style),
    Exact(Variant),
}

/// 逐词转换，原样结果不会产生空编辑或多余撤销记录。
fn convert_tokens(
    snapshot: &Snapshot,
    tokens: Vec<Range<usize>>,
    action: TransformAction,
    converter: &Converter<'_>,
) -> Vec<Replacement> {
    let text = &snapshot.document.text;
    tokens
        .into_iter()
        .filter_map(|span| {
            let source = &text[span.clone()];
            let new = match action {
                TransformAction::Cycle(direction) => converter.cycle(source, direction, None)?.0,
                TransformAction::ToStyle(style) => converter.to_style(source, style)?.0,
                TransformAction::Exact(variant) => converter.exact(source, variant),
            };
            // 单词命令尊重用户指定的拼写，只有批量扫描才区分关键字和普通名称。
            (new != source).then_some((span, new))
        })
        .collect()
}

/// 根据命令触发时的选区保留光标边界。所有片段共用一次版本检查和一次撤销记录。
/// 成功时返回实际文档版本，范围无效或版本过期时不重试。
fn commit_edits(
    editor: &TextEditor,
    document: &Document,
    regions: &[Range<usize>],
    changes: &[Replacement],
    selections: &[Range<usize>],
) -> Result<u64, Error> {
    let edits = build_edits(&document.text, regions, changes, selections)?;
    editor.apply_edits(document.version, &edits)
}

/// 批量命令按文档语法筛选标识符，提示数量以合并选区后的真实变更为准。
fn run_batch(
    editor: &TextEditor,
    snapshot: &Snapshot,
    regions: &[Range<usize>],
    config: &PluginConfig,
    recent: &mut RecentEdits,
) -> Result<(), Error> {
    if regions.is_empty() {
        notify_or_log_skip(config, "select a block of code or text first");
        return Ok(());
    }
    let Some(language) = Language::from_id(&snapshot.language) else {
        notify_or_log_skip(config, "unsupported language for safe batch conversion");
        return Ok(());
    };
    let converter = Converter::new(&config.convert);
    let items: Vec<_> = Style::ALL
        .iter()
        .filter(|&&style| language.supports(style))
        .map(|&style| {
            let example = converter.exact(
                "userName",
                Variant {
                    style,
                    digit: DigitMode::Split,
                },
            );
            PickItem::new(style.key(), style.label()).description(&example)
        })
        .collect();
    let title = if is_zh_locale() {
        "OiCamelCase：批量转换选区内标识符为"
    } else {
        "OiCamelCase: Convert Identifiers in Selection to"
    };
    let Some(key) = host::pick(title, &items)? else {
        return Ok(());
    };
    let target =
        Style::from_key(&key).ok_or_else(|| Error::Invalid("unknown naming style".into()))?;
    let changes = match batch::replacements(
        &snapshot.document.text,
        regions,
        language,
        target,
        &converter,
        config.hyphen_in_word.includes_hyphen(&snapshot.language),
    ) {
        Ok(changes) => changes,
        Err(reason) => {
            notify_or_log_skip(config, reason);
            return Ok(());
        }
    };
    if changes.is_empty() {
        notify_or_log_skip(config, "no identifiers needed conversion in selection");
        return Ok(());
    }
    commit_edits(editor, &snapshot.document, regions, &changes, &[])?;
    *recent = RecentEdits::default();
    if config.notify_on_skip {
        let count = changes.len();
        let body = if is_zh_locale() {
            format!("已将 {count} 个标识符转换为 {}", target.label())
        } else {
            format!("Converted {count} identifier(s) to {}", target.label())
        };
        host::notify(NotificationLevel::Info, "OiCamelCase", &body);
    }
    Ok(())
}

/// 返回用户选择的样式和数字模式。取消选择不会执行任何编辑。
fn pick_variant(
    sample: &str,
    converter: &Converter<'_>,
    multi: bool,
) -> Result<Option<Variant>, Error> {
    let previews = converter.previews(sample, multi);
    let has_digits = sample.bytes().any(|b| b.is_ascii_digit());
    let zh = is_zh_locale();
    let items: Vec<_> = previews
        .iter()
        .map(|(rendered, variant)| {
            let key = format!("{}:{}", variant.style.key(), variant.digit.key());
            let mut desc = if has_digits {
                format!("{} ({})", variant.style.label(), variant.digit.key())
            } else {
                variant.style.label().to_owned()
            };
            if !multi && rendered == sample {
                desc.push_str(if zh { " · 当前" } else { " · current" });
            }
            PickItem::new(&key, rendered).description(&desc)
        })
        .collect();
    let title = if zh {
        "OiCamelCase：选择目标命名风格"
    } else {
        "OiCamelCase: Pick Naming Style"
    };
    let Some(chosen) = host::pick(title, &items)? else {
        return Ok(None);
    };
    Ok(items
        .iter()
        .position(|item| item.key == chosen)
        .map(|i| previews[i].1))
}

/// Strips outer trailing punctuation (`,`, `;`, `:`) and matched pairs of quotes
/// or brackets around a single identifier selection, e.g. `"user_name",` ->
/// `("\"", "user_name", "\",")`.
pub(crate) fn strip_wrappers(text: &str) -> (&str, &str, &str) {
    let mut start = 0usize;
    let mut end = text.len();

    // Peel common trailing statement/list punctuation first so `"user_name",`
    // exposes the matching quotes inside.
    while end > start && matches!(text.as_bytes()[end - 1], b',' | b';' | b':') {
        end -= 1;
    }

    // Peel matching quote/bracket pairs around the core.
    while end >= start + 2 {
        let first = text.as_bytes()[start];
        let last = text.as_bytes()[end - 1];
        let matched = matches!(
            (first, last),
            (b'"', b'"')
                | (b'\'', b'\'')
                | (b'`', b'`')
                | (b'(', b')')
                | (b'[', b']')
                | (b'{', b'}')
                | (b'<', b'>')
        );
        if matched {
            start += 1;
            end -= 1;
        } else {
            break;
        }
    }

    (&text[..start], &text[start..end], &text[end..])
}

/// 按宿主界面语言选择通知文案。
pub(crate) fn is_zh_locale() -> bool {
    host::locale().to_ascii_lowercase().starts_with("zh")
}

/// 记录跳过原因，只在用户开启反馈时显示通知。
fn notify_or_log_skip(config: &PluginConfig, detail: &str) {
    log(format!("OiCamelCase: {detail}"));
    if config.notify_on_skip {
        let body = if is_zh_locale() {
            let detail = match detail {
                "no convertible identifier found" => "没有找到可转换的标识符",
                "select a block of code or text first" => "请先选中代码或文本",
                "unsupported language for safe batch conversion" => "当前语言暂不支持批量转换",
                "no identifiers needed conversion in selection" => "选区内没有需要转换的标识符",
                "duplicate JSON key after conversion" => "转换后同一对象中存在重复的 JSON 键",
                "cannot edit escaped JSON keys" => "不转换含转义字符的 JSON 键",
                "edit outside a JSON string" => "仅支持编辑 JSON 引号内的名称",
                "cannot edit a JSON escape" => "选区包含 JSON 转义，请单独选中要转换的单词",
                "ambiguous SQL escape" => "无法确定 SQL 反斜杠的转义规则，已保留原文",
                "ambiguous SQL brackets" => "无法确定 SQL 的方括号是引用名还是数组，已保留原文",
                "different SQL names would collide" => "转换后不同 SQL 名称会重名，已保留原文",
                "ambiguous script slash" => "无法确定脚本中的斜杠是除号还是正则表达式",
                "unterminated SQL parameter" => "SQL 参数占位符未闭合",
                "unterminated literal" => "字符串、注释或正则表达式未闭合",
                "unterminated JSON string" => "JSON 字符串没有闭合",
                "the chosen style is not a valid identifier in this language" => {
                    "当前语言不支持此标识符风格"
                }
                _ => detail,
            };
            format!("未执行转换：{detail}")
        } else {
            format!("No changes applied: {detail}")
        };
        host::notify(NotificationLevel::Info, "OiCamelCase", &body);
    }
}

/// 只记录诊断信息，不输出用户文档内容。
fn log(message: impl AsRef<str>) {
    host::log(LogLevel::Warn, message.as_ref());
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::{Position, Range as EditorRange, mock::MockHost};

    #[test]
    fn stale_snapshot_never_retries_on_the_new_document() {
        for (command, answer) in [
            (Command::Cycle(Direction::Forward), None),
            (Command::ToStyle(Style::Camel), None),
            (Command::Pick, Some("camel:split")),
            (Command::Batch, Some("camel")),
        ] {
            let host = MockHost::install();
            host.open_editor("A.java", "java", "user_id", &[(0, 0, 0, 7)]);
            let editor = host.invocation().editor().unwrap();
            let snapshot = Snapshot::read(&editor).unwrap();
            if let Some(key) = answer {
                host.answer_next_prompt(Some(&[key]));
            }
            // 模拟在确认预览或提交前，另一个编辑把新内容插入了原来的坐标。
            editor
                .apply_edits(
                    snapshot.document.version,
                    &[openidea_plugin::TextEdit {
                        range: EditorRange::default(),
                        text: "team_id\n".into(),
                    }],
                )
                .unwrap();
            let mut recent = RecentEdits::default();
            let result = execute(
                &editor,
                &snapshot,
                command,
                &PluginConfig::default(),
                &mut recent,
            );
            assert!(matches!(result, Err(Error::Stale)));
            assert_eq!(host.editor_text(), "team_id\nuser_id");
            assert_eq!(host.editor_version(), 2);
            assert!(recent.words.is_empty());
        }
    }

    /// 使用真实命令处理选区，日志、换行和编辑内容一起验证。
    fn transform_text(input: &str, command: Command, config: &PluginConfig) -> Outcome {
        let host = MockHost::install();
        let end = openidea_plugin::text::position(input, input.len());
        host.open_editor("A.java", "java", input, &[(0, 0, end.line, end.character)]);
        let editor = host.invocation().editor().unwrap();
        let snapshot = Snapshot::read(&editor).unwrap();
        let mut recent = RecentEdits::default();
        let regions = snapshot.regions(command, config, &recent);
        let tokens = snapshot.tokens(&regions, config, &recent);
        let skipped = input.lines().filter(|line| !line.trim().is_empty()).count() - tokens.len();
        execute(&editor, &snapshot, command, config, &mut recent).unwrap();
        Outcome {
            text: host.editor_text(),
            updates: tokens,
            skipped,
        }
    }

    struct Outcome {
        text: String,
        updates: Vec<Range<usize>>,
        skipped: usize,
    }

    /// 通过编辑器实际的 UTF-16 坐标换算验证取词范围。
    fn caret_range(text: &str, at: EditorRange, include_hyphen: bool) -> EditorRange {
        let offset = selection_spans(text, &[at]).unwrap()[0].start;
        let bytes = word_range(text, offset, include_hyphen);
        EditorRange::new(
            openidea_plugin::text::position(text, bytes.start),
            openidea_plugin::text::position(text, bytes.end),
        )
    }

    #[test]
    fn preserves_indentation_line_endings_and_independent_styles() {
        let config = PluginConfig::default();
        let result = transform_text(
            "    user_name\n    createTime",
            Command::Cycle(Direction::Forward),
            &config,
        );
        assert_eq!(result.text, "    USER_NAME\n    CreateTime");
        assert_eq!(result.updates.len(), 2);
        assert_eq!(result.skipped, 0);

        let result = transform_text(
            "    user_name\r\n    createTime\r\n",
            Command::Cycle(Direction::Forward),
            &config,
        );
        assert_eq!(result.text, "    USER_NAME\r\n    CreateTime\r\n");
    }

    #[test]
    fn wrapper_stripping_preserves_quotes_and_trailing_punctuation() {
        assert_eq!(strip_wrappers("\"user_name\","), ("\"", "user_name", "\","));
        assert_eq!(strip_wrappers("user_name;"), ("", "user_name", ";"));
        assert_eq!(
            strip_wrappers("(`createTime`):"),
            ("(`", "createTime", "`):")
        );

        let config = PluginConfig::default();
        let result = transform_text(
            "\"user_name\",\n'createTime';",
            Command::Cycle(Direction::Forward),
            &config,
        );
        assert_eq!(result.text, "\"USER_NAME\",\n'CreateTime';");

        // When preserve_wrappers is disabled, trailing semicolons are skipped (0.1.0 strict mode).
        let strict = PluginConfig {
            preserve_wrappers: false,
            ..PluginConfig::default()
        };
        let result = transform_text(
            "user_name;\nuser_name",
            Command::Cycle(Direction::Forward),
            &strict,
        );
        assert_eq!(result.text, "user_name;\nUSER_NAME");
        assert_eq!(result.skipped, 1);
    }

    #[test]
    fn leaves_complex_code_lines_alone() {
        let config = PluginConfig::default();
        let result = transform_text(
            "String user_name = \"foo\";\nuser_name",
            Command::Cycle(Direction::Forward),
            &config,
        );
        assert_eq!(result.text, "String user_name = \"foo\";\nUSER_NAME");
        assert_eq!(result.skipped, 1);
        assert_eq!(result.updates.len(), 1);
    }

    #[test]
    fn keeps_blank_lines() {
        let config = PluginConfig::default();
        let result = transform_text(
            "   \n\nuser_name\n",
            Command::Cycle(Direction::Forward),
            &config,
        );
        assert_eq!(result.text, "   \n\nUSER_NAME\n");
    }

    #[test]
    fn word_under_caret_respects_dots_spaces_and_hyphen_policy() {
        let text = "foo.bar user-name user_name";
        assert_eq!(
            caret_range(
                text,
                EditorRange::new(Position::new(0, 5), Position::new(0, 5)),
                true
            ),
            EditorRange::new(Position::new(0, 4), Position::new(0, 7))
        );
        assert_eq!(
            caret_range(
                text,
                EditorRange::new(Position::new(0, 10), Position::new(0, 10)),
                true
            ),
            EditorRange::new(Position::new(0, 8), Position::new(0, 17))
        );
        // Without hyphens (e.g. Java/Rust), `user-name` stops at `-`.
        assert_eq!(
            caret_range(
                text,
                EditorRange::new(Position::new(0, 10), Position::new(0, 10)),
                false
            ),
            EditorRange::new(Position::new(0, 8), Position::new(0, 12))
        );
        assert_eq!(
            caret_range(
                text,
                EditorRange::new(Position::new(0, 18), Position::new(0, 18)),
                false
            ),
            EditorRange::new(Position::new(0, 18), Position::new(0, 27))
        );
        assert_eq!(
            caret_range(
                "...",
                EditorRange::new(Position::new(0, 1), Position::new(0, 1)),
                true
            ),
            EditorRange::new(Position::new(0, 1), Position::new(0, 1))
        );
    }
}
