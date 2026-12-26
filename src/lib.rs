//! OiCamelCase: cycle identifiers through five naming styles and three digit
//! modes. OpenIDEA only; this is not a JetBrains IDEA plugin.

use std::collections::HashMap;

use openidea_plugin::{host, register_plugin, Error, Invocation, LogLevel, Plugin};

mod adapter;
pub mod config;
pub mod core;

use core::Variant;

#[derive(Default)]
pub struct OiCamelCase {
    /// Maps a text produced by this plugin to the variant that produced it.
    /// Instance memory is a cache; it is lost on idle reclaim, which only
    /// affects the ambiguous single-word cases.
    hints: HashMap<String, Variant>,
}

impl Plugin for OiCamelCase {
    fn run_command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            "cycle" => {
                let Some(editor) = ctx.editor() else {
                    host::log(LogLevel::Warn, "OiCamelCase: no editor is focused");
                    return Ok(None);
                };
                adapter::run(&editor, &mut self.hints);
                Ok(None)
            }
            _ => Err(format!("unknown command {id}").into()),
        }
    }
}

register_plugin!(OiCamelCase);
