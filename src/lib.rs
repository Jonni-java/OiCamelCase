//! OiCamelCase: cycle and convert identifiers across nine naming styles and
//! three digit modes, with configurable cycle order, protected words, live
//! Quick Pick preview, and batch identifier conversion.
//!
//! OpenIDEA only; this is not a JetBrains IDEA plugin.

use openidea_plugin::{Error, Invocation, LogLevel, Plugin, host, register_plugin};

mod adapter;
mod batch;
pub mod config;
pub mod core;
mod selection;

use adapter::{Command, RecentEdits};
use config::PluginConfig;

#[derive(Default)]
pub struct OiCamelCase {
    recent: RecentEdits,
}

impl Plugin for OiCamelCase {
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
        Ok(None)
    }
}

register_plugin!(OiCamelCase);
