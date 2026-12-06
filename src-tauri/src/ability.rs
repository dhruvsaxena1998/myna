//! The one list of what the user's agents can ask Myna about their meetings, and the `myna` command's CLI (#472).
//! The MCP server (`mcp.rs`) and the CLI are both written from `LIST`, and both answer through `run`, so the two
//! ways in can't differ. Read-only, like the MCP server; no Tauri, no async runtime.

use crate::agent_read::{self, Index};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::fmt::Display;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub struct Arg {
    pub name: &'static str,
    /// Its JSON Schema type: `string`, `integer`, or `boolean` (a bare flag on the command line).
    pub kind: &'static str,
    pub description: &'static str,
    /// The CLI takes a required argument without its name: `myna transcript 2`.
    pub required: bool,
}

/// How an ability answers, once `run` has checked the Settings switch.
type Answers = fn(&Connection, &mut Index, &Map<String, Value>) -> Result<Answer, String>;

/// One thing an agent can ask: an MCP tool and a CLI command with the same arguments and the same answer.
#[derive(Debug)]
pub struct Ability {
    pub tool: &'static str,
    pub command: &'static str,
    pub description: &'static str,
    pub args: &'static [Arg],
    pub answer: Answers,
}

// The same ability when the tool is the same: a fn pointer can't be compared.
impl PartialEq for Ability {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool
    }
}

const ID: Arg = Arg { name: "id", kind: "integer", description: "The meeting's id, the number after # in list_meetings or search_meetings.", required: true };

/// Every ability, in the order `tools/list` and `myna help` show them. An ability added here reaches both ways in.
pub const LIST: [Ability; 4] = [
    Ability {
        tool: "list_meetings",
        command: "list",
        description: "The user's meetings, newest first, one a line: #id · title · start · length · app · speakers.",
        args: &[
            Arg { name: "since", kind: "string", description: "Only meetings on or after this day, YYYY-MM-DD.", required: false },
            Arg { name: "until", kind: "string", description: "Only meetings on or before this day, YYYY-MM-DD.", required: false },
            Arg { name: "app", kind: "string", description: "Only meetings in this app, e.g. Chrome, Slack, Teams.", required: false },
            Arg { name: "limit", kind: "integer", description: "At most this many (default 20).", required: false },
        ],
        answer: |db, _, a| agent_read::list_data(db, text(a, "since"), text(a, "until"), text(a, "app"), limit(a)).map(answer),
    },
    Ability {
        tool: "search_meetings",
        command: "search",
        description: "Full-text search over every meeting's transcript, title and summary, best match first. Each hit: the meeting, then who said it and when, with a snippet (**match**).",
        args: &[
            Arg { name: "query", kind: "string", description: "Words to find; word forms match (reserve finds reservations).", required: true },
            Arg { name: "limit", kind: "integer", description: "At most this many hits (default 20).", required: false },
        ],
        answer: |db, index, a| index.search_data(db, text(a, "query").unwrap_or_default(), None, limit(a)).map(answer),
    },
    Ability {
        tool: "get_transcript",
        command: "transcript",
        description: "What was said in a meeting: \"Speaker hh:mm:ss\" then the words, as cleaned up by Myna. Long meetings come in parts: the answer ends with where to carry on.",
        args: &[
            ID,
            Arg { name: "from", kind: "string", description: "Start here, hh:mm:ss.", required: false },
            Arg { name: "to", kind: "string", description: "Stop here, hh:mm:ss.", required: false },
            Arg { name: "original", kind: "boolean", description: "What Myna heard before cleanup, instead of the cleaned text.", required: false },
        ],
        answer: |db, _, a| agent_read::transcript_data(db, id(a)?, time(a, "from")?, time(a, "to")?, a.get("original").and_then(Value::as_bool).unwrap_or(false), agent_read::CAP).map(answer),
    },
    Ability {
        tool: "get_summary",
        command: "summary",
        description: "A meeting's summary, as Markdown: the version the user has on show.",
        args: &[ID],
        answer: |db, _, a| agent_read::summary_data(db, id(a)?).map(answer),
    },
];

fn text<'a>(a: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str)
}

fn limit(a: &Map<String, Value>) -> usize {
    a.get("limit").and_then(Value::as_u64).unwrap_or(20).min(100) as usize
}

fn time(a: &Map<String, Value>, k: &str) -> Result<Option<i64>, String> {
    text(a, k).map(|t| agent_read::parse_hms(t).ok_or_else(|| format!("\"{t}\" isn't a time like 00:41:12."))).transpose()
}

fn id(a: &Map<String, Value>) -> Result<i64, String> {
    a.get("id").and_then(Value::as_i64).ok_or_else(|| "Which meeting? Give its id.".to_string())
}

/// An ability's answer: the text both ways in show, and the data `--json` prints. The text is written from the data.
pub struct Answer {
    pub text: String,
    pub data: Value,
}

fn answer(d: impl Serialize + Display) -> Answer {
    Answer { text: d.to_string(), data: serde_json::to_value(&d).expect("an answer is plain data, which always serializes") }
}

/// Myna's database, read-only, as both ways in open it.
pub fn open(dir: &Path) -> Result<Connection, String> {
    let path = dir.join("myna.sqlite");
    if !path.exists() {
        return Err(format!("Myna's data isn't on this Mac at {}.", path.display()));
    }
    let db = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(|e| format!("Couldn't open Myna's data: {e}"))?;
    db.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e| e.to_string())?;
    Ok(db)
}

/// Runs the ability whose tool is `tool` with its arguments, after the Settings switch: the answer, or the sentence
/// to show.
pub fn run(db: &Connection, index: &mut Index, tool: &str, a: &Map<String, Value>) -> Result<Answer, String> {
    agent_read::allowed(db)?;
    let ab = LIST.iter().find(|ab| ab.tool == tool).ok_or_else(|| format!("Myna has no tool called {tool}."))?;
    (ab.answer)(db, index, a)
}

/// What a start of the binary is for, read from its arguments (the program's name left out).
#[derive(Debug, PartialEq)]
pub enum Start {
    App,
    Mcp,
    Command(Command),
}

/// A start that answers in the terminal and exits.
#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Ability(&'static Ability),
    Skill,
    Unknown(String),
}

pub fn start(args: &[String]) -> Start {
    let Some(first) = args.first() else { return Start::App };
    match first.as_str() {
        "help" | "--help" => Start::Command(Command::Help),
        // macOS can start an app with an argument of its own, such as -psn_…: still the app.
        a if a.starts_with('-') => Start::App,
        "mcp" => Start::Mcp,
        "skill" => Start::Command(Command::Skill),
        c => Start::Command(LIST.iter().find(|ab| ab.command == c).map_or_else(|| Command::Unknown(c.to_string()), Command::Ability)),
    }
}

/// Where a command reads and writes; the real ones outside tests.
struct Env {
    /// The data folder.
    dir: PathBuf,
    home: Option<PathBuf>,
    /// `CLAUDE_CONFIG_DIR`.
    claude: Option<PathBuf>,
    /// The app's binary, which the skill names for when `myna` isn't on the PATH.
    bin: PathBuf,
}

/// Runs a command on the real streams, folders and environment: its exit code.
pub fn terminal(c: Command, args: &[String]) -> i32 {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let env = Env {
        dir: crate::mcp::data_dir(),
        home: var("HOME"),
        claude: var("CLAUDE_CONFIG_DIR"),
        // Made canonical: #475 runs the binary through a symlink, and the skill must name the real file.
        bin: std::env::current_exe().and_then(std::fs::canonicalize).unwrap_or_else(|_| PathBuf::from("/Applications/Myna.app/Contents/MacOS/myna")),
    };
    let (mut out, mut err) = (std::io::stdout().lock(), std::io::stderr().lock());
    let code = act(c, args, &env, &mut out, &mut err);
    let _ = out.flush();
    code
}

// A failed write to stdout or stderr (a closed pipe) is dropped: the exit code still says how the command went.
fn act(c: Command, args: &[String], env: &Env, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match c {
        Command::Help => {
            let _ = out.write_all(help().as_bytes());
            0
        }
        Command::Ability(ab) => cli(ab, &env.dir, &args[1..], out, err),
        Command::Skill => crate::skill::run(&args[1..], env.home.as_deref(), env.claude.as_deref(), &env.bin, out, err),
        Command::Unknown(w) => {
            let _ = writeln!(err, "myna has no command \"{w}\". Run: myna help");
            2
        }
    }
}

fn help() -> String {
    let mut h = String::from("myna reads the meetings you recorded with Myna. It changes nothing, and answers only while \"Let your coding agents read your meetings\" is on in Myna › Settings › Meeting notes.\n");
    for ab in &LIST {
        h += &format!("\n  myna {}", ab.command);
        for a in ab.args {
            h += &match (a.required, a.kind) {
                (true, _) => format!(" <{}>", a.name),
                (false, "boolean") => format!(" [--{}]", a.name),
                (false, "integer") => format!(" [--{} <n>]", a.name),
                _ => format!(" [--{} <value>]", a.name),
            };
        }
        h += &format!("\n      {}\n", ab.description);
        for a in ab.args {
            let name = if a.required { format!("<{}>", a.name) } else { format!("--{}", a.name) };
            h += &format!("      {name:<11} {}\n", a.description);
        }
    }
    h + "\n  --json\n      Add it to any command above for one JSON object on stdout, for a script.\n\n  --\n      Every word after it is the query, even one that starts with --: myna search -- the --json flag\n\n  myna skill setup\n      Installs the Myna skill, so your coding agents know this command.\n"
}

/// `myna <command> …`: the answer on `out` and 0, or the error and 1. `--json` prints the data, or the error, as one
/// JSON object on `out`.
fn cli(ab: &Ability, dir: &Path, words: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    // `--json` sets the format only before a `--`; after it, it is a word of the query (AC38).
    let end = words.iter().position(|w| w == "--").unwrap_or(words.len());
    let json = words[..end].iter().any(|w| w == "--json");
    let words: Vec<&str> = words.iter().enumerate().filter(|(i, w)| *i >= end || *w != "--json").map(|(_, w)| w.as_str()).collect();
    let r = read_args(ab, &words).and_then(|a| run(&open(dir)?, &mut Index::new()?, ab.tool, &a));
    let code = if r.is_ok() { 0 } else { 1 };
    let _ = match (r, json) {
        (Ok(a), false) => writeln!(out, "{}", a.text),
        (Ok(a), true) => writeln!(out, "{}", a.data),
        (Err(e), false) => writeln!(err, "{e}"),
        (Err(e), true) => writeln!(out, "{}", json!({ "error": e })),
    };
    code
}

/// The words after the command as the tool's arguments: the required one by position (all of `search`'s words make
/// one query), the others as `--name value`, a flag bare, and every word after `--` positional. Checked here, so a
/// wrong one never reaches `run`.
pub(crate) fn read_args(ab: &Ability, words: &[&str]) -> Result<Map<String, Value>, String> {
    let (mut a, mut bare) = (Map::new(), vec![]);
    let mut it = words.iter();
    while let Some(&w) = it.next() {
        if w == "--" {
            bare.extend(it.by_ref());
            break;
        }
        let Some(name) = w.strip_prefix("--") else {
            bare.push(w);
            continue;
        };
        let arg = ab.args.iter().find(|x| x.name == name && !x.required).ok_or_else(|| format!("myna {} has no option {w}. Run: myna help", ab.command))?;
        let v = match arg.kind {
            "boolean" => Value::Bool(true),
            _ => value(arg, it.next().filter(|v| !v.starts_with("--")).ok_or_else(|| format!("{w} needs a value."))?)?,
        };
        a.insert(name.into(), v);
    }
    let Some(req) = ab.args.iter().find(|x| x.required) else {
        return match bare.first() {
            Some(w) => Err(format!("myna {} doesn't take \"{w}\". Run: myna help", ab.command)),
            None => Ok(a),
        };
    };
    let v = match (req.kind, bare.as_slice()) {
        ("integer", []) => return Err("Which meeting? Give its id.".into()),
        ("integer", [w]) => value(req, w)?,
        ("integer", [_, w, ..]) => return Err(format!("myna {} doesn't take \"{w}\". Run: myna help", ab.command)),
        (_, []) => return Err("Search for some words.".into()),
        _ => Value::String(bare.join(" ")),
    };
    a.insert(req.name.into(), v);
    Ok(a)
}

fn value(arg: &Arg, v: &str) -> Result<Value, String> {
    match arg.kind {
        "integer" => v.parse::<u64>().map(Value::from).map_err(|_| format!("\"{v}\" isn't a whole number.")),
        _ => Ok(Value::String(v.into())),
    }
}

// Factory job 472. Each test has its own temporary data folder; none reads the real one or sets an environment variable.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Meetings 1 (done, with a summary, a schema line in the first minute, a reservations line, and a muted line left
    /// out that holds "secret password"), 2 (writing up) and 3 (failed); the Settings switch at `on`.
    pub(crate) fn fixture(on: bool) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        db.execute_batch(
            "INSERT INTO meeting(id, title, started, duration_ms, source_app, state) VALUES (1, 'Backend coding round', 1764498660000, 6246000, 'Google Chrome', 'done');
             INSERT INTO meeting(id, title, started, state) VALUES (2, 'Standup', 1764585060000, 'transcribing');
             INSERT INTO meeting(id, title, started, state, failure) VALUES (3, 'Retro', 1764671460000, 'failed', 'no audio');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, clean) VALUES (1, 4000, 8000, 'Me', 'hi thanks for having me', 'Hi, thanks for having me.');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 30000, 34000, 'Priya', 'we start with the schema');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 2472000, 2480000, 'Priya', 'how would you handle two reservations for the same table');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute) VALUES (1, 3000000, 3004000, 'Me', 'my secret password', 'muted');
             INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text, edited) VALUES (1, 'Recap', '', 'p', 'm', 1764505000000, 1, '\"unknown\"', '## Recap\n- Locks per table', 0);",
        )
        .unwrap();
        crate::storage::write_switch(&db, agent_read::ON, on).unwrap();
        tmp
    }

    /// `myna <line>` against the data folder `dir`: exit code, stdout, stderr.
    pub(crate) fn myna(dir: &Path, line: &str) -> (i32, String, String) {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        let Start::Command(c) = start(&args) else { panic!("{line} is not a command") };
        let env = Env { dir: dir.into(), home: None, claude: None, bin: "/Applications/Myna.app/Contents/MacOS/myna".into() };
        let (mut out, mut err) = (vec![], vec![]);
        let code = act(c, &args, &env, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn json(s: &str) -> Value {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("{e}: {s}"))
    }

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    // AC5
    #[test]
    fn the_list_has_four_abilities_and_no_setup_action() {
        assert_eq!(LIST.len(), 4);
        assert!(LIST.iter().all(|ab| !["help", "skill", "mcp"].contains(&ab.command)));
        let tmp = fixture(true);
        let db = open(tmp.path()).unwrap();
        let e = run(&db, &mut Index::new().unwrap(), "skill", &Map::new()).err().unwrap();
        assert_eq!(e, "Myna has no tool called skill.");
        for ab in &LIST {
            let a = read_args(ab, &[]).unwrap_or_else(|_| read_args(ab, &["1"]).unwrap());
            assert!(run(&db, &mut Index::new().unwrap(), ab.tool, &a).is_ok(), "{} runs", ab.tool);
        }
    }

    // AC13
    #[test]
    fn the_first_argument_picks_what_starts() {
        let s = |line: &str| start(&words(line));
        assert_eq!(s(""), Start::App);
        assert_eq!(s("-psn_0_12345"), Start::App);
        assert_eq!(s("--json"), Start::App);
        assert_eq!(s("mcp"), Start::Mcp);
        assert_eq!(s("help"), Start::Command(Command::Help));
        assert_eq!(s("--help"), Start::Command(Command::Help));
        assert_eq!(s("skill setup"), Start::Command(Command::Skill));
        for ab in &LIST {
            assert_eq!(s(ab.command), Start::Command(Command::Ability(ab)));
        }
        assert_eq!(s("lst"), Start::Command(Command::Unknown("lst".into())));
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(myna(tmp.path(), "lst"), (2, String::new(), "myna has no command \"lst\". Run: myna help\n".into()));
    }

    // AC12
    #[test]
    fn help_lists_each_command_then_json_then_skill_setup_with_no_data_folder() {
        let tmp = tempfile::tempdir().unwrap();
        for line in ["help", "--help"] {
            let (code, out, err) = myna(&tmp.path().join("nowhere"), line);
            assert_eq!((code, err.as_str()), (0, ""));
            let mut at = 0;
            for ab in &LIST {
                at += out[at..].find(&format!("  myna {}", ab.command)).unwrap_or_else(|| panic!("{} in {out}", ab.command));
                at += out[at..].find(ab.description).unwrap();
                for a in ab.args {
                    assert!(out[at..].contains(a.description), "{}", a.name);
                }
            }
            let json_at = at + out[at..].find("--json").unwrap();
            assert!(out[json_at..].contains("myna skill setup"), "{out}");
        }
    }

    // AC38: after `--` every word is the query or the positional argument; `--json` before it still sets the format.
    #[test]
    fn after_the_separator_every_word_is_the_argument() {
        let tmp = fixture(true);
        let r = |w: &[&str]| read_args(&LIST[1], w);
        assert_eq!(r(&["--", "the", "--json", "flag"]).unwrap()["query"], "the --json flag");
        assert_eq!(r(&["--limit", "2", "--", "--force"]).unwrap(), serde_json::from_value::<Map<String, Value>>(json!({ "limit": 2, "query": "--force" })).unwrap());
        assert_eq!(r(&["--"]).unwrap_err(), "Search for some words.");
        assert_eq!(read_args(&LIST[3], &["--", "1"]).unwrap()["id"], 1);
        let (code, out, err) = myna(tmp.path(), "search --json -- --json reservations");
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(json(&out)["hits"][0]["time"], "00:41:12", "{out}");
        assert!(myna(tmp.path(), "help").1.contains("myna search -- the --json flag"));
        // Without `--`, AC19 holds.
        assert_eq!(myna(tmp.path(), "search --force").0, 1);
    }

    // trial-1 C3: the search index reads every meeting's lines at once; they are each meeting's own, left-out ones
    // marked the same.
    #[test]
    fn every_meetings_lines_in_one_read_are_each_meetings_lines() {
        let tmp = fixture(true);
        let db = open(tmp.path()).unwrap();
        let all = crate::meeting::lines_by_meeting(&db).unwrap();
        for id in [1, 2, 3] {
            assert_eq!(all.get(&id).cloned().unwrap_or_default(), crate::meeting::lines(&db, id).unwrap(), "#{id}");
        }
        assert_eq!(all[&1].iter().filter(|l| l.hidden).count(), 1);
    }

    // AC7
    #[test]
    fn list_with_a_limit_prints_that_many_meetings() {
        let tmp = fixture(true);
        let (code, out, err) = myna(tmp.path(), "list --limit 2");
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out.lines().filter(|l| l.starts_with('#')).count(), 2, "{out}");
    }

    // AC8
    #[test]
    fn the_words_after_search_are_one_query() {
        let tmp = fixture(true);
        let (code, out, _) = myna(tmp.path(), "search reservations schema");
        assert_eq!(code, 0);
        assert!(out.contains("Priya 00:41:12") && out.contains("Priya 00:00:30"), "{out}");
        let db = open(tmp.path()).unwrap();
        let q: Map<String, Value> = serde_json::from_value(json!({ "query": "reservations schema" })).unwrap();
        assert_eq!(out, run(&db, &mut Index::new().unwrap(), "search_meetings", &q).ok().unwrap().text + "\n");
    }

    // AC9
    #[test]
    fn transcript_takes_a_range_and_the_original_words() {
        let tmp = fixture(true);
        let (code, out, _) = myna(tmp.path(), "transcript 1 --from 00:00:01 --to 00:01:00 --original");
        assert_eq!(code, 0);
        assert!(out.contains("Me 00:00:04\nhi thanks for having me") && out.contains("Priya 00:00:30\nwe start with the schema"), "{out}");
        assert!(!out.contains("Hi, thanks") && !out.contains("reservations"), "{out}");
    }

    // AC10
    #[test]
    fn with_the_switch_off_no_command_answers() {
        let tmp = fixture(false);
        let off = "Reading meetings is turned off in Myna › Settings › Meeting notes.";
        for line in ["list", "search schema", "transcript 1", "summary 1"] {
            assert_eq!(myna(tmp.path(), line), (1, String::new(), format!("{off}\n")), "{line}");
            let (code, out, err) = myna(tmp.path(), &format!("{line} --json"));
            assert_eq!((code, err.as_str()), (1, ""));
            assert_eq!(json(&out), json!({ "error": off }), "{line}");
        }
    }

    // AC11, AC16
    #[test]
    fn an_error_is_one_sentence_or_one_json_object() {
        let tmp = fixture(true);
        let none = tempfile::tempdir().unwrap();
        let missing = format!("Myna's data isn't on this Mac at {}.", none.path().join("myna.sqlite").display());
        let cases = [
            (none.path(), "list", missing.as_str()),
            (tmp.path(), "transcript 99", "There's no meeting #99."),
            (tmp.path(), "transcript 1 --from soon", "\"soon\" isn't a time like 00:41:12."),
            (tmp.path(), "summary", "Which meeting? Give its id."),
        ];
        for (dir, line, sentence) in cases {
            assert_eq!(myna(dir, line), (1, String::new(), format!("{sentence}\n")), "{line}");
            let (code, out, err) = myna(dir, &format!("{line} --json"));
            assert_eq!((code, err.as_str()), (1, ""));
            assert_eq!(json(&out), json!({ "error": sentence }), "{line}");
        }
    }

    // AC19, AC16
    #[test]
    fn a_wrong_argument_names_itself_and_runs_nothing() {
        // The switch is off: a wrong argument is caught before the ability, and its switch check, runs.
        let tmp = fixture(false);
        for (line, names) in [("list --colour", "--colour"), ("transcript 1 --from", "--from"), ("list --limit many", "\"many\""), ("transcript first", "\"first\""), ("search", "Search for some words.")] {
            let (code, out, err) = myna(tmp.path(), line);
            assert_eq!((code, out.as_str()), (1, ""), "{line}");
            assert!(err.contains(names) && err.lines().count() == 1, "{line}: {err}");
            let (code, out, err) = myna(tmp.path(), &format!("{line} --json"));
            assert_eq!((code, err.as_str()), (1, ""));
            assert!(json(&out)["error"].as_str().unwrap().contains(names), "{line}: {out}");
        }
    }

    // AC14
    #[test]
    fn list_json_has_an_entry_per_meeting_line() {
        let tmp = fixture(true);
        let (_, text, _) = myna(tmp.path(), "list");
        let (code, out, _) = myna(tmp.path(), "list --json");
        assert_eq!(code, 0);
        let m = json(&out)["meetings"].as_array().unwrap().clone();
        let ids: Vec<String> = m.iter().map(|e| format!("#{}", e["id"])).collect();
        let lines: Vec<&str> = text.lines().map(|l| l.split(' ').next().unwrap()).collect();
        assert_eq!(ids, lines);
        let states: Vec<&str> = m.iter().map(|e| e["state"].as_str().unwrap()).collect();
        assert_eq!(states, ["failed", "writing", "done"]);
        let one = &m[2];
        assert_eq!(one["title"], "Backend coding round");
        assert_eq!(one["duration_ms"], 6246000);
        assert_eq!(one["app"], "Google Chrome");
        assert_eq!(one["speakers"], json!(["Me", "Priya"]));
        let started = one["started"].as_str().unwrap();
        assert!(started.len() == 16 && started.as_bytes()[10] == b' ' && text.contains(started), "{started}");
        assert_eq!((m[0]["duration_ms"].clone(), m[0]["app"].clone()), (Value::Null, Value::Null));
        let (_, out, _) = myna(tmp.path(), "list --app zoom --json");
        assert_eq!(json(&out), json!({ "meetings": [] }));
    }

    // AC15
    #[test]
    fn search_transcript_and_summary_json() {
        let tmp = fixture(true);
        let hits = json(&myna(tmp.path(), "search reservations --json").1)["hits"].clone();
        assert_eq!(hits.as_array().unwrap().len(), 1);
        let h = &hits[0];
        assert_eq!((h["meeting"].clone(), h["title"].clone(), h["where"].clone(), h["speaker"].clone(), h["time"].clone()), (json!(1), json!("Backend coding round"), json!("line"), json!("Priya"), json!("00:41:12")));
        assert!(h["snippet"].as_str().unwrap().contains("**reservations**") && h["date"].as_str().unwrap().len() == 10);
        let title = json(&myna(tmp.path(), "search coding --json").1)["hits"][0].clone();
        assert_eq!((title["where"].clone(), title["speaker"].clone(), title["time"].clone()), (json!("title"), Value::Null, Value::Null));
        assert_eq!(json(&myna(tmp.path(), "search zebra --json").1), json!({ "hits": [] }));

        let t = json(&myna(tmp.path(), "transcript 1 --json").1);
        assert_eq!(t["meeting"]["id"], 1);
        assert_eq!(t["lines"][0], json!({ "speaker": "Me", "time": "00:00:04", "text": "Hi, thanks for having me." }));
        assert_eq!(t["more_from"], Value::Null);
        assert_eq!(json(&myna(tmp.path(), "transcript 1 --from 02:00:00 --json").1)["lines"], json!([]));

        let s = json(&myna(tmp.path(), "summary 1 --json").1);
        assert_eq!((s["meeting"]["id"].clone(), s["template"].clone(), s["text"].clone()), (json!(1), json!("Recap"), json!("## Recap\n- Locks per table")));
        assert!(myna(tmp.path(), "summary 1").1.contains(s["created"].as_str().unwrap()));
        let none = json(&myna(tmp.path(), "summary 3 --json").1);
        assert_eq!((none["meeting"]["id"].clone(), none["template"].clone(), none["created"].clone(), none["text"].clone()), (json!(3), Value::Null, Value::Null, Value::Null));
    }

    // AC15: `more_from` when the answer was cut.
    #[test]
    fn a_cut_transcript_says_where_to_carry_on_in_json() {
        let tmp = fixture(true);
        let db = crate::storage::open(tmp.path()).unwrap();
        let long = "word ".repeat(9_000);
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 60000, 61000, 'Priya', ?1), (1, 62000, 63000, 'Priya', ?1)", [&long]).unwrap();
        drop(db);
        let t = json(&myna(tmp.path(), "transcript 1 --json").1);
        assert!(t["more_from"].is_string(), "{}", t["more_from"]);
        assert!(myna(tmp.path(), "transcript 1").1.contains(&format!("More from {}", t["more_from"].as_str().unwrap())));
    }

    // AC17
    #[test]
    fn a_left_out_line_never_leaves() {
        let tmp = fixture(true);
        for line in ["transcript 1", "transcript 1 --original", "search password", "search secret"] {
            for line in [line.to_string(), format!("{line} --json")] {
                let (code, out, err) = myna(tmp.path(), &line);
                assert_eq!(code, 0);
                assert!(!out.contains("secret password") && !out.contains("my secret") && err.is_empty(), "{line}: {out}");
            }
        }
        assert_eq!(json(&myna(tmp.path(), "search password --json").1), json!({ "hits": [] }));
    }
}
