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

## OiCamelCase

Cycle and convert the identifier under the caret (or selected text) across **camelCase, PascalCase, snake_case, SCREAMING_SNAKE_CASE, kebab-case, dot.case, Train-Case, space case, and Title Case**.

- **Forward & backward cycling**: `Shift+Alt+N` (`Shift+Option+N` on macOS) steps forward, `Shift+Alt+B` (`Shift+Option+B` on macOS) steps backward. The default cycle keeps the classic 5 styles and 3 digit modes while deduplicating repeated forms within a cycle.
- **Configurable settings**: Customize cycle styles & order, digit handling (`cycle` / `split` / `previous` / `next`), underscore affix preservation, selection wrapper preservation, protected words (`MySQL`, `OAuth`, `iOS`), and language-aware hyphen word expansion under **Settings › Plugins › OiCamelCase**.
- **Direct conversion & live preview**: Includes a live-preview **Pick Naming Style…** menu, 9 direct style commands, editor context-menu entries, and batch conversion of recognized identifiers inside a code selection.
- **Single undo step**: Multi-line, multi-cursor, and batch edits are committed as one atomic undo step.

**Author's website**: SunCall — [suncall.net](https://suncall.net)

**Batch conversion**  Select a list or JSON and choose OiCamelCase → Convert Identifiers in Selection → camelCase. JSON and JSONC batches convert only unescaped keys. All commands prevent new duplicate keys within each object. Separate objects can share field names.

**Scope**  Requires OpenIDEA plugin API 1.19 or a later 1.x API. Cycle, direct and preview commands can convert a selected keyword or type name. In SQL and supported programming languages, the batch command offers four styles for complete identifiers in the selection. It skips recognized keywords, strings, numbers and comments. Function names, members, imports and parameters can all change. In SQL, the plugin cancels the batch if it detects a column name collision, ambiguous quoting or ambiguous brackets. References outside the selection stay unchanged. Use the IDE’s rename feature to update references together. Document version changes cancel the edit.

**Permissions**  `editor.read` reads the active document and selection. `editor.write` applies edits and restores carets. `storage` saves only the shortcut notice version, with no file contents or paths.
