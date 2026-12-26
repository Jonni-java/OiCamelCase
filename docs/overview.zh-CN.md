# ⚠️ 0.2.0 快捷键已更改

**正向 `Shift+Alt+N`　反向 `Shift+Alt+B`　预览 `Shift+Alt+K`**

macOS 将 Alt 换成 Option。**旧版 `Shift+Alt+U` 空闲时仍能正向循环**，已有的个人绑定优先。升级后可以直接继续使用。

> **恢复新版默认键 N / B / K**
> 打开「设置 → 按键映射」，搜索 `OiCamelCase`，右键自定义过的正向、反向或预览命令，选择「重置快捷键」，再应用。旧版 U 是独立兼容入口，可单独解绑。
>
> **想用回旧键？**
> 搜索 `code.cycleCase`（Cycle Identifier Case）。确认该命令占用了 `Shift+Alt+U` 后，移除这项绑定并应用。U 空闲后兼容入口即可使用。若要把 U 直接绑给正向命令，先移除「旧版 U 正向循环」的绑定。

首次使用 0.2.0 时会收到一次提醒。插件只在私有存储中记录已提醒的版本，不改个人键位。

---

## OiCamelCase

把光标所在的标识符（或选中的文本）在 **camelCase、PascalCase、snake_case、SCREAMING_SNAKE_CASE、kebab-case、dot.case、Train-Case、space case、Title Case** 之间自由转换。

- **正反向循环**：`Shift+Alt+N`（macOS `Shift+Option+N`）前进一步，`Shift+Alt+B`（macOS `Shift+Option+B`）后退一步；默认循环保持 5 种经典风格 + 3 种数字模式，并自动对同一周期内的重复形态去重。
- **可自定义设置**：在 **Settings › Plugins › OiCamelCase** 自定义循环风格与顺序、固定数字处理方式（`cycle` / `split` / `previous` / `next`）、保留首尾下划线、保留选区外层引号/标点、自定义保护词（如 `MySQL`、`OAuth`、`iOS`）以及按语言自动控制 `-` 取词。
- **直达与实时预览**：提供 `Pick Naming Style…` 实时预览选择器、9 个风格直达命令、编辑器右键菜单，以及批量转换选区内完整标识符的命令。
- **单一撤销步骤**：多行、多光标和批量转换均合并为一次编辑，按一次撤销即可整体回退。

**作者网站**：SunCall 的个人网站 — [suncall.net](https://suncall.net)

**批量转小驼峰**　选中字段清单或 JSON，在右键菜单中选择 OiCamelCase → 批量转换选区内标识符 → camelCase。批量转换 JSON / JSONC 时只修改未转义的键。所有命令都会阻止同一对象内出现新的重名键，不同对象可共用字段名。

**使用范围**　需要 OpenIDEA 插件 API 1.19 或更高的 1.x 版本。循环、直达和预览可以转换单独选中的关键字或类型名。SQL 和源码批量转换提供四种风格，处理选区内的完整标识符，跳过识别出的关键字、字符串、数字和注释。函数名、成员名、导入名和参数名都可转换。若检测到 SQL 列名冲突或引号、方括号用法有歧义，插件会取消转换。选区外的引用保持原样，如需同步更新，请使用 IDE 的重命名功能。文档版本变化时取消本次写入。

**权限**　`editor.read` 读取当前编辑器中的文本与选区，`editor.write` 提交转换和恢复光标，`storage` 仅保存已提醒的快捷键版本，不保存文件内容或路径。
