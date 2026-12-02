# OiCamelCase

把光标所在的标识符（或选中的文本）按 **camelCase → PascalCase → snake_case → SCREAMING_SNAKE_CASE → kebab-case** 循环切换，每按一次前进一步。

- 带数字的标识符还会依次经过 **三种数字处理方式**：`user_2_name`、`user2_name`、`user_2name`，与 5 种风格组合成 15 步。
- 结果与原文相同的步骤自动跳过，所以实际可见的形态通常少于 15 个。
- 没有选区时自动取光标所在的单词；多行选区逐行独立转换，缩进和换行符保持不变。
- 一次命令只产生一个撤销步骤。

**快捷键**：Windows / Linux 为 `Shift+Alt+U`，macOS 为 `Shift+Option+U`；可在快捷键面板重新绑定。

**作者网站**：SunCall 的个人网站 — [suncall.net](https://suncall.net)

**已知限制**：只适用于 OpenIDEA，不能用于 JetBrains IDEA；纯数字、含中文、含分号等非标识符文本不做改动，只写一条 Warn 日志；第一版不支持整段代码的批量转换。
