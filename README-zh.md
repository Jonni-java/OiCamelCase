# OiCamelCase 使用帮助

## ⚠️ 0.2.0 快捷键已更改

**正向 `Shift+Alt+N`　反向 `Shift+Alt+B`　预览 `Shift+Alt+K`**

macOS 将 Alt 换成 Option。**旧版 `Shift+Alt+U` 空闲时仍能正向循环**，已有的个人绑定优先。升级后可以直接继续使用。

> **恢复新版默认键 N / B / K**
> 打开「设置 → 按键映射」，搜索 `OiCamelCase`，右键自定义过的正向、反向或预览命令，选择「重置快捷键」，再应用。旧版 U 是独立兼容入口，可单独解绑。
>
> **想用回旧键？**
> 搜索 `code.cycleCase`（Cycle Identifier Case）。确认该命令占用了 `Shift+Alt+U` 后，移除这项绑定并应用。U 空闲后兼容入口即可使用。若要把 U 直接绑给正向命令，先移除「旧版 U 正向循环」的绑定。

首次使用 0.2.0 时会收到一次提醒。插件只在私有存储中记录已提醒的版本，不改个人键位。

如果 `Shift+Alt+B` 已被其他命令或插件占用，可在编辑器中右键选择 **OiCamelCase → 反向循环命名风格 (Backward)**，无需改键。

---

> 日出来电（SunCall）出品 · 官网：[suncall.net](https://suncall.net)

OiCamelCase 是 OpenIDEA 的命名风格转换插件。把光标放在名称上，或选中一段文本，就能切换命名风格。

- 出品：日出来电（SunCall）
- 官网：[suncall.net](https://suncall.net)
- 源码：[github.com/Jonni-java/OiCamelCase](https://github.com/Jonni-java/OiCamelCase)
- 国内镜像 Gitee：[gitee.com/jonniyang/oi-camel-case](https://gitee.com/jonniyang/oi-camel-case.git)
- 国内镜像 GitCode：[gitcode.com/J_onni/OiCamelCase](https://gitcode.com/J_onni/OiCamelCase.git)
- 许可：Apache-2.0
- 当前版本：0.2.0
- 平台：仅 OpenIDEA，不支持 JetBrains IDEA

## 从 0.1.0 升级到 0.2.0

- **从 5 种风格扩展到 9 种。** 默认仍按原来的 5 种风格循环。新增的 `dot.case`、`Train-Case`、`space case` 和 `Title Case` 可直接使用，也可在设置中加入循环。
- **支持反向循环、实时预览和直达转换。** 按 `Shift+Alt+B` 退回上一步。按 `Shift+Alt+K` 预览，回车应用，Esc 取消。也可以从右键菜单直接选择目标风格。
- **支持批量转换选区内的名称。** 例如，选中一组 JSON 对象，就能一次把键名转成小驼峰，保留所有值。
- **转换规则可自定义。** 在「设置 → 插件 → OiCamelCase」中调整循环顺序、固定数字处理方式，或添加 `MySQL` 等保护词。

更多改进和修复见[更新日志](docs/changelog.zh-CN.md)。

## 一、这个插件解决什么问题

写 Java 后端或全栈代码时，同一个概念经常要在多种命名风格之间切换：数据库字段是 `user_name`，Java 字段是 `userName`，常量是 `USER_NAME`，REST 路径是 `user-name`，Spring 配置键是 `user.name`，HTTP Header 是 `User-Name`，文档标题是 `User Name`。手工改写容易漏字母、漏大小写，还会留下多次撤销记录。

OiCamelCase 把这件事变成一次按键或一次选择，并合并为单一撤销步骤。

## 二、功能一览

### 2.1 九种命名风格

默认循环沿用 0.1.0 的前 5 种风格；其余 4 种既可在设置中加入循环，也可以通过风格选择器或直达命令随时使用：

| 风格 ID | 风格名称 | 示例 | 典型场景 |
|---|---|---|---|
| `camel` | camelCase | `userName` | 变量、方法名（默认循环） |
| `pascal` | PascalCase | `UserName` | 类名、组件名（默认循环） |
| `snake` | snake_case | `user_name` | 数据库字段、Python/Rust（默认循环） |
| `screaming_snake` | SCREAMING_SNAKE_CASE | `USER_NAME` | 常量、环境变量（默认循环） |
| `kebab` | kebab-case | `user-name` | REST 路径、CSS（默认循环） |
| `dot` | dot.case | `user.name` | Spring `application.yml` / properties |
| `train` | Train-Case | `User-Name` | HTTP Header（如 `X-Request-Id`） |
| `space` | space case | `user name` | 日志、注释词组 |
| `title` | Title Case | `User Name` | 枚举展示名、标题文案 |

### 2.2 三种数字处理方式

数字指连续的 ASCII 数字串，例如 `2`、`64`。同一个标识符在每种风格下都有三种数字处理方式：

| 方式 | 规则 | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| `split` | 数字独立成段 | `user_2_name` | `base_64` | `HTTP_2` |
| `previous` | 数字粘住前一个词 | `user2_name` | `base64` | `HTTP2` |
| `next` | 数字粘住后一个词 | `user_2name` | `base_64` | `HTTP_2` |

在设置项 `digitMode` 中可保持默认的 `cycle`（三模式依次循环，兼容 0.1.0），也可固定为 `split` / `previous` / `next` 将循环精简为每种风格一步。

### 2.3 去重循环

以默认配置下的 `user2Name` 为例，连续按正向循环看到的是（共 11 个可见形态）：

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER_2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

同一循环周期内的重复形态会自动去重，不再来回跳动：
- 不含数字的词：`userName → UserName → user_name → USER_NAME → user-name → userName`
- 单单词：`user → User → USER → user`
- 尾部数字：`base64 → Base64 → base_64 → BASE_64 → BASE64 → base-64 → base64`

## 三、安装

三种方式任选：

1. **插件市场**：Settings › Plugins › Marketplace，搜索 OiCamelCase 安装，按提示允许 `editor.read` / `editor.write` / `storage`。
2. **包文件**：Settings › Plugins 的齿轮菜单 → Install Plugin from Package File…，选择 `suncall.oi.camelcase-0.2.0.oiplugin`。
3. **本地目录**：Settings › Plugins 的齿轮菜单 → Install Plugin from Disk…，选择含 `plugin.toml` 的工程目录（未签名会弹警告）。

需要支持 **插件 API 1.19** 的 OpenIDEA（同一主版本内可使用更新的 API）。这里的 1.19 指插件接口版本，应用自身有独立的版本号。

## 四、使用方法

### 4.1 快捷键与命令

| 命令 | Windows / Linux | macOS | 说明 |
|---|---|---|---|
| `正向循环命名风格 (Cycle)` | `Shift+Alt+N` | `Shift+Option+N` | 正向循环前进一步 |
| `反向循环命名风格 (Backward)` | `Shift+Alt+B` | `Shift+Option+B` | 反向循环后退一步 |
| `选择命名风格（实时预览）…` | `Shift+Alt+K` | `Shift+Option+K` | 弹出带实时转换预览的风格选择器 |
| `批量转换选区内标识符…` | — | — | 按语言转换选区内可识别的完整名称 |
| `转为 <Style>`（9 个） | — | — | 一键直达指定命名风格 |

以上 13 个常用命令均已收拢到编辑器右键菜单的 **`OiCamelCase ▸`** 子菜单中；也可在 Settings › Keymap 搜索 `OiCamelCase` 自定义键位，或通过 Find Action（macOS `⌘⇧A`，Windows/Linux `Ctrl+Shift+A`）触发。

**权限**　`editor.read` 读取当前编辑器中的文本与选区，`editor.write` 提交转换和恢复光标，`storage` 仅保存已提醒的快捷键版本，不保存文件内容或路径。

### 4.2 光标取词、选区与包裹符号

- **没有选区**时，光标停在 `foo.bar` 的 `bar` 上只会转换 `bar`。默认 `auto` 在代码中将 `a-b` 识别为减法，在 CSS、HTML、YAML、JSON、Markdown 等文本和配对引号中识别连字符词。显式设置 `always` 会把 `a-b` 当成一个词。首尾及连续的减号始终保留。
- **连续转换**时，插件会记住同一文档、同一版本、同一位置刚生成的点号词、连字符词和含空格的词。选择 `never` 后，即使在引号中或刚生成连字符词，光标取词也不会跨越 `-`。
- **代码中的完整表达式**（如 `return userName;`、`this.userName`）会跳过。如需转换短语或点号分隔的配置名，可在纯文本或配置文件中选中整段，或选中配对引号内的名称。
- **有选区**时只处理选区内容。循环、直达和预览可以转换单独选中的关键字或类型名，例如将 Java 的 `String` 转为 `string`。默认保留外层引号、括号及尾随的 `,`、`;`、`:`（例如选中 `"user_name",` 会变为 `"USER_NAME",`）。
- **前导/尾随下划线**：默认保留连续的首尾 `_`（例如 `_userName` → `_user_name`，`__init__` → `__INIT__`）。

### 4.3 多行、多光标与批量转换

- 多行选区逐行独立前进，行数、缩进和 `\n` / `\r\n` 全部保留。
- 多光标、多选区各自独立前进；重叠选区只应用一次。
- 多目标预览优先用含数字的名称作示例。即使某些风格在示例上看起来相同，也可以分别选择它们。
- 选中代码后执行 **批量转换选区内标识符…**。只处理完整选中的名称，重叠部分仅计一次。预览或提交期间文档版本变化时，整次取消，请重新选择后执行。
- 一次命令的所有修改合并成**单一撤销步骤**，按一次 `⌘Z` / `Ctrl+Z` 即可整体回退。

#### 批量转换的范围

| 文件 | 转换规则 |
|---|---|
| JSON / JSONC | 只处理没有转义的键名，保留字符串值、布尔值、数字和 `null`。若同一对象会出现重名键，整次转换取消。 |
| SQL、Java、Kotlin、Scala、JavaScript、TypeScript、Python、Rust | 按词法规则跳过识别出的关键字、注释、字符串和数字。目标限于 camelCase、PascalCase、snake_case 和 SCREAMING_SNAKE_CASE，避免向代码中插入空格、减号或点号。 |
| 纯文本 | 支持九种目标风格。引号或注释中的内容默认保留。 |
| 其他语言 | 批量命令跳过，仍可用普通命令转换明确选中的单个名称。 |

例如将 `SELECT user_id FROM sys_user WHERE status='IN_PROGRESS';` 批量转为 camelCase，结果是 `SELECT userId FROM sysUser WHERE status='IN_PROGRESS';`。

在纯文本中，批量转小驼峰会将 `user_id, order_no` 改为 `userId, orderNo`。重复字段也可以一起转换。

#### 将 JSON 键名批量转为小驼峰

在 JSON 或 JSONC 文件中选中对象或数组，右键选择 **OiCamelCase → 批量转换选区内标识符… → camelCase**。

转换前

```json
[{"user_id": 17, "display_name": "order_no", "paid_total": 7.00}]
```

转换后

```json
[{"userId": 17, "displayName": "order_no", "paidTotal": 7.00}]
```

批量命令只转换未转义的键名。字符串值 `"order_no"` 和数字 `7.00` 都保留原样。

JSON 数组中的不同对象可以各有一个 `userId`。如果同一个对象同时有 `user_id` 和 `userId`，转换后会重名，整次操作取消。循环、直达和预览也会检查选区外的同级键。开启 `notifyOnSkip` 可查看跳过原因。

#### 选区与语言规则

普通命令不会改写 JSON 转义序列或引号外的字面量。若光标取词包含了 `\n` 的 `n`，可单独选中后面的单词再转换。

**源码批量转换**　可以转换选区内完整的类型名、成员名、函数名、导入名和形参。例如将 `row.user_id = load_user()` 批量转为小驼峰，会得到 `row.userId = loadUser()`。

选区外有同名变量时，选区内的名称仍可转换。插件不检查源码中的重名或引用关系，也不会同步修改选区外的引用或字符串中的插值。需要同步更新引用时，请使用 IDE 的重命名功能。

普通转换会尽量让光标跟随原来的字符。单独打开文件时若 OpenIDEA 显示受限模式，请在可信项目中使用插件。

**连续转换与大文件**　转小驼峰时，`user_i_d` 会得到 `userId`。配置保护词 `MySQL` 后，`my_sql_client` 会得到 `mysqlClient`。再次执行相同命令不会再次改名。如果这些结果与已有同级键重名，会取消整次操作。

大选区优先排除不变的前后文本和大段间隔，仍只需一次撤销。若单次提交仍超过 8 MiB 替换文本或 10,000 处编辑，插件会保留原文并提示缩小选区。此提示不受 `notifyOnSkip` 开关影响。

**SQL 批量转换**　可以单独转换别名，也可以一起转换列名、函数名和参数名。选中 SQL 中的 `user_id = #{user_id}, order_no = ${order_no}` 转小驼峰，会得到 `userId = #{userId}, orderNo = ${orderNo}`。引号内的内容保持原样。若检测到同一语句内不同列名会合并，插件会取消整次转换。检查范围包括选区外的列名和识别出的带引号列名。

处理通用 SQL 或 MySQL 时，如果检测到方括号用法有歧义，或反斜杠导致引号边界不明确，插件会取消转换。插件不连接数据库，也不验证列是否存在。某些方言中的带引号列名或别名冲突可能漏检。执行 SQL 前，请核对目标列、别名引用和参数绑定。

## 五、插件设置（Settings › Plugins › OiCamelCase）

支持全局配置与按项目覆盖：

| 设置项 | 默认值 | 说明 |
|---|---|---|
| `cycleStyles` | `["camelCase", "PascalCase", "snake_case", "SCREAMING_SNAKE_CASE", "kebab-case"]` | 参与循环的风格及顺序（下拉选择新增、支持调序与删除；重复项运行时自动去重） |
| `digitMode` | `"cycle"` | 数字处理策略：`cycle` / `split` / `previous` / `next` |
| `hyphenInWord` | `"auto"` | `auto` 按语言取词，`always` 将单个词内连字符视为分隔符，`never` 在连字符处断开 |
| `preserveAffixes` | `true` | 是否保留前导/尾随下划线（如 `_userName`） |
| `preserveWrappers` | `true` | 显式选区是否保留外层引号/括号及尾随 `;`/`,`/`:` |
| `protectedWords` | `[]` | 按词典拼写恢复专有名词，例如 `MySQLClient`、`getMySQLClient`。小驼峰的首词仍用小写，如 `mysqlClient` |
| `notifyOnSkip` | `false` | 找不到可转换目标、版本冲突或批量完成时提示。已符合目标风格的单词保持静默 |

## 六、文本不会被修改的情况

普通单步循环/直达命令会跳过以下内容（默认静默写 Warn 日志；开启 `notifyOnSkip` 时显示轻量提示）：

- 纯数字，如 `123` 或纯下划线 `___`
- 含中文或其他非 ASCII 字母，如 `用户名`
- 含等号、复杂空格语句等非标识符代码行，如 `String user_name = "a";`（此类场景请使用“批量转换选区内标识符”命令）
- 混合分隔符，如 `user-_name`
- 光标处没有单词，或当前没有聚焦的编辑器

## 七、常见问题

| 现象 | 处理方式 |
|---|---|
| 市场里搜不到 | 确认 IDE 支持插件 API 1.19 或更高的 1.x 版本。市场索引有延迟，可在 Plugins 齿轮菜单点 Rescan Plugins |
| 旧 U 触发 IDE 内置转换 | 在「设置 → 按键映射」搜索 `code.cycleCase`，确认并移除它对 U 组合键的占用后应用，或直接使用新默认键 `Shift+Alt+N` |
| Java 里光标放在 `a-b` 减法上把整个表达式合并了 | 检查全局和项目设置，若保留了旧值 `always`，可改为 `auto` 或 `never` |
| 带数字的变量要按太多次 | 在设置里将 `digitMode` 从 `cycle` 改为 `previous`（或 `split` / `next`） |
| 安装后未加载 | 打开 Help › Show Log 查看原因，确认已授予 `editor.read` / `editor.write` / `storage` |

日志入口：**Help › Show Log in Finder / Explorer / Files**，插件输出带 `suncall.oi.camelcase` 前缀。

## 八、反馈与许可

- 问题与建议：[github.com/Jonni-java/OiCamelCase/issues](https://github.com/Jonni-java/OiCamelCase/issues)
- 作者网站：[suncall.net](https://suncall.net)
- 本项目以 Apache-2.0 协议开源，详见仓库根目录的 `LICENSE`
