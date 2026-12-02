# OiCamelCase 使用帮助

> 日出来电（SunCall）出品 · 官网：[suncall.net](https://suncall.net)

OiCamelCase 是 OpenIDEA 的命名风格转换插件：把光标所在的标识符（或选中的文本）在 **camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case** 之间循环切换，每按一次快捷键前进一步。带数字的标识符还会依次经过三种数字处理方式。

- 出品：日出来电（SunCall）
- 官网：[suncall.net](https://suncall.net)
- 源码：[github.com/Jonni-java/OiCamelCase](https://github.com/Jonni-java/OiCamelCase)
- 国内镜像 Gitee：[gitee.com/jonniyang/oi-camel-case](https://gitee.com/jonniyang/oi-camel-case.git)
- 国内镜像 GitCode：[gitcode.com/J_onni/OiCamelCase](https://gitcode.com/J_onni/OiCamelCase.git)
- 许可：Apache-2.0
- 当前版本：0.1.0
- 平台：仅 OpenIDEA，不支持 JetBrains IDEA

## 一、这个插件解决什么问题

写 Java 后端代码时，同一个概念经常要在多种命名风格之间切换：数据库字段是 `user_name`，Java 字段要写成 `userName`，常量要写成 `USER_NAME`，REST 路径又变成 `user-name`。手工改写容易漏字母、漏大小写，还会留下多次撤销记录。

OiCamelCase 把这件事变成一次按键：选中文本或把光标放在单词上，按下快捷键，命名风格前进一步。

## 二、功能一览

### 2.1 五种基础风格

| 风格 | 示例 |
|---|---|
| camelCase | `userName` |
| PascalCase | `UserName` |
| snake_case | `user_name` |
| SCREAMING_SNAKE_CASE | `USER_NAME` |
| kebab-case | `user-name` |

### 2.2 三种数字处理方式

数字指连续的 ASCII 数字串，例如 `2`、`64`。同一个标识符在每种风格下都有三种数字处理方式：

| 方式 | 规则 | `user2Name` | `base64` | `HTTP2` |
|---|---|---|---|---|
| split | 数字独立成段 | `user_2_name` | `base_64` | `HTTP_2` |
| previous | 数字粘住前一个词 | `user2_name` | `base64` | `HTTP2` |
| next | 数字粘住后一个词 | `user_2name` | `base_64` | `HTTP_2` |

数字在末尾时没有“后一个词”，所以 next 与 split 结果相同。

### 2.3 完整循环

5 种风格 × 3 种数字方式 = 15 个逻辑步骤，每种风格内部依次为 split → previous → next。以 `user2Name` 为例，连续按键看到的是（结果与当前文本相同的步骤自动跳过，共 11 个可见形态）：

```text
user2Name → User2Name → user_2_name → user2_name → user_2name
          → USER_2_NAME → USER2_NAME → USER2NAME
          → user-2-name → user2-name → user-2name → user2Name …
```

不含数字的文本只有 5 个可见形态，例如：

```text
userName → UserName → user_name → USER_NAME → user-name → userName …
```

## 三、安装

三种方式任选：

1. **插件市场**：Settings › Plugins › Marketplace，搜索 OiCamelCase 安装，按提示允许 `editor.read` / `editor.write`。
2. **包文件**：Settings › Plugins 的齿轮菜单 → Install Plugin from Package File…，选择 `suncall.oi.camelcase-0.1.0.oiplugin`。
3. **本地目录**：Settings › Plugins 的齿轮菜单 → Install Plugin from Disk…，选择含 `plugin.toml` 的工程目录（未签名会弹警告）。

要求 OpenIDEA 1.18 及以上。

## 四、使用方法

### 4.1 快捷键

| 平台 | 默认键位 |
|---|---|
| Windows / Linux | `Shift+Alt+U` |
| macOS | `Shift+Option+U` |

可在 Settings › Keymap 搜索 `OiCamelCase` 重新绑定；也可以从 Find Action（macOS `⌘⇧A`，Windows/Linux `Ctrl+Shift+A`）执行 `OiCamelCase: Cycle Naming Style`。

### 4.2 光标取词与选区

- **没有选区**：自动取光标所在的单词。单词字符为 ASCII 字母、数字、`_`、`-`；`.` 不算，所以在 `foo.bar` 上按快捷键只转换 `bar`。
- **有选区**：只处理选区内容。

### 4.3 多行与多光标

- 多行选区逐行独立前进：每行单独判断当前风格，行数、缩进、`\n` / `\r\n` 全部保留。
- 每一行只转换去掉首尾空白后的核心文本；行里带分号、等号、引号等内容时该行原样保留。
- 多光标、多选区都支持，每个位置独立前进；重叠的选区只应用一次。

### 4.4 撤销

一次命令的所有修改合并成一次编辑，按一次 `⌘Z` / `Ctrl+Z` 即可整体回退。

## 五、文本不会被修改的情况

以下内容保持原样，只在 IDE 日志里写一条警告，不会弹出错误框：

- 纯数字，如 `123`
- 含中文或其他非 ASCII 字母，如 `用户名`
- 含标点、空格、括号、引号等非标识符字符，如 `user_name;`
- 混合分隔符，如 `user-_name`
- 光标处没有单词，或当前没有聚焦的编辑器

这是有意的设计：宁可不改，也不会吞掉你代码里的字符。

## 六、单单词与缩写

- 单单词（`user`）的 camel / snake / kebab 形态本身相同，可见序列是 `user → User → USER → …`，少于 5 个形态属于字符串本身的歧义。
- 缩写会被正确切分：`HTTPUrl` 转到 snake 时是 `http_url`，不会出现 `hTTPUrl`；`XMLParser` → `xml_parser`。

## 七、常见问题

| 现象 | 处理方式 |
|---|---|
| 市场里搜不到 | 确认 IDE 版本 ≥ 1.18；市场索引有延迟，可在 Plugins 齿轮菜单点 Rescan Plugins |
| 快捷键没反应 | 可能被系统或其他插件占用，在 Keymap 里换个键位；确认光标在可编辑的编辑器内 |
| 文本没变化 | 属于第五节列出的情况，查看日志里对应的警告 |
| 安装后未加载 | 打开 Help › Show Log 查看原因，确认已授予 `editor.read` / `editor.write` |
| 改代码后想立即生效 | 开发目录方式加载时，执行 Find Action 的 Reload Plugins |

日志入口：**Help › Show Log in Finder / Explorer / Files**，插件输出带 `suncall.oi.camelcase` 前缀。

## 八、反馈与许可

- 问题与建议：[github.com/Jonni-java/OiCamelCase/issues](https://github.com/Jonni-java/OiCamelCase/issues)
- 作者网站：[suncall.net](https://suncall.net)
- 本项目以 Apache-2.0 协议开源，详见仓库根目录的 `LICENSE`
