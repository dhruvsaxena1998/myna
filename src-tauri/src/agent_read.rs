//! Read-only answers about the user's meetings, as plain text for a model and as data for `myna … --json` (#472):
//! for the user's own agents (`myna mcp`, #250, and the `myna` command) and Chat. Lines left out of the notes (said
//! while muted, or echo, and not included) never appear: they come from `meeting::lines`, which blanks them, and are
//! skipped.

use crate::meeting::{self, Line};
use rusqlite::Connection;
use serde::Serialize;
use std::fmt;

/// The setting that lets the user's agents read meetings; off until the user turns it on.
pub const ON: &str = "meeting_agents_read";
/// About 40,000 characters per transcript answer, so one call never floods an agent's context.
pub const CAP: usize = 40_000;

/// Off: the sentence every tool answers with.
pub fn allowed(db: &Connection) -> Result<(), String> {
    match crate::storage::read_switch(db, ON, false) {
        Ok(true) => Ok(()),
        Ok(false) => Err("Reading meetings is turned off in Myna › Settings › Meeting notes.".into()),
        Err(e) => Err(format!("Couldn't read Myna's settings: {e}")),
    }
}

/// `hh:mm:ss` from a meeting's start.
pub fn hms(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// `hh:mm:ss`, `mm:ss` or seconds, as ms.
pub fn parse_hms(t: &str) -> Option<i64> {
    let mut s = 0i64;
    for part in t.trim().split(':') {
        s = s * 60 + part.trim().parse::<i64>().ok().filter(|n| *n >= 0)?;
    }
    Some(s * 1000)
}

fn local(ms: i64) -> libc::tm {
    let t = (ms / 1000) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    tm
}

/// `2026-11-30 16:01`, local time.
fn date_time(ms: i64) -> String {
    let tm = local(ms);
    format!("{}-{:02}-{:02} {:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min)
}

/// Local midnight of `YYYY-MM-DD` as unix ms.
fn day_start(d: &str) -> Option<i64> {
    let mut p = d.trim().get(..10)?.split('-').map(|n| n.parse::<i32>().ok());
    let (y, m, day) = (p.next()??, p.next()??, p.next()??);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    (tm.tm_year, tm.tm_mon, tm.tm_mday, tm.tm_isdst) = (y - 1900, m - 1, day, -1);
    let t = unsafe { libc::mktime(&mut tm) };
    (t != -1).then_some(t as i64 * 1000)
}

fn duration(ms: i64) -> String {
    let m = (ms + 30_000) / 60_000;
    if m >= 60 { format!("{} h {} min", m / 60, m % 60) } else { format!("{} min", m.max(1)) }
}

/// Who spoke in lines the notes keep: someone heard only in a left-out line isn't named.
fn speakers(db: &Connection, id: i64) -> Result<Vec<String>, String> {
    let mut all: Vec<String> = meeting::lines(db, id)?.into_iter().filter(|l| !l.hidden).map(|l| l.speaker).collect();
    all.sort_by_key(|s: &String| (s != "Me", s.clone()));
    all.dedup();
    Ok(all)
}

// Each answer is data (`--json` prints it) and its text is written from that data (`Display`), so the two agree.

/// A meeting as an answer names it. Its text is the meeting line: `#id · title · start · length · app · speakers`.
#[derive(Serialize)]
pub struct Meeting {
    pub id: i64,
    pub title: String,
    /// Local time, `YYYY-MM-DD HH:MM`.
    pub started: String,
    pub duration_ms: Option<i64>,
    pub app: Option<String>,
    pub speakers: Vec<String>,
    /// `done`, `failed`, or `writing` for every other state.
    pub state: &'static str,
}

fn heading(db: &Connection, m: &meeting::Row) -> Result<Meeting, String> {
    let state = match m.state.as_str() {
        "done" => "done",
        "failed" => "failed",
        _ => "writing",
    };
    Ok(Meeting { id: m.id, title: m.title.clone(), started: date_time(m.started), duration_ms: m.duration_ms, app: m.source_app.clone(), speakers: speakers(db, m.id)?, state })
}

impl fmt::Display for Meeting {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{} · {} · {}", self.id, self.title, self.started)?;
        if let Some(d) = self.duration_ms {
            write!(f, " · {}", duration(d))?;
        }
        if let Some(a) = &self.app {
            write!(f, " · {a}")?;
        }
        if !self.speakers.is_empty() {
            write!(f, " · {}", self.speakers.join(", "))?;
        }
        match self.state {
            "done" => Ok(()),
            "failed" => f.write_str(" · couldn't be written up"),
            _ => f.write_str(" · writing up"),
        }
    }
}

#[derive(Serialize)]
pub struct Meetings {
    pub meetings: Vec<Meeting>,
}

impl fmt::Display for Meetings {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.meetings.is_empty() {
            return f.write_str("No meetings found.");
        }
        f.write_str(&self.meetings.iter().map(Meeting::to_string).collect::<Vec<_>>().join("\n"))
    }
}

/// Meetings newest first, one a line: id, title, start, length, app, speakers. Only the tests read the text alone.
#[cfg(test)]
pub fn list(db: &Connection, since: Option<&str>, until: Option<&str>, app: Option<&str>, limit: usize) -> Result<String, String> {
    list_data(db, since, until, app, limit).map(|l| l.to_string())
}

pub fn list_data(db: &Connection, since: Option<&str>, until: Option<&str>, app: Option<&str>, limit: usize) -> Result<Meetings, String> {
    let bad = |d: &str| format!("\"{d}\" isn't a date like 2026-11-30.");
    let since = since.map(|d| day_start(d).ok_or_else(|| bad(d))).transpose()?;
    let until = until.map(|d| day_start(d).map(|t| t + 86_400_000).ok_or_else(|| bad(d))).transpose()?;
    let app = app.map(str::to_lowercase);
    let rows: Vec<_> = meeting::list(db)?
        .into_iter()
        .filter(|m| since.is_none_or(|s| m.started >= s) && until.is_none_or(|u| m.started < u))
        .filter(|m| app.as_ref().is_none_or(|a| m.source_app.as_ref().is_some_and(|s| s.to_lowercase().contains(a))))
        .take(limit.max(1))
        .collect();
    Ok(Meetings { meetings: rows.iter().map(|m| heading(db, m)).collect::<Result<_, _>>()? })
}

fn row(db: &Connection, id: i64) -> Result<meeting::Row, String> {
    meeting::list(db)?.into_iter().find(|m| m.id == id).ok_or_else(|| format!("There's no meeting #{id}."))
}

/// What was said from `from` to `to` (ms), `Speaker hh:mm:ss` then the line, at most `cap` characters; the rest
/// is offered with where to carry on.
pub fn transcript(db: &Connection, id: i64, from: Option<i64>, to: Option<i64>, original: bool, cap: usize) -> Result<String, String> {
    transcript_data(db, id, from, to, original, cap).map(|t| t.to_string())
}

#[derive(Serialize)]
pub struct Said {
    pub speaker: String,
    /// `hh:mm:ss` from the meeting's start.
    pub time: String,
    pub text: String,
}

#[derive(Serialize)]
pub struct Transcript {
    pub meeting: Meeting,
    pub lines: Vec<Said>,
    /// Where to carry on when the answer was cut at `cap`.
    pub more_from: Option<String>,
}

impl Said {
    fn block(&self) -> String {
        format!("{} {}\n{}\n\n", self.speaker, self.time, self.text)
    }
}

impl fmt::Display for Transcript {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut out = format!("{}\n\n", self.meeting);
        out.extend(self.lines.iter().map(Said::block));
        match &self.more_from {
            Some(at) => write!(f, "{out}More from {at}: call again with from=\"{at}\"."),
            None => {
                if self.lines.is_empty() {
                    out += "Nothing was said in that part.";
                }
                f.write_str(out.trim_end())
            }
        }
    }
}

pub fn transcript_data(db: &Connection, id: i64, from: Option<i64>, to: Option<i64>, original: bool, cap: usize) -> Result<Transcript, String> {
    let m = row(db, id)?;
    match m.state.as_str() {
        "done" => {}
        "failed" => return Err(format!("Meeting #{id} couldn't be written up: {}", m.failure.unwrap_or_default())),
        _ => return Err(format!("Meeting #{id} is still being written up.")),
    }
    let lines: Vec<Line> = meeting::lines(db, id)?
        .into_iter()
        .filter(|l| !l.hidden && from.is_none_or(|f| l.start_ms >= f) && to.is_none_or(|t| l.start_ms < t))
        .collect();
    let meeting = heading(db, &m)?;
    let mut len = format!("{meeting}\n\n").len();
    let (mut said, mut more_from) = (vec![], None);
    for (n, l) in lines.iter().enumerate() {
        let text = if original { &l.text } else { l.clean.as_ref().unwrap_or(&l.text) };
        let s = Said { speaker: l.speaker.clone(), time: hms(l.start_ms), text: text.clone() };
        let block = s.block().len();
        // At least one line goes out, however long, so calling again always moves on.
        if n > 0 && len + block > cap {
            more_from = Some(s.time);
            break;
        }
        len += block;
        said.push(s);
    }
    Ok(Transcript { meeting, lines: said, more_from })
}

#[derive(Serialize)]
pub struct Summary {
    pub meeting: Meeting,
    /// The next three are `None` when the meeting has no summary.
    pub template: Option<String>,
    /// Local time, `YYYY-MM-DD HH:MM`.
    pub created: Option<String>,
    pub text: Option<String>,
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (&self.template, &self.created, &self.text) {
            (Some(t), Some(c), Some(x)) => write!(f, "{}\nSummary ({t}, {c})\n\n{x}", self.meeting),
            _ => write!(f, "{}\nNo summary yet.", self.meeting),
        }
    }
}

/// The Summary version on show, as Markdown.
pub fn summary(db: &Connection, id: i64) -> Result<String, String> {
    summary_data(db, id).map(|s| s.to_string())
}

pub fn summary_data(db: &Connection, id: i64) -> Result<Summary, String> {
    let m = row(db, id)?;
    let (all, showing) = crate::summary::versions(db, id)?;
    let v = all.into_iter().find(|v| Some(v.id) == showing);
    Ok(Summary { meeting: heading(db, &m)?, template: v.as_ref().map(|v| v.template.clone()), created: v.as_ref().map(|v| date_time(v.created)), text: v.map(|v| v.text) })
}

/// Meeting `id`'s lines that match `query` (stemmed, every word, else any), each with the line before and after,
/// best first, at most `limit` hits and `cap` characters; and when each hit was said, for Chat's citations.
pub fn lookup(db: &Connection, id: i64, query: &str, speaker: Option<&str>, limit: usize, cap: usize) -> Result<(String, Vec<i64>), String> {
    let lines: Vec<Line> = meeting::lines(db, id)?.into_iter().filter(|l| !l.hidden).collect();
    let words: Vec<String> = query.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"")).collect();
    if words.is_empty() {
        return Err("Search for some words.".into());
    }
    let err = |e: rusqlite::Error| format!("Couldn't search the meeting: {e}");
    let fts = Connection::open_in_memory().map_err(err)?;
    fts.execute_batch("CREATE VIRTUAL TABLE l USING fts5(body, speaker UNINDEXED, tokenize = 'porter unicode61')").map_err(err)?;
    for (i, l) in lines.iter().enumerate() {
        fts.execute("INSERT INTO l(rowid, body, speaker) VALUES (?1, ?2, ?3)", (i as i64, l.clean.as_ref().unwrap_or(&l.text), &l.speaker)).map_err(err)?;
    }
    let hits = |q: &str| -> Result<Vec<usize>, String> {
        fts.prepare("SELECT rowid FROM l WHERE l MATCH ?1 AND (?2 IS NULL OR lower(speaker) = lower(?2)) ORDER BY bm25(l) LIMIT ?3")
            .and_then(|mut st| st.query_map((q, speaker, limit.max(1) as i64), |r| r.get::<_, i64>(0).map(|i| i as usize)).and_then(|r| r.collect()))
            .map_err(err)
    };
    let mut found = hits(&words.join(" "))?;
    if found.is_empty() && words.len() > 1 {
        found = hits(&words.join(" OR "))?;
    }
    if found.is_empty() {
        return Ok((format!("Nothing in this meeting matches \"{}\".", query.trim()), vec![]));
    }
    let (mut out, mut at) = (String::new(), vec![]);
    for i in found {
        let block: String = lines[i.saturating_sub(1)..(i + 2).min(lines.len())]
            .iter()
            .map(|l| format!("{} {}\n{}", l.speaker, hms(l.start_ms), l.clean.as_ref().unwrap_or(&l.text)))
            .collect::<Vec<_>>()
            .join("\n");
        if !out.is_empty() && out.len() + block.len() > cap {
            break;
        }
        out += &block;
        out += "\n---\n";
        at.push(lines[i].start_ms);
    }
    Ok((out.trim_end_matches("\n---\n").to_string(), at))
}

/// A full-text index (BM25, English stemming) of what the notes keep, built in memory by the reader and built again
/// only when the database changed. Kept out of the database: nothing an older Myna would carry along.
pub struct Index {
    fts: Connection,
    /// The database's change marks when this was built: other connections' commits, then this one's own writes.
    built: Option<(i64, u64)>,
}

impl Index {
    pub fn new() -> Result<Index, String> {
        let fts = Connection::open_in_memory().map_err(|e| e.to_string())?;
        fts.execute_batch("CREATE VIRTUAL TABLE doc USING fts5(body, raw, speaker, meeting UNINDEXED, start UNINDEXED, kind UNINDEXED, tokenize = 'porter unicode61')")
            .map_err(|e| format!("Couldn't set up search: {e}"))?;
        Ok(Index { fts, built: None })
    }

    fn fresh(&mut self, db: &Connection) -> Result<(), String> {
        let mark = (db.query_row("PRAGMA data_version", [], |r| r.get(0)).map_err(|e| e.to_string())?, db.total_changes());
        if self.built == Some(mark) {
            return Ok(());
        }
        let err = |e: rusqlite::Error| format!("Couldn't build search: {e}");
        let tx = self.fts.transaction().map_err(err)?;
        tx.execute("DELETE FROM doc", []).map_err(err)?;
        {
            // `body` is what the snippet shows (the cleaned line); `raw` is the words as heard, when cleanup changed them.
            let mut add = tx.prepare("INSERT INTO doc(body, raw, meeting, speaker, start, kind) VALUES (?1, ?2, ?3, ?4, ?5, ?6)").map_err(err)?;
            let mut lines = meeting::lines_by_meeting(db)?;
            for m in meeting::list(db)?.into_iter().filter(|m| m.state == "done") {
                add.execute((&m.title, None::<String>, m.id, None::<String>, None::<i64>, "title")).map_err(err)?;
                for l in lines.remove(&m.id).unwrap_or_default().into_iter().filter(|l| !l.hidden) {
                    add.execute((l.clean.as_ref().unwrap_or(&l.text), l.clean.is_some().then_some(&l.text), m.id, &l.speaker, l.start_ms, "line")).map_err(err)?;
                }
                let (all, showing) = crate::summary::versions(db, m.id)?;
                if let Some(v) = all.into_iter().find(|v| Some(v.id) == showing) {
                    add.execute((&v.text, None::<String>, m.id, None::<String>, None::<i64>, "summary")).map_err(err)?;
                }
            }
        }
        tx.commit().map_err(err)?;
        self.built = Some(mark);
        Ok(())
    }

    /// The best `limit` hits for `query`, in one meeting or all: where, who, when and a snippet. Only the tests read
    /// the text alone.
    #[cfg(test)]
    pub fn search(&mut self, db: &Connection, query: &str, meeting: Option<i64>, limit: usize) -> Result<String, String> {
        self.search_data(db, query, meeting, limit).map(|h| h.to_string())
    }

    pub fn search_data(&mut self, db: &Connection, query: &str, meeting: Option<i64>, limit: usize) -> Result<Hits, String> {
        let words: Vec<String> = query.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"")).collect();
        if words.is_empty() {
            return Err("Search for some words.".into());
        }
        self.fresh(db)?;
        // Every word first; when nothing has them all, any of them, best first.
        let mut hits = self.hits(&words.join(" "), meeting, limit)?;
        if hits.is_empty() && words.len() > 1 {
            hits = self.hits(&words.join(" OR "), meeting, limit)?;
        }
        let titles: std::collections::HashMap<i64, (String, i64)> = meeting::list(db)?.into_iter().map(|m| (m.id, (m.title, m.started))).collect();
        let hits = hits
            .into_iter()
            .map(|(id, speaker, start, kind, snippet)| {
                let (title, started) = titles.get(&id).cloned().unwrap_or_default();
                let date = date_time(started).get(..10).unwrap_or_default().to_string();
                let (r#where, speaker, time) = match (kind.as_str(), speaker, start) {
                    ("line", Some(s), Some(t)) => ("line", Some(s), Some(hms(t))),
                    ("summary", ..) => ("summary", None, None),
                    _ => ("title", None, None),
                };
                Hit { meeting: id, title, date, r#where, speaker, time, snippet }
            })
            .collect();
        Ok(Hits { query: query.trim().to_string(), hits })
    }

    #[allow(clippy::type_complexity)]
    fn hits(&self, q: &str, meeting: Option<i64>, limit: usize) -> Result<Vec<(i64, Option<String>, Option<i64>, String, String)>, String> {
        self.fts
            .prepare("SELECT meeting, speaker, start, kind, snippet(doc, 0, '**', '**', '…', 32) FROM doc WHERE doc MATCH ?1 AND (?2 IS NULL OR meeting = ?2) ORDER BY bm25(doc) LIMIT ?3")
            .and_then(|mut s| s.query_map((q, meeting, limit.max(1) as i64), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).and_then(|r| r.collect()))
            .map_err(|e| format!("Couldn't search your meetings: {e}"))
    }
}

#[derive(Serialize)]
pub struct Hits {
    /// For the text when nothing is found; not part of the data.
    #[serde(skip)]
    query: String,
    pub hits: Vec<Hit>,
}

#[derive(Serialize)]
pub struct Hit {
    pub meeting: i64,
    pub title: String,
    /// The meeting's day, `YYYY-MM-DD`.
    pub date: String,
    /// `line`, `summary` or `title`; `speaker` and `time` (`hh:mm:ss`) only for a line.
    pub r#where: &'static str,
    pub speaker: Option<String>,
    pub time: Option<String>,
    pub snippet: String,
}

impl fmt::Display for Hits {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.hits.is_empty() {
            return write!(f, "Nothing found for \"{}\".", self.query);
        }
        let out: Vec<String> = self
            .hits
            .iter()
            .map(|h| {
                let r#where = match (h.r#where, &h.speaker, &h.time) {
                    ("line", Some(s), Some(t)) => format!("{s} {t}"),
                    ("summary", ..) => "in the summary".into(),
                    _ => "in the title".into(),
                };
                format!("#{} · {} · {}\n  {where} · {}", h.meeting, h.title, h.date, h.snippet)
            })
            .collect();
        f.write_str(&out.join("\n\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A data folder with meeting 1 done (a muted line left out, an included one kept) and meeting 2 writing up.
    fn db() -> (tempfile::TempDir, Connection) {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        db.execute_batch(
            "INSERT INTO meeting(id, title, started, duration_ms, source_app, state) VALUES (1, 'Backend coding round', 1764498660000, 6246000, 'Google Chrome', 'done');
             INSERT INTO meeting(id, title, started, state) VALUES (2, 'Standup', 1764585060000, 'transcribing');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, clean) VALUES (1, 4000, 8000, 'Me', 'hi thanks for having me', 'Hi, thanks for having me.');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 2472000, 2480000, 'Priya', 'how would you handle two reservations for the same table');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute) VALUES (1, 3000000, 3004000, 'Me', 'my secret reservation password', 'muted');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute, included) VALUES (1, 3100000, 3104000, 'Me', 'I would lock the table row', 'muted', 1);",
        )
        .unwrap();
        (tmp, db)
    }

    #[test]
    fn times_read_and_write_as_hh_mm_ss() {
        assert_eq!(hms(6_246_000), "01:44:06");
        assert_eq!(parse_hms("00:41:12"), Some(2_472_000));
        assert_eq!(parse_hms("41:12"), Some(2_472_000));
        assert_eq!(parse_hms("90"), Some(90_000));
        assert_eq!(parse_hms("1:x"), None);
    }

    #[test]
    fn the_switch_is_off_until_turned_on() {
        let (_t, db) = db();
        assert!(allowed(&db).unwrap_err().contains("turned off"));
        crate::storage::write_switch(&db, ON, true).unwrap();
        assert!(allowed(&db).is_ok());
    }

    #[test]
    fn list_shows_each_meeting_on_a_line_and_filters() {
        let (_t, db) = db();
        let all = list(&db, None, None, None, 20).unwrap();
        let lines: Vec<&str> = all.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("#2 · Standup") && lines[0].ends_with("writing up"), "{all}");
        assert!(lines[1].contains("#1 · Backend coding round") && lines[1].contains("1 h 44 min · Google Chrome · Me, Priya"), "{all}");
        assert_eq!(list(&db, None, None, Some("chrome"), 20).unwrap().lines().count(), 1);
        assert_eq!(list(&db, None, None, Some("zoom"), 20).unwrap(), "No meetings found.");
        assert!(list(&db, Some("yesterday"), None, None, 20).unwrap_err().contains("isn't a date"));
        // Someone heard only as echo isn't named.
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, echo) VALUES (1, 3200000, 3201000, 'Ravi', 'echoed', 1)", []).unwrap();
        assert!(list(&db, None, None, None, 20).unwrap().ends_with("Me, Priya"));
    }

    #[test]
    fn a_transcript_leaves_out_what_the_notes_leave_out() {
        let (_t, db) = db();
        let t = transcript(&db, 1, None, None, false, CAP).unwrap();
        assert!(t.contains("Me 00:00:04\nHi, thanks for having me.") && t.contains("Priya 00:41:12") && t.contains("lock the table row"), "{t}");
        assert!(!t.contains("secret"), "a muted line left out never leaves");
        assert!(transcript(&db, 1, None, None, true, CAP).unwrap().contains("hi thanks for having me"));
        let part = transcript(&db, 1, parse_hms("40:00"), parse_hms("50:00"), false, CAP).unwrap();
        assert!(part.contains("Priya") && !part.contains("thanks"), "{part}");
        assert!(transcript(&db, 2, None, None, false, CAP).unwrap_err().contains("still being written up"));
        assert_eq!(transcript(&db, 9, None, None, false, CAP).unwrap_err(), "There's no meeting #9.");
    }

    #[test]
    fn a_long_transcript_comes_in_parts() {
        let (_t, db) = db();
        let t = transcript(&db, 1, None, None, false, 150).unwrap();
        assert!(t.ends_with("More from 00:41:12: call again with from=\"00:41:12\"."), "{t}");
        assert!(transcript(&db, 1, parse_hms("00:41:12"), None, false, CAP).unwrap().starts_with("#1"));
    }

    #[test]
    fn search_ranks_stems_and_never_finds_a_left_out_line() {
        let (_t, db) = db();
        let mut ix = Index::new().unwrap();
        let r = ix.search(&db, "reserve", None, 20).unwrap();
        assert!(r.contains("Priya 00:41:12") && r.contains("**reservations**"), "{r}");
        assert!(!r.contains("secret"), "{r}");
        assert_eq!(ix.search(&db, "password", None, 20).unwrap(), "Nothing found for \"password\".");
        assert!(ix.search(&db, "lock row", Some(1), 20).unwrap().contains("Me 00:51:40"));
        assert!(ix.search(&db, "coding", None, 20).unwrap().contains("in the title"));
        assert!(ix.search(&db, "  ", None, 20).is_err());
        // A change after the first search is found by the next one.
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, 5000000, 5001000, 'Priya', 'any questions about overbooking')", []).unwrap();
        assert!(ix.search(&db, "overbooking", None, 20).unwrap().contains("Priya 01:23:20"));
        // The words as heard and the speaker are found too; the snippet shows the cleaned line.
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, clean) VALUES (1, 5100000, 5101000, 'Me', 'gonna ship friday', 'Going to ship Friday.')", []).unwrap();
        assert!(ix.search(&db, "gonna", None, 20).unwrap().contains("Me 01:25:00 · Going to ship Friday."));
        let r = ix.search(&db, "Priya", None, 20).unwrap();
        assert!(r.contains("Priya 00:41:12") && !r.contains("Me 00:"), "{r}");
    }

    #[test]
    fn a_lookup_in_one_meeting_brings_neighbouring_lines_and_never_a_left_out_one() {
        let (_t, db) = db();
        let (text, at) = lookup(&db, 1, "reserve", None, 6, 8_000).unwrap();
        assert_eq!(at, [2_472_000]);
        assert!(text.starts_with("Me 00:00:04\nHi, thanks for having me.\nPriya 00:41:12\nhow would you handle two reservations"), "the line before comes too: {text}");
        assert!(lookup(&db, 1, "secret password", None, 6, 8_000).unwrap().1.is_empty());
        assert!(lookup(&db, 1, "reservations", Some("me"), 6, 8_000).unwrap().1.is_empty(), "only Priya said it");
    }

    #[test]
    fn a_summary_is_the_version_on_show() {
        let (_t, db) = db();
        let none = summary(&db, 1).unwrap();
        assert!(none.starts_with("#1 · Backend coding round") && none.ends_with("\nNo summary yet."), "{none}");
        db.execute("INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text, edited) VALUES (1, 'Recap', '', 'p', 'm', 1764505000000, 1, '\"unknown\"', '## Recap\n- Locks per table', 0)", []).unwrap();
        let s = summary(&db, 1).unwrap();
        assert!(s.starts_with("#1 · Backend coding round") && s.contains("Summary (Recap,") && s.ends_with("- Locks per table"), "{s}");
    }
}
