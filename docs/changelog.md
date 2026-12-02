## 0.1.0 — First release

- **15-step naming cycle**: camelCase, PascalCase, snake_case, SCREAMING_SNAKE_CASE and kebab-case, each with the Split / Previous / Next digit modes, in a fixed order.
- **Three digit modes**: `user2Name` becomes `user_2_name` (Split), `user2_name` (Previous) and `user_2name` (Next); 11 visible forms in total with the styles.
- **Duplicates skipped**: a step whose result equals the current text is skipped, so `userName` has five forms and single words fewer.
- **Acronym and digit tokenisation**: `HTTPUrl` → `HTTP` + `Url`, `XMLParser` → `XML` + `Parser`, `user2Name` → `user` + `2` + `Name`, `base64` → `base` + `64`.
- **Caret word**: with no selection the word under the caret is used; `.` is not part of it, so `foo.bar` converts only `bar`.
- **Multiple cursors and selections**: each selection advances on its own; overlapping selections are applied once.
- **Multi-line selections**: converted line by line, preserving line count, indentation and `\r\n` line endings.
- **One undo step**: all edits of a command are committed as a single edit.
- **Stale document retry**: if the document changed after it was read, the command retries once, then gives up with a log entry instead of an error dialog.
- **Safe boundaries**: digits only, CJK, punctuation and mixed separators (e.g. `user-_name`) are left untouched with a warning; with no focused editor the command returns silently. No failure path shows an error dialog.
