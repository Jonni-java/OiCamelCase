# OiCamelCase Help

## ⚠️ Keyboard shortcuts changed in 0.2.0

**Forward `Shift+Alt+N` · Backward `Shift+Alt+B` · Preview `Shift+Alt+K`**

Use Option instead of Alt on macOS. **The old `Shift+Alt+U` still cycles forward when free.** Your personal bindings take priority.

> **Restore the new N / B / K defaults**
> Open Settings → Keymap, search for `OiCamelCase`, right-click a customized forward, backward or preview command, select **Reset Shortcuts** and apply the change. You can remove the separate legacy U binding independently.
>
> **Prefer the old keys?**
> Remove `Shift+Alt+U` from `Cycle Identifier Case` first. The legacy shortcut works as soon as U is free. To assign U directly to Cycle, remove it from the legacy command first.

A one-time notice appears on first use of 0.2.0. Private storage records only the version of this notice. OiCamelCase leaves your keymap unchanged.

If another command or plugin uses `Shift+Alt+B`, right-click in the editor and choose **OiCamelCase → 反向循环命名风格 (Backward)**. You can keep your current shortcuts.

---

> Made by SunCall · Website: [suncall.net](https://suncall.net)

OiCamelCase converts names in OpenIDEA. Place the caret on a name or select some text to change its naming style.

- Made by: SunCall
- Website: [suncall.net](https://suncall.net)
- Source: [github.com/Jonni-java/OiCamelCase](https://github.com/Jonni-java/OiCamelCase)
- Mirror (Gitee): [gitee.com/jonniyang/oi-camel-case](https://gitee.com/jonniyang/oi-camel-case.git)
- Mirror (GitCode): [gitcode.com/J_onni/OiCamelCase](https://gitcode.com/J_onni/OiCamelCase.git)
- License: Apache-2.0
- Version: 0.2.0
- Platform: OpenIDEA only — not for JetBrains IDEA

## Upgrading from 0.1.0 to 0.2.0

- **Nine styles, up from five.** The original five styles remain in the default cycle. Use `dot.case`, `Train-Case`, `space case` and `Title Case` directly or add them to the cycle in Settings.
- **Cycle backward, preview or convert directly.** Press `Shift+Alt+B` to step back or `Shift+Alt+K` to preview. Press Enter to apply or Esc to cancel. You can also choose a style from the editor context menu.
- **Convert multiple names in a selection.** For example, select an array of JSON objects to convert their keys to camelCase while keeping every value intact.
- **Customize conversion rules.** In Settings → Plugins → OiCamelCase, reorder the cycle, choose a fixed digit mode or protect names such as `MySQL`.

See the [changelog](docs/changelog.md) for more improvements and fixes.

## 1. What it solves

The same concept in backend and full-stack code lives under many naming styles: `user_name` in SQL, `userName` in Java/TS, `USER_NAME` for constants, `user-name` in REST routes, `user.name` in Spring properties, `User-Name` in HTTP headers, and `User Name` in UI labels. Rewriting them by hand is error-prone and clutters undo history.

OiCamelCase handles all of them with one key press or one selection, committed as a single undo step.

## 2. Features

### 2.1 Nine naming styles

The default cycle keeps the first 5 styles from 0.1.0. All 9 styles can be added to the cycle in Settings or invoked anytime via the picker and direct commands:

| Key | Style | Example | Typical use |
|---|---|---|---|
| `camel` | camelCase | `userName` | Variables, methods (default cycle) |
| `pascal` | PascalCase | `UserName` | Classes, components (default cycle) |
| `snake` | snake_case | `user_name` | DB columns, Python/Rust (default cycle) |
| `screaming_snake` | SCREAMING_SNAKE_CASE | `USER_NAME` | Constants, env vars (default cycle) |
| `kebab` | kebab-case | `user-name` | REST paths, CSS (default cycle) |
| `dot` | dot.case | `user.name` | Spring `application.yml` / properties |
| `train` | Train-Case | `User-Name` | HTTP headers (`X-Request-Id`) |
| `space` | space case | `user name` | Logs, comments, prose labels |
| `title` | Title Case | `User Name` | Enum display names, titles |

### 2.2 Three digit modes

A digit run is a contiguous ASCII digit sequence such as `2` or `64`:

| Mode | Rule | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| `split` | digits form their own segment | `user_2_name` | `base_64` | `HTTP_2` |
| `previous` | digits stick to the preceding word | `user2_name` | `base64` | `HTTP2` |
| `next` | digits stick to the following word | `user_2name` | `base_64` | `HTTP_2` |

In Settings, `digitMode` defaults to `cycle` (walks all 3 modes, compatible with 0.1.0), or can be fixed to `split`, `previous`, or `next` for one step per style.

### 2.3 Deduplicated cycle

With default settings, `user2Name` walks through 11 visible forms:

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER_2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

Duplicate forms within the same cycle are deduplicated cleanly:
- No digits: `userName → UserName → user_name → USER_NAME → user-name → userName`
- Single word: `user → User → USER → user`
- Trailing digits: `base64 → Base64 → base_64 → BASE_64 → BASE64 → base-64 → base64`

## 3. Installation

Any of these:

1. **Marketplace**: Settings › Plugins › Marketplace, search for OiCamelCase, install and allow `editor.read` / `editor.write` / `storage`.
2. **Package file**: Settings › Plugins gear menu → Install Plugin from Package File…, pick `suncall.oi.camelcase-0.2.0.oiplugin`.
3. **Local folder**: Settings › Plugins gear menu → Install Plugin from Disk…, pick the project folder containing `plugin.toml` (an unsigned package shows a warning).

Requires OpenIDEA with **plugin API 1.19** or a later 1.x API. The application uses its own version number.

## 4. Usage

### 4.1 Shortcuts & commands

| Command | Windows / Linux | macOS | Purpose |
|---|---|---|---|
| `Cycle` | `Shift+Alt+N` | `Shift+Option+N` | Step forward |
| `反向循环命名风格 (Backward)` | `Shift+Alt+B` | `Shift+Option+B` | Step backward |
| `Pick Naming Style…` | `Shift+Alt+K` | `Shift+Option+K` | Live-preview Quick Pick menu |
| `Convert Identifiers in Selection…` | — | — | Convert complete, recognized names in the selection |
| `Convert to <Style>` (9 commands) | — | — | Convert directly to a target style |

The 13 primary commands are grouped cleanly under the **`OiCamelCase ▸`** submenu in the editor right-click context menu, and can be bound in Settings › Keymap or invoked via Find Action (`⌘⇧A` / `Ctrl+Shift+A`).

**Permissions**  `editor.read` reads the active document and selection. `editor.write` applies edits and restores carets. `storage` saves only the shortcut notice version, with no file contents or paths.

### 4.2 Caret word, selections, and wrappers

- **Caret words** normally stop at dots, so a caret on `bar` in `foo.bar` converts only `bar`. The default `auto` protects subtraction in code. It recognizes hyphenated words in CSS, HTML, YAML, JSON, Markdown and paired quotes. Choosing `always` also joins `a-b` in code. Leading, trailing and repeated minus signs are preserved.
- **Consecutive conversions** recognize dots, spaces and hyphens in the previous result only at the same position and document version. The `never` setting always stops caret expansion at a hyphen, even inside quotes or after a conversion.
- **Code expressions** like `return userName;` and `this.userName` are skipped when selected as a whole. To convert phrases or dotted names, select them in plain text, configuration files or quotes.
- **Explicit selection** limits changes to the selected text. Cycle, direct and preview commands can convert a selected keyword or type name. For example, you can change Java’s `String` to `string`. By default, outer quotes, brackets and trailing `,`, `;` and `:` stay intact (e.g. `"user_name",` → `"USER_NAME",`).
- **Leading/trailing underscores**: Preserved by default (e.g. `_userName` → `_user_name`, `__init__` → `__INIT__`).

### 4.3 Multi-line, multiple cursors, and batch conversion

- Multi-line selections advance line by line while preserving indentation and `\n` / `\r\n`.
- Multiple cursors and selections advance independently; overlapping selections are applied once.
- Multi-target previews prefer a sample containing digits and keep different styles selectable even if they look identical on that sample.
- Run **Convert Identifiers in Selection…** to process complete identifiers. Overlapping selections count once. A document version change during preview or submission cancels the edit. Reselect the text to try again.
- All edits from one command commit as a **single undo step** (`⌘Z` / `Ctrl+Z`).

#### Batch conversion scope

| File type | Behavior |
|---|---|
| JSON / JSONC | Converts unescaped keys only. Preserves values and cancels the operation if duplicate keys would occur in an object. |
| SQL, Java, Kotlin, Scala, JavaScript, TypeScript, Python, Rust | Skips recognized keywords, comments, strings and numbers. Offers camelCase, PascalCase, snake_case and SCREAMING_SNAKE_CASE to avoid inserting dots, spaces or minus signs into code. |
| Plain text | Supports all nine target styles. Quoted text and comments are skipped. |
| Other languages | Skips the batch operation. Direct commands are available for individual names. |

For example, converting `SELECT user_id FROM sys_user WHERE status='IN_PROGRESS';` to camelCase yields `SELECT userId FROM sysUser WHERE status='IN_PROGRESS';`.

In plain text, converting a field list such as `user_id, order_no` to camelCase produces `userId, orderNo`. Repeated entries are allowed.

#### Convert JSON keys to camelCase in bulk

Select an object or array in a JSON or JSONC file, right-click in the editor and choose **OiCamelCase → Convert Identifiers in Selection… → camelCase**.

Before

```json
[{"user_id": 17, "display_name": "order_no", "paid_total": 7.00}]
```

After

```json
[{"userId": 17, "displayName": "order_no", "paidTotal": 7.00}]
```

The batch command converts only unescaped keys. The string value `"order_no"` and the number `7.00` stay exactly as written.

Separate objects in an array can each have a `userId`. If `user_id` would become a second `userId` in the same object, the entire operation is cancelled. The cycle, direct and preview commands also check sibling keys outside the selection. Enable `notifyOnSkip` to see the reason.

#### Selection and language rules

Ordinary commands leave JSON escape sequences and unquoted literals intact. If the caret word includes the `n` from `\n`, select the word after the escape explicitly.

**Source code**  The batch command processes complete identifiers in the selection, including type names, members, function names, imports and parameters. For example, converting `row.user_id = load_user()` to camelCase gives `row.userId = loadUser()`.

A matching name outside the selection does not block conversion. The plugin does not check for name collisions in source code or track references. References outside the selection and inside interpolated strings stay unchanged. Use the IDE’s rename feature to update references together.

Ordinary conversions try to keep each caret at the corresponding character. If OpenIDEA restricts plugins when opening standalone files, use a trusted project.

**Repeated commands and large selections**  Converting `user_i_d` to camelCase gives `userId`. With `MySQL` protected, `my_sql_client` becomes `mysqlClient`. Repeating the same command preserves these spellings. A collision with a sibling key cancels the entire edit.

Large selections omit unchanged outer text and can skip long gaps in a single undo step. If the remaining replacement text exceeds 8 MiB or 10,000 edits, the plugin keeps the original text and asks for a smaller selection even when `notifyOnSkip` is off.

**SQL**  You can convert an alias on its own or convert column, function and parameter names together. In SQL, converting `user_id = #{user_id}, order_no = ${order_no}` to camelCase gives `userId = #{userId}, orderNo = ${orderNo}`. Quoted text stays intact. The plugin cancels the batch if it detects that different column names in a statement would become identical. It checks names outside the selection and quoted identifiers it recognizes.

In generic SQL and MySQL, the plugin cancels the batch if it detects ambiguous brackets or a backslash that makes the closing quote unclear. It does not connect to the database or verify that columns exist. It can miss dialect-specific quoting and conflicts between aliases and column names. Check target columns, alias references and parameter bindings before running the SQL.

## 5. Settings (Settings › Plugins › OiCamelCase)

Supports both Global and per-Project overrides:

| Setting | Default | Description |
|---|---|---|
| `cycleStyles` | `["camelCase", "PascalCase", "snake_case", "SCREAMING_SNAKE_CASE", "kebab-case"]` | Ordered list of styles in the cycle (dropdown selection, reorderable; duplicates are automatically deduplicated at runtime) |
| `digitMode` | `"cycle"` | Digit mode strategy: `cycle`, `split`, `previous`, or `next` |
| `hyphenInWord` | `"auto"` | `auto` follows the language, `always` joins words across a single internal hyphen, `never` stops at hyphens |
| `preserveAffixes` | `true` | Keep leading/trailing `_` intact (`_userName` → `_user_name`) |
| `preserveWrappers` | `true` | Keep outer quotes/brackets and trailing `;`/`,`/`:` on explicit selections |
| `protectedWords` | `[]` | Restores configured spellings in names such as `MySQLClient` and `getMySQLClient`. The first word in lower camel case stays lowercase, as in `mysqlClient`. |
| `notifyOnSkip` | `false` | Notify on missing targets, version conflicts and batch results. Matching direct conversions stay silent |

## 6. Text that is left untouched

Standard cycle/direct commands skip the following (logged as Warn; optional notification when `notifyOnSkip` is enabled):

- digits only (`123`) or underscores only (`___`)
- CJK or other non-ASCII letters (`用户名`)
- complex statements with spaces/operators (`String user_name = "a";` — use **Convert Identifiers in Selection…** instead)
- mixed separators (`user-_name`)
- no word under the caret, or no focused editor

## 7. Troubleshooting

| Symptom | What to do |
|---|---|
| Not in the marketplace | Verify support for plugin API 1.19 or a later 1.x API. Try Rescan Plugins in the Plugins gear menu |
| The old U shortcut runs the built-in converter | Free the U shortcut from `Cycle Identifier Case` in Settings → Keymap, or use `Shift+Alt+N` |
| Caret on `a-b` subtraction in Java joins both sides | Check both global and project settings for an explicit `always` override. Choose `auto` or `never` to protect subtraction |
| Too many presses for digits | Set `digitMode` to `previous` (or `split` / `next`) in Settings |
| Installed but not loaded | Check Help › Show Log and confirm `editor.read` / `editor.write` / `storage` are granted |

Logs: **Help › Show Log in Finder / Explorer / Files**; plugin output is prefixed with `suncall.oi.camelcase`.

## 8. Feedback and license

- Questions and issues: [github.com/Jonni-java/OiCamelCase/issues](https://github.com/Jonni-java/OiCamelCase/issues)
- Author's website: [suncall.net](https://suncall.net)
- Open source under Apache-2.0; see `LICENSE` at the repository root
