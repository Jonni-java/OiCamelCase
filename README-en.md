# OiCamelCase Help

> Made by SunCall · Website: [suncall.net](https://suncall.net)

OiCamelCase is a naming-style cycling plugin for OpenIDEA: it cycles the identifier under the caret — or the selected text — through **camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case**, one step per key press. Identifiers with digits also pass through three digit modes.

- Made by: SunCall
- Website: [suncall.net](https://suncall.net)
- Source: [github.com/Jonni-java/OiCamelCase](https://github.com/Jonni-java/OiCamelCase)
- Mirror (Gitee): [gitee.com/jonniyang/oi-camel-case](https://gitee.com/jonniyang/oi-camel-case.git)
- Mirror (GitCode): [gitcode.com/J_onni/OiCamelCase](https://gitcode.com/J_onni/OiCamelCase.git)
- License: Apache-2.0
- Version: 0.1.0
- Platform: OpenIDEA only — not for JetBrains IDEA

## 1. What it solves

The same concept in Java backend code lives under several naming styles: a database column is `user_name`, the Java field is `userName`, the constant is `USER_NAME`, the REST path is `user-name`. Rewriting them by hand is error-prone, easily misses a letter or a capital, and leaves several undo steps behind.

OiCamelCase turns that into one key press: select the text or put the caret on the word, press the shortcut, and the naming style advances by one.

## 2. Features

### 2.1 Five base styles

| Style | Example |
|---|---|
| camelCase | `userName` |
| PascalCase | `UserName` |
| snake_case | `user_name` |
| SCREAMING_SNAKE_CASE | `USER_NAME` |
| kebab-case | `user-name` |

### 2.2 Three digit modes

A digit run is a contiguous ASCII digit sequence such as `2` or `64`. Every style renders digits three ways:

| Mode | Rule | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| split | the digits become their own segment | `user_2_name` | `base_64` | `HTTP_2` |
| previous | the digits stick to the preceding word | `user2_name` | `base64` | `HTTP2` |
| next | the digits stick to the following word | `user_2name` | `base_64` | `HTTP_2` |

Trailing digits have no following word, so `next` gives the same result as `split`.

### 2.3 The full cycle

Five styles × three digit modes = 15 logical steps, ordered split → previous → next within each style. Starting from `user2Name`, pressing the shortcut repeatedly walks through 11 visible forms (steps equal to the current text are skipped):

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

Text without digits has five visible forms:

```text
userName → UserName → user_name → USER_NAME → user-name → userName …
```

## 3. Installation

Any of these:

1. **Marketplace**: Settings › Plugins › Marketplace, search for OiCamelCase, install and allow `editor.read` / `editor.write` when asked.
2. **Package file**: Settings › Plugins gear menu → Install Plugin from Package File…, pick `suncall.oi.camelcase-0.1.0.oiplugin`.
3. **Local folder**: Settings › Plugins gear menu → Install Plugin from Disk…, pick the project folder containing `plugin.toml` (an unsigned package shows a warning).

Requires OpenIDEA 1.18 or newer.

## 4. Usage

### 4.1 Shortcut

| Platform | Default key |
|---|---|
| Windows / Linux | `Shift+Alt+U` |
| macOS | `Shift+Option+U` |

Rebind it in Settings › Keymap (search for `OiCamelCase`), or run `OiCamelCase: Cycle Naming Style` from Find Action (macOS `⌘⇧A`, Windows/Linux `Ctrl+Shift+A`).

### 4.2 Caret word and selections

- **No selection**: the word under the caret is used. Word characters are ASCII letters, digits, `_` and `-`; `.` is not one of them, so with the caret in `foo.bar` only `bar` is converted.
- **With a selection**: only the selected text is processed.

### 4.3 Multi-line and multiple cursors

- A multi-line selection advances line by line: each line detects its own style, and line count, indentation and `\n` / `\r\n` are preserved.
- Only the trimmed core of each line is converted; a line containing semicolons, equals signs or quotes is left as it is.
- Multiple cursors and selections are supported, each advancing independently; overlapping selections are applied once.

### 4.4 Undo

All edits of one command are committed as a single edit, so one `⌘Z` / `Ctrl+Z` reverts the whole command.

## 5. Text that is left untouched

The following are kept as they are, with only a warning in the IDE log — never an error dialog:

- digits only, e.g. `123`
- CJK or other non-ASCII letters, e.g. `用户名`
- punctuation, spaces, brackets or quotes, e.g. `user_name;`
- mixed separators, e.g. `user-_name`
- no word under the caret, or no focused editor

This is deliberate: the plugin would rather do nothing than swallow a character from your code.

## 6. Single words and acronyms

- For a single word (`user`) the camel, snake and kebab forms are identical, so the visible cycle is `user → User → USER → …`; fewer than five forms is ambiguity in the text itself.
- Acronyms are tokenised correctly: `HTTPUrl` becomes `http_url` in snake_case (never `hTTPUrl`), `XMLParser` becomes `xml_parser`.

## 7. Troubleshooting

| Symptom | What to do |
|---|---|
| Not in the marketplace | Make sure the IDE is 1.18+; the index updates with a delay, try Rescan Plugins in the Plugins gear menu |
| Shortcut does nothing | It may be taken by the system or another plugin — rebind it in Keymap; make sure the caret is in an editable editor |
| Text unchanged | It falls under section 5; look for the matching warning in the log |
| Installed but not loaded | Open Help › Show Log, and confirm `editor.read` / `editor.write` were granted |
| Changes not picked up | When loaded from a development folder, run Reload Plugins from Find Action |

Logs: **Help › Show Log in Finder / Explorer / Files**; plugin output is prefixed with `suncall.oi.camelcase`.

## 8. Feedback and license

- Questions and issues: [github.com/Jonni-java/OiCamelCase/issues](https://github.com/Jonni-java/OiCamelCase/issues)
- Author's website: [suncall.net](https://suncall.net)
- Open source under Apache-2.0; see `LICENSE` at the repository root
