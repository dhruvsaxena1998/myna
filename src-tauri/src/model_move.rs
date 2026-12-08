//! The move from an ONNX model to the GGUF model that replaces it (#491): the GGUF one downloads in the background,
//! loads once as a check, and takes over at the next launch. Then Settings offers to delete the older files.
//! The only file that knows the move's rules; its state is one `setting` row per pair (`model_move_<ONNX id>`).

use crate::{download, models, storage};
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

/// An ONNX catalog model and the GGUF one that replaces it. `name` is what the line in Settings calls them.
pub struct Pair {
    pub from: &'static str,
    pub to: &'static str,
    pub name: &'static str,
}

/// #503 adds Parakeet Unified (English) here.
pub const PAIRS: &[Pair] = &[Pair { from: "parakeet-tdt-v3", to: "parakeet-tdt-v3-gguf", name: "Parakeet v3" }];

/// How long after launch the background step waits, so the download doesn't compete with the launch (Q5).
pub const MOVE_DELAY: Duration = Duration::from_secs(30);

/// Never rename one once a release has it: an older or newer Myna reads the same row.
#[derive(PartialEq, Debug)]
enum State {
    None,
    Started,
    Ready,
    Moved,
    Closed,
    /// Written by a newer Myna: not held, no offer, and never written over.
    Unknown,
}

fn key(p: &Pair) -> String {
    format!("model_move_{}", p.from)
}

fn state(conn: &Connection, p: &Pair) -> Result<State, String> {
    let v = storage::read_text(conn, &key(p)).map_err(|e| format!("Couldn't read the move of {}: {e}", p.name))?;
    Ok(match v.as_deref() {
        None => State::None,
        Some("started") => State::Started,
        Some("ready") => State::Ready,
        Some("moved") => State::Moved,
        Some("closed") => State::Closed,
        Some(_) => State::Unknown,
    })
}

fn write(conn: &Connection, p: &Pair, v: &str) -> Result<(), String> {
    storage::write_text(conn, &key(p), v).map_err(|e| format!("Couldn't save the move of {}: {e}", p.name))
}

fn pair<'a>(pairs: &'a [Pair], from: &str) -> Option<&'a Pair> {
    pairs.iter().find(|p| p.from == from)
}

/// The move of `from`'s pair is under way (`started` or `ready`): a task with no saved pick stays on `from` while the
/// GGUF files land, so nobody switches during a launch (Q4).
pub fn held(conn: &Connection, from: &str) -> Result<bool, String> {
    let Some(p) = pair(PAIRS, from) else { return Ok(false) };
    Ok(matches!(state(conn, p)?, State::Started | State::Ready))
}

/// The launch step, before any model loads: a pair that is `ready` with the GGUF files on disk switches each saved pick
/// of the ONNX model to the GGUF one and becomes `moved`, in one transaction. It loads nothing and asks macOS nothing.
pub fn at_launch(conn: &Connection, models_dir: &Path, pairs: &[Pair]) {
    for p in pairs {
        if let Err(e) = switch(conn, models_dir, p) {
            eprintln!("{e}"); // nothing changed; the next launch tries again
        }
    }
}

fn switch(conn: &Connection, models_dir: &Path, p: &Pair) -> Result<(), String> {
    if state(conn, p)? != State::Ready {
        return Ok(());
    }
    if !models::find(p.to).is_some_and(|m| models::is_installed(&m, models_dir)) {
        return write(conn, p, "started"); // the files went: download them again
    }
    let fail = |e: rusqlite::Error| format!("Couldn't switch to the new {}: {e}", p.name);
    let tx = conn.unchecked_transaction().map_err(fail)?;
    tx.execute("UPDATE active_model SET model_id = ?1 WHERE model_id = ?2", [p.to, p.from]).map_err(fail)?;
    write(&tx, p, "moved")?;
    tx.commit().map_err(fail)
}

/// The background step, once per launch: for each pair whose ONNX model is in use for voice typing or meeting notes,
/// writes `started`, then asks `download` for the GGUF model. Takes `db` itself so the lock is let go before
/// `download`, which is `model_download` and takes it too.
pub fn in_background(db: &Mutex<Connection>, models_dir: &Path, macos: u32, sys: &models::System, pairs: &[Pair], download: &dyn Fn(&str) -> Result<(), String>) {
    let wanted: Vec<&str> = {
        let conn = db.lock().unwrap();
        let actives = || models::list(&conn, models_dir, macos, sys).map(|t| t.into_iter().filter(|t| t.id != "diar").map(|t| t.active).collect::<Vec<_>>());
        let before = match actives() {
            Ok(a) => a,
            Err(e) => return eprintln!("{e}"),
        };
        pairs
            .iter()
            .filter(|p| before.contains(&Some(p.from.to_string())) && matches!(state(&conn, p), Ok(State::None | State::Started)))
            // No download without the state: GGUF files that land with none would switch a task with no pick now.
            .filter(|p| start(&conn, p, &|| actives(), &before).inspect_err(|e| eprintln!("{e}")).unwrap_or(false))
            .map(|p| p.to)
            .collect()
    };
    for id in wanted {
        if let Err(e) = download(id) {
            eprintln!("The background download of {id} didn't start: {e}"); // the next launch asks again
        }
    }
}

/// Writes `started`, unless the hold it begins would change a model in use now: the GGUF files are already on disk and
/// a task with no pick is on them, while another task's pick is the ONNX model. Then it rolls back and returns false.
fn start(conn: &Connection, p: &Pair, actives: &dyn Fn() -> Result<Vec<Option<String>>, String>, before: &[Option<String>]) -> Result<bool, String> {
    let fail = |e: rusqlite::Error| format!("Couldn't save the move of {}: {e}", p.name);
    let tx = conn.unchecked_transaction().map_err(fail)?;
    write(&tx, p, "started")?;
    if actives()? != before {
        return Ok(false); // dropping `tx` rolls the write back
    }
    tx.commit().map_err(fail)?;
    Ok(true)
}

/// Called after a download installed model `id`: when it is the GGUF model of a pair that is `started`, loads it once
/// with `check` and writes `ready` if it loaded. A failed check is logged; the next launch checks again. No lock is
/// held while the model loads.
pub fn downloaded(db: &Mutex<Connection>, pairs: &[Pair], id: &str, check: &dyn Fn(&models::Model) -> Result<(), String>) {
    let (Some(p), Some(m)) = (pairs.iter().find(|p| p.to == id), models::find(id)) else { return };
    let started = state(&db.lock().unwrap(), p);
    match started {
        Ok(State::Started) => {}
        Ok(_) => return,
        Err(e) => return eprintln!("{e}"),
    }
    if let Err(e) = check(&m) {
        return eprintln!("The new {} didn't load: {e}", p.name);
    }
    if let Err(e) = write(&db.lock().unwrap(), p, "ready") {
        eprintln!("{e}");
    }
}

/// What Settings offers for a pair once it has moved and the ONNX files are still on disk.
#[derive(Serialize, Debug, PartialEq)]
pub struct Offer {
    pub from: &'static str,
    pub to: &'static str,
    pub name: &'static str,
    /// The line still shows: neither Delete nor Keep was pressed.
    pub open: bool,
    /// The bytes Delete frees: the ONNX model, and ONNX Runtime's file when nothing else needs it.
    pub frees: u64,
}

/// `all`: the catalog's and custom models; `downloading`: the ids downloading now. ONNX Runtime counts as `remove` counts it.
pub fn offers(conn: &Connection, models_dir: &Path, pairs: &[Pair], all: &[models::Model], downloading: &[String]) -> Result<Vec<Offer>, String> {
    let rt = models::runtime();
    let mut out = Vec::new();
    for p in pairs {
        let s = state(conn, p)?;
        let Some(m) = models::find(p.from).filter(|m| models::is_installed(m, models_dir)) else { continue };
        if !matches!(s, State::Moved | State::Closed) {
            continue;
        }
        let rt_goes = m.runtime && models::is_installed(&rt, models_dir) && !download::runtime_needed(&m, models_dir, all, downloading);
        let frees = m.size + if rt_goes { rt.files.iter().map(|f| f.size).sum() } else { 0 };
        out.push(Offer { from: p.from, to: p.to, name: p.name, open: s == State::Moved, frees });
    }
    Ok(out)
}

/// Delete or Keep was pressed for `from` (Keep, or a Delete of the ONNX model that succeeded): the line closes for good.
pub fn close(conn: &Connection, pairs: &[Pair], from: &str) -> Result<(), String> {
    match pair(pairs, from) {
        Some(p) if state(conn, p)? == State::Moved => write(conn, p, "closed"),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{list, select, System};
    use std::cell::Cell;
    use std::io::{Seek, Write};
    use std::path::PathBuf;

    const V3: &str = "parakeet-tdt-v3";
    const GGUF: &str = "parakeet-tdt-v3-gguf";
    const WHISPER: &str = "whisper-small";

    struct Setup {
        _tmp: tempfile::TempDir,
        db: Mutex<Connection>,
        models: PathBuf,
    }

    fn setup() -> Setup {
        let tmp = tempfile::tempdir().unwrap();
        let conn = storage::open(tmp.path()).unwrap();
        let models = tmp.path().join("models");
        Setup { _tmp: tmp, db: Mutex::new(conn), models }
    }

    fn english() -> System {
        System { language: Some("English (India)".into()), installed: true }
    }

    /// The files of catalog model `id` (or ONNX Runtime) in `models/<id>/`, sparse at their catalog sizes, each with
    /// its path written at its head and tail, so a file that was deleted and made again doesn't compare equal.
    fn put(models: &Path, id: &str) {
        let m = models::find(id).unwrap_or_else(models::runtime);
        assert_eq!(m.id, id);
        for f in m.files {
            let at = models.join(&m.id).join(&f.path);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            let mut file = std::fs::File::create(&at).unwrap();
            file.set_len(f.size).unwrap();
            file.write_all(f.path.as_bytes()).unwrap();
            file.seek(std::io::SeekFrom::Start(f.size - f.path.len() as u64)).unwrap();
            file.write_all(f.path.as_bytes()).unwrap();
        }
    }

    /// ONNX Parakeet v3 and ONNX Runtime, as a user of an older Myna has them.
    fn onnx_v3(models: &Path) {
        put(models, V3);
        put(models, "onnxruntime");
    }

    /// Each file of ONNX v3 and ONNX Runtime: path, size, modified time, head and tail.
    fn fingerprint(models: &Path) -> Vec<String> {
        let mut out = Vec::new();
        for m in [models::find(V3).unwrap(), models::runtime()] {
            for f in &m.files {
                let at = models.join(&m.id).join(&f.path);
                let bytes = |from: u64| {
                    let mut file = std::fs::File::open(&at).unwrap();
                    file.seek(std::io::SeekFrom::Start(from)).unwrap();
                    let mut b = vec![0; 64];
                    std::io::Read::read(&mut file, &mut b).unwrap();
                    b
                };
                let md = std::fs::metadata(&at).unwrap();
                out.push(format!("{} {} {:?} {:?} {:?}", at.display(), md.len(), md.modified().unwrap(), bytes(0), bytes(md.len() - 64)));
            }
        }
        out
    }

    fn set(db: &Mutex<Connection>, p: &Pair, v: Option<&str>) {
        let conn = db.lock().unwrap();
        match v {
            Some(v) => storage::write_text(&conn, &key(p), v).unwrap(),
            None => drop(conn.execute("DELETE FROM setting WHERE key = ?1", [key(p)]).unwrap()),
        }
    }

    fn get(db: &Mutex<Connection>, p: &Pair) -> Option<String> {
        storage::read_text(&db.lock().unwrap(), &key(p)).unwrap()
    }

    fn v3() -> &'static Pair {
        &PAIRS[0]
    }

    /// Voice typing's and meeting notes' models in use.
    fn in_use(s: &Setup) -> [Option<String>; 2] {
        let t = list(&s.db.lock().unwrap(), &s.models, 26, &english()).unwrap();
        [t[0].active.clone(), t[2].active.clone()]
    }

    fn pick(s: &Setup, task: &str, id: &str) {
        select(&s.db.lock().unwrap(), task, id, 26, &english()).unwrap();
    }

    fn picks(s: &Setup) -> Vec<(String, String)> {
        let conn = s.db.lock().unwrap();
        let mut st = conn.prepare("SELECT task, model_id FROM active_model ORDER BY task").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
    }

    fn launch(s: &Setup, pairs: &[Pair]) {
        at_launch(&s.db.lock().unwrap(), &s.models, pairs);
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Ends {
        Installed,
        Failed,
        Canceled,
        /// Myna quit during the download: the hook never runs, and the next launch sweeps the temp folder.
        Quit,
    }

    /// What `model_download` does, with no network: `download::install` fetches only what isn't on disk (here by
    /// putting the files, or failing, or canceling), then the check hook runs after an install. Counts the asks and
    /// the fetches of `pairs`' GGUF models.
    fn background(s: &Setup, pairs: &[Pair], ends: Ends, check_ok: bool, asked: &Cell<u32>, fetched: &Cell<u32>) {
        let download = |id: &str| -> Result<(), String> {
            asked.set(asked.get() + 1);
            if ends == Ends::Quit {
                return Ok(());
            }
            let m = models::find(id).unwrap();
            let fetch = |x: &models::Model, _: &mut dyn FnMut(u64)| {
                fetched.set(fetched.get() + 1);
                match ends {
                    Ends::Installed => {
                        put(&s.models, &x.id);
                        Ok(true)
                    }
                    Ends::Failed => Err("The download was interrupted".to_string()),
                    Ends::Canceled | Ends::Quit => Ok(false),
                }
            };
            if let Ok(true) = download::install(&m, &s.models, &fetch, |_| {}) {
                downloaded(&s.db, pairs, id, &|_| if check_ok { Ok(()) } else { Err("bad magic".into()) });
            }
            Ok(())
        };
        in_background(&s.db, &s.models, 26, &english(), pairs, &download);
    }

    fn check(s: &Setup, pairs: &[Pair], id: &str, ok: bool) -> u32 {
        let ran = Cell::new(0);
        downloaded(&s.db, pairs, id, &|_| {
            ran.set(ran.get() + 1);
            if ok { Ok(()) } else { Err("bad magic".into()) }
        });
        ran.get()
    }

    fn offer(s: &Setup, downloading: &[&str]) -> Vec<Offer> {
        let conn = s.db.lock().unwrap();
        let all = models::everything(&conn).unwrap();
        offers(&conn, &s.models, PAIRS, &all, &downloading.iter().map(|d| d.to_string()).collect::<Vec<_>>()).unwrap()
    }

    // AC1
    #[test]
    fn a_user_on_onnx_v3_gets_the_gguf_download_asked_for_once_in_the_background() {
        for shape in ["stt pick", "meeting pick only", "no pick"] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, WHISPER);
            match shape {
                "stt pick" => pick(&s, "stt", V3),
                "meeting pick only" => {
                    pick(&s, "stt", WHISPER);
                    pick(&s, "meeting_stt", V3);
                }
                _ => {}
            }
            let (asked, fetched) = (Cell::new(0), Cell::new(0));
            background(&s, PAIRS, Ends::Failed, true, &asked, &fetched);
            assert_eq!(get(&s.db, v3()).as_deref(), Some("started"), "{shape}");
            assert_eq!(asked.get(), 1, "{shape}");
        }
    }

    // AC2
    #[test]
    fn the_background_step_does_nothing_when_onnx_v3_isnt_in_use_or_the_move_isnt_its_to_start() {
        let cases: [(&str, Option<&str>); 5] =
            [("not on disk", None), ("other models", None), ("moved", Some("moved")), ("closed", Some("closed")), ("unknown", Some("from-a-newer-myna"))];
        for (case, st) in cases {
            let s = setup();
            if case != "not on disk" {
                onnx_v3(&s.models);
            }
            put(&s.models, WHISPER);
            if case == "other models" {
                pick(&s, "stt", WHISPER);
                pick(&s, "meeting_stt", WHISPER);
            }
            set(&s.db, v3(), st);
            let (asked, fetched) = (Cell::new(0), Cell::new(0));
            background(&s, PAIRS, Ends::Installed, true, &asked, &fetched);
            assert_eq!(asked.get(), 0, "{case}");
            assert_eq!(get(&s.db, v3()).as_deref(), st, "{case}");
        }
    }

    // AC2: a failed write of `started` asks for no download.
    #[test]
    fn when_started_cant_be_written_no_download_is_asked_for() {
        let s = setup();
        onnx_v3(&s.models);
        s.db.lock().unwrap().execute_batch("CREATE TRIGGER no_move BEFORE INSERT ON setting BEGIN SELECT RAISE(FAIL, 'disk full'); END").unwrap();
        let (asked, fetched) = (Cell::new(0), Cell::new(0));
        background(&s, PAIRS, Ends::Installed, true, &asked, &fetched);
        assert_eq!(asked.get(), 0);
        assert_eq!(get(&s.db, v3()), None);
    }

    // AC3
    #[test]
    fn a_failed_canceled_or_cut_download_leaves_the_user_on_onnx_and_asks_again_at_each_launch() {
        for ends in [Ends::Failed, Ends::Canceled, Ends::Quit] {
            let s = setup();
            onnx_v3(&s.models);
            let asked = Cell::new(0);
            for _ in 0..5 {
                launch(&s, PAIRS);
                background(&s, PAIRS, ends, true, &asked, &Cell::new(0));
                assert_eq!(get(&s.db, v3()).as_deref(), Some("started"), "{ends:?}");
                assert_eq!(in_use(&s), [Some(V3.into()), Some(V3.into())], "{ends:?}");
            }
            assert_eq!(asked.get(), 5, "{ends:?}");
            let asked = Cell::new(0);
            background(&s, PAIRS, Ends::Failed, true, &asked, &Cell::new(0));
            assert_eq!(asked.get(), 1, "{ends:?}: asked again");
        }
    }

    // AC4
    #[test]
    fn an_installed_download_is_checked_once_and_a_failed_check_runs_again_next_launch_without_a_new_download() {
        let s = setup();
        onnx_v3(&s.models);
        let (asked, fetched) = (Cell::new(0), Cell::new(0));
        background(&s, PAIRS, Ends::Installed, false, &asked, &fetched);
        assert_eq!((asked.get(), fetched.get()), (1, 1));
        assert_eq!(get(&s.db, v3()).as_deref(), Some("started"), "a failed check");
        assert!(models::is_installed(&models::find(GGUF).unwrap(), &s.models), "the GGUF files stay");
        launch(&s, PAIRS);
        background(&s, PAIRS, Ends::Installed, true, &asked, &fetched);
        assert_eq!((asked.get(), fetched.get()), (2, 1), "checked again, no new fetch");
        assert_eq!(get(&s.db, v3()).as_deref(), Some("ready"));
        // The check itself runs once per install.
        set(&s.db, v3(), Some("started"));
        assert_eq!(check(&s, PAIRS, GGUF, true), 1);
        assert_eq!(get(&s.db, v3()).as_deref(), Some("ready"));
    }

    // Must never happen 2: the user downloaded GGUF v3 already, and voice typing (no pick) is on it.
    #[test]
    fn the_move_doesnt_start_when_its_hold_would_change_a_model_in_use_now() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        pick(&s, "meeting_stt", V3);
        let asked = Cell::new(0);
        background(&s, PAIRS, Ends::Installed, true, &asked, &Cell::new(0));
        assert_eq!((asked.get(), get(&s.db, v3())), (0, None));
        assert_eq!(in_use(&s), [Some(GGUF.into()), Some(V3.into())]);
    }

    // AC5
    #[test]
    fn only_a_gguf_download_of_a_started_pair_is_checked() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        assert_eq!(check(&s, PAIRS, GGUF, true), 0, "no state: the user's own download");
        assert_eq!(get(&s.db, v3()), None);
        set(&s.db, v3(), Some("started"));
        assert_eq!(check(&s, PAIRS, WHISPER, true), 0, "another model");
        assert_eq!(check(&s, PAIRS, V3, true), 0, "the ONNX model");
        assert_eq!(get(&s.db, v3()).as_deref(), Some("started"));
        assert_eq!(check(&s, PAIRS, GGUF, true), 1, "the Download button of the GGUF row while started");
        assert_eq!(get(&s.db, v3()).as_deref(), Some("ready"));
    }

    // AC6
    #[test]
    fn with_no_pick_onnx_v3_stays_in_use_while_the_move_is_held_even_with_the_gguf_files_on_disk() {
        for st in [Some("started"), Some("ready"), None] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, GGUF);
            set(&s.db, v3(), st);
            let want = if st.is_some() { V3 } else { GGUF };
            assert_eq!(in_use(&s), [Some(want.into()), Some(want.into())], "{st:?}");
        }
    }

    // AC7
    #[test]
    fn a_saved_pick_of_onnx_v3_stays_until_the_launch_step() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        pick(&s, "stt", V3);
        set(&s.db, v3(), Some("ready"));
        background(&s, PAIRS, Ends::Installed, true, &Cell::new(0), &Cell::new(0));
        check(&s, PAIRS, GGUF, true);
        assert_eq!(in_use(&s), [Some(V3.into()), Some(V3.into())]);
        assert_eq!(picks(&s), [("stt".to_string(), V3.to_string())]);
        launch(&s, PAIRS);
        assert_eq!(in_use(&s), [Some(GGUF.into()), Some(GGUF.into())]);
    }

    // AC9
    #[test]
    fn the_launch_step_switches_every_saved_pick_of_onnx_v3_and_a_user_with_none_to_gguf() {
        for shape in ["stt", "both", "none"] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, GGUF);
            if shape != "none" {
                pick(&s, "stt", V3);
            }
            if shape == "both" {
                pick(&s, "meeting_stt", V3);
            }
            set(&s.db, v3(), Some("ready"));
            launch(&s, PAIRS);
            assert_eq!(get(&s.db, v3()).as_deref(), Some("moved"), "{shape}");
            assert_eq!(in_use(&s), [Some(GGUF.into()), Some(GGUF.into())], "{shape}");
            let want: Vec<(String, String)> = match shape {
                "stt" => vec![("stt".into(), GGUF.into())],
                "both" => vec![("meeting_stt".into(), GGUF.into()), ("stt".into(), GGUF.into())],
                _ => vec![],
            };
            assert_eq!(picks(&s), want, "{shape}");
        }
    }

    // AC10
    #[test]
    fn the_launch_step_keeps_another_tasks_other_pick() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        put(&s.models, WHISPER);
        pick(&s, "stt", V3);
        pick(&s, "meeting_stt", WHISPER);
        set(&s.db, v3(), Some("ready"));
        launch(&s, PAIRS);
        assert_eq!(in_use(&s), [Some(GGUF.into()), Some(WHISPER.into())]);
    }

    // AC11
    #[test]
    fn the_launch_step_changes_no_pick_unless_ready_with_the_gguf_files() {
        for (st, gguf, after) in [
            (Some("started"), true, Some("started")),
            (Some("ready"), false, Some("started")),
            (None, true, None),
            (Some("from-a-newer-myna"), true, Some("from-a-newer-myna")),
        ] {
            let s = setup();
            onnx_v3(&s.models);
            if gguf {
                put(&s.models, GGUF);
            }
            pick(&s, "stt", V3);
            set(&s.db, v3(), st);
            launch(&s, PAIRS);
            assert_eq!(picks(&s), [("stt".to_string(), V3.to_string())], "{st:?}");
            assert_eq!(get(&s.db, v3()).as_deref(), after, "{st:?}");
        }
    }

    // AC12
    #[test]
    fn a_pick_of_onnx_v3_after_the_move_stays() {
        for st in ["moved", "closed"] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, GGUF);
            set(&s.db, v3(), Some(st));
            pick(&s, "stt", V3);
            let asked = Cell::new(0);
            launch(&s, PAIRS);
            background(&s, PAIRS, Ends::Installed, true, &asked, &Cell::new(0));
            launch(&s, PAIRS);
            assert_eq!(picks(&s), [("stt".to_string(), V3.to_string())], "{st}");
            assert_eq!((asked.get(), get(&s.db, v3()).as_deref()), (0, Some(st)), "{st}");
        }
    }

    // AC14: the fault matrix.
    #[test]
    fn no_event_in_any_state_touches_the_onnx_files_or_changes_a_model_in_use_except_the_switch() {
        #[derive(Clone, Copy, Debug)]
        enum Event {
            Launch,
            Background(Ends),
            Check(bool),
            Keep,
        }
        let events = [Event::Launch, Event::Background(Ends::Installed), Event::Background(Ends::Failed), Event::Background(Ends::Canceled), Event::Background(Ends::Quit), Event::Check(true), Event::Check(false), Event::Keep];
        for st in [None, Some("started"), Some("ready"), Some("moved"), Some("closed"), Some("from-a-newer-myna")] {
            for shape in ["stt", "meeting", "both", "none"] {
                for gguf in [false, true] {
                    for ev in events {
                        let s = setup();
                        onnx_v3(&s.models);
                        if gguf {
                            put(&s.models, GGUF);
                        }
                        if matches!(shape, "stt" | "both") {
                            pick(&s, "stt", V3);
                        }
                        if matches!(shape, "meeting" | "both") {
                            pick(&s, "meeting_stt", V3);
                        }
                        set(&s.db, v3(), st);
                        let (files, before) = (fingerprint(&s.models), in_use(&s));
                        match ev {
                            Event::Launch => launch(&s, PAIRS),
                            Event::Background(ends) => background(&s, PAIRS, ends, true, &Cell::new(0), &Cell::new(0)),
                            Event::Check(ok) => drop(check(&s, PAIRS, GGUF, ok)),
                            Event::Keep => close(&s.db.lock().unwrap(), PAIRS, V3).unwrap(),
                        }
                        let at = format!("{st:?} {shape} gguf {gguf} {ev:?}");
                        assert_eq!(fingerprint(&s.models), files, "{at}");
                        assert!(models::is_installed(&models::find(V3).unwrap(), &s.models) && models::is_installed(&models::runtime(), &s.models), "{at}");
                        let switch = matches!(ev, Event::Launch) && st == Some("ready") && gguf;
                        let want = if switch { before.clone().map(|a| a.map(|a| if a == V3 { GGUF.into() } else { a })) } else { before.clone() };
                        assert_eq!(in_use(&s), want, "{at}");
                    }
                }
            }
        }
    }

    // AC15
    #[test]
    fn after_the_move_the_offer_frees_onnx_v3_and_onnx_runtime() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        set(&s.db, v3(), Some("moved"));
        assert_eq!(offer(&s, &[]), [Offer { from: V3, to: GGUF, name: "Parakeet v3", open: true, frees: 709_825_110 }]);
    }

    // AC16
    #[test]
    fn the_offer_counts_onnx_v3_only_when_another_model_needs_onnx_runtime() {
        for case in ["sortformer", "custom", "downloading"] {
            let s = setup();
            onnx_v3(&s.models);
            set(&s.db, v3(), Some("moved"));
            let mut downloading = vec![];
            match case {
                "sortformer" => put(&s.models, "sortformer"),
                "custom" => {
                    let mine = s._tmp.path().join("diar.onnx");
                    std::fs::write(&mine, b"weights").unwrap();
                    let db = &s.db;
                    models::add(db, &s.models, "sortformer", mine.to_str().unwrap(), &|_| panic!("no network"), &|_| Ok(())).unwrap();
                }
                _ => downloading.push("sortformer"),
            }
            assert_eq!(offer(&s, &downloading).iter().map(|o| o.frees).collect::<Vec<_>>(), [670_479_942], "{case}");
        }
    }

    // AC17
    #[test]
    fn there_is_no_offer_before_the_move_after_a_choice_or_without_the_onnx_files() {
        for (st, on_disk) in [(None, true), (Some("started"), true), (Some("ready"), true), (Some("moved"), false), (Some("from-a-newer-myna"), true)] {
            let s = setup();
            if on_disk {
                onnx_v3(&s.models);
            }
            set(&s.db, v3(), st);
            assert_eq!(offer(&s, &[]), [], "{st:?}");
        }
        // Closed: the row is still marked, the line is not open.
        let s = setup();
        onnx_v3(&s.models);
        set(&s.db, v3(), Some("closed"));
        assert!(offer(&s, &[]).iter().all(|o| !o.open));
    }

    // AC19, AC28
    #[test]
    fn keep_closes_the_line_for_good_and_every_onnx_file_stays() {
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, GGUF);
        pick(&s, "stt", V3);
        set(&s.db, v3(), Some("ready"));
        launch(&s, PAIRS);
        let files = fingerprint(&s.models);
        close(&s.db.lock().unwrap(), PAIRS, V3).unwrap();
        assert_eq!(get(&s.db, v3()).as_deref(), Some("closed"));
        launch(&s, PAIRS);
        background(&s, PAIRS, Ends::Installed, true, &Cell::new(0), &Cell::new(0));
        assert_eq!(offer(&s, &[]).iter().map(|o| o.open).collect::<Vec<_>>(), [false]);
        assert_eq!(fingerprint(&s.models), files);
        assert!(models::is_installed(&models::find(V3).unwrap(), &s.models) && models::is_installed(&models::runtime(), &s.models), "as an older Myna sees it");
    }

    // AC20
    #[test]
    fn delete_removes_onnx_v3_forgets_its_picks_and_closes_the_line() {
        for sortformer in [false, true] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, GGUF);
            if sortformer {
                put(&s.models, "sortformer");
            }
            set(&s.db, v3(), Some("moved"));
            pick(&s, "meeting_stt", V3); // picked again after the move
            let all = models::everything(&s.db.lock().unwrap()).unwrap();
            crate::delete_model(&s.db, &s.models, &models::find(V3).unwrap(), &all, &[]).unwrap();
            assert!(!s.models.join(V3).exists());
            assert_eq!(picks(&s), []);
            assert_eq!(get(&s.db, v3()).as_deref(), Some("closed"));
            assert_eq!(s.models.join("onnxruntime").exists(), sortformer, "ONNX Runtime stays only for Sortformer");
        }
    }

    // AC21
    #[test]
    fn a_failed_delete_leaves_the_move_moved_and_the_line_open() {
        use std::os::unix::fs::PermissionsExt;
        let s = setup();
        onnx_v3(&s.models);
        set(&s.db, v3(), Some("moved"));
        pick(&s, "stt", V3);
        let all = models::everything(&s.db.lock().unwrap()).unwrap();
        let mode = |m| std::fs::set_permissions(s.models.join(V3), std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o555); // its files can't be removed
        let err = crate::delete_model(&s.db, &s.models, &models::find(V3).unwrap(), &all, &[]);
        mode(0o755);
        assert!(err.unwrap_err().starts_with("Couldn't remove"));
        assert_eq!(get(&s.db, v3()).as_deref(), Some("moved"));
        assert_eq!(offer(&s, &[]).iter().map(|o| o.open).collect::<Vec<_>>(), [true]);
        assert_eq!(picks(&s), [("stt".to_string(), V3.to_string())]);
    }

    // AC24
    #[test]
    fn a_second_pair_moves_the_same_way_under_its_own_key() {
        const OTHER: &[Pair] = &[Pair { from: "whisper-small", to: "whisper-medium", name: "Whisper" }];
        let s = setup();
        onnx_v3(&s.models);
        put(&s.models, WHISPER);
        pick(&s, "stt", WHISPER);
        pick(&s, "meeting_stt", V3);
        set(&s.db, v3(), Some("moved"));
        let (asked, fetched) = (Cell::new(0), Cell::new(0));
        background(&s, OTHER, Ends::Installed, true, &asked, &fetched);
        assert_eq!((asked.get(), get(&s.db, &OTHER[0]).as_deref()), (1, Some("ready")));
        launch(&s, OTHER);
        assert_eq!(get(&s.db, &OTHER[0]).as_deref(), Some("moved"));
        assert_eq!(in_use(&s), [Some("whisper-medium".into()), Some(V3.into())]);
        let conn = s.db.lock().unwrap();
        let all = models::everything(&conn).unwrap();
        assert_eq!(offers(&conn, &s.models, OTHER, &all, &[]).unwrap(), [Offer { from: WHISPER, to: "whisper-medium", name: "Whisper", open: true, frees: models::find(WHISPER).unwrap().size }]);
        close(&conn, OTHER, WHISPER).unwrap();
        drop(conn);
        assert_eq!((get(&s.db, &OTHER[0]).as_deref(), get(&s.db, v3()).as_deref()), (Some("closed"), Some("moved")), "the v3 pair's state is its own");
    }

    // AC27
    #[test]
    fn a_missing_or_unknown_state_is_not_held_gives_no_offer_and_reads_without_error() {
        for st in [None, Some("from-a-newer-myna")] {
            let s = setup();
            onnx_v3(&s.models);
            put(&s.models, GGUF);
            set(&s.db, v3(), st);
            assert_eq!(held(&s.db.lock().unwrap(), V3), Ok(false));
            assert_eq!(offer(&s, &[]), []);
            assert_eq!(in_use(&s), [Some(GGUF.into()), Some(GGUF.into())], "as #490 has it");
            close(&s.db.lock().unwrap(), PAIRS, V3).unwrap();
            assert_eq!(get(&s.db, v3()).as_deref(), st, "never written over");
        }
    }

    // AC26: the key an older Myna never reads.
    #[test]
    fn the_state_is_one_setting_row_per_pair() {
        assert_eq!(key(v3()), "model_move_parakeet-tdt-v3");
        assert_eq!(PAIRS.iter().map(|p| (p.from, p.to)).collect::<Vec<_>>(), [(V3, GGUF)], "AC25: one pair");
    }
}
