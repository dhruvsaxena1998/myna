// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `myna mcp`: an agent started Myna as its MCP server. Nothing of the app starts.
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        if let Err(e) = myna_lib::mcp::run() {
            eprintln!("myna mcp: {e}");
            std::process::exit(1);
        }
        return;
    }
    myna_lib::run()
}
