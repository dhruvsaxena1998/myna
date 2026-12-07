// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use myna_lib::ability::{self, Start};

fn main() {
    // Lossy: an argument that isn't UTF-8 must not stop the app from starting.
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    match ability::start(&args) {
        Start::App => myna_lib::run(),
        // `myna mcp`: an agent started Myna as its MCP server. Nothing of the app starts.
        Start::Mcp => {
            if let Err(e) = myna_lib::mcp::run() {
                eprintln!("myna mcp: {e}");
                std::process::exit(1);
            }
        }
        // `myna list`, `myna help`, `myna skill setup`…: answered in the terminal. Nothing of the app starts.
        Start::Command(c) => std::process::exit(ability::terminal(c, &args)),
    }
}
