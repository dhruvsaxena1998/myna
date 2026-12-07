use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

/// One step per schema version; `open` runs every step above the file's `user_version`.
/// Version 1 is the empty base schema. Append, never edit, a step.
///
/// Every step only adds: new tables, new columns that are nullable or have a DEFAULT. Never drop, rename or
/// reshape what an older Myna reads or writes, because a user's data file outlives the build that made it
/// (they update, a dev build opens the same folder, they go back). `migrations_only_add` enforces this.
/// To retire something, stop using it in one release and drop it, if ever, a release or two later.
const MIGRATIONS: &[&str] = &[
    "",
    "CREATE TABLE active_model(task TEXT PRIMARY KEY, model_id TEXT NOT NULL);",
    "CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    "CREATE TABLE word(id INTEGER PRIMARY KEY, spelling TEXT NOT NULL, heard TEXT);",
    "CREATE TABLE trace(id INTEGER PRIMARY KEY, started INTEGER NOT NULL, mode TEXT NOT NULL, app TEXT, bundle TEXT, model TEXT,
        audio_ms INTEGER NOT NULL, outcome TEXT NOT NULL, reason TEXT, load_ms REAL, paste_ms REAL);
     CREATE TABLE step(trace INTEGER NOT NULL REFERENCES trace(id), kind TEXT NOT NULL, text TEXT NOT NULL, ms REAL NOT NULL,
        settings TEXT, edits TEXT);",
    "CREATE TABLE provider(id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, name TEXT NOT NULL UNIQUE COLLATE NOCASE, url TEXT NOT NULL);
     CREATE TABLE route(slot TEXT PRIMARY KEY, provider_id INTEGER NOT NULL REFERENCES provider(id), model TEXT NOT NULL);",
    "UPDATE provider SET kind = 'openai' WHERE kind <> 'openrouter';
     CREATE TABLE model_list(provider_id INTEGER PRIMARY KEY REFERENCES provider(id), json TEXT NOT NULL, fetched INTEGER NOT NULL);",
    "CREATE TABLE keep_word(word TEXT PRIMARY KEY COLLATE NOCASE);
     CREATE TABLE feedback(trace INTEGER PRIMARY KEY REFERENCES trace(id), rating TEXT NOT NULL, corrected TEXT, created INTEGER NOT NULL);
     CREATE TABLE fix_dismissed(key TEXT PRIMARY KEY, seen INTEGER NOT NULL);",
    "CREATE TABLE meeting(id INTEGER PRIMARY KEY, started INTEGER NOT NULL, duration_ms INTEGER, source_app TEXT,
        title TEXT NOT NULL DEFAULT 'Untitled meeting', state TEXT NOT NULL);",
    "CREATE TABLE segment(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL REFERENCES meeting(id), start_ms INTEGER NOT NULL, end_ms INTEGER NOT NULL,
        speaker TEXT NOT NULL, text TEXT NOT NULL);
     ALTER TABLE meeting ADD COLUMN failure TEXT;",
    // `mute`: NULL (no add-on, or an older Myna's row) means unmuted, else 'muted' | 'unmuted' | 'unknown'.
    "CREATE TABLE mute_event(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL REFERENCES meeting(id), at_ms INTEGER NOT NULL, state TEXT NOT NULL, source TEXT NOT NULL);
     ALTER TABLE segment ADD COLUMN mute TEXT;
     ALTER TABLE segment ADD COLUMN included INTEGER NOT NULL DEFAULT 0;",
    // `segment.label` is the Them line's display name ("Speaker 2", or a caption's name); `speaker` stays 'Me' | 'Them' for older builds.
    // `meeting.note`: why voices weren't told apart, shown on the page. `meeting.captions`: 'unavailable' when the add-on couldn't read them.
    "CREATE TABLE caption_event(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL REFERENCES meeting(id), at_ms INTEGER NOT NULL, name TEXT NOT NULL, text TEXT);
     ALTER TABLE segment ADD COLUMN label TEXT;
     ALTER TABLE meeting ADD COLUMN note TEXT;
     ALTER TABLE meeting ADD COLUMN captions TEXT;",
    // Story 16. `chunk_note.input` is a hash of everything a part's notes were written from, so changed input is a
    // new row and the old one is simply not read. `summary.cost` is the run's `ai::Cost` as JSON.
    // `meeting.summary`: the version the user picked; NULL shows the newest.
    "CREATE TABLE chunk_note(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL REFERENCES meeting(id), input TEXT NOT NULL, provider TEXT NOT NULL,
        model TEXT NOT NULL, text TEXT NOT NULL, tokens INTEGER, cost TEXT NOT NULL, created INTEGER NOT NULL);
     CREATE INDEX chunk_note_input ON chunk_note(meeting, input);
     CREATE TABLE summary(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL REFERENCES meeting(id), template TEXT NOT NULL, prompt TEXT NOT NULL,
        provider TEXT NOT NULL, model TEXT NOT NULL, created INTEGER NOT NULL, parts INTEGER NOT NULL, cost TEXT NOT NULL, text TEXT NOT NULL,
        edited INTEGER NOT NULL DEFAULT 0);
     ALTER TABLE meeting ADD COLUMN summary INTEGER;",
    // `segment.clean`: the line as transcript cleanup wrote it; NULL is the line as heard. `meeting.cleanup`: the last
    // cleanup run's provider, model and cost as JSON.
    "ALTER TABLE segment ADD COLUMN clean TEXT;
     ALTER TABLE meeting ADD COLUMN cleanup TEXT;",
    // `meeting.stt`: the Endpoint that transcribed it (#45), `{provider, model, off, cost, sent_ms}` as JSON (`sent_ms`: #463); NULL is the Local model.
    "ALTER TABLE meeting ADD COLUMN stt TEXT;",
    // `meeting.ended`: when the recording stopped (unix ms, `started` plus the time it ran); NULL from a build before it.
    "ALTER TABLE meeting ADD COLUMN ended INTEGER;",
    // `segment.echo`: 1 when the line is the call coming back through the speakers into the mic (`echo.rs`).
    // `meeting.echo`: that check's `echo::Summary` as JSON; NULL is never checked.
    "ALTER TABLE segment ADD COLUMN echo INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE meeting ADD COLUMN echo TEXT;",
    // `trace.cleared`: when Keep history forgot its text (unix ms); NULL is kept. `trace.words`: the words speech-to-text
    // heard, counted before the text went, so Stats for nerds still counts them.
    "ALTER TABLE trace ADD COLUMN words INTEGER;
     ALTER TABLE trace ADD COLUMN cleared INTEGER;",
    // `provider.position`: the order AI providers lists them in, and so every model picker; NULL (an older Myna's row) goes last.
    "ALTER TABLE provider ADD COLUMN position INTEGER;",
    // `markdown`: Save each meeting as Markdown (`markdown.rs`): the file Myna last wrote for a meeting and the hash of what
    // it wrote, so a file the user edited is left alone, and why the last write failed. `started` tells a meeting that
    // reused a deleted one's id from it.
    "CREATE TABLE markdown(meeting INTEGER PRIMARY KEY, started INTEGER NOT NULL, path TEXT, hash TEXT, error TEXT);",
    // `chat`: Ask this meeting (`chat.rs`), one thread per meeting. `started`: the meeting's, so a thread an older Myna
    // left behind never shows on a meeting that reused its id. `passages`: JSON `{at: [start ms…], fallback}`;
    // `cost`: an `ai::Cost` as JSON, on answers.
    "CREATE TABLE chat(id INTEGER PRIMARY KEY, meeting INTEGER NOT NULL, started INTEGER NOT NULL, role TEXT NOT NULL, text TEXT NOT NULL, passages TEXT, model TEXT, cost TEXT, created INTEGER NOT NULL);",
    // Folders (`folders.rs`): `meeting.folder` is the folder's id, NULL or a folder that's gone being the Inbox.
    // `meeting.folder_hint`: the suggested folder as JSON, `{folder}`, `{error}` or `{done}`; NULL is never asked.
    "CREATE TABLE folder(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE COLLATE NOCASE, created INTEGER NOT NULL);
     ALTER TABLE meeting ADD COLUMN folder INTEGER;
     ALTER TABLE meeting ADD COLUMN folder_hint TEXT;",
    // `meeting.stt_pick`: the transcriber picked on the pill when the recording stopped (#478), as `stt::Pick` JSON;
    // NULL is no pick (the countdown ran out, or an older Myna's row), and the setting for new meetings is used.
    "ALTER TABLE meeting ADD COLUMN stt_pick TEXT;",
];
const SCHEMA_VERSION: i64 = MIGRATIONS.len() as i64;

/// Create the data folder and the SQLite database in it if missing. Safe to call on every launch.
pub fn open(dir: &Path) -> Result<Connection, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    let db = dir.join("myna.sqlite");
    let conn = Connection::open(&db).map_err(|e| format!("Couldn't open {}: {e}", db.display()))?;
    // WAL: `myna mcp` reads from another process while a recording writes, and a reader never blocks the writer.
    // Kept in the file; an older Myna opens it as it is.
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e| format!("Couldn't open {}: {e}", db.display()))?;
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())).map_err(|e| format!("Couldn't open {}: {e}", db.display()))?;
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| format!("Couldn't read {}: {e}", db.display()))?;
    // A newer Myna only added to the schema (see MIGRATIONS), so this one reads and writes what it knows and
    // leaves the rest, and leaves the version alone.
    for v in version..SCHEMA_VERSION {
        let step = format!("BEGIN; {} PRAGMA user_version = {}; COMMIT;", MIGRATIONS[v as usize], v + 1);
        conn.execute_batch(&step).map_err(|e| format!("Couldn't set up {}: {e}", db.display()))?;
    }
    Ok(conn)
}

/// Starts `to` (a dev build's data folder) as a snapshot of `from` (the installed app's), the first time only.
/// Read-only on `from`, so testing a migration in dev never touches the installed Myna's data.
pub fn seed(from: &Path, to: &Path) -> Result<(), String> {
    let (src, dst) = (from.join("myna.sqlite"), to.join("myna.sqlite"));
    if dst.exists() || !src.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(to).map_err(|e| format!("Couldn't create {}: {e}", to.display()))?;
    let c = Connection::open_with_flags(&src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| format!("Couldn't read {}: {e}", src.display()))?;
    c.execute("VACUUM INTO ?1", [dst.to_string_lossy()]).map_err(|e| format!("Couldn't copy {}: {e}", src.display()))?;
    // The copy would write into the installed app's Markdown folder, and its files would then look edited to it.
    Connection::open(&dst).and_then(|d| write_switch(&d, crate::markdown::ON, false)).map_err(|e| format!("Couldn't turn Save as Markdown off in {}: {e}", dst.display()))
}

// Settings: one row per key in `setting`. An older Myna reads what a newer one wrote, so:
// - a key is never renamed or reused for something else;
// - a reader never fails on a value it doesn't know: it falls back to its default;
// - a stored value's text never changes form (a switch stays "1"/"0", Look's stay "on"/"off").
// Each reader and writer returns the database error as is; callers add their own message.

/// The saved value, or None if this key was never saved.
pub fn read_text(conn: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| r.get(0)).optional()
}

/// Missing gives `default`; "1" is on; any other value is off.
pub fn read_switch(conn: &Connection, key: &str, default: bool) -> rusqlite::Result<bool> {
    Ok(read_text(conn, key)?.map_or(default, |v| v == "1"))
}

/// The saved value if it's one of `choices`, else `default`.
pub fn read_choice(conn: &Connection, key: &str, choices: &[&str], default: &str) -> rusqlite::Result<String> {
    Ok(read_text(conn, key)?.filter(|v| choices.contains(&v.as_str())).unwrap_or_else(|| default.into()))
}

/// Saves `value` under `key`, replacing what was there. Takes a transaction too.
pub fn write_text(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.execute("INSERT INTO setting(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2", [key, value]).map(drop)
}

/// Saves a switch as "1" or "0".
pub fn write_switch(conn: &Connection, key: &str, on: bool) -> rusqlite::Result<()> {
    write_text(conn, key, if on { "1" } else { "0" })
}

/// Set once setup is done, or at once for a data folder from before setup existed. Until then setup opens at launch.
pub const ONBOARDED: &str = "onboarded";

/// Whether setup should open at launch. `fresh`: the database was just created. Someone already using Myna skips it.
pub fn onboard(conn: &Connection, fresh: bool) -> rusqlite::Result<bool> {
    match read_text(conn, ONBOARDED)? {
        // Saved as "0" for a new folder, so closing setup part way still opens it next launch.
        None => write_switch(conn, ONBOARDED, !fresh).map(|_| fresh),
        v => Ok(v.as_deref() != Some("1")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(dir: &Path) -> i64 {
        Connection::open(dir.join("myna.sqlite")).unwrap()
            .query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn setup_opens_for_a_new_folder_until_done_and_never_for_an_existing_one() {
        let tmp = tempfile::tempdir().unwrap();
        let new = open(&tmp.path().join("new")).unwrap();
        assert!(onboard(&new, true).unwrap());
        assert!(onboard(&new, false).unwrap(), "closed part way: opens again next launch");
        write_switch(&new, ONBOARDED, true).unwrap();
        assert!(!onboard(&new, false).unwrap());
        let old = open(&tmp.path().join("old")).unwrap();
        assert!(!onboard(&old, false).unwrap());
        assert!(!onboard(&old, true).unwrap(), "marked done at once");
    }

    #[test]
    fn a_dev_folder_starts_as_a_copy_once_and_never_writes_the_original() {
        let tmp = tempfile::tempdir().unwrap();
        let (real, dev) = (tmp.path().join("Myna"), tmp.path().join("Myna Dev"));
        seed(&real, &dev).unwrap(); // nothing to copy yet
        assert!(!dev.exists());
        open(&real).unwrap().execute("INSERT INTO word(spelling) VALUES ('Myna')", []).unwrap();
        write_switch(&open(&real).unwrap(), crate::markdown::ON, true).unwrap();
        let before = std::fs::read(real.join("myna.sqlite")).unwrap();
        seed(&real, &dev).unwrap();
        let words = |d: &Path| open(d).unwrap().query_row("SELECT count(*) FROM word", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(words(&dev), 1);
        assert!(!read_switch(&open(&dev).unwrap(), crate::markdown::ON, false).unwrap(), "the dev copy never writes the real Markdown folder");
        open(&dev).unwrap().execute("INSERT INTO word(spelling) VALUES ('Dev')", []).unwrap();
        seed(&real, &dev).unwrap(); // already there: left alone
        assert_eq!(words(&dev), 2);
        assert_eq!(std::fs::read(real.join("myna.sqlite")).unwrap(), before, "the installed app's file is untouched");
    }

    #[test]
    fn first_launch_creates_folder_and_db_second_leaves_them() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Myna");
        open(&dir).unwrap();
        assert_eq!(version(&dir), SCHEMA_VERSION);
        Connection::open(dir.join("myna.sqlite")).unwrap().execute_batch("CREATE TABLE keep(x)").unwrap();
        open(&dir).unwrap();
        let kept: i64 = Connection::open(dir.join("myna.sqlite")).unwrap()
            .query_row("SELECT count(*) FROM sqlite_master WHERE name='keep'", [], |r| r.get(0)).unwrap();
        assert_eq!(kept, 1);
    }

    #[test]
    fn a_newer_database_still_opens_and_is_left_as_it_was() {
        let tmp = tempfile::tempdir().unwrap();
        let c = open(tmp.path()).unwrap();
        c.execute("INSERT INTO setting VALUES ('voice_key', 'Alt+Space')", []).unwrap();
        // What a later Myna adds: a table, and a column on an old table.
        c.execute_batch("CREATE TABLE from_the_future(x); ALTER TABLE word ADD COLUMN note TEXT; PRAGMA user_version = 99;").unwrap();
        drop(c);
        let c = open(tmp.path()).unwrap();
        assert_eq!(version(tmp.path()), 99, "never lowered");
        let key: String = c.query_row("SELECT value FROM setting WHERE key = 'voice_key'", [], |r| r.get(0)).unwrap();
        assert_eq!(key, "Alt+Space");
        c.execute("INSERT INTO word(spelling, heard) VALUES ('Myna', NULL)", []).unwrap(); // an older Myna's insert still works
    }

    #[test]
    fn meetings_from_before_the_pick_column_have_no_pick_and_an_older_insert_still_works() {
        // AC56
        let tmp = tempfile::tempdir().unwrap();
        let c = Connection::open(tmp.path().join("myna.sqlite")).unwrap();
        let n = MIGRATIONS.len() - 1;
        let before: String = MIGRATIONS[..n].iter().map(|m| format!("{m};")).collect();
        c.execute_batch(&before).unwrap();
        c.execute_batch(&format!("INSERT INTO meeting(started, state) VALUES (1, 'done'); PRAGMA user_version = {n};")).unwrap();
        drop(c);
        let c = open(tmp.path()).unwrap();
        c.execute("INSERT INTO meeting(started, state) VALUES (2, 'recorded')", []).unwrap(); // as an older Myna inserts
        let picks: Vec<Option<String>> = c.prepare("SELECT stt_pick FROM meeting ORDER BY id").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(picks, [None, None]);
    }

    /// The rule at the top of MIGRATIONS, as a check: an older Myna must keep working on what a newer one wrote.
    #[test]
    fn migrations_only_add() {
        // Step 7 rewrote values in a table beta.6 never had; allowed once, because no older build could read it.
        const REWROTE_UNSEEN_DATA: &[usize] = &[6];
        for (i, step) in MIGRATIONS.iter().enumerate() {
            let sql = step.to_uppercase();
            for bad in ["DROP ", " RENAME ", "DELETE FROM", "PRAGMA USER_VERSION"] {
                assert!(!sql.contains(bad), "migration {} contains `{}`: add, never remove or reshape", i + 1, bad.trim());
            }
            if sql.contains("UPDATE ") {
                assert!(REWROTE_UNSEEN_DATA.contains(&i), "migration {} rewrites existing rows: an older Myna still reads them", i + 1);
            }
            for part in sql.split("ADD COLUMN").skip(1) {
                let def = part.split(';').next().unwrap_or("");
                assert!(!def.contains("NOT NULL") || def.contains("DEFAULT"), "migration {} adds a NOT NULL column with no DEFAULT: an older Myna's inserts would fail", i + 1);
            }
        }
    }

    #[test]
    fn another_process_reads_while_the_app_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let app = open(tmp.path()).unwrap();
        app.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1);").unwrap();
        let reader = Connection::open_with_flags(tmp.path().join("myna.sqlite"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        reader.execute_batch("BEGIN").unwrap();
        let n: i64 = reader.query_row("SELECT count(*) FROM t", [], |r| r.get(0)).unwrap();
        app.execute("INSERT INTO t VALUES (2)", []).unwrap(); // a reader mid-read doesn't block this
        assert_eq!(n, 1);
        reader.execute_batch("COMMIT").unwrap();
        assert_eq!(reader.query_row("SELECT count(*) FROM t", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
        // With the app closed, the reader still opens.
        drop((app, reader));
        let reader = Connection::open_with_flags(tmp.path().join("myna.sqlite"), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(reader.query_row("SELECT count(*) FROM t", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
    }

    #[test]
    fn unwritable_location_is_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("not-a-dir");
        std::fs::write(&file, "").unwrap();
        assert!(open(&file.join("Myna")).unwrap_err().starts_with("Couldn't create"));
    }

    #[test]
    fn kinds_collapse_to_two_and_the_model_cache_appears() {
        let tmp = tempfile::tempdir().unwrap();
        let c = Connection::open(tmp.path().join("myna.sqlite")).unwrap();
        let before: String = MIGRATIONS[..6].iter().map(|m| format!("{m};")).collect();
        c.execute_batch(&before).unwrap();
        c.execute_batch("INSERT INTO provider(kind, name, url) VALUES ('ollama','A','http://x'),('custom','B','http://y'),('openrouter','C','http://z'); PRAGMA user_version = 6;").unwrap();
        drop(c);
        let c = open(tmp.path()).unwrap();
        let kinds: String = c.query_row("SELECT group_concat(kind) FROM provider ORDER BY id", [], |r| r.get(0)).unwrap();
        assert_eq!(kinds, "openai,openai,openrouter");
        c.execute("INSERT INTO model_list VALUES (1, '[]', 0)", []).unwrap();
    }

    fn plant(c: &Connection, key: &str, value: &str) {
        c.execute("INSERT INTO setting VALUES (?1, ?2)", [key, value]).unwrap();
    }

    #[test]
    fn a_switch_is_its_default_when_missing_on_for_1_and_off_for_anything_else() {
        let tmp = tempfile::tempdir().unwrap();
        let c = open(tmp.path()).unwrap();
        assert_eq!(read_switch(&c, "s", true), Ok(true));
        assert_eq!(read_switch(&c, "s", false), Ok(false));
        plant(&c, "on", "1");
        plant(&c, "off", "0");
        plant(&c, "odd", "yes");
        for default in [true, false] {
            assert_eq!(read_switch(&c, "on", default), Ok(true));
            assert_eq!(read_switch(&c, "off", default), Ok(false));
            assert_eq!(read_switch(&c, "odd", default), Ok(false), "a value this build doesn't know reads off");
        }
    }

    #[test]
    fn a_choice_is_the_saved_value_when_listed_else_the_default() {
        let tmp = tempfile::tempdir().unwrap();
        let c = open(tmp.path()).unwrap();
        let list = ["a", "b", "c"];
        assert_eq!(read_choice(&c, "k", &list, "a"), Ok("a".into()));
        assert_eq!(read_choice(&c, "k", &list, "b"), Ok("b".into()), "the default needn't be the first choice");
        plant(&c, "k", "c");
        assert_eq!(read_choice(&c, "k", &list, "a"), Ok("c".into()));
        plant(&c, "new", "z");
        assert_eq!(read_choice(&c, "new", &list, "a"), Ok("a".into()));
        assert_eq!(read_choice(&c, "new", &list, "b"), Ok("b".into()));
    }

    #[test]
    fn text_is_none_when_missing_and_as_saved_otherwise() {
        let tmp = tempfile::tempdir().unwrap();
        let c = open(tmp.path()).unwrap();
        assert_eq!(read_text(&c, "t"), Ok(None));
        plant(&c, "t", " Any text, kept {as is} ");
        assert_eq!(read_text(&c, "t"), Ok(Some(" Any text, kept {as is} ".into())));
    }

    #[test]
    fn writers_store_1_or_0_and_replace_text() {
        let tmp = tempfile::tempdir().unwrap();
        let c = open(tmp.path()).unwrap();
        write_switch(&c, "s", true).unwrap();
        assert_eq!(read_text(&c, "s"), Ok(Some("1".into())));
        write_switch(&c, "s", false).unwrap();
        assert_eq!(read_text(&c, "s"), Ok(Some("0".into())));
        write_text(&c, "t", "one").unwrap();
        let tx = c.unchecked_transaction().unwrap();
        write_text(&tx, "t", "two").unwrap(); // a transaction works too
        tx.commit().unwrap();
        assert_eq!(read_text(&c, "t"), Ok(Some("two".into())));
    }
}
