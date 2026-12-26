//! OiCamelCase: cycle and convert identifiers across nine naming styles and
//! three digit modes, with configurable cycle order, protected words, live
//! Quick Pick preview, and batch identifier conversion.
//!
//! OpenIDEA only; this is not a JetBrains IDEA plugin.

use openidea_plugin::{
    Context, Error, Invocation, LogLevel, NotificationLevel, Plugin, host, register_plugin,
};

mod adapter;
mod batch;
pub mod config;
pub mod core;
mod selection;

use adapter::{Command, RecentEdits};
use config::PluginConfig;

/// 仅在快捷键有调整的版本更新标记，避免后续每次发布都打扰用户。
const SHORTCUT_NOTICE: &str = "0.2.0";

/// 私有存储只记录已提示的快捷键版本，不写入文档内容、路径或用户键位。
/// 存储失败时返回宿主错误，调用方继续执行编辑命令。
fn announce_shortcuts() -> Result<(), Error> {
    const KEY: &str = "shortcut-notice";
    if host::storage::get(KEY)?.as_deref() == Some(SHORTCUT_NOTICE) {
        return Ok(());
    }
    let (title, body) = if adapter::is_zh_locale() {
        (
            "OiCamelCase 0.2.0 · 快捷键已更新",
            "Shift+Alt+N 正向，B 反向，K 预览。Mac 用 Option 代替 Alt。旧 U 空闲时仍可用。\n在「设置 → 按键映射」搜索 OiCamelCase，右键自定义过的命令，选择「重置快捷键」并应用。旧 U 被占用时可搜索 code.cycleCase。",
        )
    } else {
        (
            "OiCamelCase 0.2.0 · Shortcuts changed",
            "Shift+Alt+N cycles forward, B goes back, K previews. Use Option on Mac. The old U shortcut works when free.\nFind OiCamelCase in Settings → Keymap, right-click a customized command and choose Reset Shortcuts for the new defaults.",
        )
    };
    host::notify(NotificationLevel::Info, title, body);
    host::storage::set(KEY, SHORTCUT_NOTICE)
}

/// 复合词范围只属于当前实例，快捷键提醒跨空闲回收和重启保留。
#[derive(Default)]
pub struct OiCamelCase {
    recent: RecentEdits,
    check_shortcut_notice: bool,
}

impl Plugin for OiCamelCase {
    /// 激活可能没有窗口。等到第一条有效编辑器命令时再向对应窗口发送通知。
    fn activate(&mut self, ctx: &Context) -> Result<(), Error> {
        self.check_shortcut_notice = ctx.has("storage");
        Ok(())
    }

    /// 从命令触发时的编辑器读取一次快照。未聚焦时不修改文档，未知命令返回错误。
    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        let command =
            Command::parse(id).ok_or_else(|| Error::from(format!("unknown command {id}")))?;
        let Some(editor) = ctx.editor() else {
            host::log(LogLevel::Warn, "OiCamelCase: no editor is focused");
            return Ok(None);
        };
        adapter::run(&editor, command, &PluginConfig::load(), &mut self.recent);
        if std::mem::take(&mut self.check_shortcut_notice)
            && let Err(error) = announce_shortcuts()
        {
            host::log(
                LogLevel::Warn,
                &format!("OiCamelCase: shortcut notice unavailable: {error}"),
            );
        }
        Ok(None)
    }
}

register_plugin!(OiCamelCase);
