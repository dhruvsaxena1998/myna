//! The Meeting session: one meeting recording from shortcut to write-up, and what the add-on reports during it.
//! It owns the app's `Meetings` and reaches the Mac only through `World`, so tests drive it with a fake.

use crate::addon::{AddonEvent, MuteState, Site};
use crate::meeting::{self, Meetings, Stt, Voices};
use crate::stt::{self, Transcriber};
use crate::permissions::Mic;
use crate::{notify, now_ms, permissions, pill};
use rusqlite::Connection;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Everything the session needs from the Mac. It is also meeting notes' speech and voices.
pub trait World: Stt + Voices + 'static {
    fn mic(&self) -> Mic;
    /// Shows macOS's mic pop-up and waits for the answer.
    fn ask_mic(&self);
    /// System Audio is denied, so Myna can't hear the other people.
    fn audio_denied(&self) -> bool;
    fn notify(&self, title: &str, body: &str);
    /// The recording pill with its start time, mic word and the words for it, or hidden when `started` is none.
    fn pill(&self, started: Option<i64>, mic: Option<&str>, words: Option<&str>);
    /// A warning over the pill.
    fn pill_warning(&self, title: &str, hint: &str);
    /// Moves the pill to "bottom", "top-right", ... where the user set it.
    fn place(&self, place: String);
    /// The menu item and the tray title for a running meeting.
    fn menu_running(&self, clock: &str, note: &str, paused: bool);
    /// The menu bar icon while recording, and the hidden recording pill: their wave follows the mic's loudness, 0 to 1.
    fn menu_wave(&self, level: f32);
    /// The menu item, its note and the tray title for no meeting.
    fn menu_idle(&self);
    /// `meeting-running`: the live card, or none.
    fn running(&self, card: Option<serde_json::Value>);
    /// `meeting-notes`: how a write-up is going.
    fn notes(&self, id: i64, state: &str, progress: f32, error: Option<&str>);
    /// Tells the browser add-on to stop capturing the tab, if it's there.
    fn stop_tab(&self);
    /// Refreshes "Recent" in the menu.
    fn recent(&self);
    /// The transcript is done: meeting notes' own model is freed, and voice typing's may be after the idle time.
    fn idle(&self);
    /// Meeting `id` is transcribed: its follow-up (cleanup, title, Summary) runs now, in the background.
    fn follow_up(&self, id: i64);
    /// `meeting-echo`: checking meeting `id`, recorded before echo handling, left lines out.
    fn echo_checked(&self, id: i64);
    /// Where AI providers' keys are, for meeting speech-to-text on an Endpoint.
    fn keys(&self) -> &dyn crate::ai::Keys;
    /// `meeting-stt-ask`: the pill asks Local or the saved Endpoint for a stopped meeting, `{ id, at, default, name, off }`;
    /// none ends the question.
    fn ask(&self, choice: Option<serde_json::Value>);
    /// `meeting-stt-unsaved`: meeting `id`'s pick on the pill couldn't be kept, so its page says why.
    fn pick_unsaved(&self, id: i64, why: &str);
}

pub struct MeetingSession {
    world: Box<dyn World>,
    db: Arc<Mutex<Connection>>,
    meetings: Meetings,
    /// The menu clock refreshes this often while a meeting runs.
    tick: Duration,
    /// How long the pill asks Local or the saved Endpoint before the setting for new meetings writes the meeting up.
    countdown: Duration,
    /// The stopped meeting the pill is asking about: at most one.
    pending: Mutex<Option<Pending>>,
    /// Picks on the pill the database refused, with the meeting's start, by meeting, until a write-up saves them (Q24).
    /// A copy of each is in the file beside the meeting's recording, for a launch.
    unsaved: Mutex<std::collections::HashMap<i64, (stt::Pick, i64)>>,
    /// The page's note for each write-up running with an unsaved pick, for a main window that opens after it was said.
    notes: Mutex<std::collections::HashMap<i64, String>>,
    /// The app whose mic button was last read during this recording; None until one is read.
    call_app: Mutex<Option<String>>,
    /// The call ended and the recording goes on: the words for the mic say so until a button is read again.
    after_call: AtomicBool,
}

/// What a write-up transcribes with.
enum With {
    /// The meeting's pick on the pill, else the setting for new meetings.
    Own,
    /// A pick on the pill, resolved on the write-up's thread (it reads the Keychain).
    Pick(stt::Pick),
    Ready(Transcriber),
}

/// A meeting waiting for a pick on the pill, with the saved Endpoint as it was at the stop, so a pick uses the one the
/// pill named.
struct Pending {
    id: i64,
    /// The meeting's start, which its pick file names (Q34).
    started: i64,
    /// The saved Endpoint's provider and model; none when only Write up and Skip were offered.
    endpoint: Option<(i64, String)>,
}

impl MeetingSession {
    pub fn new(world: Box<dyn World>, db: Arc<Mutex<Connection>>, meetings: Meetings, tick: Duration, countdown: Duration) -> Arc<Self> {
        Arc::new(MeetingSession { world, db, meetings, tick, countdown, pending: Mutex::new(None), unsaved: Mutex::default(), notes: Mutex::default(), call_app: Mutex::default(), after_call: AtomicBool::new(false) })
    }

    /// The shortcut, the menu item or the Meetings list: start, or stop if recording.
    pub fn toggle(self: &Arc<Self>) {
        if self.meetings.running().is_some() {
            self.stop();
        } else {
            self.start();
        }
    }

    pub fn start(self: &Arc<Self>) {
        if !meeting::get(&self.db.lock().unwrap()).is_ok_and(|n| n.on) {
            return;
        }
        if self.world.mic() == Mic::Ask {
            self.world.ask_mic(); // macOS's pop-up, answered before this goes on
        }
        match self.world.mic() {
            Mic::Allowed => {}
            Mic::Ask => return,
            Mic::Denied => return self.world.notify("Needs the Microphone", pill::ALLOW),
        }
        // The pill first: opening the mic and the call's audio can take seconds.
        if let Ok(look) = pill::look(&self.db.lock().unwrap()) {
            self.world.place(look.place);
        }
        let now = now_ms();
        *self.call_app.lock().unwrap() = None; // read again for this meeting
        self.after_call.store(false, Ordering::Relaxed);
        self.world.pill(Some(now), mic_word(self.meetings.muted()), Some(&self.mic_words()));
        let id = match self.meetings.start(now) {
            Ok(id) => id,
            Err(e) => {
                self.world.pill(None, None, None);
                return self.world.notify("Couldn’t start meeting notes", &e);
            }
        };
        self.show_running();
        let (this, that) = (self.clone(), self.clone());
        std::thread::spawn(move || this.clock(id));
        std::thread::spawn(move || that.wave(id));
    }

    /// Until meeting `id` ends: the menu bar icon's wave, about 8 times a second.
    fn wave(&self, id: i64) {
        while self.meetings.running().is_some_and(|(i, _)| i == id) {
            self.world.menu_wave(self.meetings.level());
            std::thread::sleep(Duration::from_millis(125));
        }
    }

    /// Start notes on a detected call: starts, and names the meeting after the call's app.
    pub fn start_from(self: &Arc<Self>, source: &str) {
        if self.meetings.running().is_none() {
            self.start();
        }
        let Some((id, _)) = self.meetings.running() else {
            // The offer is gone by now, and a notification may not show, so the pill says it.
            let hint = if self.world.mic() == Mic::Allowed { "Try the shortcut or the menu" } else { "Allow Microphone in Settings" };
            return self.world.pill_warning("Couldn’t start notes", hint);
        };
        let _ = self.db.lock().unwrap().execute("UPDATE meeting SET source_app = ?1 WHERE id = ?2", (source, id));
        self.show_running();
    }

    pub fn recording(&self) -> bool {
        self.meetings.running().is_some()
    }

    /// The meeting recording now, if any.
    pub fn meeting_id(&self) -> Option<i64> {
        self.meetings.running().map(|(id, _)| id)
    }

    /// Until meeting `id` ends: the menu clock, and the warning, said once per meeting over the pill.
    fn clock(&self, id: i64) {
        let mut warned = false;
        let mut warn = || {
            if !std::mem::replace(&mut warned, true) {
                self.world.pill_warning("Can’t hear the call", "Allow System Audio in Settings");
            }
        };
        if self.world.audio_denied() {
            warn();
        }
        loop {
            std::thread::sleep(self.tick);
            let running = self.meetings.running();
            if running.is_none_or(|(i, _)| i != id) {
                break;
            }
            self.show_menu(running.unwrap().1);
            if self.meetings.deaf() {
                warn();
            }
        }
    }

    /// Stops the recording, keeps it, and starts writing it up, or asks the pill what with first.
    pub fn stop(self: &Arc<Self>) {
        self.world.stop_tab();
        let stopped = self.meetings.stop().unwrap_or_else(|e| {
            self.world.notify("Couldn’t save the recording", &e);
            None
        });
        self.world.menu_idle();
        self.world.running(None);
        self.world.pill(None, None, None);
        if let Some((id, started)) = stopped {
            self.ask(id, started);
        }
    }

    /// With a saved Endpoint, or Settings' Ask before writing up on with the Local setting, the pill asks how to write
    /// up meeting `id` (started at `started`), with Skip when that setting is on, and the setting for new meetings writes it up when
    /// the countdown ends; else it is written up at once. An earlier meeting still being asked about is written up
    /// with the setting now.
    fn ask(self: &Arc<Self>, id: i64, started: i64) {
        let offer = {
            let db = self.db.lock().unwrap();
            let skip = meeting::get(&db).is_ok_and(|n| n.ask_write_up);
            let saved = stt::saved(&db);
            let endpoint = match saved {
                Ok(stt::Pick::NotSet) | Err(_) => None,
                Ok(_) => stt::offer(&db).ok().flatten(),
            };
            let default = if matches!(saved, Ok(stt::Pick::Endpoint { .. })) { "endpoint" } else { "local" };
            // Without an Endpoint to offer, only a Local setting is asked about, so Now is what the countdown runs.
            let local = matches!(saved, Ok(stt::Pick::Local { .. }));
            (endpoint.is_some() || (skip && local)).then_some((default, endpoint, skip))
        };
        let at = now_ms() + self.countdown.as_millis() as i64;
        let earlier = {
            // The pill is told under this lock, so two stops at once can't leave it showing the meeting that lost.
            let mut pending = self.pending.lock().unwrap();
            match &offer {
                Some((default, endpoint, skip)) => {
                    let (name, off) = endpoint.as_ref().map(|(r, _)| (r.name.clone(), crate::ai::off_device(&r.url))).unzip();
                    self.world.ask(Some(serde_json::json!({ "id": id, "at": at, "default": default, "name": name, "off": off, "skip": skip })));
                    pending.replace(Pending { id, started, endpoint: endpoint.as_ref().map(|(r, model)| (r.id, model.clone())) })
                }
                None => self.end(&mut pending),
            }
        };
        if let Some(p) = earlier {
            self.write_up(p.id, With::Own, true);
        }
        if offer.is_none() {
            return self.write_up(id, With::Own, true);
        }
        let this = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(this.countdown);
            if this.take(id).is_some() {
                this.write_up(id, With::Own, true);
            }
        });
    }

    /// A call was detected: the pill's question ends now, so it can offer Start notes, and the setting for new meetings
    /// writes the meeting up.
    pub fn give_way(self: &Arc<Self>) {
        if let Some(p) = self.end(&mut self.pending.lock().unwrap()) {
            self.write_up(p.id, With::Own, true);
        }
    }

    /// The pending question, if it is still meeting `id`'s; the pill is told it's over.
    fn take(&self, id: i64) -> Option<Pending> {
        let mut pending = self.pending.lock().unwrap();
        if pending.as_ref().is_none_or(|p| p.id != id) {
            return None;
        }
        self.end(&mut pending)
    }

    /// Ends the pill's question, if one is showing. Called with the `pending` lock held, so the pill and the main window
    /// are told under it, and a newer meeting's question is never cleared by it (P6).
    fn end(&self, pending: &mut Option<Pending>) -> Option<Pending> {
        pending.take().inspect(|_| self.world.ask(None))
    }

    /// A click on the pill's Local (`endpoint` false) or the saved Endpoint for meeting `id`: written up with it, and kept
    /// with the meeting, so Try again and a launch use it too. A pick the database refuses still decides this write-up.
    pub fn choose(self: &Arc<Self>, id: i64, endpoint: bool) -> Result<(), String> {
        let p = self.take(id).ok_or("That meeting is already being written up.")?;
        let pick = match p.endpoint.filter(|_| endpoint) {
            Some((provider, model)) => stt::Pick::Endpoint { provider, model },
            None => stt::Pick::Local { model: None },
        };
        let _ = self.save_pick(&self.db.lock().unwrap(), id, &pick, p.started, false); // never an error: it goes on
        self.write_up(id, With::Pick(pick), true);
        Ok(())
    }

    /// Skip on the pill: meeting `id` keeps its recording and isn't written up; its page offers Write up (Try again).
    /// Saved under the question's lock, so the countdown can't write it up meanwhile; a save that fails leaves the
    /// question up, since a meeting left `recorded` is written up at the next launch (P5). The 48 kHz copy stays as it
    /// is: the write-up compacts it, and a second compaction here could run beside that one.
    pub fn skip(self: &Arc<Self>, id: i64) -> Result<(), String> {
        let mut pending = self.pending.lock().unwrap();
        if pending.as_ref().is_none_or(|p| p.id != id) {
            return Err("That meeting is already being written up.".into());
        }
        self.meetings.fail(id, meeting::SKIPPED)?;
        self.end(&mut pending);
        drop(pending);
        self.world.recent();
        Ok(())
    }

    /// Meeting `id`'s pick that the database refused, with its start: in memory, else in the file beside its
    /// recording, which a launch reads (`Meetings::file_pick`). Read under the lock `db` comes from, which the pick's
    /// setter holds, so it finds the pick before a change or after it (C71).
    fn unsaved(&self, db: &Connection, id: i64) -> Result<Option<(stt::Pick, i64)>, String> {
        if let Some(p) = self.unsaved.lock().unwrap().get(&id) {
            return Ok(Some(p.clone()));
        }
        self.meetings.file_pick(db, id)
    }

    /// Sets meeting `id`'s pick, for a click on the pill, Transcribe again and a write-up saving a refused pick (Q40,
    /// Q42). Called under the database lock `db` comes from, so two never overlap. The file beside the recording first,
    /// since it outranks the column; then the column; then the file goes. Whichever step fails, the file, the column
    /// and memory name the old pick or the new one, never none. `or_stop`: a file that can't be written changes
    /// nothing and is the error (Transcribe again); otherwise the column and memory still take the pick, since the
    /// meeting has no older pick a file could bring back and its write-up must run (AC85).
    fn save_pick(&self, db: &Connection, id: i64, pick: &stt::Pick, started: i64, or_stop: bool) -> Result<(), String> {
        let filed = self.meetings.keep_pick_file(id, pick, started).map_err(|e| format!("Couldn't save this meeting's pick: {e}"));
        if or_stop {
            filed.clone()?;
        }
        let e = match stt::keep(db, id, Some(pick)) {
            Ok(()) => {
                match std::fs::remove_file(self.meetings.pick_file(id)) {
                    // Harmless: the file names the pick the column has.
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => eprintln!("meeting {id}: the pick file stays: {e}"),
                    _ => {}
                }
                self.unsaved.lock().unwrap().remove(&id);
                return Ok(());
            }
            Err(e) => e,
        };
        self.unsaved.lock().unwrap().insert(id, (pick.clone(), started));
        if let Err(f) = filed {
            eprintln!("meeting {id}: the pick isn't beside the recording either, so a relaunch loses it: {f}");
        }
        let name = match pick {
            stt::Pick::Endpoint { provider, .. } => crate::ai::find(db, *provider).map_or_else(|_| "the Endpoint".into(), |r| r.name),
            _ => "Local".into(),
        };
        let note = format!("Your pick ({name}) couldn’t be saved: {e}. Myna still uses it for this meeting.");
        self.world.pick_unsaved(id, &note);
        self.notes.lock().unwrap().insert(id, note);
        Ok(())
    }

    /// The notes of the write-ups running with a pick that couldn't be saved, by meeting: the main window reads them
    /// when it loads, since one a launch said went before it listened (AC75).
    pub fn unsaved_notes(&self) -> std::collections::HashMap<i64, String> {
        self.notes.lock().unwrap().clone()
    }

    /// Try again on a meeting whose notes failed.
    pub fn retry(self: &Arc<Self>, id: i64) -> Result<(), String> {
        if !self.meetings.failed(id) {
            return Err("That meeting isn't waiting to be tried again.".into());
        }
        self.write_up(id, With::Own, true);
        Ok(())
    }

    /// Transcribe locally, on a meeting an Endpoint left incomplete: keeps the chunks it did.
    pub fn retry_local(self: &Arc<Self>, id: i64) -> Result<(), String> {
        if !self.meetings.failed(id) {
            return Err("That meeting isn't waiting to be tried again.".into());
        }
        self.write_up(id, With::Ready(Transcriber::Local(None)), true);
        Ok(())
    }

    /// Transcribe again, on a written-up meeting: through `pick`, from scratch, and kept as the meeting's pick, so a
    /// Try again or a launch after it uses it too (Q40); the setting for new meetings stays. The lines are replaced, so
    /// speaker names and cleanup are redone; Summary versions are kept.
    pub fn again(self: &Arc<Self>, id: i64, pick: &stt::Pick) -> Result<(), String> {
        self.meetings.settled(id)?;
        let db = self.db.lock().unwrap();
        let t = stt::resolve(&db, self.world.keys(), Some(pick))?;
        let started = meeting::started(&db, id)?;
        self.save_pick(&db, id, pick, started, true)?;
        drop(db);
        self.write_up(id, With::Ready(t), false);
        Ok(())
    }

    /// Play on a meeting's page: where its mixed audio is.
    pub fn audio(&self, id: i64) -> Result<std::path::PathBuf, String> {
        self.meetings.audio(id)
    }

    /// The meeting recording now, for its window video.
    pub fn filmed(&self) -> Option<crate::window_video::Meeting> {
        self.meetings.filmed()
    }

    /// Meeting `id`'s window video, if it has one.
    pub fn video_file(&self, id: i64) -> Option<std::path::PathBuf> {
        self.meetings.video_file(id)
    }

    /// Rename on the Meetings list; "Recent" in the menu shows the new name.
    pub fn rename(&self, id: i64, title: &str) -> Result<(), String> {
        self.meetings.rename(id, title)?;
        self.world.recent();
        Ok(())
    }

    /// Delete (one meeting) and Clear all (`id` none) on the Meetings list.
    pub fn delete(&self, id: Option<i64>) -> Result<(), String> {
        let deleted = self.meetings.delete(id)?;
        // Exactly those: a meeting started meanwhile may already have one of their ids (C44).
        self.unsaved.lock().unwrap().retain(|m, _| !deleted.contains(m));
        self.world.recent();
        Ok(())
    }

    /// At launch: finishes and writes up the meetings the app died or quit in the middle of, then checks the ones
    /// written up before echo handling, newest first, one at a time (a write-up goes first).
    pub fn resume(self: &Arc<Self>) {
        for id in self.meetings.unfinished() {
            self.write_up(id, With::Own, true);
        }
        let this = self.clone();
        std::thread::spawn(move || this.check_echo());
    }

    fn check_echo(&self) {
        for id in self.meetings.unchecked() {
            match self.meetings.check_echo(id) {
                Ok(true) => self.world.echo_checked(id),
                Ok(false) => {}
                Err(e) => eprintln!("meeting {id}: {e}"),
            }
        }
    }

    /// The live card: `{ id, started, source, mic, words }`, or none when not recording.
    pub fn running(&self) -> Option<serde_json::Value> {
        let (id, started) = self.meetings.running()?;
        let source: Option<String> = self.db.lock().unwrap().query_row("SELECT source_app FROM meeting WHERE id = ?1", [id], |r| r.get(0)).ok().flatten();
        Some(serde_json::json!({ "id": id, "started": started, "source": source, "mic": self.mic_word(), "words": self.mic_words() }))
    }

    /// The call page's mute button changed: the timeline, then the menu, pill and live card.
    pub fn mute(&self, state: MuteState, site: Site, at: i64) {
        self.meetings.mute(state, site, at, now_ms());
        self.show_running();
    }

    /// The add-on dropped: Myna can't see the button anymore.
    pub fn dropped(&self) {
        self.mute(MuteState::Unknown, self.meetings.site(), now_ms());
    }

    /// The call app's mic button says muted or live during meeting `id`, read from `app`: the mic records silence
    /// while muted. Nothing when `id` isn't the meeting recording.
    pub fn call_mute(&self, id: i64, muted: bool, app: &str) {
        let same = self.meetings.call_muted() == muted && self.call_app.lock().unwrap().as_deref() == Some(app);
        if !same && self.meetings.call_mute(id, muted) {
            *self.call_app.lock().unwrap() = Some(app.into());
            self.after_call.store(false, Ordering::Relaxed);
            self.show_running();
        }
    }

    /// The call ended and the pill asks: nothing is recorded until the answer.
    pub fn hold(&self) {
        if self.meetings.hold(true) {
            self.show_running();
        }
    }

    /// The recording goes on with its call, with the mic as the call last had it.
    pub fn back_in_call(&self) {
        let (held, after) = (self.meetings.held(), self.after_call.swap(false, Ordering::Relaxed));
        if (held || after) && self.meetings.hold(false) {
            self.show_running();
        }
    }

    /// The recording goes on with a new call whose mute can't be read: the last call's mute is over.
    pub fn in_another_call(&self) {
        self.forget_mute();
        self.back_in_call();
    }

    /// The last call's mute is over, and nothing says the next one's.
    pub fn forget_mute(&self) {
        let Some(id) = self.meeting_id() else { return };
        if self.call_app.lock().unwrap().take().is_some() {
            self.meetings.call_mute(id, false);
            self.show_running();
        }
    }

    /// The call ended and the recording goes on: the mic is live, whatever the call's button said last. Only
    /// the mic is recorded from here: no other call is part of this meeting.
    pub fn after_call(&self) {
        let Some(id) = self.meeting_id() else { return };
        self.meetings.alone();
        self.meetings.hold(false);
        self.meetings.call_mute(id, false);
        *self.call_app.lock().unwrap() = None;
        self.after_call.store(true, Ordering::Relaxed);
        self.show_running();
    }

    fn mic_words(&self) -> String {
        if self.meetings.paused() {
            return "Paused".into();
        }
        if self.meetings.held() {
            return "Call ended · not recording".into();
        }
        if self.after_call.load(Ordering::Relaxed) {
            return "Call ended · mic live".into();
        }
        match self.call_app.lock().unwrap().as_deref() {
            Some(app) if self.meetings.call_muted() => format!("Muted in {app}"),
            Some(app) => format!("Mic live in {app}"),
            None => mic_words(self.meetings.muted(), self.meetings.site()),
        }
    }

    /// The mic for the pill and the live card: "paused" from the pill, else "live" or "muted" as the call app's button
    /// or the add-on says.
    fn mic_word(&self) -> Option<&'static str> {
        if self.meetings.paused() {
            Some("paused")
        } else if self.meetings.held() {
            Some("muted")
        } else if self.after_call.load(Ordering::Relaxed) {
            Some("live")
        } else if self.call_app.lock().unwrap().is_some() {
            mic_word(Some(self.meetings.call_muted()))
        } else {
            mic_word(self.meetings.muted())
        }
    }

    /// Pause or Resume in the menu bar menu: whichever it isn't.
    pub fn toggle_pause(&self) -> Result<(), String> {
        self.pause(!self.meetings.paused())
    }

    /// Pause and Resume on the recording pill, the menu and the live card: they all say so.
    pub fn pause(&self, on: bool) -> Result<(), String> {
        if !self.meetings.pause(on) {
            return Err("Nothing is recording.".into());
        }
        self.show_running();
        Ok(())
    }

    /// What the add-on reports. Mute and a drop go to the timeline, then the menu, pill and live card; captions are kept
    /// on the meeting for naming its voices; the call tab's sound starts a meeting if none is recording.
    pub fn addon(self: &Arc<Self>, e: AddonEvent) {
        use AddonEvent as E;
        match e {
            E::Connected | E::SelectorsChanged => {}
            E::Disconnected => self.dropped(),
            E::Mute { state, at, site } => self.mute(state, site, at),
            E::Caption { name, at, text } => self.meetings.caption(&name, at, text.as_deref(), now_ms()),
            E::CaptionsUnavailable => self.meetings.captions_unavailable(),
            E::TabAudio { at, ts, samples } => self.meetings.tab_audio(at, ts, &samples),
            E::TabStop => self.meetings.tab_stop(),
            E::TabStart { site } => {
                if self.meetings.running().is_none() {
                    self.start();
                }
                let source = if site == Site::Other { "Chrome tab".into() } else { format!("{} (Chrome tab)", site.name()) };
                if self.meetings.tab_start(&source) {
                    self.show_running();
                }
            }
        }
    }

    /// Makes the menu, the live card and the pill agree with the meeting that's recording; nothing when none is.
    fn show_running(&self) {
        let Some((_, started)) = self.meetings.running() else { return };
        crate::meeting::probe(|| format!("mic at {}: {}", now_ms(), self.mic_words()));
        self.show_menu(started);
        self.world.running(self.running());
        self.world.pill(Some(started), self.mic_word(), Some(&self.mic_words()));
    }

    fn show_menu(&self, started: i64) {
        // The note says how the mic is while recording; the idle menu puts the usual words back.
        self.world.menu_running(&meeting::clock(now_ms() - started), &self.mic_words(), self.meetings.paused());
    }

    /// Writes up meeting `id` on its own thread, saying how it goes with `meeting-notes`: "transcribing" with progress
    /// 0 to 1, then "done" or "failed" with the reason. A pick is resolved on that thread (it reads the
    /// Keychain); a pick that can't be used, or can't be read, fails the write-up with why, never falling back to the
    /// setting. For the meeting's own pick, one the database refused earlier comes first, and is saved again; when
    /// that can't be read, nothing is transcribed (Q26).
    /// `keep_done`: chunks an Endpoint already did are kept, not redone.
    fn write_up(self: &Arc<Self>, id: i64, with: With, keep_done: bool) {
        let this = self.clone();
        std::thread::spawn(move || {
            let w = &*this.world;
            let with = match with {
                With::Ready(t) => Ok(t),
                with => {
                    let db = this.db.lock().unwrap();
                    let own = match with {
                        With::Pick(p) => Ok(Some(p)),
                        _ => this.unsaved(&db, id).map(|own| {
                            own.map(|(p, started)| {
                                let _ = this.save_pick(&db, id, &p, started, false); // never an error: it goes on
                                p
                            })
                        }),
                    };
                    own.map(|own| {
                        let pick = own.map_or_else(|| stt::picked(&db, id), |p| Ok(Some(p)));
                        pick.and_then(|p| stt::resolve(&db, w.keys(), p.as_ref())).unwrap_or_else(Transcriber::Unavailable)
                    })
                }
            };
            let done = match with {
                Ok(with) => {
                    if let Transcriber::Endpoint(e) = &with {
                        // Before "transcribing" is said, so the meeting page shows where its audio goes while it runs.
                        let json = serde_json::json!({ "provider": e.provider, "model": e.model, "off": e.off }).to_string();
                        let _ = this.db.lock().unwrap().execute("UPDATE meeting SET stt = ?1 WHERE id = ?2", (json, id));
                    }
                    w.notes(id, "transcribing", 0.0, None);
                    this.meetings.transcribe(id, w, w, &with, keep_done, &mut |p| w.notes(id, "transcribing", p, None))
                }
                // The meeting's pick can't be read, or the meeting can't: nothing is transcribed.
                Err(e) => Err(this.meetings.fail(id, &e).err().unwrap_or(e)),
            };
            this.notes.lock().unwrap().remove(&id); // before the page hears it ended, so a page that loads later has no note
            w.idle(); // frees the meeting slot: this transcript is done (#482)
            match done {
                Ok(()) => {
                    w.notes(id, "done", 1.0, None);
                    w.recent(); // before cleanup, which can take minutes on a local model
                    w.follow_up(id);
                }
                Err(e) => {
                    w.notes(id, "failed", 0.0, Some(&e));
                    w.recent();
                }
            }
            // Play made from the 48 kHz copy while it's still whole, then the copy kept as AAC.
            if let Err(e) = this.meetings.audio(id).and_then(|_| this.meetings.compact(id)) {
                eprintln!("meeting {id}: {e}");
            }
        });
    }
}

/// The `meeting-notes` payload. `unread_pick`: Try again can't work, so the pill offers Open, where Transcribe again
/// is (AC84); a listener that doesn't know the field is unchanged.
fn notes_payload(id: i64, state: &str, progress: f32, error: Option<&str>) -> serde_json::Value {
    let unread_pick = error.is_some_and(|e| e.starts_with(meeting::UNREAD_PICK));
    serde_json::json!({ "id": id, "state": state, "progress": progress, "error": error, "unread_pick": unread_pick })
}

/// `mic`: "live" or "muted" while the add-on mirrors the mute button, else null.
fn mic_word(muted: Option<bool>) -> Option<&'static str> {
    muted.map(|m| if m { "muted" } else { "live" })
}

/// The words for the mic while recording, on the menu, the pill and the live card.
fn mic_words(muted: Option<bool>, site: Site) -> String {
    match muted {
        Some(true) => format!("Muted · mirrored from {}", site.name()),
        Some(false) => format!("Mic live · mirrored from {}", site.name()),
        None => "Mic live".into(),
    }
}

/// The real Mac: the app's permissions, notifications, pill, menu and windows.
pub struct Mac(pub AppHandle);

/// Whether the menu bar icon is in its recording look; only touched on the main thread.
static RECORDING: AtomicBool = AtomicBool::new(false);
/// The wave frame in the menu bar (dark * 5 + bar), so an unchanged level isn't redrawn; NO_FRAME once the icon is put back.
static SHOWN: AtomicUsize = AtomicUsize::new(NO_FRAME);
const NO_FRAME: usize = usize::MAX;

/// Whether the menu bar the icon sits in is dark (it follows the wallpaper, not just the system appearance).
fn menu_bar_dark(item: Option<objc2::rc::Retained<objc2_app_kit::NSStatusItem>>) -> bool {
    use objc2_app_kit::NSAppearanceCustomization;
    let Some(mtm) = objc2::MainThreadMarker::new() else { return false };
    item.and_then(|i| i.button(mtm)).is_some_and(|b| b.effectiveAppearance().name().to_string().contains("Dark"))
}

impl Stt for Mac {
    fn transcribe(&self, audio: &[f32], model: Option<&str>) -> Result<Vec<crate::runtime::Segment>, String> {
        self.0.state::<Arc<crate::session::Session>>().transcribe(audio, model)
    }
    fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
        crate::session::World::speech_check(&crate::session::Mac(self.0.clone()))(audio)
    }
}

impl Voices for Mac {
    fn diarize(&self, audio: &[f32]) -> Result<Vec<crate::runtime::Turn>, String> {
        self.0.state::<Arc<crate::session::Session>>().diarize(audio)
    }
}

impl World for Mac {
    fn mic(&self) -> Mic {
        permissions::mic()
    }
    fn ask_mic(&self) {
        permissions::ask_mic()
    }
    fn audio_denied(&self) -> bool {
        permissions::audio() == permissions::Audio::Denied
    }
    fn notify(&self, title: &str, body: &str) {
        notify::send(title, body)
    }
    fn pill(&self, started: Option<i64>, mic: Option<&str>, words: Option<&str>) {
        pill::meeting(&self.0, started, mic, words)
    }
    fn pill_warning(&self, title: &str, hint: &str) {
        pill::error(&self.0, title, hint)
    }
    fn place(&self, place: String) {
        pill::place(&self.0, place)
    }
    fn menu_running(&self, clock: &str, note: &str, paused: bool) {
        if let Some(m) = self.0.try_state::<crate::MeetItem>() {
            let _ = m.item.set_text(format!("Stop recording  {clock}"));
            let _ = m.note.set_text(note);
            let _ = m.pause.set_text(if paused { "Resume recording" } else { "Pause recording" });
            // Right under Stop recording, once.
            if m.menu.get("meeting-pause").is_none() {
                let at = m.menu.items().ok().and_then(|items| items.iter().position(|i| i.id() == "meeting"));
                if let Some(at) = at {
                    let _ = m.menu.insert(&m.pause, at + 1);
                }
            }
        }
        // The icon says it's recording (menu_wave); the title is just the clock.
        let (app, clock) = (self.0.clone(), clock.to_string());
        let _ = self.0.run_on_main_thread(move || {
            RECORDING.store(true, Ordering::Relaxed);
            if let Some(t) = app.tray_by_id("myna") {
                let _ = t.set_title(Some(clock));
            }
        });
    }
    fn menu_wave(&self, level: f32) {
        let _ = self.0.emit_to("pill", "meeting-level", level);
        // A coloured icon can't be a template, so there's a frame for a light menu bar and one for a dark one.
        const FRAMES: [[&[u8]; 5]; 2] = [
            [include_bytes!("../icons/tray-rec/light-0.png"), include_bytes!("../icons/tray-rec/light-1.png"), include_bytes!("../icons/tray-rec/light-2.png"), include_bytes!("../icons/tray-rec/light-3.png"), include_bytes!("../icons/tray-rec/light-4.png")],
            [include_bytes!("../icons/tray-rec/dark-0.png"), include_bytes!("../icons/tray-rec/dark-1.png"), include_bytes!("../icons/tray-rec/dark-2.png"), include_bytes!("../icons/tray-rec/dark-3.png"), include_bytes!("../icons/tray-rec/dark-4.png")],
        ];
        // Decoded once: decoding a PNG 8 times a second on the main thread made the app stutter while recording.
        static DECODED: std::sync::OnceLock<Vec<Option<tauri::image::Image<'static>>>> = std::sync::OnceLock::new();
        let app = self.0.clone();
        // On the main thread, like menu_idle, so a frame can never land after the icon was put back.
        let _ = self.0.run_on_main_thread(move || {
            let Some(t) = app.tray_by_id("myna").filter(|_| RECORDING.load(Ordering::Relaxed)) else { return };
            let dark = t.with_inner_tray_icon(|i| menu_bar_dark(i.ns_status_item())).unwrap_or(false);
            let n = dark as usize * 5 + ((level * 4.0).round() as usize).min(4);
            if SHOWN.swap(n, Ordering::Relaxed) == n {
                return; // same frame as now: no redraw
            }
            let frames = DECODED.get_or_init(|| FRAMES.iter().flatten().map(|b| tauri::image::Image::from_bytes(b).ok()).collect());
            if let Some(icon) = frames[n].clone() {
                let _ = t.set_icon_with_as_template(Some(icon), false);
            }
        });
    }
    fn menu_idle(&self) {
        if let Some(m) = self.0.try_state::<crate::MeetItem>() {
            let _ = m.item.set_text("Start meeting notes");
            let _ = m.menu.remove(&m.pause);
            let _ = crate::sync_meeting(&self.0); // puts the usual note back
        }
        let app = self.0.clone();
        let _ = self.0.run_on_main_thread(move || {
            RECORDING.store(false, Ordering::Relaxed);
            SHOWN.store(NO_FRAME, Ordering::Relaxed);
            if let Some(t) = app.tray_by_id("myna") {
                let _ = t.set_title(None::<String>);
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png")) {
                    let _ = t.set_icon_with_as_template(Some(icon), true);
                }
            }
        });
    }
    fn running(&self, card: Option<serde_json::Value>) {
        let _ = self.0.emit("meeting-running", card);
    }
    fn notes(&self, id: i64, state: &str, progress: f32, error: Option<&str>) {
        let _ = self.0.emit("meeting-notes", notes_payload(id, state, progress, error));
    }
    fn stop_tab(&self) {
        if let Some(a) = self.0.try_state::<crate::addon::Addon>() {
            a.stop_tab();
        }
    }
    fn recent(&self) {
        crate::sync_recent(&self.0)
    }
    fn idle(&self) {
        let s = self.0.state::<Arc<crate::session::Session>>();
        s.free_meeting();
        s.schedule_unload()
    }
    fn follow_up(&self, id: i64) {
        let app = self.0.clone();
        // Written up (or again): its Markdown follows once the title, cleanup and Summary are in.
        std::thread::spawn(move || {
            app.state::<crate::follow_up::FollowUp>().run(id);
            crate::markdown_sync(&app, id);
        });
    }
    fn echo_checked(&self, id: i64) {
        let _ = self.0.emit("meeting-echo", id);
        crate::markdown_sync(&self.0, id);
    }
    fn keys(&self) -> &dyn crate::ai::Keys {
        &*self.0.state::<crate::Data>().inner().keys
    }
    fn ask(&self, choice: Option<serde_json::Value>) {
        let _ = self.0.emit("meeting-stt-ask", choice); // the pill asks; the main window says it's waiting
    }
    fn pick_unsaved(&self, id: i64, why: &str) {
        let _ = self.0.emit("meeting-stt-unsaved", serde_json::json!({ "id": id, "error": why }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::tests::{Call, Fake};
    use crate::runtime::{Segment, Turn};

    /// What the fake saw, in order.
    #[derive(Debug, Clone, PartialEq)]
    enum Saw {
        AskMic,
        Notify(String, String),
        Pill(Option<i64>, Option<String>, Option<String>),
        Warning(String),
        Place(String),
        MenuRunning(String),
        MenuIdle,
        Running(Option<serde_json::Value>),
        Notes(i64, String, f32, Option<String>),
        StopTab,
        Recent,
        Idle,
        FollowUp(i64),
        Echo(i64),
        Model(String),
        Ask(Option<serde_json::Value>),
        Unsaved(i64, String),
    }

    thread_local! {
        /// Set on a thread whose telling the pill "the question is over" should take a while, to widen a race; it
        /// signals once that telling has begun.
        static SLOW_END: std::cell::Cell<Option<std::sync::mpsc::Sender<()>>> = const { std::cell::Cell::new(None) };
    }

    struct Scripted {
        mic: Mutex<Mic>,
        /// What the mic is once macOS's pop-up is answered.
        on_ask: Mic,
        denied: bool,
        /// While set, the speech model fails.
        fail: Arc<std::sync::atomic::AtomicBool>,
        saw: Arc<Mutex<Vec<Saw>>>,
        keys: crate::ai::tests::Memory,
    }

    impl Scripted {
        fn log(&self, s: Saw) {
            self.saw.lock().unwrap().push(s);
        }
    }

    impl Stt for Scripted {
        fn transcribe(&self, _: &[f32], model: Option<&str>) -> Result<Vec<Segment>, String> {
            if let Some(m) = model {
                self.log(Saw::Model(m.into()));
            }
            if self.fail.load(std::sync::atomic::Ordering::SeqCst) { Err("The model fell over.".into()) } else { Ok(vec![]) }
        }
        fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
            Ok(vec![(0, audio.len())])
        }
    }
    impl Voices for Scripted {
        fn diarize(&self, _: &[f32]) -> Result<Vec<Turn>, String> {
            Ok(vec![])
        }
    }
    impl World for Scripted {
        fn mic(&self) -> Mic {
            *self.mic.lock().unwrap()
        }
        fn ask_mic(&self) {
            *self.mic.lock().unwrap() = self.on_ask;
            self.log(Saw::AskMic)
        }
        fn audio_denied(&self) -> bool {
            self.denied
        }
        fn notify(&self, title: &str, body: &str) {
            self.log(Saw::Notify(title.into(), body.into()))
        }
        fn pill(&self, started: Option<i64>, mic: Option<&str>, words: Option<&str>) {
            self.log(Saw::Pill(started, mic.map(Into::into), words.map(Into::into)))
        }
        fn pill_warning(&self, title: &str, _: &str) {
            self.log(Saw::Warning(title.into()))
        }
        fn place(&self, place: String) {
            self.log(Saw::Place(place))
        }
        fn menu_running(&self, clock: &str, note: &str, _: bool) {
            self.log(Saw::MenuRunning(format!("{clock} | {note}")))
        }
        fn menu_wave(&self, _: f32) {}
        fn menu_idle(&self) {
            self.log(Saw::MenuIdle)
        }
        fn running(&self, card: Option<serde_json::Value>) {
            self.log(Saw::Running(card))
        }
        fn notes(&self, id: i64, state: &str, progress: f32, error: Option<&str>) {
            self.log(Saw::Notes(id, state.into(), progress, error.map(Into::into)))
        }
        fn stop_tab(&self) {
            self.log(Saw::StopTab)
        }
        fn recent(&self) {
            self.log(Saw::Recent)
        }
        fn idle(&self) {
            self.log(Saw::Idle)
        }
        fn follow_up(&self, id: i64) {
            self.log(Saw::FollowUp(id))
        }
        fn echo_checked(&self, id: i64) {
            self.log(Saw::Echo(id))
        }
        fn keys(&self) -> &dyn crate::ai::Keys {
            &self.keys
        }
        fn ask(&self, choice: Option<serde_json::Value>) {
            if let Some(entered) = choice.is_none().then(|| SLOW_END.take()).flatten() {
                let _ = entered.send(());
                std::thread::sleep(Duration::from_millis(200));
            }
            self.log(Saw::Ask(choice))
        }
        fn pick_unsaved(&self, id: i64, why: &str) {
            self.log(Saw::Unsaved(id, why.into()))
        }
    }

    fn session(notes_on: bool, mic: Mic, denied: bool) -> (Arc<MeetingSession>, Arc<Mutex<Vec<Saw>>>, tempfile::TempDir) {
        let (s, saw, _, tmp) = rig(notes_on, mic, denied, Call(vec![]), Duration::from_secs(3600));
        (s, saw, tmp)
    }

    type Rig = (Arc<MeetingSession>, Arc<Mutex<Vec<Saw>>>, Arc<std::sync::atomic::AtomicBool>, tempfile::TempDir);

    /// A session with a call and a clock tick of its choosing; the flag makes the speech model fail. The pill's question
    /// after a stop runs out at once.
    fn rig(notes_on: bool, mic: Mic, denied: bool, them: impl crate::meeting::Them + 'static, tick: Duration) -> Rig {
        rig_asking(notes_on, mic, denied, them, tick, Duration::from_millis(20))
    }

    /// As `rig`, with the pill's question waiting `countdown` for a pick.
    fn rig_asking(notes_on: bool, mic: Mic, denied: bool, them: impl crate::meeting::Them + 'static, tick: Duration, countdown: Duration) -> Rig {
        let tmp = tempfile::tempdir().unwrap();
        let db = Arc::new(Mutex::new(crate::storage::open(tmp.path()).unwrap()));
        meeting::set(&db.lock().unwrap(), &meeting::Notes { on: notes_on, key: meeting::KEY.into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }).unwrap();
        let meetings = Meetings::new(db.clone(), tmp.path().into(), Box::new(Fake(crate::runtime::RATE as usize)), Box::new(them)).without_backoff();
        let saw = Arc::new(Mutex::new(vec![]));
        let fail = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let world = Scripted { mic: Mutex::new(mic), on_ask: mic, denied, fail: fail.clone(), saw: saw.clone(), keys: Default::default() };
        (MeetingSession::new(Box::new(world), db, meetings, tick, countdown), saw, fail, tmp)
    }

    fn saw(s: &Arc<Mutex<Vec<Saw>>>) -> Vec<Saw> {
        s.lock().unwrap().clone()
    }

    /// Waits for the write-up's last call, so nothing from it lands after the test.
    fn settled(s: &Arc<Mutex<Vec<Saw>>>) -> Vec<Saw> {
        for _ in 0..400 {
            if saw(s).contains(&Saw::Recent) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        saw(s)
    }

    /// What the write-up thread said and the menu clock, left out: they land whenever.
    fn without_write_up(v: Vec<Saw>) -> Vec<Saw> {
        v.into_iter().filter(|s| !matches!(s, Saw::Notes(..) | Saw::Recent | Saw::Idle | Saw::MenuRunning(_) | Saw::FollowUp(_))).collect()
    }

    #[test]
    fn notes_off_start_does_nothing() {
        let (s, saw_, _tmp) = session(false, Mic::Allowed, false);
        s.start();
        assert_eq!((saw(&saw_), s.running()), (vec![], None));
    }

    #[test]
    fn mic_not_asked_asks_and_does_not_record() {
        let (s, saw_, _tmp) = session(true, Mic::Ask, false);
        s.start();
        assert_eq!((saw(&saw_), s.running()), (vec![Saw::AskMic], None));
    }

    #[test]
    fn mic_denied_says_so_and_does_not_record() {
        let (s, saw_, _tmp) = session(true, Mic::Denied, false);
        s.start();
        assert_eq!(saw(&saw_), vec![Saw::Notify("Needs the Microphone".into(), pill::ALLOW.into())]);
        assert_eq!(s.running(), None);
    }

    #[test]
    fn start_places_and_shows_the_pill_before_the_mic_opens_then_the_menu_card_and_pill() {
        let (s, saw_, _tmp) = session(true, Mic::Allowed, false);
        s.start();
        let card = s.running().unwrap();
        let (id, started) = (card["id"].as_i64().unwrap(), card["started"].as_i64().unwrap());
        assert_eq!((card["source"].clone(), card["mic"].clone()), (serde_json::Value::Null, serde_json::Value::Null));
        let seen = saw(&saw_);
        assert_eq!(seen[..2], [Saw::Place("bottom".into()), Saw::Pill(Some(started), None, Some("Mic live".into()))]);
        assert!(matches!(&seen[2], Saw::MenuRunning(m) if m.ends_with("| Mic live")));
        assert_eq!(seen[3..5], [Saw::Running(Some(serde_json::json!({ "id": id, "started": started, "source": null, "mic": null, "words": "Mic live" }))), Saw::Pill(Some(started), None, Some("Mic live".into()))]);
        s.stop();
        settled(&saw_);
    }

    #[test]
    fn pause_and_resume_say_so_on_the_pill_menu_and_live_card() {
        let (s, saw_, _tmp) = session(true, Mic::Allowed, false);
        assert!(s.pause(true).is_err(), "nothing is recording");
        s.start();
        let started = s.running().unwrap()["started"].as_i64().unwrap();
        s.pause(true).unwrap();
        assert_eq!((s.running().unwrap()["mic"].clone(), s.running().unwrap()["words"].clone()), (serde_json::json!("paused"), serde_json::json!("Paused")));
        let seen = saw(&saw_);
        assert!(seen.iter().any(|x| matches!(x, Saw::MenuRunning(m) if m.ends_with("| Paused"))), "{seen:?}");
        assert_eq!(seen.last(), Some(&Saw::Pill(Some(started), Some("paused".into()), Some("Paused".into()))));
        s.pause(false).unwrap();
        assert_eq!(saw(&saw_).last(), Some(&Saw::Pill(Some(started), None, Some("Mic live".into()))));
        s.stop();
        settled(&saw_);
    }

    #[test]
    fn toggle_starts_then_stops_and_stop_clears_everything() {
        let (s, saw_, _tmp) = session(true, Mic::Allowed, false);
        s.toggle();
        assert!(s.running().is_some());
        s.toggle();
        assert_eq!(s.running(), None);
        let seen = without_write_up(settled(&saw_));
        assert_eq!(seen.len(), 8, "{seen:?}");
        assert_eq!(seen[4..], [Saw::StopTab, Saw::MenuIdle, Saw::Running(None), Saw::Pill(None, None, None)]);
        let seen = settled(&saw_);
        assert!(matches!(seen.iter().find(|s| matches!(s, Saw::Notes(..))), Some(Saw::Notes(_, state, ..)) if state == "transcribing"));
    }

    #[test]
    fn stop_with_nothing_recording_still_sends_the_idle_state() {
        let (s, saw_, _tmp) = session(true, Mic::Allowed, false);
        s.stop();
        assert_eq!(saw(&saw_), vec![Saw::StopTab, Saw::MenuIdle, Saw::Running(None), Saw::Pill(None, None, None)]);
    }

    const TICK: Duration = Duration::from_millis(5);

    fn count(v: &[Saw], f: impl Fn(&Saw) -> bool) -> usize {
        v.iter().filter(|s| f(s)).count()
    }
    fn menus(v: &[Saw]) -> usize {
        count(v, |s| matches!(s, Saw::MenuRunning(_)))
    }
    fn warnings(v: &[Saw]) -> usize {
        count(v, |s| matches!(s, Saw::Warning(_)))
    }
    fn recents(v: &[Saw]) -> usize {
        count(v, |s| *s == Saw::Recent)
    }

    /// Waits for what the fake has recorded to satisfy `done`.
    fn until(s: &Arc<Mutex<Vec<Saw>>>, done: impl Fn(&[Saw]) -> bool) -> Vec<Saw> {
        for _ in 0..3000 {
            let v = saw(s);
            if done(&v) {
                return v;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("timed out: {:?}", saw(s));
    }

    fn id_of(s: &MeetingSession) -> i64 {
        s.running().unwrap()["id"].as_i64().unwrap()
    }

    /// What the write-up said, in order.
    fn write_up_of(v: &[Saw]) -> Vec<Saw> {
        v.iter().filter(|s| matches!(s, Saw::Notes(..) | Saw::Idle | Saw::Recent | Saw::FollowUp(_))).cloned().collect()
    }

    /// A call whose listening fails when the test says so.
    struct Later(Arc<Mutex<Option<crate::meeting::Ear>>>);
    impl crate::meeting::Them for Later {
        fn open(&self, on: crate::meeting::Ear) -> Result<crate::meeting::Stop, String> {
            *self.0.lock().unwrap() = Some(on);
            Ok(Box::new(|| {}))
        }
    }
    fn goes_deaf(ear: &Arc<Mutex<Option<crate::meeting::Ear>>>) {
        (ear.lock().unwrap().as_mut().unwrap())(crate::meeting::Heard::Failed("denied".into()));
    }

    #[test]
    fn the_menu_clock_ticks_while_recording_and_stops_with_the_meeting() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), TICK);
        s.start();
        until(&saw_, |v| menus(v) >= 4);
        s.stop();
        std::thread::sleep(TICK * 3); // a refresh already on its way lands
        let n = menus(&saw(&saw_));
        std::thread::sleep(TICK * 5);
        assert_eq!(menus(&saw(&saw_)), n);
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn a_stopped_meetings_clock_does_not_refresh_the_next_meeting() {
        let tick = Duration::from_millis(40);
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), tick);
        s.start();
        s.stop();
        s.start(); // inside the first meeting's first tick
        assert_eq!(menus(&saw(&saw_)), 2);
        until(&saw_, |v| menus(v) >= 3);
        std::thread::sleep(tick / 2);
        assert_eq!(menus(&saw(&saw_)), 3, "one clock refreshes, not two");
        s.stop();
        until(&saw_, |v| recents(v) >= 2);
    }

    #[test]
    fn system_audio_denied_warns_once_at_start_and_a_deaf_call_afterwards_stays_quiet() {
        let ear = Arc::new(Mutex::new(None));
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, true, Later(ear.clone()), TICK);
        s.start();
        until(&saw_, |v| warnings(v) >= 1);
        goes_deaf(&ear);
        let n = menus(&until(&saw_, |v| menus(v) >= 2));
        until(&saw_, |v| menus(v) >= n + 4);
        assert_eq!(warnings(&saw(&saw_)), 1);
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn a_call_that_goes_deaf_mid_meeting_warns_once_however_long_it_stays_deaf() {
        let ear = Arc::new(Mutex::new(None));
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Later(ear.clone()), TICK);
        s.start();
        let n = menus(&until(&saw_, |v| menus(v) >= 3));
        assert_eq!(warnings(&saw(&saw_)), 0);
        goes_deaf(&ear);
        until(&saw_, |v| warnings(v) >= 1);
        until(&saw_, |v| menus(v) >= n + 6);
        assert_eq!(warnings(&saw(&saw_)), 1);
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn each_new_meeting_can_warn_again() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, true, Call(vec![]), TICK);
        s.start();
        until(&saw_, |v| warnings(v) >= 1);
        s.stop();
        s.start();
        until(&saw_, |v| warnings(v) >= 2);
        s.stop();
        until(&saw_, |v| recents(v) >= 2);
    }

    #[test]
    fn stop_writes_the_meeting_up_transcribing_then_idle_then_done_then_recent_then_cleanup_then_summary() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.start();
        let id = id_of(&s);
        s.stop();
        let up = write_up_of(&until(&saw_, |v| v.contains(&Saw::FollowUp(id))));
        assert_eq!(up[0], Saw::Notes(id, "transcribing".into(), 0.0, None));
        assert!(up[1..up.len() - 5].iter().all(|s| matches!(s, Saw::Notes(i, st, p, None) if *i == id && st == "transcribing" && (0.0..1.0).contains(p))), "{up:?}");
        assert_eq!(up[up.len() - 4..], [Saw::Idle, Saw::Notes(id, "done".into(), 1.0, None), Saw::Recent, Saw::FollowUp(id)]);
    }

    #[test]
    fn a_failed_write_up_says_why_and_retry_writes_it_up() {
        let (s, saw_, fail, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        fail.store(true, std::sync::atomic::Ordering::SeqCst);
        s.start();
        let id = id_of(&s);
        s.stop();
        let up = write_up_of(&until(&saw_, |v| recents(v) >= 1));
        assert_eq!(up[up.len() - 3..], [Saw::Idle, Saw::Notes(id, "failed".into(), 0.0, Some("The model fell over.".into())), Saw::Recent], "no Summary of a failed write-up");
        fail.store(false, std::sync::atomic::Ordering::SeqCst);
        s.retry(id).unwrap();
        let up = write_up_of(&until(&saw_, |v| v.contains(&Saw::FollowUp(id))));
        assert_eq!(up[up.len() - 4..], [Saw::Idle, Saw::Notes(id, "done".into(), 1.0, None), Saw::Recent, Saw::FollowUp(id)]);
        let again = up.iter().rposition(|s| *s == Saw::Notes(id, "transcribing".into(), 0.0, None)).unwrap();
        assert!(again > 3, "the retry starts from transcribing at 0: {up:?}");
    }

    #[test]
    fn retry_on_a_meeting_that_is_not_failed_says_so_and_sends_nothing() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let no = Err("That meeting isn't waiting to be tried again.".to_string());
        assert_eq!(s.retry(7), no);
        s.start();
        let id = id_of(&s);
        s.stop();
        let n = until(&saw_, |v| v.contains(&Saw::FollowUp(id))).len();
        assert_eq!(s.retry(id), no);
        std::thread::sleep(TICK * 3);
        assert_eq!(saw(&saw_).len(), n);
    }

    #[test]
    fn resume_writes_up_every_unfinished_meeting() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let mut ids = vec![];
        for _ in 0..2 {
            s.start();
            ids.push(id_of(&s));
            s.meetings.stop().unwrap(); // recorded, never written up: the app quit here
        }
        assert_eq!(count(&saw(&saw_), |s| matches!(s, Saw::Notes(..))), 0);
        s.resume();
        let v = until(&saw_, |v| recents(v) >= 2);
        for id in ids {
            assert!(v.contains(&Saw::Notes(id, "done".into(), 1.0, None)), "{v:?}");
        }
    }

    #[test]
    fn resume_checks_meetings_written_up_before_echo_handling_and_says_so_only_when_lines_changed() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let id: i64 = s.db.lock().unwrap().query_row("INSERT INTO meeting(started, state) VALUES (1, 'done') RETURNING id", [], |r| r.get(0)).unwrap();
        s.resume();
        let checked = || s.db.lock().unwrap().query_row("SELECT echo FROM meeting WHERE id = ?1", [id], |r| r.get::<_, Option<String>>(0)).unwrap();
        let t = std::time::Instant::now();
        while checked().is_none() && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(checked().unwrap().contains("no audio"));
        assert_eq!(count(&saw(&saw_), |s| matches!(s, Saw::Echo(_))), 0, "nothing changed, so the page isn't told");
    }

    use crate::addon::AddonEvent as E;

    fn muted_at_now(state: MuteState) -> E {
        E::Mute { state, at: now_ms(), site: Site::Teams }
    }

    /// The session, already recording, with what start showed cleared from the record.
    fn recording() -> (Arc<MeetingSession>, Arc<Mutex<Vec<Saw>>>, tempfile::TempDir) {
        let (s, saw_, _, tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.start();
        saw_.lock().unwrap().clear();
        (s, saw_, tmp)
    }

    /// The last menu note, pill mic and live-card mic the session showed.
    fn shown(v: &[Saw]) -> (String, Option<String>, serde_json::Value) {
        let note = v.iter().rev().find_map(|s| if let Saw::MenuRunning(m) = s { Some(m.split(" | ").nth(1).unwrap().to_string()) } else { None }).unwrap();
        let pill = v.iter().rev().find_map(|s| if let Saw::Pill(Some(_), m, _) = s { Some(m.clone()) } else { None }).unwrap();
        let card = v.iter().rev().find_map(|s| if let Saw::Running(Some(c)) = s { Some(c["mic"].clone()) } else { None }).unwrap();
        (note, pill, card)
    }

    fn marks(s: &MeetingSession) -> Vec<String> {
        let db = s.db.lock().unwrap();
        let mut q = db.prepare("SELECT state FROM mute_event ORDER BY id").unwrap();
        q.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    }

    #[test]
    fn a_mute_report_while_recording_updates_the_menu_the_pill_and_the_card() {
        let (s, saw_, _tmp) = recording();
        s.addon(muted_at_now(MuteState::Muted));
        let seen = saw(&saw_);
        // The order today: menu, then the card, then the pill.
        assert!(matches!(&seen[0], Saw::MenuRunning(_)) && matches!(&seen[1], Saw::Running(Some(_))) && matches!(&seen[2], Saw::Pill(Some(_), ..)), "{seen:?}");
        assert_eq!(seen.len(), 3);
        assert_eq!(shown(&seen), ("Muted · mirrored from Teams".into(), Some("muted".into()), "muted".into()));
        s.addon(muted_at_now(MuteState::Unmuted));
        assert_eq!(shown(&saw(&saw_)), ("Mic live · mirrored from Teams".into(), Some("live".into()), "live".into()));
        assert_eq!(marks(&s), ["muted", "unmuted"]);
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn muted_in_the_call_app_shows_on_the_menu_the_pill_and_the_card() {
        let (s, saw_, _tmp) = recording();
        let id = s.meeting_id().unwrap();
        s.call_mute(id, true, "Brave Browser");
        assert_eq!(shown(&saw(&saw_)), ("Muted in Brave Browser".into(), Some("muted".into()), "muted".into()));
        assert!(s.meetings.call_muted());
        saw_.lock().unwrap().clear();
        s.call_mute(id, true, "Brave Browser");
        assert!(saw(&saw_).is_empty(), "the same reading again changes nothing");
        s.call_mute(id, false, "Brave Browser");
        assert_eq!(shown(&saw(&saw_)), ("Mic live in Brave Browser".into(), Some("live".into()), "live".into()));
        assert!(!s.meetings.call_muted());
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn a_call_that_ended_muted_holds_the_recording_and_going_on_turns_the_mic_live() {
        let (s, saw_, _tmp) = recording();
        let id = s.meeting_id().unwrap();
        s.call_mute(id, true, "Brave Browser");
        s.hold();
        assert_eq!(shown(&saw(&saw_)), ("Call ended · not recording".into(), Some("muted".into()), "muted".into()));
        assert!(s.meetings.held());
        s.after_call();
        assert_eq!(shown(&saw(&saw_)), ("Call ended · mic live".into(), Some("live".into()), "live".into()));
        assert!(!s.meetings.held() && !s.meetings.call_muted());
        s.back_in_call(); // a second call
        assert_eq!(shown(&saw(&saw_)).0, "Mic live");
        s.call_mute(id, true, "Brave Browser");
        assert_eq!(shown(&saw(&saw_)).0, "Muted in Brave Browser");
        s.hold();
        s.back_in_call();
        assert!(s.meetings.call_muted() && !s.meetings.held(), "back within the countdown, still muted");
        s.hold();
        s.in_another_call();
        assert!(!s.meetings.call_muted() && !s.meetings.held());
        assert_eq!(shown(&saw(&saw_)).0, "Mic live");
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn muted_in_the_call_app_while_not_recording_does_nothing() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.call_mute(1, true, "Brave Browser");
        assert!(saw(&saw_).is_empty());
        assert!(!s.meetings.call_muted());
    }

    #[test]
    fn a_mute_report_while_not_recording_shows_nothing_and_a_later_meeting_knows_it() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.addon(muted_at_now(MuteState::Muted));
        assert_eq!((saw(&saw_), marks(&s)), (vec![], vec![]));
        s.start();
        assert_eq!(shown(&saw(&saw_)), ("Muted · mirrored from Teams".into(), Some("muted".into()), "muted".into()));
        assert_eq!(s.running().unwrap()["mic"], "muted");
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn the_add_on_dropping_mid_meeting_puts_the_words_back_to_mic_live() {
        let (s, saw_, _tmp) = recording();
        s.addon(muted_at_now(MuteState::Muted));
        for gone in [|s: &Arc<MeetingSession>| s.dropped(), |s: &Arc<MeetingSession>| s.addon(E::Disconnected)] {
            s.addon(muted_at_now(MuteState::Muted));
            gone(&s);
            assert_eq!(shown(&saw(&saw_)), ("Mic live".into(), None, serde_json::Value::Null));
        }
        assert_eq!(marks(&s), ["muted", "muted", "unknown", "muted", "unknown"]);
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn tab_start_with_nothing_recording_starts_a_meeting_sourced_from_the_tab() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.addon(E::TabStart { site: Site::Teams });
        assert!(s.running().is_some());
        assert_eq!(s.running().unwrap()["source"], "Teams (Chrome tab)");
        let card = saw(&saw_).into_iter().rev().find_map(|s| if let Saw::Running(Some(c)) = s { Some(c) } else { None }).unwrap();
        assert_eq!(card["source"], "Teams (Chrome tab)");
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn tab_start_with_notes_off_starts_nothing_and_shows_nothing() {
        let (s, saw_, _, _tmp) = rig(false, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.addon(E::TabStart { site: Site::Teams });
        assert_eq!((saw(&saw_), s.running()), (vec![], None));
    }

    #[test]
    fn tab_start_during_a_recording_keeps_the_meeting_and_sets_its_source() {
        let (s, saw_, _tmp) = recording();
        let id = id_of(&s);
        s.addon(E::TabStart { site: Site::Meet });
        let card = s.running().unwrap();
        assert_eq!((card["id"].as_i64(), card["source"].clone()), (Some(id), "Meet (Chrome tab)".into()));
        assert_eq!(count(&saw(&saw_), |s| matches!(s, Saw::Place(_))), 0, "no second start");
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    #[test]
    fn captions_are_kept_on_the_recording_meeting_and_unavailable_marks_it() {
        let (s, saw_, _tmp) = recording();
        let caption = |name: &str, text: Option<&str>| E::Caption { name: name.into(), at: now_ms(), text: text.map(Into::into) };
        s.addon(caption("  Ana ", Some(" hello ")));
        s.addon(E::Connected); // ignored
        s.addon(E::CaptionsUnavailable);
        let db = s.db.lock().unwrap();
        let rows: Vec<(String, Option<String>)> = db.prepare("SELECT name, text FROM caption_event").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, [("Ana".to_string(), Some("hello".to_string()))]);
        let captions: Option<String> = db.query_row("SELECT captions FROM meeting", [], |r| r.get(0)).unwrap();
        assert_eq!(captions.as_deref(), Some("unavailable"));
        drop(db);
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    /// Mic not asked yet; the pop-up is answered `answer`.
    fn asking(answer: Mic) -> (Arc<MeetingSession>, Arc<Mutex<Vec<Saw>>>, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        let db = Arc::new(Mutex::new(crate::storage::open(tmp.path()).unwrap()));
        meeting::set(&db.lock().unwrap(), &meeting::Notes { on: true, key: meeting::KEY.into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }).unwrap();
        let meetings = Meetings::new(db.clone(), tmp.path().into(), Box::new(Fake(crate::runtime::RATE as usize)), Box::new(Call(vec![])));
        let saw = Arc::new(Mutex::new(vec![]));
        let world = Scripted { mic: Mutex::new(Mic::Ask), on_ask: answer, denied: false, fail: Default::default(), saw: saw.clone(), keys: Default::default() };
        (MeetingSession::new(Box::new(world), db, meetings, Duration::from_secs(3600), Duration::from_millis(20)), saw, tmp)
    }

    #[test]
    fn a_mic_allowed_at_the_pop_up_records_at_once() {
        let (s, saw_, _tmp) = asking(Mic::Allowed);
        s.start_from("Slack");
        assert!(s.recording(), "{:?}", saw(&saw_));
        s.stop();
    }

    #[test]
    fn a_detected_call_that_cant_start_says_why_on_the_pill() {
        let (s, saw_, _tmp) = asking(Mic::Denied);
        s.start_from("Slack");
        assert!(!s.recording());
        assert!(saw(&saw_).contains(&Saw::Warning("Couldn’t start notes".into())), "{:?}", saw(&saw_));
    }

    #[test]
    fn starting_from_a_detected_call_names_the_meeting_after_its_app() {
        let (s, _, _tmp) = session(true, Mic::Allowed, false);
        s.start_from("Slack");
        assert!(s.recording());
        assert_eq!(s.running().unwrap()["source"], "Slack");
        s.stop();
        assert!(!s.recording());
        let (s, _, _tmp) = session(false, Mic::Allowed, false);
        s.start_from("Slack");
        assert!(!s.recording(), "notes off: nothing starts");
    }

    #[test]
    fn the_mic_words_are_the_same_on_the_menu_the_pill_and_the_card() {
        assert_eq!([Some(true), Some(false), None].map(|m| mic_words(m, Site::Teams)), ["Muted · mirrored from Teams", "Mic live · mirrored from Teams", "Mic live"]);
        assert_eq!([Some(true), Some(false), None].map(|m| mic_words(m, Site::Meet)), ["Muted · mirrored from Meet", "Mic live · mirrored from Meet", "Mic live"]);
        assert_eq!(mic_words(Some(true), Site::Other), "Muted · mirrored from the browser");
        let (s, saw_, _tmp) = recording();
        for (state, mic, words) in [(MuteState::Muted, "muted", "Muted · mirrored from Teams"), (MuteState::Unmuted, "live", "Mic live · mirrored from Teams")] {
            s.addon(muted_at_now(state));
            let seen = saw(&saw_);
            assert!(matches!(seen.last(), Some(Saw::Pill(Some(_), Some(m), Some(w))) if m == mic && w == words));
            assert!(matches!(seen.last_chunk::<3>().unwrap(), [Saw::MenuRunning(m), Saw::Running(Some(c)), Saw::Pill(..)] if m.ends_with(&format!("| {words}")) && c["mic"] == mic && c["words"] == words));
        }
        s.addon(E::Mute { state: MuteState::Muted, at: now_ms(), site: Site::Meet });
        assert!(matches!(saw(&saw_).last(), Some(Saw::Pill(Some(_), Some(m), Some(w))) if m == "muted" && w == "Muted · mirrored from Meet"));
        s.addon(E::Disconnected);
        assert!(matches!(saw(&saw_).last(), Some(Saw::Pill(Some(_), None, Some(w))) if w == "Mic live"));
        assert_eq!(s.running().unwrap()["words"], "Mic live");
        s.stop();
        until(&saw_, |v| recents(v) >= 1);
    }

    /// A provider on a local server that answers any transcription and keeps what it was sent, with Main and Fast on it.
    fn cloud(s: &MeetingSession) -> (i64, Arc<Mutex<Vec<Vec<u8>>>>) {
        let (base, bodies) = crate::ai::tests::server(|_, _, _| (200, r#"{"segments":[{"start":0.1,"end":0.5,"text":"hi"}],"usage":{"cost":0.001}}"#.into()));
        let db = s.db.lock().unwrap();
        let keys = crate::ai::tests::Memory::default();
        let id = serde_json::to_value(crate::ai::add(&db, &keys, "openai", "Cloud", &base, "").unwrap()).unwrap()["id"].as_i64().unwrap();
        crate::ai::set(&db, "main", id, "m").unwrap();
        crate::ai::set(&db, "fast", id, "m").unwrap();
        (id, bodies)
    }

    fn one_meeting(s: &Arc<MeetingSession>, saw_: &Arc<Mutex<Vec<Saw>>>) -> i64 {
        s.start();
        let id = id_of(s);
        s.stop();
        until(saw_, |v| recents(v) >= 1);
        id
    }

    #[test]
    fn transcribe_again_runs_a_written_up_meeting_through_the_picked_model_and_leaves_the_setting_alone() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let (p, bodies) = cloud(&s);
        let id = one_meeting(&s, &saw_);
        assert!(bodies.lock().unwrap().is_empty(), "written up on the Local model first");
        saw_.lock().unwrap().clear();
        let play = _tmp.path().join(format!("meetings/{id}/play.m4a"));
        for _ in 0..400 {
            if play.exists() {
                break; // made after the first write-up
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        std::fs::write(&play, b"made from the old lines").unwrap();
        s.again(id, &stt::Pick::Endpoint { provider: p, model: "whisper".into() }).unwrap();
        let up = write_up_of(&until(&saw_, |v| v.contains(&Saw::FollowUp(id))));
        assert_eq!(up[0], Saw::Notes(id, "transcribing".into(), 0.0, None));
        assert_eq!(bodies.lock().unwrap().len(), 1);
        let page = meeting::page(&s.db.lock().unwrap(), id).unwrap();
        assert_eq!((page.stt.as_ref().unwrap()["model"].as_str(), page.segments.len()), (Some("whisper"), 1));
        assert_eq!(stt::saved(&s.db.lock().unwrap()).unwrap(), stt::Pick::Local { model: None }, "the setting for new meetings stays");
        assert!(std::fs::read(&play).map_or(true, |b| b != b"made from the old lines"), "playback is made again from the new lines' echo");

        saw_.lock().unwrap().clear();
        s.again(id, &stt::Pick::Local { model: None }).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert!(meeting::page(&s.db.lock().unwrap(), id).unwrap().stt.is_none(), "says it's the Local model's now");
        assert!(!saw_.lock().unwrap().iter().any(|v| matches!(v, Saw::Model(_))), "plain local is meeting notes' own model");

        saw_.lock().unwrap().clear();
        s.again(id, &stt::Pick::Local { model: Some("whisper-turbo".into()) }).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert!(saw_.lock().unwrap().contains(&Saw::Model("whisper-turbo".into())), "another downloaded model, picked for this once");

        assert_eq!(s.again(99, &stt::Pick::Local { model: None }), Err("That meeting isn't there anymore.".into()));
        // The resolving itself (gone provider, blank model) is stt.rs's to test.
        assert!(s.again(id, &stt::Pick::NotSet).is_err(), "a pick that can't run writes nothing up");
    }

    #[test]
    fn after_the_write_up_play_is_ready_and_the_listening_copy_is_kept_small() {
        let (s, saw_, _, tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        s.start();
        let id = id_of(&s);
        s.stop();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        let folder = tmp.path().join(format!("meetings/{id}"));
        for _ in 0..400 {
            if folder.join("them.m4a").exists() && !folder.join("them.hq.wav").exists() {
                break; // compacting's last step
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let has = |f: &str| folder.join(f).exists();
        assert_eq!((has("play.m4a"), has("mic.m4a"), has("them.m4a")), (true, true, true));
        assert_eq!((has("mic.hq.wav"), has("them.hq.wav")), (false, false));
        assert!(has("mic.wav") && has("them.wav"), "the 16 kHz tracks stay, for speech-to-text and older builds");
    }

    #[test]
    fn with_the_local_model_picked_nothing_leaves_the_mac() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let (_, bodies) = cloud(&s);
        let id = one_meeting(&s, &saw_);
        assert!(saw(&saw_).contains(&Saw::Notes(id, "done".into(), 1.0, None)));
        assert!(bodies.lock().unwrap().is_empty(), "a provider with Main and Fast on it still got nothing");
        assert!(meeting::page(&s.db.lock().unwrap(), id).unwrap().stt.is_none());
    }

    #[test]
    fn a_picked_endpoint_transcribes_and_once_its_provider_is_removed_new_meetings_say_not_set() {
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), Duration::from_secs(3600));
        let (p, bodies) = cloud(&s);
        crate::ai::feature_set(&s.db.lock().unwrap(), crate::ai::STT, &format!("{p}|whisper")).unwrap();
        let id = one_meeting(&s, &saw_);
        assert_eq!(bodies.lock().unwrap().len(), 1, "the mic's second of tone; the silent call isn't sent");
        assert_eq!(meeting::page(&s.db.lock().unwrap(), id).unwrap().stt.unwrap()["provider"], "Cloud");
        crate::ai::remove(&mut s.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        saw_.lock().unwrap().clear();
        let id = one_meeting(&s, &saw_);
        let failed = Saw::Notes(id, "failed".into(), 0.0, Some("Transcription incomplete (0 of 1): Meeting speech-to-text: Not set".into()));
        assert!(saw(&saw_).contains(&failed), "{:?}", saw(&saw_));
        assert_eq!(bodies.lock().unwrap().len(), 1);
        s.retry_local(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::Notes(id, "done".into(), 1.0, None)));
    }
    // ---- the pill's question after a stop (#478) ----

    const LONG: Duration = Duration::from_secs(3600);

    /// A session with the provider `Cloud` saved as the pill's Endpoint (model "whisper"), the setting for new meetings
    /// too when `default`, its server answering `reply`; the question waits `countdown`.
    fn offering(default: bool, countdown: Duration, reply: impl Fn(&str, usize, &[u8]) -> (u16, String) + Send + 'static) -> (Rig, i64, Arc<Mutex<Vec<Vec<u8>>>>) {
        let r = rig_asking(true, Mic::Allowed, false, Call(vec![]), LONG, countdown);
        let (base, bodies) = crate::ai::tests::server(reply);
        let p = {
            let db = r.0.db.lock().unwrap();
            let p = serde_json::to_value(crate::ai::add(&db, &crate::ai::tests::Memory::default(), "openai", "Cloud", &base, "").unwrap()).unwrap()["id"].as_i64().unwrap();
            crate::ai::save_endpoint(&db, crate::ai::OFFER, p, "whisper").unwrap();
            if default {
                crate::ai::save_endpoint(&db, crate::ai::STT, p, "whisper").unwrap();
            }
            p
        };
        (r, p, bodies)
    }
    fn heard(_: &str, _: usize, _: &[u8]) -> (u16, String) {
        (200, r#"{"segments":[{"start":0.1,"end":0.5,"text":"hi"}],"usage":{"cost":0.001}}"#.into())
    }

    /// Records a meeting and stops it.
    fn stopped(s: &Arc<MeetingSession>) -> i64 {
        s.start();
        let id = id_of(s);
        s.stop();
        id
    }
    fn asks(v: &[Saw]) -> Vec<Option<serde_json::Value>> {
        v.iter().filter_map(|s| if let Saw::Ask(a) = s { Some(a.clone()) } else { None }).collect()
    }
    fn state_of(s: &MeetingSession, id: i64) -> String {
        s.db.lock().unwrap().query_row("SELECT state FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    }
    fn done(s: &Arc<Mutex<Vec<Saw>>>, id: i64) -> Vec<Saw> {
        until(s, |v| v.iter().any(|x| matches!(x, Saw::Notes(i, st, ..) if *i == id && (st == "done" || st == "failed"))))
    }
    fn endpoint_of(s: &MeetingSession, id: i64) -> Option<String> {
        meeting::page(&s.db.lock().unwrap(), id).unwrap().stt.map(|v| v["provider"].as_str().unwrap().to_string())
    }
    fn picked(s: &MeetingSession, id: i64) -> Option<stt::Pick> {
        stt::picked(&s.db.lock().unwrap(), id).unwrap()
    }
    /// How many write-ups of meeting `id` ended.
    fn ends(v: &[Saw], id: i64) -> usize {
        count(v, |x| matches!(x, Saw::Notes(i, st, ..) if *i == id && (st == "done" || st == "failed")))
    }

    #[test]
    fn with_a_saved_endpoint_a_stop_saves_the_meeting_then_asks_and_writes_nothing_up_until_a_pick() {
        // AC10, AC18
        let ((s, saw_, _, tmp), _, bodies) = offering(false, LONG, heard);
        let before = now_ms();
        let id = stopped(&s);
        assert_eq!(state_of(&s, id), "recorded");
        assert!(tmp.path().join(format!("meetings/{id}/mic.wav")).exists(), "the recording is saved first");
        let ask = asks(&saw(&saw_)).pop().unwrap().unwrap();
        assert_eq!((ask["id"].as_i64(), ask["default"].as_str(), ask["name"].as_str(), ask["off"].as_bool()), (Some(id), Some("local"), Some("Cloud"), Some(false)));
        assert_eq!(ask["skip"], false, "Ask before writing up is off");
        assert!((before + 3_600_000..=now_ms() + 3_600_000).contains(&ask["at"].as_i64().unwrap()), "{ask}");
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!((state_of(&s, id), count(&saw(&saw_), |x| matches!(x, Saw::Notes(..)))), ("recorded".into(), 0));
        assert!(bodies.lock().unwrap().is_empty());
    }

    #[test]
    fn picking_local_while_the_setting_is_the_endpoint_sends_nothing_and_keeps_the_pick() {
        // AC12, AC46
        let ((s, saw_, _, _tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        assert_eq!(asks(&saw(&saw_)).last().unwrap().as_ref().unwrap()["default"], "endpoint");
        s.choose(id, false).unwrap();
        assert_eq!(picked(&s, id), Some(stt::Pick::Local { model: None }));
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(asks(&v).last(), Some(&None), "the question is over");
        assert!(bodies.lock().unwrap().is_empty());
        assert_eq!(endpoint_of(&s, id), None);
    }

    #[test]
    fn picking_the_endpoint_while_the_setting_is_local_uses_it_this_once() {
        // AC13, AC46
        let ((s, saw_, _, _tmp), p, bodies) = offering(false, LONG, heard);
        let id = stopped(&s);
        s.choose(id, true).unwrap();
        assert_eq!(picked(&s, id), Some(stt::Pick::Endpoint { provider: p, model: "whisper".into() }));
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id)), (1, Some("Cloud".into())));
        let db = s.db.lock().unwrap();
        assert_eq!((stt::saved(&db).unwrap(), crate::storage::read_text(&db, crate::ai::STT).unwrap()), (stt::Pick::Local { model: None }, None));
    }

    #[test]
    fn when_nobody_picks_the_setting_writes_the_meeting_up_and_no_pick_is_kept() {
        // AC14, AC15, AC47
        for default in [false, true] {
            let ((s, saw_, _, _tmp), _, bodies) = offering(default, Duration::from_millis(20), heard);
            let id = stopped(&s);
            let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
            assert_eq!(asks(&v).len(), 2, "asked, then over: {v:?}");
            assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id).is_some()), (default as usize, default));
            assert_eq!(picked(&s, id), None);
        }
    }

    #[test]
    fn a_pick_and_the_end_of_the_countdown_start_one_write_up_and_a_late_pick_is_refused() {
        // AC16, AC17
        let ((s, saw_, _, _tmp), _, _) = offering(false, Duration::from_millis(30), heard);
        let id = stopped(&s);
        s.choose(id, false).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        std::thread::sleep(Duration::from_millis(80)); // past the countdown's end
        assert_eq!(ends(&saw(&saw_), id), 1);
        let late = Err("That meeting is already being written up.".to_string());
        assert_eq!(s.choose(id, true), late);
        assert_eq!(s.choose(999, false), late);
        // Make them meet: whichever wins, the meeting is written up once.
        let ((s, saw_, _, _tmp), _, _) = offering(false, Duration::from_millis(1), heard);
        for _ in 0..5 {
            let id = stopped(&s);
            let _ = s.choose(id, false);
            until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
            std::thread::sleep(Duration::from_millis(10));
            assert_eq!(ends(&saw(&saw_), id), 1);
        }
    }

    #[test]
    fn a_picked_endpoint_that_cant_be_used_fails_with_why_and_offers_try_again() {
        // AC19
        let ((s, saw_, _, _tmp), p, bodies) = offering(false, LONG, heard);
        let id = stopped(&s);
        crate::ai::remove(&mut s.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        s.choose(id, true).unwrap();
        let v = done(&saw_, id);
        assert!(v.contains(&Saw::Notes(id, "failed".into(), 0.0, Some("Transcription incomplete (0 of 1): That provider no longer exists".into()))), "{v:?}");
        assert!(s.meetings.failed(id) && bodies.lock().unwrap().is_empty());
    }

    #[test]
    fn a_second_stop_writes_up_the_meeting_still_asked_about_and_asks_about_the_new_one() {
        // AC20
        let ((s, saw_, _, _tmp), _, bodies) = offering(false, LONG, heard);
        let a = stopped(&s);
        let b = stopped(&s);
        until(&saw_, |v| v.contains(&Saw::FollowUp(a)));
        assert_eq!(asks(&saw(&saw_)).last().unwrap().as_ref().unwrap()["id"].as_i64(), Some(b));
        assert_eq!((state_of(&s, b), bodies.lock().unwrap().len()), ("recorded".into(), 0), "A with the setting, the Local model");
    }

    /// Settings › Meeting notes › Ask before writing up.
    fn ask_first(s: &MeetingSession) {
        let db = s.db.lock().unwrap();
        meeting::set(&db, &meeting::Notes { ask_write_up: true, ..meeting::get(&db).unwrap() }).unwrap();
    }

    #[test]
    fn ask_before_writing_up_asks_with_skip_even_with_no_endpoint_and_a_skipped_meeting_is_kept_for_later() {
        let (s, saw_, _, _tmp) = rig_asking(true, Mic::Allowed, false, Call(vec![]), LONG, LONG);
        ask_first(&s);
        let id = stopped(&s);
        let ask = asks(&saw(&saw_)).pop().unwrap().unwrap();
        assert_eq!((ask["default"].as_str(), &ask["name"], ask["skip"].as_bool()), (Some("local"), &serde_json::Value::Null, Some(true)), "{ask}");
        s.skip(id).unwrap();
        assert_eq!(asks(&saw(&saw_)).last(), Some(&None), "the question is over");
        let row = meeting::page(&s.db.lock().unwrap(), id).unwrap().meeting;
        assert!(row.state == "failed" && row.skipped && row.failure.as_deref() == Some(meeting::SKIPPED), "{:?}", row.failure);
        assert_eq!(s.skip(id), Err("That meeting is already being written up.".into()));
        assert_eq!(count(&saw(&saw_), |x| matches!(x, Saw::Notes(..))), 0, "nothing written up");
        // Write up, later, from its page.
        s.retry(id).unwrap();
        assert!(done(&saw_, id).contains(&Saw::Notes(id, "done".into(), 1.0, None)));
        // A Skip that can't be saved leaves the question up, and the meeting is still waiting for it (P5).
        let id = stopped(&s);
        s.db.lock().unwrap().execute_batch("CREATE TRIGGER no_skip BEFORE UPDATE OF state ON meeting BEGIN SELECT RAISE(ABORT, 'disk full'); END;").unwrap();
        assert!(s.skip(id).unwrap_err().contains("disk full"));
        assert_eq!((asks(&saw(&saw_)).last().unwrap().as_ref().map(|a| a["id"].as_i64()), state_of(&s, id)), (Some(Some(id)), "recorded".into()));
        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_skip;").unwrap();
        s.skip(id).unwrap();
        assert_eq!(state_of(&s, id), "failed");
        // With a saved Endpoint the same question gets Skip.
        let ((s, saw_, _, _tmp), _, _) = offering(false, LONG, heard);
        ask_first(&s);
        stopped(&s);
        let ask = asks(&saw(&saw_)).pop().unwrap().unwrap();
        assert_eq!((ask["name"].as_str(), ask["skip"].as_bool()), (Some("Cloud"), Some(true)));
        // The setting is an Endpoint whose provider is gone: Now (Local) would not be what the countdown runs, so
        // nothing is asked and it is written up as before.
        let ((s, saw_, _, _tmp), p, _) = offering(true, LONG, heard);
        ask_first(&s);
        crate::ai::remove(&mut s.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        let id = stopped(&s);
        done(&saw_, id);
        assert_eq!(asks(&saw(&saw_)), Vec::<Option<serde_json::Value>>::new());
    }

    #[test]
    fn with_no_usable_saved_endpoint_nothing_is_asked() {
        // AC22, AC23, AC45, AC34
        let (s, saw_, _, _tmp) = rig(true, Mic::Allowed, false, Call(vec![]), LONG);
        let id = one_meeting(&s, &saw_);
        assert!(saw(&saw_).contains(&Saw::Notes(id, "done".into(), 1.0, None)));
        crate::storage::write_text(&s.db.lock().unwrap(), crate::ai::OFFER, "garbage").unwrap();
        let id = stopped(&s);
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        let ((s2, saw2, _, _tmp2), p, _) = offering(false, LONG, heard);
        crate::ai::remove(&mut s2.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        one_meeting(&s2, &saw2);
        // Not set, while another provider's Endpoint is saved: no question, and it fails as before.
        let ((s3, saw3, _, _tmp3), p, _) = offering(true, LONG, heard);
        let other = crate::ai::add(&s3.db.lock().unwrap(), &crate::ai::tests::Memory::default(), "openai", "Other", "http://localhost:9/v1", "").unwrap().id;
        crate::ai::remove(&mut s3.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        crate::ai::save_endpoint(&s3.db.lock().unwrap(), crate::ai::OFFER, other, "m").unwrap();
        let id = one_meeting(&s3, &saw3);
        assert!(saw(&saw3).contains(&Saw::Notes(id, "failed".into(), 0.0, Some("Transcription incomplete (0 of 1): Meeting speech-to-text: Not set".into()))));
        for v in [saw(&saw_), saw(&saw2), saw(&saw3)] {
            assert_eq!(asks(&v), Vec::<Option<serde_json::Value>>::new());
        }
    }

    #[test]
    fn at_launch_nothing_is_asked_and_each_meeting_is_written_up_with_its_pick_else_the_setting() {
        // AC25, AC50
        let ((s, saw_, _, _tmp), p, bodies) = offering(true, LONG, heard);
        let (none, local) = (stopped(&s), stopped(&s)); // `none` is written up with the setting when `local` stops
        until(&saw_, |v| v.contains(&Saw::FollowUp(none)));
        stt::keep(&s.db.lock().unwrap(), local, Some(&stt::Pick::Local { model: None })).unwrap();
        let unpicked = { s.start(); let id = id_of(&s); s.meetings.stop().unwrap(); id }; // the app quit here
        saw_.lock().unwrap().clear();
        let sent = bodies.lock().unwrap().len();
        s.resume();
        until(&saw_, |v| v.contains(&Saw::FollowUp(local)) && v.contains(&Saw::FollowUp(unpicked)));
        assert_eq!(asks(&saw(&saw_)).len(), 0);
        assert_eq!((endpoint_of(&s, local), endpoint_of(&s, unpicked)), (None, Some("Cloud".into())));
        assert_eq!(bodies.lock().unwrap().len(), sent + 1, "the Local pick sent nothing");

        let ((s, saw_, _, _tmp), _, bodies) = offering(false, LONG, heard);
        let id = stopped(&s);
        stt::keep(&s.db.lock().unwrap(), id, Some(&stt::Pick::Endpoint { provider: p, model: "whisper".into() })).unwrap();
        s.resume();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((endpoint_of(&s, id), bodies.lock().unwrap().len()), (Some("Cloud".into()), 1));
    }

    #[test]
    fn a_pick_uses_the_endpoint_the_pill_named_even_if_another_test_replaced_it() {
        // AC44
        let ((s, saw_, _, _tmp), _, bodies) = offering(false, LONG, heard);
        let id = stopped(&s);
        let (base, others) = crate::ai::tests::server(heard);
        let q = crate::ai::add(&s.db.lock().unwrap(), &crate::ai::tests::Memory::default(), "openai", "Other", &base, "").unwrap().id;
        crate::ai::save_endpoint(&s.db.lock().unwrap(), crate::ai::OFFER, q, "other").unwrap();
        s.choose(id, true).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((endpoint_of(&s, id), bodies.lock().unwrap().len(), others.lock().unwrap().len()), (Some("Cloud".into()), 1, 0));
    }

    /// A server that fails until `ok` is set.
    fn flaky(ok: Arc<AtomicBool>) -> impl Fn(&str, usize, &[u8]) -> (u16, String) + Send + 'static {
        move |a, b, c| if ok.load(Ordering::SeqCst) { heard(a, b, c) } else { (500, r#"{"error":{"message":"down"}}"#.into()) }
    }

    #[test]
    fn try_again_uses_the_meetings_pick_and_without_one_the_setting() {
        // AC48, AC49, AC52, AC53
        let ((s, saw_, fail, _tmp), _, bodies) = offering(true, LONG, heard);
        fail.store(true, Ordering::SeqCst);
        let id = stopped(&s);
        s.choose(id, false).unwrap();
        done(&saw_, id);
        fail.store(false, Ordering::SeqCst);
        s.retry(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id)), (0, None), "picked Local: nothing sent");

        let ok = Arc::new(AtomicBool::new(false));
        let ((s, saw_, _, _tmp), _, bodies) = offering(false, LONG, flaky(ok.clone()));
        let id = stopped(&s);
        s.choose(id, true).unwrap();
        done(&saw_, id);
        ok.store(true, Ordering::SeqCst);
        s.retry(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(endpoint_of(&s, id), Some("Cloud".into()));
        assert_eq!(stt::saved(&s.db.lock().unwrap()).unwrap(), stt::Pick::Local { model: None });
        assert!(bodies.lock().unwrap().len() >= 2);

        // No pick, or one that doesn't parse: the setting, here the Endpoint.
        for pick in [None, Some("nonsense")] {
            let ((s, saw_, fail, _tmp), _, bodies) = offering(true, Duration::from_millis(1), flaky(Arc::new(AtomicBool::new(false))));
            let id = stopped(&s);
            done(&saw_, id);
            s.db.lock().unwrap().execute("UPDATE meeting SET stt_pick = ?1 WHERE id = ?2", rusqlite::params![pick, id]).unwrap();
            fail.store(true, Ordering::SeqCst); // the Local model would fail: only the Endpoint is tried
            saw_.lock().unwrap().clear();
            let sent = bodies.lock().unwrap().len();
            s.retry(id).unwrap();
            done(&saw_, id);
            assert!(bodies.lock().unwrap().len() > sent, "{pick:?}");
        }
    }

    #[test]
    fn a_picked_endpoint_that_is_gone_fails_try_again_and_launch_without_falling_back() {
        // AC51
        let ok = Arc::new(AtomicBool::new(false));
        let ((s, saw_, _, _tmp), p, _) = offering(false, LONG, flaky(ok));
        let id = stopped(&s);
        s.choose(id, true).unwrap();
        done(&saw_, id);
        crate::ai::remove(&mut s.db.lock().unwrap(), &crate::ai::tests::Memory::default(), p).unwrap();
        let gone = Saw::Notes(id, "failed".into(), 0.0, Some("Transcription incomplete (0 of 1): That provider no longer exists".into()));
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        assert!(done(&saw_, id).contains(&gone), "{:?}", saw(&saw_));
        s.db.lock().unwrap().execute("UPDATE meeting SET state = 'recorded' WHERE id = ?1", [id]).unwrap();
        saw_.lock().unwrap().clear();
        s.resume();
        assert!(done(&saw_, id).contains(&gone), "{:?}", saw(&saw_));
        assert!(s.meetings.failed(id));
    }

    #[test]
    fn transcribe_locally_keeps_the_pick_and_transcribe_again_keeps_its_choice() {
        // AC54, AC55, AC26 (Q40)
        let ((s, saw_, _, _tmp), p, _) = offering(false, LONG, flaky(Arc::new(AtomicBool::new(false))));
        let id = stopped(&s);
        s.choose(id, true).unwrap();
        done(&saw_, id);
        let pick = Some(stt::Pick::Endpoint { provider: p, model: "whisper".into() });
        s.retry_local(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(picked(&s, id), pick);
        s.again(id, &stt::Pick::Local { model: None }).unwrap();
        assert_eq!(picked(&s, id), Some(stt::Pick::Local { model: None }));
        until(&saw_, |v| count(v, |x| *x == Saw::FollowUp(id)) >= 2);
        // A Local model picked by name is kept with its name.
        s.again(id, &stt::Pick::Local { model: Some("base".into()) }).unwrap();
        until(&saw_, |v| count(v, |x| *x == Saw::FollowUp(id)) >= 3);
        let db = s.db.lock().unwrap();
        let raw: String = db.query_row("SELECT stt_pick FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(raw, r#"{"kind":"local","model":"base"}"#);
        assert_eq!((stt::saved(&db).unwrap(), stt::offered(&db).unwrap()), (stt::Pick::Local { model: None }, pick), "the setting and the saved Endpoint stay");
    }

    /// Makes every write of `column` on meetings fail, as a full disk would.
    fn refuse(s: &MeetingSession, column: &str) {
        s.db.lock().unwrap().execute_batch(&format!("CREATE TRIGGER no_{column} BEFORE UPDATE OF {column} ON meeting BEGIN SELECT RAISE(ABORT, 'disk full'); END;")).unwrap();
    }

    #[test]
    fn a_stop_with_nothing_recording_or_whose_save_fails_asks_nothing() {
        // AC24
        let ((s, saw_, _, _tmp), _, _) = offering(true, LONG, heard);
        s.stop();
        s.start();
        refuse(&s, "state");
        s.stop();
        std::thread::sleep(Duration::from_millis(30));
        let v = saw(&saw_);
        assert!(v.iter().any(|x| matches!(x, Saw::Notify(t, _) if t == "Couldn’t save the recording")), "{v:?}");
        assert_eq!(asks(&v), Vec::<Option<serde_json::Value>>::new());
    }

    #[test]
    fn a_pick_that_cant_be_saved_still_decides_the_write_up_and_the_page_is_told() {
        // AC64: a Local click with the default on the Endpoint sends nothing, saved or not.
        let ((s, saw_, _, _tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, None));
        assert!(v.contains(&Saw::Unsaved(id, "Your pick (Local) couldn’t be saved: disk full. Myna still uses it for this meeting.".into())), "{v:?}");
        // And the other way: an Endpoint click with the default on Local uses the Endpoint.
        let ((s, saw_, _, _tmp), _, bodies) = offering(false, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, true).unwrap();
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id)), (1, Some("Cloud".into())));
        assert!(v.contains(&Saw::Unsaved(id, "Your pick (Cloud) couldn’t be saved: disk full. Myna still uses it for this meeting.".into())), "AC69: {v:?}");
    }

    /// Where a pick the database refused is kept, beside the meeting's recording.
    fn pick_file(tmp: &tempfile::TempDir, id: i64) -> std::path::PathBuf {
        tmp.path().join(format!("meetings/{id}/stt_pick.json"))
    }

    #[test]
    fn an_unsaved_local_pick_holds_on_try_again_and_is_saved_once_the_database_works() {
        // AC67, AC69: the default is the Endpoint, the Local pick can't be saved, and its write-up fails.
        let ((s, saw_, fail, tmp), _, bodies) = offering(true, LONG, heard);
        fail.store(true, Ordering::SeqCst);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        let note = Saw::Unsaved(id, "Your pick (Local) couldn’t be saved: disk full. Myna still uses it for this meeting.".into());
        assert!(done(&saw_, id).contains(&note), "{:?}", saw(&saw_));
        // Try again while the database still refuses: the pick holds, and the page is told again.
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        assert!(done(&saw_, id).contains(&note), "{:?}", saw(&saw_));
        // Try again once it works: the Local model, and the pick is saved at last.
        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap();
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert!(!v.iter().any(|x| matches!(x, Saw::Unsaved(..))), "{v:?}");
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
        assert!(!pick_file(&tmp, id).exists(), "the file goes once the database has the pick");
    }

    /// A new launch on the same data: nothing in memory.
    fn relaunch(s: &MeetingSession, tmp: &tempfile::TempDir) -> (Arc<MeetingSession>, Arc<Mutex<Vec<Saw>>>) {
        let meetings = Meetings::new(s.db.clone(), tmp.path().into(), Box::new(Fake(crate::runtime::RATE as usize)), Box::new(Call(vec![]))).without_backoff();
        let saw = Arc::new(Mutex::new(vec![]));
        let world = Scripted { mic: Mutex::new(Mic::Allowed), on_ask: Mic::Allowed, denied: false, fail: Default::default(), saw: saw.clone(), keys: Default::default() };
        (MeetingSession::new(Box::new(world), s.db.clone(), meetings, LONG, LONG), saw)
    }

    #[test]
    fn an_unsaved_pick_is_kept_beside_the_recording_and_a_launch_uses_it() {
        // AC68
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(std::fs::read_to_string(pick_file(&tmp, id)).ok().and_then(|j| serde_json::from_str(&j).ok()), Some(stt::Pick::Local { model: None }));
        // The app quit partway through, and the database works again at the next launch.
        s.db.lock().unwrap().execute_batch(&format!("DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id};")).unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
        assert!(!pick_file(&tmp, id).exists());
    }

    #[test]
    fn a_pick_file_that_cant_be_read_fails_the_write_up_with_words_that_point_to_transcribe_again() {
        // AC71 (C36, Q26), AC68 (P5): the default is the Endpoint, so nothing sent shows nothing fell back to it.
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        s.db.lock().unwrap().execute_batch(&format!("DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id};")).unwrap();
        std::fs::write(pick_file(&tmp, id), "{").unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        let unread = Saw::Notes(id, "failed".into(), 0.0, Some("Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up. The file is damaged.".into()));
        s.resume();
        assert!(done(&saw_, id).contains(&unread), "{:?}", saw(&saw_));
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        assert!(done(&saw_, id).contains(&unread), "{:?}", saw(&saw_));
        let row = meeting::list(&s.db.lock().unwrap()).unwrap().into_iter().find(|r| r.id == id).unwrap();
        assert!(row.unread_pick && !row.incomplete, "the page offers Transcribe again, not Try again");
        assert!(bodies.lock().unwrap().is_empty());
    }

    #[test]
    fn a_pick_file_that_cant_be_opened_fails_the_write_up_as_an_unread_pick() {
        // C78 (AC71, P5): a folder where the pick file goes can't be opened; it isn't read as no pick.
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        s.db.lock().unwrap().execute_batch(&format!("DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id};")).unwrap();
        std::fs::remove_file(pick_file(&tmp, id)).unwrap();
        std::fs::create_dir(pick_file(&tmp, id)).unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        let v = done(&saw_, id);
        assert!(v.iter().any(|x| matches!(x, Saw::Notes(i, st, _, Some(e)) if *i == id && st == "failed" && e.starts_with(meeting::UNREAD_PICK) && e.contains("Couldn't open the file: "))), "{v:?}");
        assert_eq!(bodies.lock().unwrap().len(), 0);
    }

    /// What the test Endpoint was sent, one body per upload.
    type Uploads = Arc<Mutex<Vec<Vec<u8>>>>;

    /// Makes `path` immutable (`on`), so it can't be removed, as a file another app locked would be; or lets it go.
    fn immutable(path: &std::path::Path, on: bool) {
        let ok = std::process::Command::new("chflags").arg(if on { "uchg" } else { "nouchg" }).arg(path).status().unwrap().success();
        assert!(ok, "chflags {}", path.display());
    }

    /// Meeting `id`'s Endpoint pick, refused by the database, so it sits in memory and beside the recording; with
    /// the default on Local. How many uploads the Endpoint got for it comes back too.
    fn refused_endpoint_pick() -> (Rig, i64, Uploads, usize) {
        let (r, _, bodies) = offering(false, LONG, heard);
        let id = stopped(&r.0);
        refuse(&r.0, "stt_pick");
        r.0.choose(id, true).unwrap();
        done(&r.1, id);
        r.0.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap();
        let sent = bodies.lock().unwrap().len();
        assert_eq!((endpoint_of(&r.0, id), sent), (Some("Cloud".into()), 1));
        (r, id, bodies, sent)
    }

    #[test]
    fn a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id() {
        // AC72 (C42, Q27), AC76 (Q29): the file can't be removed, so Delete leaves it and so does the next start. It
        // names the start of the meeting it was written for, which isn't the new one's.
        let ((s, saw_, _, tmp), a, bodies, sent) = refused_endpoint_pick();
        let file = pick_file(&tmp, a);
        immutable(&file, true);
        s.delete(Some(a)).unwrap();
        let b = stopped(&s);
        s.give_way(); // the pill's question ends with no pick: the default
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(b)));
        let left = file.exists();
        immutable(&file, false);
        assert_eq!((b, left), (a, true), "the id came back, and the file is still there");
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, b), picked(&s, b)), (sent, None, None), "{v:?}");
    }

    #[test]
    fn transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_replaced() {
        // AC73 (C43, C40, Q40): Transcribe again on Local with the old Endpoint pick's file locked, and the Local model
        // failing.
        let ((s, saw_, fail, tmp), id, bodies, sent) = refused_endpoint_pick();
        let file = pick_file(&tmp, id);
        immutable(&file, true);
        fail.store(true, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        let again = s.again(id, &stt::Pick::Local { model: None });
        let retry = s.retry(id);
        let (r, saw_r) = relaunch(&s, &tmp);
        r.resume();
        immutable(&file, false);
        assert!(again.as_ref().is_err_and(|e| e.starts_with("Couldn't save this meeting's pick: ")), "{again:?}");
        assert_eq!(retry, Err("That meeting isn't waiting to be tried again.".into()), "the meeting is as it was");
        assert!(!saw(&saw_).iter().chain(saw(&saw_r).iter()).any(|x| matches!(x, Saw::Notes(..))), "no write-up ran");
        assert_eq!(bodies.lock().unwrap().len(), sent);
        assert_eq!((picked(&s, id), s.unsaved.lock().unwrap().get(&id).map(|p| p.0.clone())), (None, Some(stt::Pick::Endpoint { provider: 1, model: "whisper".into() })), "the pick is as it was");
        // Once the file can be replaced, Transcribe again keeps Local: Try again and a launch use it.
        s.again(id, &stt::Pick::Local { model: None }).unwrap();
        assert!(!pick_file(&tmp, id).exists());
        done(&saw_, id);
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        done(&saw_, id);
        s.db.lock().unwrap().execute("UPDATE meeting SET state = 'recorded' WHERE id = ?1", [id]).unwrap();
        let (r, saw_r) = relaunch(&s, &tmp);
        r.resume();
        done(&saw_r, id);
        assert_eq!((bodies.lock().unwrap().len(), picked(&s, id)), (sent, Some(stt::Pick::Local { model: None })));
    }

    #[test]
    fn transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick() {
        // AC79 (C66, C67, Q33): the default is the Endpoint, the Local pick can't be saved, and its write-up fails.
        let ((s, saw_, fail, tmp), _, bodies) = offering(true, LONG, heard);
        fail.store(true, Ordering::SeqCst);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        // Q41 (a): Transcribe again goes on, as a click on the pill does, and says the pick couldn't be saved.
        saw_.lock().unwrap().clear();
        assert_eq!(s.again(id, &stt::Pick::Local { model: None }), Ok(()));
        let note = Saw::Unsaved(id, "Your pick (Local) couldn’t be saved: disk full. Myna still uses it for this meeting.".into());
        assert!(done(&saw_, id).contains(&note), "AC69: {:?}", saw(&saw_));
        assert!(pick_file(&tmp, id).exists() && s.unsaved.lock().unwrap().contains_key(&id), "the pick stands, in the file and in memory");
        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap();
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
    }

    /// Turns every commit on the connection into a rollback, as a disk-full or I/O error at `COMMIT` does in WAL mode.
    unsafe extern "C" fn roll_back(_: *mut std::ffi::c_void) -> std::ffi::c_int {
        1
    }

    #[test]
    fn transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick() {
        // AC79 (C81, C82, Q42): the column's write is one statement, and its commit is refused.
        let ((s, saw_, fail, tmp), _, bodies) = offering(true, LONG, heard);
        fail.store(true, Ordering::SeqCst);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        {
            let db = s.db.lock().unwrap();
            db.execute_batch("DROP TRIGGER no_stt_pick").unwrap();
            // SAFETY: the handle is the live connection, held under its lock; the hook reads no state.
            unsafe { rusqlite::ffi::sqlite3_commit_hook(db.handle(), Some(roll_back), std::ptr::null_mut()) };
        }
        saw_.lock().unwrap().clear(); // or the next `done` matches the first run's `failed`, and `retry` races the second run
        let again = s.again(id, &stt::Pick::Local { model: None });
        {
            let db = s.db.lock().unwrap();
            // SAFETY: as above; `None` removes the hook.
            unsafe { rusqlite::ffi::sqlite3_commit_hook(db.handle(), None, std::ptr::null_mut()) };
        }
        assert_eq!(again, Ok(()), "Q41 (a): it goes on");
        done(&saw_, id);
        assert!(pick_file(&tmp, id).exists() && s.unsaved.lock().unwrap().contains_key(&id), "the pick stands, in the file and in memory");
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
    }

    #[test]
    fn a_damaged_pick_file_does_not_block_transcribe_again() {
        // C81: Transcribe again is the way out a damaged pick file's error names, so reading the file can't stop it.
        let ((s, saw_, _, tmp), id, _, _) = refused_endpoint_pick();
        s.unsaved.lock().unwrap().remove(&id); // as after a relaunch: only the file has the pick
        std::fs::write(pick_file(&tmp, id), "not json").unwrap();
        saw_.lock().unwrap().clear();
        assert_eq!(s.again(id, &stt::Pick::Local { model: None }), Ok(()));
        done(&saw_, id);
        assert_eq!((pick_file(&tmp, id).exists(), picked(&s, id)), (false, Some(stt::Pick::Local { model: None })));
    }

    #[test]
    fn a_pick_the_database_refuses_is_kept_beside_the_recording_even_when_the_meeting_cant_be_read() {
        // AC76 (C69, Q34): the start the file names comes from the session, so a relaunch still has the Local pick.
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.db.lock().unwrap().execute_batch("ALTER TABLE meeting RENAME COLUMN started TO x").unwrap();
        s.choose(id, false).unwrap();
        done(&saw_, id);
        let kept = pick_file(&tmp, id).exists();
        s.db.lock().unwrap().execute_batch(&format!("ALTER TABLE meeting RENAME COLUMN x TO started; DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id};")).unwrap();
        assert!(kept, "the pick file is written");
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
    }

    /// AC80's setup (C70, Q35): the default is the Endpoint; meeting a's Endpoint pick file outlives Delete, locked;
    /// meeting b takes a's id, its Local pick is saved, and its write-up fails. Unlock the file before asserting.
    fn local_pick_over_a_locked_foreign_file() -> (Rig, i64, std::path::PathBuf, Uploads, usize) {
        let ((s, saw_, fail, tmp), _, bodies) = offering(true, LONG, heard);
        let a = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(a, true).unwrap();
        done(&saw_, a);
        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap();
        let file = pick_file(&tmp, a);
        immutable(&file, true);
        s.delete(Some(a)).unwrap();
        saw_.lock().unwrap().clear();
        fail.store(true, Ordering::SeqCst);
        let b = stopped(&s);
        assert_eq!(b, a);
        s.choose(b, false).unwrap();
        done(&saw_, b);
        let sent = bodies.lock().unwrap().len();
        ((s, saw_, fail, tmp), b, file, bodies, sent)
    }

    #[test]
    fn the_notes_say_when_a_failure_is_a_pick_that_cant_be_read() {
        // AC84: the pill matches the field, not the sentence (C58).
        let unread = "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up. The file is damaged.";
        assert_eq!(notes_payload(7, "failed", 0.0, Some(unread))["unread_pick"], true);
        assert_eq!(notes_payload(7, "failed", 0.0, Some("disk full"))["unread_pick"], false);
        assert_eq!(notes_payload(7, "done", 1.0, None), serde_json::json!({ "id": 7, "state": "done", "progress": 1.0, "error": null, "unread_pick": false }));
    }

    #[test]
    fn a_click_on_local_over_a_pick_file_that_cant_be_replaced_still_keeps_the_pick() {
        // AC85 (Q42): the click's write-up failed; Try again uses the pick, not the default (the Endpoint).
        let ((s, saw_, fail, _tmp), b, file, bodies, sent) = local_pick_over_a_locked_foreign_file();
        let clicked = picked(&s, b);
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(b).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(b)));
        immutable(&file, false);
        assert_eq!((clicked, bodies.lock().unwrap().len()), (Some(stt::Pick::Local { model: None }), sent));
    }

    #[test]
    fn transcribe_again_that_cant_replace_another_meetings_pick_file_keeps_the_column_pick() {
        // AC80 (C70, Q35, Q40), and AC85: the click on Local before it reached the column past the locked file.
        let ((s, saw_, fail, _tmp), b, file, bodies, sent) = local_pick_over_a_locked_foreign_file();
        let clicked = picked(&s, b);
        let again = s.again(b, &stt::Pick::Local { model: None });
        let after_again = picked(&s, b);
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(b).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(b)));
        immutable(&file, false);
        assert_eq!(clicked, Some(stt::Pick::Local { model: None }), "AC85");
        assert!(again.as_ref().is_err_and(|e| e.starts_with("Couldn't save this meeting's pick: ")), "{again:?}");
        assert_eq!(after_again, Some(stt::Pick::Local { model: None }));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, b), picked(&s, b)), (sent, None, Some(stt::Pick::Local { model: None })));
    }

    #[test]
    fn transcribe_again_that_cant_replace_the_file_writes_nothing_to_the_database() {
        // C79 (AC80, AC73, Q42): the file is step 1, so its failure comes before any write, and a database that would
        // refuse a later write changes nothing.
        let ((s, saw_, fail, _tmp), b, file, bodies, sent) = local_pick_over_a_locked_foreign_file();
        s.db.lock().unwrap().execute_batch("CREATE TRIGGER no_restore BEFORE UPDATE OF stt_pick ON meeting WHEN NEW.stt_pick IS NOT NULL BEGIN SELECT RAISE(ABORT, 'disk full'); END;").unwrap();
        let again = s.again(b, &stt::Pick::Local { model: None });
        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_restore").unwrap();
        let after_again = picked(&s, b);
        fail.store(false, Ordering::SeqCst);
        saw_.lock().unwrap().clear();
        s.retry(b).unwrap();
        until(&saw_, |v| v.contains(&Saw::FollowUp(b)));
        immutable(&file, false);
        assert!(again.as_ref().is_err_and(|e| e.starts_with("Couldn't save this meeting's pick: ")), "{again:?}");
        assert_eq!((after_again, bodies.lock().unwrap().len(), endpoint_of(&s, b)), (Some(stt::Pick::Local { model: None }), sent, None));
        assert!(!s.unsaved.lock().unwrap().contains_key(&b), "memory is as it was");
    }

    #[test]
    fn transcribe_again_that_cant_remove_the_file_keeps_a_pick_this_build_cant_read() {
        // C80 (AC80, Compatibility): a pick kind a newer Myna wrote stays exactly as it was.
        let ((s, _, _, _tmp), b, file, _, _) = local_pick_over_a_locked_foreign_file();
        let raw = || -> Option<String> { s.db.lock().unwrap().query_row("SELECT stt_pick FROM meeting WHERE id = ?1", [b], |r| r.get(0)).unwrap() };
        s.db.lock().unwrap().execute("UPDATE meeting SET stt_pick = ?1 WHERE id = ?2", rusqlite::params![r#"{"kind":"future"}"#, b]).unwrap();
        let again = s.again(b, &stt::Pick::Local { model: None });
        let after_again = raw();
        immutable(&file, false);
        assert!(again.is_err(), "{again:?}");
        assert_eq!(after_again.as_deref(), Some(r#"{"kind":"future"}"#));
    }

    #[test]
    fn a_try_again_racing_transcribe_again_uses_transcribe_agains_choice() {
        // AC81 (C71, C72, Q40): a Try again's write-up starts while Transcribe again holds the database lock and sets
        // the pick. The test holds the lock only around code that doesn't take it; the write-up's own thread waits for it.
        let ((s, saw_, _, tmp), id, bodies, sent) = refused_endpoint_pick();
        saw_.lock().unwrap().clear();
        {
            let db = s.db.lock().unwrap();
            s.write_up(id, With::Own, true);
            std::thread::sleep(Duration::from_millis(100));
            let started = meeting::started(&db, id).unwrap();
            s.save_pick(&db, id, &stt::Pick::Local { model: None }, started, true).unwrap();
        }
        done(&saw_, id);
        assert_eq!((picked(&s, id), pick_file(&tmp, id).exists()), (Some(stt::Pick::Local { model: None }), false));
        assert_eq!(bodies.lock().unwrap().len(), sent, "the write-up used Local");
    }

    #[test]
    fn a_local_pick_saved_after_the_clock_stepped_back_is_still_used() {
        // AC76 (C48, Q29): the pick file looks older than the meeting, but it names the meeting's start.
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        let started: i64 = s.db.lock().unwrap().query_row("SELECT started FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap();
        let file: serde_json::Value = serde_json::from_slice(&std::fs::read(pick_file(&tmp, id)).unwrap()).unwrap();
        assert_eq!(file["started"], started, "{file}");
        let back = std::time::UNIX_EPOCH + Duration::from_millis(started as u64) - Duration::from_secs(120);
        std::fs::File::options().write(true).open(pick_file(&tmp, id)).unwrap().set_modified(back).unwrap();
        s.db.lock().unwrap().execute_batch(&format!("DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id};")).unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, id), picked(&s, id)), (0, None, Some(stt::Pick::Local { model: None })));
    }

    #[test]
    fn a_database_error_reading_the_meeting_fails_with_its_reason_not_as_an_unreadable_pick() {
        // C51 (AC65): the pick file is there, and reading the meeting's start fails.
        let ((s, saw_, _, tmp), _, bodies) = offering(true, LONG, heard);
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, false).unwrap();
        done(&saw_, id);
        s.db.lock().unwrap().execute_batch(&format!("DROP TRIGGER no_stt_pick; UPDATE meeting SET state = 'recorded' WHERE id = {id}; ALTER TABLE meeting RENAME COLUMN started TO x;")).unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        let v = done(&saw_, id);
        s.db.lock().unwrap().execute_batch("ALTER TABLE meeting RENAME COLUMN x TO started").unwrap();
        assert!(v.iter().any(|x| matches!(x, Saw::Notes(i, st, _, Some(e)) if *i == id && st == "failed" && e.starts_with("Couldn't read the meeting: no such column: started"))), "{v:?}");
        let row = meeting::list(&s.db.lock().unwrap()).unwrap().into_iter().find(|r| r.id == id).unwrap();
        assert!(row.state == "failed" && !row.unread_pick, "Try again is offered: it works once the database does");
        assert!(bodies.lock().unwrap().is_empty());
    }

    #[test]
    fn delete_and_clear_all_forget_the_unsaved_pick_of_exactly_the_meetings_they_deleted() {
        // AC74 (C44, C41): a recording starts while Delete runs and its row takes the deleted meeting's id.
        for clear_all in [false, true] {
            let ((s, saw_, _, tmp), x, bodies, sent) = refused_endpoint_pick();
            let folder = tmp.path().join(format!("meetings/{x}"));
            let mic = std::fs::read(folder.join("mic.wav")).unwrap();
            s.db.lock().unwrap().execute_batch(&format!("CREATE TEMP TRIGGER reuse AFTER DELETE ON meeting WHEN OLD.id = {x} BEGIN INSERT INTO meeting(started, ended, state) VALUES (OLD.started, OLD.ended, 'recorded'); END;")).unwrap();
            s.delete(if clear_all { None } else { Some(x) }).unwrap();
            s.db.lock().unwrap().execute_batch("DROP TRIGGER reuse").unwrap();
            assert_eq!(s.meetings.unfinished(), [x], "the new meeting has the deleted one's id");
            // shortcut: Delete removes the folder after the rows, so it took the new meeting's recording too (C49, #495);
            // put back here so the write-up runs. Assert what Delete leaves of the folder once #495 is fixed.
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("mic.wav"), &mic).unwrap();
            saw_.lock().unwrap().clear();
            s.resume();
            let v = until(&saw_, |v| v.contains(&Saw::FollowUp(x)));
            assert_eq!((bodies.lock().unwrap().len(), endpoint_of(&s, x)), (sent, None), "clear all: {clear_all}, {v:?}");
        }
    }

    #[test]
    fn a_launch_write_ups_unsaved_note_is_there_for_the_page_until_the_write_up_ends() {
        // AC75 (C37, C46): the main window reads the note when it loads, after the launch said it.
        let go = Arc::new(AtomicBool::new(true));
        let g = go.clone();
        let ((s, saw_, _, tmp), _, _) = offering(false, LONG, move |a, b, c| {
            while !g.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(2));
            }
            heard(a, b, c)
        });
        let id = stopped(&s);
        refuse(&s, "stt_pick");
        s.choose(id, true).unwrap();
        done(&saw_, id);
        assert_eq!(s.unsaved_notes(), Default::default(), "the write-up ended: nothing to show");
        // The app quit before the write-up was kept, and the database still refuses at the next launch.
        go.store(false, Ordering::SeqCst);
        s.db.lock().unwrap().execute("UPDATE meeting SET state = 'recorded' WHERE id = ?1", [id]).unwrap();
        std::fs::remove_file(tmp.path().join(format!("meetings/{id}/endpoint.json"))).unwrap();
        let (s, saw_) = relaunch(&s, &tmp);
        s.resume();
        until(&saw_, |v| v.iter().any(|x| matches!(x, Saw::Unsaved(..))));
        let note = "Your pick (Cloud) couldn’t be saved: disk full. Myna still uses it for this meeting.".to_string();
        assert_eq!(s.unsaved_notes(), [(id, note)].into());
        go.store(true, Ordering::SeqCst);
        until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(s.unsaved_notes(), Default::default());
    }

    #[test]
    fn give_way_tells_the_pill_under_the_pending_lock_so_a_newer_question_stays() {
        // AC70 (C22): meeting 2 stops while give_way is still telling the pill meeting 1's question is over.
        let ((s, saw_, _, _tmp), _, _) = offering(true, LONG, heard);
        let one = stopped(&s);
        s.start();
        let two = id_of(&s);
        let (entered, inside) = std::sync::mpsc::channel();
        let t = {
            let s = s.clone();
            std::thread::spawn(move || {
                SLOW_END.set(Some(entered));
                s.give_way();
            })
        };
        inside.recv().unwrap(); // give_way is telling the pill, under the lock (C45: a signal, not a sleep)
        s.stop();
        t.join().unwrap();
        let last = asks(&saw(&saw_)).last().cloned().flatten();
        assert_eq!(last.and_then(|a| a["id"].as_i64()), Some(two), "{:?}", saw(&saw_));
        assert_eq!(s.pending.lock().unwrap().as_ref().map(|p| p.id), Some(two));
        done(&saw_, one);
    }

    #[test]
    fn a_pick_that_cant_be_read_fails_try_again_and_launch_and_sends_nothing() {
        // AC65
        let ((s, saw_, fail, _tmp), _, bodies) = offering(true, LONG, heard);
        fail.store(true, Ordering::SeqCst);
        let id = stopped(&s);
        s.choose(id, false).unwrap();
        done(&saw_, id);
        fail.store(false, Ordering::SeqCst);
        s.db.lock().unwrap().execute_batch("ALTER TABLE meeting RENAME COLUMN stt_pick TO x").unwrap();
        let unread = |v: &[Saw]| v.iter().any(|x| matches!(x, Saw::Notes(i, st, _, Some(e)) if *i == id && st == "failed" && e.contains("Couldn't read the meeting's pick")));
        saw_.lock().unwrap().clear();
        s.retry(id).unwrap();
        assert!(unread(&done(&saw_, id)), "{:?}", saw(&saw_));
        s.db.lock().unwrap().execute("UPDATE meeting SET state = 'recorded' WHERE id = ?1", [id]).unwrap();
        saw_.lock().unwrap().clear();
        s.resume();
        assert!(unread(&done(&saw_, id)), "{:?}", saw(&saw_));
        assert!(bodies.lock().unwrap().is_empty());
    }

    #[test]
    fn a_call_offer_ends_the_question_and_the_default_writes_the_meeting_up() {
        // AC63
        let ((s, saw_, _, _tmp), _, bodies) = offering(true, LONG, heard);
        s.give_way(); // nothing asked: nothing happens
        assert_eq!(saw(&saw_), vec![]);
        let id = stopped(&s);
        s.give_way();
        let v = until(&saw_, |v| v.contains(&Saw::FollowUp(id)));
        assert_eq!(asks(&v).last(), Some(&None), "the pill can show Start notes");
        assert_eq!((endpoint_of(&s, id), bodies.lock().unwrap().len(), picked(&s, id)), (Some("Cloud".into()), 1, None));
        assert_eq!(s.choose(id, false), Err("That meeting is already being written up.".into()));
    }

    #[test]
    fn transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails() {
        // AC82 (Q40, C84): the default is the Endpoint, every choice is Local and the Local model fails. Each cell keeps
        // the Local pick one way, breaks the pick file and the database one way while Transcribe again runs, then lets
        // the database work again and clicks Try again. Any upload is a failed cell.
        let mut red = vec![];
        for store in ["column", "unsaved", "file-only"] {
            for file in ["none", "locked", "damaged", "dir"] {
                for dbf in ["none", "refuse-write", "refuse-commit"] {
                    let ((s, saw_, fail, tmp), _, bodies) = offering(true, LONG, heard);
                    fail.store(true, Ordering::SeqCst);
                    let id = stopped(&s);
                    if store != "column" {
                        refuse(&s, "stt_pick");
                    }
                    s.choose(id, false).unwrap();
                    done(&saw_, id);
                    if store != "column" {
                        s.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap();
                    }
                    if store == "file-only" {
                        s.unsaved.lock().unwrap().remove(&id); // as after a relaunch
                    }
                    let pf = pick_file(&tmp, id);
                    match file {
                        "locked" => {
                            if !pf.exists() {
                                // Another meeting's leftover Endpoint pick, so a lost Local pick would show.
                                s.meetings.keep_pick_file(id, &stt::offered(&s.db.lock().unwrap()).unwrap().unwrap(), 0).unwrap();
                            }
                            immutable(&pf, true);
                        }
                        "damaged" => std::fs::write(&pf, "not json").unwrap(),
                        "dir" => {
                            let _ = std::fs::remove_file(&pf);
                            std::fs::create_dir(&pf).unwrap();
                        }
                        _ => {}
                    }
                    match dbf {
                        "refuse-write" => refuse(&s, "stt_pick"),
                        // SAFETY: the live connection, under its lock; the hook reads no state.
                        "refuse-commit" => unsafe {
                            rusqlite::ffi::sqlite3_commit_hook(s.db.lock().unwrap().handle(), Some(roll_back), std::ptr::null_mut());
                        },
                        _ => {}
                    }
                    saw_.lock().unwrap().clear();
                    let again = s.again(id, &stt::Pick::Local { model: None });
                    match dbf {
                        "refuse-write" => s.db.lock().unwrap().execute_batch("DROP TRIGGER no_stt_pick").unwrap(),
                        // SAFETY: as above; `None` removes the hook.
                        "refuse-commit" => unsafe {
                            rusqlite::ffi::sqlite3_commit_hook(s.db.lock().unwrap().handle(), None, std::ptr::null_mut());
                        },
                        _ => {}
                    }
                    if again.is_ok() {
                        done(&saw_, id);
                    }
                    if file == "locked" {
                        immutable(&pf, false);
                    }
                    saw_.lock().unwrap().clear();
                    let retry = s.retry(id);
                    if retry.is_ok() {
                        done(&saw_, id);
                    }
                    let up = bodies.lock().unwrap().len();
                    if up > 0 {
                        red.push(format!("{store} {file} {dbf}: again {again:?}, retry {retry:?}, {up} uploads"));
                    }
                }
            }
        }
        assert!(red.is_empty(), "{} of 36 cells uploaded:\n{}", red.len(), red.join("\n"));
    }
}
