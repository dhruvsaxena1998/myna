pub mod ability;
mod addon;
mod agent;
mod agent_read;
mod ai;
mod ai_log;
mod apple;
mod boost;
mod calls;
mod cli_link;
mod chat;
mod chunks;
mod cleanup;
mod dictation;
mod download;
mod echo;
mod feedback;
mod folder;
mod fnkey;
mod hotkey;
mod folders;
mod follow_up;
mod look;
mod markdown;
mod meeting;
mod meeting_session;
pub mod mcp;
mod models;
mod notify;
mod permissions;
mod pill;
mod rules;
mod runtime;
mod session;
mod shortcuts;
mod skill;
mod speakers;
mod storage;
mod stt;
mod summary;
mod title;
mod trace;
mod transcript;
mod update;
mod vad;
mod voice;
mod voz;
mod who;
mod window_video;

use rusqlite::Connection;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItem, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{ActivationPolicy, AppHandle, Emitter, Listener, Manager, WindowEvent, Wry};
use meeting_session::MeetingSession;
use session::Session;
use shortcuts::{Do, Shortcuts};

/// Result of creating the data folder and database: the folder path, or the error to show.
struct Storage(Result<String, String>);

/// Managed only when the database opened.
struct Data {
    db: Arc<Mutex<Connection>>,
    /// The data folder, where the database and the AI log live.
    dir: PathBuf,
    models_dir: PathBuf,
    macos: u32,
    /// Model id -> cancel flag, for each download in progress.
    downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
    /// API keys for AI providers: the Keychain.
    keys: Arc<dyn ai::Keys>,
}

/// "Start voice typing" in the menubar menu, which shows the shortcut.
struct VoiceItem(MenuItem<Wry>);

/// "Start meeting notes" (or "Stop recording") in the menubar menu, and the note under it.
struct MeetItem {
    item: MenuItem<Wry>,
    note: MenuItem<Wry>,
    /// "Pause recording" / "Resume recording", in the menu only while recording (menus can't hide an item).
    pause: MenuItem<Wry>,
    menu: tauri::menu::Menu<Wry>,
}

/// "Copy last dictation" in the menubar menu (paste-last 01): greyed out while there's no dictation text to copy.
struct LastItem(MenuItem<Wry>);

/// The newest dictation's text as it was pasted; none when there is none, or Keep history cleared it.
fn last_dictation(db: &rusqlite::Connection) -> Option<String> {
    // shortcut: reads the whole history for its first row, like the History page; ask for one row if it grows large.
    trace::list(db).ok()?.into_iter().find_map(|r| r.text.filter(|t| !t.trim().is_empty()))
}

/// Brings the item in step: after a dictation, and after history is deleted, cleared or shortened.
pub(crate) fn sync_last_item(app: &AppHandle) {
    let (Some(i), Some(d)) = (app.try_state::<LastItem>(), app.try_state::<Data>()) else { return };
    // Read first: the menu call waits on the main thread, which mustn't wait on this lock.
    let any = last_dictation(&d.db.lock().unwrap()).is_some();
    let _ = i.0.set_enabled(any);
}

/// The last meetings under "Recent" in the menubar menu. Tauri menus can't hide an item, so they go in and out.
struct Recent {
    menu: Menu<Wry>,
    shown: Mutex<Vec<tauri::menu::MenuItemKind<Wry>>>,
}

/// "Start voice typing with cleanup": in the menu only while a Fast model is set (`sync_clean_item`).
struct CleanItem {
    item: MenuItem<Wry>,
    menu: Menu<Wry>,
}

#[tauri::command]
fn storage_status(storage: tauri::State<Storage>) -> Result<String, String> {
    storage.0.clone()
}

/// Asking macOS about Apple Speech waits on it briefly, so these run off the main thread.
#[tauri::command]
async fn models_list(d: tauri::State<'_, Data>) -> Result<Vec<models::Task>, String> {
    models::list(&d.db.lock().unwrap(), &d.models_dir, d.macos, &apple::status())
}

#[tauri::command]
async fn model_select(d: tauri::State<'_, Data>, s: tauri::State<'_, Arc<Session>>, task: String, id: String) -> Result<(), String> {
    models::select(&d.db.lock().unwrap(), &task, &id, d.macos, &apple::status())?;
    if task == "stt" {
        s.preload(); // the new pick loads now, not on the next key press (#482)
    }
    Ok(())
}

/// What the Settings window hears about a model: `{ id, state: "progress" | "done" | "canceled" | "failed" | "loaded", ... }`.
/// "failed" also comes from a downloaded model that won't load; "loaded" clears that.
pub(crate) fn model_event(app: &AppHandle, id: &str, state: &str, extra: serde_json::Value) {
    let _ = app.emit("model-state", model_payload(id, state, extra));
}

/// `{ id, state }` with `extra`'s fields added; an `extra` that isn't an object adds nothing.
fn model_payload(id: &str, state: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut p = serde_json::json!({ "id": id, "state": state });
    if let (Some(p), Some(e)) = (p.as_object_mut(), extra.as_object()) {
        p.extend(e.clone());
    }
    p
}

fn find_model<'a>(all: &'a [models::Model], id: &str) -> Result<&'a models::Model, String> {
    all.iter().find(|m| m.id == id).ok_or_else(|| format!("Unknown model {id}"))
}

/// Why `m` can't be downloaded on this Mac, before anything else is asked.
fn downloadable(m: &models::Model, macos: u32, sys: &models::System) -> Result<(), String> {
    if m.files.is_empty() && !m.system && !m.sdk && m.path.is_empty() {
        return Err(format!("{} can't be downloaded yet.", m.name));
    }
    if let Some(n) = models::needs(m, macos, sys) {
        return Err(format!("{}: {n}.", m.name));
    }
    Ok(())
}

/// Two models that need ONNX Runtime would fetch it at the same time and trip over each other's temp folder.
fn runtime_clash(all: &[models::Model], m: &models::Model, downloads: &HashMap<String, Arc<AtomicBool>>) -> Option<String> {
    all.iter().find(|o| m.runtime && o.runtime && o.id != m.id && downloads.contains_key(&o.id)).map(|o| format!("{} is downloading. Wait for it to finish.", o.name))
}

#[tauri::command]
fn model_download(app: AppHandle, d: tauri::State<Data>, id: String) -> Result<(), String> {
    let all = models::everything(&d.db.lock().unwrap())?;
    let m = find_model(&all, &id)?.clone();
    downloadable(&m, d.macos, &apple::status())?;
    let cancel = Arc::new(AtomicBool::new(false));
    let mut downloads = d.downloads.lock().unwrap();
    if let Some(e) = runtime_clash(&all, &m, &downloads) {
        return Err(e);
    }
    if downloads.insert(id.clone(), cancel.clone()).is_some() {
        return Err(format!("{} is already downloading.", m.name));
    }
    drop(downloads);
    let dir = d.models_dir.clone();
    std::thread::spawn(move || {
        let mut last = u64::MAX;
        let mut progress = |pct: u64| {
            if pct != last && !cancel.load(Ordering::Relaxed) {
                last = pct;
                model_event(&app, &m.id, "progress", serde_json::json!({ "pct": pct }));
            }
        };
        // Apple's download can't be canceled; the row shows no Cancel for it.
        let result = if m.system {
            apple::download(|done| progress((done.clamp(0.0, 1.0) * 100.0) as u64)).map(|()| true)
        } else if m.sdk {
            // shortcut: the SDK's download can't be canceled, so the row shows no Cancel; add one if users ask.
            let pct = |done: f64| progress((done.clamp(0.0, 1.0) * 100.0) as u64);
            let dir = dir.join(&m.id);
            if m.id == "who" { who::download(&dir, pct) } else { voz::download(&dir, pct) }.map(|()| true)
        } else {
            let get = |x: &models::Model, p: &mut dyn FnMut(u64)| download::fetch(download::HF, x, &dir, &cancel, p);
            download::install(&m, &dir, &get, &mut progress)
        };
        // A model added under Advanced is checked by loading it once it has everything; one that won't load says why and can't be picked.
        let result = result.and_then(|done| match done && !m.engine.is_empty() {
            false => Ok(done),
            true => runtime::check(&m, &dir).map(|()| true).inspect(|_| drop(models::mark_checked(&app.state::<Data>().db.lock().unwrap(), &m.id))).inspect_err(|e| {
                let d = app.state::<Data>();
                let db = d.db.lock().unwrap();
                let _ = models::mark_broken(&db, &m.id, e);
                let busy: Vec<String> = d.downloads.lock().unwrap().keys().cloned().collect();
                let _ = download::remove(&m, &dir, &models::everything(&db).unwrap_or_default(), &busy); // never the user's own files
            }),
        });
        if cancel.load(Ordering::Relaxed) {
            return; // model_cancel already answered, and a retry may own the entry now
        }
        app.state::<Data>().downloads.lock().unwrap().remove(&m.id); // before the event, so Try again works at once
        match result {
            Ok(true) => {
                model_event(&app, &m.id, "done", serde_json::json!({}));
                app.state::<Arc<Session>>().downloaded(&m.id); // loads it if it's the dictation model (#482)
            }
            Ok(false) => model_event(&app, &m.id, "canceled", serde_json::json!({})),
            Err(error) => model_event(&app, &m.id, "failed", serde_json::json!({ "error": error })),
        }
    });
    Ok(())
}

#[tauri::command]
fn model_cancel(app: AppHandle, d: tauri::State<Data>, id: String) {
    // Answer at once: the download thread may sit in a slow network read for a while before it notices.
    if let Some(c) = d.downloads.lock().unwrap().remove(&id) {
        c.store(true, Ordering::Relaxed);
        model_event(&app, &id, "canceled", serde_json::json!({}));
    }
}

/// Returns `task`'s active model afterwards (the first task with the model when there's none): deleting the chosen one
/// falls back to the default, and for meeting notes to voice typing's pick.
#[tauri::command]
async fn model_delete(d: tauri::State<'_, Data>, s: tauri::State<'_, Arc<Session>>, id: String, task: Option<String>) -> Result<Option<String>, String> {
    let all = models::everything(&d.db.lock().unwrap())?;
    let m = deletable(&all, &id, &d.downloads.lock().unwrap())?;
    let downloading: Vec<String> = d.downloads.lock().unwrap().keys().cloned().collect();
    download::remove(m, &d.models_dir, &all, &downloading)?;
    let db = d.db.lock().unwrap();
    forget_model(&db, m)?;
    s.deleted(&m.id); // frees it if it was the loaded dictation model, and loads the one that takes over (#482)
    let tasks = models::list(&db, &d.models_dir, d.macos, &apple::status())?;
    Ok(active_after(tasks, &id, task.as_deref()))
}

fn deletable<'a>(all: &'a [models::Model], id: &str, downloads: &HashMap<String, Arc<AtomicBool>>) -> Result<&'a models::Model, String> {
    let m = find_model(all, id)?;
    if downloads.contains_key(id) {
        return Err(format!("{} is downloading. Cancel it first.", m.name));
    }
    Ok(m)
}

fn forget_model(db: &Connection, m: &models::Model) -> Result<(), String> {
    models::forget(db, &m.id)?;
    if !m.engine.is_empty() {
        models::remove_custom(db, &m.id)?; // off the list too; a file on this Mac stays where it is
    }
    Ok(())
}

/// `task`'s active model, or with no `task` the first task's that has model `id`.
fn active_after(tasks: Vec<models::Task>, id: &str, task: Option<&str>) -> Option<String> {
    let mine = |t: &models::Task| task.map_or_else(|| t.models.iter().any(|x| x.id == id), |task| t.id == task);
    tasks.into_iter().find(mine).and_then(|t| t.active)
}

/// Advanced: adds a model from a file or folder on this Mac or a Hugging Face repo (`models::add`).
/// It asks Hugging Face and loads models, so it runs off the main thread.
#[tauri::command]
async fn model_add(d: tauri::State<'_, Data>, engine: String, source: String) -> Result<models::Model, String> {
    let (db, dir) = (d.db.clone(), d.models_dir.clone());
    tauri::async_runtime::spawn_blocking(move || models::add(&db, &dir, &engine, &source, &download::get_text, &|m| runtime::check(m, &dir)))
        .await
        .map_err(|e| e.to_string())?
}

/// `MYNA_DEBUG=1` turns on debug aids in the UI (for now: the window size while resizing).
#[tauri::command]
fn debug_on() -> bool {
    switch_on(std::env::var("MYNA_DEBUG").ok().as_deref())
}

/// An environment switch: set, and neither empty nor "0".
fn switch_on(v: Option<&str>) -> bool {
    v.is_some_and(|v| !v.is_empty() && v != "0")
}

#[tauri::command]
fn ai_get(d: tauri::State<Data>) -> Result<ai::State, String> {
    ai::get(&d.db.lock().unwrap(), &*d.keys)
}

#[tauri::command]
fn ai_add(d: tauri::State<Data>, kind: String, name: String, url: String, key: String) -> Result<ai::Provider, String> {
    ai::add(&d.db.lock().unwrap(), &*d.keys, &kind, &name, &url, &key)
}

#[tauri::command]
fn ai_remove(app: AppHandle, d: tauri::State<Data>, id: i64) -> Result<Vec<String>, String> {
    let slots = ai::remove(&mut d.db.lock().unwrap(), &*d.keys, id)?;
    sync_clean_item(&app);
    Ok(slots)
}

#[tauri::command]
fn ai_order(d: tauri::State<Data>, ids: Vec<i64>) -> Result<(), String> {
    ai::order(&mut d.db.lock().unwrap(), &ids)
}

#[tauri::command]
fn ai_set(app: AppHandle, d: tauri::State<Data>, slot: String, provider: i64, model: String) -> Result<(), String> {
    ai::set(&d.db.lock().unwrap(), &slot, provider, &model)?;
    sync_clean_item(&app);
    Ok(())
}

// The two below call out over the network, so they run off the main thread and never hold the database lock while waiting.
#[tauri::command]
async fn ai_models(d: tauri::State<'_, Data>, id: i64, fresh: bool) -> Result<Vec<ai::Model>, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || ai::models(&db, &*keys, id, fresh))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ai_test(d: tauri::State<'_, Data>, id: i64) -> Result<ai::Check, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let p = ai::provider(&db.lock().unwrap(), &*keys, id, "Test")?;
        ai::test(&db, id, &*p)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ai_decide_models(d: tauri::State<'_, Data>, id: i64) -> Result<Vec<ai::Model>, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || ai::decision_models(&db, &*keys, id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn ai_decide_set(d: tauri::State<Data>, value: String) -> Result<(), String> {
    ai::decide_set(&d.db.lock().unwrap(), &value)
}

#[tauri::command]
async fn ai_decide(d: tauri::State<'_, Data>, question: String, options: Vec<String>, instructions: String) -> Result<ai::Decision, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || ai::decide(&db, &*keys, &question, &options, &instructions))
        .await
        .map_err(|e| e.to_string())?
}

/// Meeting speech-to-text (#45), the setting for new meetings.
#[tauri::command]
fn meeting_stt_get(d: tauri::State<Data>) -> Result<stt::Pick, String> {
    stt::saved(&d.db.lock().unwrap())
}

/// The saved Endpoint the pill offers after each meeting (#478), or none.
#[tauri::command]
fn meeting_stt_offered(d: tauri::State<Data>) -> Result<Option<stt::Pick>, String> {
    stt::offered(&d.db.lock().unwrap())
}

#[tauri::command]
fn meeting_stt_local(d: tauri::State<Data>) -> Result<(), String> {
    stt::use_local(&d.db.lock().unwrap())
}

/// The saved Endpoint becomes the setting for new meetings, with no new Test.
#[tauri::command]
fn meeting_stt_endpoint(d: tauri::State<Data>) -> Result<(), String> {
    stt::use_endpoint(&d.db.lock().unwrap())
}

/// Remove on the Endpoint row: new meetings use the Local model and the pill asks nothing.
#[tauri::command]
fn meeting_stt_remove(d: tauri::State<Data>) -> Result<(), String> {
    stt::forget(&d.db.lock().unwrap())
}

/// The "couldn't be saved" note of each write-up running with an unsaved pick, by meeting: read when the main window
/// loads, so a note said before it listened still shows (#478).
#[tauri::command]
fn meeting_stt_unsaved(s: tauri::State<Arc<MeetingSession>>) -> std::collections::HashMap<i64, String> {
    s.unsaved_notes()
}

/// A click on the pill's question after a stop: Local, or the saved Endpoint it named.
#[tauri::command]
fn meeting_stt_choose(s: tauri::State<Arc<MeetingSession>>, id: i64, endpoint: bool) -> Result<(), String> {
    s.choose(id, endpoint)
}

/// Skip on the pill's question after a stop: the meeting is kept, not written up.
#[tauri::command]
fn meeting_stt_skip(s: tauri::State<Arc<MeetingSession>>, id: i64) -> Result<(), String> {
    s.skip(id)
}

#[tauri::command]
async fn meeting_stt_models(d: tauri::State<'_, Data>, id: i64) -> Result<Vec<ai::Model>, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || ai::stt_models(&db, &*keys, id)).await.map_err(|e| e.to_string())?
}

/// Sends the bundled clip; the model is saved only if it passes, for the pill, and for new meetings when `as_default`.
#[tauri::command]
async fn meeting_stt_test(d: tauri::State<'_, Data>, provider: i64, model: String, as_default: bool) -> Result<ai::SttCheck, String> {
    let (db, keys) = (d.db.clone(), d.keys.clone());
    tauri::async_runtime::spawn_blocking(move || ai::stt_test(&db, &*keys, provider, &model, as_default)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn ai_test_draft(d: tauri::State<'_, Data>, kind: String, url: String, key: String) -> Result<ai::Check, String> {
    let db = d.db.clone();
    tauri::async_runtime::spawn_blocking(move || ai::test_draft(&db, &kind, &url, &key)).await.map_err(|e| e.to_string())?
}

/// The AI log (Experimental): its calls newest first, one opened, or all cleared. They read the file whether or not
/// it's on; only recording is switched.
/// Off the main thread: the file can hold many megabytes of raw replies.
#[tauri::command]
async fn ai_log_list(d: tauri::State<'_, Data>, feature: Option<String>, errors: Option<bool>) -> Result<Vec<ai_log::Summary>, String> {
    let dir = d.dir.clone();
    tauri::async_runtime::spawn_blocking(move || ai_log::list(&dir, feature.as_deref(), errors_only(errors))).await.map_err(|e| e.to_string())
}

/// Only the failed calls when asked; every call when not.
fn errors_only(errors: Option<bool>) -> bool {
    errors.unwrap_or(false)
}

#[tauri::command]
async fn ai_log_get(d: tauri::State<'_, Data>, id: String) -> Result<Option<ai_log::Entry>, String> {
    let dir = d.dir.clone();
    tauri::async_runtime::spawn_blocking(move || ai_log::get(&dir, &id)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn ai_log_clear(d: tauri::State<'_, Data>) -> Result<(), String> {
    let dir = d.dir.clone();
    tauri::async_runtime::spawn_blocking(move || ai_log::clear(&dir)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn permissions_state() -> permissions::State {
    permissions::state()
}

/// Asks macOS for `kind` ("mic", "ax", "audio", "input" or "screen"); answers once there's a new state to read.
#[tauri::command]
async fn permission_ask(kind: String) {
    match asks(&kind, permissions::mic()) {
        Asks::Mic => permissions::ask_mic(),
        Asks::Pane(anchor) => permissions::open_pane(anchor),
        Asks::Audio => permissions::ask_audio(),
        Asks::Ax => permissions::ask_ax(),
        Asks::Input => permissions::ask_input(),
        Asks::Screen => permissions::ask_screen(),
    }
}

/// What `permission_ask` does for `kind`.
#[derive(Debug, PartialEq)]
enum Asks {
    Mic,
    Pane(&'static str),
    Audio,
    Ax,
    Input,
    Screen,
}

fn asks(kind: &str, mic: permissions::Mic) -> Asks {
    match (kind, mic) {
        ("mic", permissions::Mic::Ask) => Asks::Mic,
        ("mic", _) => Asks::Pane("Privacy_Microphone"),
        ("audio", _) => Asks::Audio,
        ("input", _) => Asks::Input,
        ("screen", _) => Asks::Screen,
        _ => Asks::Ax,
    }
}

#[tauri::command]
fn stt_unload_get(d: tauri::State<Data>) -> Result<i64, String> {
    models::unload_after(&d.db.lock().unwrap())
}

#[tauri::command]
fn stt_unload_set(d: tauri::State<Data>, s: tauri::State<Arc<Session>>, secs: i64) -> Result<(), String> {
    models::set_unload_after(&d.db.lock().unwrap(), secs)?;
    s.schedule_unload(); // the new time counts from now
    Ok(())
}

#[tauri::command]
fn pill_look_get(d: tauri::State<Data>) -> Result<pill::Look, String> {
    pill::look(&d.db.lock().unwrap())
}

#[tauri::command]
fn pill_look_set(app: AppHandle, d: tauri::State<Data>, style: String, place: String, live_text: bool) -> Result<(), String> {
    let moved = {
        let db = d.db.lock().unwrap();
        let before = pill::look(&db).ok().map(|l| l.place);
        pill::set_look(&db, &style, &place, live_text)?;
        before.as_deref() != Some(place.as_str())
    };
    let _ = app.emit_to("pill", "pill-look", pill::Look { style, place: place.clone(), live_text });
    if moved {
        pill::place_on(&app, place, pill::Which::Own);
    }
    Ok(())
}

#[tauri::command]
fn look_get(d: tauri::State<Data>) -> Result<look::Look, String> {
    look::get(&d.db.lock().unwrap(), d.macos)
}

/// Saves the look and tells every window, so each one restyles at once.
#[tauri::command]
fn look_set(app: AppHandle, d: tauri::State<Data>, look: look::Look) -> Result<(), String> {
    let fresh = {
        let db = d.db.lock().unwrap();
        look::set(&db, &look, d.macos)?;
        look::get(&db, d.macos)? // what the pill's glass reads: a macOS that can't draw Liquid Glass reads as off
    };
    pill::remember(fresh);
    let theme = look.theme.clone();
    let _ = app.run_on_main_thread(move || look::apply_native(&theme));
    let _ = app.emit("look", look); // each page re-sends its glass (pill_frame, glass_set), which picks up the new tint
    Ok(())
}

/// A page says where it drew what the glass goes behind (the pill; the Settings panels); none takes it away.
#[tauri::command]
fn glass_set(app: AppHandle, window: tauri::Window, d: tauri::State<Data>, glass: Vec<look::Glass>) -> Result<(), String> {
    let l = look::get(&d.db.lock().unwrap(), d.macos)?;
    look::glass(&app, window.label(), if look::glass_on(&l) { glass } else { vec![] }, look::tint(&l));
    Ok(())
}

/// Dictation's language and Tidy up switch, and the words to remember.
#[tauri::command]
fn rules_get(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let s = rules::load(&d.db.lock().unwrap())?;
    Ok(serde_json::json!({ "settings": s, "languages": rules::LANGUAGES }))
}

/// Saved settings take effect on the next dictation, which loads them when it starts.
#[tauri::command]
fn rules_set(d: tauri::State<Data>, rules: rules::Settings) -> Result<(), String> {
    rules::save(&d.db.lock().unwrap(), &rules)
}

/// Dictate with cleanup's styles, and the installed apps to bind them to.
#[tauri::command]
fn cleanup_get(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let styles = cleanup::styles(&d.db.lock().unwrap())?;
    Ok(serde_json::json!({ "styles": styles, "apps": cleanup::installed_apps() }))
}

/// Takes effect on the next dictation, which reads the styles when cleanup starts. Returns them as saved.
#[tauri::command]
fn cleanup_set(d: tauri::State<Data>, styles: Vec<cleanup::Edit>) -> Result<Vec<cleanup::Style>, String> {
    cleanup::save(&d.db.lock().unwrap(), styles)
}

/// The Words to remember line a style's editor says Myna adds.
#[tauri::command]
fn cleanup_spell(d: tauri::State<Data>) -> Result<String, String> {
    Ok(rules::prompt(&rules::load(&d.db.lock().unwrap())?))
}

/// Stats for nerds: the stored dictation traces, newest first, and one of them opened.
#[tauri::command]
fn traces_list(d: tauri::State<Data>) -> Result<Vec<trace::Row>, String> {
    trace::list(&d.db.lock().unwrap())
}

/// Every trace with its steps, for Stats for nerds' Overview.
#[tauri::command]
fn traces_all(d: tauri::State<Data>) -> Result<Vec<serde_json::Value>, String> {
    trace::all(&d.db.lock().unwrap())
}

#[tauri::command]
fn trace_get(d: tauri::State<Data>, id: i64) -> Result<serde_json::Value, String> {
    trace::get(&d.db.lock().unwrap(), id)
}

/// The dictation Fix it asked for, until the main window takes it. An event alone gets lost when the page
/// isn't listening yet (just reloaded, or waking after being hidden).
static FIX: Mutex<Option<i64>> = Mutex::new(None);

/// "Fix it" on the pill after a 👎: opens Voice typing history with that dictation's What did you mean? box.
#[tauri::command]
fn dictation_fix(app: AppHandle, trace: i64) {
    *FIX.lock().unwrap() = Some(trace);
    open_main(&app);
    let _ = app.emit_to("main", "fix", trace);
}

/// The main window asks on load, on focus and on the "fix" event; the first ask gets it.
#[tauri::command]
fn fix_take() -> Option<i64> {
    FIX.lock().unwrap().take()
}

/// Delete in Voice typing history.
#[tauri::command]
fn trace_delete(app: AppHandle, d: tauri::State<Data>, id: i64) -> Result<(), String> {
    trace::delete(&d.db.lock().unwrap(), id)?;
    sync_last_item(&app);
    Ok(())
}

/// Clear all, in Voice typing history and Stats for nerds: they read the same traces.
#[tauri::command]
fn traces_clear(app: AppHandle, d: tauri::State<Data>) -> Result<(), String> {
    trace::clear(&d.db.lock().unwrap())?;
    sync_last_item(&app);
    Ok(())
}

/// Keep history, in Voice typing history: "forever" or a number of days. Saving it forgets what's older at once.
#[tauri::command]
fn history_keep_get(d: tauri::State<Data>) -> Result<String, String> {
    storage::read_choice(&d.db.lock().unwrap(), "history_keep", trace::KEEP, "forever").map_err(|e| format!("Couldn't read Keep history: {e}"))
}

#[tauri::command]
fn history_keep_set(app: AppHandle, d: tauri::State<Data>, keep: String) -> Result<(), String> {
    keep_ok(&keep)?;
    {
        let db = d.db.lock().unwrap();
        storage::write_text(&db, "history_keep", &keep).map_err(|e| format!("Couldn't save Keep history: {e}"))?;
        trace::sweep(&db, now_ms())?;
    }
    sync_last_item(&app);
    Ok(())
}

fn keep_ok(keep: &str) -> Result<(), String> {
    if !trace::KEEP.contains(&keep) {
        return Err(format!("Keep history can't be {keep}."));
    }
    Ok(())
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

/// 👍/👎 on a dictation (`rating` none takes it back); returns the fixes now suggested.
#[tauri::command]
fn feedback_set(d: tauri::State<Data>, trace: i64, rating: Option<String>, corrected: Option<String>) -> Result<Vec<feedback::Fix>, String> {
    let db = d.db.lock().unwrap();
    feedback::set(&db, trace, rating.as_deref(), corrected.as_deref(), now_ms())?;
    feedback::fixes(&db)
}

#[tauri::command]
fn fixes_get(d: tauri::State<Data>) -> Result<Vec<feedback::Fix>, String> {
    feedback::fixes(&d.db.lock().unwrap())
}

/// Apply a suggested fix; returns the fixes left.
#[tauri::command]
fn fix_add(d: tauri::State<Data>, key: String) -> Result<Vec<feedback::Fix>, String> {
    let db = d.db.lock().unwrap();
    feedback::add(&db, &key)?;
    feedback::fixes(&db)
}

/// Not now; returns the fixes left.
#[tauri::command]
fn fix_dismiss(d: tauri::State<Data>, key: String) -> Result<Vec<feedback::Fix>, String> {
    let db = d.db.lock().unwrap();
    feedback::dismiss(&db, &key)?;
    feedback::fixes(&db)
}

/// Export feedback: writes the JSON to Downloads, shows it in Finder, returns its path.
#[tauri::command]
fn feedback_export(d: tauri::State<Data>) -> Result<String, String> {
    let json = feedback::export(&d.db.lock().unwrap(), now_ms())?;
    let downloads = std::path::PathBuf::from(std::env::var("HOME").map_err(|_| "Couldn't find your home folder.")?).join("Downloads");
    let date = std::process::Command::new("/bin/date").arg("+%Y-%m-%d").output().map_err(|e| e.to_string())?;
    let path = feedback::write_export(&downloads, String::from_utf8_lossy(&date.stdout).trim(), &json)?;
    let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(&path).status();
    Ok(path.display().to_string())
}

/// Copy again and Copy what I said, in Voice typing history.
#[tauri::command]
fn text_copy(text: String) {
    dictation::copy(&text);
}

/// The main window's Settings entry and its ⌘,; `page` opens one, like "ai" from a meeting's "Set up".
#[tauri::command]
fn settings_open(app: AppHandle, page: Option<String>) {
    open_window(&app, "settings");
    if let Some(page) = page {
        let _ = app.emit_to("settings", "settings-page", page);
    }
}

#[tauri::command]
fn voice_get(d: tauri::State<Data>) -> Result<voice::Voice, String> {
    voice::get(&d.db.lock().unwrap())
}

/// Saves voice typing's settings and takes the keys at once (#505: nothing is registered, so nothing can fail after
/// the write). A key another action already has is refused and changes nothing. Either way the recorder is done,
/// so the paused keys come back.
#[tauri::command]
fn voice_set(app: AppHandle, d: tauri::State<Data>, voice: voice::Voice) -> Result<(), String> {
    let was = voice::get(&d.db.lock().unwrap())?;
    let notes = meeting::get(&d.db.lock().unwrap())?;
    let refused = shortcuts::refused((&was, &notes), (&voice, &notes), shortcuts::Side::Voice);
    let saved = refused.map_or_else(|| voice::set(&d.db.lock().unwrap(), &voice), Err);
    let now = voice::get(&d.db.lock().unwrap())?;
    app.state::<Shortcuts>().pause(false, &now, &notes, shortcuts::now());
    voice_menu(&app, &now);
    saved
}

/// Lets go of every shortcut (voice typing's and meeting notes') while Settings records a new one, and takes them back after.
#[tauri::command]
fn voice_pause(app: AppHandle, d: tauri::State<Data>, paused: bool) -> Result<(), String> {
    let v = voice::get(&d.db.lock().unwrap())?;
    let n = meeting::get(&d.db.lock().unwrap())?;
    app.state::<Shortcuts>().pause(paused, &v, &n, shortcuts::now());
    voice_menu(&app, &v);
    Ok(())
}

#[tauri::command]
fn meeting_get(d: tauri::State<Data>) -> Result<meeting::Notes, String> {
    meeting::get(&d.db.lock().unwrap())
}

/// Saves meeting notes' settings and registers the shortcut at once, like `voice_set`. Turning notes off stops a
/// recording in progress first, and keeps it.
#[tauri::command]
async fn meeting_set(app: AppHandle, d: tauri::State<'_, Data>, notes: meeting::Notes) -> Result<(), String> {
    let was = meeting::get(&d.db.lock().unwrap())?;
    let v = voice::get(&d.db.lock().unwrap())?;
    let back = |e: String| {
        app.state::<Shortcuts>().pause(false, &v, &was, shortcuts::now());
        let _ = sync_meeting(&app);
        Err(e)
    };
    if let Some(e) = shortcuts::refused((&v, &was), (&v, &notes), shortcuts::Side::Meeting) {
        return back(e);
    }
    if let Err(e) = meeting::set(&d.db.lock().unwrap(), &notes) {
        return back(e);
    }
    app.state::<Shortcuts>().pause(false, &v, &notes, shortcuts::now());
    voice_menu(&app, &v);
    let _ = sync_meeting(&app);
    let _ = app.emit_to("pill", "meeting-show", notes.show_pill);
    // Keep my voice decides which lines the notes leave out, and those must leave the files too.
    if keep_changed(&was, &notes) {
        markdown_each(app.clone(), markdown::written(&d.db.lock().unwrap()).unwrap_or_default());
    }
    if !notes.on {
        app.state::<Arc<MeetingSession>>().stop();
    }
    Ok(())
}

/// Whether Keep my voice changed, for either app.
fn keep_changed(was: &meeting::Notes, now: &meeting::Notes) -> bool {
    (was.keep_teams, was.keep_meet) != (now.keep_teams, now.keep_meet)
}

/// The browser add-on's state for Settings: whether it's connected, and the code to type into it.
#[tauri::command]
fn addon_get(a: tauri::State<addon::Addon>) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "connected": a.connected(), "code": a.code()?, "selectors": a.selectors() }))
}

/// Cuts the add-on off and returns the new code.
#[tauri::command]
fn addon_disconnect(a: tauri::State<addon::Addon>) -> Result<String, String> {
    a.disconnect()
}

/// Shows the add-on's folder in Finder: the repo's in dev builds, the app bundle's in release builds.
#[tauri::command]
fn addon_folder(app: AppHandle) -> Result<(), String> {
    let dir = if cfg!(debug_assertions) {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extension")
    } else {
        app.path().resource_dir().map_err(|e| e.to_string())?.join("extension")
    };
    std::process::Command::new("open").arg(&dir).spawn().map(drop).map_err(|e| format!("Couldn't open {}: {e}", dir.display()))
}

/// First-run setup, from Set up Myna again in Settings. The page starts over from its first step.
#[tauri::command]
fn onboarding_open(app: AppHandle) {
    open_onboarding(&app);
    let _ = app.emit_to("onboarding", "onboarding-start", ());
}

/// Setup's Done: it won't open on its own again.
#[tauri::command]
fn onboarding_done(app: AppHandle, d: tauri::State<Data>) -> Result<(), String> {
    storage::write_switch(&d.db.lock().unwrap(), storage::ONBOARDED, true).map_err(|e| format!("Couldn't save that setup is done: {e}"))?;
    if let Some(w) = app.get_webview_window("onboarding") {
        let _ = w.hide();
        leave_dock(&app);
    }
    Ok(())
}

/// Shows the data folder in Finder.
#[tauri::command]
fn storage_reveal(storage: tauri::State<Storage>) -> Result<(), String> {
    let dir = storage.0.clone()?;
    std::process::Command::new("open").arg(&dir).spawn().map(drop).map_err(|e| format!("Couldn't open {dir}: {e}"))
}

/// Try again on a meeting whose notes failed. Its progress and result come as `meeting-notes` events.
#[tauri::command]
fn meeting_retry(s: tauri::State<Arc<MeetingSession>>, id: i64) -> Result<(), String> {
    s.retry(id)
}

/// Transcribe locally, on a meeting an Endpoint left incomplete: what it did is kept.
#[tauri::command]
fn meeting_local(s: tauri::State<Arc<MeetingSession>>, id: i64) -> Result<(), String> {
    s.retry_local(id)
}

/// Transcribe again, on a meeting's page, with `stt` for this meeting only.
#[tauri::command]
fn meeting_again(s: tauri::State<Arc<MeetingSession>>, id: i64, stt: stt::Pick) -> Result<(), String> {
    s.again(id, &stt)
}

/// Play on a meeting's page: mixes its audio, which the page then loads from `meeting://localhost/<id>`.
#[tauri::command]
async fn meeting_audio(s: tauri::State<'_, Arc<MeetingSession>>, id: i64) -> Result<(), String> {
    let s = s.inner().clone();
    // An hour of audio takes a moment to mix the first time.
    tauri::async_runtime::spawn_blocking(move || s.audio(id)).await.map_err(|e| e.to_string())?.map(|_| ())
}

/// The most of a window video sent at once: more than the sample table of a meeting of several hours.
const PIECE: u64 = 32_000_000;

/// `meeting://localhost/<id>`: a meeting's mixed audio for Play, and `video-<id>` its window video. Tauri's asset protocol cuts every range to 1 MB, and
/// WebKit gives up on a meeting past about 90 minutes, whose sample table it asks for in one bigger piece.
fn meeting_audio_scheme(ctx: tauri::UriSchemeContext<'_, Wry>, req: tauri::http::Request<Vec<u8>>, res: tauri::UriSchemeResponder) {
    use std::io::{Read, Seek, SeekFrom};
    use tauri::http::{header::*, Response};
    let s = ctx.app_handle().state::<Arc<MeetingSession>>().inner().clone();
    let path = req.uri().path().trim_start_matches('/');
    let (video, id) = path.strip_prefix("video-").map_or((false, path), |id| (true, id));
    let id = id.parse::<i64>();
    let range = req.headers().get(RANGE).and_then(|r| r.to_str().ok()).map(str::to_owned);
    tauri::async_runtime::spawn_blocking(move || {
        let reply = (|| -> Result<Response<Vec<u8>>, String> {
            let id = id.map_err(|_| "No such meeting.".to_string())?;
            let path = if video { s.video_file(id).ok_or("This meeting has no video.")? } else { s.audio(id)? };
            let mut f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
            let len = f.metadata().map_err(|e| e.to_string())?.len();
            let mime = audio_mime(&path);
            let r = Response::builder().header(CONTENT_TYPE, mime).header(ACCEPT_RANGES, "bytes");
            // A video is read in pieces, since it can be hundreds of MB: WebKit asks for the rest.
            let piece = |a: u64, b: u64| if video { b.min(a + PIECE - 1) } else { b };
            let (r, start, end) = match range.as_deref().map(|h| byte_range(h, len).map(|(a, b)| (a, piece(a, b)))) {
                None => (r.status(200), 0, len),
                Some(Some((a, b))) => (r.status(206).header(CONTENT_RANGE, format!("bytes {a}-{b}/{len}")), a, b + 1),
                Some(None) => return Ok(Response::builder().status(416).header(CONTENT_RANGE, format!("bytes */{len}")).body(vec![]).unwrap()),
            };
            let mut buf = Vec::with_capacity((end - start) as usize);
            f.seek(SeekFrom::Start(start)).and_then(|_| f.take(end - start).read_to_end(&mut buf)).map_err(|e| e.to_string())?;
            r.header(CONTENT_LENGTH, buf.len()).body(buf).map_err(|e| e.to_string())
        })();
        res.respond(reply.unwrap_or_else(|e| Response::builder().status(404).header(CONTENT_TYPE, "text/plain").body(e.into_bytes()).unwrap()));
    });
}

fn audio_mime(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("m4a") => "audio/mp4",
        Some("mp4") => "video/mp4",
        _ => "audio/wav",
    }
}

/// The first range a `Range` header asks for, inclusive, sent whole: none when it can't be met.
fn byte_range(h: &str, len: u64) -> Option<(u64, u64)> {
    let (a, b) = h.strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    let last = len.checked_sub(1)?;
    let (start, end) = match (a.parse::<u64>(), b.parse::<u64>()) {
        (Ok(s), Ok(e)) => (s, e.min(last)),
        (Ok(s), Err(_)) if b.is_empty() => (s, last),
        (Err(_), Ok(n)) if a.is_empty() && n > 0 => (len.saturating_sub(n), last),
        _ => return None,
    };
    (start <= end).then_some((start, end))
}

/// Pause and Resume on the recording pill and the Meetings list's live card.
#[tauri::command]
fn meeting_pause(s: tauri::State<Arc<MeetingSession>>, paused: bool) -> Result<(), String> {
    s.pause(paused)
}

/// The sidebar's folders: `{folders: [{id, name, count}], suggest}`, suggest being the "Suggest a folder" switch.
#[tauri::command]
fn folders_list(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let db = d.db.lock().unwrap();
    Ok(serde_json::json!({ "folders": folders::list(&db)?, "suggest": folders::suggest_on(&db)? }))
}

#[tauri::command]
fn folder_create(d: tauri::State<Data>, name: String) -> Result<i64, String> {
    folders::create(&d.db.lock().unwrap(), &name)
}

/// A folder's new name; its meetings' Markdown files move to the subfolder of that name.
#[tauri::command]
fn folder_rename(app: AppHandle, d: tauri::State<Data>, id: i64, name: String) -> Result<(), String> {
    let ids = {
        let db = d.db.lock().unwrap();
        folders::rename(&db, id, &name)?;
        folders::members(&db, id)?
    };
    markdown_each(app, ids);
    Ok(())
}

/// Deletes a folder: its meetings go back to the Inbox, and their Markdown files to the top of the folder.
#[tauri::command]
fn folder_delete(app: AppHandle, d: tauri::State<Data>, id: i64) -> Result<(), String> {
    let ids = folders::delete(&d.db.lock().unwrap(), id)?;
    markdown_each(app, ids);
    Ok(())
}

/// Move to, a drop on a folder, or taking a suggestion: `folder` none is the Inbox.
#[tauri::command]
fn meeting_move(app: AppHandle, d: tauri::State<Data>, id: i64, folder: Option<i64>) -> Result<(), String> {
    folders::move_to(&d.db.lock().unwrap(), id, folder)?;
    markdown_sync(&app, id);
    Ok(())
}

/// × on a meeting's suggested folder.
#[tauri::command]
fn folder_hint_dismiss(d: tauri::State<Data>, id: i64) -> Result<(), String> {
    folders::dismiss(&d.db.lock().unwrap(), id)
}

/// Retry on a suggestion that failed; `meeting-folder` says when the meeting's row changed.
#[tauri::command]
async fn folder_suggest(app: AppHandle, id: i64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<follow_up::FollowUp>().file_again(id)).await.map_err(|e| e.to_string())?
}

/// Settings › Meeting notes › Suggest a folder.
#[tauri::command]
fn folder_suggest_set(d: tauri::State<Data>, on: bool) -> Result<(), String> {
    folders::set_suggest(&d.db.lock().unwrap(), on)
}

/// Rename on the Meetings list.
#[tauri::command]
fn meeting_rename(app: AppHandle, s: tauri::State<Arc<MeetingSession>>, id: i64, title: String) -> Result<(), String> {
    s.rename(id, &title)?;
    markdown_sync(&app, id);
    Ok(())
}

/// Delete on a meeting in the Meetings list, or Clear all when `id` is none.
#[tauri::command]
fn meeting_delete(s: tauri::State<Arc<MeetingSession>>, id: Option<i64>) -> Result<(), String> {
    s.delete(id)
}

/// The Meetings list's search: the ids of meetings matching `q`.
#[tauri::command]
fn meetings_search(d: tauri::State<Data>, q: String) -> Result<Vec<i64>, String> {
    meeting::search(&d.db.lock().unwrap(), &q)
}

/// Every meeting, newest first, for the Meetings list.
#[tauri::command]
fn meetings_list(d: tauri::State<Data>) -> Result<Vec<meeting::Row>, String> {
    meeting::list(&d.db.lock().unwrap())
}

/// A speaker's name on a meeting's page: renames, or merges into a speaker already called `to`.
#[tauri::command]
fn speaker_rename(app: AppHandle, d: tauri::State<Data>, id: i64, from: String, to: String) -> Result<(), String> {
    meeting::rename_speaker(&d.db.lock().unwrap(), id, &from, &to)?;
    markdown_sync(&app, id);
    Ok(())
}

/// One meeting and its transcript, for its page.
#[tauri::command]
fn meeting_page(d: tauri::State<Data>, s: tauri::State<Arc<MeetingSession>>, id: i64) -> Result<meeting::Page, String> {
    let page = meeting::page(&d.db.lock().unwrap(), id)?;
    Ok(meeting::Page { video: s.video_file(id).is_some(), ..page })
}

/// The recording in progress, `{ id, started, source, mic }` (source: the app on the call, once heard), for the Meetings
/// list's live card; none when not recording.
#[tauri::command]
fn meeting_running(s: tauri::State<Arc<MeetingSession>>) -> Option<serde_json::Value> {
    s.running()
}

/// What the add-on reports: Settings hears about its connection here, the Meeting session about the call.
fn on_addon(app: &AppHandle, e: addon::AddonEvent) {
    if let Some(connected) = addon_status(&e) {
        let _ = app.emit("addon-status", connected);
    }
    app.state::<Arc<MeetingSession>>().addon(e);
}

/// What Settings hears about the add-on's connection for event `e`, if anything.
fn addon_status(e: &addon::AddonEvent) -> Option<bool> {
    use addon::AddonEvent as E;
    match e {
        E::Connected | E::SelectorsChanged => Some(true),
        E::Disconnected => Some(false),
        _ => None,
    }
}

/// "Start notes" and "Stop" in the Meetings list: what the shortcut does.
#[tauri::command]
fn meeting_toggle(app: AppHandle) {
    toggle_meeting(&app);
}

/// Call detection (#214): the watcher, polled every 500 ms while meeting notes are on; the pill shows what it says.
/// And what the call apps say about the mute. The second lock is held through a whole read, and is taken before the first.
struct Calls(Mutex<calls::Watcher>, Mutex<calls::MicWatch>);

/// The call ended and the recording goes on with only the mic, live. It waits for a mute being read, so a reading from
/// before the end never lands after it.
fn after_call(app: &AppHandle) {
    let calls = app.state::<Calls>();
    let mut mutes = calls.1.lock().unwrap();
    mutes.idle();
    app.state::<Arc<MeetingSession>>().after_call();
}

/// Whether meeting notes are on, as `watch_calls` last read it.
static NOTES_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn watch_calls(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let notes = meeting::get(&app.state::<Data>().db.lock().unwrap());
        let (calls, s) = (app.state::<Calls>(), app.state::<Arc<MeetingSession>>());
        NOTES_ON.store(notes.as_ref().is_ok_and(|n| n.on), std::sync::atomic::Ordering::Relaxed);
        let Ok(notes) = notes.and_then(|n| if n.on { Ok(n) } else { Err(String::new()) }) else {
            let mut w = calls.0.lock().unwrap();
            if w.showing() {
                let _ = app.emit_to("pill", "call", serde_json::json!({ "state": "none" }));
            }
            *w = calls::Watcher::default(); // off: nothing to watch
            continue;
        };
        let apps = calls::read();
        let offer = notes.offer_calls && !app.state::<Arc<Session>>().busy(); // never over a dictation
        let todo = {
            let mut w = calls.0.lock().unwrap();
            w.mic(now_ms(), calls::default_mic());
            w.poll(now_ms(), apps.as_deref(), s.recording(), offer, notes.stop_on_end)
        };
        for d in todo {
            meeting::probe(|| format!("call at {}: {d:?}", now_ms()));
            use calls::Do;
            let shown = match d {
                Do::Offer(o) => {
                    s.give_way(); // a stopped meeting's question on the pill ends, with the default
                    let look = pill::look(&app.state::<Data>().db.lock().unwrap());
                    if let Ok(look) = look {
                        pill::place(&app, look.place); // before the offer shows: on the focused screen
                    }
                    serde_json::json!({ "state": "offer", "title": o.title, "label": o.label, "saved": o.saved })
                }
                Do::Back(at) => {
                    s.hold();
                    serde_json::json!({ "state": "back", "at": at })
                }
                Do::Fresh(o) => serde_json::json!({ "state": "fresh", "title": o.title, "label": o.label }),
                Do::Countdown(at) => {
                    s.hold(); // nothing said after the call is recorded unless the user keeps recording
                    serde_json::json!({ "state": "ending", "at": at })
                }
                Do::Cancel => {
                    s.back_in_call();
                    serde_json::json!({ "state": "none" })
                }
                Do::Live => {
                    after_call(&app);
                    serde_json::json!({ "state": "none" })
                }
                Do::Withdraw | Do::Expire => serde_json::json!({ "state": "none" }), // the recording and its call state stay
                Do::Stop => {
                    s.stop();
                    serde_json::json!({ "state": "none" })
                }
            };
            let _ = app.emit_to("pill", "call", shown);
        }
    });
}

/// Muted in the call: macOS can't tell (Meet keeps the mic open while muted), so 4 times a second while a meeting
/// records, the call app's own mic button is read, and which apps hold the mic (`calls::MicWatch`).
fn watch_mic_button(app: AppHandle) {
    std::thread::spawn(move || {
        let (mut was, mut on) = (None, None);
        let (mut bars, mut beat, mut seen) = (calls::BarWatch::default(), 0u32, None);
        loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let s = app.state::<Arc<MeetingSession>>();
            let now = s.meeting_id();
            if was.is_some() && now != was {
                calls::mic_buttons_done();
            }
            was = now;
            // The mic is raised only while a WebKit browser holds it (`boost.rs`).
            boost::WEBKIT_ON_MIC.store(now.is_some() && calls::webkit_on_mic(), std::sync::atomic::Ordering::Relaxed);
            let calls = app.state::<Calls>();
            // Gather's toolbar: on each turn of a recording, else once a second for the offer and to learn its look.
            beat = beat.wrapping_add(1);
            let gather = (now.is_some() || (beat.is_multiple_of(4) && NOTES_ON.load(std::sync::atomic::Ordering::Relaxed))).then(calls::gather_on_mic).flatten();
            let bar = gather.and_then(|on_mic| {
                let bar = calls::gather_bar()?;
                let said = bars.read(now_ms(), &bar, on_mic);
                if seen.as_ref() != Some(&(bar.clone(), said)) {
                    meeting::probe(|| format!("gather at {}: {bar:?} on the mic: {on_mic}, muted and inside: {said:?}", now_ms()));
                    seen = Some((bar.clone(), said));
                }
                let (muted, inside) = said?;
                calls.0.lock().unwrap().inside(now_ms(), inside);
                inside.then(|| calls::as_button(&bar.app, muted))
            });
            let mut watch = calls.1.lock().unwrap();
            let Some(id) = now else {
                on = None;
                watch.idle();
                continue;
            };
            let mut buttons = calls::mic_buttons();
            if let Some(b) = bar {
                buttons.get_or_insert_default().push(b);
            }
            // Only the call being recorded mutes the mic, not a Meet opened beside it.
            let call = {
                let mut w = calls.0.lock().unwrap();
                for b in buttons.iter().flatten().filter(|b| calls::muted(std::slice::from_ref(b)).is_some()) {
                    w.button(now_ms(), &b.app);
                }
                w.app()
            };
            let mut turned = false;
            if call != on {
                match &call {
                    Some((bundle, name)) => watch.follow(bundle, name),
                    None => watch.idle(),
                }
                on = call.clone();
                turned = true;
            }
            let Some((bundle, name)) = call else { continue };
            let apps: Option<Vec<_>> = calls::read().map(|a| a.into_iter().filter(|a| a.bundle == bundle).collect());
            let buttons: Option<Vec<_>> = buttons.map(|b| b.into_iter().filter(|b| b.app == name).collect());
            if let Some((muted, name)) = watch.read(id, apps.as_deref(), buttons.as_deref()) {
                s.call_mute(id, muted, &name);
            } else if turned {
                s.forget_mute(); // a call whose mute can't be read: the last call's is over
            }
        }
    });
}

type Video = Arc<Mutex<window_video::Video>>;

/// Records the call's window beside the meeting, on its own thread: a slow capture never holds up the audio.
fn watch_video(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let on = meeting::get(&app.state::<Data>().db.lock().unwrap()).is_ok_and(|n| n.on && n.video);
        let call = app.state::<Calls>().0.lock().unwrap().app();
        // Safari's audio can show up as its WebKit GPU process, which has no windows.
        let call = call.map(|(b, _)| if b == "com.apple.WebKit.GPU" { "com.apple.Safari".into() } else { b });
        let meeting = app.state::<Arc<MeetingSession>>().filmed();
        let dictating = app.state::<Arc<Session>>().busy();
        let state = app.state::<Video>();
        let mut video = state.lock().unwrap();
        video.dictating = dictating;
        let todo = video.poll(meeting, on, call);
        drop(video);
        video_do(&app, todo);
    });
}

fn video_do(app: &AppHandle, todo: Vec<window_video::Do>) {
    use window_video::Do;
    for d in todo {
        match d {
            Do::Status(s) => {
                let _ = app.emit_to("pill", "window-video", s);
            }
            Do::Ask(windows) => {
                let _ = app.emit_to("picker", "window-pick", windows);
                pill::picker(app, true);
            }
            Do::Close => pill::picker(app, false),
        }
    }
}

/// A window picked in the window picker; none is No video, for the rest of this meeting.
#[tauri::command]
async fn video_pick(app: AppHandle, window: Option<u32>) {
    let todo = app.state::<Video>().lock().unwrap().pick(window);
    video_do(&app, todo);
}

/// The pill's window button: the picker again.
#[tauri::command]
async fn video_change(app: AppHandle) {
    app.state::<Video>().lock().unwrap().change();
}

/// The picker put away with nothing picked: the pill's window button brings it back.
#[tauri::command]
fn video_later(app: AppHandle) {
    app.state::<Video>().lock().unwrap().later();
    pill::picker(&app, false);
}

/// "Start notes" on the Meeting detected offer.
#[tauri::command]
fn call_start(app: AppHandle, calls: tauri::State<Calls>) {
    let name = calls.0.lock().unwrap().offered_name().unwrap_or_default();
    std::thread::spawn(move || app.state::<Arc<MeetingSession>>().start_from(&name));
}

/// Dismissing the offer: that app isn't asked about again until it's been off the mic a minute.
#[tauri::command]
fn call_dismiss(calls: tauri::State<Calls>) {
    calls.0.lock().unwrap().dismiss();
}

/// "Keep recording" on the countdown.
#[tauri::command]
fn call_keep(app: AppHandle, calls: tauri::State<Calls>) {
    calls.0.lock().unwrap().keep();
    std::thread::spawn(move || after_call(&app));
}

/// "Resume": the app's new call is the same meeting.
#[tauri::command]
fn call_resume(app: AppHandle, calls: tauri::State<Calls>) {
    let read = calls.0.lock().unwrap().resume(now_ms());
    std::thread::spawn(move || {
        let s = app.state::<Arc<MeetingSession>>();
        if read { s.back_in_call() } else { s.in_another_call() }
    });
}

/// "New recording": this meeting is saved, and the new call gets its own.
#[tauri::command]
fn call_new(app: AppHandle, calls: tauri::State<Calls>) {
    let Some((bundle, name)) = calls.0.lock().unwrap().renew() else { return };
    std::thread::spawn(move || {
        let s = app.state::<Arc<MeetingSession>>();
        s.stop();
        s.start_from(&name);
        app.state::<Calls>().0.lock().unwrap().renewed(bundle);
    });
}

/// "Stop now" on the countdown.
#[tauri::command]
fn call_stop(app: AppHandle) {
    std::thread::spawn(move || app.state::<Arc<MeetingSession>>().stop());
}

#[tauri::command]
fn title_prefs_get(d: tauri::State<Data>) -> Result<title::Prefs, String> {
    title::prefs(&d.db.lock().unwrap())
}

#[tauri::command]
fn title_prefs_set(d: tauri::State<Data>, prefs: title::Prefs) -> Result<(), String> {
    title::set_prefs(&d.db.lock().unwrap(), &prefs)
}

#[tauri::command]
fn transcript_prefs_get(d: tauri::State<Data>) -> Result<transcript::Prefs, String> {
    transcript::prefs(&d.db.lock().unwrap())
}

#[tauri::command]
fn transcript_prefs_set(d: tauri::State<Data>, prefs: transcript::Prefs) -> Result<(), String> {
    transcript::set_prefs(&d.db.lock().unwrap(), &prefs)
}

/// The meeting page's Summary: every version, newest first, and the one showing.
#[tauri::command]
fn summary_get(d: tauri::State<Data>, id: i64) -> Result<serde_json::Value, String> {
    let (versions, showing) = summary::versions(&d.db.lock().unwrap(), id)?;
    Ok(serde_json::json!({ "versions": versions, "showing": showing }))
}

#[tauri::command]
fn summary_pick(app: AppHandle, d: tauri::State<Data>, id: i64, version: i64) -> Result<(), String> {
    summary::pick(&d.db.lock().unwrap(), id, version)?;
    markdown_sync(&app, id);
    Ok(())
}

#[tauri::command]
fn summary_delete(app: AppHandle, d: tauri::State<Data>, id: i64, version: i64) -> Result<(), String> {
    summary::delete(&d.db.lock().unwrap(), id, version)?;
    markdown_sync(&app, id);
    Ok(())
}

/// Edit › Save: kept as a new "Edited" version.
#[tauri::command]
fn summary_edit(app: AppHandle, d: tauri::State<Data>, id: i64, text: String) -> Result<summary::Version, String> {
    let v = summary::edit(&d.db.lock().unwrap(), id, &text)?;
    markdown_sync(&app, id);
    Ok(v)
}

/// Regenerate: the template's name and instruction text for this run, on `provider`'s `model`. Progress, then
/// "done" or "failed", comes as `meeting-summary`, like the automatic run; the answer is the new version.
#[tauri::command]
async fn summary_run(app: AppHandle, id: i64, template: String, prompt: String, provider: i64, model: String) -> Result<summary::Version, String> {
    let a = app.clone();
    let v = tauri::async_runtime::spawn_blocking(move || a.state::<follow_up::FollowUp>().regenerate(id, template, prompt, provider, model)).await.map_err(|e| e.to_string())??;
    markdown_sync(&app, id);
    Ok(v)
}

/// Regenerate's estimate in USD for `provider`'s `model`; None when its price isn't known.
#[tauri::command]
fn summary_estimate(d: tauri::State<Data>, id: i64, provider: i64, model: String) -> Result<Option<f64>, String> {
    summary::estimate(&d.db.lock().unwrap(), id, provider, &model)
}

/// The model a Summary runs on (summary::model), for the meeting page: `{provider, model}`, or why there's none.
#[tauri::command]
fn summary_model(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let (p, model) = summary::model(&d.db.lock().unwrap())?;
    Ok(serde_json::json!({ "provider": p.id, "model": model }))
}

/// Ask this meeting: its thread, oldest first.
#[tauri::command]
fn chat_get(d: tauri::State<Data>, id: i64) -> Result<Vec<chat::Msg>, String> {
    chat::thread(&d.db.lock().unwrap(), id)
}

/// Clear on the Ask tab.
#[tauri::command]
fn chat_clear(d: tauri::State<Data>, id: i64) -> Result<(), String> {
    chat::clear(&d.db.lock().unwrap(), id)
}

/// The Chat model for the Ask tab: `{provider, model, off}`, or why there's none ("Chat model: Not set").
#[tauri::command]
fn chat_model(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let (p, model) = ai::feature(&d.db.lock().unwrap(), chat::MODEL)?;
    Ok(serde_json::json!({ "provider": p.id, "model": model, "off": ai::off_device(&p.url) }))
}

/// Settings › Meeting notes › Ask: the Chat model, `{model, gone}` as the other model rows have it.
#[tauri::command]
fn chat_prefs_get(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let (model, gone) = ai::feature_get(&d.db.lock().unwrap(), chat::MODEL)?;
    Ok(serde_json::json!({ "model": model, "gone": gone }))
}

#[tauri::command]
fn chat_prefs_set(d: tauri::State<Data>, model: String) -> Result<(), String> {
    chat::set_model(&d.db.lock().unwrap(), &model)
}

/// Ask on a meeting's page: the answer so far comes as `chat-stream` `{id, text}`, the kept answer as the result.
#[tauri::command]
async fn chat_ask(app: AppHandle, id: i64, question: String) -> Result<chat::Msg, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = app.state::<Data>();
        let open = |p: i64| ai::provider(&d.db.lock().unwrap(), &*d.keys, p, "Chat");
        let said = |event: &'static str| { let app = app.clone(); move |t: &str| { let _ = app.emit(event, serde_json::json!({ "id": id, "text": t })); } };
        let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
        r
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn summary_prefs_get(d: tauri::State<Data>) -> Result<summary::Prefs, String> {
    summary::prefs(&d.db.lock().unwrap())
}

#[tauri::command]
fn summary_prefs_set(d: tauri::State<Data>, prefs: summary::Prefs) -> Result<(), String> {
    summary::set_prefs(&d.db.lock().unwrap(), &prefs)
}

#[tauri::command]
fn summary_templates_get(d: tauri::State<Data>) -> Result<Vec<summary::Template>, String> {
    summary::templates(&d.db.lock().unwrap())
}

#[tauri::command]
fn summary_templates_set(d: tauri::State<Data>, templates: Vec<summary::TemplateEdit>) -> Result<Vec<summary::Template>, String> {
    summary::save_templates(&d.db.lock().unwrap(), templates)
}

/// "Open" on the pill's "Notes saved". The meeting page is the main window's (05.4): it listens for `meeting-open`.
#[tauri::command]
fn meeting_open(app: AppHandle, id: i64) {
    open_main(&app);
    let _ = app.emit_to("main", "meeting-open", id);
}

/// Whether the 🌐 key is set to Do Nothing, so fn only starts voice typing.
#[tauri::command]
fn globe_ok() -> bool {
    fnkey::globe_ok()
}

#[tauri::command]
fn globe_open() {
    fnkey::open_keyboard_settings();
}

fn prerelease(app: &AppHandle) -> bool {
    !app.package_info().version.pre.is_empty()
}

#[tauri::command]
fn updates_get(app: AppHandle, d: tauri::State<Data>) -> Result<update::Prefs, String> {
    update::get(&d.db.lock().unwrap(), prerelease(&app))
}

#[tauri::command]
fn updates_set(app: AppHandle, d: tauri::State<Data>, prefs: update::Prefs) -> Result<(), String> {
    let was = update::get(&d.db.lock().unwrap(), prerelease(&app))?;
    update::set(&d.db.lock().unwrap(), &prefs)?;
    if was.channel != prefs.channel {
        update::forget(&app);
        let _ = update::remember(&app, &d.db.lock().unwrap()); // the old feed's update no longer applies
        let _ = app.emit("update-channel", &prefs.channel); // the pop-up's "You have Y · Beta"
    }
    Ok(())
}

#[tauri::command]
fn update_state(u: tauri::State<update::Updates>) -> update::State {
    u.state.lock().unwrap().clone()
}

/// The Check for updates button: the update pop-up opens with the result. The error also comes back here.
#[tauri::command]
async fn update_check(app: AppHandle, d: tauri::State<'_, Data>) -> Result<(), String> {
    let p = update::get(&d.db.lock().unwrap(), prerelease(&app))?;
    let r = update::check(&app, update::FEEDS, &p, true).await;
    tell_update(&app, &p.mode, true);
    open_update(&app);
    r
}

#[tauri::command]
fn update_cancel(app: AppHandle) {
    update::cancel(&app);
}

#[tauri::command]
fn update_open(app: AppHandle) {
    open_update(&app);
}

/// Links in What's new open in the browser, never in the pop-up.
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    web_link(&url)?;
    std::process::Command::new("open").arg(&url).spawn().map(drop).map_err(|e| format!("Couldn't open {url}: {e}"))
}

fn web_link(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(format!("{url} isn't a web link."));
    }
    Ok(())
}

#[tauri::command]
async fn update_download(app: AppHandle, d: tauri::State<'_, Data>) -> Result<(), String> {
    let p = update::get(&d.db.lock().unwrap(), prerelease(&app))?;
    update::download(&app, update::FEEDS, &p.channel, false).await
}

/// Restart now: installs the downloaded update and relaunches, unless a dictation is under way.
#[tauri::command]
fn update_restart(app: AppHandle, s: tauri::State<Arc<Session>>) -> Result<(), String> {
    update::install(&app, s.busy())?;
    app.restart()
}

/// Automatic checks: at launch and every 24 h, unless Update mode is Off. Wakes hourly, so a Mac that
/// slept through the 24 h checks soon after it wakes.
fn watch_updates(app: AppHandle) {
    if cfg!(debug_assertions) {
        return; // a dev run would quietly download the latest release; the button still checks
    }
    std::thread::spawn(move || {
        // Daily or weekly: the last check's update shows at once; in Check and download it's fetched again.
        let prefs = update::get(&app.state::<Data>().db.lock().unwrap(), prerelease(&app));
        if let Some(p) = prefs.ok().filter(|p| p.mode != "off") {
            let restored = update::restore(&app, &app.state::<Data>().db.lock().unwrap(), &p) == Ok(true);
            if restored && p.mode == "auto" {
                let _ = tauri::async_runtime::block_on(update::download(&app, update::FEEDS, &p.channel, true));
            }
        }
        loop {
            let last = *app.state::<update::Updates>().last.lock().unwrap();
            let prefs = update::get(&app.state::<Data>().db.lock().unwrap(), prerelease(&app));
            if let Some(p) = prefs.ok().filter(|p| update::due(p, last, std::time::SystemTime::now())) {
                let _ = tauri::async_runtime::block_on(update::check(&app, update::FEEDS, &p, false));
                tell_update(&app, &p.mode, false);
            }
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    });
}

/// After a check: saves what it found and sends the notification it earned, if any.
fn tell_update(app: &AppHandle, mode: &str, manual: bool) {
    let s = app.state::<update::Updates>().state.lock().unwrap().clone();
    let d = app.state::<Data>();
    let db = d.db.lock().unwrap();
    let _ = update::remember(app, &db);
    if let Ok(Some((title, body))) = update::tell(&db, mode, &s, manual) {
        notify::send(&title, &body);
    }
}

/// Gives the saved voice typing keys to the Shortcuts module, then sets the menu items to match.
fn sync_shortcut(app: &AppHandle) -> Result<(), String> {
    let v = voice::get(&app.state::<Data>().db.lock().unwrap())?;
    app.state::<Shortcuts>().sync_voice(&v, shortcuts::now());
    voice_menu(app, &v);
    Ok(())
}

/// A voice typing key as a menu item's shortcut: none for a modifier-only key or a key with fn, which a menu can't show.
fn menu_key(key: Option<&str>) -> Option<&str> {
    key.filter(|k| voice::plain(k))
}

fn voice_menu(app: &AppHandle, v: &voice::Voice) {
    if let Some(item) = app.try_state::<VoiceItem>() {
        // A menu can't show fn alone as its shortcut.
        let _ = item.0.set_accelerator(menu_key(Some(&v.key)));
        let _ = item.0.set_enabled(v.on);
    }
    sync_clean_item(app);
}

/// Registers the meeting notes shortcut while they're on, and sets the add-on, the menu item and its note to match.
fn sync_meeting(app: &AppHandle) -> Result<(), String> {
    let d = app.state::<Data>();
    let n = meeting::get(&d.db.lock().unwrap())?;
    app.state::<Shortcuts>().sync_meeting(&n);
    // The add-on's socket is open only while notes are on.
    if let Some(a) = app.try_state::<addon::Addon>() {
        if n.on {
            if let Err(e) = a.start() {
                eprintln!("browser add-on: {e}");
            }
        } else {
            a.stop();
        }
    }
    if let Some(m) = app.try_state::<MeetItem>() {
        let _ = m.item.set_accelerator((!n.key.is_empty()).then_some(n.key.as_str()));
        let _ = m.item.set_enabled(n.on);
        let _ = m.note.set_text(meeting_note(n.on));
    }
    Ok(())
}

fn meeting_note(on: bool) -> &'static str {
    if on { "Records whichever app is using your microphone." } else { "Meeting notes are off. Turn them on in Settings." }
}

/// The shortcut, or the menu item: start meeting notes, or stop if recording. Off the main thread, since the mic takes a moment.
fn toggle_meeting(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || app.state::<Arc<MeetingSession>>().toggle());
}

/// The transcript as Copy sees it: muted lines left out, cleaned text unless `original`. See `meeting::outgoing`.
#[tauri::command]
fn meeting_text(d: tauri::State<Data>, id: i64, original: bool) -> Result<String, String> {
    meeting::outgoing(&d.db.lock().unwrap(), id, original)
}

/// "Include" on a collapsed run of muted lines: keeps them, marked.
#[tauri::command]
fn segments_include(app: AppHandle, d: tauri::State<Data>, ids: Vec<i64>) -> Result<(), String> {
    let db = d.db.lock().unwrap();
    meeting::include(&db, &ids)?;
    let meeting = meeting_of(&db, &ids);
    drop(db);
    if let Some(m) = meeting {
        markdown_sync(&app, m);
    }
    Ok(())
}

/// The meeting the first of `ids` belongs to.
fn meeting_of(db: &Connection, ids: &[i64]) -> Option<i64> {
    ids.first().and_then(|s| db.query_row("SELECT meeting FROM segment WHERE id = ?1", [s], |r| r.get(0)).ok())
}

/// Save as Markdown: brings meeting `id`'s file up to date in the background, then tells its page (`meeting-markdown`).
pub(crate) fn markdown_sync(app: &AppHandle, id: i64) {
    let Some(d) = app.try_state::<Data>() else { return };
    let (db, app) = (d.db.clone(), app.clone());
    std::thread::spawn(move || {
        if let Err(e) = markdown::sync(&db, id) {
            eprintln!("meeting {id}: {e}");
        }
        let _ = app.emit("meeting-markdown", id);
    });
}

/// Settings › Meeting notes › Save each meeting as Markdown: `{on, dir, earlier}`, earlier being how many finished
/// meetings have no file in the folder yet.
#[tauri::command]
fn markdown_get(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let db = d.db.lock().unwrap();
    let (on, dir) = markdown::get(&db)?;
    Ok(serde_json::json!({ "on": on, "dir": dir, "earlier": markdown::earlier(&db)?.len() }))
}

/// The switch. On with no folder yet asks for one first, in the page.
#[tauri::command]
fn markdown_set(d: tauri::State<Data>, on: bool) -> Result<(), String> {
    markdown::set(&d.db.lock().unwrap(), on, None)
}

/// Choose… / Change…: the folder picker; a pick turns saving on. Cancelled leaves everything as it was.
#[tauri::command]
async fn markdown_pick(app: AppHandle) -> Result<bool, String> {
    let d = app.state::<Data>();
    let start = markdown::get(&d.db.lock().unwrap())?.1;
    let a = app.clone();
    let Some(dir) = tauri::async_runtime::spawn_blocking(move || folder::pick(&a, start)).await.map_err(|e| e.to_string())?? else { return Ok(false) };
    markdown::set(&d.db.lock().unwrap(), true, Some(&dir))?;
    Ok(true)
}

/// Also save your N earlier meetings: each one's file, in the background, one after another.
#[tauri::command]
fn markdown_backfill(app: AppHandle, d: tauri::State<Data>) -> Result<(), String> {
    markdown_each(app, markdown::earlier(&d.db.lock().unwrap())?);
    Ok(())
}

/// Brings meetings `ids`' files up to date in the background, one after another.
fn markdown_each(app: AppHandle, ids: Vec<i64>) {
    let Some(d) = app.try_state::<Data>() else { return };
    let db = d.db.clone();
    std::thread::spawn(move || {
        for id in ids {
            if let Err(e) = markdown::sync(&db, id) {
                eprintln!("meeting {id}: {e}");
            }
            let _ = app.emit("meeting-markdown", id);
        }
    });
}

/// Show in Finder on the folder.
#[tauri::command]
fn markdown_reveal(d: tauri::State<Data>) -> Result<(), String> {
    let dir = markdown::get(&d.db.lock().unwrap())?.1.ok_or("No folder is set.")?;
    std::process::Command::new("open").arg(&dir).spawn().map(drop).map_err(|e| format!("Couldn't open {dir}: {e}"))
}

/// The meeting page's note about its file: not saved and why, or left alone because the user edited it.
#[tauri::command]
fn markdown_note(d: tauri::State<Data>, id: i64) -> Result<Option<String>, String> {
    markdown::note(&d.db.lock().unwrap(), id)
}

/// Settings › General › Your coding agents: `{on}`, the switch that lets `myna mcp` answer.
#[tauri::command]
fn agents_read_get(d: tauri::State<Data>) -> Result<serde_json::Value, String> {
    let on = storage::read_switch(&d.db.lock().unwrap(), agent_read::ON, false).map_err(|e| format!("Couldn't read the setting: {e}"))?;
    Ok(serde_json::json!({ "on": on }))
}

/// The switch that lets `myna mcp` answer; it reads it on every call, so this takes effect at once.
#[tauri::command]
fn agents_read_set(d: tauri::State<Data>, on: bool) -> Result<(), String> {
    storage::write_switch(&d.db.lock().unwrap(), agent_read::ON, on).map_err(|e| format!("Couldn't save the setting: {e}"))
}

/// The `myna` link in `~/.local/bin` and the app's binary, or why they can't be found.
fn cli_paths() -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).filter(|h| h.is_absolute()).ok_or("Couldn't find your home folder.")?;
    // Canonical, as the skill's path is (ability.rs), so both name the same file.
    let bin = std::env::current_exe().and_then(std::fs::canonicalize).map_err(|e| format!("Couldn't find Myna's app file: {e}"))?;
    Ok((cli_link::link(&home), bin))
}

/// Settings › General › Command-line tool: `{installed}`, whether `~/.local/bin/myna` points at this app.
#[tauri::command]
fn cli_get() -> Result<serde_json::Value, String> {
    let (link, bin) = cli_paths()?;
    Ok(serde_json::json!({ "installed": cli_link::linked(&link, &bin) }))
}

/// Links `~/.local/bin/myna` to this app's binary (#475).
#[tauri::command]
fn cli_install() -> Result<(), String> {
    let (link, bin) = cli_paths()?;
    if let Some(why) = cli_link::refuse(&bin, cfg!(debug_assertions)) {
        return Err(why.into());
    }
    cli_link::install(&link, &bin)
}

/// Puts the last 3 meetings in the menu under "Recent", or takes the section out when there are none.
/// Follow-up's way to the windows and the menu.
struct Tauri(AppHandle);

impl follow_up::App for Tauri {
    fn emit(&self, event: &str, payload: serde_json::Value) {
        let _ = self.0.emit(event, payload);
    }
    fn recent(&self) {
        sync_recent(&self.0);
    }
}

/// `s` cut to `max` characters, the last one an ellipsis, so a long meeting name doesn't widen the menu.
fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.into() } else { s.chars().take(max - 1).collect::<String>().trim_end().to_owned() + "…" }
}

fn recent_label(title: &str, started: i64, now: i64) -> String {
    format!("{}  ·  {}", short(title, 28), meeting::when(started, now))
}

/// A "Recent" menu item's meeting id.
fn recent_id(item: &str) -> Option<i64> {
    item.strip_prefix("recent-")?.parse().ok()
}

fn sync_recent(app: &AppHandle) {
    let (Some(r), Some(d)) = (app.try_state::<Recent>(), app.try_state::<Data>()) else { return };
    // Read first: the menu calls wait on the main thread, which mustn't wait on this lock.
    let rows = meeting::list(&d.db.lock().unwrap()).unwrap_or_default();
    let mut shown = r.shown.lock().unwrap();
    for old in shown.drain(..) {
        let _ = r.menu.remove(&old);
    }
    if rows.is_empty() {
        return;
    }
    let now = now_ms();
    let mut items: Vec<tauri::menu::MenuItemKind<Wry>> = vec![];
    if let Ok(h) = MenuItemBuilder::with_id("recent", "Recent").enabled(false).build(app) {
        items.push(tauri::menu::MenuItemKind::MenuItem(h));
    }
    for m in rows.iter().take(3) {
        let label = recent_label(&m.title, m.started, now);
        if let Ok(i) = MenuItemBuilder::with_id(format!("recent-{}", m.id), label).build(app) {
            items.push(tauri::menu::MenuItemKind::MenuItem(i));
        }
    }
    if let Ok(s) = PredefinedMenuItem::separator(app) {
        items.push(tauri::menu::MenuItemKind::Predefined(s));
    }
    // Before "Open Myna", which the update item at the top doesn't move.
    let at = r.menu.items().ok().and_then(|i| i.iter().position(|x| x.id().as_ref() == "open")).unwrap_or(0);
    for (n, i) in items.iter().enumerate() {
        let _ = r.menu.insert(i, at + n);
    }
    *shown = items;
}

/// Puts "Start voice typing with cleanup" in the menu under "Start voice typing" while a Fast model is set, and takes it out when not.
/// Tauri menus can't hide an item, so it goes in and out like the update item.
fn sync_clean_item(app: &AppHandle) {
    let (Some(c), Some(d)) = (app.try_state::<CleanItem>(), app.try_state::<Data>()) else { return };
    // Read first: the menu calls wait on the main thread, which mustn't wait on this lock.
    let (fast, v) = {
        let db = d.db.lock().unwrap();
        (ai::route(&db, "fast").is_ok(), voice::get(&db).ok())
    };
    let shown = c.menu.get("dictate-clean").is_some();
    if fast && !shown {
        let after = c.menu.items().ok().and_then(|i| i.iter().position(|x| x.id().as_ref() == "dictate")).map_or(0, |i| i + 1);
        let _ = c.menu.insert(&c.item, after);
    } else if !fast && shown {
        let _ = c.menu.remove(&c.item);
    }
    if let Some(v) = v {
        let _ = c.item.set_accelerator(menu_key(v.clean.as_deref()));
        let _ = c.item.set_enabled(v.on);
    }
}

/// Does what the Shortcuts module said, one action at a time and in its order, on the one stream's thread (`fnkey::stream`).
fn act(app: &AppHandle, todo: Do) {
    match todo {
        Do::ToggleMeeting => toggle_meeting(app),
        Do::TellSettings { down } => {
            let _ = app.emit_to("settings", "voice-fn", down);
            let _ = app.emit_to("onboarding", "voice-fn", down);
        }
        // The hint only when macOS also says no: its answer can be stale either way.
        Do::NeedsInput if permissions::input() => {}
        d => {
            if let Some(s) = app.try_state::<Arc<Session>>() {
                s.run(d);
            }
        }
    }
}

fn open_window(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// The main window, from "Open Myna" and the Dock. Myna sits in the Dock only while it's open.
fn open_main(app: &AppHandle) {
    let _ = app.set_activation_policy(ActivationPolicy::Regular);
    open_window(app, "main");
}

/// Setup, in the Dock and in front like the main window, so a first launch from Finder can't miss it.
fn open_onboarding(app: &AppHandle) {
    let _ = app.set_activation_policy(ActivationPolicy::Regular);
    open_window(app, "onboarding");
}

/// Back to the menu bar only, once neither the main window nor setup is showing.
fn leave_dock(app: &AppHandle) {
    let open = |l| app.get_webview_window(l).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    if !open("main") && !open("onboarding") {
        let _ = app.set_activation_policy(ActivationPolicy::Accessory);
    }
}

/// The update pop-up, from About, the manual check, the notification and the menubar item.
/// Never on its own from an automatic check.
fn open_update(app: &AppHandle) {
    open_window(app, "update");
    let _ = app.emit_to("update", "update-open", ()); // the page moves focus to its main button
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![pill::pill_frame, dictation_fix, fix_take, debug_on, ai_get, ai_add, ai_remove, ai_order, ai_set, ai_models, ai_test, ai_test_draft, ai_decide_models, ai_decide_set, ai_decide, ai_log_list, ai_log_get, ai_log_clear, storage_status, storage_reveal, models_list, model_select, model_download, model_cancel, model_delete, model_add, permissions_state, permission_ask, stt_unload_get, stt_unload_set, pill_look_get, pill_look_set, look_get, look_set, glass_set, voice_get, voice_set, rules_get, rules_set, cleanup_get, cleanup_set, cleanup_spell, traces_list, traces_all, trace_get, trace_delete, traces_clear, history_keep_get, history_keep_set, feedback_set, fixes_get, fix_add, fix_dismiss, feedback_export, text_copy, agents_read_get, agents_read_set, cli_get, cli_install, markdown_get, markdown_set, markdown_pick, markdown_backfill, markdown_reveal, markdown_note, settings_open, voice_pause, meeting_get, meeting_set, meeting_text, segments_include, addon_get, addon_disconnect, addon_folder, meeting_retry, meeting_local, meeting_again, meeting_rename, folders_list, folder_create, folder_rename, folder_delete, meeting_move, folder_hint_dismiss, folder_suggest, folder_suggest_set, meeting_delete, meeting_audio, meeting_pause, meeting_stt_get, meeting_stt_offered, meeting_stt_unsaved, meeting_stt_local, meeting_stt_endpoint, meeting_stt_remove, meeting_stt_choose, meeting_stt_skip, meeting_stt_models, meeting_stt_test, meeting_open, meetings_list, meetings_search, meeting_page, speaker_rename, meeting_running, meeting_toggle, call_start, call_dismiss, call_keep, call_stop, call_resume, call_new, video_pick, video_change, video_later, summary_get, summary_pick, summary_delete, summary_edit, summary_run, summary_estimate, summary_model, chat_get, chat_clear, chat_model, chat_prefs_get, chat_prefs_set, chat_ask, summary_prefs_get, summary_prefs_set, title_prefs_get, title_prefs_set, summary_templates_get, summary_templates_set, transcript_prefs_get, transcript_prefs_set, globe_ok, globe_open, updates_get, updates_set, update_state, update_check, update_download, update_restart, update_cancel, update_open, open_link, onboarding_open, onboarding_done])
        .register_asynchronous_uri_scheme_protocol("meeting", meeting_audio_scheme)
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::Updates::default())
        .setup(|app| {
            app.set_activation_policy(ActivationPolicy::Accessory);

            // Dev builds keep their own database, so a migration tried in dev never locks the installed Myna out
            // ("written by a newer Myna"). Models stay shared: they're big, and their layout never changes.
            let base = app.path().data_dir()?;
            let dir = base.join(if cfg!(debug_assertions) { "Myna Dev" } else { "Myna" });
            if cfg!(debug_assertions) && let Err(e) = storage::seed(&base.join("Myna"), &dir) {
                eprintln!("{e}"); // dev starts empty instead
            }
            let models = base.join("Myna/models");
            let fresh = !dir.join("myna.sqlite").exists();
            let mut onboard = false;
            let status = match storage::open(&dir) {
                Ok(db) => {
                    onboard = storage::onboard(&db, fresh).unwrap_or_else(|e| {
                        eprintln!("onboarding: {e}");
                        false
                    });
                    let db = Arc::new(Mutex::new(db));
                    let world = Box::new(session::Mac(app.handle().clone()));
                    let tap_limit = std::time::Duration::from_secs(voice::TAP_LIMIT_SECS);
                    let second = std::time::Duration::from_secs(1);
                    let keys: Arc<dyn ai::Keys> = Arc::new(ai::Keychain);
                    download::sweep(&models); // before any download can start
                    if let Err(e) = trace::sweep(&db.lock().unwrap(), now_ms()) {
                        eprintln!("{e}");
                    }
                    app.manage(Session::new(world, db.clone(), keys.clone(), models.clone(), models::macos_major(), tap_limit, second));
                    let s = app.state::<Arc<Session>>().inner().clone();
                    // A few seconds after launch, off the main thread: the first key press finds the model loaded and warm (#482, Q4).
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(3));
                        s.launch_load();
                    });
                    let meetings = meeting::Meetings::new(db.clone(), dir.clone(), Box::new(meeting::Cpal), Box::new(meeting::Tap));
                    app.manage(follow_up::FollowUp::new(db.clone(), keys.clone(), Box::new(Tauri(app.handle().clone()))));
                    app.manage(MeetingSession::new(Box::new(meeting_session::Mac(app.handle().clone())), db.clone(), meetings, second, std::time::Duration::from_secs(10)));
                    let handle = app.handle().clone();
                    app.manage(Calls(Mutex::default(), Mutex::default()));
                    app.manage::<Video>(Arc::new(Mutex::new(window_video::Video::new(Box::new(window_video::Bridge)))));
                    app.manage(addon::Addon::new(db.clone(), addon::ORIGIN, &addon::PORTS, move |e| on_addon(&handle, e)));
                    let handle = app.handle().clone();
                    ai_log::on_append(move |s| {
                        let _ = handle.emit("ai-log", s);
                    });
                    app.manage(Data {
                        db,
                        dir: dir.clone(),
                        models_dir: models,
                        macos: models::macos_major(),
                        downloads: Default::default(),
                        keys,
                    });
                    // Markdown files a write failed for last time (a drive that was unplugged) get another try.
                    let failed = markdown::failed(&app.state::<Data>().db.lock().unwrap()).unwrap_or_default();
                    for id in failed {
                        markdown_sync(app.handle(), id);
                    }
                    let handle = app.handle().clone();
                    let (send, answers) = fnkey::stream();
                    app.manage(Shortcuts::new(Box::new(move || fnkey::watch(handle.clone())), send));
                    fnkey::answer(app.handle().clone(), answers);
                    if let Some(w) = app.get_webview_window("pill") {
                        pill::setup(&w);
                        let look = pill::look(&app.state::<Data>().db.lock().unwrap());
                        if let Ok(look) = look {
                            pill::place_on(app.handle(), look.place, pill::Which::Main);
                        }
                    }
                    if let Some(w) = app.get_webview_window("picker") {
                        pill::setup_picker(&w);
                    }
                    let l = look::get(&app.state::<Data>().db.lock().unwrap(), models::macos_major());
                    if let Ok(l) = l {
                        look::apply_native(&l.theme);
                        pill::remember(l);
                    }
                    Ok(dir.display().to_string())
                }
                Err(e) => Err(e),
            };
            let failed = status.is_err();
            app.manage(Storage(status));

            // A real NSMenu on both clicks: native look, highlight, keyboard and accessibility for free.
            // shortcut: Tauri menus have no section headers or badges; stories 04/05 build the NSMenu via objc2.
            let open_item = MenuItemBuilder::with_id("open", "Open Myna").build(app)?;
            let settings_item = MenuItemBuilder::with_id("settings", "Settings…").accelerator("Cmd+,").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit Myna").accelerator("Cmd+Q").build(app)?;
            // The shortcut and enabled state are set by sync_shortcut below.
            let voice_item = MenuItemBuilder::with_id("dictate", "Start voice typing").enabled(false).build(app)?;
            // Tauri menus have no section headers, so the section is the item and its note under it.
            let meet_item = MenuItemBuilder::with_id("meeting", "Start meeting notes").enabled(false).build(app)?;
            let meet_note = MenuItemBuilder::with_id("meeting-note", "Meeting notes are off. Turn them on in Settings.").enabled(false).build(app)?;
            let last_item = MenuItemBuilder::with_id("copy-last", "Copy last dictation").enabled(false).build(app)?;
            let menu = MenuBuilder::new(app).item(&voice_item).item(&last_item).separator().item(&meet_item).item(&meet_note).separator().item(&open_item).item(&settings_item).separator().item(&quit_item).build()?;
            app.manage(VoiceItem(voice_item));
            app.manage(LastItem(last_item));
            sync_last_item(app.handle());
            let meet_pause = MenuItemBuilder::with_id("meeting-pause", "Pause recording").build(app)?;
            app.manage(MeetItem { item: meet_item, note: meet_note, pause: meet_pause, menu: menu.clone() });
            // Not in the menu until a Fast model is set; sync_clean_item adds it.
            let clean_item = MenuItemBuilder::with_id("dictate-clean", "Start voice typing with cleanup").enabled(false).build(app)?;
            app.manage(CleanItem { item: clean_item, menu: menu.clone() });
            app.manage(Recent { menu: menu.clone(), shown: Default::default() });
            // Tauri menus can't hide an item, so the update item and its separator go in and out at the top.
            let (update_item, update_sep) = (MenuItemBuilder::with_id("update", "").build(app)?, PredefinedMenuItem::separator(app)?);
            let (h, m) = (app.handle().clone(), menu.clone());
            app.listen_any("update-state", move |_| {
                // Read first: the menu calls wait on the main thread, which mustn't wait on this lock.
                let label = update::menu_label(&h.state::<update::Updates>().state.lock().unwrap());
                match label {
                    Some(label) => {
                        let _ = update_item.set_text(label);
                        if m.get("update").is_none() {
                            let _ = m.insert_items(&[&update_item, &update_sep], 0);
                        }
                    }
                    None => {
                        let _ = m.remove(&update_item);
                        let _ = m.remove(&update_sep);
                    }
                }
            });
            let h = app.handle().clone();
            notify::setup(move || open_update(&h));
            TrayIconBuilder::with_id("myna")
                .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .icon_as_template(true)
                .tooltip("Myna")
                .menu(&menu)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "dictate" => app.state::<Arc<Session>>().toggle(false),
                    "dictate-clean" => app.state::<Arc<Session>>().toggle(true),
                    "copy-last" => {
                        if let Some(t) = app.try_state::<Data>().and_then(|d| last_dictation(&d.db.lock().unwrap())) {
                            dictation::copy(&t);
                        }
                    }
                    "meeting" => toggle_meeting(app),
                    "meeting-pause" => {
                        let app = app.clone(); // off the main thread: pausing updates this menu, which waits on it
                        std::thread::spawn(move || drop(app.state::<Arc<MeetingSession>>().toggle_pause()));
                    }
                    id if id.starts_with("recent-") => {
                        if let Some(id) = recent_id(id) {
                            meeting_open(app.clone(), id);
                        }
                    }
                    "open" => open_main(app),
                    "settings" => open_window(app, "settings"),
                    "update" => open_update(app),
                    "quit" => {
                        if let Some(s) = app.try_state::<Arc<MeetingSession>>() {
                            s.stop(); // saved, not cut off
                        }
                        app.exit(0)
                    }
                    _ => {}
                })
                .build(app)?;

            if !failed && let Err(e) = sync_shortcut(app.handle()) {
                eprintln!("dictation: {e}"); // Voice typing still shows the saved shortcut; picking it again says why
            }
            if !failed && let Err(e) = sync_meeting(app.handle()) {
                eprintln!("meeting notes: {e}");
            }
            // Meetings the app died or quit in the middle of: finish and write them up.
            if !failed {
                sync_recent(app.handle());
                app.state::<Arc<MeetingSession>>().resume();
                watch_calls(app.handle().clone());
                watch_mic_button(app.handle().clone());
                watch_video(app.handle().clone());
            }
            if failed {
                open_window(app.handle(), "settings"); // never fail silently: Settings shows the error
            } else {
                watch_updates(app.handle().clone());
                if onboard {
                    open_onboarding(app.handle());
                }
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing a window hides it; the app lives on in the menubar, and leaves the Dock with the main window.
            if let (WindowEvent::CloseRequested { api, .. }, "main" | "settings" | "update" | "onboarding") = (e, w.label()) {
                api.prevent_close();
                let _ = w.hide();
                if w.label() == "main" || w.label() == "onboarding" {
                    leave_dock(w.app_handle());
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running Myna")
        .run(|app, e| match e {
            // Clicking Myna in the Dock, or opening it again from Finder, while it runs.
            tauri::RunEvent::Reopen { .. } => open_main(app),
            // Quit mid-recording: the watcher never sees the recording end, so the apps whose accessibility Myna
            // turned up get it back here.
            tauri::RunEvent::Exit => {
                calls::mic_buttons_quit();
                if let Some(v) = app.try_state::<Video>() {
                    v.lock().unwrap().close(); // its last seconds are written, and it's closed
                }
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn long_meeting_names_are_cut_for_the_menu() {
        assert_eq!(short("Backend coding round: restaurant reservations", 28), "Backend coding round: resta…");
        assert_eq!(short("Standup", 28), "Standup");
        assert_eq!(short("आज की मीटिंग का सारांश और अगले कदम", 10), "आज की मीट…"); // by code point: a vowel sign at the cut may go, never left dangling
    }

    #[test]
    fn ranges_go_out_whole() {
        assert_eq!(byte_range("bytes=588-1171835", 100_000_000), Some((588, 1171835))); // bigger than the asset protocol's 1 MB
        assert_eq!(byte_range("bytes=0-", 10), Some((0, 9)));
        assert_eq!(byte_range("bytes=5-99", 10), Some((5, 9)));
        assert_eq!(byte_range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(byte_range("bytes=0-1, 4-5", 10), Some((0, 1)));
        assert_eq!(byte_range("bytes=10-", 10), None);
        assert_eq!(byte_range("bytes=-0", 10), None);
        assert_eq!(byte_range("bytes=0-0", 0), None);
        assert_eq!(byte_range("items=0-1", 10), None);
    }

    // Factory job 437 (#441): the command layer's own decisions. No test here builds the app, a window or a menu,
    // asks macOS for anything, or holds a database lock while calling code that takes it.

    fn db() -> (tempfile::TempDir, Connection) {
        let tmp = tempfile::tempdir().unwrap();
        let db = storage::open(tmp.path()).unwrap();
        (tmp, db)
    }

    fn model(id: &str) -> models::Model {
        models::Model { id: id.into(), name: format!("Model {id}"), files: vec![Default::default()], ..Default::default() }
    }

    #[test]
    fn the_last_dictation_is_the_newest_with_text() {
        let (_t, db) = db();
        assert_eq!(last_dictation(&db), None);
        db.execute_batch(
            "INSERT INTO trace(id, started, mode, audio_ms, outcome) VALUES (1, 100, 'hold', 1, 'pasted'), (2, 200, 'hold', 1, 'pasted'), (3, 300, 'hold', 1, 'empty');
             INSERT INTO step(trace, kind, text, ms) VALUES (1, 'speech-to-text', 'older', 1), (2, 'speech-to-text', 'heard', 1), (2, 'cleanup', 'Newest.', 1), (3, 'speech-to-text', '  ', 1);",
        )
        .unwrap();
        assert_eq!(last_dictation(&db).as_deref(), Some("Newest."));
    }

    #[test]
    fn model_events_carry_id_state_and_extra_fields() {
        assert_eq!(model_payload("p", "progress", json!({ "pct": 40 })), json!({ "id": "p", "state": "progress", "pct": 40 }));
        assert_eq!(model_payload("p", "done", json!(null)), json!({ "id": "p", "state": "done" }));
    }

    #[test]
    fn a_download_is_refused_with_the_reason() {
        let sys = models::System { language: None, installed: false };
        assert_eq!(find_model(&[model("a")], "b").unwrap_err(), "Unknown model b");
        assert!(downloadable(&model("a"), 15, &sys).is_ok());
        let nothing = models::Model { files: vec![], ..model("a") };
        assert_eq!(downloadable(&nothing, 15, &sys).unwrap_err(), "Model a can't be downloaded yet.");
        assert!(downloadable(&models::Model { sdk: true, ..nothing.clone() }, 15, &sys).is_ok());
        let new = models::Model { min_macos: 15, ..model("a") };
        assert_eq!(downloadable(&new, 14, &sys).unwrap_err(), "Model a: Needs macOS 15.");

        let (r1, r2, plain) = (models::Model { runtime: true, ..model("r1") }, models::Model { runtime: true, ..model("r2") }, model("p"));
        let all = [r1.clone(), r2.clone(), plain.clone()];
        let busy = |ids: &[&str]| ids.iter().map(|i| (i.to_string(), Arc::new(AtomicBool::new(false)))).collect::<HashMap<_, _>>();
        assert_eq!(runtime_clash(&all, &r1, &busy(&["r2"])).as_deref(), Some("Model r2 is downloading. Wait for it to finish."));
        assert_eq!(runtime_clash(&all, &r1, &busy(&["r1", "p"])), None);
        assert_eq!(runtime_clash(&all, &plain, &busy(&["r2"])), None);
    }

    #[test]
    fn a_downloading_model_is_not_deleted() {
        let all = [model("a")];
        let busy: HashMap<String, Arc<AtomicBool>> = [("a".to_string(), Arc::new(AtomicBool::new(false)))].into();
        assert_eq!(deletable(&all, "a", &busy).unwrap_err(), "Model a is downloading. Cancel it first.");
        assert_eq!(deletable(&all, "a", &HashMap::new()).unwrap().id, "a");
        assert_eq!(deletable(&all, "x", &HashMap::new()).unwrap_err(), "Unknown model x");
    }

    #[test]
    fn deleting_forgets_the_pick_and_an_added_model_leaves_the_list() {
        let (_t, db) = db();
        let added = json!([{ "id": "mine", "name": "Mine", "size": 1, "files": [], "engine": "whisper", "path": "/tmp/m.bin" }]).to_string();
        storage::write_text(&db, "custom_models", &added).unwrap();
        db.execute("INSERT INTO active_model(task, model_id) VALUES ('stt', 'mine'), ('diar', 'cat')", []).unwrap();
        let picked = |db: &Connection| db.query_row("SELECT count(*) FROM active_model", [], |r| r.get::<_, i64>(0)).unwrap();

        forget_model(&db, &model("cat")).unwrap(); // from the catalog: only the pick goes
        assert_eq!(picked(&db), 1);
        assert_eq!(models::customs(&db).unwrap().len(), 1);
        forget_model(&db, &models::Model { engine: "whisper".into(), ..model("mine") }).unwrap();
        assert_eq!(picked(&db), 0);
        assert!(models::customs(&db).unwrap().is_empty());
    }

    #[test]
    fn after_a_delete_the_task_says_its_active_model() {
        let task = |id: &'static str, models: &[&str], active: Option<&str>| models::Task { id, models: models.iter().map(|m| model(m)).collect(), active: active.map(String::from) };
        let tasks = || vec![task("stt", &["a", "b"], Some("b")), task("diar", &["d"], None), task("meeting_stt", &["a"], Some("a"))];
        assert_eq!(active_after(tasks(), "a", None).as_deref(), Some("b")); // the first task that lists it
        assert_eq!(active_after(tasks(), "a", Some("meeting_stt")).as_deref(), Some("a"));
        assert_eq!(active_after(tasks(), "d", None), None);
        assert_eq!(active_after(tasks(), "z", None), None);
    }

    #[test]
    fn switches_and_defaults() {
        assert!(!switch_on(None));
        assert!(!switch_on(Some("")));
        assert!(!switch_on(Some("0")));
        assert!(switch_on(Some("1")));
        assert!(switch_on(Some("yes")));
        assert!(!errors_only(None));
        assert!(errors_only(Some(true)));
        assert!(!errors_only(Some(false)));
        assert!(now_ms() > 1_700_000_000_000);
    }

    #[test]
    fn permission_ask_picks_one_action() {
        use permissions::Mic;
        assert_eq!(asks("mic", Mic::Ask), Asks::Mic);
        assert_eq!(asks("mic", Mic::Allowed), Asks::Pane("Privacy_Microphone"));
        assert_eq!(asks("mic", Mic::Denied), Asks::Pane("Privacy_Microphone"));
        assert_eq!(asks("audio", Mic::Ask), Asks::Audio);
        assert_eq!(asks("ax", Mic::Ask), Asks::Ax);
        assert_eq!(asks("input", Mic::Ask), Asks::Input);
        assert_eq!(asks("screen", Mic::Ask), Asks::Screen);
        assert_eq!(asks("anything", Mic::Denied), Asks::Ax);
    }

    #[test]
    fn keep_history_takes_only_its_choices() {
        for k in trace::KEEP {
            assert!(keep_ok(k).is_ok());
        }
        assert_eq!(keep_ok("never").unwrap_err(), "Keep history can't be never.");
    }

    #[test]
    fn keep_my_voice_changes_for_either_app() {
        let (_t, db) = db();
        let saved = meeting::get(&db).unwrap();
        let n = |teams, meet| meeting::Notes { keep_teams: teams, keep_meet: meet, ..saved.clone() };
        assert!(!keep_changed(&n(true, false), &n(true, false)));
        assert!(keep_changed(&n(true, false), &n(false, false)));
        assert!(keep_changed(&n(true, false), &n(true, true)));
    }

    #[test]
    fn small_choices() {
        assert_eq!(audio_mime(std::path::Path::new("/m/5/mix.m4a")), "audio/mp4");
        assert_eq!(audio_mime(std::path::Path::new("/m/5/mix.wav")), "audio/wav");
        assert_eq!(audio_mime(std::path::Path::new("/m/5/mix")), "audio/wav");
        assert_eq!(addon_status(&addon::AddonEvent::Connected), Some(true));
        assert_eq!(addon_status(&addon::AddonEvent::SelectorsChanged), Some(true));
        assert_eq!(addon_status(&addon::AddonEvent::Disconnected), Some(false));
        assert_eq!(addon_status(&addon::AddonEvent::CaptionsUnavailable), None);
        assert!(web_link("https://myna.app/notes").is_ok());
        assert!(web_link("http://localhost:1420").is_ok());
        assert_eq!(web_link("file:///etc/passwd").unwrap_err(), "file:///etc/passwd isn't a web link.");
        assert_eq!(menu_key(Some("Alt+Space")), Some("Alt+Space"));
        assert_eq!(menu_key(Some(voice::FN)), None);
        for k in ["Ctrl+Alt", "Alt", "LAlt", "Fn+KeyD"] {
            assert_eq!(menu_key(Some(k)), None, "AC77: {k}");
        }
        assert_eq!(menu_key(None), None);
        assert_eq!(meeting_note(true), "Records whichever app is using your microphone.");
        assert_eq!(meeting_note(false), "Meeting notes are off. Turn them on in Settings.");
        assert_eq!(recent_id("recent-42"), Some(42));
        assert_eq!(recent_id("recent-x"), None);
        assert_eq!(recent_id("open"), None);
        let now = 1_764_498_660_000;
        assert_eq!(recent_label("Backend coding round: restaurant reservations", now, now), format!("Backend coding round: resta…  ·  {}", meeting::when(now, now)));
    }

    #[test]
    fn included_lines_find_their_meeting() {
        let (_t, db) = db();
        db.execute_batch(
            "INSERT INTO meeting(id, started, state) VALUES (7, 1, 'done');
             INSERT INTO segment(id, meeting, start_ms, end_ms, speaker, text) VALUES (70, 7, 0, 1, 'Me', 'hi');",
        )
        .unwrap();
        assert_eq!(meeting_of(&db, &[70, 71]), Some(7));
        assert_eq!(meeting_of(&db, &[99]), None);
        assert_eq!(meeting_of(&db, &[]), None);
    }
}
