# OiCamelCase

Cycles the identifier under the caret (or the selected text) through **camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case**, one step per key press.

- Identifiers with digits also pass through **three digit modes** — `user_2_name`, `user2_name`, `user_2name` — 15 steps in all.
- A step whose result equals the current text is skipped, so fewer than 15 forms are usually visible.
- With no selection the word under the caret is used; a multi-line selection is converted line by line, keeping indentation and line endings.
- One command is a single undo step.

**Shortcut**: `Shift+Alt+U` on Windows/Linux, `Shift+Option+U` on macOS; rebindable in the keymap.

**Author's website**: SunCall — [suncall.net](https://suncall.net)

**Limitations**: OpenIDEA only, not JetBrains IDEA. Pure digits, CJK and non-identifier text are left untouched with a warning in the log. v1 does not convert whole blocks of code.
