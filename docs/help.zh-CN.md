# OiCamelCase 帮助文档

OiCamelCase 是日出来电（SunCall）出品的 OpenIDEA 插件：把光标所在的标识符（或选中的文本）在 camelCase、PascalCase、snake_case、SCREAMING_SNAKE_CASE、kebab-case 之间循环切换，每按一次快捷键前进一步；带数字的标识符还会依次经过三种数字处理方式。

- 出品：日出来电（SunCall）
- 作者网站：[suncall.net](https://suncall.net)
- 许可：Apache-2.0
- 源码：<https://github.com/Jonni-java/OiCamelCase>

> 本项目只适用于 OpenIDEA，不能用于 JetBrains IDEA。插件为纯字符串处理，不做语法树或语义分析。

## 1. 项目介绍

### 1.1 它解决什么问题

Java 代码里同一个概念经常要在多种命名风格之间切换：字段是 `user_name`，对应的 getter 要写 `getUserName()`，常量要写 `USER_NAME`，URL 参数又变成 `user-name`。手工改写容易漏字母、漏大小写，还容易多出一次撤销。

OiCamelCase 把这件事变成一次按键：选中文本或把光标放在单词上，按快捷键，命名风格前进一步。

### 1.2 五种基础风格

| 风格 | 示例 |
|---|---|
| camelCase | `userName` |
| PascalCase | `UserName` |
| snake_case | `user_name` |
| SCREAMING_SNAKE_CASE | `USER_NAME` |
| kebab-case | `user-name` |

### 1.3 三种数字处理方式

数字指连续的 ASCII 数字串，例如 `2`、`64`。同一个标识符在不同风格下有三种处理方式：

| 方式 | 规则 | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| split | 数字独立成段 | `user_2_name` | `base_64` | `HTTP_2` |
| previous | 数字粘住前一个词 | `user2_name` | `base64` | `HTTP2` |
| next | 数字粘住后一个词 | `user_2name` | `base_64` | `HTTP_2` |

数字在末尾时没有“后一个词”，所以 next 与 split 相同。

### 1.4 完整循环

5 种风格 × 3 种数字方式 = 15 个逻辑步骤，顺序为：camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case，每种风格内部依次为 split → previous → next。

以 `user2Name` 为例，从起点按快捷键看到的是（重复结果自动跳过，共 11 个可见形态）：

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

不含数字的文本只有 5 个可见形态；`userName` 这类不带数字的标识符不会经过数字方式。

## 2. 安装

三种方式任选：

1. **插件市场**：Settings › Plugins › Marketplace，搜索 OiCamelCase，安装后按提示授权 `editor.read` / `editor.write`。
2. **包文件**：Settings › Plugins › 齿轮菜单 › Install Plugin from Package File…，选择 `suncall.oi.camelcase-0.1.0.oiplugin`。
3. **开发期 link**（不安装）：在源码目录执行 `openidea-plugin link .`，插件会出现在 Linked for development 下，首次使用要 Review Permissions… → Allow。

要求 OpenIDEA 1.18 及以上（清单 `engines.openidea = "^1.18"`）。

## 3. 使用方法

### 3.1 快捷键

| 平台 | 默认键位 |
|---|---|
| Windows / Linux | `Shift+Alt+U` |
| macOS | `Shift+Option+U` |

在 Settings › Keymap 里搜索 `OiCamelCase` 可以改绑；也可以从 Find Action（macOS `⌘⇧A`，Windows/Linux `Ctrl+Shift+A`）里直接执行 `OiCamelCase: Cycle Naming Style`。

### 3.2 两种触发对象

- **没有选区**：自动取光标所在的单词。单词字符是 ASCII 字母、数字、`_`、`-`；`.` 不算，所以 `foo.bar` 上按快捷键只转换 `bar`。
- **有选区**：只处理选区。多行选区逐行独立前进，行数、缩进、`\n` / `\r\n` 全部保留；每一行只转换去掉首尾空白后的核心文本。

多光标、多选区都支持，每个位置独立判断当前风格；重叠的选区只应用一次。

### 3.3 撤销

一次命令的所有修改合并成一次编辑提交，按一次 `⌘Z` / `Ctrl+Z` 就能整体回退。

### 3.4 会原样保留的情况

以下文本不会被修改，只在 IDE 日志里写一条 Warn：

- 纯数字，如 `123`
- 含中文或其他非 ASCII 字母，如 `用户名`
- 含标点、空格、括号、引号等非标识符字符
- 混合分隔符，如 `user-_name`
- 光标处没有单词、没有聚焦的编辑器

任何失败都不会弹出错误框，属于正常设计，不会打断你正在做的事。

### 3.5 单单词与缩写的表现

- 单单词（`user`）的 camel / snake / kebab 形态本身相同，可见序列是 `user → User → USER → …`，形态少于 5 个属于字符串本身的歧义，不是缺陷。
- 缩写会被正确切分：`HTTPUrl` 的 snake 形态是 `http_url`，不会出现 `hTTPUrl`；`XMLParser` → `xml_parser`。

## 4. 构建与测试

需要 Rust 1.96+（SDK 声明的 `rust-version`）和 `wasm32-wasip2` target：

```sh
rustup target add wasm32-wasip2
cargo test                                   # 单元 + 集成测试
cargo build --release --target wasm32-wasip2 # 产物：target/wasm32-wasip2/release/openidea_plugin_oi_camelcase.wasm
```

不想在本机装 Rust 时用 Docker（工程自带 Dockerfile）：

```sh
docker build -t oi-camelcase .                # 测试 / 构建
docker build --target tools -t oi-tools .     # 运行 openidea-plugin 用

docker run --rm -v "$PWD":/build -w /build oi-camelcase cargo test
docker run --rm -v "$PWD":/build -w /build oi-camelcase \
  cargo build --release --target wasm32-wasip2
```

## 5. 打包与签名

打包出的 `.oiplugin` 是 zip 结构，包含 `plugin.toml`、`dist/plugin.wasm`、图标和文档，安装时 IDE 会按安装流程完整校验。

```sh
# 1. 构建组件到 dist/plugin.wasm
openidea-plugin build

# 2. 首次发布前生成签名密钥（只做一次，私钥绝不提交、务必备份）
openidea-plugin keygen suncall.key

# 3. 签名打包；publisher 必须等于插件 id 前缀
openidea-plugin pack --key suncall.key --publisher suncall
# → suncall.oi.camelcase-0.1.0.oiplugin

# 4. 按安装流程校验包
openidea-plugin check suncall.oi.camelcase-0.1.0.oiplugin

# 5. 计算摘要，登记到社区 registry 时要用
sha256sum suncall.oi.camelcase-0.1.0.oiplugin
```

要点：

- `publisher` 不等于插件 id 前缀时 `pack` 会拒绝签名。
- 签名是 Ed25519，覆盖插件 id、版本和包内文件摘要；签完再改任何文件都会失效，需要重新 pack。
- 未签名包只能通过 Install Plugin from Disk… 本地安装（会弹警告）；上架市场必须是签名包。
- 密钥丢失后已发布的旧包仍然有效，但要发布新版本需要在 registry 里追加新公钥。

## 6. 发布到社区市场

1. 在 GitHub 仓库建 release（如 tag `v0.1.0`），上传 `.oiplugin` 包。
2. 向 [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins) 提 PR，加入两份文件：
   - `publishers/suncall.toml`：`name`、`owners`（可改条目的 GitHub 账号）、`keys`（公钥）、`revoked-keys`
   - `plugins/suncall.oi.camelcase.toml`：`repository` 和 `[[versions]]`（`version`、`package` 下载地址、`sha256`）
3. registry CI 会下载包、核对 SHA-256、对最新版 IDE 执行 `check`、验证签名，通过后发布索引；OpenIDEA 市场通常在一小时内可见。

本仓库的 `registry/` 目录已放好两份文件的当前内容，可直接复制到 PR 中。发新版时再追加一个 `[[versions]]` 条目即可，旧版本保留给老 IDE。

## 7. 故障排查

| 现象 | 检查点 |
|---|---|
| 市场/列表中找不到插件 | IDE 版本是否 ≥ 1.18；市场索引有延迟，可在 Plugins 齿轮菜单点 Rescan Plugins |
| 快捷键没反应 | 是否与系统或其他插件冲突；在 Keymap 里换个键位；光标是否在可编辑的编辑器内 |
| 文本没变化 | 是否是纯数字、含中文或含标点；看日志里是否有一条 Warn 说明原因 |
| 安装后未加载 | 看 Help › Show Log，确认 `engines.openidea`、签名与能力授权；开发版 IDE 可能需要 `OPENIDEA_PLUGINS_DIR` |

日志入口：**Help › Show Log in Finder / Explorer / Files**，插件输出带 `suncall.oi.camelcase` 前缀。

## 8. 反馈

问题与建议请提到 <https://github.com/Jonni-java/OiCamelCase/issues>。
