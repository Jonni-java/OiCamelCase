# OiCamelCase Help

OiCamelCase is an OpenIDEA plugin made by SunCall. It cycles the identifier under the caret — or the selected text — through camelCase, PascalCase, snake_case, SCREAMING_SNAKE_CASE and kebab-case, one step per key press. Identifiers with digits also pass through three digit modes.

- Made by: SunCall
- Website: [suncall.net](https://suncall.net)
- License: Apache-2.0
- Source: <https://github.com/Jonni-java/OiCamelCase>

> OpenIDEA only — this plugin does not work in JetBrains IDEA. It is plain string processing: no syntax tree, no semantic analysis.

## 1. What it does

### 1.1 The problem

The same concept in Java code lives under several naming styles: a field `user_name`, a getter `getUserName()`, a constant `USER_NAME`, a URL parameter `user-name`. Rewriting them by hand is error-prone and leaves extra undo steps behind.

OiCamelCase turns that into one key press: select the text (or put the caret on the word) and press the shortcut; the naming style advances by one.

### 1.2 Five base styles

| Style | Example |
|---|---|
| camelCase | `userName` |
| PascalCase | `UserName` |
| snake_case | `user_name` |
| SCREAMING_SNAKE_CASE | `USER_NAME` |
| kebab-case | `user-name` |

### 1.3 Three digit modes

A digit run is a contiguous ASCII digit sequence such as `2` or `64`. Each style can render it three ways:

| Mode | Rule | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| split | the digits become their own segment | `user_2_name` | `base_64` | `HTTP_2` |
| previous | the digits stick to the preceding word | `user2_name` | `base64` | `HTTP2` |
| next | the digits stick to the following word | `user_2name` | `base_64` | `HTTP_2` |

Digits at the end have no following word, so `next` behaves like `split` there.

### 1.4 The full cycle

Five styles × three digit modes = 15 logical steps, ordered camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case, and split → previous → next within each style.

Starting from `user2Name`, pressing the shortcut walks through 11 visible forms (steps whose result equals the current text are skipped):

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

Text without digits has five visible forms; identifiers like `userName` never enter the digit modes.

## 2. Installation

Any of these:

1. **Marketplace**: Settings › Plugins › Marketplace, search for OiCamelCase, install and grant `editor.read` / `editor.write` when asked.
2. **Package file**: Settings › Plugins › gear menu › Install Plugin from Package File…, pick `suncall.oi.camelcase-0.1.0.oiplugin`.
3. **Development link** (no install): run `openidea-plugin link .` in the source directory; the plugin appears under Linked for development and needs Review Permissions… → Allow once.

Requires OpenIDEA 1.18 or newer (`engines.openidea = "^1.18"`).

## 3. Usage

### 3.1 Shortcut

| Platform | Default key |
|---|---|
| Windows / Linux | `Shift+Alt+U` |
| macOS | `Shift+Option+U` |

Rebind it in Settings › Keymap (search for `OiCamelCase`), or run `OiCamelCase: Cycle Naming Style` from Find Action (macOS `⌘⇧A`, Windows/Linux `Ctrl+Shift+A`).

### 3.2 Caret or selection

- **No selection**: the word under the caret is used. Word characters are ASCII letters, digits, `_` and `-`; `.` is not one of them, so with the caret in `foo.bar` only `bar` is converted.
- **With a selection**: only the selection is processed. A multi-line selection advances line by line; line count, indentation and `\n` / `\r\n` are preserved, and only the trimmed core of each line is converted.

Multiple cursors and multiple selections are supported; each one advances independently, and overlapping selections are applied once.

### 3.3 Undo

All edits of one command are committed as a single edit, so one `⌘Z` / `Ctrl+Z` reverts the whole command.

### 3.4 Left untouched

The following are never modified; a single Warn line goes to the IDE log instead:

- digits only, e.g. `123`
- CJK or other non-ASCII letters, e.g. `用户名`
- punctuation, spaces, brackets, quotes and other non-identifier characters
- mixed separators, e.g. `user-_name`
- no word under the caret, or no focused editor

No failure path shows an error dialog — this is by design and keeps you in flow.

### 3.5 Single words and acronyms

- For a single word (`user`) the camel, snake and kebab forms are identical, so the visible cycle is `user → User → USER → …`. Fewer than five forms is ambiguity in the text itself, not a bug.
- Acronyms are tokenised correctly: `HTTPUrl` becomes `http_url` in snake_case (never `hTTPUrl`), `XMLParser` becomes `xml_parser`.

## 4. Building and testing

Needs Rust 1.96+ (the SDK's `rust-version`) and the `wasm32-wasip2` target:

```sh
rustup target add wasm32-wasip2
cargo test                                   # unit + integration tests
cargo build --release --target wasm32-wasip2 # target/wasm32-wasip2/release/openidea_plugin_oi_camelcase.wasm
```

Without a local Rust toolchain, use Docker (the repository ships a Dockerfile):

```sh
docker build -t oi-camelcase .                # test / build
docker build --target tools -t oi-tools .     # for openidea-plugin

docker run --rm -v "$PWD":/build -w /build oi-camelcase cargo test
docker run --rm -v "$PWD":/build -w /build oi-camelcase \
  cargo build --release --target wasm32-wasip2
```

## 5. Packaging and signing

An `.oiplugin` is a zip holding `plugin.toml`, `dist/plugin.wasm`, the icons and the docs; the IDE validates it with the same checks it runs when installing.

```sh
# 1. Build the component into dist/plugin.wasm
openidea-plugin build

# 2. Create the signing key once — keep the private key secret and back it up
openidea-plugin keygen suncall.key

# 3. Sign and pack; the publisher must equal the plugin id prefix
openidea-plugin pack --key suncall.key --publisher suncall
# → suncall.oi.camelcase-0.1.0.oiplugin

# 4. Validate the package the way installing does
openidea-plugin check suncall.oi.camelcase-0.1.0.oiplugin

# 5. Digest, needed for the community registry entry
sha256sum suncall.oi.camelcase-0.1.0.oiplugin
```

Notes:

- `pack` refuses to sign when the publisher differs from the plugin id prefix.
- Signing is Ed25519 over the plugin id, the version and the package file digests; any edit after signing invalidates the signature and needs a new pack.
- Unsigned packages can only be installed locally via Install Plugin from Disk… (with a warning); the marketplace requires a signature.
- If a key is lost, published packages stay valid, but shipping a new version means adding a new public key to the registry.

## 6. Publishing to the marketplace

1. Create a GitHub release (e.g. tag `v0.1.0`) in your repository and attach the `.oiplugin`.
2. Open a pull request against [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins) adding two files:
   - `publishers/suncall.toml`: `name`, `owners` (GitHub accounts allowed to change the entries), `keys` (public keys), `revoked-keys`
   - `plugins/suncall.oi.camelcase.toml`: `repository` plus `[[versions]]` (`version`, the `package` download URL, `sha256`)
3. Registry CI downloads the package, verifies the SHA-256, runs `check` against the latest IDE and verifies the signature, then publishes the index; the OpenIDEA marketplace usually shows it within an hour.

The repository's `registry/` directory already holds both files ready to copy into that PR. New versions only need one more `[[versions]]` entry; older ones stay listed for older IDEs.

## 7. Troubleshooting

| Symptom | Check |
|---|---|
| Plugin not in the marketplace | IDE version ≥ 1.18; index updates lag, try Rescan Plugins in the Plugins gear menu |
| Shortcut does nothing | Conflict with the system or another plugin; rebind in Keymap; is the caret in an editable editor? |
| Text unchanged | Digits only, CJK or punctuation; look for the Warn line in the log |
| Installed but not loaded | Help › Show Log, then check `engines.openidea`, the signature and the capability grant; a source-built IDE may need `OPENIDEA_PLUGINS_DIR` |

Logs: **Help › Show Log in Finder / Explorer / Files**; plugin output is prefixed with `suncall.oi.camelcase`.

## 8. Feedback

Questions and issues: <https://github.com/Jonni-java/OiCamelCase/issues>.
