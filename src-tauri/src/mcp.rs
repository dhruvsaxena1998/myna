//! `myna mcp`: the user's meetings for their own agents (Claude Code, Codex…), an MCP server over stdio. Started by
//! the agent, beside the app or without it; no window, no Tauri. Opens the database read-only and checks the
//! Settings switch on every call. Stdout carries only the protocol.

use crate::agent_read::{self, Index};
use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool, ToolAnnotations};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const HOW: &str = "The user's meetings recorded with Myna. \"Me\" in a transcript is the user. Times are hh:mm:ss from the meeting's start. \
Find a meeting with list_meetings or search_meetings, then read it with get_summary or get_transcript. Lines the user left out of their notes are never returned.";

/// The data folder: the installed app's, or a dev build's own. `MYNA_DIR` points it elsewhere (tests).
fn data_dir() -> PathBuf {
    dir_from(std::env::var_os("MYNA_DIR"), std::env::var_os("HOME"))
}

fn dir_from(myna_dir: Option<OsString>, home: Option<OsString>) -> PathBuf {
    if let Some(d) = myna_dir {
        return d.into();
    }
    let home = home.map(PathBuf::from).unwrap_or_default();
    home.join("Library/Application Support").join(if cfg!(debug_assertions) { "Myna Dev" } else { "Myna" })
}

struct Reader {
    db: Option<Connection>,
    index: Index,
    /// The data folder, `data_dir()` outside tests.
    dir: PathBuf,
}

#[derive(Clone)]
struct Server(Arc<Mutex<Reader>>);

fn tool(name: &'static str, description: &'static str, props: Value, required: &[&str]) -> Tool {
    let schema: JsonObject = serde_json::from_value(json!({ "type": "object", "properties": props, "required": required })).unwrap();
    Tool::new(name, description, Arc::new(schema)).with_annotations(ToolAnnotations::new().read_only(true))
}

fn tools() -> Vec<Tool> {
    let id = json!({ "type": "integer", "description": "The meeting's id, the number after # in list_meetings or search_meetings." });
    vec![
        tool(
            "list_meetings",
            "The user's meetings, newest first, one a line: #id · title · start · length · app · speakers.",
            json!({
                "since": { "type": "string", "description": "Only meetings on or after this day, YYYY-MM-DD." },
                "until": { "type": "string", "description": "Only meetings on or before this day, YYYY-MM-DD." },
                "app": { "type": "string", "description": "Only meetings in this app, e.g. Chrome, Slack, Teams." },
                "limit": { "type": "integer", "description": "At most this many (default 20)." }
            }),
            &[],
        ),
        tool(
            "search_meetings",
            "Full-text search over every meeting's transcript, title and summary, best match first. Each hit: the meeting, then who said it and when, with a snippet (**match**).",
            json!({
                "query": { "type": "string", "description": "Words to find; word forms match (reserve finds reservations)." },
                "limit": { "type": "integer", "description": "At most this many hits (default 20)." }
            }),
            &["query"],
        ),
        tool(
            "get_transcript",
            "What was said in a meeting: \"Speaker hh:mm:ss\" then the words, as cleaned up by Myna. Long meetings come in parts: the answer ends with where to carry on.",
            json!({
                "id": id,
                "from": { "type": "string", "description": "Start here, hh:mm:ss." },
                "to": { "type": "string", "description": "Stop here, hh:mm:ss." },
                "original": { "type": "boolean", "description": "What Myna heard before cleanup, instead of the cleaned text." }
            }),
            &["id"],
        ),
        tool("get_summary", "A meeting's summary, as Markdown: the version the user has on show.", json!({ "id": id }), &["id"]),
    ]
}

impl Server {
    /// One tool call's answer, or the sentence the agent should see.
    fn answer(&self, name: &str, a: &JsonObject) -> Result<String, String> {
        let mut r = self.0.lock().unwrap();
        if r.db.is_none() {
            let path = r.dir.join("myna.sqlite");
            if !path.exists() {
                return Err(format!("Myna's data isn't on this Mac at {}.", path.display()));
            }
            let db = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(|e| format!("Couldn't open Myna's data: {e}"))?;
            db.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e| e.to_string())?;
            r.db = Some(db);
        }
        let Reader { db, index, .. } = &mut *r;
        let db = db.as_ref().unwrap();
        agent_read::allowed(db)?;
        let text = |k: &str| a.get(k).and_then(Value::as_str);
        let limit = a.get("limit").and_then(Value::as_u64).unwrap_or(20).min(100) as usize;
        let time = |k: &str| text(k).map(|t| agent_read::parse_hms(t).ok_or_else(|| format!("\"{t}\" isn't a time like 00:41:12."))).transpose();
        let id = || a.get("id").and_then(Value::as_i64).ok_or_else(|| "Which meeting? Give its id.".to_string());
        match name {
            "list_meetings" => agent_read::list(db, text("since"), text("until"), text("app"), limit),
            "search_meetings" => index.search(db, text("query").unwrap_or_default(), None, limit),
            "get_transcript" => agent_read::transcript(db, id()?, time("from")?, time("to")?, a.get("original").and_then(Value::as_bool).unwrap_or(false), agent_read::CAP),
            "get_summary" => agent_read::summary(db, id()?),
            _ => Err(format!("Myna has no tool called {name}.")),
        }
    }
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let info = Implementation::new("myna", env!("CARGO_PKG_VERSION"));
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_server_info(info).with_instructions(HOW)
    }

    async fn list_tools(&self, _: Option<PaginatedRequestParams>, _: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult { tools: tools(), ..Default::default() })
    }

    async fn call_tool(&self, req: CallToolRequestParams, _: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        let (me, name, args) = (self.clone(), req.name.to_string(), req.arguments.unwrap_or_default());
        // SQLite and the index build block: off the async threads.
        let r = tauri::async_runtime::spawn_blocking(move || me.answer(&name, &args)).await.unwrap_or_else(|e| Err(e.to_string()));
        Ok(CallToolResponse::Complete(reply(r)))
    }
}

/// An answer, or the sentence the agent sees as the tool's error.
fn reply(r: Result<String, String>) -> CallToolResult {
    match r {
        Ok(t) => CallToolResult::success(vec![ContentBlock::text(t)]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    }
}

/// Serves until the agent closes stdin.
pub fn run() -> Result<(), String> {
    let index = Index::new()?;
    let server = Server(Arc::new(Mutex::new(Reader { db: None, index, dir: data_dir() })));
    tauri::async_runtime::block_on(async move {
        let running = server.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
        running.waiting().await.map(drop).map_err(|e| e.to_string())
    })
}

// Factory job 437 (#441). Each test has its own temporary data folder; none reads the real one or sets MYNA_DIR.
#[cfg(test)]
mod tests {
    use super::*;

    fn server(dir: &std::path::Path) -> Server {
        Server(Arc::new(Mutex::new(Reader { db: None, index: Index::new().unwrap(), dir: dir.to_path_buf() })))
    }

    /// A data folder with `meetings` done meetings, and the Settings switch at `on`.
    fn data(meetings: usize, on: bool) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        for i in 1..=meetings {
            db.execute("INSERT INTO meeting(id, title, started, duration_ms, state) VALUES (?1, 'Standup', 1764498660000, 60000, 'done')", [i as i64]).unwrap();
        }
        crate::storage::write_switch(&db, agent_read::ON, on).unwrap();
        tmp
    }

    fn args(v: Value) -> JsonObject {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn the_data_folder_is_myna_dir_or_the_dev_folder_under_home() {
        assert_eq!(dir_from(Some("/tmp/x".into()), Some("/Users/a".into())), PathBuf::from("/tmp/x"));
        // Tests are debug builds, so the dev build's folder.
        assert_eq!(dir_from(None, Some("/Users/a".into())), PathBuf::from("/Users/a/Library/Application Support/Myna Dev"));
        assert_eq!(dir_from(None, None), PathBuf::from("Library/Application Support/Myna Dev"));
    }

    #[test]
    fn no_database_says_where_it_looked() {
        let tmp = tempfile::tempdir().unwrap();
        let e = server(tmp.path()).answer("list_meetings", &JsonObject::new()).unwrap_err();
        assert!(e.starts_with("Myna's data isn't on this Mac at "), "{e}");
        assert!(e.contains(&tmp.path().display().to_string()), "{e}");
    }

    #[test]
    fn the_settings_switch_off_answers_nothing() {
        let tmp = data(1, false);
        let e = server(tmp.path()).answer("list_meetings", &JsonObject::new()).unwrap_err();
        assert!(e.contains("turned off"), "{e}");
    }

    #[test]
    fn bad_calls_say_what_is_wrong() {
        let tmp = data(1, true);
        let s = server(tmp.path());
        assert_eq!(s.answer("delete_meetings", &JsonObject::new()).unwrap_err(), "Myna has no tool called delete_meetings.");
        assert_eq!(s.answer("get_summary", &JsonObject::new()).unwrap_err(), "Which meeting? Give its id.");
        assert_eq!(s.answer("get_transcript", &args(json!({ "id": "1" }))).unwrap_err(), "Which meeting? Give its id.");
        assert_eq!(s.answer("get_transcript", &args(json!({ "id": 1, "from": "soon" }))).unwrap_err(), "\"soon\" isn't a time like 00:41:12.");
        assert_eq!(s.answer("get_transcript", &args(json!({ "id": 1, "to": "1:x" }))).unwrap_err(), "\"1:x\" isn't a time like 00:41:12.");
    }

    #[test]
    fn list_shows_twenty_by_default_and_never_more_than_a_hundred() {
        let tmp = data(120, true);
        let s = server(tmp.path());
        let lines = |a: Value| s.answer("list_meetings", &args(a)).unwrap().lines().filter(|l| l.starts_with('#')).count();
        assert_eq!(lines(json!({})), 20);
        assert_eq!(lines(json!({ "limit": 5 })), 5);
        assert_eq!(lines(json!({ "limit": 500 })), 100);
    }

    #[test]
    fn each_tool_reaches_its_reader() {
        let tmp = data(1, true);
        let s = server(tmp.path());
        assert!(s.answer("search_meetings", &args(json!({ "query": "standup" }))).unwrap().contains("#1"));
        assert_eq!(s.answer("search_meetings", &JsonObject::new()).unwrap_err(), "Search for some words.");
    }

    // trial-1 C13: each of get_transcript and get_summary returns its own text, not the other's.
    #[test]
    fn transcript_and_summary_each_reach_their_reader() {
        let tmp = data(1, true);
        let db = crate::storage::open(tmp.path()).unwrap();
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 4000, 8000, 'Me', 'said in the room')", []).unwrap();
        db.execute("INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text, edited) VALUES (1, 'Recap', '', 'p', 'm', 1764505000000, 1, '\"unknown\"', 'written afterwards', 0)", []).unwrap();
        drop(db);
        let s = server(tmp.path());
        let t = s.answer("get_transcript", &args(json!({ "id": 1, "from": "00:00:01", "original": true }))).unwrap();
        assert!(t.contains("said in the room") && !t.contains("written afterwards"), "{t}");
        let m = s.answer("get_summary", &args(json!({ "id": 1 }))).unwrap();
        assert!(m.contains("written afterwards") && !m.contains("said in the room"), "{m}");
    }

    #[test]
    fn four_read_only_tools_with_their_required_arguments() {
        let t = tools();
        let names: Vec<&str> = t.iter().map(|t| t.name.as_ref()).collect();
        assert_eq!(names, ["list_meetings", "search_meetings", "get_transcript", "get_summary"]);
        let required: Vec<Value> = t.iter().map(|t| t.input_schema["required"].clone()).collect();
        assert_eq!(required, [json!([]), json!(["query"]), json!(["id"]), json!(["id"])]);
        assert!(t.iter().all(|t| t.annotations.as_ref().and_then(|a| a.read_only_hint) == Some(true)));
    }

    #[test]
    fn errors_reach_the_agent_as_tool_errors() {
        assert_eq!(reply(Ok("hi".into())).is_error, Some(false));
        assert_eq!(reply(Err("no".into())).is_error, Some(true));
    }
}
