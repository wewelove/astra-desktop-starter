//! Minimal real plugin binary answering the v1 `Ping` command.
//!
//! It uses `app-plugin-sdk` so the host integration test can exercise the
//! protocol end-to-end over real stdio pipes.

use std::io::{BufReader, stdin, stdout};

use app_plugin_protocol::Command;
use app_plugin_sdk::{PluginHandler, serve};

const PLUGIN_ID: &str = "org.astra.ping";

struct PingHandler;

impl PluginHandler for PingHandler {
    fn handle(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::Ping { .. } => Ok(()),
        }
    }
}

fn main() -> std::process::ExitCode {
    let mut reader = BufReader::new(stdin());
    let mut writer = stdout().lock();
    let mut handler = PingHandler;
    match serve(&mut reader, &mut writer, PLUGIN_ID, &mut handler) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("plugin {PLUGIN_ID} failed: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
