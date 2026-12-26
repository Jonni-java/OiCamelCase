# ⚠️ Keyboard shortcuts changed in 0.2.0

**Forward `Shift+Alt+N` · Backward `Shift+Alt+B` · Preview `Shift+Alt+K`**

Use Option instead of Alt on macOS. **The old `Shift+Alt+U` still cycles forward when free.** Your personal bindings take priority.

> **Restore the new N / B / K defaults**
> Open Settings → Keymap, search for `OiCamelCase`, right-click a customized forward, backward or preview command, select **Reset Shortcuts** and apply the change. You can remove the separate legacy U binding independently.
>
> **Prefer the old keys?**
> Remove `Shift+Alt+U` from `Cycle Identifier Case` first. The legacy shortcut works as soon as U is free. To assign U directly to Cycle, remove it from the legacy command first.

A one-time notice appears on first use of 0.2.0. Private storage records only the version of this notice. OiCamelCase leaves your keymap unchanged.

---

## 0.2.0 — Major Feature Upgrade & Bug Fixes

### New features
- **Nine naming styles**: Added `dot.case` (`user.name`), `Train-Case` (`User-Name`), `space case` (`user name`), and `Title Case` (`User Name`). The default cycle remains the original 5 styles for 0.1.0 compatibility and can be customized in Settings.
- **Cycle backward**  Use `反向循环命名风格 (Backward)` (command ID `cycle-backward`) to move back one step in the cycle. Press `Shift+Alt+B` on Windows or Linux, or `Shift+Option+B` on macOS.
- **Live-preview style picker**: Added live-preview naming style picker (`Shift+Alt+K` / macOS `Shift+Option+K`) showing real-time converted previews for every style and digit mode.
- **Nine direct conversion commands**: Convert directly to any style via the editor context submenu, Find Action, or custom keybindings.
- **Batch convert identifiers in selection**: JSON and JSONC convert only unescaped keys and cancel on duplicate keys. SQL and supported code languages offer four identifier styles and skip recognized keywords, strings, numbers, comments and operators.
- **Editor context submenu**: The 13 primary commands are grouped under a single **`OiCamelCase ▸`** submenu in the editor right-click menu.
- **Native plugin settings** (Settings › Plugins › OiCamelCase):
  - Custom cycle styles and order (`cycleStyles`, dropdown picker with reorder and automatic runtime deduplication)
  - Digit handling mode: `cycle` (default, 0.1.0 compatible), `split`, `previous`, or `next` (`digitMode`)
  - Preserve leading/trailing underscores (`preserveAffixes`, on by default)
  - Preserve surrounding quotes, brackets, and trailing `;`/`,`/`:` in selections (`preserveWrappers`, on by default)
  - Custom protected words / acronyms (`protectedWords`, e.g. `MySQL`, `OAuth`, `iOS`, `GraphQL`)
  - Configurable hyphen word expansion (`hyphenInWord`: `auto` by default, optional `always` or `never`)
  - Optional info notification on skip or batch conversion (`notifyOnSkip`, off by default)

### Bug fixes
- Check each SQL statement for column name collisions, including names outside the selection and quoted identifiers the plugin recognizes. Cancel the batch if a collision is detected. You can convert aliases independently and change function and parameter names. The plugin recognizes MyBatis placeholders such as `#{user_id}` and `${user_id}` and continues processing fields on the same line.
- Improve recognition of Rust ranges, hexadecimal arithmetic and script line breaks.
- Use consistent spelling in direct commands, preview and batch conversion. Repeating a target style keeps the same spelling for initials and protected words.
- Skip large unchanged spans. If a single edit would still exceed 8 MiB or 10,000 changes, cancel the whole operation and ask for a smaller selection.
- All conversion commands check for JSON and JSONC key collisions within each object. Separate objects may share field names.
- Ordinary commands protect JSON escapes and unquoted literals. SQL batches use dialect-specific quoting rules, preserve strings in PostgreSQL arrays and stop when the plugin detects ambiguous quoting or brackets.
- Distinguish script division from regular expressions and Rust lifetimes from characters. Preserve nested comments in Kotlin and Scala.
- Cycle, direct and preview commands can convert a selected keyword or type name. Batch conversion in source code includes selected types, members, function names, imports and parameters. Matching names outside the selection do not block conversion and stay unchanged.
- Carets follow the original characters. Protected words regain their configured spelling in names such as `MySQLClient` and `getMySQLClient`.
- **Deduplicated cycle ring for single words & trailing digits**: `user` now cycles cleanly through `user → User → USER → user`, and `base64` no longer bounces back and forth between `base_64` and `base64`.
- **Preserved leading/trailing underscores**: Identifiers like `_userName` and `__init__` keep their outer underscores instead of losing them.
- Protect subtraction and decrement operators by default. Enforce `never` even in quotes. Resume a compound name only when the document, version, range and content match the previous edit.
- Keep distinct style and digit options for multiple targets. Count actual replacements after merging overlapping selections. Preserve trailing digit attachment in direct conversions.
- Use the same snapshot for preview and submission. Cancel on version conflicts to avoid applying stale coordinates.
- Reuse protected words and tokenization and reduce repeated coordinate scans. Requires OpenIDEA plugin API 1.19 or a later 1.x API.
- **Documentation typo fix**: Fixed missing underscore in `USER_2NAME` in the README cycle diagram.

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
