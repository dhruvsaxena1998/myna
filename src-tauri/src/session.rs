//! The Dictation session: one dictation from shortcut to paste, and the speech model kept between dictations.
//! It reaches the Mac only through `World`, so tests drive it with a fake.

use crate::ai;
use crate::models::{self, System};
use crate::permissions::Mic;
use crate::runtime::{self, Transcriber};
use crate::trace::{self, Step, Trace};
use crate::{cleanup, dictation, pill, rules, storage, voice};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use crate::shortcuts::Do;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, Weak};
use std::time::{Duration, Instant, SystemTime};
use tauri::AppHandle;

/// The hint when nothing was heard from a shortcut.
const HOLD: &str = "Hold the keys while you talk";

/// What the pill shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Pill {
    /// `hold`: let go of `key` to paste; otherwise press it again, before `limit` seconds run out.
    Listening { hold: bool, key: String, limit: u64 },
    Writing,
    /// The LLM cleanup is running, after Writing.
    Cleaning,
    Added,
    /// Added, but as the rules left it: `reason` says why the cleanup didn't count.
    Fallback { reason: String },
    /// After Added or Fallback, with Ask how it went on: 👍/👎 for the saved dictation `trace`.
    Ask { trace: i64 },
    /// Nothing.
    Idle,
    Error { title: String, hint: String },
}

/// The sounds voice typing plays, when Sounds is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sound {
    Start,
    Stop,
}

/// Ends a recording's clip where it is when called: a tail cut (#483). Calling it again changes nothing.
pub type TailCut = Arc<dyn Fn() + Send + Sync>;

/// A mic recording in progress.
pub trait Recording: Send {
    /// The mic's current loudness, 0 to 1.
    fn level(&self) -> f32;
    /// Stops the mic and returns what it heard as 16 kHz mono.
    fn finish(self: Box<Self>) -> Result<Vec<f32>, String>;
    /// The 16 kHz samples the mic has delivered so far (#483).
    fn heard(&self) -> usize;
    /// The last `samples` of the audio so far as 16 kHz mono, and the 16 kHz position where it ends (#483).
    fn latest(&self, samples: usize) -> (Vec<f32>, usize);
    /// The handle that ends the clip: after it is called, `finish` returns the audio up to that call (#483).
    fn cut(&self) -> TailCut;
}

/// Everything the session needs from the Mac.
pub trait World: Send + Sync + 'static {
    fn mic(&self) -> Mic;
    /// Shows macOS's mic pop-up and waits for the answer.
    fn ask_mic(&self);
    fn ax(&self) -> bool;
    /// What macOS says about Apple Speech, which decides the active speech model.
    fn speech(&self) -> System;
    fn record(&self) -> Box<dyn Recording>;
    /// Fails with `dictation::NO_AX` when Accessibility is off, leaving the clipboard as it was.
    fn paste(&self, text: &str, typed: bool) -> Result<(), String>;
    fn show(&self, p: Pill);
    /// The mic loudness for the level bars, 0 to 1.
    fn level(&self, level: f32);
    /// Moves the pill to "bottom", "top-right", ... on the screen the user is typing on.
    fn place(&self, place: String);
    fn sound(&self, s: Sound);
    /// The app in front: its name and bundle id.
    fn front(&self) -> (Option<String>, Option<String>);
    fn transcriber(&self, m: &models::Model, models_dir: &Path) -> Result<Box<dyn Transcriber>, String>;
    /// The speech check the cut places its cuts with (#490).
    fn speech_check(&self) -> runtime::SpeechCheck;
    /// Tells the Settings window a model's state ("loaded", "failed" with its error).
    fn model_event(&self, id: &str, state: &str, extra: serde_json::Value);
}

/// A loaded model: its id, the model, and the end of its last run (#482).
type Loaded = Option<(String, Box<dyn Transcriber>, Instant)>;

/// Work for the speech thread.
type Job = Box<dyn FnOnce() + Send>;

/// Why a dictation fails once the speech thread is gone (a model panicked): every later one fails the same way.
/// Release builds abort on a panic (`panic = "abort"`), so this path is for dev builds and tests. A dictation whose
/// mic didn't stop within `MIC_WAIT` fails with it too.
const STOPPED: &str = "Speech-to-text stopped. Restart Myna.";

/// The warm-up's length: 1.5 s of silence (#482).
pub(crate) const WARM_UP: usize = 3 * runtime::RATE as usize / 2;

/// A key press warms the model again when its last run is older than this many seconds (Metal lets go of idle weights).
const REWARM_AFTER: u32 = 60;

/// The speech thread waits this long for a let-go dictation's audio, then moves on: a mic that never stops
/// must not hold back every later dictation and meeting chunk (trial 2, C20).
const MIC_WAIT: Duration = Duration::from_secs(10);

/// The tail after every stop: the mic records on this long, so a last word still sounding isn't cut (#483, Q37).
const TAIL: Duration = Duration::from_millis(250);
/// While the speech check still hears speech the tail grows, never past this from the stop (Q37).
const TAIL_MAX: Duration = Duration::from_millis(650);
/// Quiet after the last speech that ends a growing tail, as in Hex.
const TAIL_QUIET: Duration = Duration::from_millis(160);
/// How often the tail reads the speech check after `TAIL`.
const TAIL_STEP: Duration = Duration::from_millis(40);
/// How much of the latest audio each reading checks.
const TAIL_WINDOW: Duration = Duration::from_secs(1);
/// The stop-sound window: the recorded stop sound ends 120 to 200 ms after the stop, plus a margin for the hop to the
/// main thread (Q35). Speech found only there doesn't grow the tail.
const STOP_SOUND: Duration = Duration::from_millis(250);

/// `d` as a count of 16 kHz samples.
fn samples(d: Duration) -> usize {
    (d.as_micros() * runtime::RATE as u128 / 1_000_000) as usize
}

/// Runs the model in `slot` and notes when it ended. A failed run frees it: it may be left broken (a Metal error
/// persists), so the next use loads it again (#490, Q28).
fn run<T>(slot: &mut Loaded, f: impl FnOnce(&mut dyn Transcriber) -> Result<T, String>) -> Result<T, String> {
    let Some((_, model, last)) = slot.as_mut() else { return Err("No speech model loaded.".into()) };
    let result = f(model.as_mut());
    *last = Instant::now();
    if result.is_err() {
        *slot = None;
    }
    result
}

/// The recording in progress, and the token its level loop holds: the loop runs while the token is
/// still the one in the slot, so it stops when this recording ends, even if a new one starts at once.
struct Active {
    rec: Box<dyn Recording>,
    token: Arc<()>,
    /// What its trace starts with: the start time, hold or tap, the app in front.
    trace: Trace,
    /// Started by Dictate with cleanup.
    clean: bool,
    /// Sounds was on when it started, so its stop sound matches its start sound.
    sounds: bool,
}

pub struct Session {
    world: Box<dyn World>,
    db: Arc<Mutex<Connection>>,
    /// API keys for the AI provider behind the Fast model.
    keys: Arc<dyn ai::Keys>,
    models_dir: PathBuf,
    macos: u32,
    recording: Mutex<Option<Active>>,
    /// Whether `recording` holds a dictation, for the event tap's callback, which must never wait on the lock above
    /// (it's held while the mic opens). Set after the slot is filled and cleared before it's emptied, under that lock.
    live: AtomicBool,
    /// The loaded speech-to-text model and its id, kept between dictations (loading takes seconds).
    transcriber: Mutex<Loaded>,
    /// Meeting notes' model, when it isn't voice typing's (the same one shares `transcriber`, so it's in memory once).
    meeting_transcriber: Mutex<Loaded>,
    /// The dictation in its tail, if any: its token and its recording's tail cut. A start takes it and cuts, so the
    /// new start sound never reaches the old clip (#483, Q33). Taken only under `recording`'s lock, after it.
    tail: Mutex<Option<(Arc<()>, TailCut)>>,
    /// Dictations let go and not yet pasted (or failed).
    writing: AtomicUsize,
    /// Bumped by every dictation and every new unload timer; a timer frees the model only if it's still the latest.
    unload_gen: AtomicU64,
    /// Tap mode stops by itself after this long.
    tap_limit: Duration,
    /// How long one second of the "unload after" setting lasts: a second in the app, a millisecond in tests.
    second: Duration,
    /// The speech thread: every load, warm-up and run in `transcriber` happens on it, one at a time (#482).
    speech: mpsc::Sender<Job>,
    /// This session, for the jobs a meeting chunk sends to the speech thread.
    me: Weak<Session>,
}

impl Session {
    pub fn new(world: Box<dyn World>, db: Arc<Mutex<Connection>>, keys: Arc<dyn ai::Keys>, models_dir: PathBuf, macos: u32, tap_limit: Duration, second: Duration) -> Arc<Self> {
        let (recording, live, tail, transcriber, meeting_transcriber, writing, unload_gen) = Default::default();
        let (speech, jobs) = mpsc::channel::<Job>();
        // One long-lived thread on the fast cores, as Hex does. It holds no session between jobs, so it ends with it.
        std::thread::Builder::new()
            .name("speech".into())
            .spawn(move || {
                #[cfg(target_os = "macos")]
                // SAFETY: sets the calling thread's own QoS class; no pointers.
                if unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0) } != 0 {
                    eprintln!("speech-to-text: couldn't raise the speech thread's priority");
                }
                for job in jobs {
                    job();
                }
            })
            .expect("the speech thread starts: macOS refuses a thread only when out of memory");
        Arc::new_cyclic(|me| Session { world, db, keys, models_dir, macos, recording, live, tail, transcriber, meeting_transcriber, writing, unload_gen, tap_limit, second, speech, me: me.clone() })
    }

    /// Sends `job` to the speech thread and doesn't wait.
    fn on_speech_later(&self, job: impl FnOnce() + Send + 'static) {
        let _ = self.speech.send(Box::new(job)); // gone only after a panic: the next dictation says so
    }

    /// Sends `job` to the speech thread now; its result comes on the receiver, which fails when the thread is gone.
    fn on_speech_queued<T: Send + 'static>(&self, job: impl FnOnce() -> T + Send + 'static) -> mpsc::Receiver<T> {
        let (tx, rx) = mpsc::channel();
        let _ = self.speech.send(Box::new(move || drop(tx.send(job())))); // a failed send, or a job that panicked, drops `tx`
        rx
    }

    /// Runs `job` on the speech thread and waits for its result. Never call it from a job: it would wait on itself.
    fn on_speech<T: Send + 'static>(&self, job: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
        self.on_speech_queued(job).recv().map_err(|_| STOPPED.to_string())
    }

    /// Loads and warms the dictation model now, on the speech thread, showing nothing: at launch, and when it's picked,
    /// downloaded or deleted. A failure is logged; the next dictation loads it again and shows its own error (#482).
    /// Nothing loads with "Right after each use" saved (Q13).
    pub fn preload(self: &Arc<Self>) {
        let s = self.clone();
        self.on_speech_later(move || {
            let Ok(id) = s.active_stt() else {
                *s.transcriber.lock().unwrap() = None; // nothing on disk to load (it was deleted): free what's there
                return;
            };
            if models::unload_after(&s.db.lock().unwrap()).unwrap_or(0) == 0 {
                return; // a read error too: a key press loads it when it's needed (C22)
            }
            if let Err(e) = s.ready(&mut s.transcriber.lock().unwrap(), &id, false) {
                eprintln!("speech-to-text: couldn't load {id}: {e}");
            }
            s.schedule_unload();
        });
    }

    /// A download of model `id` ended: loads it when it's the dictation model; any other loads nothing (AC11).
    pub fn downloaded(self: &Arc<Self>, id: &str) {
        if self.active_stt().is_ok_and(|a| a == id) {
            self.preload();
        }
    }

    /// Model `id` was deleted: when it's the loaded dictation model, frees it and loads the one that takes over (C4).
    /// Under Never, loads the pick whatever the slot held: no saved time freed it, so the reload goes against no
    /// one's choice (C21).
    pub fn deleted(self: &Arc<Self>, id: &str) {
        let (s, id) = (self.clone(), id.to_string());
        self.on_speech_later(move || {
            let held = s.transcriber.lock().unwrap().as_ref().is_some_and(|(loaded, ..)| *loaded == id);
            if held || models::unload_after(&s.db.lock().unwrap()) == Ok(-1) {
                s.preload(); // queued next: a job never waits on another
            }
        });
    }

    /// The load a few seconds after launch, once setup is done (#482).
    pub fn launch_load(self: &Arc<Self>) {
        if storage::read_switch(&self.db.lock().unwrap(), storage::ONBOARDED, false).unwrap_or(false) {
            self.preload();
        }
    }

    /// Frees meeting notes' own model: its meeting is written up. The unload timer frees only voice typing's (#482).
    pub fn free_meeting(&self) {
        *self.meeting_transcriber.lock().unwrap() = None;
    }

    /// Runs what the Shortcuts module answered for voice typing; it decided the mode (#505).
    pub fn run(self: &Arc<Self>, d: Do) {
        match d {
            Do::Start { clean } => self.start(true, clean),
            Do::Stop => self.stop(None),
            Do::Discard => self.end(false, Pill::Idle),
            // A quick tap no second press followed: silent, and the pill says why nothing was added (Q44).
            Do::Drop => self.end(false, Pill::Error { title: "Didn’t hear anything".into(), hint: HOLD.into() }),
            Do::Cancel => self.end(true, Pill::Idle),
            Do::NeedsInput => self.world.show(Pill::Error { title: "Needs Input Monitoring".into(), hint: pill::ALLOW.into() }),
            // A locked dictation records on as the Hold dictation it started as (Q30).
            Do::Lock | Do::ToggleMeeting | Do::TellSettings { .. } => {}
        }
    }

    /// A dictation is recording.
    pub fn recording(&self) -> bool {
        self.live.load(Ordering::SeqCst)
    }

    /// The menu item: start, or stop if already listening.
    pub fn toggle(self: &Arc<Self>, clean: bool) {
        if self.recording.lock().unwrap().is_some() {
            self.stop(None);
        } else {
            self.start(false, clean);
        }
    }

    /// Esc while recording (`sound`), a discard or a drop: drops what was heard, pastes nothing and shows `pill`.
    fn end(self: &Arc<Self>, sound: bool, pill: Pill) {
        let Some(a) = self.take() else { return };
        // Before the next start can show its pill: a discard is often followed at once by a start (Q20).
        self.world.show(pill);
        let s = self.clone();
        std::thread::spawn(move || {
            let _ = a.rec.finish();
            if sound && a.sounds {
                s.world.sound(Sound::Stop);
            }
            s.schedule_unload();
        });
    }

    /// Empties the recording slot, clearing the flag first.
    fn take(&self) -> Option<Active> {
        let mut slot = self.recording.lock().unwrap();
        self.live.store(false, Ordering::SeqCst);
        slot.take()
    }

    /// Recording, or a dictation let go and not yet pasted. A load or a warm-up with no dictation waiting on it is
    /// not busy, so it never holds back the update or a call offer (Q14).
    pub fn busy(&self) -> bool {
        self.recording.lock().unwrap().is_some() || self.writing.load(Ordering::SeqCst) > 0
    }

    /// Frees voice typing's speech-to-text model once it has sat unused for the chosen time.
    pub fn schedule_unload(self: &Arc<Self>) {
        let mine = self.unload_gen.fetch_add(1, Ordering::SeqCst) + 1;
        let secs = models::unload_after(&self.db.lock().unwrap()).unwrap_or(-1);
        if secs < 0 {
            return;
        }
        let s = self.clone();
        std::thread::spawn(move || {
            let idle = s.second * secs as u32;
            std::thread::sleep(idle);
            // Never mid-dictation: a recording bumps the generation, and a timer set during one finds it here.
            if s.unload_gen.load(Ordering::SeqCst) == mine && s.recording.lock().unwrap().is_none() {
                let mut slot = s.transcriber.lock().unwrap();
                // Nor right after a warm-up or a meeting chunk that ran while it waited.
                if slot.as_ref().is_some_and(|(.., last)| last.elapsed() >= idle) {
                    *slot = None;
                }
            }
        });
    }

    /// Voice typing's speech-to-text model's id, if it's downloaded.
    fn active_stt(&self) -> Result<String, String> {
        self.active_for("stt")
    }

    /// The active model's id for `task` ("stt" or meeting notes' `MEETING_STT`), if it's downloaded.
    fn active_for(&self, task: &str) -> Result<String, String> {
        let tasks = models::list(&self.db.lock().unwrap(), &self.models_dir, self.macos, &self.world.speech())?;
        let stt = tasks.into_iter().find(|t| t.id == task).ok_or("No speech-to-text task.")?;
        let id = stt.active.ok_or("No speech-to-text model runs on this Mac")?;
        let page = if task == "stt" { "Understand" } else { "Meeting notes" };
        match stt.models.iter().find(|m| m.id == id) {
            Some(m) if m.installed => Ok(id),
            Some(m) if m.system => Err(format!("Download {}’s language in Settings › {page}", m.name)),
            Some(m) => Err(format!("Download {} in Settings › {page}", m.name)),
            None => Err(format!("Unknown model {id}")),
        }
    }

    /// Loads model `id` into `slot` unless it's already there. `true`: it made a new one.
    fn load(&self, slot: &mut Loaded, id: &str) -> Result<bool, String> {
        if slot.as_ref().is_none_or(|(loaded, ..)| loaded != id) {
            *slot = None; // free the old model before loading the new one
            let m = models::get(&self.db.lock().unwrap(), id)?;
            let t = self.world.transcriber(&m, &self.models_dir);
            // The pill says it too, but only for this dictation; the model's row in Settings keeps it.
            match &t {
                Ok(_) => self.world.model_event(id, "loaded", serde_json::json!({})),
                Err(e) => self.world.model_event(id, "failed", serde_json::json!({ "error": e })),
            }
            // Dictation and meeting notes both load here, so the cut is in front of every model that needs it (#490).
            let t = runtime::with_cut(&m, t?, self.world.speech_check());
            *slot = Some((id.into(), t, Instant::now()));
            return Ok(true);
        }
        Ok(false)
    }

    /// Loads the dictation model into the dictation slot and warms it on 1.5 s of silence: after each load, and with
    /// `rewarm` when its last run is over a minute old (Metal lets go of idle weights). After a load the speech check
    /// runs once too, so its model is loaded. The first words then don't pay for either (#482).
    fn ready(&self, slot: &mut Loaded, id: &str, rewarm: bool) -> Result<(), String> {
        let made = self.load(slot, id)?;
        let cold = rewarm && slot.as_ref().is_some_and(|(.., last)| last.elapsed() > self.second * REWARM_AFTER);
        if (made || cold)
            && let Err(e) = run(slot, |m| m.transcribe(&[0.0; WARM_UP]))
        {
            eprintln!("speech-to-text: the warm-up of {id} failed: {e}");
            self.load(slot, id)?; // made once more, not warmed again (Q5)
        }
        if made {
            // The speech check's own model loads now too, so the first dictation's paste doesn't wait for it; it
            // stays loaded. A failure here is the dictation's to handle: it transcribes anyway.
            let _ = self.world.speech_check()(&[0.0; WARM_UP]);
        }
        Ok(())
    }

    /// Starts recording. `hold`: it stops when the shortcut is let go; otherwise on the next tap, or at the time limit.
    pub fn start(self: &Arc<Self>, hold: bool, clean: bool) {
        let mut rec = self.recording.lock().unwrap();
        if rec.is_some() {
            return; // key repeat
        }
        let Ok(v) = voice::get(&self.db.lock().unwrap()) else { return };
        if let Ok(look) = pill::look(&self.db.lock().unwrap()) {
            self.world.place(look.place);
        }
        // Say what's missing before the user talks, not after.
        let missing = match self.world.mic() {
            Mic::Allowed => None,
            Mic::Ask => {
                let s = self.clone();
                std::thread::spawn(move || s.world.ask_mic()); // macOS's pop-up; the next press records
                return;
            }
            Mic::Denied => Some(("Needs the Microphone", pill::ALLOW.to_string())),
        };
        let missing = missing
            .or_else(|| (!self.world.ax()).then(|| ("Needs Accessibility", pill::ALLOW.to_string())))
            .or_else(|| self.active_stt().err().map(|e| ("No speech model", e)));
        if let Some((title, hint)) = missing {
            return self.world.show(Pill::Error { title: title.into(), hint });
        }
        let token = Arc::new(());
        let (app, bundle) = self.world.front();
        let started = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        let trace = Trace { started, mode: if hold { "hold" } else { "tap" }, app, bundle, ..Default::default() };
        // A dictation in its tail ends here, before the start sound, so neither the sound nor the new words reach it.
        let old = self.tail.lock().unwrap().take();
        if let Some((_, cut)) = old {
            cut();
        }
        if v.sounds {
            self.world.sound(Sound::Start); // before the mic opens, so the words don't start with it
        }
        *rec = Some(Active { rec: self.world.record(), token: token.clone(), trace, clean, sounds: v.sounds });
        self.live.store(true, Ordering::SeqCst);
        drop(rec);
        self.unload_gen.fetch_add(1, Ordering::SeqCst); // a pending unload must not fire mid-dictation
        self.world.show(Pill::Listening { hold, key: v.key, limit: self.tap_limit.as_secs() });
        let s = self.clone();
        // Load the model, or warm it again, while the user talks; a failure shows when they let go.
        self.on_speech_later(move || drop(s.active_stt().and_then(|id| s.ready(&mut s.transcriber.lock().unwrap(), &id, true))));
        let s = self.clone();
        std::thread::spawn(move || {
            let started = Instant::now();
            // Level bars, until this recording ends.
            loop {
                let slot = s.recording.lock().unwrap();
                let Some(a) = slot.as_ref().filter(|a| Arc::ptr_eq(&a.token, &token)) else { break };
                if !hold && started.elapsed() >= s.tap_limit {
                    drop(slot);
                    s.stop(Some(&token));
                    break;
                }
                s.world.level(a.rec.level());
                drop(slot);
                std::thread::sleep(Duration::from_millis(50));
            }
        });
    }

    /// Stops the recording and turns it into text. `only`: unless a newer recording took its place.
    fn stop(self: &Arc<Self>, only: Option<&Arc<()>>) {
        let mut slot = self.recording.lock().unwrap();
        if only.is_some_and(|t| slot.as_ref().is_none_or(|a| !Arc::ptr_eq(&a.token, t))) {
            return;
        }
        self.live.store(false, Ordering::SeqCst);
        let Some(Active { rec, token, trace: t, clean, sounds }) = slot.take() else { return };
        self.writing.fetch_add(1, Ordering::SeqCst); // before the recording lock goes, so `busy` has no gap
        // Under the recording lock: the tail cut is in the tail slot before the lock goes, so a start that takes the
        // slot next always finds it (AC30, Q10). A quick tap has no tail: its clip is thrown away whole (Q26).
        let at_stop = rec.heard();
        let tail = (at_stop >= runtime::RATE as usize / 4).then(|| {
            let (wake, woken) = mpsc::channel();
            let own = rec.cut();
            let (o, w) = (own.clone(), wake.clone());
            let cut: TailCut = Arc::new(move || {
                o();
                let _ = w.send(Wake::Cut); // gone once the tail is over, when there's nothing left to wake
            });
            let older = self.tail.lock().unwrap().take(); // none: the start that opened this recording took it (Q34)
            if let Some((_, c)) = older {
                c();
            }
            *self.tail.lock().unwrap() = Some((token.clone(), cut));
            (own, wake, woken)
        });
        drop(slot);
        let released = Instant::now();
        if tail.is_some() {
            // At the stop, not when the tail ends. The stop-sound window keeps the sound out of the tail's check (Q8).
            if sounds {
                self.world.sound(Sound::Stop);
            }
            self.world.show(Pill::Writing);
        }
        // Queued now, on release, behind the press's load or warm-up: dictations run in the order they were let go
        // (AC4), and letting go during a load waits for it, with Writing showing. It waits for the audio below.
        let (give, inputs) = mpsc::channel::<(String, String, Vec<f32>)>();
        let sp = self.clone();
        let heard = self.on_speech_queued(move || {
            // Gone: a tap, or a failure before speech-to-text. Timed out: the mic never stopped (C20).
            let (id, prompt, audio) = inputs.recv_timeout(MIC_WAIT).ok()?;
            let mut slot = sp.transcriber.lock().unwrap();
            let loaded = sp.ready(&mut slot, &id, false);
            let ready = Instant::now();
            Some((ready, loaded.and_then(|()| run(&mut slot, |m| { m.bias(&prompt); dictation::text(m, &audio) }))))
        });
        let s = self.clone();
        std::thread::spawn(move || {
            // The trace, once the dictation reaches speech-to-text.
            let mut trace = None;
            let run = || -> Result<Pill, String> {
                let give = give; // dropped when this ends, so the speech thread never waits on a dictation that's over
                let Some((own, wake, woken)) = tail else {
                    // A quick tap, not speech: no tail and no Writing.
                    let audio = rec.finish();
                    if sounds {
                        s.world.sound(Sound::Stop); // after the mic closes, as before the tail
                    }
                    return audio.map(|_| Pill::Idle);
                };
                s.tail(&*rec, released, at_stop, sounds, wake, woken);
                // The clip ends here before the tail leaves the slot, so a start from now on can't reach it (Q18).
                own();
                {
                    let mut slot = s.tail.lock().unwrap();
                    if slot.as_ref().is_some_and(|(mine, _)| Arc::ptr_eq(mine, &token)) {
                        *slot = None;
                    }
                }
                let audio = rec.finish()?;
                let audio_ms = audio.len() as i64 * 1000 / runtime::RATE as i64;
                let t = trace.insert(Trace { audio_ms, outcome: "failed", ..t });
                let id = s.active_stt()?;
                t.model = Some(id.clone());
                let nothing = |t: &mut Trace| {
                    t.outcome = "nothing_heard";
                    let hint = if t.mode == "tap" { "Talk, then stop it from the menu bar" } else { HOLD };
                    Ok(Pill::Error { title: "Didn’t hear anything".into(), hint: hint.into() })
                };
                // A model hears a word in a short clip of room noise or the start sound ("Yeah."); a failed check
                // transcribes anyway.
                if s.world.speech_check()(&audio).is_ok_and(|r| r.is_empty()) {
                    return nothing(t);
                }
                let voice = voice::get(&s.db.lock().unwrap())?;
                let words = rules::load(&s.db.lock().unwrap())?;
                let prompt = rules::prompt(&words);
                let wait = Instant::now();
                let _ = give.send((id, prompt, audio)); // fails only when the speech thread is gone, which `heard` says
                let (ready, heard) = heard.recv().ok().flatten().ok_or(STOPPED)?;
                t.load_ms = Some(ms(ready - wait));
                let heard = heard?;
                t.steps.push(Step { kind: "speech-to-text", text: heard.clone(), ms: ms(ready.elapsed()), settings: None, edits: None });
                let at = Instant::now();
                let (mut text, edits) = rules::edits(&heard, &words);
                let settings = serde_json::json!({ "language": words.language, "tidy": words.tidy }).to_string();
                let edits = serde_json::to_string(&edits).ok();
                t.steps.push(Step { kind: "rules", text: text.clone(), ms: ms(at.elapsed()), settings: Some(settings), edits });
                let mut fallback = None;
                if clean && !text.is_empty() {
                    s.world.show(Pill::Cleaning);
                    let at = Instant::now();
                    let (model, done) = crate::ai_log::about(Some(format!("dictation:{}", t.started)), || s.cleanup(&text, &words, t.app.as_deref()));
                    let settings = serde_json::json!({ "model": model, "cost": done.cost, "fallback": done.fallback.as_ref().map(|f| f.reason), "detail": done.fallback.as_ref().and_then(|f| f.detail.as_ref()) });
                    t.steps.push(Step { kind: "cleanup", text: done.text.clone(), ms: ms(at.elapsed()), settings: Some(settings.to_string()), edits: None });
                    (text, fallback) = (done.text, done.fallback.map(|f| f.reason));
                }
                if text.is_empty() {
                    return nothing(t);
                }
                t.outcome = "not_pasted";
                s.world.paste(&text, voice.paste == "type")?;
                (t.outcome, t.paste_ms) = ("pasted", Some(ms(released.elapsed())));
                Ok(fallback.map_or(Pill::Added, |reason| Pill::Fallback { reason: reason.into() }))
            };
            let result = run();
            s.writing.fetch_sub(1, Ordering::SeqCst);
            let mut saved = None;
            if let Some(mut t) = trace {
                t.reason = result.as_ref().err().cloned();
                let db = s.db.lock().unwrap();
                match trace::save(&db, &t) {
                    Ok(id) => saved = Some(id),
                    Err(e) => eprintln!("{e}"),
                }
                if let Err(e) = trace::sweep(&db, t.started) {
                    eprintln!("{e}");
                }
            }
            let pasted = matches!(result, Ok(Pill::Added | Pill::Fallback { .. }));
            s.world.show(match result {
                Ok(p) => p,
                Err(e) if e == dictation::NO_AX => Pill::Error { title: "Needs Accessibility".into(), hint: pill::ALLOW.into() },
                Err(e) => Pill::Error { title: "Couldn’t add your words".into(), hint: e },
            });
            let ask = voice::get(&s.db.lock().unwrap()).is_ok_and(|v| v.rate);
            if let (true, true, Some(trace)) = (pasted, ask, saved) {
                s.world.show(Pill::Ask { trace });
            }
            s.schedule_unload();
        });
    }

    /// Records the tail after a stop at `stopped`, where the mic had heard `at_stop` samples: `TAIL`, then on while the
    /// speech check hears speech, until `TAIL_QUIET` of quiet and never past `TAIL_MAX`. A cut ends it at once; a
    /// reading that fails or answers late lets it run to `TAIL_MAX` (Q9). With `sounds`, speech that ends inside the
    /// stop-sound window doesn't count (Q35).
    fn tail(&self, rec: &dyn Recording, stopped: Instant, at_stop: usize, sounds: bool, wake: mpsc::Sender<Wake>, woken: mpsc::Receiver<Wake>) {
        let end = stopped + TAIL_MAX;
        let window_end = at_stop + samples(STOP_SOUND);
        let mut next = stopped + TAIL;
        let mut step = 0;
        loop {
            if let Some(Wake::Cut) = next_wake(&woken, next, step) {
                return;
            }
            if Instant::now() >= end {
                return;
            }
            next = (next + TAIL_STEP).min(end);
            let (audio, at) = rec.latest(samples(TAIL_WINDOW));
            // Audio that ends inside the stop-sound window waits for the next step, so speech still going on there
            // isn't dropped with the window (Q40).
            if at < window_end {
                continue;
            }
            step += 1;
            let (check, tx, n) = (self.world.speech_check(), wake.clone(), step);
            let from = at.saturating_sub(audio.len());
            // On its own thread, so a late answer is left behind.
            std::thread::spawn(move || drop(tx.send(Wake::Read(n, check(&audio)))));
            let ranges = match next_wake(&woken, end, step) {
                Some(Wake::Read(_, Ok(ranges))) => ranges,
                // A failed reading lets the tail run to `TAIL_MAX`, unless a cut comes first (Q9).
                Some(Wake::Read(_, Err(_))) => {
                    next_wake(&woken, end, step);
                    return;
                }
                // A cut ends the tail now; a reading with no answer by `TAIL_MAX` ends it there.
                Some(Wake::Cut) | None => return,
            };
            let last = ranges.iter().map(|r| from + r.1).filter(|e| !sounds || *e >= window_end).max();
            if last.is_none_or(|e| at.saturating_sub(e) >= samples(TAIL_QUIET)) {
                return;
            }
        }
    }
}

/// What wakes a tail: its cut, or reading `n` of the speech check (#483).
enum Wake {
    Cut,
    Read(u32, Result<Vec<(usize, usize)>, String>),
}

/// The next message on `woken` before `until`, skipping answers to readings before `step`; `None` at `until`.
fn next_wake(woken: &mpsc::Receiver<Wake>, until: Instant, step: u32) -> Option<Wake> {
    loop {
        match woken.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Wake::Read(n, _)) if n != step => continue,
            Ok(w) => return Some(w),
            Err(_) => return None,
        }
    }
}

/// A meeting's audio goes through meeting notes' model, one chunk at a time. When that's voice typing's model too, it
/// shares the dictation's slot, on the speech thread: a dictation waits for at most the chunk in progress. A different
/// model has its own slot, on the meeting's thread, so neither swaps the other out (#482, Q3).
impl crate::meeting::Stt for Session {
    fn transcribe(&self, audio: &[f32], model: Option<&str>) -> Result<Vec<runtime::Segment>, String> {
        self.unload_gen.fetch_add(1, Ordering::SeqCst); // a pending unload must not fire between chunks
        let id = match model {
            Some(m) => m.to_string(),
            None => self.active_for(models::MEETING_STT)?,
        };
        // The last dictation's words are not this meeting's.
        let chunk = |m: &mut dyn Transcriber, audio: &[f32]| {
            m.bias("");
            m.transcribe(audio)
        };
        if self.active_stt().is_ok_and(|v| v == id) {
            *self.meeting_transcriber.lock().unwrap() = None; // the picks became the same: one copy is enough
            let (s, audio) = (self.me.upgrade().ok_or(STOPPED)?, audio.to_vec());
            return self.on_speech(move || {
                let mut slot = s.transcriber.lock().unwrap();
                s.ready(&mut slot, &id, false)?;
                run(&mut slot, |m| chunk(m, &audio))
            })?;
        }
        let mut slot = self.meeting_transcriber.lock().unwrap();
        self.load(&mut slot, &id)?;
        run(&mut slot, |m| chunk(m, audio))
    }
    /// The bundled model's path comes from the app (`Mac` in `meeting_session.rs`): without it everything is
    /// transcribed, with the silence note (Q3).
    fn speech(&self, _: &[f32]) -> Result<Vec<(usize, usize)>, String> {
        Err("the speech check runs only inside the app".into())
    }
}

/// The Them track is told apart by the active diarization model, loaded for the meeting and dropped after.
impl crate::meeting::Voices for Session {
    fn diarize(&self, audio: &[f32]) -> Result<Vec<runtime::Turn>, String> {
        let tasks = models::list(&self.db.lock().unwrap(), &self.models_dir, self.macos, &self.world.speech())?;
        let diar = tasks.into_iter().find(|t| t.id == "diar").ok_or("No voice task.")?;
        let installed = |id: &str| diar.models.iter().any(|m| m.id == id && m.installed);
        let load = |id: &str| runtime::diarizer(diar.models.iter().find(|m| m.id == id).ok_or(format!("Unknown model {id}"))?, &self.models_dir);
        let mut d = runtime::pick_diarizer(diar.active.as_deref().unwrap_or("sortformer"), &installed, &load)?;
        d.diarize(audio)
    }
}

impl Session {
    /// Dictate with cleanup's step: the Fast model's cleanup of `text`, or `text` itself and why. Also the model's name.
    fn cleanup(&self, text: &str, words: &rules::Settings, app: Option<&str>) -> (Option<String>, cleanup::Outcome) {
        let fail = |reason, detail: String| cleanup::Outcome { text: text.into(), cost: None, fallback: Some(cleanup::Fallback { reason, detail: Some(detail) }) };
        let db = self.db.lock().unwrap();
        let (record, model) = match ai::route(&db, "fast") {
            Ok(r) => r,
            Err(e) => return (None, fail("No Fast model", e)),
        };
        let backend = ai::provider(&db, &*self.keys, record.id, "LLM cleanup");
        let budget = if ai::is_agent(&db, record.id) { cleanup::AGENT_BUDGET } else { cleanup::BUDGET };
        let instruction = cleanup::instruction(&db, app).unwrap_or_else(|_| cleanup::DEFAULT.into());
        drop(db);
        match backend {
            Ok(b) => (Some(model.clone()), cleanup::run(b, &model, &instruction, text, words, self.second * budget.as_secs() as u32)),
            Err(e) => (Some(model), fail("AI didn’t answer", e)),
        }
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// The real Mac: permissions, the mic, the clipboard, the pill window and the model runtimes.
pub struct Mac(pub AppHandle);

impl Recording for dictation::Recording {
    fn level(&self) -> f32 {
        dictation::Recording::level(self)
    }
    fn finish(self: Box<Self>) -> Result<Vec<f32>, String> {
        dictation::Recording::finish(*self)
    }
    fn heard(&self) -> usize {
        dictation::Recording::heard(self)
    }
    fn latest(&self, samples: usize) -> (Vec<f32>, usize) {
        dictation::Recording::latest(self, samples)
    }
    fn cut(&self) -> TailCut {
        Arc::new(dictation::Recording::cut(self))
    }
}

impl World for Mac {
    fn mic(&self) -> Mic {
        crate::permissions::mic()
    }
    fn ask_mic(&self) {
        crate::permissions::ask_mic()
    }
    fn ax(&self) -> bool {
        crate::permissions::ax()
    }
    fn speech(&self) -> System {
        crate::apple::status()
    }
    fn record(&self) -> Box<dyn Recording> {
        Box::new(dictation::record())
    }
    fn paste(&self, text: &str, typed: bool) -> Result<(), String> {
        dictation::paste(text, typed)
    }
    fn show(&self, p: Pill) {
        // A dictation just ended (its trace is saved by now): the menu's Copy last dictation follows.
        if !matches!(p, Pill::Listening { .. } | Pill::Writing | Pill::Cleaning | Pill::Idle) {
            crate::sync_last_item(&self.0);
        }
        match p {
            Pill::Listening { hold, key, limit } => pill::listening(&self.0, hold, &key, limit),
            Pill::Writing => pill::show(&self.0, "writing"),
            Pill::Cleaning => pill::show(&self.0, "cleaning"),
            Pill::Fallback { reason } => pill::fallback(&self.0, &reason),
            Pill::Added => pill::show(&self.0, "added"),
            Pill::Ask { trace } => pill::ask(&self.0, trace),
            Pill::Idle => pill::show(&self.0, "idle"),
            Pill::Error { title, hint } => pill::error(&self.0, &title, &hint),
        }
    }
    fn level(&self, level: f32) {
        pill::level(&self.0, level)
    }
    fn place(&self, place: String) {
        pill::place(&self.0, place)
    }
    fn sound(&self, s: Sound) {
        use objc2::{rc::Retained, AllocAnyThread};
        use objc2_app_kit::NSSound;
        thread_local! {
            // Kept alive here so a sound isn't freed mid-play; only ever touched on the main thread.
            static SOUNDS: [Option<Retained<NSSound>>; 2] = [include_bytes!("../sounds/start.wav").as_slice(), include_bytes!("../sounds/stop.wav")]
                .map(|wav| NSSound::initWithData(NSSound::alloc(), &objc2_foundation::NSData::with_bytes(wav)));
        }
        // NSSound isn't Send, so it's made and played on the main thread.
        let _ = self.0.run_on_main_thread(move || {
            SOUNDS.with(|all| {
                if let Some(sound) = &all[s as usize] {
                    sound.stop(); // a quick start→stop→start still plays every time
                    sound.play();
                }
            })
        });
    }
    fn front(&self) -> (Option<String>, Option<String>) {
        let Some(app) = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication() else { return (None, None) };
        (app.localizedName().map(|n| n.to_string()), app.bundleIdentifier().map(|b| b.to_string()))
    }
    fn transcriber(&self, m: &models::Model, models_dir: &Path) -> Result<Box<dyn Transcriber>, String> {
        runtime::transcriber(m, models_dir)
    }
    fn speech_check(&self) -> runtime::SpeechCheck {
        let model = crate::vad::model_path(tauri::Manager::path(&self.0).resource_dir().ok());
        Box::new(move |audio| crate::vad::speech(model.as_deref().map_err(|e| e.clone())?, audio))
    }
    fn model_event(&self, id: &str, state: &str, extra: serde_json::Value) {
        crate::model_event(&self.0, id, state, extra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::Segment;
    use std::time::Instant;

    /// What the fake Mac answers, and what the session asked of it.
    #[derive(Default)]
    struct Log {
        mic: Option<Mic>,
        ax: bool,
        speech: System,
        /// What each recording hears; one second of sound unless set.
        audio: Option<Vec<f32>>,
        /// What the transcriber hears in that audio.
        words: Vec<&'static str>,
        /// Scripted failures: opening the mic, loading the model, transcribing.
        mic_fails: Option<&'static str>,
        load_fails: Option<&'static str>,
        transcribe_fails: Option<&'static str>,
        /// The speech check finds no speech in the recording.
        no_speech: bool,
        /// How many times the speech check ran.
        checks: usize,
        /// Job 482: fails the warm-up (1.5 s of silence) only.
        warm_fails: Option<&'static str>,
        /// Job 482: a load, or a warm-up, waits while this is set, so a test can press and let go during it.
        hold_load: bool,
        hold_warm: bool,
        /// Job 482: the next recording's `finish` waits until this lock is free (trial 1, C1).
        finish_gate: Option<Arc<Mutex<()>>>,
        /// Job 482: a run that isn't a warm-up panics, after the log's lock is let go (AC32).
        panics: bool,
        /// Job 482: the thread of each load and each run, the runs in progress, and whether two ever overlapped.
        threads: Vec<std::thread::ThreadId>,
        running: usize,
        overlapped: bool,
        asked_mic: usize,
        recorded: usize,
        loaded: Vec<String>,
        /// The length of the audio of each call to the model.
        heard: Vec<usize>,
        freed: Vec<String>,
        /// What the Settings window was told: the model, its state and the extra fields.
        events: Vec<(String, String, serde_json::Value)>,
        levels: usize,
        shown: Vec<Pill>,
        pasted: Vec<String>,
        typed: Vec<bool>,
        sounds: Vec<Sound>,
        /// Job 483: what each recording hears before its stop, in turn, before `audio`.
        audios: std::collections::VecDeque<Vec<f32>>,
        /// Job 483: after the stop, the mic hears speech (0.1) this long, then quiet (0.0).
        talk_after_stop: Duration,
        /// Job 483: the mic delivers the tail this far behind the clock, as a real mic's buffers are (Q40).
        mic_lag: Duration,
        /// Job 483: the mic delivers no samples after the stop.
        quiet_mic: bool,
        /// Job 483: the mic never opened: it hears nothing and `finish` fails.
        mic_never_opened: Option<&'static str>,
        /// Job 483: the speech check fails, or takes 1 s, on its readings during a tail.
        check_fails: bool,
        check_slow: bool,
        /// Job 483: each recording, by the order it opened.
        recs: Vec<FakeRec>,
        /// Job 483: what the model hears in a clip whose first sample is the key, instead of `words`.
        clip_words: Vec<(f32, &'static str)>,
        /// Job 483: the audio of each run of the model that isn't a warm-up.
        clips: Vec<Vec<f32>>,
        /// Job 483: what happened and when: "record 0", "cut 0", "finish 0", "sound Stop", "show Writing", "paste …".
        at: Vec<(String, Instant)>,
    }

    /// Job 483: one fake mic recording. Its tail grows by 16 samples a millisecond from its stop, which is the first
    /// time the session asks it anything but its level, until its tail cut or its `finish`.
    #[derive(Clone)]
    struct FakeRec {
        audio: Vec<f32>,
        fails: Option<String>,
        never_opened: bool,
        quiet: bool,
        lag: Duration,
        talk: Duration,
        stopped: Option<Instant>,
        cut: Option<Instant>,
        finished: Option<Instant>,
        /// The tail's length in the clip `finish` returned.
        tail: Option<usize>,
    }

    impl FakeRec {
        fn stop(&mut self) -> Instant {
            *self.stopped.get_or_insert_with(Instant::now)
        }
        /// The tail's samples delivered by now, up to the cut.
        fn tail(&mut self) -> Vec<f32> {
            let stopped = self.stop();
            if self.quiet || self.never_opened {
                return vec![];
            }
            let end = self.cut.or(self.finished).unwrap_or_else(Instant::now);
            let n = (end.saturating_duration_since(stopped).saturating_sub(self.lag).as_micros() * 16 / 1000) as usize;
            let talk = (self.talk.as_micros() * 16 / 1000) as usize;
            (0..n).map(|i| if i < talk { 0.1 } else { 0.0 }).collect()
        }
        fn so_far(&mut self) -> Vec<f32> {
            if self.never_opened {
                self.stop();
                return vec![];
            }
            let tail = self.tail();
            [self.audio.clone(), tail].concat()
        }
    }

    #[derive(Clone, Default)]
    struct FakeMac(Arc<Mutex<Log>>);

    /// The fake Mac, this recording's number in its log, and the gate its `finish` waits on.
    struct FakeRecording(FakeMac, usize, Option<Arc<Mutex<()>>>);

    /// A model that hears the log's words, or fails as scripted, and notes when it's freed.
    struct FakeModel(String, FakeMac);

    /// The warm-up's audio: 1.5 s of silence.
    fn silent(audio: &[f32]) -> bool {
        audio.len() == WARM_UP && audio.iter().all(|x| *x == 0.0)
    }

    impl Transcriber for FakeModel {
        fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
            let warm = silent(audio);
            let mut l = self.1.0.lock().unwrap();
            l.heard.push(audio.len());
            if !warm {
                l.clips.push(audio.to_vec());
            }
            l.threads.push(std::thread::current().id());
            l.running += 1;
            l.overlapped |= l.running > 1;
            drop(l);
            while warm && self.1.0.lock().unwrap().hold_warm {
                std::thread::sleep(Duration::from_millis(1));
            }
            std::thread::sleep(Duration::from_millis(1)); // long enough for a second run to overlap, if one could
            let mut l = self.1.0.lock().unwrap();
            l.running -= 1;
            if l.panics && !warm {
                drop(l);
                panic!("scripted panic in the model");
            }
            match if warm { l.warm_fails } else { l.transcribe_fails } {
                Some(e) => Err(e.into()),
                None => match l.clip_words.iter().find(|(first, _)| audio.first() == Some(first)) {
                    Some((_, said)) => Ok(vec![Segment { start: 0.0, end: 1.0, text: said.to_string() }]),
                    None => Ok(l.words.iter().map(|t| Segment { start: 0.0, end: 1.0, text: t.to_string() }).collect()),
                },
            }
        }
    }

    impl Drop for FakeModel {
        fn drop(&mut self) {
            // A failed assert that held this lock poisons it; take it anyway, or the unwind aborts the test binary.
            self.1.0.lock().unwrap_or_else(|e| e.into_inner()).freed.push(self.0.clone());
        }
    }

    impl Recording for FakeRecording {
        fn level(&self) -> f32 {
            0.5
        }
        fn finish(self: Box<Self>) -> Result<Vec<f32>, String> {
            if let Some(gate) = &self.2 {
                drop(gate.lock());
            }
            let mut l = self.0.0.lock().unwrap();
            let r = &mut l.recs[self.1];
            r.stop();
            r.finished = Some(Instant::now());
            let clip = r.so_far();
            r.tail = Some(clip.len().saturating_sub(r.audio.len()));
            let fails = r.fails.clone();
            l.at.push((format!("finish {}", self.1), Instant::now()));
            fails.map_or(Ok(clip), Err)
        }
        fn heard(&self) -> usize {
            self.0.0.lock().unwrap().recs[self.1].so_far().len()
        }
        fn latest(&self, samples: usize) -> (Vec<f32>, usize) {
            let all = self.0.0.lock().unwrap().recs[self.1].so_far();
            (all[all.len().saturating_sub(samples)..].to_vec(), all.len())
        }
        fn cut(&self) -> TailCut {
            self.0.0.lock().unwrap().recs[self.1].stop();
            let (mac, n) = (self.0.clone(), self.1);
            Arc::new(move || {
                let mut l = mac.0.lock().unwrap();
                if l.recs[n].cut.is_none() && l.recs[n].finished.is_none() {
                    l.recs[n].cut = Some(Instant::now());
                    l.at.push((format!("cut {n}"), Instant::now()));
                }
            })
        }
    }

    impl World for FakeMac {
        fn mic(&self) -> Mic {
            self.0.lock().unwrap().mic.unwrap_or(Mic::Allowed)
        }
        fn ask_mic(&self) {
            self.0.lock().unwrap().asked_mic += 1;
        }
        fn ax(&self) -> bool {
            self.0.lock().unwrap().ax
        }
        fn speech(&self) -> System {
            self.0.lock().unwrap().speech.clone()
        }
        fn record(&self) -> Box<dyn Recording> {
            let mut l = self.0.lock().unwrap();
            l.recorded += 1;
            let audio = l.audios.pop_front().or(l.audio.clone()).unwrap_or(vec![0.1; runtime::RATE as usize]);
            let fails = l.mic_never_opened.or(l.mic_fails).map(String::from);
            let rec = FakeRec {
                audio,
                fails,
                never_opened: l.mic_never_opened.is_some(),
                quiet: l.quiet_mic,
                lag: l.mic_lag,
                talk: l.talk_after_stop,
                stopped: None,
                cut: None,
                finished: None,
                tail: None,
            };
            let n = l.recs.len();
            l.recs.push(rec);
            l.at.push((format!("record {n}"), Instant::now()));
            Box::new(FakeRecording(self.clone(), n, l.finish_gate.take()))
        }
        fn paste(&self, text: &str, typed: bool) -> Result<(), String> {
            let mut l = self.0.lock().unwrap();
            if !l.ax {
                return Err(dictation::NO_AX.into());
            }
            l.pasted.push(text.into());
            l.typed.push(typed);
            l.at.push((format!("paste {text}"), Instant::now()));
            Ok(())
        }
        fn show(&self, p: Pill) {
            let mut l = self.0.lock().unwrap();
            let name = format!("{p:?}");
            l.at.push((format!("show {}", name.split([' ', '{']).next().unwrap_or_default()), Instant::now()));
            l.shown.push(p);
        }
        fn level(&self, _: f32) {
            self.0.lock().unwrap().levels += 1;
        }
        fn place(&self, _: String) {}
        fn sound(&self, s: Sound) {
            let mut l = self.0.lock().unwrap();
            l.at.push((format!("sound {s:?}"), Instant::now()));
            l.sounds.push(s);
        }
        fn front(&self) -> (Option<String>, Option<String>) {
            (Some("Notes".into()), Some("com.apple.Notes".into()))
        }
        fn transcriber(&self, m: &models::Model, _: &Path) -> Result<Box<dyn Transcriber>, String> {
            self.0.lock().unwrap().threads.push(std::thread::current().id());
            while self.0.lock().unwrap().hold_load {
                std::thread::sleep(Duration::from_millis(1));
            }
            let mut l = self.0.lock().unwrap();
            if let Some(e) = l.load_fails {
                return Err(e.into());
            }
            l.loaded.push(m.id.clone());
            Ok(Box::new(FakeModel(m.id.clone(), self.clone())))
        }
        fn speech_check(&self) -> runtime::SpeechCheck {
            let mac = self.clone();
            // A range for each run of samples that aren't 0: all speech, no pauses, in a clip of 0.1s, so the cut
            // is every 30 s.
            Box::new(move |a| {
                let mut l = mac.0.lock().unwrap();
                l.checks += 1;
                // Job 483: a reading in a tail is a window of at most 1 s while a recording is past its stop.
                let tail = a.len() <= runtime::RATE as usize && l.recs.iter().any(|r| r.stopped.is_some() && r.finished.is_none());
                if tail && l.check_fails {
                    return Err("the speech check failed".into());
                }
                if tail && l.check_slow {
                    drop(l);
                    std::thread::sleep(Duration::from_secs(1));
                    l = mac.0.lock().unwrap();
                }
                if l.no_speech {
                    return Ok(vec![]);
                }
                let mut ranges: Vec<(usize, usize)> = Vec::new();
                for (i, x) in a.iter().enumerate() {
                    match ranges.last_mut() {
                        Some(r) if *x != 0.0 && r.1 == i => r.1 = i + 1,
                        _ if *x != 0.0 => ranges.push((i, i + 1)),
                        _ => {}
                    }
                }
                Ok(ranges)
            })
        }
        fn model_event(&self, id: &str, state: &str, extra: serde_json::Value) {
            self.0.lock().unwrap().events.push((id.into(), state.into(), extra));
        }
    }

    impl FakeMac {
        /// Waits until `done` holds for the log, failing the test after a second.
        fn wait(&self, done: impl Fn(&Log) -> bool) {
            let t = Instant::now();
            while !done(&self.0.lock().unwrap()) {
                assert!(t.elapsed() < Duration::from_secs(1), "timed out waiting on the fake Mac");
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        fn shown(&self) -> Vec<Pill> {
            self.0.lock().unwrap().shown.clone()
        }
        /// Job 483: as `wait`, failing the test after `limit`.
        fn wait_for(&self, done: impl Fn(&Log) -> bool, limit: Duration) {
            let t = Instant::now();
            while !done(&self.0.lock().unwrap()) {
                assert!(t.elapsed() < limit, "timed out waiting on the fake Mac");
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        /// Job 483: recording `n`, as the log has it now.
        fn rec(&self, n: usize) -> FakeRec {
            self.0.lock().unwrap().recs[n].clone()
        }
        /// Job 483: when `what` first happened at or after `from`.
        fn when(&self, what: &str, from: Instant) -> Option<Instant> {
            self.0.lock().unwrap().at.iter().find(|(w, t)| w == what && *t >= from).map(|(_, t)| *t)
        }
        /// Job 483: every time `what` happened.
        fn all(&self, what: &str) -> Vec<Instant> {
            self.0.lock().unwrap().at.iter().filter(|(w, _)| w == what).map(|(_, t)| *t).collect()
        }
        /// Job 483: the position of `what` in the log, the first one at or after `from`.
        fn place_of(&self, what: &str, from: Instant) -> Option<usize> {
            self.0.lock().unwrap().at.iter().position(|(w, t)| w == what && *t >= from)
        }
    }

    /// Job 483: the length of each run of the model, as `heard` has it, with each dictation clip's logged tail taken
    /// off. A clip cut in pieces carries its tail in its last piece; warm-ups keep their exact lengths.
    fn untailed(l: &Log) -> Vec<usize> {
        let mut clips = l.recs.iter().filter_map(|r| Some((r.audio.len() + r.tail?, r.tail?)));
        let (mut clip, mut sum) = (clips.next(), 0);
        let mut out = vec![];
        for &n in &l.heard {
            match clip {
                Some((whole, tail)) if n != WARM_UP => {
                    sum += n;
                    out.push(if sum == whole { n - tail } else { n });
                    if sum == whole {
                        (clip, sum) = (clips.next(), 0);
                    }
                }
                _ => out.push(n),
            }
        }
        out
    }

    /// A session on a Mac that allows everything and has Apple Speech, with a fresh database.
    fn session() -> (Arc<Session>, FakeMac, tempfile::TempDir) {
        session_timed(Duration::from_secs(voice::TAP_LIMIT_SECS), Duration::from_secs(1))
    }

    /// `second`: how long a second of the "unload after" setting lasts.
    fn session_timed(tap_limit: Duration, second: Duration) -> (Arc<Session>, FakeMac, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        let mac = FakeMac::default();
        {
            let mut l = mac.0.lock().unwrap();
            l.ax = true;
            l.speech = System { language: Some("English".into()), installed: true };
            l.words = vec![" Hello", "there. "];
        }
        let s = Session::new(Box::new(mac.clone()), Arc::new(Mutex::new(db)), Arc::new(crate::ai::tests::Memory::default()), tmp.path().join("models"), 26, tap_limit, second);
        (s, mac, tmp)
    }

    fn listening(hold: bool) -> Pill {
        Pill::Listening { hold, key: "Alt+Space".into(), limit: voice::TAP_LIMIT_SECS }
    }

    fn error(title: &str, hint: &str) -> Pill {
        Pill::Error { title: title.into(), hint: hint.into() }
    }

    /// Each saved trace: how it ended, why, the model and each step's text.
    fn traces(s: &Session) -> Vec<serde_json::Value> {
        let db = s.db.lock().unwrap();
        let mut q = db.prepare("SELECT id, outcome, reason, model FROM trace ORDER BY id").unwrap();
        let rows = q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?)));
        let rows: Vec<_> = rows.unwrap().map(Result::unwrap).collect();
        let mut q = db.prepare("SELECT kind, text FROM step WHERE trace = ?1 ORDER BY rowid").unwrap();
        rows.into_iter()
            .map(|(id, outcome, reason, model)| {
                let steps: Vec<(String, String)> = q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
                serde_json::json!({ "outcome": outcome, "reason": reason, "model": model, "steps": steps })
            })
            .collect()
    }

    fn traced(outcome: &str, reason: Option<&str>, steps: &[(&str, &str)]) -> serde_json::Value {
        serde_json::json!({ "outcome": outcome, "reason": reason, "model": "apple-speech", "steps": steps })
    }

    #[test]
    fn hold_press_talk_and_let_go_pastes_the_words() {
        let (s, mac, _tmp) = session();
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        mac.wait(|l| l.shown.len() == 3);
        assert_eq!(mac.shown(), [listening(true), Pill::Writing, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    #[test]
    fn a_pasted_dictation_saves_its_trace() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().words = vec!["Uh, hello", "there."];
        let before = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as i64;
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        let steps = [("speech-to-text", "Uh, hello there."), ("rules", "Hello there.")];
        assert_eq!(traces(&s), [traced("pasted", None, &steps)]);

        let db = s.db.lock().unwrap();
        let q = "SELECT started, mode, app, bundle, audio_ms, load_ms, paste_ms FROM trace";
        let (started, mode, app, bundle, audio_ms, load_ms, paste_ms): (i64, String, String, String, i64, f64, f64) =
            db.query_row(q, [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))).unwrap();
        assert!(started >= before && started - before < 1000);
        assert_eq!((mode.as_str(), app.as_str(), bundle.as_str()), ("hold", "Notes", "com.apple.Notes"));
        assert!((1250..=1330).contains(&audio_ms), "1 s and the tail: {audio_ms}");
        assert!(0.0 <= load_ms && load_ms <= paste_ms, "{load_ms} {paste_ms}");
        let q = "SELECT settings, edits FROM step WHERE kind = 'rules'";
        let (settings, edits): (String, String) = db.query_row(q, [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(settings, r#"{"language":"en","tidy":true}"#);
        assert_eq!(edits, r#"[{"kind":"filler","start":0,"end":4,"to":""}]"#);
        let q = "SELECT count(*) FROM step WHERE settings IS NULL AND edits IS NULL AND kind = 'speech-to-text'";
        assert_eq!(db.query_row(q, [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    }

    #[test]
    fn a_dictation_from_the_menu_says_tap_in_its_trace() {
        let (s, mac, _tmp) = session();
        dictate(&s, &mac, true);
        let mode: String = s.db.lock().unwrap().query_row("SELECT mode FROM trace", [], |r| r.get(0)).unwrap();
        assert_eq!(mode, "tap");
    }

    #[test]
    fn the_paste_method_setting_decides_between_pasting_and_typing() {
        let (s, mac, _tmp) = session();
        for (method, n) in [("clipboard", 1), ("type", 2)] {
            let mut v = voice::get(&s.db.lock().unwrap()).unwrap();
            v.paste = method.into();
            voice::set(&s.db.lock().unwrap(), &v).unwrap();
            s.run(Do::Start { clean: false });
            s.run(Do::Stop);
            mac.wait(|l| l.pasted.len() == n);
        }
        assert_eq!(mac.0.lock().unwrap().typed, [false, true]);
    }

    #[test]
    fn the_menu_item_starts_on_one_call_and_pastes_on_the_next() {
        let (s, mac, _tmp) = session();
        s.toggle(false);
        assert_eq!(mac.shown(), [listening(false)]);
        s.toggle(false);
        mac.wait(|l| l.shown.len() == 3); // Added: the dictation is over

        s.toggle(false);
        s.toggle(false);
        mac.wait(|l| l.pasted.len() == 2);
        assert_eq!(mac.shown()[3], listening(false));
        assert_eq!(mac.0.lock().unwrap().recorded, 2);
    }

    #[test]
    fn a_press_while_recording_is_ignored() {
        let (s, mac, _tmp) = session();
        s.run(Do::Start { clean: false });
        s.run(Do::Start { clean: false }); // key repeat
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        mac.wait(|l| l.shown.len() == 3);
        assert_eq!(mac.0.lock().unwrap().recorded, 1);
        assert_eq!(mac.shown(), [listening(true), Pill::Writing, Pill::Added]);
    }

    #[test]
    fn checks_before_recording_run_mic_then_accessibility_then_model() {
        let (s, mac, _tmp) = session();
        let no_model = "Download Parakeet TDT v3 in Settings › Understand";
        let press = |set: &dyn Fn(&mut Log)| {
            set(&mut mac.0.lock().unwrap());
            mac.0.lock().unwrap().shown.clear();
            s.run(Do::Start { clean: false });
            s.run(Do::Stop);
            mac.shown()
        };

        // Nothing allowed and no model: macOS asks for the mic first, and the pill stays quiet.
        let shown = press(&|l| {
            l.mic = Some(Mic::Ask);
            l.ax = false;
            l.speech = System::default();
        });
        assert_eq!(shown, []);
        mac.wait(|l| l.asked_mic == 1);
        assert_eq!(press(&|l| l.mic = Some(Mic::Denied)), [error("Needs the Microphone", pill::ALLOW)]);
        assert_eq!(press(&|l| l.mic = Some(Mic::Allowed)), [error("Needs Accessibility", pill::ALLOW)]);
        assert_eq!(press(&|l| l.ax = true), [error("No speech model", no_model)]);
        assert_eq!(mac.0.lock().unwrap().recorded, 0);
        assert!(traces(&s).is_empty(), "blocked before recording: no trace");
    }

    #[test]
    fn the_model_loads_while_the_user_talks_and_stays_loaded() {
        let (s, mac, _tmp) = session();
        s.run(Do::Start { clean: false });
        mac.wait(|l| l.loaded.len() == 1); // before the key is let go
        s.run(Do::Stop);
        mac.wait(|l| l.pasted.len() == 1);
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        mac.wait(|l| l.pasted.len() == 2);
        assert_eq!(mac.0.lock().unwrap().loaded, ["apple-speech"]);
    }

    /// One whole dictation, from the shortcut or, with `menu`, the menu bar item; returns what the pill showed after
    /// Listening.
    fn dictate(s: &Arc<Session>, mac: &FakeMac, menu: bool) -> Vec<Pill> {
        press(s, mac, menu, false)
    }

    /// One dictation from the Dictate shortcut, or from Dictate with cleanup if `clean`; with `menu`, from the menu bar
    /// item, which toggles.
    fn press(s: &Arc<Session>, mac: &FakeMac, menu: bool, clean: bool) -> Vec<Pill> {
        mac.0.lock().unwrap().shown.clear();
        if menu {
            s.toggle(clean);
            s.toggle(clean);
        } else {
            s.run(Do::Start { clean });
            s.run(Do::Stop);
        }
        // Ends on Added, a fallback, Idle or an error.
        mac.wait(|l| l.shown.last().is_some_and(|p| !matches!(p, Pill::Listening { .. } | Pill::Writing | Pill::Cleaning)));
        mac.shown().into_iter().filter(|p| !matches!(p, Pill::Listening { .. })).collect()
    }

    #[test]
    fn a_recording_under_a_quarter_second_shows_and_pastes_nothing() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().audio = Some(vec![0.1; runtime::RATE as usize / 4 - 1]);
        assert_eq!(dictate(&s, &mac, false), [Pill::Idle]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        assert!(traces(&s).is_empty(), "a tap: no trace");
    }

    #[test]
    fn no_words_heard_says_so_with_a_hint_for_the_shortcut_or_the_menu() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().words = vec!["Um,", " uh."]; // all filler: nothing left after rules cleanup
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, error("Didn’t hear anything", "Hold the keys while you talk")]);
        assert_eq!(traces(&s), [traced("nothing_heard", None, &[("speech-to-text", "Um, uh."), ("rules", "")])]);
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().words = vec![];
        assert_eq!(dictate(&s, &mac, true), [Pill::Writing, error("Didn’t hear anything", "Talk, then stop it from the menu bar")]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
    }

    // Parakeet heard "Yeah." in 0.4 s of a quiet room: a recording with no speech in it never reaches the model.
    #[test]
    fn a_recording_with_no_speech_is_nothing_heard_without_the_model() {
        let (s, mac, _tmp) = session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.no_speech, l.words) = (true, vec!["Yeah."]);
        }
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, error("Didn’t hear anything", "Hold the keys while you talk")]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        assert_eq!(traces(&s), [traced("nothing_heard", None, &[])]);
    }

    #[test]
    fn accessibility_lost_mid_dictation_pastes_nothing() {
        let (s, mac, _tmp) = session();
        s.run(Do::Start { clean: false });
        mac.0.lock().unwrap().ax = false;
        s.run(Do::Stop);
        mac.wait(|l| l.shown.len() == 3);
        assert_eq!(mac.shown()[1..], [Pill::Writing, error("Needs Accessibility", pill::ALLOW)]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        let steps = [("speech-to-text", "Hello there."), ("rules", "Hello there.")];
        assert_eq!(traces(&s), [traced("not_pasted", Some(dictation::NO_AX), &steps)], "the text is kept");
    }

    #[test]
    fn a_model_or_mic_failure_says_couldnt_add_your_words_with_the_reason() {
        let (s, mac, _tmp) = session();
        let fails = |e: &str| error("Couldn’t add your words", e);
        mac.0.lock().unwrap().load_fails = Some("Couldn't load Apple Speech: broken");
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, fails("Couldn't load Apple Speech: broken")]);
        let mut l = mac.0.lock().unwrap();
        (l.load_fails, l.transcribe_fails) = (None, Some("The model choked."));
        drop(l);
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, fails("The model choked.")]);
        let mut l = mac.0.lock().unwrap();
        (l.transcribe_fails, l.mic_fails) = (None, Some("The microphone stopped unexpectedly."));
        drop(l);
        // Writing shows at the stop, before the mic fails after the tail (job 483, Q12).
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, fails("The microphone stopped unexpectedly.")]);
        let mut l = mac.0.lock().unwrap();
        (l.mic_fails, l.mic_never_opened) = (None, Some("Couldn't open the microphone: no device"));
        drop(l);
        // A mic that never opened heard nothing: no tail and no Writing (job 483, AC31).
        assert_eq!(dictate(&s, &mac, false), [fails("Couldn't open the microphone: no device")]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        // The mic failing never reached speech-to-text: no trace.
        let failed = |why| traced("failed", Some(why), &[]);
        assert_eq!(traces(&s), [failed("Couldn't load Apple Speech: broken"), failed("The model choked.")]);
    }

    #[test]
    fn ask_how_it_went_follows_a_pasted_dictation_only_when_switched_on() {
        let (s, mac, _tmp) = session();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added], "off by default");
        let v = voice::get(&s.db.lock().unwrap()).unwrap();
        voice::set(&s.db.lock().unwrap(), &voice::Voice { rate: true, ..v }).unwrap();
        let id: i64 = s.db.lock().unwrap().query_row("SELECT max(id) FROM trace", [], |r| r.get(0)).unwrap();
        dictate(&s, &mac, false);
        // Ask comes just after Added, once the trace is saved.
        mac.wait(|l| l.shown.iter().any(|p| matches!(p, Pill::Ask { .. })));
        assert_eq!(mac.shown()[1..], [Pill::Writing, Pill::Added, Pill::Ask { trace: id + 1 }]);
        mac.0.lock().unwrap().words = vec![" um"];
        assert!(!dictate(&s, &mac, false).iter().any(|p| matches!(p, Pill::Ask { .. })), "nothing pasted, nothing to rate");
    }

    #[test]
    fn switching_models_frees_the_old_one_and_loads_the_new_one_on_the_next_dictation() {
        let (s, mac, tmp) = session();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        // Whisper downloaded (a sparse file at its catalog size) and picked on Speech models.
        let dir = tmp.path().join("models/whisper-large-v3-turbo");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(dir.join("ggml-large-v3-turbo.bin")).unwrap().set_len(1624555275).unwrap();
        let speech = mac.speech();
        models::select(&s.db.lock().unwrap(), "stt", "whisper-large-v3-turbo", 26, &speech).unwrap();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        let l = mac.0.lock().unwrap();
        assert_eq!((l.loaded.as_slice(), l.freed.as_slice()), (&["apple-speech".to_string(), "whisper-large-v3-turbo".into()][..], &["apple-speech".to_string()][..]));
    }

    fn unload_after(s: &Session, secs: i64) {
        models::set_unload_after(&s.db.lock().unwrap(), secs).unwrap();
    }

    fn freed(mac: &FakeMac) -> usize {
        mac.0.lock().unwrap().freed.len()
    }

    #[test]
    fn the_model_is_freed_after_the_idle_time_unless_never() {
        // A minute of idle time is 60 ms here.
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(1));
        unload_after(&s, 60);
        dictate(&s, &mac, false);
        assert_eq!(freed(&mac), 0, "not before the time");
        mac.wait(|l| l.freed == ["apple-speech"]);

        unload_after(&s, -1);
        dictate(&s, &mac, false);
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(freed(&mac), 1, "never");
    }

    #[test]
    fn right_after_use_frees_the_model_once_the_dictation_ends() {
        let (s, mac, _tmp) = session();
        unload_after(&s, 0);
        dictate(&s, &mac, false);
        mac.wait(|l| l.freed == ["apple-speech"]);
    }

    #[test]
    fn the_model_is_never_freed_mid_dictation() {
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(1));
        unload_after(&s, 60);
        dictate(&s, &mac, false); // its timer would run out during the next dictation
        s.run(Do::Start { clean: false });
        s.schedule_unload(); // the idle time changed on Speech models mid-dictation
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(freed(&mac), 0);
        s.run(Do::Stop);
        mac.wait(|l| l.pasted.len() == 2);
        assert_eq!(mac.0.lock().unwrap().loaded.len(), 1, "same model, still loaded");
        mac.wait(|l| l.freed.len() == 1); // and freed once idle again
    }

    #[test]
    fn a_dictation_during_the_idle_time_restarts_the_wait() {
        // A minute of idle time is 300 ms here.
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(5));
        unload_after(&s, 60);
        dictate(&s, &mac, false);
        std::thread::sleep(Duration::from_millis(200));
        dictate(&s, &mac, false);
        std::thread::sleep(Duration::from_millis(200)); // the first wait has run out
        assert_eq!(freed(&mac), 0);
        mac.wait(|l| l.freed.len() == 1);
    }

    #[test]
    fn the_menu_items_dictation_stops_and_pastes_on_its_own_at_the_limit() {
        let (s, mac, _tmp) = session_timed(Duration::from_millis(100), Duration::from_secs(1));
        s.toggle(false);
        std::thread::sleep(Duration::from_millis(40));
        assert!(mac.0.lock().unwrap().pasted.is_empty(), "not before the limit");
        mac.wait(|l| l.shown.len() == 3);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
        assert_eq!(mac.shown()[1..], [Pill::Writing, Pill::Added]);
    }

    #[test]
    fn level_bars_stop_when_the_recording_ends() {
        let levels = |mac: &FakeMac| mac.0.lock().unwrap().levels;
        let stays = |mac: &FakeMac| {
            let n = levels(mac);
            std::thread::sleep(Duration::from_millis(150));
            assert_eq!(levels(mac), n);
        };
        let (s, mac, _tmp) = session_timed(Duration::from_millis(100), Duration::from_secs(1));
        s.toggle(false);
        mac.wait(|l| l.pasted.len() == 1); // at the limit
        assert!(levels(&mac) > 0);
        stays(&mac);
        for menu in [false, true] {
            let (s, mac, _tmp) = session();
            if menu { s.toggle(false) } else { s.run(Do::Start { clean: false }) }
            mac.wait(|l| l.levels > 0);
            s.run(Do::Stop);
            mac.wait(|l| l.pasted.len() == 1);
            stays(&mac);
        }
    }

    /// Sets the Fast model to "m" on a local server at `base`.
    fn fast_model(s: &Session, base: &str) {
        let db = s.db.lock().unwrap();
        ai::add(&db, &*s.keys, "openai", "Local", &format!("{base}/v1"), "").unwrap();
        let id = db.query_row("SELECT id FROM provider", [], |r| r.get(0)).unwrap();
        ai::set(&db, "fast", id, "m").unwrap();
    }

    fn answer(text: &str) -> &'static str {
        Box::leak(format!(r#"{{"choices":[{{"message":{{"content":"{text}"}}}}],"usage":{{"prompt_tokens":5,"completion_tokens":2}}}}"#).into_boxed_str())
    }

    /// The saved cleanup step: its text and its settings JSON.
    fn cleanup_step(s: &Session) -> Option<(String, serde_json::Value)> {
        let q = "SELECT text, settings FROM step WHERE kind = 'cleanup'";
        let (text, json): (String, String) = s.db.lock().unwrap().query_row(q, [], |r| Ok((r.get(0)?, r.get(1)?))).ok()?;
        Some((text, serde_json::from_str(&json).unwrap()))
    }

    #[test]
    fn dictate_with_cleanup_pastes_the_cleaned_text_and_traces_the_step() {
        let (s, mac, _tmp) = session();
        fast_model(&s, &crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Hello there!"))]));
        assert_eq!(press(&s, &mac, false, true), [Pill::Writing, Pill::Cleaning, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there!"]);
        let steps = [("speech-to-text", "Hello there."), ("rules", "Hello there."), ("cleanup", "Hello there!")];
        assert_eq!(traces(&s), [traced("pasted", None, &steps)]);
        let (_, settings) = cleanup_step(&s).unwrap();
        assert_eq!((&settings["model"], &settings["cost"]["kind"], &settings["fallback"]), (&"m".into(), &"free".into(), &serde_json::Value::Null));
    }

    #[test]
    fn the_plain_shortcut_never_runs_cleanup_even_with_a_fast_model() {
        let (s, mac, _tmp) = session();
        fast_model(&s, &crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Hello there!"))]));
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
        assert!(cleanup_step(&s).is_none());
    }

    #[test]
    fn the_menu_item_can_start_cleanup_too() {
        let (s, mac, _tmp) = session();
        fast_model(&s, &crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Hello there!"))]));
        assert_eq!(press(&s, &mac, true, true), [Pill::Writing, Pill::Cleaning, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there!"]);
    }

    #[test]
    fn cleanup_that_fails_pastes_the_rules_text_and_says_why() {
        for (name, base, reason) in [
            ("an error", crate::ai::tests::stub(vec![("/v1/chat/completions", 500, "oops")]), "AI didn’t answer"),
            ("a reply", crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Sure, here is Hello there."))]), "AI replied instead"),
            ("a rewrite", crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Greetings to you, my dear friend, how are you doing today"))]), "AI changed too much"),
        ] {
            let (s, mac, _tmp) = session();
            fast_model(&s, &base);
            assert_eq!(press(&s, &mac, false, true), [Pill::Writing, Pill::Cleaning, Pill::Fallback { reason: reason.into() }], "{name}");
            assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."], "{name}");
            let (text, settings) = cleanup_step(&s).unwrap();
            assert_eq!((text.as_str(), &settings["fallback"]), ("Hello there.", &reason.into()), "{name}");
            assert_eq!(traces(&s)[0]["outcome"], "pasted");
        }
    }

    #[test]
    fn cleanup_slower_than_its_budget_pastes_the_rules_text() {
        // A server that takes the request and never answers; a "second" of 100 ms makes the 3 s budget 300 ms.
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let held: Vec<_> = l.incoming().flatten().collect();
            std::thread::sleep(Duration::from_secs(10));
            drop(held);
        });
        let (s, mac, _tmp) = session_timed(Duration::from_secs(voice::TAP_LIMIT_SECS), Duration::from_millis(100));
        fast_model(&s, &base);
        assert_eq!(press(&s, &mac, false, true), [Pill::Writing, Pill::Cleaning, Pill::Fallback { reason: "AI took too long".into() }]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    #[test]
    fn cleanup_without_a_fast_model_pastes_the_rules_text() {
        let (s, mac, _tmp) = session();
        assert_eq!(press(&s, &mac, false, true), [Pill::Writing, Pill::Cleaning, Pill::Fallback { reason: "No Fast model".into() }]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
        let (_, settings) = cleanup_step(&s).unwrap();
        assert_eq!((&settings["model"], settings["detail"].as_str()), (&serde_json::Value::Null, Some("Fast model: Not set")));
    }

    fn sounds(mac: &FakeMac) -> Vec<Sound> {
        std::mem::take(&mut mac.0.lock().unwrap().sounds)
    }

    #[test]
    fn a_sound_plays_at_start_and_stop_with_both_shortcuts_and_from_the_menu() {
        for menu in [false, true] {
            let (s, mac, _tmp) = session();
            for clean in [false, true] {
                press(&s, &mac, menu, clean);
                assert_eq!(sounds(&mac), [Sound::Start, Sound::Stop], "menu {menu}, clean {clean}");
            }
        }
    }

    #[test]
    fn a_recording_too_short_to_keep_still_plays_the_stop_sound() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().audio = Some(vec![0.1; 10]);
        assert_eq!(dictate(&s, &mac, false), [Pill::Idle]);
        assert_eq!(sounds(&mac), [Sound::Start, Sound::Stop]);
    }

    #[test]
    fn with_sounds_off_nothing_plays() {
        let (s, mac, _tmp) = session();
        let db = s.db.lock().unwrap();
        voice::set(&db, &voice::Voice { sounds: false, ..voice::get(&db).unwrap() }).unwrap();
        drop(db);
        dictate(&s, &mac, true);
        assert!(sounds(&mac).is_empty());
    }

    // AC48, Q44: a quick tap no second press followed, and a press another key ended, are thrown away with no sound.
    #[test]
    fn a_drop_says_nothing_was_heard_and_a_discard_hides_the_pill_both_silent() {
        for (d, pill) in [(Do::Drop, error("Didn’t hear anything", "Hold the keys while you talk")), (Do::Discard, Pill::Idle)] {
            let (s, mac, _tmp) = session();
            s.run(Do::Start { clean: false });
            s.run(d);
            assert!(!s.recording());
            assert_eq!(mac.shown().last(), Some(&pill), "{d:?}");
            std::thread::sleep(Duration::from_millis(50));
            assert_eq!(sounds(&mac), [Sound::Start], "{d:?}: no second sound");
            assert!(mac.0.lock().unwrap().pasted.is_empty(), "{d:?}");
        }
    }

    #[test]
    fn esc_while_recording_cancels_with_the_stop_sound_and_pastes_nothing() {
        for menu in [false, true] {
            let (s, mac, _tmp) = session();
            if menu { s.toggle(false) } else { s.run(Do::Start { clean: false }) }
            assert!(s.recording());
            s.run(Do::Cancel);
            assert!(!s.recording());
            assert_eq!(mac.shown().last(), Some(&Pill::Idle));
            mac.wait(|l| l.sounds.len() == 2);
            assert_eq!(sounds(&mac), [Sound::Start, Sound::Stop]);
            std::thread::sleep(Duration::from_millis(50));
            assert!(mac.0.lock().unwrap().pasted.is_empty(), "menu {menu}");
            assert!(traces(&s).is_empty());
        }
    }

    #[test]
    fn a_discard_drops_the_dictation_with_no_sound_and_no_paste() {
        let (s, mac, _tmp) = session();
        s.run(Do::Start { clean: false });
        s.run(Do::Discard);
        mac.wait(|l| l.shown.last() == Some(&Pill::Idle));
        assert_eq!(sounds(&mac), [Sound::Start]);
        std::thread::sleep(Duration::from_millis(50));
        assert!(mac.0.lock().unwrap().pasted.is_empty() && traces(&s).is_empty());
    }

    #[test]
    fn the_recording_flag_follows_the_slot_and_a_failed_start_never_sets_it() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().ax = false;
        s.run(Do::Start { clean: false });
        assert!(!s.recording(), "blocked before recording");
        mac.0.lock().unwrap().ax = true;
        s.run(Do::Start { clean: false });
        assert!(s.recording());
        s.run(Do::Stop);
        assert!(!s.recording());
        s.run(Do::Cancel); // nothing recording: nothing happens
        mac.wait(|l| l.pasted.len() == 1);
        assert_eq!(sounds(&mac), [Sound::Start, Sound::Stop]);
    }

    /// The Shortcuts module with `s`'s saved voice typing settings, and `key` as Dictate (and `clean` as cleanup).
    fn keys(s: &Arc<Session>, key: &str, clean: Option<&str>) -> crate::shortcuts::tests::Rec {
        let db = s.db.lock().unwrap();
        let v = voice::Voice { key: key.into(), clean: clean.map(Into::into), ..voice::get(&db).unwrap() };
        voice::set(&db, &v).unwrap();
        drop(db);
        crate::shortcuts::tests::with(&v, &crate::shortcuts::tests::notes(false, ""))
    }

    // Trial 2 C110, AC27: a lock whose dictation the menu stopped, or whose start returned early, is over: Esc goes on
    // to the app, and the next press starts.
    #[test]
    fn after_the_session_ends_a_locked_dictation_esc_goes_on_and_the_next_press_starts() {
        use crate::hotkey::{ALT, ESC, Mods, tests::m};
        use crate::shortcuts::Input;
        let (s, mac, _tmp) = session();
        let sh = keys(&s, "Alt", None);
        let alt = m(&[ALT]);
        let lock = |t: f64| [flags(alt), flags(Mods::NONE), flags(alt), flags(Mods::NONE)].into_iter().enumerate().for_each(|(i, e)| {
            drive(&s, &sh, t + i as f64 / 10.0, e);
        });
        let esc = |t: f64| {
            let consumed = drive(&s, &sh, t, Input::Press { code: ESC, mods: Mods::NONE, repeat: false });
            drive(&s, &sh, t + 0.1, Input::Release { mods: Mods::NONE });
            consumed
        };
        lock(0.0);
        assert!(s.recording(), "locked");
        s.toggle(false); // the menu stops it
        assert!(!esc(1.0), "Esc goes on to the app");
        drive(&s, &sh, 2.0, flags(alt));
        assert!(s.recording(), "the next press starts");
        drive(&s, &sh, 2.5, flags(Mods::NONE));
        mac.0.lock().unwrap().ax = false; // the start returns early
        lock(5.0);
        assert!(!s.recording());
        assert!(!esc(6.0), "Esc goes on to the app");
        mac.0.lock().unwrap().ax = true;
        drive(&s, &sh, 7.0, flags(alt));
        assert!(s.recording(), "the next press starts");
    }

    // Trial 2 C111 and C130: a command's Stop (the recorder opening) never overtakes the tap's Start still on its way
    // to the session. Every answer goes through one stream, in the order the module gave it.
    #[test]
    fn a_commands_stop_never_overtakes_the_taps_start() {
        use crate::hotkey::{ALT, CTRL, Mods, tests::m};
        let (s, _mac, _tmp) = session();
        let v = voice::get(&s.db.lock().unwrap()).unwrap();
        let v = voice::Voice { key: "Ctrl+Alt".into(), ..v };
        let n = crate::meeting::get(&s.db.lock().unwrap()).unwrap();
        type Change<'a> = &'a dyn Fn(&crate::shortcuts::Shortcuts);
        // Must never happen 2: the recorder opens, voice typing goes off, a key changes, a setting changes.
        let changes: [Change; 4] = [
            &|sh| sh.pause(true, &v, &n, 0.1),
            &|sh| sh.sync_voice(&voice::Voice { on: false, ..v.clone() }, 0.1),
            &|sh| sh.sync_voice(&voice::Voice { key: "Ctrl+Shift".into(), ..v.clone() }, 0.1),
            &|sh| sh.sync_voice(&voice::Voice { double_tap_lock: false, ..v.clone() }, 0.1),
        ];
        for (i, change) in changes.iter().enumerate() {
            let sh = crate::shortcuts::tests::with(&v, &crate::shortcuts::tests::notes(false, "")); // trial 4 C320
            let env = crate::shortcuts::tests::ENV;
            sh.event(flags(m(&[CTRL, ALT])), 0.0, env); // the tap thread: Start, not run yet
            change(&sh); // a command thread
            let run = sh.took();
            assert_eq!(run, [Do::Start { clean: false }, Do::Discard], "change {i}");
            s.run(run[0]); // the stream's thread, in order
            assert!(s.recording(), "change {i}: started");
            s.run(run[1]);
            assert!(!s.recording(), "change {i}: the Discard came after the Start");
            sh.event(flags(Mods::NONE), 0.2, env);
            assert!(sh.took().is_empty(), "change {i}: the release answers nothing");
        }
    }

    /// One tap event through the module, and its actions through the session, as the app's stream runs them.
    fn drive(s: &Arc<Session>, sh: &crate::shortcuts::tests::Rec, t: f64, e: crate::shortcuts::Input) -> bool {
        let consumed = sh.event(e, t, crate::shortcuts::Env { live: &|| s.recording(), input: true });
        sh.took().into_iter().for_each(|d| s.run(d));
        consumed
    }

    fn flags(mods: crate::hotkey::Mods) -> crate::shortcuts::Input {
        crate::shortcuts::Input::Flags { mods }
    }

    // AC26, trial 1 C11: Esc with the set held cancels, and letting go of the set starts nothing.
    #[test]
    fn esc_with_the_set_held_cancels_and_letting_go_starts_nothing() {
        use crate::hotkey::{ALT, CTRL, ESC, Mods, tests::m};
        let (s, mac, _tmp) = session();
        let sh = keys(&s, "Ctrl+Alt", None);
        let ca = m(&[CTRL, ALT]);
        drive(&s, &sh, 0.0, flags(ca));
        assert!(s.recording());
        assert!(drive(&s, &sh, 0.5, crate::shortcuts::Input::Press { code: ESC, mods: ca, repeat: false }), "Esc is consumed");
        drive(&s, &sh, 0.6, flags(m(&[ALT])));
        drive(&s, &sh, 0.7, flags(Mods::NONE));
        std::thread::sleep(Duration::from_millis(50));
        assert!(!s.recording());
        assert_eq!(mac.0.lock().unwrap().recorded, 1);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
    }

    // AC29, AC37, Q30, Q44: a lock changes nothing in the session, plays no second start sound, and has no time limit.
    #[test]
    fn a_locked_dictation_keeps_the_hold_pill_and_no_time_limit() {
        use crate::hotkey::{ALT, Mods, tests::m};
        let (s, mac, _tmp) = session_timed(Duration::from_millis(5), Duration::from_secs(1));
        let sh = keys(&s, "Alt", None);
        let alt = m(&[ALT]);
        for (t, e) in [(0.0, flags(alt)), (0.1, flags(Mods::NONE)), (0.2, flags(alt)), (0.3, flags(Mods::NONE))] {
            drive(&s, &sh, t, e);
        }
        std::thread::sleep(Duration::from_millis(60));
        assert!(s.recording(), "past the menu's limit");
        assert_eq!(sounds(&mac), [Sound::Start], "AC29: one start sound for the double tap");
        assert!(matches!(mac.shown().last(), Some(Pill::Listening { hold: true, .. })), "{:?}", mac.shown());
        drive(&s, &sh, 1.0, flags(alt));
        mac.wait(|l| l.pasted.len() == 1);
        let mode: String = s.db.lock().unwrap().query_row("SELECT mode FROM trace", [], |r| r.get(0)).unwrap();
        assert_eq!(mode, "hold");
        assert_eq!(mac.0.lock().unwrap().recorded, 1, "the second tap goes on with the first tap's dictation");
    }

    // AC38, trial 1 C10 and C60: C in the first moments of ⌃⌥ runs cleanup, once.
    #[test]
    fn a_key_in_the_first_moments_of_the_set_runs_one_dictation_with_cleanup() {
        use crate::hotkey::{ALT, CTRL, Mods, tests::{C, m}};
        let (s, mac, _tmp) = session();
        fast_model(&s, &crate::ai::tests::stub(vec![("/v1/chat/completions", 200, answer("Hello there!"))]));
        let sh = keys(&s, "Ctrl+Alt", Some("Ctrl+Alt+KeyC"));
        let ca = m(&[CTRL, ALT]);
        drive(&s, &sh, 0.0, flags(ca));
        assert!(drive(&s, &sh, 0.1, crate::shortcuts::Input::Press { code: C, mods: ca, repeat: false }));
        assert!(matches!(mac.shown().last(), Some(Pill::Listening { .. })), "the discard doesn't hide the new dictation's pill: {:?}", mac.shown());
        drive(&s, &sh, 1.0, crate::shortcuts::Input::Release { mods: ca });
        drive(&s, &sh, 1.1, flags(Mods::NONE));
        mac.wait(|l| l.pasted.len() == 1);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there!"]);
        assert_eq!(traces(&s).len(), 1);
        assert!(cleanup_step(&s).is_some());
    }

    // AC80
    #[test]
    fn needs_input_shows_the_pill_error() {
        let (s, mac, _tmp) = session();
        s.run(Do::NeedsInput);
        assert_eq!(mac.shown(), [error("Needs Input Monitoring", "Allow it in Settings › Voice typing")]);
    }

    /// Whisper downloaded: a sparse file at its catalog size.
    fn whisper(tmp: &tempfile::TempDir) {
        let dir = tmp.path().join("models/whisper-large-v3-turbo");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(dir.join("ggml-large-v3-turbo.bin")).unwrap().set_len(1624555275).unwrap();
    }

    // Job 490, AC34, AC50: dictation and meeting notes both get the cut in front of a model that reads the whole clip.
    #[test]
    fn long_audio_reaches_apple_speech_in_pieces_and_whisper_whole() {
        let (s, mac, tmp) = session();
        let len = 75 * runtime::RATE as usize;
        let pieces = [30, 30, 15].map(|secs| secs * runtime::RATE as usize);
        mac.0.lock().unwrap().audio = Some(vec![0.1; len]);
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        let warmed = |pieces: &[usize]| [&[24_000], pieces].concat(); // job 482: the warm-up after each load
        assert_eq!(untailed(&mac.0.lock().unwrap()), warmed(&pieces), "dictation");
        mac.0.lock().unwrap().heard.clear();
        crate::meeting::Stt::transcribe(&*s, &vec![0.1; len], None).unwrap();
        assert_eq!(std::mem::take(&mut mac.0.lock().unwrap().heard), pieces, "a meeting chunk");
        whisper(&tmp);
        models::select(&s.db.lock().unwrap(), "stt", "whisper-large-v3-turbo", 26, &System { language: None, installed: false }).unwrap();
        crate::meeting::Stt::transcribe(&*s, &vec![0.1; len], None).unwrap();
        assert_eq!(mac.0.lock().unwrap().heard, warmed(&[len]), "Whisper reads short windows itself");
    }

    #[test]
    fn meetings_and_dictation_share_one_loaded_model_while_they_pick_the_same() {
        let (s, mac, _tmp) = session();
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        assert_eq!(mac.0.lock().unwrap().loaded, ["apple-speech"], "loaded once, for both");
        assert!(s.meeting_transcriber.lock().unwrap().is_none(), "job 482, AC20: the meeting slot stays empty");
    }

    /// A session whose meeting notes use Whisper and voice typing Apple Speech, each loaded once in its own slot.
    fn two_slots(second: Duration) -> (Arc<Session>, FakeMac, tempfile::TempDir) {
        let (s, mac, tmp) = session_timed(Duration::from_secs(300), second);
        whisper(&tmp);
        models::select(&s.db.lock().unwrap(), models::MEETING_STT, "whisper-large-v3-turbo", 26, &mac.speech()).unwrap();
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        (s, mac, tmp)
    }

    // Job 482, AC21.
    #[test]
    fn meetings_load_their_own_model_and_dictation_keeps_its_own() {
        let (_s, mac, _tmp) = two_slots(Duration::from_secs(1));
        assert_eq!(mac.0.lock().unwrap().loaded, ["whisper-large-v3-turbo", "apple-speech"], "each loaded once, neither swapped out");
        assert_eq!(freed(&mac), 0);
    }

    // Job 482, AC22: as `meeting_session::Mac::idle` does when a transcript is done, with a result or an error.
    #[test]
    fn a_written_up_meeting_frees_its_own_model_and_keeps_dictations() {
        for secs in [-1, 3600] {
            let (s, mac, _tmp) = two_slots(Duration::from_millis(1));
            unload_after(&s, secs);
            s.free_meeting();
            s.schedule_unload();
            std::thread::sleep(Duration::from_millis(50));
            assert_eq!(mac.0.lock().unwrap().freed, ["whisper-large-v3-turbo"], "unload after {secs}");
            assert!(s.transcriber.lock().unwrap().is_some(), "unload after {secs}");
        }
    }

    // Job 482, AC23.
    #[test]
    fn the_unload_timer_frees_dictations_model_only() {
        let (s, mac, _tmp) = two_slots(Duration::from_millis(1));
        unload_after(&s, 60);
        s.schedule_unload();
        mac.wait(|l| l.freed == ["apple-speech"]);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(mac.0.lock().unwrap().freed, ["apple-speech"]);
        assert!(s.meeting_transcriber.lock().unwrap().is_some());
    }

    #[test]
    fn transcribe_again_on_another_downloaded_model_loads_that_one_and_shares_dictations_when_its_the_same() {
        let (s, mac, tmp) = session();
        whisper(&tmp);
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], Some("whisper-large-v3-turbo")).unwrap();
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], Some("apple-speech")).unwrap();
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().loaded, ["whisper-large-v3-turbo", "apple-speech"], "the pick, then dictation's own once");
    }

    #[test]
    fn a_meeting_model_not_downloaded_says_where_to_get_it() {
        let (s, mac, _tmp) = session();
        models::select(&s.db.lock().unwrap(), models::MEETING_STT, "whisper-large-v3-turbo", 26, &mac.speech()).unwrap();
        let err = crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap_err();
        assert_eq!(err, "Download Whisper large-v3-turbo in Settings › Meeting notes");
    }

    #[test]
    fn meeting_notes_play_no_sounds() {
        let (s, mac, _tmp) = session();
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        assert!(sounds(&mac).is_empty());
    }

    // Job 490, AC26: a model that won't load tells the Settings window, with the error.
    #[test]
    fn a_model_that_fails_to_load_sends_its_failed_state_with_the_error() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().load_fails = Some("Couldn't load Apple Speech: broken");
        dictate(&s, &mac, false);
        let failed = ("apple-speech".to_string(), "failed".to_string(), serde_json::json!({ "error": "Couldn't load Apple Speech: broken" }));
        let events = mac.0.lock().unwrap().events.clone(); // the load on press and the one on let go each tell it
        assert!(!events.is_empty() && events.iter().all(|e| *e == failed), "{events:?}");
    }

    // Job 490, AC53: a loaded model whose run fails leaves its slot, so the next dictation loads it again.
    #[test]
    fn a_model_whose_run_fails_is_loaded_again_by_the_next_dictation() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().audio = Some(vec![0.1; 45 * runtime::RATE as usize]); // cut: a piece fails after its retry
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        mac.0.lock().unwrap().transcribe_fails = Some("Metal failed.");
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, error("Couldn’t add your words", "Metal failed.")]);
        assert_eq!(mac.0.lock().unwrap().freed, ["apple-speech"], "dropped from its slot");
        mac.0.lock().unwrap().transcribe_fails = None;
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        assert_eq!(mac.0.lock().unwrap().loaded, ["apple-speech", "apple-speech"], "loaded again");
    }

    // Job 490, AC53: the same for meeting chunks, on the shared slot and on the meeting's own.
    #[test]
    fn a_model_whose_run_fails_is_loaded_again_by_the_next_meeting_chunk() {
        for own in [false, true] {
            let (s, mac, tmp) = session();
            let id = if own { "whisper-large-v3-turbo" } else { "apple-speech" };
            if own {
                whisper(&tmp);
                models::select(&s.db.lock().unwrap(), models::MEETING_STT, id, 26, &mac.speech()).unwrap();
            }
            mac.0.lock().unwrap().transcribe_fails = Some("Metal failed.");
            let err = crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap_err();
            assert_eq!(err, "Metal failed.");
            assert_eq!(crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap_err(), "Metal failed.");
            assert_eq!(mac.0.lock().unwrap().loaded, [id, id], "own slot: {own}");
            assert_eq!(mac.0.lock().unwrap().freed, [id, id], "own slot: {own}");
        }
    }

    // Job 482: the speech thread, the launch load and the warm-up.

    fn onboarded(s: &Session) {
        crate::storage::write_switch(&s.db.lock().unwrap(), crate::storage::ONBOARDED, true).unwrap();
    }

    /// Waits for every job sent to the speech thread so far.
    fn drained(s: &Session) {
        s.on_speech(|| ()).unwrap();
    }

    fn warm_ups(mac: &FakeMac) -> usize {
        mac.0.lock().unwrap().heard.iter().filter(|n| **n == WARM_UP).count()
    }

    fn loaded_event() -> (String, String, serde_json::Value) {
        ("apple-speech".into(), "loaded".into(), serde_json::json!({}))
    }

    // AC1
    #[test]
    fn one_speech_thread_does_every_load_and_run_of_the_dictation_slot() {
        let (s, mac, _tmp) = session();
        onboarded(&s);
        s.launch_load();
        drained(&s);
        dictate(&s, &mac, false);
        dictate(&s, &mac, false);
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        let mut threads = mac.0.lock().unwrap().threads.clone();
        assert_eq!(threads.len(), 5, "a load, a warm-up, two dictations and a chunk");
        threads.dedup();
        assert_eq!(threads.len(), 1);
        assert_ne!(threads[0], std::thread::current().id());
        assert_eq!(s.on_speech(|| std::thread::current().name().map(String::from)).unwrap().as_deref(), Some("speech"));
    }

    // AC2
    #[cfg(target_os = "macos")]
    #[test]
    fn the_speech_thread_runs_at_the_user_interactive_priority() {
        // libc doesn't bind it; a u32, since an enum from C may hold a value Rust doesn't know.
        unsafe extern "C" {
            fn qos_class_self() -> u32;
        }
        let (s, _mac, _tmp) = session();
        // SAFETY: reads the calling thread's QoS class; no arguments.
        let qos = s.on_speech(|| unsafe { qos_class_self() }).unwrap();
        assert_eq!(qos, libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE as u32);
    }

    // AC4
    #[test]
    fn two_dictations_in_a_row_paste_in_order_and_never_run_at_once() {
        let (s, mac, _tmp) = session();
        for secs in [1, 2] {
            mac.0.lock().unwrap().audio = Some(vec![0.1; secs * runtime::RATE as usize]);
            s.run(Do::Start { clean: false });
            s.run(Do::Stop);
        }
        mac.wait(|l| l.pasted.len() == 2);
        let l = mac.0.lock().unwrap();
        assert_eq!(untailed(&l), [24_000, 16_000, 32_000]);
        assert!(!l.overlapped);
    }

    // AC4 (trial 1, C1): in the order they were let go, however long the first one's mic takes to stop.
    #[test]
    fn dictations_paste_in_the_order_they_were_let_go() {
        let (s, mac, _tmp) = session();
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        for secs in [1, 2] {
            {
                let mut l = mac.0.lock().unwrap();
                l.audio = Some(vec![0.1; secs * runtime::RATE as usize]);
                l.finish_gate = (secs == 1).then(|| gate.clone());
            }
            s.run(Do::Start { clean: false });
            s.run(Do::Stop);
        }
        std::thread::sleep(Duration::from_millis(700)); // the second one's mic has stopped by now, its tail over
        drop(held);
        mac.wait(|l| l.pasted.len() == 2);
        assert_eq!(untailed(&mac.0.lock().unwrap()), [24_000, 16_000, 32_000]);
    }

    // AC6, AC13
    #[test]
    fn the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown() {
        let (s, mac, _tmp) = session();
        onboarded(&s);
        s.launch_load();
        drained(&s);
        let l = mac.0.lock().unwrap();
        assert_eq!((l.loaded.as_slice(), l.heard.as_slice()), (&["apple-speech".to_string()][..], &[24_000][..]));
        assert_eq!(l.events, [loaded_event()]);
        assert_eq!(l.checks, 1, "the speech check's own model loads with the warm-up, not on the first dictation");
        assert!(l.shown.is_empty() && l.pasted.is_empty(), "the warm-up's words go nowhere");
        drop(l);
        assert!(traces(&s).is_empty());
    }

    // AC7
    #[test]
    fn by_default_a_model_loaded_at_launch_stays_loaded() {
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_micros(10));
        onboarded(&s);
        s.launch_load();
        drained(&s);
        std::thread::sleep(Duration::from_millis(100)); // 3600 test seconds is 36 ms
        let l = mac.0.lock().unwrap();
        assert_eq!((l.loaded.len(), l.freed.len()), (1, 0));
    }

    // AC8
    #[test]
    fn the_launch_load_loads_nothing_before_onboarding_or_without_a_model_on_disk() {
        for done in [false, true] {
            let (s, mac, _tmp) = session();
            if done {
                onboarded(&s);
                mac.0.lock().unwrap().speech = System::default(); // Apple Speech's language not downloaded
            }
            s.launch_load();
            drained(&s);
            let l = mac.0.lock().unwrap();
            assert!(l.loaded.is_empty() && l.shown.is_empty() && l.events.is_empty(), "onboarded: {done}");
        }
    }

    // AC9
    #[test]
    fn a_failed_launch_load_shows_nothing_and_the_next_dictation_loads_again() {
        let broken = "Couldn't load Apple Speech: broken";
        for works in [true, false] {
            let (s, mac, _tmp) = session();
            onboarded(&s);
            mac.0.lock().unwrap().load_fails = Some(broken);
            s.launch_load();
            drained(&s);
            let failed = ("apple-speech".to_string(), "failed".to_string(), serde_json::json!({ "error": broken }));
            assert_eq!(mac.0.lock().unwrap().events, [failed]);
            assert!(mac.shown().is_empty());
            if works {
                mac.0.lock().unwrap().load_fails = None;
                assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
                assert_eq!(mac.0.lock().unwrap().loaded, ["apple-speech"]);
            } else {
                assert_eq!(dictate(&s, &mac, false), [Pill::Writing, error("Couldn’t add your words", broken)]);
            }
        }
    }

    /// Presses the shortcut, lets go once Listening shows, and waits for Writing.
    fn press_and_let_go(s: &Arc<Session>, mac: &FakeMac) {
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        mac.wait(|l| l.shown.contains(&Pill::Writing));
    }

    // AC10
    #[test]
    fn a_dictation_during_the_launch_load_waits_for_it_and_pastes_once() {
        let (s, mac, _tmp) = session();
        onboarded(&s);
        mac.0.lock().unwrap().hold_load = true;
        s.launch_load();
        mac.wait(|l| l.threads.len() == 1); // loading
        press_and_let_go(&s, &mac);
        std::thread::sleep(Duration::from_millis(20));
        assert!(mac.0.lock().unwrap().pasted.is_empty(), "not before the load ends");
        mac.0.lock().unwrap().hold_load = false;
        mac.wait(|l| l.pasted.len() == 1);
        mac.wait(|l| l.shown.len() == 3);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.shown, [listening(true), Pill::Writing, Pill::Added]);
        assert_eq!((l.loaded.len(), l.pasted.len()), (1, 1));
    }

    // AC11
    #[test]
    fn a_picked_or_downloaded_dictation_model_loads_and_warms_at_once() {
        let (s, mac, tmp) = session();
        onboarded(&s);
        s.launch_load();
        drained(&s);
        whisper(&tmp);
        models::select(&s.db.lock().unwrap(), "stt", "whisper-large-v3-turbo", 26, &mac.speech()).unwrap();
        s.preload(); // as `model_select` does
        drained(&s);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.loaded, ["apple-speech", "whisper-large-v3-turbo"]);
        assert_eq!((l.freed.as_slice(), l.heard.as_slice()), (&["apple-speech".to_string()][..], &[24_000, 24_000][..]));
        drop(l);
        s.downloaded("sortformer"); // a download of a model that isn't the dictation model
        drained(&s);
        let loads = mac.0.lock().unwrap().loaded.len();
        assert_eq!((loads, warm_ups(&mac)), (2, 2), "nothing new loaded");

        // Whisper picked before it's on disk: its download ending loads it.
        let (s, mac, tmp) = session();
        models::select(&s.db.lock().unwrap(), "stt", "whisper-large-v3-turbo", 26, &mac.speech()).unwrap();
        s.preload();
        drained(&s);
        assert!(mac.0.lock().unwrap().loaded.is_empty());
        whisper(&tmp);
        s.downloaded("whisper-large-v3-turbo");
        drained(&s);
        assert_eq!(mac.0.lock().unwrap().loaded, ["whisper-large-v3-turbo"]);
        assert_eq!(warm_ups(&mac), 1);
    }

    // AC11 (trial 1, C3, C5): with the dictation slot empty too, after a saved time ran out or a failed run.
    #[test]
    fn a_download_of_another_model_loads_nothing_into_an_empty_slot() {
        let (s, mac, _tmp) = session();
        unload_after(&s, 60);
        onboarded(&s);
        s.downloaded("sortformer"); // nothing loaded yet
        drained(&s);
        assert!(mac.0.lock().unwrap().loaded.is_empty());
        s.launch_load();
        drained(&s);
        *s.transcriber.lock().unwrap() = None; // freed
        s.downloaded("sortformer");
        drained(&s);
        let loads = mac.0.lock().unwrap().loaded.len();
        assert_eq!((loads, warm_ups(&mac)), (1, 1));
    }

    // Trial 1, C4: deleting the loaded dictation model frees it; the model that takes over loads when it's on disk.
    #[test]
    fn deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over() {
        for apple in [true, false] {
            let (s, mac, tmp) = session();
            onboarded(&s);
            whisper(&tmp);
            models::select(&s.db.lock().unwrap(), "stt", "whisper-large-v3-turbo", 26, &mac.speech()).unwrap();
            s.launch_load();
            drained(&s);
            if !apple {
                mac.0.lock().unwrap().speech = System::default(); // Apple Speech's language not downloaded
            }
            // As `model_delete` does.
            std::fs::remove_dir_all(tmp.path().join("models/whisper-large-v3-turbo")).unwrap();
            models::forget(&s.db.lock().unwrap(), "whisper-large-v3-turbo").unwrap();
            s.deleted("whisper-large-v3-turbo");
            drained(&s);
            drained(&s); // the preload it sent
            let slot = s.transcriber.lock().unwrap().as_ref().map(|(id, ..)| id.clone());
            let l = mac.0.lock().unwrap();
            assert_eq!(l.freed, ["whisper-large-v3-turbo"], "apple: {apple}");
            assert_eq!(slot.as_deref(), apple.then_some("apple-speech"));
        }
        // Under a saved time (not Never), a delete of a model that isn't loaded loads nothing, even with the
        // dictation model freed by that time (trial 2, C40). Never is in the matrix below.
        let (s, mac, _tmp) = session();
        unload_after(&s, 60);
        s.deleted("sortformer");
        drained(&s);
        drained(&s); // a preload it sent
        assert!(mac.0.lock().unwrap().loaded.is_empty());
    }

    // Trial 2, C21 and C40: a delete of Whisper in each state of the slot and the pick, under Never and a saved
    // time. After it, the slot holds the pick when the slot held Whisper, and under Never always; a saved time
    // leaves any other slot as it was. Only the pick ever loads.
    #[test]
    fn a_delete_leaves_the_pick_loaded_under_never_and_the_slot_as_it_was_under_a_time() {
        const WHISPER: &str = "whisper-large-v3-turbo";
        const APPLE: &str = "apple-speech";
        let mut failed = vec![];
        for held in [None, Some(WHISPER), Some(APPLE)] {
            for was_pick in [true, false] {
                for secs in [-1, 60] {
                    let (s, mac, tmp) = session();
                    let pick = |id: &str| {
                        let sys = mac.speech(); // not under the db lock: one lock at a time
                        models::select(&s.db.lock().unwrap(), "stt", id, 26, &sys).unwrap();
                    };
                    onboarded(&s);
                    whisper(&tmp);
                    if let Some(id) = held {
                        pick(id);
                        s.preload(); // under Never, the default, so it loads and stays
                        drained(&s);
                    }
                    pick(if was_pick { WHISPER } else { APPLE });
                    unload_after(&s, secs);
                    // One lock per statement: a second lock of the log in the same statement waits on itself, which
                    // is what hung the diagnosis's matrix (build.md Round 3).
                    let before = mac.0.lock().unwrap().loaded.len();
                    // As `model_delete` does.
                    std::fs::remove_dir_all(tmp.path().join("models").join(WHISPER)).unwrap();
                    models::forget(&s.db.lock().unwrap(), WHISPER).unwrap();
                    s.deleted(WHISPER);
                    drained(&s);
                    drained(&s); // the preload it sent
                    let slot = s.transcriber.lock().unwrap().as_ref().map(|(id, ..)| id.to_string());
                    let new_loads = mac.0.lock().unwrap().loaded[before..].to_vec();
                    let want = if secs == -1 || held == Some(WHISPER) { Some(APPLE) } else { held };
                    if slot.as_deref() != want || new_loads.iter().any(|id| id != APPLE) {
                        failed.push(format!("slot {held:?}, Whisper the pick {was_pick}, unload {secs}: want {want:?}, got {slot:?}, loaded {new_loads:?}"));
                    }
                }
            }
        }
        assert!(failed.is_empty(), "{} of 12 cells fail:\n{}", failed.len(), failed.join("\n"));
    }

    // Trial 2, C20: a recording whose `finish` never returns holds the speech thread only up to `MIC_WAIT`. A meeting
    // chunk and the next dictation, queued behind it in that order, then run, and the stuck one fails once its mic
    // lets go. About 10 s: the limit is the app's own.
    #[test]
    fn a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit() {
        let (s, mac, _tmp) = session();
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        mac.0.lock().unwrap().finish_gate = Some(gate.clone());
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        let t = Instant::now();
        let (tx, rx) = mpsc::channel();
        let sc = s.clone();
        std::thread::spawn(move || tx.send(crate::meeting::Stt::transcribe(&*sc, &[0.1; 16_000], None)));
        std::thread::sleep(Duration::from_millis(20)); // the chunk's job is queued first
        s.run(Do::Start { clean: false });
        s.run(Do::Stop);
        let deadline = MIC_WAIT + Duration::from_secs(5);
        assert!(rx.recv_timeout(deadline).expect("the chunk ran").is_ok());
        assert!(t.elapsed() >= MIC_WAIT - Duration::from_millis(100), "the chunk ran before the limit");
        while mac.0.lock().unwrap().pasted.is_empty() {
            assert!(t.elapsed() < deadline, "the next dictation never pasted");
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(held);
        // Waits for the error itself: a dictation stops being busy before its trace is saved and its result shows, so
        // `busy` going false doesn't mean the pill has it yet (job 483, build.md Round 2).
        let stopped = error("Couldn’t add your words", STOPPED);
        while !mac.shown().contains(&stopped) {
            assert!(t.elapsed() < deadline, "the stuck dictation never failed: {:?}", mac.shown());
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!s.busy(), "busy after the mic let go");
    }

    // AC6 (Q13): with "Right after each use" saved, nothing loads with no key press.
    #[test]
    fn with_unload_right_after_each_use_the_launch_a_pick_and_a_download_load_nothing() {
        let (s, mac, _tmp) = session();
        unload_after(&s, 0);
        onboarded(&s);
        s.launch_load();
        s.preload(); // a pick
        s.downloaded("apple-speech");
        drained(&s);
        let l = mac.0.lock().unwrap();
        assert!(l.loaded.is_empty() && l.heard.is_empty() && l.events.is_empty());
    }

    // Q14: a launch load, a preload or a warm-up never refuses the update or holds back the call offer.
    #[test]
    fn only_a_recording_or_a_dictation_let_go_is_busy() {
        let (s, mac, _tmp) = session();
        let done = crate::update::State::Downloaded { version: "0.0.2".into(), notes: "".into() };
        onboarded(&s);
        mac.0.lock().unwrap().hold_load = true;
        s.launch_load();
        mac.wait(|l| l.threads.len() == 1); // loading
        assert!(!s.busy());
        assert_eq!(crate::update::can_install(s.busy(), &done), Ok(()));
        s.run(Do::Start { clean: false });
        assert!(s.busy(), "recording");
        s.run(Do::Stop);
        assert!(s.busy(), "let go, waiting for the load");
        mac.0.lock().unwrap().hold_load = false;
        mac.wait(|l| l.pasted.len() == 1);
        let t = Instant::now();
        while s.busy() {
            assert!(t.elapsed() < Duration::from_secs(1), "still busy after the paste");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    // AC12
    #[test]
    fn each_load_is_followed_by_one_warm_up_before_any_other_run() {
        let (s, mac, _tmp) = session();
        dictate(&s, &mac, false);
        dictate(&s, &mac, false);
        assert_eq!(untailed(&mac.0.lock().unwrap()), [24_000, 16_000, 16_000]);
        let (s, mac, _tmp) = session();
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        assert_eq!(mac.0.lock().unwrap().heard, [24_000, 16_000], "a meeting chunk that loads the dictation slot");
    }

    /// Moves the dictation model's last run `secs` seconds into the past, in place of waiting (a test second is 1 s).
    fn age(s: &Session, secs: u64) {
        if let Some((.., last)) = s.transcriber.lock().unwrap().as_mut() {
            *last -= Duration::from_secs(secs);
        }
    }

    // AC15
    #[test]
    fn a_key_press_warms_the_model_again_after_a_minute_without_a_run() {
        let (s, mac, _tmp) = session();
        dictate(&s, &mac, false);
        age(&s, 61);
        dictate(&s, &mac, false);
        age(&s, 59);
        dictate(&s, &mac, false);
        assert_eq!(untailed(&mac.0.lock().unwrap()), [24_000, 16_000, 24_000, 16_000, 16_000]);
    }

    // AC16
    #[test]
    fn a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run() {
        let (s, mac, _tmp) = session();
        onboarded(&s);
        s.launch_load();
        drained(&s);
        age(&s, 59);
        dictate(&s, &mac, false); // 59 s after the warm-up
        age(&s, 59);
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap(); // 59 s after the dictation
        age(&s, 59);
        dictate(&s, &mac, false); // 59 s after the chunk, 118 s after the last dictation
        assert_eq!(warm_ups(&mac), 1);
    }

    // AC17
    #[test]
    fn letting_go_during_the_load_or_the_warm_up_waits_with_writing_and_pastes_once() {
        for warm in [false, true] {
            let (s, mac, _tmp) = session();
            let hold = |on: bool| {
                let mut l = mac.0.lock().unwrap();
                if warm { l.hold_warm = on } else { l.hold_load = on }
            };
            hold(true);
            s.run(Do::Start { clean: false });
            mac.wait(|l| if warm { l.heard == [24_000] } else { l.threads.len() == 1 });
            s.run(Do::Stop);
            mac.wait(|l| l.shown.contains(&Pill::Writing));
            std::thread::sleep(Duration::from_millis(20));
            assert!(mac.0.lock().unwrap().pasted.is_empty(), "warm: {warm}");
            hold(false);
            mac.wait(|l| l.shown.len() == 3);
            let l = mac.0.lock().unwrap();
            assert_eq!(l.shown, [listening(true), Pill::Writing, Pill::Added], "warm: {warm}");
            assert_eq!((l.pasted.len(), untailed(&l).as_slice()), (1, &[24_000, 16_000][..]), "warm: {warm}");
        }
    }

    // AC18
    #[test]
    fn a_failed_warm_up_shows_nothing_and_the_dictation_still_pastes() {
        let fails = |mac: &FakeMac| mac.0.lock().unwrap().warm_fails = Some("Metal failed.");
        // After a launch load.
        let (s, mac, _tmp) = session();
        onboarded(&s);
        fails(&mac);
        s.launch_load();
        drained(&s);
        assert!(mac.shown().is_empty());
        assert_eq!(mac.0.lock().unwrap().loaded, ["apple-speech", "apple-speech"], "made once more, not warmed again (Q5)");
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        // After a press-time load.
        let (s, mac, _tmp) = session();
        fails(&mac);
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        assert_eq!(untailed(&mac.0.lock().unwrap()), [24_000, 16_000]);
        // On a re-warm.
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(1));
        dictate(&s, &mac, false);
        std::thread::sleep(Duration::from_millis(80));
        fails(&mac);
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added]);
        assert_eq!(warm_ups(&mac), 2);
    }

    // AC19: Must never happen 1 and 2, row by row.
    #[test]
    fn every_failure_of_a_load_or_a_warm_up_ends_the_dictation_once() {
        let x = "broken";
        type Setup<'a> = &'a dyn Fn(&Arc<Session>, &FakeMac);
        let rows: [(&str, Setup, Option<&str>); 8] = [
            ("launch load fails", &|s, mac| {
                mac.0.lock().unwrap().load_fails = Some(x);
                s.launch_load();
                drained(s);
                mac.0.lock().unwrap().load_fails = None;
                press_and_let_go(s, mac);
            }, None),
            ("launch warm-up fails", &|s, mac| {
                mac.0.lock().unwrap().warm_fails = Some(x);
                s.launch_load();
                drained(s);
                press_and_let_go(s, mac);
            }, None),
            ("press-time load fails", &|s, mac| {
                mac.0.lock().unwrap().load_fails = Some(x);
                press_and_let_go(s, mac);
            }, Some(x)),
            ("press-time warm-up fails", &|s, mac| {
                mac.0.lock().unwrap().warm_fails = Some(x);
                press_and_let_go(s, mac);
            }, None),
            ("re-warm fails", &|s, mac| {
                s.launch_load();
                drained(s);
                std::thread::sleep(Duration::from_millis(350));
                mac.0.lock().unwrap().warm_fails = Some(x);
                press_and_let_go(s, mac);
            }, None),
            ("dictation starts during the launch load", &|s, mac| {
                mac.0.lock().unwrap().hold_load = true;
                s.launch_load();
                mac.wait(|l| l.threads.len() == 1);
                press_and_let_go(s, mac);
                mac.0.lock().unwrap().hold_load = false;
            }, None),
            ("release during a warm-up", &|s, mac| {
                mac.0.lock().unwrap().hold_warm = true;
                s.run(Do::Start { clean: false });
                mac.wait(|l| l.heard == [24_000]);
                s.run(Do::Stop);
                mac.wait(|l| l.shown.contains(&Pill::Writing));
                mac.0.lock().unwrap().hold_warm = false;
            }, None),
            ("speech-to-text of the dictation fails", &|s, mac| {
                mac.0.lock().unwrap().transcribe_fails = Some(x);
                press_and_let_go(s, mac);
            }, Some(x)),
        ];
        for (row, run, fails) in rows {
            let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(5));
            onboarded(&s);
            run(&s, &mac);
            mac.wait(|l| l.shown.last().is_some_and(|p| !matches!(p, Pill::Listening { .. } | Pill::Writing)));
            let ended = mac.shown().last().cloned().unwrap();
            let pasted = mac.0.lock().unwrap().pasted.len();
            match fails {
                None => assert_eq!((ended, pasted), (Pill::Added, 1), "{row}"),
                Some(e) => assert_eq!((ended, pasted), (error("Couldn’t add your words", e), 0), "{row}"),
            }
            assert_eq!(traces(&s).len(), 1, "{row}: the dictation's trace only, none for a warm-up");
        }
    }

    // AC24
    #[test]
    fn a_saved_time_frees_the_model_after_its_last_use_and_the_next_press_loads_and_warms_it() {
        for secs in [0, 60, 300, 900, 3600] {
            let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_micros(10));
            unload_after(&s, secs);
            onboarded(&s);
            s.launch_load();
            let at_launch = usize::from(secs > 0); // nothing loads at launch with a saved 0 (Q13)
            mac.wait(|l| l.freed.len() == at_launch);
            assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added], "{secs}");
            mac.wait(|l| l.freed.len() == at_launch + 1);
            let loads = mac.0.lock().unwrap().loaded.len();
            assert_eq!((loads, warm_ups(&mac)), (at_launch + 1, at_launch + 1), "{secs}");
        }
    }

    // AC24: never during a warm-up.
    #[test]
    fn the_model_is_never_freed_during_a_warm_up() {
        let (s, mac, _tmp) = session_timed(Duration::from_secs(300), Duration::from_millis(1));
        unload_after(&s, 60);
        mac.0.lock().unwrap().hold_warm = true;
        onboarded(&s);
        s.launch_load();
        mac.wait(|l| l.heard == [24_000]);
        s.schedule_unload(); // runs out mid warm-up
        std::thread::sleep(Duration::from_millis(100));
        mac.0.lock().unwrap().hold_warm = false;
        drained(&s);
        assert_eq!(freed(&mac), 0, "not right after the warm-up either");
        mac.wait(|l| l.freed.len() == 1); // the time counts from the warm-up
    }

    // AC32
    #[test]
    fn a_panic_in_the_model_ends_this_dictation_and_the_next_on_an_error() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().panics = true;
        let stopped = error("Couldn’t add your words", "Speech-to-text stopped. Restart Myna.");
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, stopped.clone()]);
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, stopped]);
        assert!(!s.busy(), "a dictation that ended on an error is over");
    }

    // Job 483: the tail after a stop. Times count from the stop: the test's own clock just before it stops the
    // dictation, or, for the menu dictation's time limit, the first time the session asks the recording anything.

    /// Milliseconds from `from` to `to`.
    fn after(from: Instant, to: Instant) -> u128 {
        to.saturating_duration_since(from).as_millis()
    }

    fn sleep_until(t: Instant) {
        std::thread::sleep(t.saturating_duration_since(Instant::now()));
    }

    /// 1 s of speech whose samples are each their own, starting at `first`: a clip must start with exactly these.
    fn spoken(first: f32) -> Vec<f32> {
        (0..runtime::RATE as usize).map(|i| first + (i % 100) as f32 * 1e-4).collect()
    }

    fn sounds_off(s: &Session) {
        let db = s.db.lock().unwrap();
        let v = voice::get(&db).unwrap();
        voice::set(&db, &voice::Voice { sounds: false, ..v }).unwrap();
    }

    /// Presses the shortcut and lets go, and returns the stop's instant.
    fn hold(s: &Arc<Session>) -> Instant {
        s.run(Do::Start { clean: false });
        let stop = Instant::now();
        s.run(Do::Stop);
        stop
    }

    /// Waits up to 2 s for recording `n` to finish, and returns when it did, in ms after `stop`.
    fn finished(mac: &FakeMac, n: usize, stop: Instant) -> u128 {
        mac.wait_for(|l| l.recs.get(n).is_some_and(|r| r.finished.is_some()), Duration::from_secs(2));
        after(stop, mac.rec(n).finished.unwrap())
    }

    /// The tail's length in recording `n`'s clip, in ms.
    fn tail_ms(mac: &FakeMac, n: usize) -> usize {
        mac.rec(n).tail.unwrap() / 16
    }

    /// The stops whose clip becomes text (AC4).
    #[derive(Debug, Clone, Copy)]
    enum Stop {
        Hold,
        Locked,
        Menu,
        Limit,
    }

    /// One dictation that ends with `how`, and the stop's instant.
    fn stop_by(how: Stop) -> (Arc<Session>, FakeMac, tempfile::TempDir, Instant) {
        let limit = if matches!(how, Stop::Limit) { Duration::from_millis(300) } else { Duration::from_secs(voice::TAP_LIMIT_SECS) };
        let (s, mac, tmp) = session_timed(limit, Duration::from_secs(1));
        let stop = match how {
            Stop::Hold => hold(&s),
            Stop::Locked => {
                s.run(Do::Start { clean: false });
                s.run(Do::Lock);
                let stop = Instant::now();
                s.run(Do::Stop);
                stop
            }
            Stop::Menu => {
                s.toggle(false);
                let stop = Instant::now();
                s.toggle(false);
                stop
            }
            Stop::Limit => {
                s.toggle(false);
                mac.wait_for(|l| l.recs.first().is_some_and(|r| r.stopped.is_some()), Duration::from_secs(2));
                mac.rec(0).stopped.unwrap()
            }
        };
        (s, mac, tmp, stop)
    }

    const STOPS: [Stop; 4] = [Stop::Hold, Stop::Locked, Stop::Menu, Stop::Limit];

    // Job 483, AC1
    #[test]
    fn a_stop_records_a_250_ms_tail_then_transcribes() {
        let (s, mac, _tmp) = session();
        let before = spoken(0.3);
        mac.0.lock().unwrap().audio = Some(before.clone());
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((250..=330).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        let clip = mac.0.lock().unwrap().clips[0].clone();
        assert!(clip.len() > before.len(), "the clip has no tail: {} samples", clip.len());
        assert_eq!(clip[..before.len()], before[..], "every sample before the stop");
        let tail = &clip[before.len()..];
        assert_eq!(Some(tail.len()), mac.rec(0).tail, "then the tail's samples");
        assert!(tail.len() >= 240 * 16 && tail.iter().all(|x| *x == 0.0), "{} samples of quiet", tail.len());
    }

    // Job 483, AC2
    #[test]
    fn the_tail_grows_while_speech_goes_on_and_ends_after_160_ms_of_quiet() {
        let (s, mac, _tmp) = session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.mic_lag, l.talk_after_stop) = (Duration::from_millis(20), Duration::from_millis(300));
        }
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((460..=560).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
    }

    // Job 483, AC3
    #[test]
    fn the_tail_never_grows_past_650_ms() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().talk_after_stop = Duration::from_millis(1500);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((650..=730).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
    }

    // Job 483, AC4
    #[test]
    fn every_stop_that_turns_the_clip_into_text_gets_the_tail() {
        for how in STOPS {
            let (_s, mac, _tmp, _) = stop_by(how);
            mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
            let ms = tail_ms(&mac, 0);
            assert!((248..=330).contains(&ms), "{how:?}: a tail of {ms} ms");
            let (r, clip) = (mac.rec(0), mac.0.lock().unwrap().clips[0].clone());
            assert_eq!(clip.len(), r.audio.len() + r.tail.unwrap(), "{how:?}: the tail reaches speech-to-text");
            assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."], "{how:?}");
        }
    }

    // Job 483, AC5
    #[test]
    fn the_stop_sound_plays_at_the_stop_before_the_tail_ends() {
        for how in STOPS {
            let (_s, mac, _tmp, stop) = stop_by(how);
            finished(&mac, 0, stop);
            mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
            let played = mac.all("sound Stop");
            assert_eq!(played.len(), 1, "{how:?}: the stop sound plays once");
            assert!(after(stop, played[0]) <= 50, "{how:?}: {} ms after the stop", after(stop, played[0]));
            assert!(played[0] < mac.rec(0).finished.unwrap(), "{how:?}: before the recording finishes");
        }
    }

    // Job 483, AC6
    #[test]
    fn the_pill_shows_writing_at_the_stop_before_the_tail_ends() {
        for how in STOPS {
            let (_s, mac, _tmp, stop) = stop_by(how);
            finished(&mac, 0, stop);
            mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
            let writing = mac.all("show Writing");
            assert_eq!(writing.len(), 1, "{how:?}: Writing shows once");
            assert!(after(stop, writing[0]) <= 50, "{how:?}: {} ms after the stop", after(stop, writing[0]));
            assert!(writing[0] < mac.rec(0).finished.unwrap(), "{how:?}: before the recording finishes");
        }
    }

    // Job 483, AC8 (Q35, Q40)
    #[test]
    fn speech_only_in_the_stop_sound_window_does_not_grow_the_tail() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().talk_after_stop = Duration::from_millis(200);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((250..=330).contains(&ms), "sounds on: the recording finished {ms} ms after the stop");

        let (s, mac, _tmp) = session();
        sounds_off(&s);
        mac.0.lock().unwrap().talk_after_stop = Duration::from_millis(200);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((360..=480).contains(&ms), "sounds off: the recording finished {ms} ms after the stop");
    }

    // Job 483, AC10
    #[test]
    fn esc_while_recording_cancels_at_once_with_no_tail() {
        for menu in [false, true] {
            let (s, mac, _tmp) = session();
            if menu { s.toggle(false) } else { s.run(Do::Start { clean: false }) }
            let esc = Instant::now();
            s.run(Do::Cancel);
            let ms = finished(&mac, 0, esc);
            assert!(ms <= 50, "menu {menu}: finished {ms} ms after Esc");
            mac.wait_for(|l| l.sounds.len() == 2, Duration::from_secs(2));
            let played = mac.all("sound Stop");
            assert_eq!(played.len(), 1, "menu {menu}");
            assert!(played[0] >= mac.rec(0).finished.unwrap(), "menu {menu}: the stop sound after the recording finishes");
            std::thread::sleep(Duration::from_millis(800));
            assert!(mac.0.lock().unwrap().pasted.is_empty(), "menu {menu}");
            assert!(traces(&s).is_empty(), "menu {menu}");
        }
    }

    // Job 483, AC11
    #[test]
    fn a_quick_tap_has_no_tail_and_gives_nothing() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().audio = Some(vec![0.1; runtime::RATE as usize / 4 - 1]);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!(ms <= 50, "finished {ms} ms after the stop");
        mac.wait_for(|l| l.shown.last() == Some(&Pill::Idle), Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(800));
        assert!(!mac.shown().contains(&Pill::Writing), "{:?}", mac.shown());
        assert_eq!(mac.shown().last(), Some(&Pill::Idle));
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        assert!(traces(&s).is_empty());
    }

    // Job 483, AC12
    #[test]
    fn a_quarter_second_before_the_stop_is_not_a_tap() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().audio = Some(vec![0.1; runtime::RATE as usize / 4]);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((250..=330).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        let clip = mac.0.lock().unwrap().clips[0].len();
        assert_eq!(clip, runtime::RATE as usize / 4 + mac.rec(0).tail.unwrap(), "the clip and its tail reach speech-to-text");
    }

    // Job 483, AC13
    #[test]
    fn a_drop_or_a_discard_finishes_at_once_with_no_tail() {
        for d in [Do::Drop, Do::Discard] {
            let (s, mac, _tmp) = session();
            s.run(Do::Start { clean: false });
            let at = Instant::now();
            s.run(d);
            let ms = finished(&mac, 0, at);
            assert!(ms <= 50, "{d:?}: finished {ms} ms after it");
            std::thread::sleep(Duration::from_millis(800));
            assert_eq!(mac.0.lock().unwrap().sounds, [Sound::Start], "{d:?}: no stop sound");
            assert!(mac.0.lock().unwrap().pasted.is_empty(), "{d:?}");
        }
    }

    // Job 483, AC31 (Q17)
    #[test]
    fn a_mic_that_never_opened_says_couldnt_add_your_words_with_no_tail() {
        let (s, mac, _tmp) = session();
        let e = "Couldn't open the microphone: no device";
        mac.0.lock().unwrap().mic_never_opened = Some(e);
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!(ms <= 50, "finished {ms} ms after the stop");
        mac.wait_for(|l| matches!(l.shown.last(), Some(Pill::Error { .. })), Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(800));
        assert_eq!(mac.shown()[1..], [error("Couldn’t add your words", e)], "no Writing");
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        assert!(traces(&s).is_empty());
    }

    /// Two dictations whose clips say "First one." (1 s of 0.3 before the stop) and "Second one." (0.5).
    fn two_clips(mac: &FakeMac, first: Vec<f32>) {
        let mut l = mac.0.lock().unwrap();
        l.audios = [first, vec![0.5; runtime::RATE as usize]].into();
        l.clip_words = vec![(0.3, "First one."), (0.5, "Second one.")];
    }

    // Job 483, AC14 (Q29)
    #[test]
    fn a_press_during_the_tail_ends_it_and_each_clip_pastes_its_own_words() {
        for (press_at, menu) in [(100, false), (400, false), (100, true), (400, true)] {
            let case = format!("press {press_at} ms after the stop, menu {menu}");
            let (s, mac, _tmp) = session();
            two_clips(&mac, vec![0.3; runtime::RATE as usize]);
            mac.0.lock().unwrap().talk_after_stop = Duration::from_secs(1); // the tail grows until 650 ms
            let start = |s: &Arc<Session>| if menu { s.toggle(false) } else { s.run(Do::Start { clean: false }) };
            let stop = |s: &Arc<Session>| if menu { s.toggle(false) } else { s.run(Do::Stop) };
            start(&s);
            let stopped = Instant::now();
            stop(&s);
            sleep_until(stopped + Duration::from_millis(press_at));
            let press = Instant::now();
            start(&s);
            let back = Instant::now();
            let cut = mac.when("cut 0", press).unwrap_or_else(|| panic!("{case}: no tail cut in the press's start"));
            assert!(cut <= back, "{case}: the cut came after the press's start");
            let (c, sound, open) = (mac.place_of("cut 0", stopped), mac.place_of("sound Start", press), mac.place_of("record 1", press));
            assert!(c < sound && sound < open, "{case}: cut {c:?}, start sound {sound:?}, new recording {open:?}");
            std::thread::sleep(Duration::from_millis(300));
            stop(&s);
            mac.wait_for(|l| l.pasted.len() == 2, Duration::from_secs(3));
            std::thread::sleep(Duration::from_millis(200));
            assert_eq!(mac.0.lock().unwrap().pasted, ["First one.", "Second one."], "{case}");
            let tail = mac.rec(0).tail.unwrap() as u128;
            assert!(tail <= after(stopped, back) * 16 + 16, "{case}: the old clip has {tail} tail samples, past the cut");
        }
    }

    // Job 483, AC15
    #[test]
    fn a_press_during_the_tail_starts_the_next_dictation_at_once() {
        let (s, mac, _tmp) = session();
        let stop = hold(&s);
        sleep_until(stop + Duration::from_millis(100));
        assert!(mac.rec(0).finished.is_none(), "given: the first dictation is in its tail");
        let press = Instant::now();
        s.run(Do::Start { clean: false });
        let open = mac.when("record 1", press).expect("the new recording opened");
        assert!(after(press, open) <= 50, "opened {} ms after the press", after(press, open));
        assert_eq!(mac.shown().last(), Some(&listening(true)));
        assert!(s.recording());
        s.run(Do::Stop);
        mac.wait_for(|l| l.pasted.len() == 2, Duration::from_secs(3));
    }

    // Job 483, AC17 (Q5)
    #[test]
    fn esc_during_the_tail_does_not_cancel_the_dictation() {
        let (s, mac, _tmp) = session();
        let stop = hold(&s);
        assert!(!s.recording(), "Esc goes on to the app during the tail");
        sleep_until(stop + Duration::from_millis(100));
        assert!(mac.rec(0).finished.is_none(), "given: the dictation is in its tail");
        s.run(Do::Cancel);
        let ms = finished(&mac, 0, stop);
        assert!(ms >= 250, "the full tail: finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    // Job 483, AC18
    #[test]
    fn a_dictation_in_its_tail_is_busy() {
        let (s, mac, _tmp) = session();
        let stop = hold(&s);
        sleep_until(stop + Duration::from_millis(100));
        let busy = s.busy();
        assert!(mac.rec(0).finished.is_none(), "given: the dictation is in its tail");
        assert!(busy);
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
    }

    /// The saved trace's `audio_ms` and `paste_ms`.
    fn timings(s: &Session) -> (i64, f64) {
        s.db.lock().unwrap().query_row("SELECT audio_ms, paste_ms FROM trace", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    }

    // Job 483, AC19
    #[test]
    fn the_traces_audio_ms_includes_the_tail() {
        let (s, mac, _tmp) = session();
        hold(&s);
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        mac.wait_for(|l| l.shown.last() == Some(&Pill::Added), Duration::from_secs(2));
        let (audio_ms, _) = timings(&s);
        assert!((1250..=1330).contains(&audio_ms), "audio_ms {audio_ms}");
    }

    // Job 483, AC20 (Q6)
    #[test]
    fn the_traces_paste_ms_counts_from_the_stop() {
        let (s, mac, _tmp) = session();
        hold(&s);
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        mac.wait_for(|l| l.shown.last() == Some(&Pill::Added), Duration::from_secs(2));
        let (_, paste_ms) = timings(&s);
        assert!(paste_ms >= 250.0, "paste_ms {paste_ms}");
    }

    // Job 483, AC21
    #[test]
    fn a_mic_that_goes_quiet_in_the_tail_still_ends_it_on_time() {
        let (s, mac, _tmp) = session();
        let before = spoken(0.3);
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.quiet_mic) = (Some(before.clone()), true);
        }
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!(ms >= 250, "given: a tail, in which the mic is quiet; finished {ms} ms after the stop");
        assert!(ms <= 730, "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        assert_eq!(mac.0.lock().unwrap().clips[0][..before.len()], before[..]);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    // Job 483, AC22 (Q9, Q37)
    #[test]
    fn a_failed_speech_check_in_the_tail_keeps_650_ms() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().check_fails = true;
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((650..=730).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(2));
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    // Job 483, AC23 (Q9, Q37)
    #[test]
    fn a_slow_speech_check_never_holds_the_tail_past_650_ms() {
        let (s, mac, _tmp) = session();
        mac.0.lock().unwrap().check_slow = true;
        let stop = hold(&s);
        let ms = finished(&mac, 0, stop);
        assert!((650..=730).contains(&ms), "the recording finished {ms} ms after the stop");
        mac.wait_for(|l| l.pasted.len() == 1, Duration::from_secs(3));
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there."]);
    }

    /// The failure states of *Must never happen* 1 (AC24).
    #[derive(Debug, Clone, Copy)]
    enum Fault {
        QuietMic,
        CheckFails,
        CheckSlow,
        Press,
        MenuStart,
        Cancel,
    }

    // Job 483, AC24 (Q15): the fault matrix of *Must never happen* 1, one failure state at a time.
    #[test]
    fn every_failure_in_the_tail_keeps_the_audio_before_the_stop() {
        use Fault::*;
        for fault in [QuietMic, CheckFails, CheckSlow, Press, MenuStart, Cancel] {
            let (s, mac, _tmp) = session();
            let before = spoken(0.3);
            two_clips(&mac, before.clone());
            {
                let mut l = mac.0.lock().unwrap();
                match fault {
                    QuietMic => l.quiet_mic = true,
                    CheckFails => l.check_fails = true,
                    CheckSlow => l.check_slow = true,
                    _ => {}
                }
            }
            let stop = hold(&s);
            if matches!(fault, Press | MenuStart | Cancel) {
                sleep_until(stop + Duration::from_millis(100));
                assert!(mac.rec(0).finished.is_none(), "{fault:?}: given: the dictation is in its tail");
            }
            match fault {
                Press => s.run(Do::Start { clean: false }),
                MenuStart => s.toggle(false),
                Cancel => s.run(Do::Cancel),
                _ => {}
            }
            if matches!(fault, Press | MenuStart) {
                std::thread::sleep(Duration::from_millis(300));
                if matches!(fault, Press) { s.run(Do::Stop) } else { s.toggle(false) }
                mac.wait_for(|l| l.pasted.len() == 2, Duration::from_secs(4));
            }
            mac.wait_for(|l| l.pasted.iter().any(|p| p == "First one."), Duration::from_secs(3));
            let ms = finished(&mac, 0, stop);
            if matches!(fault, QuietMic | CheckFails | CheckSlow) {
                assert!(ms >= 250, "{fault:?}: given: the failure comes in a tail; finished {ms} ms after the stop");
            }
            std::thread::sleep(Duration::from_millis(300));
            let l = mac.0.lock().unwrap();
            let clip = l.clips.iter().find(|c| c.first() == Some(&0.3)).expect("the clip reached speech-to-text");
            assert!(clip.len() >= before.len() && clip[..before.len()] == before[..], "{fault:?}: every sample before the stop");
            assert_eq!(l.pasted.iter().filter(|p| *p == "First one.").count(), 1, "{fault:?}: pasted once");
            let pasted = l.at.iter().position(|(w, _)| w == "paste First one.").unwrap();
            assert!(l.at[pasted..].iter().any(|(w, _)| w == "show Added"), "{fault:?}: Added after its paste");
            assert!(!l.shown.iter().any(|p| matches!(p, Pill::Ask { .. })), "{fault:?}: Ask how it went is off");
        }
    }

    // Job 483, AC25 (Q12)
    #[test]
    fn a_mic_that_fails_after_the_tail_says_couldnt_add_your_words() {
        let (s, mac, _tmp) = session();
        let e = "The microphone stopped unexpectedly.";
        mac.0.lock().unwrap().mic_fails = Some(e);
        let stop = hold(&s);
        mac.wait_for(|l| matches!(l.shown.last(), Some(Pill::Error { .. })), Duration::from_secs(2));
        let writing = mac.all("show Writing");
        assert_eq!(writing.len(), 1, "Writing shows once: {:?}", mac.shown());
        assert!(after(stop, writing[0]) <= 50, "Writing {} ms after the stop", after(stop, writing[0]));
        assert_eq!(mac.shown()[1..], [Pill::Writing, error("Couldn’t add your words", e)]);
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        mac.0.lock().unwrap().mic_fails = None;
        assert_eq!(dictate(&s, &mac, false), [Pill::Writing, Pill::Added], "the next press starts a new dictation");
    }
}
