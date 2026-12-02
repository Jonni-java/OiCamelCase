# OiCamelCase 项目需求文档

> 日出来电（SunCall）出品 · OpenIDEA 专属驼峰命名转换插件 · [suncall.net](https://suncall.net)

本文档同时面向两类读者：
- **人类读者**：快速理解这个插件要做什么、做到什么程度、怎么验收。
- **AI 编程 Agent（Trae / Cursor / Tree 等）**：作为唯一的需求依据，按本文档的阶段顺序开发，不得自行扩展范围、不得引入无关技术栈。

---

## 一、项目定位

### 1. 一句话描述

复刻 JetBrains IDEA 经典 CamelCase 插件的核心能力，移植到 OpenIDEA 的 WASM 插件体系中，让 OpenIDEA 上的 Java 开发者可以用一套熟悉的快捷键，循环切换变量、字段、常量、表名等各种命名风格。

与普通“点一次换一种风格”的工具不同，本插件把 **5 种基础命名风格 × 3 种数字处理方式 = 15 个逻辑步骤** 串成一个闭环，按一次键前进一步；转换结果与原文相同时自动跳过。

### 2. 平台边界（非常重要）

- 本插件**只适用于 OpenIDEA**。
- **不适用于 JetBrains IDEA**，两者的插件体系完全不同：IDEA 是 IntelliJ Platform + JVM + JAR/ZIP，OpenIDEA 是 wasmtime + WebAssembly Component Model + WASI preview 2。
- IDEA 的代码插件 ZIP 包无法在 OpenIDEA 中加载，因此本项目必须从零按 OpenIDEA 插件规范实现，不得引入任何 JetBrains / IntelliJ 相关的代码、依赖或配置。
- 所有对外文案（插件描述、界面提示、仓库说明）都必须明确写出“仅支持 OpenIDEA，不可用于 JetBrains IDEA”。

### 3. 品牌与命名规范

- 作者署名：日出来电（SunCall），网址 [suncall.net](https://suncall.net)
- 插件展示名称：OiCamelCase
- 插件唯一标识（相当于身份证，全局不可重复）：`suncall.oi.camelcase`
- 项目仓库目录名：`suncall-oi-camelcase`
- 本地文件夹名：`OiCamelCase`
- 命令 id：`cycle`；IDE 中的完整命令标识为 `plugin.suncall.oi.camelcase.cycle`
- 命名规则总结：面向用户显示用「Oi」前缀标明 OpenIDEA 生态，内部唯一标识一律用「suncall.oi.」前缀做作者隔离，避免与其他开发者的 Oi 系列插件撞名。

### 4. 所属系列（长期规划，仅作上下文，不在本项目内实现）

日出来电（SunCall）计划围绕 OpenIDEA 打造一套 Java 开发者工具集，本项目是其中第一个：
- OiCamelCase：命名风格转换（本项目）
- OiMyBatisNav：MyBatis 的 Mapper XML 与 Java 接口双向跳转
- OiCodeGlance：编辑器右侧代码缩略地图
- OiJavaDoc：JavaDoc 注释一键生成

要求：本项目的代码分层、命名习惯、日志规范尽量通用，方便后续三个插件复用同一套基础封装。

---

## 二、目标用户与使用场景

### 目标用户

OpenIDEA 上的 Java / Spring Boot 后端开发者，日常在写实体类、DTO、数据库字段、配置文件时，需要频繁在驼峰与下划线之间切换命名。

### 典型场景

1. 数据库字段 `user_name` 拷进 Java 代码，需要变成 `userName`。
2. 实体属性 `createTime` 需要转成建表语句里的 `create_time`，或配置常量 `CREATE_TIME`。
3. 写 REST 接口路径时，需要把 `userName` 转成 `user-name`。
4. 同一批字段里数字的位置不同：需要分别得到 `user_2_name`、`user2_name`、`user_2name` 三种数字处理结果。
5. 光标停在单词中间未选中时，按一次键直接转换光标所在的单词。
6. 选中多行时，每行独立轮转，行数、缩进和换行符保持不变。

> 说明：v1 的“多行”指选中范围内每一行本身是一个标识符；选中一整段带括号、分号、关键字的代码不会做逐 token 转换。原因见 3.2 与 3.5。

---

## 三、功能需求

### 3.1 核心功能：一键循环转换

选中文本或把光标放在单词上后触发命令，命名风格按固定顺序循环切换，每触发一次前进一格。

#### 基础风格（5 种）

1. 小驼峰 camelCase，例如 `userName`
2. 大驼峰 PascalCase，例如 `UserName`
3. 下划线小写 snake_case，例如 `user_name`
4. 下划线全大写 SCREAMING_SNAKE_CASE，例如 `USER_NAME`
5. 短横线 kebab-case，例如 `user-name`

#### 数字处理方式（3 种）

数字指连续的 ASCII 数字串，例如 `2`、`64`。

1. **数字单独拆分 split**：数字作为独立的一段，与前后字母都分开。
   - `user2Name` → `user_2_name`
   - `base64` → `base_64`
   - `HTTP2` → `HTTP_2`
2. **数字跟随前一个词 previous**：数字粘在它前面的字母段上。
   - `user2Name` → `user2_name`
   - `base64` → `base64`
   - `HTTP2` → `HTTP2`
3. **数字跟随后一个词 next**：数字粘在它后面的字母段上。
   - `user2Name` → `user_2name`
   - `base64` → `base_64`（数字在末尾，没有后一个词，保持独立）
   - `HTTP2` → `HTTP_2`（同上）

#### 完整循环顺序（15 个逻辑步骤）

按“基础风格优先、数字方式其次”的顺序循环：

| 步骤 | 基础风格 | 数字方式 | `user2Name` 的转换结果 |
|---|---|---|---|
| 1 | camelCase | split | `user2Name` |
| 2 | camelCase | previous | `user2Name` |
| 3 | camelCase | next | `user2Name` |
| 4 | PascalCase | split | `User2Name` |
| 5 | PascalCase | previous | `User2Name` |
| 6 | PascalCase | next | `User2Name` |
| 7 | snake_case | split | `user_2_name` |
| 8 | snake_case | previous | `user2_name` |
| 9 | snake_case | next | `user_2name` |
| 10 | SCREAMING_SNAKE_CASE | split | `USER_2_NAME` |
| 11 | SCREAMING_SNAKE_CASE | previous | `USER2_NAME` |
| 12 | SCREAMING_SNAKE_CASE | next | `USER_2NAME` |
| 13 | kebab-case | split | `user-2-name` |
| 14 | kebab-case | previous | `user2-name` |
| 15 | kebab-case | next | `user-2name` |
| 16 | 回到步骤 1 | — | — |

**跳过规则**：如果当前步骤的转换结果与当前文本完全相同，直接跳到下一步，最多检查 15 步。因此：

- 不含数字的文本，15 个步骤里有 10 个与另外 5 个重复，实际可见的是原来的 5 种风格。
- camelCase / PascalCase 没有分隔符，三种数字方式经常得到相同结果，重复的会被跳过。
- 单单词（如 `user`、`USER`）的 camel / snake / kebab 形态本身相同，可见形态会少于 5 个；这是字符串本身的歧义，不是实现错误。

### 3.2 行为规则（必须逐条满足）

1. **选中文本时**：按选区处理。选区含多行时逐行独立轮转：每行单独判断当前风格、单独前进一格；行数、缩进、`\n` / `\r\n` 保持不变。
2. **逐行转换的边界**：每一行只保留前导和尾随空白，转换中间的核心文本；核心必须满足“只含 ASCII 字母、数字、`_`、`-`，且至少含一个字母”。不满足的行原样保留并写日志，不吞掉分号、等号、引号等字符。
3. **未选中文本时**：从光标位置向两侧扩展单词。单词字符为 ASCII 字母、数字、`_`、`-`；**不包含 `.`**，避免把 `foo.bar` 整体转成 `fooBar`。光标处没有单词时不修改。
4. **多光标**：处理全部选区/光标；重叠的范围只应用一次。
5. **数字保护**：数字串必须完整保留，不被截断；三种数字方式见 3.1。连续数字作为一段，例如 `user22Name` 拆成 `user` / `22` / `Name`。
6. **空白处理**：不引入多余空格；保留每行原有缩进和行尾空白。
7. **原文格式识别**：先识别基础风格，再识别数字方式，然后从“当前组合的下一步”开始循环。识别不出来时，合法标识符按 camelCase + split 处理；不合法文本原样返回。
8. **单单词与缩写**：`user`、`USER`、`HTTPUrl`、`XMLParser` 等要按 3.1 的跳过规则推进，不出现 `hTTPUrl` 这类畸形结果。
9. **异常兜底**：任何转换失败、文本为空、没有编辑器、文本非法时，都不修改原文、不弹失败提示，只在 IDE 日志中记录。
10. **大文件**：OpenIDEA 的 `document()` 返回整篇文本，没有“只读选区文本”的 API；因此插件无法把处理量限制在“可见文本量”。正常文件毫秒级完成，超大文件受宿主 5 秒 / 256 MiB 限制。
11. **原文格式识别失败**：`user-_name` 这类同时含 `_` 和 `-` 的混合分隔符，v1 视为非法，原样返回并写日志。

### 3.3 边界情况（必须覆盖）

- 空选中、空行、纯空白：不做任何修改。
- 纯数字（如 `123`）：保持原样。
- 含中文或非 ASCII 字母的文本：v1 原样返回并写日志，不崩溃。
- 含标点、空格、括号、引号的选区：v1 原样返回并写日志，避免吞字符。
- 连续大写的缩写词：`HTTPUrl` → `http_url`（进入 snake 步骤时），`XMLParser` → `xml_parser`，不出现 `hTTPUrl`。
- 单词首尾带下划线或短横线：`_user_name_`、`-user-name-` 能清洗，不产生连续分隔符。
- 混合分隔符：`user-_name` 原样返回。
- `foo.bar` 光标在 `bar`：只转换 `bar`，不把 `.` 当单词字符。
- 单单词：`user` 的可见序列为 `user → User → user → USER → user → …`；`USER` 类似。文档和测试要明确这一点。

### 3.4 第二版可选增强（MVP 稳定后再做，不抢占主线）

1. 提供独立命令：仅转小驼峰 / 仅转大驼峰 / 仅转下划线 / 仅转常量大写，各自可单独绑定快捷键。
2. 转换完成后在状态栏提示当前格式名称。
3. 提供配置项：自定义 15 步循环顺序、是否启用短横线、是否忽略纯数字文本。
4. 更完善的缩写词识别策略。
5. 词法级“整段代码批量转换”：识别关键字、字符串、注释后，只转换变量/字段名。该能力需要语言词法信息，不能放进 v1。

### 3.5 明确不做的事

- 不做语法树或语义分析，不依赖语言服务器；v1 只做纯字符串处理。
- 不做后台监听和自动转换，只响应用户手动触发的命令。
- 不做多语言本地化、不做联网、不做任何数据上报。
- 不支持 JetBrains IDEA。
- v1 不支持“选中一整段代码，自动找出其中所有变量名逐个转换”；原因是没有词法分析时会把关键字、字符串、注释一起改坏。

---

## 四、快捷键约定

### 跨平台映射

- Windows / Linux：`Shift + Alt + U`
- macOS：`Shift + Option + U`（Option 键就是 Mac 键盘上的 Alt 键，符号为 ⌥）

### 实现要求

- 插件清单中只声明一个 `keymaps` 条目，`key = "Shift+Alt+U"`。
- OpenIDEA 的 `keymaps` 支持可选的 `mac` 字段；如果实测 macOS 上 Option 不自动映射，才在同一条目里补 `mac = "Shift+Alt+U"`，仍然算一套逻辑绑定，不允许写两个独立命令绑定。
- OpenIDEA 的插件快捷键**不会抢占 IDE 或用户已占用的按键**；如果 `Shift+Alt+U` 已被占用，需要在说明中提示“可在 OpenIDEA 快捷键面板重新绑定”。
- 所有对外说明文档必须同时标注两套写法：Windows 为 `Shift+Alt+U`，macOS 为 `Shift+Option+U`。

---

## 五、技术要求与约束

1. **插件形态**：OpenIDEA WASM 组件插件，最终产物为 `.wasm` 组件 + `plugin.toml` 清单；发布包为 `.oiplugin`。
2. **开发语言**：Rust 2024，编译目标 `wasm32-wasip2`。
3. **依赖范围**：只使用 OpenIDEA 官方 `openidea-plugin` Rust SDK 和标准库，不引入第三方重型库。
4. **SDK 版本**：固定 `openidea-plugin` 的 `v0.1.56` tag（对应插件 API 1.19）。清单声明 `engines.openidea = "^1.18"`：`editor.read` / `editor.write` / `log` 在 1.0 就有，但中英双语概览（`description-file`）和详细更新说明（`change-notes-file`）是 **1.18 才加入的清单字段**，所以最低 API 必须写到 1.18。如果去掉这两个字段，可以退回 `^1.0` 以兼容更老的 IDE。
5. **必须使用到的编辑器能力**：
   - `editor.read`：`TextEditor::document()`、`TextEditor::selections()`
   - `editor.write`：`TextEditor::apply_edits()`
   - `log`：`host::log`
   - **没有“直接取光标单词”的 API**：需要在插件里根据文档全文和光标位置自行计算单词范围；官方 String Tools 也是这么做的。
6. **日志**：统一走 `host::log`，不得使用浏览器 console；Rust 中也不要依赖 `println!`（插件没有可用的 stdout）。
7. **性能**：单个单词为毫秒级；不阻塞编辑器。`document()` 会复制整篇文本，这是平台限制；大文件按宿主预算处理。
8. **代码分层**：
   - `src/core.rs`：纯函数，负责分词、风格检测、15 步转换、跳过相同输出；不引用编辑器类型。
   - `src/adapter.rs`：负责选区、光标单词、多行保留空白、回写与日志。
   - `src/lib.rs`：只做 `Plugin` 实现和命令分发。
9. **测试**：`cargo test` 使用 SDK 的 `MockHost`；`openidea-plugin check` 按“Install Plugin from Disk…”的同一流程校验清单、每个贡献点、图标与翻译资源，以及组件导入导出（签名只在打包和安装 `.oiplugin` 时校验，开发目录不涉及）。

### 清单必须包含的字段

```toml
id = "suncall.oi.camelcase"
name = "OiCamelCase"
version = "0.1.0"
description = "Cycle identifiers through camelCase, PascalCase, snake_case, CONSTANT_CASE and kebab-case, with three digit modes. OpenIDEA only; not for JetBrains IDEA."
description-file = "docs/overview.md"
authors = ["SunCall (日出来电)"]
homepage = "https://suncall.net"
license = "Apache-2.0"
change-notes-file = "docs/changelog.md"
categories = ["tools"]
engines.openidea = "^1.18"
wasm = "dist/plugin.wasm"
activation = ["on-command:*"]
icon = "icons/plugin.svg"
icon-dark = "icons/plugin_dark.svg"

[capabilities]
required = ["editor.read", "editor.write"]

[[contributes.commands]]
id = "cycle"
title = "OiCamelCase: Cycle Naming Style"
category = "OiCamelCase"
when = "editorFocus"

[[contributes.keymaps]]
command = "cycle"
key = "Shift+Alt+U"
```

说明：
- `homepage` 是官方支持的清单字段（可选），这里指向作者个人网站 `https://suncall.net`；简介里同样给出该地址，并明确写成“作者网站”而不是插件官网。没有确认过的 Git 仓库地址不要填。
- `description-file` 有值时**完全替代** `description` 显示在 Settings › Plugins 的概览里，内容是 Markdown；`description` 仍保留，作为列表/市场里的一行简介。
- 按语言分文件是官方机制：`<stem>.<tag>.<ext>`，例如 `overview.zh-CN.md`、`changelog.zh-CN.md` 与 `overview.md`、`changelog.md` 放在同一目录，会被自动挂到对应语言。tag 为 BCP-47 风格（语言 2–3 个字母，子标签用连字符，如 `zh-CN`、`en`），**`overview-zh.md` 这种连字符写法不会被识别**。无 tag 的基准文件是回退版本，本项目基准用英文，中文放 `.zh-CN.md`。
- `license` 是可选字段，本项目填 `Apache-2.0`，与仓库根目录的 `LICENSE` 一致（社区 registry 要求公开仓库使用开源协议）。
- `change-notes-file` 显示在 **What's New**，同为 Markdown；简化的单行写法是 `change-notes = "…"`，多行说明建议用文件。
- 两个 `-file` 字段的文件必须是 `.md` / `.markdown`，单个文件不超过 256 KiB。
- `icon` / `icon-dark` 用 SVG：不超过 16 KiB；元素和属性走白名单（`svg/g/path/circle/rect/linearGradient/…`，属性如 `stroke`、`fill`、`stroke-dasharray`），不允许脚本、事件处理器、外部引用和实体。
- 顶层字段是 **kebab-case**：写 `icon-dark`。camelCase 的 `iconDark` 只出现在 `[[contributes.fileIcons]]` 这类贡献点里，写错会被 `deny_unknown_fields` 直接拒绝（实测报错 `unknown field iconDark`）。
- `check` 会读取并校验 `description-file`、`change-notes-file` 与图标，路径写错或文件超限都会失败。
- OpenIDEA 没有“编辑器类”这个分类，`categories` 只能取 `languages / themes / icon-themes / linters / vcs / ai / frameworks / tools / other`，本项目用 `tools`。
- 命令 id 只写 `cycle`；完整标识由 IDE 拼成 `plugin.suncall.oi.camelcase.cycle`，不需要在命令 id 里重复 `suncall.oi.`。
- `engines.openidea` 表示插件所需的最低 API，而不是 SDK 的版本号。本项目用到了 1.18 的 `description-file` / `change-notes-file`，所以写 `^1.18`；只用 1.0 能力时可以写 `^1.0` 兼容更老的 IDE。

---

## 六、开发阶段路径（AI Agent 按顺序执行，禁止跳阶段）

### 阶段 0：决策与工具链

- 确认语言为 Rust + 官方 SDK，数字采用三种模式。
- 安装 Rust、`wasm32-wasip2` 目标、`openidea-plugin` CLI。
- 本机没有 Rust 时不必强装：按第十一节用 Docker 完成测试、构建和 `check`。

### 阶段 1：项目骨架与插件清单

完成标准：
- 生成 `Cargo.toml`、`plugin.toml`、`src/`、`tests/`。
- 清单包含 ID、名称、版本、作者、分类 `tools`、`engines.openidea`、`wasm`、`activation`、能力、命令、快捷键。
- `openidea-plugin build` 和 `openidea-plugin check` 通过。
- `openidea-plugin link` 后，Settings › Plugins 能看到 OiCamelCase，Find Action 能搜到命令。

### 阶段 2：核心转换逻辑（脱离编辑器独立完成）

完成标准：
- 能识别 5 种基础风格和 3 种数字方式。
- 能按 3.1 的 15 步顺序轮转，跳过相同输出。
- 第七节测试用例逐条通过。
- 转换逻辑为纯函数，无副作用。

### 阶段 3：对接编辑器能力

完成标准：
- 有选区时按选区逐行转换并回写；保留缩进和换行符。
- 无选区时取光标单词并原地替换。
- 多光标、重叠选区、非法文本、无编辑器、stale 版本都不崩溃。
- 异常只写日志，不弹失败提示。

### 阶段 4：本地实测

完成标准：第七节全部用例在真实 OpenIDEA 中手动验证通过。

### 阶段 5：可选增强

在第一版稳定后，按 3.4 节内容按优先级逐个实现，每加一个功能都要回归第七节用例。

### 阶段 6：发布准备

- 完善图标、使用说明和截图。
- 用 `openidea-plugin keygen` / `pack` / `check` 生成签名包。
- 在 OpenIDEA 社区插件 registry 注册 publisher（`suncall` 前缀），提交 `.oiplugin` 和索引 PR。
- 使用说明中写明：仅支持 OpenIDEA、两套快捷键、单单词可见形态少于 5 个、整段代码批量转换尚未支持。

---

## 七、测试用例清单（验收标准，必须全部通过）

### 7.1 无数字：5 种基础风格

| 输入 | 下一次输出 |
|---|---|
| `userName` | `UserName` |
| `UserName` | `user_name` |
| `user_name` | `USER_NAME` |
| `USER_NAME` | `user-name` |
| `user-name` | `userName` |

### 7.2 三种数字方式（以 `user2Name` 为例）

| 步骤 | 输入 | 下一次输出 |
|---|---|---|
| 1 | `user2Name` | `User2Name` |
| 2 | `User2Name` | `user_2_name` |
| 3 | `user_2_name` | `user2_name` |
| 4 | `user2_name` | `user_2name` |
| 5 | `user_2name` | `USER_2_NAME` |
| 6 | `USER_2_NAME` | `USER2_NAME` |
| 7 | `USER2_NAME` | `USER_2NAME` |
| 8 | `USER_2NAME` | `user-2-name` |
| 9 | `user-2-name` | `user2-name` |
| 10 | `user2-name` | `user-2name` |
| 11 | `user-2name` | `user2Name` |

其余 4 个转换结果与上述重复的步骤会被自动跳过，这是 3.1 跳过规则的结果。

### 7.3 数字示例

| 输入 | 下一次输出 | 说明 |
|---|---|---|
| `base64` | `Base64` | 进入 Pascal 步骤 |
| `Base64` | `base_64` | snake + split |
| `HTTP2` | `HTTP_2` | SCREAMING + next（末尾数字独立） |
| `user2Name` | `User2Name` | 先进入 Pascal 步骤 |
| `user_2_name` | `user2_name` | snake + previous |
| `user2_name` | `user_2name` | snake + next |

### 7.4 特殊内容与边界

| 输入 | 期望 |
|---|---|
| `HTTPUrl` | 依次得到 `http_url → HTTP_URL → http-url → httpUrl → HttpUrl` |
| `XMLParser` | 依次得到 `xml_parser → XML_PARSER → xml-parser → xmlParser → XmlParser` |
| `123` | 保持原样，无日志错误 |
| 空文本 / 空选 | 不做修改 |
| `用户Name` | 原样返回并写日志 |
| `user_name;` 选中 | 原样返回并写日志，不吞 `;` |
| `user-_name` | 原样返回并写日志 |
| `_user_name_` | 能清洗，不产生连续分隔符 |
| `-user-name-` | 能清洗，不产生连续分隔符 |
| `user` 连续触发 | `user → User → user → USER → user → …`（文档说明可见形态少于 5 个） |
| `USER` 连续触发 | `USER → user → User → user → USER → …` |
| `foo.bar` 光标在 `bar` | 只转换 `bar` |
| `user-name` 光标在任意位置 | 整个 `user-name` 被识别并转换 |
| 多光标 | 每个选区独立转换；重叠选区只应用一次 |
| 多行选中 | 每行独立判断、独立前进；行数、缩进、`\r\n` 不变 |
| 缩进多行 | `"    user_name\n    createTime"` → `"    USER_NAME\n    CreateTime"` |
| 含代码的选区 | `String user_name = 1;` 原样返回并写日志 |

### 7.5 交互

- 光标停在单词中间未选中时触发命令：该单词被完整识别并转换。
- 快捷键在 Mac 上可用（`Shift+Option+U`），在 Windows 上可用（`Shift+Alt+U`）。
- 快捷键被占用时不报错；用户可在快捷键面板重绑。
- 一次命令只产生一个 undo 步骤。

---

## 八、红线与禁止事项（AI Agent 必须遵守）

1. 不得引入 JetBrains / IntelliJ 平台的任何代码、依赖、插件清单格式。
2. 不得尝试兼容 IDEA，任何文档与界面文案都要写明仅限 OpenIDEA。
3. 不得擅自扩大功能范围，第二版增强功能未经确认不得提前开工。
4. 插件 id 一律以 `suncall.oi.` 开头；命令 id 由插件 id 自动命名空间化，不重复写前缀。
5. 不得使用浏览器 console 输出日志，统一使用 `host::log`。
6. 不得为了省事把转换逻辑写进编辑器交互代码里，二者必须分离。
7. 不得编造 OpenIDEA 不存在的 API；若某个编辑器能力在官方 SDK 中不存在，必须如实说明并给出替代方案。
8. 不得把 TypeScript 写成“官方 SDK 支持”的路线；官方仓库只提供 Rust SDK。若将来要做 TypeScript，必须单独立项，并接受 `jco componentize` 的无官方 SDK 风险。

---

## 九、交付物说明

第一版交付：

1. 可被 OpenIDEA 加载的插件本体：`plugin.toml` + `dist/plugin.wasm`，或签名后的 `.oiplugin`。
2. 源码、测试和构建说明。
3. 一份简短使用说明：插件功能、5 种基础风格、3 种数字方式、两套平台快捷键、已知限制（仅支持 OpenIDEA；单单词可见形态少于 5 个；v1 不支持整段代码批量转换）。

---

## 十、当前工程骨架

```text
OiCamelCase/
├─ Cargo.toml
├─ plugin.toml
├─ LICENSE             # Apache-2.0
├─ Dockerfile          # rust:1.96 + wasm32-wasip2；tools 阶段另装 CLI 编译依赖
├─ .dockerignore
├─ .gitignore
├─ README.md
├─ docs/
│  ├─ overview.md      # 概览基准（英文，description-file）
│  ├─ overview.zh-CN.md    # 中文概览
│  ├─ changelog.md     # 更新说明基准（英文，change-notes-file）
│  ├─ changelog.zh-CN.md   # 中文更新说明
│  ├─ help.md          # 完整帮助：安装、使用、构建、打包、发布、排错（英文）
│  └─ help.zh-CN.md    # 完整帮助中文版
├─ registry/           # 提交到社区 registry 仓库的两个文件（PR 用）
│  ├─ publishers/suncall.toml
│  └─ plugins/suncall.oi.camelcase.toml
├─ icons/
│  ├─ plugin.svg       # 清单图标（线条风格占位，可替换）
│  └─ plugin_dark.svg  # 深色主题版本（icon-dark）
├─ dist/
│  └─ plugin.wasm      # 构建产物，清单 wasm 字段指向它
├─ src/
│  ├─ lib.rs           # Plugin 实现与命令分发
│  ├─ core.rs          # 纯函数：分词、检测、15 步循环
│  └─ adapter.rs       # 选区/光标单词/多行回写
└─ tests/
   └─ editor.rs        # MockHost 集成测试
```

已完成的验证（容器内执行，见第十一节）：

- `cargo test`：23 个测试全部通过（`core` 10、`adapter` 4、`MockHost` 集成 9）。
- `openidea-plugin build`：成功，`dist/plugin.wasm` 186.5 KiB，插件 API 1.19。
- `openidea-plugin check`：`ok`（清单、贡献点、组件导入导出全部通过）。
- 签名打包：`pack --key suncall.key --publisher suncall` 成功，`suncall.oi.camelcase-0.1.0.oiplugin` 92.9 KiB、`signed by suncall`；对包执行 `check` 也通过，sha256 为 `9da77ad8…37efd`。
- 清单另用官方 `Manifest::parse` 单独解析通过：id、版本、`engines.openidea = "^1.18"`、`tools` 分类、`cycle` 命令与 `Shift+Alt+U` 键位均合法；`check` 同时校验了 `description-file`、`change-notes-file`（含 `.zh-CN.md` 本地化版本）和两个 SVG 图标。

---

## 十一、构建、校验与安装到 OpenIDEA（已实测）

### 11.1 用 Docker 完成测试与构建（本机不需要 Rust）

Dockerfile 分两个阶段：默认的 `test` 阶段只有 `rust:1.96-slim` + `wasm32-wasip2`；`tools` 阶段额外安装 CLI 需要的 `build-essential`、`pkg-config`、`libssl-dev`、`git`。

```sh
cd "OiCamelCase"

docker build -t oi-camelcase .               # 测试 / 构建用（默认阶段）
docker build --target tools -t oi-tools .    # 运行 openidea-plugin 用

# 单元 + 集成测试
docker run --rm -v "$PWD":/build -w /build oi-camelcase cargo test

# 构建组件
docker run --rm -v "$PWD":/build -w /build oi-camelcase \
  cargo build --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/openidea_plugin_oi_camelcase.wasm dist/plugin.wasm
```

说明：

- `rust:1.96` 对应 SDK workspace 声明的 `rust-version`，低于它会编译失败。
- `-v "$PWD":/build` 把工程挂进容器，产物直接落回本机；再加 `-v oi-camelcase-cargo:/usr/local/cargo` 可以复用 cargo 缓存。
- 容器与本机共用同一个 `target/`，两边不要同时构建。

### 11.2 安装 `openidea-plugin` CLI

```sh
cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.56 ide-host --bin openidea-plugin
```

- `--tag v0.1.56` 让 CLI 与目标 IDE 的插件 API（1.19）对齐；省略 tag 装的是 `main`。
- CLI 编译需要 C 工具链（sqlite、rustls/ring、reqwest），macOS 需先装 Xcode Command Line Tools。
- 官方 release 另附 Linux x64 预编译包 `openidea-plugin-linux-x86_64.gz`（Apple Silicon 需 amd64 模拟才能跑）。
- 不想装在本机，可在 Docker 里装一次到命名卷：

```sh
docker run --rm -v oi-tools:/tools -v oi-camelcase-cargo:/usr/local/cargo oi-tools \
  cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.56 \
    ide-host --bin openidea-plugin --root /tools
```

### 11.3 构建与校验

```sh
openidea-plugin build     # cargo build → dist/plugin.wasm，然后自动 check
openidea-plugin check     # 只校验，不改动文件
```

本工程实测输出（`openidea-plugin 0.1.56`）：

```text
suncall.oi.camelcase 0.1.0 — OiCamelCase
  code: dist/plugin.wasm (186.5 KiB, plugin API 1.19)
  categories: tools
  activation: on-command:*
  contributes 1 × commands
  contributes 1 × keymaps
  capability editor.write (required, Medium risk): Change text in the editor
  capability editor.read (required, Low risk): Read the focused editor's file and selection
ok
```

`check` 的流程与「Install Plugin from Disk…」一致：校验清单、每个贡献点、图标与翻译资源，以及组件的导入导出（只能导入插件 API 和 WASI，函数签名必须匹配）。开发目录不涉及签名。

### 11.4 开发期：link 到 IDE（不安装）

```sh
openidea-plugin link .      # 写入插件目录的 links.json
openidea-plugin links       # 查看已 link 的目录
openidea-plugin unlink .    # 取消 link
```

1. 打开 **Settings › Plugins**（macOS `⌘,`；Windows/Linux `Ctrl+Alt+S`）。
2. 插件出现在 **Linked for development** 下，状态为 **Needs permission**。
3. 选中插件 → **Review Permissions…** → 在弹窗里 **Allow**（弹窗会列出 `editor.read` / `editor.write` 及风险等级）。
4. 打开 Find Action（macOS `⌘⇧A`；Windows/Linux `Ctrl+Shift+A`），搜索 `OiCamelCase` 或命令 `OiCamelCase: Cycle Naming Style`。

改代码后的循环：`openidea-plugin build` → 在插件详情里点 **Reload from disk**，或执行 Find Action 的 **Reload Plugins**。linked 插件每次都从目录读取，不需要重装。

### 11.5 真机安装（打包成 `.oiplugin`）

```sh
openidea-plugin keygen suncall.key                          # 只做一次；私钥不要提交
openidea-plugin pack --key suncall.key --publisher suncall   # → suncall.oi.camelcase-0.1.0.oiplugin
openidea-plugin check suncall.oi.camelcase-0.1.0.oiplugin    # 按安装流程校验包
```

- publisher 必须等于插件 id 的前缀（这里是 `suncall`），否则 `pack` 拒绝签名。
- 签名是 Ed25519，覆盖插件 id、版本和包内文件摘要；签名后再改任何文件都会失效。
- 安装入口在 **Settings › Plugins** 的齿轮菜单：
  - **Install Plugin from Package File…**：选 `.oiplugin`（或根目录带 `plugin.toml` 的 zip / 文件夹）。
  - **Install Plugin from Disk…**：直接选解包后的工程目录。
  - 未签名包会弹警告，确认后仍可安装；签名校验失败的包会被拒绝。

只想本地试用、不想打包时，用 11.4 的 link 更省事。

### 11.6 插件目录与日志

| 平台 | 插件目录 |
|---|---|
| macOS | `~/Library/Application Support/ai.l0ng.openidea/plugins` |
| Windows | `%APPDATA%\ai.l0ng.openidea\plugins` |
| Linux | `~/.local/share/ai.l0ng.openidea/plugins` |

- 可用 `OPENIDEA_PLUGINS_DIR` 覆盖；从源码构建的开发版 IDE 要用它指向自己的 `plugins/`。
- 日志：**Help › Show Log in Finder / Explorer / Files**；`host::log` 的输出带插件 id 前缀。

### 11.7 发布到社区市场（registry PR）

仓库：`https://github.com/Jonni-java/OiCamelCase`，publisher `suncall`，首个版本 `0.1.0`。

**前置（registry 强制要求）**：公开源码仓库 + 开源协议（本仓库 `LICENSE` 为 Apache-2.0，清单 `license = "Apache-2.0"`）；README 说明插件做什么及高风险能力的理由；包必须由该仓库构建；`check` 通过。

**发布者密钥**（Ed25519，只生成一次，`*.key` 已在 `.gitignore` 中）：

```sh
openidea-plugin keygen suncall.key
# public key: /fhvQwpB1GCaavGdSU3btcsNWXG7zhBb74wmkDrj5YU=
```

私钥 `suncall.key` 必须自行备份且绝不提交；丢失后旧包仍有效，新包需要新密钥。

**构建、签名、打包**：

```sh
openidea-plugin build
openidea-plugin pack --key suncall.key --publisher suncall
openidea-plugin check suncall.oi.camelcase-0.1.0.oiplugin
sha256sum suncall.oi.camelcase-0.1.0.oiplugin
# 9da77ad8f40475d0d1c058659e25d202d0df25bddc9c7f564c13fc5cb0637efd
```

**上传与登记**：

1. 在 GitHub 建 release，tag `v0.1.0`，附上 `suncall.oi.camelcase-0.1.0.oiplugin`。
2. 向 [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins) 提 PR，加入本仓库 `registry/` 下两份文件：
   - `publishers/suncall.toml`（首次需要）：`name`、`owners = ["Jonni-java"]`、`keys`、`revoked-keys`
   - `plugins/suncall.oi.camelcase.toml`：`repository` + `[[versions]]`（`version`、`package` 的 release 下载地址、`sha256`）
3. registry CI 会下载包、校验 SHA-256、对最新 IDE 跑 `check`、用 publisher 公钥验签，然后发布 `index.json`；OpenIDEA 的索引工作流在一小时内把它并进市场的 `plugins-index.json`。

**后续**：发新版再加一个 `[[versions]]` 条目（旧版本保留给老 IDE，IDE 自选可加载的最新版）；删条目即下架；不兼容新 IDE 超 30 天会被下架；密钥或版本可被维护者吊销。市场只接受签名包，未签名包只能本地安装。
- 插件状态、失败原因、崩溃次数、调用延迟（p95）都在 **Settings › Plugins** 的详情里。

### 11.7 真机验收清单

- [ ] `userName` 上连按快捷键：`UserName → user_name → USER_NAME → user-name → userName`
- [ ] `user2Name` 连续触发：`User2Name → user_2_name → user2_name → user_2name → USER_2_NAME → …`，共 11 步回到起点
- [ ] 多行选区：每行独立前进，缩进与 `\r\n` 不变
- [ ] `用户Name`、`user_name;`、`123`：文本不变，日志中有 Warn
- [ ] 一次命令 = 一个 undo 步骤
- [ ] Mac 上是 `Shift+Option+U`；若被占用，可在快捷键面板重绑
