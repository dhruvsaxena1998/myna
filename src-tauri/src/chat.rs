//! Ask this meeting (#252, story 17's first build): one thread per meeting. The model gets the meeting's header and
//! Summary, never its whole transcript: it looks lines up through two tools bound to this meeting (`agent_read`),
//! at most `LOOKUPS` times a question. A model that can't take tools gets the best passages in its prompt instead;
//! one an Endpoint refused tools for is remembered, so later questions go straight there, until the Chat model is picked again.

use crate::agent_read;
use crate::ai::{Backend, Call, Cost, NO_TOOLS};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::sync::Mutex;

/// The Chat model's setting key in `ai::OWN` (Main unless the user picks one).
pub const MODEL: &str = "chat_model";
/// Models that refused tools, as "provider|model", in a JSON list.
const NO_TOOLS_KEY: &str = "chat_no_tools";
/// Lookups per question; after that the model must answer.
const LOOKUPS: usize = 8;
/// About 2K tokens a tool result.
const RESULT: usize = 8_000;
/// Exchanges of the thread sent again with each question.
const HISTORY: usize = 10;
const SECS: u64 = 120;

const SYSTEM: &str = "You answer questions about one meeting the user recorded with Myna. \"Me\" in the transcript is the user. \
You have the meeting's details and summary below; for anything else, look it up in the transcript with the tools: search_transcript finds lines, \
read_transcript reads a stretch by time. Don't guess what was said: look it up, and say so if it isn't there. Cite times as [hh:mm:ss]. \
Answer briefly, in Markdown.";

/// One message in a meeting's thread.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Msg {
    pub id: i64,
    /// "user" or "assistant".
    pub role: String,
    pub text: String,
    /// When each looked-up passage starts (ms), for "Looked up N passages"; none for a question.
    pub passages: Vec<i64>,
    /// Answered from passages put in the prompt, the model taking no tools.
    pub fallback: bool,
    /// What it looked up, in order, as the thread shows it: "Searched “locks”", "Read 00:40:00 to 00:45:00".
    pub steps: Vec<String>,
    pub model: Option<String>,
    pub cost: Option<Cost>,
    pub created: i64,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Meeting `meeting`'s thread, oldest first.
pub fn thread(db: &Connection, meeting: i64) -> Result<Vec<Msg>, String> {
    // Only rows written for this meeting: an older Myna's delete leaves them, and SQLite may give a new meeting the id.
    db.prepare("SELECT c.id, c.role, c.text, c.passages, c.model, c.cost, c.created FROM chat c JOIN meeting m ON m.id = c.meeting AND m.started = c.started WHERE c.meeting = ?1 ORDER BY c.id")
        .and_then(|mut q| {
            q.query_map([meeting], |r| {
                let passages: Option<String> = r.get(3)?;
                let p: Value = passages.and_then(|p| serde_json::from_str(&p).ok()).unwrap_or(Value::Null);
                let cost: Option<String> = r.get(5)?;
                Ok(Msg {
                    id: r.get(0)?,
                    role: r.get(1)?,
                    text: r.get(2)?,
                    passages: p["at"].as_array().map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default(),
                    fallback: p["fallback"].as_bool().unwrap_or(false),
                    steps: p["steps"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default(),
                    model: r.get(4)?,
                    cost: cost.and_then(|c| serde_json::from_str(&c).ok()),
                    created: r.get(6)?,
                })
            })
            .and_then(|r| r.collect())
        })
        .map_err(|e| format!("Couldn't read the chat: {e}"))
}

/// Clear: the thread goes.
pub fn clear(db: &Connection, meeting: i64) -> Result<(), String> {
    db.execute("DELETE FROM chat WHERE meeting = ?1", [meeting]).map(drop).map_err(|e| format!("Couldn't clear the chat: {e}"))
}

fn add(a: Cost, b: &Cost) -> Cost {
    match (a, b) {
        (Cost::Usd { usd: x }, Cost::Usd { usd: y }) => Cost::Usd { usd: x + y },
        (Cost::Unknown, _) | (_, Cost::Unknown) => Cost::Unknown,
        (Cost::Free, c) => c.clone(),
        (c, Cost::Free) => c,
    }
}

fn tools() -> [Value; 2] {
    [
        json!({"type": "function", "function": {
            "name": "search_transcript",
            "description": "Find lines in this meeting's transcript that match some words (word forms match). Each hit comes with the line before and after.",
            "parameters": {"type": "object", "properties": {
                "query": {"type": "string", "description": "The words to find."},
                "speaker": {"type": "string", "description": "Only lines said by this speaker, e.g. Me."}
            }, "required": ["query"]}
        }}),
        json!({"type": "function", "function": {
            "name": "read_transcript",
            "description": "Read this meeting's transcript from one time to another.",
            "parameters": {"type": "object", "properties": {
                "from": {"type": "string", "description": "hh:mm:ss"},
                "to": {"type": "string", "description": "hh:mm:ss"}
            }, "required": ["from", "to"]}
        }}),
    ]
}

/// A lookup in the words the thread shows while it runs.
fn step_of(c: &Call) -> String {
    let a: Value = serde_json::from_str(&c.arguments).unwrap_or(Value::Null);
    let s = |k: &str| a[k].as_str().unwrap_or_default().trim().to_string();
    match c.name.as_str() {
        "search_transcript" => format!("Searched “{}”", s("query")),
        "read_transcript" => format!("Read {} to {}", s("from"), s("to")),
        other => other.to_string(),
    }
}

/// A tool's answer for the model, and when the passages it brought start.
fn run_tool(db: &Connection, meeting: i64, c: &Call) -> (String, Vec<i64>) {
    let a: Value = serde_json::from_str(&c.arguments).unwrap_or(Value::Null);
    let r = match c.name.as_str() {
        "search_transcript" => agent_read::lookup(db, meeting, a["query"].as_str().unwrap_or_default(), a["speaker"].as_str(), 6, RESULT),
        "read_transcript" => {
            let t = |k: &str| a[k].as_str().and_then(agent_read::parse_hms);
            match (t("from"), t("to")) {
                (Some(from), to) => agent_read::transcript(db, meeting, Some(from), to, false, RESULT).map(|text| (text, vec![from])),
                _ => Err("Give from as hh:mm:ss.".into()),
            }
        }
        other => Err(format!("There's no tool called {other}.")),
    };
    r.unwrap_or_else(|e| (e, vec![]))
}

fn no_tools(db: &Connection) -> Vec<String> {
    crate::storage::read_text(db, NO_TOOLS_KEY).ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Picks the Chat model ("provider|model", or "" for Main). Picking forgets which models refused tools, so a model
/// marked by mistake, or given tools since, gets them again.
pub fn set_model(db: &Connection, pick: &str) -> Result<(), String> {
    crate::ai::feature_set(db, MODEL, pick)?;
    crate::storage::write_text(db, NO_TOOLS_KEY, "[]").map_err(|e| format!("Couldn't save the Chat model: {e}"))
}

/// Common words dropped from the fallback's search, which needs every word to match before it tries any.
const STOP: &[&str] = &[
    "a", "about", "an", "and", "are", "at", "be", "can", "could", "did", "do", "does", "for", "from", "he", "her", "him", "his", "how", "i", "in", "is", "it",
    "me", "my", "of", "on", "or", "said", "say", "says", "she", "tell", "that", "the", "their", "them", "there", "they", "this", "to", "us", "was", "we",
    "were", "what", "when", "where", "which", "who", "why", "will", "with", "would", "you",
];

/// The question's words worth searching for; the question as is when they're all common.
fn keywords(question: &str) -> String {
    let kept: Vec<&str> = question.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !STOP.contains(&w.to_lowercase().as_str())).collect();
    if kept.is_empty() { question.to_string() } else { kept.join(" ") }
}

/// Answers `question` about meeting `meeting` with the Chat model, streaming the answer so far to `on`, and keeps
/// both in the thread. The database is never locked while the model works.
pub fn ask(db: &Mutex<Connection>, open: &dyn Fn(i64) -> Result<Box<dyn Backend>, String>, meeting: i64, question: &str, on: &mut dyn FnMut(&str), step: &mut dyn FnMut(&str)) -> Result<Msg, String> {
    let question = question.trim();
    if question.is_empty() {
        return Err("Ask something.".into());
    }
    let (provider, model, header, history, tool_less) = {
        let db = db.lock().unwrap();
        let state: Option<String> = db.query_row("SELECT state FROM meeting WHERE id = ?1", [meeting], |r| r.get(0)).ok();
        if state.as_deref() != Some("done") {
            return Err("You can ask about a meeting once its notes are written.".into());
        }
        let (p, model) = crate::ai::feature(&db, MODEL)?;
        let header = agent_read::summary(&db, meeting)?;
        let all = thread(&db, meeting)?;
        let history: Vec<Msg> = all.into_iter().rev().take(HISTORY * 2).collect::<Vec<_>>().into_iter().rev().collect();
        let tool_less = no_tools(&db).contains(&format!("{}|{model}", p.id));
        (p, model, header, history, tool_less)
    };
    let backend = open(provider.id)?;
    let system = format!("{SYSTEM}\n\nThe meeting:\n{header}");
    let mut msgs = vec![json!({"role": "system", "content": system})];
    msgs.extend(history.iter().map(|m| json!({"role": m.role, "content": m.text})));
    msgs.push(json!({"role": "user", "content": question}));
    let (mut cost, mut passages, mut fallback) = (Cost::Free, vec![], tool_less);
    let mut answer = None;
    let mut steps: Vec<String> = vec![];
    if !tool_less {
        let mut lookups = 0;
        for _ in 0..LOOKUPS + 2 {
            let turn = match backend.chat_turn(&model, &msgs, &tools(), lookups >= LOOKUPS, SECS, on) {
                Ok(t) => t,
                Err(e) if e.starts_with(NO_TOOLS) && lookups == 0 => {
                    // Only an Endpoint's refusal, which carries the server's words, is remembered: a backend with no
                    // tools in this build (an Agent) may get them in a later one.
                    if e != NO_TOOLS {
                        let db = db.lock().unwrap();
                        let mut list = no_tools(&db);
                        list.push(format!("{}|{model}", provider.id));
                        let _ = crate::storage::write_text(&db, NO_TOOLS_KEY, &serde_json::to_string(&list).unwrap_or_default());
                    }
                    break;
                }
                Err(e) => return Err(e),
            };
            cost = add(cost, &turn.reply.cost);
            if turn.calls.is_empty() {
                answer = Some(turn.reply.text);
                break;
            }
            if lookups >= LOOKUPS {
                break; // it ignored tool_choice "none": answered from passages below
            }
            let calls: Vec<Value> = turn.calls.iter().map(|c| json!({"id": c.id, "type": "function", "function": {"name": c.name, "arguments": c.arguments}})).collect();
            // null, not "", beside tool calls: some servers refuse an empty string there.
            let text = if turn.reply.text.is_empty() { Value::Null } else { json!(turn.reply.text) };
            msgs.push(json!({"role": "assistant", "content": text, "tool_calls": calls}));
            for c in &turn.calls {
                lookups += 1;
                let (result, at) = if lookups > LOOKUPS {
                    ("No more lookups for this question: answer from what you have.".into(), vec![])
                } else {
                    steps.push(step_of(c));
                    step(steps.last().unwrap());
                    run_tool(&db.lock().unwrap(), meeting, c)
                };
                passages.extend(at);
                msgs.push(json!({"role": "tool", "tool_call_id": c.id, "content": result}));
            }
        }
        // No answer from the turns (tools refused, or still asking for lookups): passages instead, the cost so far kept.
        fallback = answer.is_none();
    }
    if fallback {
        let (found, at) = agent_read::lookup(&db.lock().unwrap(), meeting, &keywords(question), None, 6, RESULT * 2).unwrap_or_default();
        passages = at;
        let past: String = history.iter().map(|m| format!("{}: {}\n\n", if m.role == "user" { "Question" } else { "Answer" }, m.text)).collect();
        let prompt = format!("{past}Passages from the transcript that may help:\n{found}\n\nQuestion: {question}");
        let r = backend.chat_stream(&model, Some(&system), &prompt, SECS, on)?;
        cost = add(cost, &r.cost);
        answer = Some(r.text);
    }
    let answer = answer.filter(|a| !a.trim().is_empty()).ok_or_else(|| format!("{model} didn't answer. Try asking again."))?;
    let db = db.lock().unwrap();
    let err = |e: rusqlite::Error| format!("Couldn't keep the chat: {e}");
    let at = now();
    let started: i64 = db.query_row("SELECT started FROM meeting WHERE id = ?1", [meeting], |r| r.get(0)).map_err(err)?;
    db.execute("INSERT INTO chat(meeting, started, role, text, created) VALUES (?1, ?2, 'user', ?3, ?4)", (meeting, started, question, at)).map_err(err)?;
    let kept = json!({"at": passages, "fallback": fallback, "steps": steps}).to_string();
    let id = db
        .query_row(
            "INSERT INTO chat(meeting, started, role, text, passages, model, cost, created) VALUES (?1, ?2, 'assistant', ?3, ?4, ?5, ?6, ?7) RETURNING id",
            (meeting, started, &answer, &kept, &model, serde_json::to_string(&cost).unwrap_or_default(), at),
            |r| r.get(0),
        )
        .map_err(err)?;
    Ok(Msg { id, role: "assistant".into(), text: answer, passages, fallback, steps, model: Some(model), cost: Some(cost), created: at })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{Model, Reply, Turn};
    use std::sync::Arc;

    /// Answers each turn from a script, keeping every request's messages.
    struct Script {
        turns: Mutex<Vec<Result<Turn, String>>>,
        seen: Arc<Mutex<Vec<Value>>>,
        streamed: Arc<Mutex<Vec<String>>>,
    }
    fn reply(text: &str) -> Reply {
        Reply { text: text.into(), tokens: None, cost: Cost::Usd { usd: 0.001 }, raw: None }
    }
    fn call(name: &str, args: Value) -> Call {
        Call { id: format!("c-{name}"), name: name.into(), arguments: args.to_string() }
    }
    impl Backend for Script {
        fn models(&self) -> Result<Vec<Model>, String> {
            Ok(vec![])
        }
        fn key_usage(&self) -> Result<Option<(f64, Option<f64>)>, String> {
            Ok(None)
        }
        fn chat(&self, _: &str, _: Option<&str>, _: &str, _: u64) -> Result<Reply, String> {
            unreachable!()
        }
        fn chat_stream(&self, _: &str, system: Option<&str>, prompt: &str, _: u64, on: &mut dyn FnMut(&str)) -> Result<Reply, String> {
            self.streamed.lock().unwrap().push(format!("{}\n{prompt}", system.unwrap_or_default()));
            on("From the passages.");
            Ok(reply("From the passages."))
        }
        fn chat_turn(&self, _: &str, messages: &[Value], _: &[Value], tools_off: bool, _: u64, on: &mut dyn FnMut(&str)) -> Result<Turn, String> {
            self.seen.lock().unwrap().push(json!({"messages": messages, "tools_off": tools_off}));
            let t = self.turns.lock().unwrap().remove(0)?;
            if !t.reply.text.is_empty() {
                on(&t.reply.text);
            }
            Ok(t)
        }
    }

    fn setup() -> (tempfile::TempDir, Mutex<Connection>) {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        db.execute_batch(
            "INSERT INTO provider(id, kind, name, url) VALUES (1, 'openai', 'Local', 'http://localhost:1/v1');
             INSERT INTO meeting(id, title, started, state) VALUES (1, 'Backend coding round', 1764498660000, 'done');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 4000, 8000, 'Me', 'thanks for having me');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 2472000, 2480000, 'Priya', 'how would you handle two reservations for the same table');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute) VALUES (1, 3000000, 3004000, 'Me', 'my secret reservation password', 'muted');",
        )
        .unwrap();
        crate::ai::feature_set(&db, MODEL, "1|m").unwrap();
        (tmp, Mutex::new(db))
    }

    #[allow(clippy::type_complexity)]
    fn script(turns: Vec<Result<Turn, String>>) -> (Arc<Mutex<Vec<Value>>>, Arc<Mutex<Vec<String>>>, impl Fn(i64) -> Result<Box<dyn Backend>, String>) {
        let (seen, streamed) = (Arc::new(Mutex::new(vec![])), Arc::new(Mutex::new(vec![])));
        let turns = Arc::new(Mutex::new(Some(turns)));
        let (s, st) = (seen.clone(), streamed.clone());
        let open = move |_| -> Result<Box<dyn Backend>, String> {
            let t = turns.lock().unwrap().take().unwrap_or_default();
            Ok(Box::new(Script { turns: Mutex::new(t), seen: s.clone(), streamed: st.clone() }))
        };
        (seen, streamed, open)
    }

    #[test]
    fn a_question_looks_lines_up_and_the_answer_is_kept_with_its_passages_and_cost() {
        let (_t, db) = setup();
        let (seen, _, open) = script(vec![
            Ok(Turn { reply: reply(""), calls: vec![call("search_transcript", json!({"query": "reservations"}))] }),
            Ok(Turn { reply: reply("Priya asked about it at [00:41:12]."), calls: vec![] }),
        ]);
        let mut shown = vec![];
        let a = ask(&db, &open, 1, "What about reservations?", &mut |t| shown.push(t.to_string()), &mut |_| {}).unwrap();
        assert_eq!((a.text.as_str(), a.passages.as_slice(), a.fallback), ("Priya asked about it at [00:41:12].", &[2_472_000][..], false));
        assert_eq!(a.cost, Some(Cost::Usd { usd: 0.002 }));
        assert_eq!(shown, ["Priya asked about it at [00:41:12]."]);
        let sent = seen.lock().unwrap();
        let first = sent[0]["messages"].to_string();
        assert!(first.contains("Backend coding round") && !first.contains("two reservations"), "the header, never the transcript: {first}");
        let second = sent[1]["messages"].to_string();
        assert!(second.contains("two reservations for the same table") && !second.contains("secret"), "the tool's result, without the muted line: {second}");
        assert_eq!(sent[1]["messages"][2]["content"], Value::Null, "no empty text beside tool calls");
        let t = thread(&db.lock().unwrap(), 1).unwrap();
        assert_eq!(t.iter().map(|m| m.role.as_str()).collect::<Vec<_>>(), ["user", "assistant"]);
        assert_eq!(t[1].passages, [2_472_000]);
        assert_eq!((&t[1].steps, &a.steps), (&vec!["Searched “reservations”".to_string()], &t[1].steps), "what it looked up is kept for the thread");
    }

    #[test]
    fn after_8_lookups_the_model_must_answer() {
        let (_t, db) = setup();
        let mut turns: Vec<Result<Turn, String>> = (0..8).map(|i| Ok(Turn { reply: reply(""), calls: vec![call("read_transcript", json!({"from": format!("00:0{i}:00"), "to": "00:10:00"}))] })).collect();
        turns.push(Ok(Turn { reply: reply("Done."), calls: vec![] }));
        let (seen, _, open) = script(turns);
        ask(&db, &open, 1, "Everything?", &mut |_| {}, &mut |_| {}).unwrap();
        let sent = seen.lock().unwrap();
        assert_eq!(sent.len(), 9);
        assert_eq!(sent[7]["tools_off"], false);
        assert_eq!(sent[8]["tools_off"], true);
    }

    #[test]
    fn a_model_without_tools_gets_passages_and_is_remembered() {
        let (_t, db) = setup();
        let (seen, streamed, open) = script(vec![Err(format!("{NO_TOOLS}: does not support tools"))]);
        let a = ask(&db, &open, 1, "reservations?", &mut |_| {}, &mut |_| {}).unwrap();
        assert!(a.fallback && a.passages == [2_472_000], "{a:?}");
        assert!(streamed.lock().unwrap()[0].contains("two reservations for the same table"));
        assert!(!streamed.lock().unwrap()[0].contains("secret"));
        // The next question goes straight to passages: no turn is tried.
        ask(&db, &open, 1, "reservations again?", &mut |_| {}, &mut |_| {}).unwrap();
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(streamed.lock().unwrap().len(), 2);
        assert!(streamed.lock().unwrap()[1].contains("Question: reservations?\n\nAnswer: From the passages."), "the thread goes along");
        // Picking the Chat model again forgets it, so tools are tried again.
        set_model(&db.lock().unwrap(), "1|m").unwrap();
        let (seen, _, open) = script(vec![Ok(Turn { reply: reply("Hi."), calls: vec![] })]);
        assert!(!ask(&db, &open, 1, "hi?", &mut |_| {}, &mut |_| {}).unwrap().fallback);
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_backend_with_no_tools_in_this_build_gets_passages_but_isnt_remembered() {
        let (_t, db) = setup();
        let (_, _, open) = script(vec![Err(NO_TOOLS.into())]);
        assert!(ask(&db, &open, 1, "reservations?", &mut |_| {}, &mut |_| {}).unwrap().fallback);
        assert!(no_tools(&db.lock().unwrap()).is_empty());
    }

    #[test]
    fn a_model_that_keeps_asking_for_lookups_is_answered_from_passages_with_every_turns_cost() {
        let (_t, db) = setup();
        let ask_more = || Ok(Turn { reply: reply(""), calls: vec![call("read_transcript", json!({"from": "00:00:00", "to": "00:10:00"}))] });
        let (seen, streamed, open) = script((0..9).map(|_| ask_more()).collect());
        let a = ask(&db, &open, 1, "What did they say about reservations?", &mut |_| {}, &mut |_| {}).unwrap();
        assert_eq!((a.text.as_str(), a.fallback, seen.lock().unwrap().len()), ("From the passages.", true, 9));
        assert!(matches!(a.cost, Some(Cost::Usd { usd }) if (usd - 0.010).abs() < 1e-9), "{:?}", a.cost);
        assert!(streamed.lock().unwrap()[0].contains("two reservations for the same table"), "the passages found");
    }

    #[test]
    fn the_fallback_searches_without_common_words_and_only_a_done_meeting_is_asked() {
        assert_eq!(keywords("What did they say about reservations?"), "reservations");
        assert_eq!(keywords("What was it?"), "What was it?");
        let (_t, db) = setup();
        db.lock().unwrap().execute("UPDATE meeting SET state = 'transcribing' WHERE id = 1", []).unwrap();
        let (seen, _, open) = script(vec![Ok(Turn { reply: reply("Hi."), calls: vec![] })]);
        assert!(ask(&db, &open, 1, "hi?", &mut |_| {}, &mut |_| {}).unwrap_err().contains("once its notes are written"));
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn a_failure_keeps_nothing_and_clear_empties_the_thread() {
        let (_t, db) = setup();
        let (_, _, open) = script(vec![Err("Couldn't reach x: HTTP 500".into())]);
        assert!(ask(&db, &open, 1, "hi?", &mut |_| {}, &mut |_| {}).is_err());
        assert!(thread(&db.lock().unwrap(), 1).unwrap().is_empty());
        let (_, _, open) = script(vec![Ok(Turn { reply: reply("Hi."), calls: vec![] })]);
        ask(&db, &open, 1, "hi?", &mut |_| {}, &mut |_| {}).unwrap();
        clear(&db.lock().unwrap(), 1).unwrap();
        assert!(thread(&db.lock().unwrap(), 1).unwrap().is_empty());
    }

    #[test]
    fn a_thread_left_by_a_deleted_meeting_with_the_same_id_never_shows() {
        let (_t, db) = setup();
        db.lock().unwrap().execute("INSERT INTO chat(meeting, started, role, text, created) VALUES (1, 5, 'user', 'an old question', 1)", []).unwrap();
        assert!(thread(&db.lock().unwrap(), 1).unwrap().is_empty());
    }
}
