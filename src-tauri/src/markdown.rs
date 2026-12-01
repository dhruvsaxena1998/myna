//! Save each meeting as Markdown in a folder (#251): every finished meeting as a `.md` file in the folder the user
//! picked (an Obsidian vault, say), kept in step as the meeting changes, but never over the user's own edits: the
//! `markdown` table holds a hash of what Myna last wrote, and a file that no longer matches it is left alone.

use crate::storage::{read_switch, read_text, write_switch, write_text};
use rusqlite::{Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const ON: &str = "meeting_md_on";
pub const DIR: &str = "meeting_md_dir";
const EDITED: &str = "Markdown not updated: you edited the file.";

/// `{on, dir}`: the switch and the folder, none until one is picked.
pub fn get(db: &Connection) -> Result<(bool, Option<String>), String> {
    let err = |e: rusqlite::Error| format!("Couldn't read the Markdown setting: {e}");
    Ok((read_switch(db, ON, false).map_err(err)?, read_text(db, DIR).map_err(err)?.filter(|d| !d.is_empty())))
}

pub fn set(db: &Connection, on: bool, dir: Option<&str>) -> Result<(), String> {
    let err = |e: rusqlite::Error| format!("Couldn't save the Markdown setting: {e}");
    write_switch(db, ON, on).map_err(err)?;
    if let Some(d) = dir {
        write_text(db, DIR, d).map_err(err)?;
    }
    Ok(())
}

fn hash(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn hms(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn local(ms: i64) -> libc::tm {
    let t = (ms / 1000) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    tm
}

/// `2026-11-30T16:01:00+05:30`, local time.
fn iso(ms: i64) -> String {
    let tm = local(ms);
    let off = tm.tm_gmtoff / 60;
    let sign = if off < 0 { '-' } else { '+' };
    format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec, off.abs() / 60, off.abs() % 60)
}

fn duration(ms: i64) -> String {
    let m = (ms + 30_000) / 60_000;
    if m >= 60 { format!("{} h {} min", m / 60, m % 60) } else { format!("{} min", m.max(1)) }
}

/// `2026-11-30 1601 Backend coding round restaurant reservations`: characters Finder or Obsidian dislike dropped,
/// spaces collapsed, at most 120 characters and 200 bytes (a file name holds 255, ` (2).md.part` included).
pub fn file_stem(started: i64, title: &str) -> String {
    let tm = local(started);
    let clean: String = title.chars().filter(|c| !"/:\\*?\"<>|#^[]".contains(*c) && !c.is_control()).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let stem = format!("{}-{:02}-{:02} {:02}{:02} {}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, if clean.is_empty() { "Untitled" } else { &clean });
    let short: String = stem.chars().scan(0, |bytes, c| { *bytes += c.len_utf8(); (*bytes <= 200).then_some(c) }).take(120).collect();
    short.trim_end().trim_end_matches('.').to_string()
}

/// Meeting `id` as Markdown, and its file name stem; none until it's written up.
pub fn render(db: &Connection, id: i64) -> Result<Option<(String, String, i64)>, String> {
    let Some(m) = crate::meeting::list(db)?.into_iter().find(|m| m.id == id) else { return Ok(None) };
    if m.state != "done" {
        return Ok(None);
    }
    let lines: Vec<_> = crate::meeting::lines(db, id)?.into_iter().filter(|l| !l.hidden).collect();
    let mut who: Vec<String> = vec![];
    for l in &lines {
        if !who.contains(&l.speaker) {
            who.push(l.speaker.clone());
        }
    }
    who.sort_by_key(|s| s != "Me");
    let q = |s: &str| serde_json::to_string(s).unwrap(); // a JSON string is a valid YAML one
    let mut out = format!("---\ntitle: {}\ndate: {}\n", q(&m.title), iso(m.started));
    if let Some(d) = m.duration_ms {
        out += &format!("duration: {}\n", duration(d));
    }
    if let Some(a) = &m.source_app {
        out += &format!("app: {}\n", q(a));
    }
    out += &format!("speakers: [{}]\nmyna_id: {id}\n---\n\n", who.iter().map(|s| q(s)).collect::<Vec<_>>().join(", "));
    let (all, showing) = crate::summary::versions(db, id)?;
    if let Some(v) = all.into_iter().find(|v| Some(v.id) == showing) {
        out += &format!("## Summary\n\n{}\n\n", v.text.trim());
    }
    out += "## Transcript\n\n";
    for l in &lines {
        out += &format!("**{}** {}\n{}\n\n", l.speaker, hms(l.start_ms), l.clean.as_ref().unwrap_or(&l.text).trim());
    }
    Ok(Some((out.trim_end().to_string() + "\n", file_stem(m.started, &m.title), m.started)))
}

/// What Myna last wrote for a meeting: where, its hash, and what went wrong last time.
struct Kept {
    path: Option<PathBuf>,
    hash: Option<String>,
}

fn kept(db: &Connection, id: i64, started: i64) -> Result<Option<Kept>, String> {
    // A row for another meeting that once had this id (an older Myna deleted that one) isn't this one's.
    db.query_row("SELECT path, hash FROM markdown WHERE meeting = ?1 AND started = ?2", (id, started), |r| {
        Ok(Kept { path: r.get::<_, Option<String>>(0)?.map(PathBuf::from), hash: r.get(1)? })
    })
    .optional()
    .map_err(|e| format!("Couldn't read the Markdown record: {e}"))
}

fn record(db: &Connection, id: i64, started: i64, path: Option<&Path>, hash: Option<&str>, error: Option<&str>) -> Result<(), String> {
    db.execute(
        "INSERT INTO markdown(meeting, started, path, hash, error) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(meeting) DO UPDATE SET started = ?2, error = ?5,
           path = CASE WHEN started = ?2 THEN COALESCE(?3, path) ELSE ?3 END, hash = CASE WHEN started = ?2 THEN COALESCE(?4, hash) ELSE ?4 END",
        (id, started, path.map(|p| p.to_string_lossy().into_owned()), hash, error),
    )
    .map(drop)
    .map_err(|e| format!("Couldn't keep the Markdown record: {e}"))
}

/// A free `<stem>.md` in `dir`, or `<stem> (2).md`…; a file holding exactly what Myna wrote or would write for this
/// meeting counts as free: it's this meeting's own (under another case of the name, or left by a crash before `record`).
fn free(dir: &Path, stem: &str, ours: &[&str]) -> PathBuf {
    (1..)
        .map(|n| dir.join(if n == 1 { format!("{stem}.md") } else { format!("{stem} ({n}).md") }))
        .find(|p| !p.exists() || std::fs::read_to_string(p).is_ok_and(|t| ours.contains(&hash(&t).as_str())))
        .unwrap()
}

/// Removes the subfolder a file just left, if that emptied it; never the chosen folder itself.
fn tidy(left: &Path, dir: &Path) {
    if let Some(p) = left.parent().filter(|p| *p != dir) {
        let _ = std::fs::remove_dir(p); // fails when it still holds something, which is the point
    }
}

/// Written aside and moved in whole, so a crash never leaves half a file.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let part = path.with_extension("md.part");
    std::fs::write(&part, text).and_then(|_| std::fs::rename(&part, path)).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        e.to_string()
    })
}

/// Brings meeting `id`'s file up to date, if Save as Markdown is on. The database is never locked during file work.
/// A failure is kept for the meeting's page and tried again on the next change; it never fails the meeting.
pub fn sync(db: &Mutex<Connection>, id: i64) -> Result<(), String> {
    // One at a time: two changes in a row must not write the same file at once.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (rendered, before, dir, sub) = {
        let db = db.lock().unwrap();
        let (on, dir) = get(&db)?;
        let Some(dir) = dir.filter(|_| on) else { return Ok(()) };
        let Some(r) = render(&db, id)? else { return Ok(()) };
        let before = kept(&db, id, r.2)?;
        (r, before, PathBuf::from(dir), crate::folders::dir_of(&db, id)?)
    };
    // A filed meeting's file sits in a subfolder named after its Myna folder; an Inbox one at the top.
    let target = sub.map_or(dir.clone(), |s| dir.join(s));
    let (text, stem, started) = rendered;
    let new_hash = hash(&text);
    let old = before.as_ref().and_then(|k| k.path.clone()).filter(|p| p.exists());
    // What Myna last wrote, and what it would write now (the file of a crash between `write` and `record`).
    let ours: Vec<&str> = before.as_ref().and_then(|k| k.hash.as_deref()).into_iter().chain([new_hash.as_str()]).collect();
    let mut moved = None; // an edited file is never rewritten, but it follows its meeting to another folder
    let result: Result<PathBuf, String> = (|| {
        if !dir.is_dir() {
            return Err(format!("the folder {} isn't there", dir.display()));
        }
        std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        // Same folder: the meeting's own file, renamed with its title. Another folder: a new file; the old one is
        // left alone, edited or not.
        let mine = old.as_deref().filter(|p| p.starts_with(&dir));
        if let Some(m) = mine {
            let on_disk = std::fs::read_to_string(m).map_err(|e| e.to_string())?;
            if !ours.contains(&hash(&on_disk).as_str()) {
                // Under its own name, unless another file has it there: then it stays where it is.
                let to = target.join(m.file_name().unwrap_or_default());
                if m.parent() != Some(target.as_path()) && !to.exists() && std::fs::rename(m, &to).is_ok() {
                    tidy(m, &dir);
                    moved = Some(to);
                }
                return Err(EDITED.into());
            }
        }
        let path = free(&target, &stem, &ours);
        if let Some(m) = mine.filter(|m| *m != path) {
            std::fs::rename(m, &path).map_err(|e| e.to_string())?; // a rename, so a case-only change keeps the file
            tidy(m, &dir);
        }
        if std::fs::read_to_string(&path).map_or(true, |t| hash(&t) != new_hash) {
            write(&path, &text)?;
        }
        Ok(path)
    })();
    let db = db.lock().unwrap();
    match result {
        Ok(path) => record(&db, id, started, Some(&path), Some(&new_hash), None),
        Err(e) if e == EDITED => record(&db, id, started, moved.as_deref(), None, Some(EDITED)),
        Err(e) => {
            record(&db, id, started, None, None, Some(&format!("Markdown not saved: {e}")))?;
            Err(e)
        }
    }
}

/// What the meeting's page says about its file: not saved and why, or left alone because the user edited it.
pub fn note(db: &Connection, id: i64) -> Result<Option<String>, String> {
    if !get(db)?.0 {
        return Ok(None);
    }
    db.query_row(&format!("SELECT k.error FROM {THIS} WHERE k.meeting = ?1"), [id], |r| r.get(0)).optional().map(Option::flatten).map_err(|e| e.to_string())
}

/// Rows of the meetings that have them; one left by a deleted meeting whose id was reused (an older Myna) isn't its.
const THIS: &str = "markdown k JOIN meeting m ON m.id = k.meeting AND m.started = k.started";

/// The meetings with a file, to bring them all up to date when what the notes leave out changes.
pub fn written(db: &Connection) -> Result<Vec<i64>, String> {
    db.prepare(&format!("SELECT k.meeting FROM {THIS} WHERE k.path IS NOT NULL"))
        .and_then(|mut q| q.query_map([], |r| r.get(0)).and_then(|r| r.collect()))
        .map_err(|e| e.to_string())
}

/// The finished meetings with no file in the current folder yet: "Also save your N earlier meetings".
pub fn earlier(db: &Connection) -> Result<Vec<i64>, String> {
    let Some(dir) = get(db)?.1 else { return Ok(vec![]) };
    let mut q = db
        .prepare("SELECT m.id, k.path FROM meeting m LEFT JOIN markdown k ON k.meeting = m.id AND k.started = m.started WHERE m.state = 'done' ORDER BY m.started")
        .map_err(|e| e.to_string())?;
    let rows: Vec<(i64, Option<String>)> = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).and_then(|r| r.collect()).map_err(|e| e.to_string())?;
    Ok(rows.into_iter().filter(|(_, p)| p.as_ref().is_none_or(|p| !Path::new(p).starts_with(&dir))).map(|(id, _)| id).collect())
}

/// The meetings whose last write failed, to try again at launch.
pub fn failed(db: &Connection) -> Result<Vec<i64>, String> {
    db.prepare(&format!("SELECT k.meeting FROM {THIS} WHERE k.error IS NOT NULL AND k.error <> ?1"))
        .and_then(|mut q| q.query_map([EDITED], |r| r.get(0)).and_then(|r| r.collect()))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Mutex<Connection>, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(&tmp.path().join("data")).unwrap();
        let vault = tmp.path().join("vault");
        std::fs::create_dir(&vault).unwrap();
        db.execute_batch(
            "INSERT INTO meeting(id, title, started, duration_ms, source_app, state) VALUES (1, 'Backend: coding #round?', 1764498660000, 6246000, 'Google Chrome', 'done');
             INSERT INTO meeting(id, title, started, state) VALUES (2, 'Standup', 1764585060000, 'transcribing');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, clean) VALUES (1, 4000, 8000, 'Me', 'hi thanks', 'Hi, thanks.');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label) VALUES (1, 2472000, 2480000, 'Speaker 2', 'two reservations at once', 'Priya');
             INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute) VALUES (1, 3000000, 3004000, 'Me', 'my secret', 'muted');",
        )
        .unwrap();
        set(&db, true, Some(vault.to_str().unwrap())).unwrap();
        (tmp, Mutex::new(db), vault)
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut f: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        f.sort();
        f
    }

    #[test]
    fn a_name_drops_what_finder_and_obsidian_dislike() {
        assert!(file_stem(0, "Backend: coding #round? [v2]").ends_with(" Backend coding round v2"));
        assert!(file_stem(0, "  ").ends_with(" Untitled"));
        assert_eq!(file_stem(0, &"x".repeat(300)).chars().count(), 120);
        assert!(file_stem(0, &"会".repeat(100)).len() <= 200, "a file name holds 255 bytes, not characters");
    }

    #[test]
    fn turning_keep_my_voice_off_takes_the_lines_out_of_the_files() {
        let (_t, db, vault) = setup();
        write_switch(&db.lock().unwrap(), "meeting_keep_teams", true).unwrap();
        sync(&db, 1).unwrap();
        let path = vault.join(&files(&vault)[0]);
        assert!(std::fs::read_to_string(&path).unwrap().contains("my secret"));
        write_switch(&db.lock().unwrap(), "meeting_keep_teams", false).unwrap();
        let ids = written(&db.lock().unwrap()).unwrap(); // the lock goes before sync takes it
        for id in ids {
            sync(&db, id).unwrap();
        }
        assert!(!std::fs::read_to_string(&path).unwrap().contains("my secret"));
    }

    #[test]
    fn a_case_only_title_change_renames_the_file() {
        let (_t, db, vault) = setup();
        db.lock().unwrap().execute("UPDATE meeting SET title = 'interview' WHERE id = 1", []).unwrap();
        sync(&db, 1).unwrap();
        db.lock().unwrap().execute("UPDATE meeting SET title = 'Interview' WHERE id = 1", []).unwrap();
        sync(&db, 1).unwrap();
        let f = files(&vault);
        assert!(f.len() == 1 && f[0].ends_with(" Interview.md"), "{f:?}");
    }

    #[test]
    fn a_file_written_just_before_a_crash_is_still_myna_s() {
        let (_t, db, vault) = setup();
        let (text, stem, _) = render(&db.lock().unwrap(), 1).unwrap().unwrap();
        std::fs::write(vault.join(format!("{stem}.md")), &text).unwrap(); // written, never recorded
        sync(&db, 1).unwrap();
        assert_eq!(files(&vault), [format!("{stem}.md")], "no (2)");
        db.lock().unwrap().execute("INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text, edited) VALUES (1, 'Recap', '', 'p', 'm', 1, 1, '\"unknown\"', '- Locks', 0)", []).unwrap();
        std::fs::write(vault.join(format!("{stem}.md")), render(&db.lock().unwrap(), 1).unwrap().unwrap().0).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(note(&db.lock().unwrap(), 1).unwrap(), None, "not taken for the user's edit");
    }

    #[test]
    fn an_edited_file_in_the_old_folder_doesnt_stop_the_new_one() {
        let (tmp, db, vault) = setup();
        sync(&db, 1).unwrap();
        std::fs::write(vault.join(&files(&vault)[0]), "my own notes").unwrap();
        let other = tmp.path().join("other");
        std::fs::create_dir(&other).unwrap();
        set(&db.lock().unwrap(), true, Some(other.to_str().unwrap())).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(files(&other).len(), 1);
        assert_eq!(std::fs::read_to_string(vault.join(&files(&vault)[0])).unwrap(), "my own notes");
        assert_eq!(note(&db.lock().unwrap(), 1).unwrap(), None);
        assert!(earlier(&db.lock().unwrap()).unwrap().is_empty());
    }

    #[test]
    fn the_file_has_front_matter_summary_and_transcript_and_leaves_out_what_the_notes_leave_out() {
        let (_t, db, vault) = setup();
        sync(&db, 1).unwrap();
        let f = files(&vault);
        assert_eq!(f.len(), 1);
        assert!(f[0].ends_with(" Backend coding round.md"), "{f:?}");
        let text = std::fs::read_to_string(vault.join(&f[0])).unwrap();
        assert!(text.starts_with("---\ntitle: \"Backend: coding #round?\"\ndate: 2025-11-30T"), "{text}");
        assert!(text.contains("duration: 1 h 44 min\napp: \"Google Chrome\"\nspeakers: [\"Me\", \"Priya\"]\nmyna_id: 1\n---"), "{text}");
        assert!(text.contains("## Transcript\n\n**Me** 00:00:04\nHi, thanks.\n\n**Priya** 00:41:12\ntwo reservations at once\n"), "{text}");
        assert!(!text.contains("## Summary") && !text.contains("secret"), "{text}");
        sync(&db, 2).unwrap(); // still being written up: nothing yet
        assert_eq!(files(&vault).len(), 1);
    }

    #[test]
    fn changes_rewrite_and_rename_the_file_but_never_over_your_edits() {
        let (_t, db, vault) = setup();
        sync(&db, 1).unwrap();
        db.lock().unwrap().execute_batch("UPDATE meeting SET title = 'Interview' WHERE id = 1; INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text, edited) VALUES (1, 'Recap', '', 'p', 'm', 1, 1, '\"unknown\"', '- Locks per table', 0);").unwrap();
        sync(&db, 1).unwrap();
        let f = files(&vault);
        assert!(f.len() == 1 && f[0].ends_with(" Interview.md"), "renamed, not copied: {f:?}");
        let path = vault.join(&f[0]);
        assert!(std::fs::read_to_string(&path).unwrap().contains("## Summary\n\n- Locks per table\n\n## Transcript"));
        std::fs::write(&path, "my own notes").unwrap();
        db.lock().unwrap().execute("UPDATE meeting SET title = 'Interview 2' WHERE id = 1", []).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "my own notes");
        assert_eq!(note(&db.lock().unwrap(), 1).unwrap().as_deref(), Some(EDITED));
        assert!(failed(&db.lock().unwrap()).unwrap().is_empty(), "an edited file isn't retried");
    }

    #[test]
    fn a_name_taken_by_another_file_gets_a_number() {
        let (_t, db, vault) = setup();
        let stem = render(&db.lock().unwrap(), 1).unwrap().unwrap().1;
        std::fs::write(vault.join(format!("{stem}.md")), "someone else's").unwrap();
        sync(&db, 1).unwrap();
        assert!(vault.join(format!("{stem} (2).md")).exists());
        assert_eq!(std::fs::read_to_string(vault.join(format!("{stem}.md"))).unwrap(), "someone else's");
    }

    #[test]
    fn a_missing_folder_is_kept_as_a_note_and_tried_again() {
        let (_t, db, vault) = setup();
        std::fs::remove_dir(&vault).unwrap();
        assert!(sync(&db, 1).is_err());
        assert!(note(&db.lock().unwrap(), 1).unwrap().unwrap().starts_with("Markdown not saved: the folder"));
        assert_eq!(failed(&db.lock().unwrap()).unwrap(), [1]);
        std::fs::create_dir(&vault).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(note(&db.lock().unwrap(), 1).unwrap(), None);
        assert_eq!(files(&vault).len(), 1);
    }

    #[test]
    fn off_writes_nothing_and_a_new_folder_lists_the_earlier_meetings() {
        let (tmp, db, vault) = setup();
        set(&db.lock().unwrap(), false, None).unwrap();
        sync(&db, 1).unwrap();
        assert!(files(&vault).is_empty());
        set(&db.lock().unwrap(), true, None).unwrap();
        assert_eq!(earlier(&db.lock().unwrap()).unwrap(), [1]);
        sync(&db, 1).unwrap();
        assert!(earlier(&db.lock().unwrap()).unwrap().is_empty());
        let other = tmp.path().join("other");
        std::fs::create_dir(&other).unwrap();
        set(&db.lock().unwrap(), true, Some(other.to_str().unwrap())).unwrap();
        assert_eq!(earlier(&db.lock().unwrap()).unwrap(), [1]);
        sync(&db, 1).unwrap();
        assert_eq!((files(&vault).len(), files(&other).len()), (1, 1), "the old file stays where it was");
    }

    #[test]
    fn a_filed_meetings_file_follows_its_folder_and_an_edited_one_moves_without_being_rewritten() {
        let (_t, db, vault) = setup();
        sync(&db, 1).unwrap();
        let name = files(&vault)[0].clone();
        let acme = crate::folders::create(&db.lock().unwrap(), "Clients: Acme").unwrap();
        crate::folders::move_to(&db.lock().unwrap(), 1, Some(acme)).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(files(&vault), ["Clients Acme"], "moved, not copied");
        assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
        assert!(earlier(&db.lock().unwrap()).unwrap().is_empty(), "a file in a subfolder is in the folder");
        // The folder renamed: the file moves to the new subfolder and the emptied one goes.
        crate::folders::rename(&db.lock().unwrap(), acme, "Acme").unwrap();
        sync(&db, 1).unwrap();
        assert_eq!((files(&vault), files(&vault.join("Acme"))), (vec!["Acme".to_string()], vec![name.clone()]));
        // Edited by hand, then its folder deleted: it goes back to the top with the edit untouched.
        std::fs::write(vault.join("Acme").join(&name), "my own notes").unwrap();
        crate::folders::delete(&db.lock().unwrap(), acme).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(files(&vault), [name.clone()]);
        assert_eq!(std::fs::read_to_string(vault.join(&name)).unwrap(), "my own notes");
        assert_eq!(note(&db.lock().unwrap(), 1).unwrap().as_deref(), Some(EDITED));
        sync(&db, 1).unwrap();
        assert_eq!(files(&vault), [name], "and it stays put after");
    }

    #[test]
    fn a_row_left_by_a_deleted_meeting_with_the_same_id_is_not_this_ones() {
        let (_t, db, vault) = setup();
        let stale = vault.join("old meeting.md");
        std::fs::write(&stale, "old").unwrap();
        db.lock().unwrap().execute("INSERT INTO markdown(meeting, started, path, hash) VALUES (1, 5, ?1, ?2)", (stale.to_str().unwrap(), hash("old"))).unwrap();
        sync(&db, 1).unwrap();
        assert_eq!(std::fs::read_to_string(&stale).unwrap(), "old");
        assert_eq!(files(&vault).len(), 2);
        db.lock().unwrap().execute("INSERT INTO markdown(meeting, started, error) VALUES (2, 5, 'Markdown not saved: gone')", []).unwrap();
        let db = db.lock().unwrap();
        assert_eq!((note(&db, 2).unwrap(), failed(&db).unwrap()), (None, vec![]), "nor its error");
    }
}
