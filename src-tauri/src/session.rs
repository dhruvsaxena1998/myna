//! The Dictation session: one dictation from shortcut to paste, and the speech model kept between dictations.
//! It reaches the Mac only through `World`, so tests drive it with a fake.

use crate::ai;
use crate::models::{self, System};
use crate::permissions::Mic;
use crate::runtime::{self, Transcriber};
use crate::trace::{self, Step, Trace};
use crate::{chunks, cleanup, dictation, pill, rules, storage, voice};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use crate::shortcuts::Do;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};
use tauri::AppHandle;

/// The hint when nothing was heard from a shortcut.
const HOLD: &str = "Hold the keys while you talk";

/// What the pill shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Pill {
    /// `hold`: let go of `key` to paste; otherwise press it again, before `limit` seconds run out. `id`: the dictation's,
    /// its trace's `started` (#518).
    Listening { hold: bool, key: String, limit: u64, id: i64 },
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
    /// The new 16 kHz mono audio since the last call. Err once the mic's thread has ended with an error (#518).
    fn new_audio(&self) -> Result<Vec<f32>, String>;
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
    /// Dictation `id`'s last three chunk texts, oldest first, and whether speech still waits for its text (#518).
    fn lines(&self, id: i64, lines: &[String], more: bool);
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
    /// The chunks path's token and pinned model; None on today's path (#518).
    chunks: Option<Arc<Live>>,
}

/// One chunks-path dictation: its token, its pinned model and its chunks (#518). Locks: `cut` before `runs`, and
/// neither under `recording`, `transcriber` or `db` (design, *Locks*).
struct Live {
    /// The dictation's id: its trace's `started`.
    id: i64,
    /// The voice typing model at the press: every chunk, the fallback and the trace use it.
    model: String,
    /// The words to remember, loaded at the press.
    prompt: String,
    /// No more chunk work: set on a failure, a fallback or the end. It stops work; it never decides the path.
    off: AtomicBool,
    /// The dictation is over: set once, which unpins its model.
    ended: AtomicBool,
    /// The reader's state.
    cut: Mutex<CutState>,
    /// The chunks and what became of them.
    runs: Mutex<Runs>,
    /// The reader's thread, so the release can wait for one that crashed.
    reader: Mutex<Option<std::thread::JoinHandle<()>>>,
}

/// What the reader has read and cut (#518).
#[derive(Default)]
struct CutState {
    cutter: chunks::Cutter,
    /// The audio from `base` to `read_to`: the current chunk's, and at least `OVERLAP` before the next read.
    audio: Vec<f32>,
    base: usize,
    /// The audio read so far, and the start of the current chunk, as positions in the recording.
    read_to: usize,
    start: usize,
    /// The speech check failed on a read (AC33).
    check_failed: bool,
    /// The release has taken over: the reader reads no more.
    closed: bool,
}

/// One dictation chunk: its audio until a job takes it, then its text and its model time, or the error.
enum Chunk {
    Queued(Vec<f32>),
    Taken,
    Done(Result<(String, f64), String>),
}

/// The chunks of a dictation and what decides its path at the release (#518, design *One source*).
#[derive(Default)]
struct Runs {
    chunks: Vec<Chunk>,
    /// A chunk failed, or one with speech in it came back empty (Q9).
    failed: bool,
    empty: bool,
    /// The reader crashed with this message (Q35).
    crashed: Option<String>,
    /// The end of the tail, and the wait start: when the pinned model was ready after it (Q18).
    tail_end: Option<Instant>,
    wait_start: Option<Instant>,
    /// A chunk is running, and the pinned model is in the dictation slot.
    running: bool,
    loaded: bool,
}

/// How a chunks-path dictation becomes text, as the dictation thread first sees it at the release.
enum Plan {
    /// The chunks' texts, then the last chunk's, when it holds speech (Q32).
    Chunks(Option<(usize, usize)>),
    /// Today's path on the whole clip, and why (Q2).
    Whole(&'static str),
}

/// What the release job gives back: the texts to join, and for the chunks path its trace settings.
struct Heard {
    texts: Vec<String>,
    path: Option<&'static str>,
    reason: Option<&'static str>,
    model_ms: f64,
}

/// The release job's work, sent once the audio is in: when the wait for the model ended, and what it heard.
type Release = Box<dyn FnOnce() -> (Instant, Result<Heard, String>) + Send>;

/// Models pinned by chunks-path dictations, and whether a load of the pick waits for them to end (#518).
#[derive(Default)]
struct Pins {
    models: Vec<String>,
    pending: bool,
}

impl Live {
    /// Ends the token: no chunk job does anything from now on, and the model is unpinned once.
    fn end(&self, s: &Arc<Session>) {
        self.off.store(true, Ordering::SeqCst);
        if !self.ended.swap(true, Ordering::SeqCst) {
            s.unpin(&self.model);
        }
    }

    /// The pinned model is ready in the dictation slot: once the tail has ended, the wait ends here (Q18).
    fn loaded(&self, running: bool) {
        let mut r = self.runs.lock().unwrap();
        r.loaded = true;
        r.running = running;
        if r.tail_end.is_some() && r.wait_start.is_none() {
            r.wait_start = Some(Instant::now());
        }
    }

    /// The tail ended at `at`: with the model loaded or a chunk running then, the wait starts there (Q18).
    fn tail_ended(&self, at: Instant) {
        let mut r = self.runs.lock().unwrap();
        r.tail_end = Some(at);
        if r.running || r.loaded {
            r.wait_start = Some(at);
        }
    }

    /// Chunk `i`'s result. A failure, or no text from a chunk with speech in it, stops the chunk work after it is
    /// written, so a reader of `off` finds the reason already there (Q9, Q11).
    fn done(&self, i: usize, result: Result<(String, f64), String>) {
        let mut r = self.runs.lock().unwrap();
        r.running = false;
        match &result {
            Err(_) => (r.failed, r.loaded) = (true, false), // a failed run frees the slot
            Ok((text, _)) if text.trim().is_empty() => r.empty = true,
            Ok(_) => {}
        }
        let stop = r.failed || r.empty;
        r.chunks[i] = Chunk::Done(result);
        drop(r);
        if stop {
            self.off.store(true, Ordering::SeqCst);
        }
    }

    /// The lines for the pill: the last three non-empty chunk texts, oldest first, and whether speech still waits
    /// for its text (`speech_after_cut`: the cutter has speech after the last cut).
    fn lines(&self, speech_after_cut: bool) -> (Vec<String>, bool) {
        let r = self.runs.lock().unwrap();
        let texts: Vec<String> = r.chunks.iter()
            .filter_map(|c| match c {
                Chunk::Done(Ok((t, _))) if !t.trim().is_empty() => Some(t.trim().to_string()),
                _ => None,
            })
            .collect();
        let more = speech_after_cut || r.chunks.iter().any(|c| !matches!(c, Chunk::Done(_)));
        (texts[texts.len().saturating_sub(3)..].to_vec(), more)
    }
}

/// Ends a chunks-path dictation's token when the dictation thread ends, however it ends.
struct Ends(Arc<Live>, Arc<Session>);

impl Drop for Ends {
    fn drop(&mut self) {
        self.0.end(&self.1);
    }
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
    /// The models chunks-path dictations pinned, which nothing loads over or frees until they end (#518).
    pins: Mutex<Pins>,
    /// The last dictation's id, so the next one's is always larger (Q28).
    last_id: AtomicI64,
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
        Arc::new_cyclic(|me| Session { world, db, keys, models_dir, macos, recording, live, tail, transcriber, meeting_transcriber, writing, unload_gen, tap_limit, second, speech, me: me.clone(), pins: Mutex::default(), last_id: AtomicI64::new(0) })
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
    /// While a chunks-path dictation pins its model, it waits, and runs once the last such dictation ends (#518).
    pub fn preload(self: &Arc<Self>) {
        if self.wait_for_pins() {
            return;
        }
        let s = self.clone();
        self.on_speech_later(move || {
            if s.wait_for_pins() {
                return; // queued before a press that pinned its model: it runs when that dictation ends (Q19)
            }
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
        if self.wait_for_pins() {
            return; // the pinned model runs on until its dictation ends, then the pick loads (#518)
        }
        let (s, id) = (self.clone(), id.to_string());
        self.on_speech_later(move || {
            let held = s.transcriber.lock().unwrap().as_ref().is_some_and(|(loaded, ..)| *loaded == id);
            if held || models::unload_after(&s.db.lock().unwrap()) == Ok(-1) {
                s.preload(); // queued next: a job never waits on another
            }
        });
    }

    /// True while a chunks-path dictation pins its model: the load of the pick then waits for it to end (#518).
    fn wait_for_pins(&self) -> bool {
        let mut p = self.pins.lock().unwrap();
        if p.models.is_empty() {
            return false;
        }
        p.pending = true;
        true
    }

    /// A chunks-path dictation ended: unpins its model, and loads the pick that waited for the last pin (#518).
    fn unpin(self: &Arc<Self>, id: &str) {
        let mut p = self.pins.lock().unwrap();
        if let Some(i) = p.models.iter().position(|m| m == id) {
            p.models.remove(i);
        }
        let go = p.models.is_empty() && p.pending;
        if go {
            p.pending = false;
        }
        drop(p);
        if go {
            self.preload();
        }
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
        if let Some(live) = &a.chunks {
            live.end(self); // its queued chunks do nothing, and its running one's text goes nowhere (AC36, AC37)
        }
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
            // Nor while a chunks-path dictation pins its model (#518).
            if s.unload_gen.load(Ordering::SeqCst) == mine && s.recording.lock().unwrap().is_none() && s.pins.lock().unwrap().models.is_empty() {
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
        let missing = missing.or_else(|| (!self.world.ax()).then(|| ("Needs Accessibility", pill::ALLOW.to_string())));
        let stt = if missing.is_some() { Err(String::new()) } else { self.active_stt() };
        let missing = missing.or_else(|| stt.as_ref().err().map(|e| ("No speech model", e.clone())));
        if let Some((title, hint)) = missing {
            return self.world.show(Pill::Error { title: title.into(), hint });
        }
        let Ok(stt) = stt else { return };
        let token = Arc::new(());
        let (app, bundle) = self.world.front();
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        // The dictation's id: one more than the last at least, so two never share one (Q28). Under `recording`.
        let started = now.max(self.last_id.load(Ordering::SeqCst) + 1);
        self.last_id.store(started, Ordering::SeqCst);
        // The path is decided here, from the switch and the model at the press (A8).
        let chunks = if v.live { self.live_for(&stt, started) } else { None };
        let trace = Trace { started, mode: if hold { "hold" } else { "tap" }, app, bundle, ..Default::default() };
        // A dictation in its tail ends here, before the start sound, so neither the sound nor the new words reach it.
        let old = self.tail.lock().unwrap().take();
        if let Some((_, cut)) = old {
            cut();
        }
        if v.sounds {
            self.world.sound(Sound::Start); // before the mic opens, so the words don't start with it
        }
        if let Some(live) = &chunks {
            self.pins.lock().unwrap().models.push(live.model.clone()); // before any job, and before an end can unpin it
        }
        *rec = Some(Active { rec: self.world.record(), token: token.clone(), trace, clean, sounds: v.sounds, chunks: chunks.clone() });
        self.live.store(true, Ordering::SeqCst);
        drop(rec);
        self.unload_gen.fetch_add(1, Ordering::SeqCst); // a pending unload must not fire mid-dictation
        self.world.show(Pill::Listening { hold, key: v.key, limit: self.tap_limit.as_secs(), id: started });
        let s = self.clone();
        // Load the model, or warm it again, while the user talks; a failure shows when they let go.
        match chunks.clone() {
            Some(live) => self.on_speech_later(move || {
                if s.ready(&mut s.transcriber.lock().unwrap(), &live.model, true).is_ok() {
                    live.loaded(false);
                }
            }),
            None => self.on_speech_later(move || drop(s.active_stt().and_then(|id| s.ready(&mut s.transcriber.lock().unwrap(), &id, true)))),
        }
        if let Some(live) = chunks {
            let (s, l, t) = (self.clone(), live.clone(), token.clone());
            let reader = std::thread::Builder::new().name("dictation reader".into()).spawn(move || s.reader(&l, &t));
            match reader {
                Ok(h) => *live.reader.lock().unwrap() = Some(h),
                // No reader: nothing is cut, and the release transcribes the clip as its last chunk.
                Err(e) => eprintln!("speech-to-text: couldn't start the dictation's reader: {e}"),
            }
        }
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
        let Some(Active { rec, token, trace: t, clean, sounds, chunks }) = slot.take() else { return };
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
        let (give, inputs) = mpsc::channel::<Release>();
        let heard = self.on_speech_queued(move || {
            // Gone: a tap, or a failure before speech-to-text. Timed out: the mic never stopped (C20).
            let work = inputs.recv_timeout(MIC_WAIT).ok()?;
            Some(work())
        });
        let s = self.clone();
        std::thread::spawn(move || {
            // The token ends when this thread does, after the paste, so the pick loads only after it (#518).
            let _ends = chunks.clone().map(|live| Ends(live, s.clone()));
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
                let tail_end = Instant::now();
                if let Some(live) = &chunks {
                    live.tail_ended(tail_end);
                }
                let audio = rec.finish()?;
                let audio_ms = audio.len() as i64 * 1000 / runtime::RATE as i64;
                let t = trace.insert(Trace { audio_ms, outcome: "failed", ..t });
                let nothing = |t: &mut Trace| {
                    t.outcome = "nothing_heard";
                    let hint = if t.mode == "tap" { "Talk, then stop it from the menu bar" } else { HOLD };
                    Ok(Pill::Error { title: "Didn’t hear anything".into(), hint: hint.into() })
                };
                // The work the release job runs, and where its wait counts from: the end of the tail on the chunks
                // path (Q3), the moment the audio is sent on today's.
                let (from, work): (Instant, Release) = match &chunks {
                    Some(live) => {
                        // The pinned model, never the pick now: a pick deleted meanwhile doesn't fail it (Q19).
                        t.model = Some(live.model.clone());
                        let Some(plan) = s.plan(live, &audio)? else { return nothing(t) };
                        let (sp, live) = (s.clone(), live.clone());
                        (tail_end, Box::new(move || sp.release(&live, &audio, plan)))
                    }
                    None => {
                        let id = s.active_stt()?;
                        t.model = Some(id.clone());
                        // A model hears a word in a short clip of room noise or the start sound ("Yeah."); a failed
                        // check transcribes anyway.
                        if s.world.speech_check()(&audio).is_ok_and(|r| r.is_empty()) {
                            return nothing(t);
                        }
                        let prompt = rules::prompt(&rules::load(&s.db.lock().unwrap())?);
                        let sp = s.clone();
                        (Instant::now(), Box::new(move || {
                            let mut slot = sp.transcriber.lock().unwrap();
                            let loaded = sp.ready(&mut slot, &id, false);
                            let ready = Instant::now();
                            let text = loaded.and_then(|()| run(&mut slot, |m| { m.bias(&prompt); dictation::text(m, &audio) }));
                            (ready, text.map(|text| Heard { texts: vec![text], path: None, reason: None, model_ms: 0.0 }))
                        }))
                    }
                };
                let voice = voice::get(&s.db.lock().unwrap())?;
                let words = rules::load(&s.db.lock().unwrap())?;
                let _ = give.send(work); // fails only when the speech thread is gone, which `heard` says
                let (ready, heard) = heard.recv().ok().flatten().ok_or(STOPPED)?;
                t.load_ms = Some(ms(ready.saturating_duration_since(from)));
                let heard = heard?;
                let settings = heard.path.map(|path| serde_json::json!({ "path": path, "reason": heard.reason, "model_ms": heard.model_ms }).to_string());
                let heard = if heard.path.is_some() { joined(&heard.texts) } else { heard.texts.concat() };
                t.steps.push(Step { kind: "speech-to-text", text: heard.clone(), ms: ms(ready.elapsed()), settings, edits: None });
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
        // While a chunks-path dictation pins another model, the dictation slot is its own (A12).
        let pinned = { let p = self.pins.lock().unwrap(); !p.models.is_empty() && !p.models.contains(&id) };
        if !pinned && self.active_stt().is_ok_and(|v| v == id) {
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

/// The chunks path: the reader, the chunk jobs and the release (#518, design steps 5 to 8).
impl Session {
    /// A chunks-path dictation's token when the switch is on and `pinned` can take it, else None: today's path.
    /// A read error takes today's path too.
    fn live_for(&self, pinned: &str, id: i64) -> Option<Arc<Live>> {
        let db = self.db.lock().unwrap();
        if !runtime::live(&models::get(&db, pinned).ok()?) {
            return None;
        }
        let prompt = rules::prompt(&rules::load(&db).ok()?);
        let (off, ended, cut, runs, reader) = Default::default();
        Some(Arc::new(Live { id, model: pinned.into(), prompt, off, ended, cut, runs, reader }))
    }

    /// The reader's thread. A crash in it, in the speech check or the cut, is kept for the release, which fails the
    /// dictation with it (Q35). Only tests and dev builds get there: the shipped app closes on any crash (A19).
    fn reader(self: &Arc<Self>, live: &Arc<Live>, token: &Arc<()>) {
        let check = self.world.speech_check();
        let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.read_loop(live, token, &check)));
        if let Err(e) = crash {
            let message = e.downcast_ref::<&str>().map(|m| m.to_string()).or_else(|| e.downcast_ref::<String>().cloned());
            live.runs.lock().unwrap_or_else(PoisonError::into_inner).crashed = Some(message.unwrap_or_else(|| "The dictation's reader crashed.".into()));
            live.off.store(true, Ordering::SeqCst);
        }
    }

    /// Every half second while this dictation records: its new audio, the speech check, the cut, and the lines for
    /// the pill. Ends once the recording slot no longer holds `token`, or the release closed the cut.
    fn read_loop(self: &Arc<Self>, live: &Arc<Live>, token: &Arc<()>, check: &runtime::SpeechCheck) {
        let mine = |slot: &Option<Active>| slot.as_ref().is_some_and(|a| Arc::ptr_eq(&a.token, token));
        let mut sent = (vec![], false);
        loop {
            let new = {
                let slot = self.recording.lock().unwrap();
                let Some(a) = slot.as_ref().filter(|_| mine(&slot)) else { return };
                a.rec.new_audio()
            };
            let mut cut = live.cut.lock().unwrap();
            if cut.closed {
                return;
            }
            let Ok(new) = new else {
                // The mic failed: the dictation fails at the release with `finish`'s error (AC39).
                live.off.store(true, Ordering::SeqCst);
                return;
            };
            let waiting = if new.is_empty() { cut.cutter.speech_after_cut() } else { self.read(live, &mut cut, new, check) };
            drop(cut);
            // After a failure no lines go out (Q31); none after the stop either, since the slot is checked under
            // its lock, as the level loop does.
            if !live.off.load(Ordering::SeqCst) {
                let lines = live.lines(waiting);
                if lines != sent {
                    let slot = self.recording.lock().unwrap();
                    if mine(&slot) && !live.off.load(Ordering::SeqCst) {
                        self.world.lines(live.id, &lines.0, lines.1);
                        sent = lines;
                    }
                }
            }
            std::thread::sleep(self.second / 2);
        }
    }

    /// One read's `new` audio: the speech check on it with the `OVERLAP` before it, and each chunk it ends queued on
    /// the speech thread. After a failure it cuts nothing (Q31). Returns whether speech waits after the last cut.
    fn read(self: &Arc<Self>, live: &Arc<Live>, c: &mut CutState, new: Vec<f32>, check: &runtime::SpeechCheck) -> bool {
        let from = c.read_to.saturating_sub(chunks::OVERLAP).max(c.base);
        c.read_to += new.len();
        c.audio.extend(new);
        let found = check(&c.audio[from - c.base..]);
        let cutting = !live.off.load(Ordering::SeqCst);
        match found {
            _ if !cutting => {}
            Err(_) => {
                c.check_failed = true; // the reason first, then `off` (design, *One source*)
                live.off.store(true, Ordering::SeqCst);
            }
            Ok(found) => {
                for (a, b) in c.cutter.read(from, c.read_to, &found) {
                    let audio = c.audio[a - c.base..b - c.base].to_vec();
                    let i = {
                        let mut r = live.runs.lock().unwrap();
                        r.chunks.push(Chunk::Queued(audio));
                        r.chunks.len() - 1
                    };
                    c.start = b;
                    let (s, l) = (self.clone(), live.clone());
                    self.on_speech_later(move || s.chunk(&l, i));
                }
            }
        }
        // Keep the current chunk's audio and the `OVERLAP` the next read's check needs; after a failure, only that.
        let keep = c.read_to.saturating_sub(chunks::OVERLAP);
        let keep = if live.off.load(Ordering::SeqCst) { keep } else { keep.min(c.start) }.max(c.base);
        c.audio.drain(..keep - c.base);
        c.base = keep;
        c.cutter.speech_after_cut()
    }

    /// A chunk job, on the speech thread: chunk `i` on the pinned model with the words to remember. It does nothing
    /// once the token has ended or the chunk work stopped, or when the release took the chunk.
    fn chunk(&self, live: &Live, i: usize) {
        if live.off.load(Ordering::SeqCst) {
            return;
        }
        let audio = {
            let mut r = live.runs.lock().unwrap();
            match std::mem::replace(&mut r.chunks[i], Chunk::Taken) {
                Chunk::Queued(audio) => audio,
                other => {
                    r.chunks[i] = other;
                    return;
                }
            }
        };
        let mut slot = self.transcriber.lock().unwrap();
        // A load error is a failed chunk.
        let result = self.ready(&mut slot, &live.model, false).and_then(|()| {
            live.loaded(true);
            transcribe(&mut slot, &live.prompt, &audio)
        });
        live.done(i, result);
    }

    /// Closes the reader and decides how the dictation becomes text: None when nothing was heard. Err: the reader
    /// crashed, which fails the dictation with no fallback (Q35).
    fn plan(&self, live: &Live, clip: &[f32]) -> Result<Option<Plan>, String> {
        // Waits for a read in progress, so the chunks it cuts are in `runs` before the plan (AC22).
        let mut cut = match live.cut.lock() {
            Ok(cut) => cut,
            Err(poisoned) => {
                // The reader crashed under it: wait for it to write why.
                poisoned.into_inner().closed = true;
                let reader = live.reader.lock().unwrap().take();
                if let Some(r) = reader {
                    let _ = r.join();
                }
                let crashed = live.runs.lock().unwrap().crashed.clone();
                return Err(crashed.unwrap_or_else(|| "The dictation's reader crashed.".into()));
            }
        };
        cut.closed = true;
        let (failed, empty, crashed) = {
            let r = live.runs.lock().unwrap();
            (r.failed, r.empty, r.crashed.clone())
        };
        if let Some(e) = crashed {
            return Err(e);
        }
        let check = self.world.speech_check();
        // Today's path, with today's nothing-heard check on the whole clip; a failed check transcribes anyway.
        let whole = |why| (!check(clip).is_ok_and(|r| r.is_empty())).then_some(Plan::Whole(why));
        if cut.check_failed {
            return Ok(whole("check_failed"));
        }
        if failed {
            return Ok(Some(Plan::Whole("chunk_failed")));
        }
        if empty {
            return Ok(Some(Plan::Whole("empty")));
        }
        // The audio after the last read, the tail's included.
        let from = cut.read_to.saturating_sub(chunks::OVERLAP).min(clip.len());
        let Ok(found) = check(&clip[from..]) else { return Ok(whole("check_failed")) }; // A9
        let rest = cut.cutter.rest(from, clip.len(), &found);
        if !rest.heard {
            return Ok(None);
        }
        Ok(Some(Plan::Chunks(rest.speech.then_some(rest.chunk))))
    }

    /// The release job's work on the chunks path, on the speech thread after every chunk job queued before the stop
    /// (A17): the chunks still to run and the last chunk, or today's path on the whole `clip`.
    fn release(&self, live: &Live, clip: &[f32], plan: Plan) -> (Instant, Result<Heard, String>) {
        // The single point where the fallback takes effect: a chunk that failed or came back empty while still
        // queued at the release is caught here (Q10, Q11).
        let plan = match plan {
            Plan::Chunks(last) => {
                let r = live.runs.lock().unwrap();
                if r.failed { Plan::Whole("chunk_failed") } else if r.empty { Plan::Whole("empty") } else { Plan::Chunks(last) }
            }
            whole => whole,
        };
        let mut slot = self.transcriber.lock().unwrap();
        // The pinned model, deleted before it loaded, can't load on any path (Q30).
        let loaded = self.ready(&mut slot, &live.model, false);
        let wait = {
            let mut r = live.runs.lock().unwrap();
            r.loaded = loaded.is_ok();
            *r.wait_start.get_or_insert_with(Instant::now)
        };
        if let Err(e) = loaded {
            return (wait, Err(e));
        }
        let why = match plan {
            Plan::Whole(why) => why,
            Plan::Chunks(last) => match self.chunks_and_last(&mut slot, live, clip, last) {
                Ok(heard) => return (wait, Ok(heard)),
                Err(why) => why,
            },
        };
        // Today's path: the loaded model's cut reads a clip over 30 s in pieces at pauses (Q5).
        live.off.store(true, Ordering::SeqCst);
        let text = self.ready(&mut slot, &live.model, false).and_then(|()| transcribe(&mut slot, &live.prompt, clip));
        (wait, text.map(|(text, ms)| Heard { texts: vec![text], path: Some("whole"), reason: Some(why), model_ms: ms }))
    }

    /// Every chunk's text, running those no job took (a read that ended after the stop queued them behind the
    /// release job), then the last chunk. Err: why the dictation falls back.
    fn chunks_and_last(&self, slot: &mut Loaded, live: &Live, clip: &[f32], last: Option<(usize, usize)>) -> Result<Heard, &'static str> {
        let mut todo: Vec<(Option<usize>, Vec<f32>)> = vec![];
        let mut texts = vec![];
        let mut model_ms = 0.0;
        {
            let mut r = live.runs.lock().unwrap();
            for (i, c) in r.chunks.iter_mut().enumerate() {
                match std::mem::replace(c, Chunk::Taken) {
                    Chunk::Done(Ok((text, ms))) => {
                        texts.push(text.clone());
                        model_ms += ms;
                        *c = Chunk::Done(Ok((text, ms)));
                    }
                    Chunk::Queued(audio) => todo.push((Some(i), audio)),
                    // Failed, or taken by a job that never ended: only a dead speech thread leaves one taken.
                    _ => return Err("chunk_failed"),
                }
            }
        }
        // Their texts come in order: the chunks no job took come after every done one.
        if let Some((a, b)) = last {
            todo.push((None, clip[a.min(b)..b.min(clip.len())].to_vec()));
        }
        for (i, audio) in todo {
            let result = self.ready(slot, &live.model, false).and_then(|()| transcribe(slot, &live.prompt, &audio));
            if let Some(i) = i {
                live.done(i, result.clone());
            }
            let (text, ms) = result.map_err(|_| "chunk_failed")?;
            if text.trim().is_empty() {
                return Err("empty"); // every chunk holds speech, and the last one is run only with speech (Q9)
            }
            texts.push(text);
            model_ms += ms;
        }
        Ok(Heard { texts, path: Some("chunks"), reason: None, model_ms })
    }
}

/// Runs the model in `slot` on `audio` with the words to remember, and times the run: its text and model time in ms.
fn transcribe(slot: &mut Loaded, prompt: &str, audio: &[f32]) -> Result<(String, f64), String> {
    let at = Instant::now();
    let text = run(slot, |m| {
        m.bias(prompt);
        dictation::text(m, audio)
    })?;
    Ok((text, ms(at.elapsed())))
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

/// The chunk texts as one text: each trimmed, the empty ones skipped, joined with one space (#518).
fn joined(texts: &[String]) -> String {
    texts.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")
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
    fn new_audio(&self) -> Result<Vec<f32>, String> {
        dictation::Recording::new_audio(self)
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
            Pill::Listening { hold, key, limit, id } => pill::listening(&self.0, hold, &key, limit, id),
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
    fn lines(&self, id: i64, lines: &[String], more: bool) {
        pill::lines(&self.0, id, lines, more)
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
        /// Job 518 adds "read <n>", "run <n>", "ran <n>", "run <n> failed", "run <n> empty", "check <n> failed",
        /// "check <n> crashed", "load <id>", "free <id>" and "lines".
        at: Vec<(String, Instant)>,
        /// Job 518: what each `new_audio` gives of the audio before the stop; 0.5 s unless set.
        read_step: Option<usize>,
        /// Job 518: the reads whose speech check fails, or panics with "check crashed" (1: the first read that got audio).
        read_fails: Vec<usize>,
        read_panics: Vec<usize>,
        /// Job 518: each read's speech check waits this long first.
        check_hold: Duration,
        /// Job 518: the speech check fails on every audio checked off the speech thread once a recording has finished:
        /// the audio after the last read, and the whole clip.
        rest_check_fails: bool,
        /// Job 518: the read `new_audio` gave last that no speech check has taken yet: recording, read, where its audio
        /// ends, and how many new samples it gave. And the read whose speech check is running.
        pending_read: Option<(usize, usize, usize, usize)>,
        in_read: Option<usize>,
        /// Job 518: each read's speech check: the read, and whether it got exactly the read's new audio and the 1 s before.
        read_checks: Vec<(usize, bool)>,
        /// Job 518: the length of every audio the speech check got.
        checked: Vec<usize>,
        /// Job 518: a model answers `r<first>to<last>`, the first and last positions of the speech samples it hears (a
        /// speech sample holds its position plus one), then `tail` when it hears speech from after the stop (under 1).
        positions: bool,
        /// Job 518: what each run answers, by its number (1: the first run that isn't a warm-up), before `positions`.
        run_words: Vec<&'static str>,
        /// Job 518: the runs that fail with "The model choked.", or answer only spaces; with `chunks_empty`, every run on
        /// audio that isn't a whole clip answers only spaces.
        run_fails: Vec<usize>,
        run_empty: Vec<usize>,
        chunks_empty: bool,
        /// Job 518: once a scripted run fails, every load fails with this.
        then_load_fails: Option<&'static str>,
        /// Job 518: each run that isn't a warm-up takes this much longer.
        run_hold: Duration,
        /// Job 518: each run that isn't a warm-up, in order, as `clips` has its audio.
        runs: Vec<Run>,
        /// Job 518: how many scripted faults fired.
        fired: usize,
        /// Job 518: a load of a downloaded catalog model whose files are gone fails, as the runtime's does.
        check_files: bool,
        /// Job 518: each lines event: the id, the lines, `more`, and when.
        lines: Vec<(i64, Vec<String>, bool, Instant)>,
        /// Job 518: each Listening's id, in order. `shown` keeps Listening with an id of 0, so today's tests compare as before.
        ids: Vec<i64>,
    }

    /// Job 518: one run of the model that isn't a warm-up.
    #[derive(Clone, Debug)]
    struct Run {
        model: String,
        /// What `bias` got before this run, if it was called.
        bias: Option<String>,
        start: Instant,
        end: Option<Instant>,
        /// How long the model took, in ms.
        ms: f64,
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
        /// Job 518: the samples of `audio` `new_audio` has given, the reads that got audio, every call, and the clip
        /// `finish` returned.
        given: usize,
        reads: usize,
        tried: usize,
        clip: Option<Vec<f32>>,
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

    /// A model that hears the log's words, or fails as scripted, and notes when it's freed. Job 518: and the words
    /// `bias` gave it last.
    struct FakeModel(String, FakeMac, Option<String>);

    /// The warm-up's audio: 1.5 s of silence.
    fn silent(audio: &[f32]) -> bool {
        audio.len() == WARM_UP && audio.iter().all(|x| *x == 0.0)
    }

    /// Job 518: what the model says in positions mode: `r<first>to<last>` of the speech positions it hears, and `tail`.
    fn named(audio: &[f32]) -> String {
        let mut said: Vec<String> = vec![];
        let (first, last) = (audio.iter().find(|x| **x >= 1.0), audio.iter().rev().find(|x| **x >= 1.0));
        if let (Some(a), Some(b)) = (first, last) {
            said.push(format!("r{}to{}", *a as usize - 1, *b as usize - 1));
        }
        if audio.iter().any(|x| *x > 0.0 && *x < 1.0) {
            said.push("tail".into());
        }
        said.join(" ")
    }

    impl Transcriber for FakeModel {
        fn bias(&mut self, words: &str) {
            self.2 = Some(words.into());
        }
        fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
            let warm = silent(audio);
            let bias = self.2.take();
            let mut l = self.1.0.lock().unwrap();
            l.heard.push(audio.len());
            let started = Instant::now();
            let n = if warm {
                0
            } else {
                l.clips.push(audio.to_vec());
                l.runs.push(Run { model: self.0.clone(), bias, start: started, end: None, ms: 0.0 });
                let n = l.runs.len();
                l.at.push((format!("run {n}"), started));
                n
            };
            l.threads.push(std::thread::current().id());
            l.running += 1;
            l.overlapped |= l.running > 1;
            drop(l);
            while warm && self.1.0.lock().unwrap().hold_warm {
                std::thread::sleep(Duration::from_millis(1));
            }
            std::thread::sleep(Duration::from_millis(1)); // long enough for a second run to overlap, if one could
            if !warm {
                let hold = self.1.0.lock().unwrap().run_hold;
                std::thread::sleep(hold);
            }
            let mut l = self.1.0.lock().unwrap();
            l.running -= 1;
            if n > 0 {
                let end = Instant::now();
                (l.runs[n - 1].end, l.runs[n - 1].ms) = (Some(end), ms(end - started));
                l.at.push((format!("ran {n}"), end));
            }
            if l.panics && !warm {
                drop(l);
                panic!("scripted panic in the model");
            }
            let say = |text: &str| Ok(vec![Segment { start: 0.0, end: 1.0, text: text.into() }]);
            if n > 0 && l.run_fails.contains(&n) {
                l.fired += 1;
                l.at.push((format!("run {n} failed"), Instant::now()));
                if let Some(e) = l.then_load_fails {
                    l.load_fails = Some(e);
                }
                return Err("The model choked.".into());
            }
            let whole = l.recs.iter().any(|r| r.clip.as_deref() == Some(audio));
            if n > 0 && (l.run_empty.contains(&n) || (l.chunks_empty && !whole)) {
                l.fired += 1;
                l.at.push((format!("run {n} empty"), Instant::now()));
                return say("  ");
            }
            if let Some(w) = l.run_words.get(n.wrapping_sub(1)).filter(|_| n > 0) {
                return say(w);
            }
            if l.positions && !warm {
                return say(&named(audio));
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
            let mut l = self.1.0.lock().unwrap_or_else(|e| e.into_inner());
            l.freed.push(self.0.clone());
            l.at.push((format!("free {}", self.0), Instant::now()));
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
            r.clip = Some(clip.clone());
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
        /// Job 518: the next `read_step` samples of the audio before the stop, at once: a read never waits for the mic.
        fn new_audio(&self) -> Result<Vec<f32>, String> {
            let mut l = self.0.0.lock().unwrap();
            let step = l.read_step.unwrap_or(runtime::RATE as usize / 2);
            let r = &mut l.recs[self.1];
            r.tried += 1;
            if r.never_opened {
                return Err(r.fails.clone().unwrap_or_default());
            }
            let (from, to) = (r.given, (r.given + step).min(r.audio.len()));
            r.given = to;
            let audio = r.audio[from..to].to_vec();
            if !audio.is_empty() {
                r.reads += 1;
                let n = r.reads;
                l.pending_read = Some((self.1, n, to, audio.len()));
                l.at.push((format!("read {n}"), Instant::now()));
            }
            Ok(audio)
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
                given: 0,
                reads: 0,
                tried: 0,
                clip: None,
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
            let p = match p {
                Pill::Listening { hold, key, limit, id } => {
                    l.ids.push(id);
                    Pill::Listening { hold, key, limit, id: 0 }
                }
                p => p,
            };
            let name = format!("{p:?}");
            l.at.push((format!("show {}", name.split([' ', '{']).next().unwrap_or_default()), Instant::now()));
            l.shown.push(p);
        }
        fn level(&self, _: f32) {
            self.0.lock().unwrap().levels += 1;
        }
        fn lines(&self, id: i64, lines: &[String], more: bool) {
            let mut l = self.0.lock().unwrap();
            l.lines.push((id, lines.to_vec(), more, Instant::now()));
            l.at.push(("lines".into(), Instant::now()));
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
        fn transcriber(&self, m: &models::Model, dir: &Path) -> Result<Box<dyn Transcriber>, String> {
            self.0.lock().unwrap().threads.push(std::thread::current().id());
            while self.0.lock().unwrap().hold_load {
                std::thread::sleep(Duration::from_millis(1));
            }
            let mut l = self.0.lock().unwrap();
            if let Some(e) = l.load_fails {
                return Err(e.into());
            }
            if l.check_files && !m.system && !m.files.is_empty() && !models::is_installed(m, dir) {
                return Err(format!("Couldn't load {}: its files are gone", m.name));
            }
            l.loaded.push(m.id.clone());
            l.at.push((format!("load {}", m.id), Instant::now()));
            Ok(Box::new(FakeModel(m.id.clone(), self.clone(), None)))
        }
        fn speech_check(&self) -> runtime::SpeechCheck {
            let mac = self.clone();
            // A range for each run of samples that aren't 0: all speech, no pauses, in a clip of 0.1s, so the cut
            // is every 30 s.
            Box::new(move |a| {
                let mut l = mac.0.lock().unwrap();
                l.checks += 1;
                l.checked.push(a.len());
                // Job 518: a read's check comes after the `new_audio` that gave its audio, and ends with that audio.
                let on_speech = std::thread::current().name() == Some("speech");
                let pending = l.pending_read;
                let read = pending.filter(|&(r, _, end, new)| !on_speech && a.len() >= new && a[a.len() - new..] == l.recs[r].audio[end - new..end]);
                if let Some((r, n, end, new)) = read {
                    l.pending_read = None;
                    let exact = a[..] == l.recs[r].audio[(end - new).saturating_sub(runtime::RATE as usize)..end];
                    l.read_checks.push((n, exact));
                    l.in_read = Some(n);
                    let (hold, fails, panics) = (l.check_hold, l.read_fails.contains(&n), l.read_panics.contains(&n));
                    drop(l);
                    std::thread::sleep(hold);
                    l = mac.0.lock().unwrap();
                    l.in_read = None;
                    if panics {
                        l.fired += 1;
                        l.at.push((format!("check {n} crashed"), Instant::now()));
                        drop(l); // never poison the log
                        panic!("check crashed");
                    }
                    if fails {
                        l.fired += 1;
                        l.at.push((format!("check {n} failed"), Instant::now()));
                        return Err("the speech check failed".into());
                    }
                } else if l.rest_check_fails && !on_speech && l.recs.iter().any(|r| r.finished.is_some()) {
                    l.fired += 1;
                    return Err("the speech check failed".into());
                }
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
        Pill::Listening { hold, key: "Alt+Space".into(), limit: voice::TAP_LIMIT_SECS, id: 0 }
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

    // Job 518: transcribe while you talk. Unless a test says otherwise, the switch is on, the active model is Parakeet
    // TDT v3 GGUF, a test second is 1 ms, so a read comes every 0.5 ms, and each read hands over 0.5 s of audio at once.
    // A speech sample holds its position in the recording plus one, so what the model answers names what it heard.

    const GGUF: &str = "parakeet-tdt-v3-gguf";
    const APPLE: &str = "apple-speech";
    const WHISPER: &str = "whisper-large-v3-turbo";

    /// Parakeet TDT v3 GGUF downloaded: a sparse file at its catalog size.
    fn gguf(tmp: &tempfile::TempDir) {
        let dir = tmp.path().join("models").join(GGUF);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(dir.join("parakeet-tdt-0.6b-v3-Q8_0.gguf")).unwrap().set_len(739508576).unwrap();
    }

    /// Picks `id` for voice typing, as Settings › Understand does (without the preload `model_select` sends).
    fn pick(s: &Session, mac: &FakeMac, id: &str) {
        let sys = mac.speech(); // not under the db lock: one lock at a time
        models::select(&s.db.lock().unwrap(), "stt", id, 26, &sys).unwrap();
    }

    /// Turns Transcribe while you talk on or off.
    fn switch(s: &Session, live: bool) {
        let db = s.db.lock().unwrap();
        let v = voice::get(&db).unwrap();
        voice::set(&db, &voice::Voice { live, ..v }).unwrap();
    }

    /// Deletes Parakeet TDT v3 GGUF, as `model_delete` does.
    fn delete_gguf(s: &Arc<Session>, tmp: &tempfile::TempDir) {
        std::fs::remove_dir_all(tmp.path().join("models").join(GGUF)).unwrap();
        models::forget(&s.db.lock().unwrap(), GGUF).unwrap();
        s.deleted(GGUF);
    }

    fn live_session() -> (Arc<Session>, FakeMac, tempfile::TempDir) {
        live_timed(Duration::from_secs(300), Duration::from_millis(1))
    }

    fn live_timed(tap_limit: Duration, second: Duration) -> (Arc<Session>, FakeMac, tempfile::TempDir) {
        let (s, mac, tmp) = session_timed(tap_limit, second);
        gguf(&tmp);
        pick(&s, &mac, GGUF);
        switch(&s, true);
        mac.0.lock().unwrap().positions = true;
        (s, mac, tmp)
    }

    /// `secs` as a count of 16 kHz samples.
    fn sec(secs: f64) -> usize {
        (secs * 16_000.0).round() as usize
    }

    /// `len` seconds of audio with speech in `ranges` (seconds), each speech sample `base` plus its position plus one.
    fn voiced(ranges: &[(f64, f64)], len: f64, base: f32) -> Vec<f32> {
        let mut a = vec![0.0; sec(len)];
        for &(from, to) in ranges {
            for (p, x) in a.iter_mut().enumerate().take(sec(to)).skip(sec(from)) {
                *x = base + p as f32 + 1.0;
            }
        }
        a
    }

    /// `n` stretches of 3 s of speech with a 0.6 s pause after each but the last: cut at 3.3 s, 6.9 s, 10.5 s, ...
    fn talk(n: usize, base: f32) -> Vec<f32> {
        let ranges: Vec<(f64, f64)> = (0..n).map(|i| (3.6 * i as f64, 3.6 * i as f64 + 3.0)).collect();
        voiced(&ranges, 3.6 * n as f64 - 0.6, base)
    }

    /// What the model answers for stretch `i` of `talk(_, base)`.
    fn said(i: usize, base: usize) -> String {
        format!("r{}to{}", base + 57_600 * i, base + 57_600 * i + 47_999)
    }

    /// Stretches `0..n` of `talk(n, base)` as their chunks' texts, joined.
    fn said_all(n: usize, base: usize) -> String {
        (0..n).map(|i| said(i, base)).collect::<Vec<_>>().join(" ")
    }

    /// Waits up to 5 s for `done`, failing the test with `what`.
    fn until(mac: &FakeMac, what: &str, done: impl Fn(&Log) -> bool) {
        let t = Instant::now();
        while !done(&mac.0.lock().unwrap()) {
            assert!(t.elapsed() < Duration::from_secs(5), "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Waits until the reads have taken all of recording `n`'s audio before the stop and checked it, then a little more
    /// for the cut and the chunk jobs it queues.
    fn all_read(mac: &FakeMac, n: usize) {
        until(mac, "the reads to take all the audio", |l| l.recs.get(n).is_some_and(|r| r.given == r.audio.len()) && l.pending_read.is_none() && l.in_read.is_none());
        std::thread::sleep(Duration::from_millis(20));
    }

    /// Runs of the model that have ended.
    fn ran(l: &Log) -> usize {
        l.runs.iter().filter(|r| r.end.is_some()).count()
    }

    /// Waits for the dictation's last pill: Added, a fallback, Idle or an error. Its trace is saved by then.
    fn ended(mac: &FakeMac) {
        until(mac, "the dictation to end", |l| l.shown.last().is_some_and(|p| !matches!(p, Pill::Listening { .. } | Pill::Writing | Pill::Cleaning)));
    }

    /// The speech-to-text step's settings of each saved trace, in order.
    fn stt_settings(s: &Session) -> Vec<Option<serde_json::Value>> {
        let db = s.db.lock().unwrap();
        let mut q = db.prepare("SELECT settings FROM step WHERE kind = 'speech-to-text' ORDER BY rowid").unwrap();
        let rows = q.query_map([], |r| r.get::<_, Option<String>>(0)).unwrap();
        rows.map(|r| r.unwrap().map(|j| serde_json::from_str(&j).unwrap())).collect()
    }

    /// The path, the reason and the model time of the only trace's speech-to-text step.
    fn path(s: &Session) -> (Option<String>, Option<String>, Option<f64>) {
        let all = stt_settings(s);
        assert_eq!(all.len(), 1, "one speech-to-text step");
        let Some(v) = &all[0] else { return (None, None, None) };
        (v["path"].as_str().map(String::from), v["reason"].as_str().map(String::from), v["model_ms"].as_f64())
    }

    /// The clip recording `n` finished with.
    fn clip_of(mac: &FakeMac, n: usize) -> Vec<f32> {
        mac.rec(n).clip.expect("the recording finished")
    }

    /// The model's runs equal `want`, sample for sample; on failure, says their lengths.
    fn clips_are(mac: &FakeMac, want: &[&[f32]], case: &str) {
        let got = mac.0.lock().unwrap().clips.clone();
        let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a[..] == b[..]);
        let lens = |c: Vec<usize>| format!("{c:?}");
        assert!(same, "{case}: the model got clips of {} samples, want {}", lens(got.iter().map(Vec::len).collect()), lens(want.iter().map(|w| w.len()).collect()));
    }

    /// Presses the shortcut and lets go, or with `menu`, the menu item.
    fn begin(s: &Arc<Session>, how: Stop) {
        match how {
            Stop::Menu | Stop::Limit => s.toggle(false),
            Stop::Hold => s.run(Do::Start { clean: false }),
            Stop::Locked => {
                s.run(Do::Start { clean: false });
                s.run(Do::Lock);
            }
        }
    }

    /// Stops a dictation `begin` started; the menu's time limit stops it by itself.
    fn let_go(s: &Arc<Session>, how: Stop) -> Instant {
        let stop = Instant::now();
        match how {
            Stop::Menu => s.toggle(false),
            Stop::Hold | Stop::Locked => s.run(Do::Stop),
            Stop::Limit => {}
        }
        stop
    }

    // AC7, AC8: a 25 s dictation with three 0.6 s pauses, with `other` picked during the hold.
    fn takes_todays_path(s: &Arc<Session>, mac: &FakeMac, other: &str) {
        mac.0.lock().unwrap().audio = Some(voiced(&[(0.0, 6.0), (6.6, 12.0), (12.6, 18.0), (18.6, 25.0)], 25.0, 0.0));
        s.run(Do::Start { clean: false });
        std::thread::sleep(Duration::from_millis(150)); // reads would have taken it all, and cut it, by now
        pick(s, mac, other);
        s.preload(); // as `model_select` does
        let stop = Instant::now();
        s.run(Do::Stop);
        ended(mac);
        let clip = clip_of(mac, 0);
        let l = mac.0.lock().unwrap();
        assert!(l.runs.iter().all(|r| r.start > stop), "the model ran audio during the hold");
        assert!(l.lines.is_empty(), "lines events: {:?}", l.lines);
        assert!(l.clips.len() == 1 && l.clips[0] == clip, "the model gets the whole clip once: {} runs", l.clips.len());
        assert_eq!(l.runs[0].model, other, "the model picked during the hold");
        assert_eq!(l.pasted, ["r0to399999"]);
        drop(l);
        assert_eq!(stt_settings(s), [None]);
    }

    // AC7
    #[test]
    fn with_the_switch_off_a_dictation_takes_todays_path() {
        let (s, mac, _tmp) = live_session();
        switch(&s, false);
        takes_todays_path(&s, &mac, APPLE);
    }

    // AC8
    #[test]
    fn a_model_that_cant_use_the_switch_takes_todays_path() {
        let (s, mac, _tmp) = live_session();
        pick(&s, &mac, APPLE); // the switch on, and Apple Speech, which can't use it; Parakeet picked mid-hold changes nothing
        takes_todays_path(&s, &mac, GGUF);
    }

    /// AC9, AC10: `talk(4)` started and stopped by `how` once its first three chunks have run. Returns the stop.
    fn four_stretches(how: Stop) -> (Arc<Session>, FakeMac, tempfile::TempDir, Instant) {
        let limit = if matches!(how, Stop::Limit) { Duration::from_millis(600) } else { Duration::from_secs(300) };
        let (s, mac, tmp) = live_timed(limit, Duration::from_millis(1));
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_hold) = (Some(talk(4, 0.0)), Duration::from_millis(30));
        }
        begin(&s, how);
        until(&mac, "three chunks to run during the hold", |l| ran(l) == 3);
        all_read(&mac, 0);
        let stop = let_go(&s, how);
        ended(&mac);
        let stop = if matches!(how, Stop::Limit) { mac.rec(0).stopped.unwrap() } else { stop };
        (s, mac, tmp, stop)
    }

    /// AC9, AC10: three chunks reached the model before the stop and the last after it, and the text is theirs.
    fn cut_at_the_three_pauses(s: &Session, mac: &FakeMac, stop: Instant, how: Stop) {
        let clip = clip_of(mac, 0);
        let (a, b, c) = (sec(3.3), sec(6.9), sec(10.5));
        clips_are(mac, &[&clip[..a], &clip[a..b], &clip[b..c], &clip[c..]], &format!("{how:?}"));
        let l = mac.0.lock().unwrap();
        assert!(l.runs[..3].iter().all(|r| r.end.is_some_and(|e| e < stop)), "{how:?}: three chunks before the stop");
        assert!(l.runs[3].start > stop, "{how:?}: the last chunk after it");
        assert_eq!(l.pasted, [said_all(4, 0)], "{how:?}");
        let model_ms: f64 = l.runs.iter().map(|r| r.ms).sum();
        drop(l);
        let (path, reason, ms) = path(s);
        assert_eq!((path.as_deref(), reason), (Some("chunks"), None), "{how:?}");
        let ms = ms.unwrap();
        assert!(ms >= model_ms - 0.5 && ms <= model_ms + 40.0, "{how:?}: model_ms {ms}, the four runs took {model_ms}");
    }

    // AC9
    #[test]
    fn three_pauses_give_three_chunks_while_held_and_one_at_release() {
        let (s, mac, _tmp, stop) = four_stretches(Stop::Hold);
        cut_at_the_three_pauses(&s, &mac, stop, Stop::Hold);
    }

    // AC10
    #[test]
    fn locked_and_menu_dictations_cut_the_same_as_held_ones() {
        for how in [Stop::Locked, Stop::Menu, Stop::Limit] {
            let (s, mac, _tmp, stop) = four_stretches(how);
            cut_at_the_three_pauses(&s, &mac, stop, how);
        }
    }

    // AC62 (A8, Q26)
    #[test]
    fn the_path_is_decided_at_the_press() {
        let (s, mac, _tmp) = live_session();
        mac.0.lock().unwrap().audios = [talk(3, 0.0), talk(3, 1e6)].into();
        s.run(Do::Start { clean: false });
        until(&mac, "a chunk to run during the hold", |l| ran(l) == 1);
        switch(&s, false);
        pick(&s, &mac, APPLE);
        s.preload(); // as `model_select` does
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let first = mac.0.lock().unwrap().runs.len();
        mac.0.lock().unwrap().shown.clear();
        s.run(Do::Start { clean: false });
        std::thread::sleep(Duration::from_millis(50));
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        assert!(l.runs[..first].iter().all(|r| r.model == GGUF), "the first dictation stays on its model: {:?}", l.runs);
        assert!(l.runs[first..].len() == 1 && l.runs[first].model == APPLE, "the next takes today's path on the pick: {:?}", &l.runs[first..]);
        assert_eq!(l.pasted, [said_all(3, 0), "r1000000to1163199".to_string()]);
        drop(l);
        let settings = stt_settings(&s);
        assert_eq!(settings.len(), 2);
        assert_eq!(settings[0].as_ref().map(|v| v["path"].clone()), Some(serde_json::json!("chunks")));
        assert_eq!(settings[1], None);
    }

    // AC11
    #[test]
    fn a_quick_tap_starts_no_chunk() {
        for d in [Do::Stop, Do::Drop] {
            let (s, mac, _tmp) = live_session();
            mac.0.lock().unwrap().audio = Some(voiced(&[(0.0, 0.2)], 0.2, 0.0));
            s.run(Do::Start { clean: false });
            std::thread::sleep(Duration::from_millis(20));
            s.run(d);
            std::thread::sleep(Duration::from_millis(300));
            let l = mac.0.lock().unwrap();
            assert!(l.clips.is_empty(), "{d:?}: the model ran {} clips", l.clips.len());
            assert!(l.pasted.is_empty(), "{d:?}");
        }
    }

    // AC16
    #[test]
    fn the_chunks_together_are_the_whole_clip() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.talk_after_stop) = (Some(talk(4, 0.0)), Duration::from_millis(300));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "three chunks to run during the hold", |l| ran(l) == 3);
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let clip = clip_of(&mac, 0);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.clips.len(), 4, "given: three chunks and the last");
        assert!(l.clips.concat() == clip, "the chunks, in order, aren't the clip: {:?} samples, the clip {}", l.clips.iter().map(Vec::len).collect::<Vec<_>>(), clip.len());
    }

    // AC20
    #[test]
    fn reading_in_steps_cuts_where_the_whole_recording_would() {
        let (s, mac, _tmp) = live_session();
        let speech = [(0.0, 2.2), (2.5, 4.1), (4.9, 7.0), (7.3, 9.0), (9.8, 10.4), (11.2, 14.6)];
        mac.0.lock().unwrap().audio = Some(voiced(&speech, 15.0, 0.0));
        // The cuts `chunks.rs` makes on the whole recording's ranges, in reads of 0.5 s with 1 s before each.
        let ranges: Vec<(usize, usize)> = speech.iter().map(|&(a, b)| (sec(a), sec(b))).collect();
        let mut cutter = crate::chunks::Cutter::new();
        let mut want = vec![];
        for k in 1..=30 {
            let to = sec(0.5 * k as f64);
            let from = (to - sec(0.5)).saturating_sub(sec(1.0));
            let found: Vec<(usize, usize)> = ranges.iter().filter(|&&(a, b)| a.max(from) < b.min(to)).map(|&(a, b)| (a.max(from) - from, b.min(to) - from)).collect();
            want.extend(cutter.read(from, to, &found).into_iter().map(|c| c.1));
        }
        s.run(Do::Start { clean: false });
        all_read(&mac, 0);
        until(&mac, "the chunks the reads cut to run", |l| ran(l) == want.len());
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.read_checks.len(), 30, "a speech check per read");
        assert!(l.read_checks.iter().all(|(_, exact)| *exact), "a read's check didn't get its new audio and the 1 s before: {:?}", l.read_checks);
        let cuts: Vec<usize> = l.clips[..l.clips.len() - 1].iter().scan(0, |at, c| { *at += c.len(); Some(*at) }).collect();
        assert_eq!(cuts, want);
    }

    // AC21
    #[test]
    fn the_tails_audio_is_in_the_last_chunk() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.talk_after_stop) = (Some(talk(4, 0.0)), Duration::from_millis(400));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "three chunks to run during the hold", |l| ran(l) == 3);
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let clip = clip_of(&mac, 0);
        assert!(mac.rec(0).tail.unwrap() > 250 * 16, "given: the tail grew");
        let l = mac.0.lock().unwrap();
        let last = l.clips.last().unwrap();
        assert!(last[..] == clip[sec(10.5)..], "the last chunk is {} samples, want the {} from the last cut to the end", last.len(), clip.len() - sec(10.5));
        assert_eq!(l.pasted, [format!("{} tail", said_all(4, 0))], "the tail's words end the text");
    }

    // AC22
    #[test]
    fn a_stop_during_a_read_keeps_every_chunk_once() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.check_hold) = (Some(talk(4, 0.0)), Duration::from_millis(50));
        }
        s.run(Do::Start { clean: false });
        // The read that ends at 4.0 s finds the end of the first pause, so it cuts at 3.3 s.
        until(&mac, "the eighth read's check", |l| l.in_read == Some(8));
        s.run(Do::Stop);
        ended(&mac);
        let clip = clip_of(&mac, 0);
        clips_are(&mac, &[&clip[..sec(3.3)], &clip[sec(3.3)..]], "a stop during the read that cuts");
        assert_eq!(mac.0.lock().unwrap().pasted, [format!("{} r57600to220799", said(0, 0))]);
    }

    // AC23
    #[test]
    fn a_press_during_the_tail_of_a_chunked_dictation_pastes_each_its_own_words() {
        for (press_at, menu) in [(100, false), (400, false), (100, true), (400, true)] {
            let case = format!("press {press_at} ms after the stop, menu {menu}");
            let how = if menu { Stop::Menu } else { Stop::Hold };
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                l.audios = [talk(4, 0.0), talk(2, 1e6)].into();
                l.talk_after_stop = Duration::from_secs(1); // the tail grows until the press cuts it
            }
            begin(&s, how);
            until(&mac, "three chunks to run during the hold", |l| ran(l) == 3);
            all_read(&mac, 0);
            let stopped = let_go(&s, how);
            sleep_until(stopped + Duration::from_millis(press_at));
            assert!(mac.rec(0).finished.is_none(), "{case}: given: the first dictation is in its tail");
            begin(&s, how);
            all_read(&mac, 1);
            until(&mac, "the second dictation's chunk", |l| l.clips.iter().any(|c| c.first().is_some_and(|x| *x >= 1e6)));
            let_go(&s, how);
            until(&mac, "both pastes", |l| l.pasted.len() == 2);
            let l = mac.0.lock().unwrap();
            assert_eq!(l.pasted, [format!("{} tail", said_all(4, 0)), format!("{} tail", said_all(2, 1_000_000))], "{case}");
            let mixed = l.clips.iter().filter(|c| c.iter().any(|x| *x >= 1.0 && *x < 1e6) && c.iter().any(|x| *x >= 1e6)).count();
            assert_eq!(mixed, 0, "{case}: a clip holds both dictations' audio");
        }
    }

    /// A case name, the speech ranges in seconds, the recording's length in seconds, and the lines it must give.
    type Case = (&'static str, &'static [(f64, f64)], f64, &'static str);

    // AC24 (Q32)
    #[test]
    fn a_short_silent_last_chunk_is_not_transcribed() {
        let cases: [Case; 3] = [
            ("1.5 s of silence", &[(0.0, 3.0)], 4.55, "r0to47999"),
            ("3 s of silence", &[(0.0, 3.0)], 6.05, "r0to47999"),
            ("1.5 s with speech", &[(0.0, 3.0), (3.8, 4.3)], 4.55, "r0to47999 r60800to68799"),
        ];
        for (case, speech, len, want) in cases {
            let (s, mac, _tmp) = live_session();
            mac.0.lock().unwrap().audio = Some(voiced(speech, len, 0.0));
            s.run(Do::Start { clean: false });
            until(&mac, "the first chunk to run during the hold", |l| ran(l) == 1);
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            let clip = clip_of(&mac, 0);
            let cut = sec(3.3);
            if speech.len() == 1 {
                clips_are(&mac, &[&clip[..cut]], case);
            } else {
                clips_are(&mac, &[&clip[..cut], &clip[cut..]], case);
            }
            assert_eq!(mac.0.lock().unwrap().pasted, [want], "{case}");
        }
    }

    // AC25
    #[test]
    fn a_silent_chunked_dictation_is_nothing_heard_with_no_model_run() {
        let (s, mac, _tmp) = live_session();
        mac.0.lock().unwrap().audio = Some(vec![0.0; sec(5.0)]);
        s.run(Do::Start { clean: false });
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        assert_eq!(mac.shown().last(), Some(&error("Didn’t hear anything", HOLD)));
        assert_eq!(traces(&s)[0]["outcome"], "nothing_heard");
        let whole = clip_of(&mac, 0).len();
        let l = mac.0.lock().unwrap();
        assert!(l.clips.is_empty(), "the model ran {} clips", l.clips.len());
        assert!(!l.checked.contains(&whole), "the speech check ran on the whole clip");
    }

    // AC26
    #[test]
    fn empty_chunk_texts_leave_no_double_space() {
        let texts = |t: &[&str]| t.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(joined(&texts(&["One.", "", "  ", " Two. "])), "One. Two.");
        assert_eq!(joined(&texts(&["", " Only.\n"])), "Only.");
        assert_eq!(joined(&texts(&[])), "");
    }

    // AC27
    #[test]
    fn rules_and_cleanup_run_once_on_the_joined_text() {
        // A real second here: the cleanup's 3 s budget. Reads hand over 2 s each, so the hold stays short.
        let (s, mac, _tmp) = live_timed(Duration::from_secs(300), Duration::from_secs(1));
        {
            let mut l = mac.0.lock().unwrap();
            l.audio = Some(voiced(&[(0.0, 3.0), (3.8, 6.0)], 6.0, 0.0));
            (l.read_step, l.run_words) = (Some(sec(2.0)), vec!["Hello there.", "How are you?"]);
        }
        let (base, asked) = crate::ai::tests::server(|_, _, _| (200, answer("Hello there! How are you?").into()));
        fast_model(&s, &base);
        s.run(Do::Start { clean: true });
        until(&mac, "the first chunk to run during the hold", |l| ran(l) == 1);
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        assert_eq!(mac.0.lock().unwrap().pasted, ["Hello there! How are you?"]);
        let steps = [("speech-to-text", "Hello there. How are you?"), ("rules", "Hello there. How are you?"), ("cleanup", "Hello there! How are you?")];
        assert_eq!(traces(&s)[0]["steps"], serde_json::json!(steps));
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1, "LLM cleanup once");
        assert!(String::from_utf8_lossy(&asked[0]).contains("Hello there. How are you?"), "on the joined text");
        drop(asked);
        assert_eq!(path(&s).0.as_deref(), Some("chunks"));
    }

    // AC28
    #[test]
    fn queued_chunks_are_waited_for_with_no_deadline() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_hold) = (Some(talk(5, 0.0)), Duration::from_millis(300));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "the first chunk to run", |l| !l.runs.is_empty());
        all_read(&mac, 0);
        assert_eq!(ran(&mac.0.lock().unwrap()), 0, "given: the first chunk still runs, three behind it");
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.clips.len(), 5, "four chunks and the last");
        assert_eq!(l.pasted, [said_all(5, 0)]);
        drop(l);
        assert_eq!(path(&s).0.as_deref(), Some("chunks"));
        assert_eq!(path(&s).1, None);
    }

    // AC29
    #[test]
    fn chunked_dictations_paste_in_the_order_they_were_let_go() {
        let (s, mac, _tmp) = live_session();
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audios, l.finish_gate) = ([talk(3, 0.0), talk(3, 1e6)].into(), Some(gate.clone()));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "two chunks to run during the hold", |l| ran(l) == 2);
        all_read(&mac, 0);
        s.run(Do::Stop);
        std::thread::sleep(Duration::from_millis(400)); // its tail is over; its `finish` waits on the gate
        s.run(Do::Start { clean: false });
        all_read(&mac, 1);
        s.run(Do::Stop);
        std::thread::sleep(Duration::from_millis(700)); // the second one's mic has stopped by now, its tail over
        drop(held);
        until(&mac, "both pastes", |l| l.pasted.len() == 2);
        assert_eq!(mac.0.lock().unwrap().pasted, [said_all(3, 0), said_all(3, 1_000_000)]);
    }

    /// The only trace's `load_ms`, its speech-to-text step's `ms`, and its `paste_ms`.
    fn waits(s: &Session) -> (f64, f64, f64) {
        let db = s.db.lock().unwrap();
        let (load, paste): (f64, f64) = db.query_row("SELECT load_ms, paste_ms FROM trace", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        let step: f64 = db.query_row("SELECT ms FROM step WHERE kind = 'speech-to-text'", [], |r| r.get(0)).unwrap();
        (load, step, paste)
    }

    // AC30 (Q18)
    #[test]
    fn a_chunked_dictations_trace_counts_its_wait_from_the_end_of_the_tail() {
        for case in ["a chunk running", "loaded and idle", "loading"] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                l.audio = Some(talk(2, 0.0));
                l.run_hold = Duration::from_millis(if case == "a chunk running" { 600 } else { 100 });
                l.hold_load = case == "loading";
            }
            s.run(Do::Start { clean: false });
            match case {
                "a chunk running" => until(&mac, "the chunk to run", |l| !l.runs.is_empty()),
                "loaded and idle" => until(&mac, "the chunk to run and end", |l| ran(l) == 1),
                _ => {}
            }
            all_read(&mac, 0);
            let stop = Instant::now();
            s.run(Do::Stop);
            let mut released = None;
            if case == "loading" {
                until(&mac, "the tail to end", |l| l.recs[0].cut.is_some() || l.recs[0].finished.is_some());
                std::thread::sleep(Duration::from_millis(100));
                released = Some(Instant::now());
                mac.0.lock().unwrap().hold_load = false;
            }
            ended(&mac);
            assert_eq!(path(&s).0.as_deref(), Some("chunks"), "{case}: given: the chunks path");
            let r = mac.rec(0);
            let tail_end = r.cut.or(r.finished).unwrap();
            let (load, step, paste) = waits(&s);
            let runs = mac.0.lock().unwrap().runs.clone();
            let pasted_at = mac.when(&format!("paste {}", said_all(2, 0)), stop).unwrap();
            assert!((paste - ms(pasted_at - stop)).abs() < 20.0, "{case}: paste_ms {paste}, the paste came {} ms after the stop", ms(pasted_at - stop));
            match released {
                None => {
                    assert!(load < 1.0, "{case}: load_ms {load}");
                    let text = runs[1].end.unwrap(); // the last chunk's run gives the last text
                    let want = ms(text - tail_end);
                    assert!(step >= want - 1.0 && step <= want + 30.0, "{case}: the step's ms {step}, from the end of the tail to the text {want}");
                }
                Some(released) => {
                    let want = ms(released - tail_end);
                    assert!(load >= want - 1.0 && load <= want + 50.0, "{case}: load_ms {load}, the load ended {want} ms after the tail");
                }
            }
        }
    }

    /// AC31 to AC33: the dictation fell back to today's path: after run `after` the model got the whole clip only,
    /// the text is the whole clip's, and the step says why.
    fn fell_back(s: &Session, mac: &FakeMac, after: usize, reason: &str, case: &str) {
        let clip = clip_of(mac, 0);
        let l = mac.0.lock().unwrap();
        let later: Vec<usize> = l.clips[after.min(l.clips.len())..].iter().map(Vec::len).collect();
        assert!(l.clips.len() == after + 1 && l.clips[after] == clip, "{case}: after run {after}, the model got clips of {later:?} samples, want the whole clip of {} only", clip.len());
        assert_eq!(l.pasted, [named(&clip)], "{case}: the whole clip's text");
        let whole = l.runs[after].ms;
        drop(l);
        let (path, why, model_ms) = path(s);
        assert_eq!((path.as_deref(), why.as_deref()), (Some("whole"), Some(reason)), "{case}");
        let model_ms = model_ms.unwrap_or(-1.0);
        assert!(model_ms >= whole - 0.5 && model_ms <= whole + 30.0, "{case}: model_ms {model_ms}, the whole run took {whole}");
    }

    // AC31 (Q10)
    #[test]
    fn a_failed_chunk_sends_the_dictation_to_todays_path() {
        for (case, run) in [("the first chunk", 1), ("a middle chunk", 2), ("a chunk queued at the release", 2), ("the last chunk", 4)] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                (l.audio, l.run_fails) = (Some(talk(4, 0.0)), vec![run]);
                match case {
                    "a chunk queued at the release" => l.run_hold = Duration::from_millis(300),
                    "the last chunk" => {}
                    _ => l.check_hold = Duration::from_millis(20), // reads at a pace, so later pauses come after the failure
                }
            }
            s.run(Do::Start { clean: false });
            match case {
                "a chunk queued at the release" => until(&mac, "the first chunk to run", |l| !l.runs.is_empty()),
                "the last chunk" => until(&mac, "three chunks to run", |l| ran(l) == 3),
                _ => until(&mac, "the chunk to fail during the hold", |l| l.fired == 1),
            }
            all_read(&mac, 0);
            if case == "a chunk queued at the release" {
                assert_eq!(ran(&mac.0.lock().unwrap()), 0, "given: the failing chunk is still queued");
            }
            s.run(Do::Stop);
            ended(&mac);
            assert_eq!(mac.0.lock().unwrap().fired, 1, "{case}: given: the chunk failed");
            fell_back(&s, &mac, run, "chunk_failed", case);
        }
    }

    // AC32 (Q9)
    #[test]
    fn empty_chunks_with_speech_heard_take_todays_path() {
        for (case, run) in [("the first chunk", 1), ("a middle chunk", 2), ("the last chunk", 4), ("every chunk", 1)] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                l.audio = Some(talk(4, 0.0));
                if case == "every chunk" { l.chunks_empty = true } else { l.run_empty = vec![run] }
                if case != "the last chunk" {
                    l.check_hold = Duration::from_millis(20);
                }
            }
            s.run(Do::Start { clean: false });
            if case == "the last chunk" {
                until(&mac, "three chunks to run", |l| ran(l) == 3);
            } else {
                until(&mac, "a chunk to come back empty during the hold", |l| l.fired >= 1);
            }
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            fell_back(&s, &mac, run, "empty", case);
        }
    }

    // AC33 (A9)
    #[test]
    fn a_failed_speech_check_sends_the_dictation_to_todays_path() {
        for (case, read, rest) in [("the first read", Some(1), false), ("the third read", Some(3), false), ("the audio after the last read", None, true)] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                l.audio = Some(talk(4, 0.0));
                (l.read_fails, l.rest_check_fails) = (read.into_iter().collect(), rest);
            }
            s.run(Do::Start { clean: false });
            if rest {
                until(&mac, "three chunks to run", |l| ran(l) == 3);
            }
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            let whole = clip_of(&mac, 0).len();
            assert!(mac.0.lock().unwrap().fired >= 1, "{case}: given: the check failed");
            assert!(mac.0.lock().unwrap().checked.contains(&whole), "{case}: today's nothing-heard check on the whole clip");
            fell_back(&s, &mac, if rest { 3 } else { 0 }, "check_failed", case);
        }
    }

    // AC34
    #[test]
    fn todays_path_failing_after_a_fallback_fails_the_dictation() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_fails, l.check_hold) = (Some(talk(4, 0.0)), vec![1, 2], Duration::from_millis(20));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "the first chunk to fail", |l| l.fired == 1);
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let clip = clip_of(&mac, 0);
        let l = mac.0.lock().unwrap();
        assert!(l.clips.len() == 2 && l.clips[1] == clip, "given: the whole clip after the failed chunk: {} runs", l.clips.len());
        assert_eq!(l.shown.last(), Some(&error("Couldn’t add your words", "The model choked.")));
        assert!(l.pasted.is_empty());
        drop(l);
        assert_eq!(traces(&s)[0]["outcome"], "failed");
    }

    // AC63 (Q27)
    #[test]
    fn a_chunked_dictation_fails_loudly_as_today_when_the_speech_thread_or_the_mic_is_gone() {
        let stopped = error("Couldn’t add your words", STOPPED);
        // The speech thread gone: a chunk's run panics it.
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.panics) = (Some(talk(3, 0.0)), true);
        }
        s.run(Do::Start { clean: false });
        until(&mac, "a chunk to run during the hold", |l| !l.runs.is_empty());
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        assert_eq!(mac.shown().last(), Some(&stopped), "the speech thread gone");
        assert!(mac.0.lock().unwrap().pasted.is_empty());
        // A `finish` that doesn't return within `MIC_WAIT`. About 10 s: the limit is the app's own.
        let (s, mac, _tmp) = live_session();
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.finish_gate) = (Some(talk(3, 0.0)), Some(gate.clone()));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "two chunks to run during the hold", |l| ran(l) == 2);
        all_read(&mac, 0);
        s.run(Do::Stop);
        std::thread::sleep(MIC_WAIT + Duration::from_millis(500));
        drop(held);
        ended(&mac);
        assert_eq!(mac.shown().last(), Some(&stopped), "the mic didn't stop in time");
        assert!(mac.0.lock().unwrap().pasted.is_empty());
    }

    /// The faults of AC35, one at a time.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum ChunkFault {
        FirstFails,
        MiddleFails,
        QueuedFails,
        LastFails,
        MiddleEmpty,
        AllEmpty,
        FirstCheckFails,
        LaterCheckFails,
        RestCheckFails,
        MicFails,
    }

    /// `pasted` names every speech sample of `clip` once, in order: the whole clip's text, or every chunk's text.
    fn whole_or_every_chunk(clip: &[f32], pasted: &str) -> Result<(), String> {
        if pasted == named(clip) {
            return Ok(());
        }
        let mut spans = vec![];
        for word in pasted.split(' ').filter(|w| *w != "tail") {
            let (a, b) = word.strip_prefix('r').and_then(|w| w.split_once("to")).ok_or(format!("{word:?} isn't a chunk's text"))?;
            spans.push((a.parse::<usize>().map_err(|e| e.to_string())?, b.parse::<usize>().map_err(|e| e.to_string())?));
        }
        if spans.len() < 2 || spans.windows(2).any(|w| w[0].1 >= w[1].0) || spans.iter().any(|s| s.0 > s.1) {
            return Err(format!("not the whole clip's text, nor chunks in order: {pasted:?}"));
        }
        let missed = clip.iter().filter(|x| **x >= 1.0).map(|x| *x as usize - 1).find(|p| !spans.iter().any(|s| s.0 <= *p && *p <= s.1));
        missed.map_or(Ok(()), |p| Err(format!("speech at {p} is in no chunk's text: {pasted:?}")))
    }

    // AC35: the fault matrix of *Must never happen* 1, one fault at a time under each stop.
    #[test]
    fn no_fault_pastes_part_of_a_dictation() {
        use ChunkFault::*;
        let mic = "Couldn't open the microphone: no device";
        let mut failed = vec![];
        for fault in [FirstFails, MiddleFails, QueuedFails, LastFails, MiddleEmpty, AllEmpty, FirstCheckFails, LaterCheckFails, RestCheckFails, MicFails] {
            for how in [Stop::Hold, Stop::Locked, Stop::Menu] {
                let case = format!("{fault:?}, {how:?}");
                let (s, mac, _tmp) = live_session();
                {
                    let mut l = mac.0.lock().unwrap();
                    l.audio = Some(talk(4, 0.0));
                    let paced = Duration::from_millis(20);
                    match fault {
                        FirstFails => (l.run_fails, l.check_hold) = (vec![1], paced),
                        MiddleFails => (l.run_fails, l.check_hold) = (vec![2], paced),
                        QueuedFails => (l.run_fails, l.run_hold) = (vec![2], Duration::from_millis(200)),
                        LastFails => l.run_fails = vec![4],
                        MiddleEmpty => (l.run_empty, l.check_hold) = (vec![2], paced),
                        AllEmpty => (l.chunks_empty, l.check_hold) = (true, paced),
                        FirstCheckFails => l.read_fails = vec![1],
                        LaterCheckFails => l.read_fails = vec![12], // after the first cut, at the eighth read
                        RestCheckFails => l.rest_check_fails = true,
                        MicFails => l.mic_never_opened = Some(mic),
                    }
                }
                begin(&s, how);
                match fault {
                    MicFails => until(&mac, "the reader to ask for audio", |l| l.recs[0].tried >= 1),
                    QueuedFails => until(&mac, "the first chunk to run", |l| !l.runs.is_empty()),
                    LastFails | RestCheckFails => until(&mac, "three chunks to run", |l| ran(l) == 3),
                    _ => {}
                }
                if fault != MicFails {
                    all_read(&mac, 0);
                }
                let_go(&s, how);
                ended(&mac);
                let l = mac.0.lock().unwrap();
                let pasted = l.pasted.clone();
                if fault == MicFails {
                    if l.shown.last() != Some(&error("Couldn’t add your words", mic)) || !pasted.is_empty() {
                        failed.push(format!("{case}: showed {:?}, pasted {pasted:?}", l.shown.last()));
                    }
                    continue;
                }
                if l.fired == 0 {
                    failed.push(format!("{case}: given: the fault never happened"));
                    continue;
                }
                let clip = l.recs[0].clip.clone().unwrap_or_default();
                drop(l);
                match pasted.as_slice() {
                    [one] => {
                        if let Err(e) = whole_or_every_chunk(&clip, one) {
                            failed.push(format!("{case}: {e}"));
                        }
                    }
                    _ => failed.push(format!("{case}: pasted {pasted:?}, shown {:?}", mac.shown().last())),
                }
            }
        }
        assert!(failed.is_empty(), "{} of 30 cells fail:\n{}", failed.len(), failed.join("\n"));
    }

    // AC66 (Q35, A19)
    #[test]
    fn a_crash_in_the_reader_fails_the_dictation_loudly() {
        let mut failed = vec![];
        for (case, read, hold) in [("the first read", 1, false), ("the third read", 3, false), ("a read in progress at the stop", 9, true)] {
            for how in [Stop::Hold, Stop::Locked, Stop::Menu] {
                let case = format!("{case}, {how:?}");
                let (s, mac, _tmp) = live_session();
                {
                    let mut l = mac.0.lock().unwrap();
                    l.audio = Some(talk(4, 0.0));
                    l.read_panics = vec![read];
                    if hold {
                        l.check_hold = Duration::from_millis(50);
                    }
                }
                begin(&s, how);
                if hold {
                    until(&mac, "the ninth read's check", |l| l.in_read == Some(9));
                } else {
                    until(&mac, "the crash", |l| l.fired == 1);
                    std::thread::sleep(Duration::from_millis(30));
                }
                let_go(&s, how);
                ended(&mac);
                let l = mac.0.lock().unwrap();
                let clip = l.recs[0].clip.clone();
                let whole_ran = clip.as_ref().is_some_and(|c| l.clips.contains(c));
                // The first cut, at 3.3 s, comes at the eighth read: before the ninth read's crash, and after the others.
                let cut_after = if read == 9 { l.clips.iter().any(|c| c.len() != sec(3.3)) || l.clips.len() > 1 } else { !l.clips.is_empty() };
                let (last, pasted) = (l.shown.last().cloned(), l.pasted.clone());
                drop(l);
                if last != Some(error("Couldn’t add your words", "check crashed")) || !pasted.is_empty() || whole_ran || cut_after {
                    failed.push(format!("{case}: showed {last:?}, pasted {pasted:?}, the whole clip ran {whole_ran}, a chunk cut after the crash {cut_after}"));
                    continue;
                }
                let t = traces(&s);
                let settings: Vec<String> = s.db.lock().unwrap().prepare("SELECT coalesce(settings, '') FROM step").unwrap()
                    .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
                if t.len() != 1 || t[0]["outcome"] != "failed" || settings.iter().any(|x| x.contains("reader_failed")) {
                    failed.push(format!("{case}: traces {t:?}, step settings {settings:?}"));
                }
            }
        }
        assert!(failed.is_empty(), "{} of 9 cells fail:\n{}", failed.len(), failed.join("\n"));
    }

    // AC36
    #[test]
    fn esc_discard_or_drop_stops_every_queued_chunk() {
        for d in [Do::Cancel, Do::Discard, Do::Drop] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                (l.audio, l.run_hold) = (Some(talk(5, 0.0)), Duration::from_millis(200));
            }
            s.run(Do::Start { clean: false });
            until(&mac, "the first chunk to run", |l| !l.runs.is_empty());
            all_read(&mac, 0);
            {
                let l = mac.0.lock().unwrap();
                assert!(ran(&l) == 0 && !l.lines.is_empty(), "{d:?}: given: a chunk runs, three wait behind it, and the reader sends lines");
            }
            s.run(d);
            let ended = Instant::now();
            std::thread::sleep(Duration::from_millis(900));
            let l = mac.0.lock().unwrap();
            assert_eq!(l.runs.len(), 1, "{d:?}: a queued chunk ran");
            assert!(l.lines.iter().all(|x| x.3 <= ended), "{d:?}: a lines event after the end");
            assert!(l.pasted.is_empty(), "{d:?}");
            drop(l);
            assert!(traces(&s).is_empty(), "{d:?}");
        }
    }

    // AC37
    #[test]
    fn a_chunk_running_at_esc_is_thrown_away() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_hold) = (Some(talk(2, 0.0)), Duration::from_millis(200));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "the chunk to run", |l| !l.runs.is_empty());
        all_read(&mac, 0);
        assert_eq!(ran(&mac.0.lock().unwrap()), 0, "given: the chunk is running at Esc");
        s.run(Do::Cancel);
        until(&mac, "the chunk's run to end", |l| ran(l) == 1);
        std::thread::sleep(Duration::from_millis(300));
        let l = mac.0.lock().unwrap();
        assert!(!l.lines.iter().any(|x| x.1.contains(&said(0, 0))), "its text reached a lines event: {:?}", l.lines);
        assert!(l.pasted.is_empty());
    }

    // AC38
    #[test]
    fn a_second_dictation_never_gets_the_firsts_chunks_or_lines() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audios, l.run_hold) = ([talk(4, 0.0), talk(3, 1e6)].into(), Duration::from_millis(150));
        }
        s.run(Do::Start { clean: false });
        all_read(&mac, 0);
        s.run(Do::Stop);
        let stopped = Instant::now();
        std::thread::sleep(Duration::from_millis(400)); // its tail is over
        assert!(ran(&mac.0.lock().unwrap()) < 4, "given: the first still has chunks queued");
        s.run(Do::Start { clean: false });
        all_read(&mac, 1);
        s.run(Do::Stop);
        until(&mac, "both pastes", |l| l.pasted.len() == 2);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.pasted, [said_all(4, 0), said_all(3, 1_000_000)]);
        let (first, second) = (l.ids[0], l.ids[1]);
        assert_ne!(first, second, "given: two dictations, two ids");
        assert!(l.lines.iter().any(|x| x.0 == first) && l.lines.iter().any(|x| x.0 == second), "given: lines for both: {:?}", l.lines);
        // The second's speech samples start at 1 000 000, so its texts name positions from there.
        let whose = |text: &str| text.strip_prefix('r').and_then(|w| w.split_once("to")).and_then(|(a, _)| a.parse::<usize>().ok()).map(|a| if a >= 1_000_000 { second } else { first });
        for (id, lines, _, at) in &l.lines {
            assert!(*id == first || *id == second, "a lines event for no dictation: {id}");
            assert!(lines.iter().all(|t| whose(t) == Some(*id)), "lines of id {id} list another dictation's chunks: {lines:?}");
            assert!(*id != first || *at <= stopped, "a lines event of the first after its stop");
        }
    }

    // AC39
    #[test]
    fn a_mic_that_fails_to_start_queues_no_chunk_and_fails_at_release() {
        let (s, mac, _tmp) = live_session();
        let e = "Couldn't open the microphone: no device";
        mac.0.lock().unwrap().mic_never_opened = Some(e);
        s.run(Do::Start { clean: false });
        until(&mac, "the reader to ask for audio", |l| l.recs[0].tried >= 1);
        std::thread::sleep(Duration::from_millis(20));
        s.run(Do::Stop);
        ended(&mac);
        assert_eq!(mac.shown().last(), Some(&error("Couldn’t add your words", e)));
        let l = mac.0.lock().unwrap();
        assert!(l.clips.is_empty() && l.pasted.is_empty());
    }

    /// AC40: what can change the dictation slot during a dictation.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Swap {
        Pick,
        Delete,
        Unload,
        Download,
    }

    /// AC40: the loads and frees of models in the log from `from` to `to`.
    fn slot_changes(mac: &FakeMac, from: Instant, to: Instant) -> Vec<String> {
        let l = mac.0.lock().unwrap();
        l.at.iter().filter(|(w, t)| (w.starts_with("load ") || w.starts_with("free ")) && *t > from && *t < to).map(|(w, _)| w.clone()).collect()
    }

    // AC40 (Q19)
    #[test]
    fn the_pinned_model_is_neither_freed_nor_swapped_until_the_dictation_ends() {
        let mut failed = vec![];
        for swap in [Swap::Pick, Swap::Delete, Swap::Unload, Swap::Download] {
            for released in [false, true] {
                let case = format!("{swap:?} {}", if released { "after the release, chunks queued" } else { "during the hold" });
                let (s, mac, tmp) = live_session();
                let pressed = Instant::now();
                if swap == Swap::Unload {
                    unload_after(&s, 60); // 60 ms here
                }
                {
                    let mut l = mac.0.lock().unwrap();
                    (l.audio, l.run_hold, l.check_files) = (Some(talk(4, 0.0)), Duration::from_millis(60), true);
                }
                s.run(Do::Start { clean: false });
                until(&mac, "the first chunk to run", |l| !l.runs.is_empty());
                let loaded = mac.when(&format!("load {GGUF}"), pressed).unwrap();
                if released {
                    all_read(&mac, 0);
                    s.run(Do::Stop);
                }
                match swap {
                    Swap::Pick => {
                        pick(&s, &mac, APPLE);
                        s.preload(); // as `model_select` does
                    }
                    Swap::Delete => delete_gguf(&s, &tmp),
                    Swap::Unload => {
                        s.schedule_unload();
                        std::thread::sleep(Duration::from_millis(100)); // it runs out
                    }
                    Swap::Download => {
                        pick(&s, &mac, WHISPER); // picked before it's on disk, then its download ends
                        whisper(&tmp);
                        s.downloaded(WHISPER);
                    }
                }
                if !released {
                    std::thread::sleep(Duration::from_millis(50));
                    all_read(&mac, 0);
                    s.run(Do::Stop);
                }
                ended(&mac);
                let Some(pasted) = mac.when(&format!("paste {}", said_all(4, 0)), loaded) else {
                    failed.push(format!("{case}: pasted {:?}, shown {:?}", mac.0.lock().unwrap().pasted, mac.shown().last()));
                    continue;
                };
                std::thread::sleep(Duration::from_millis(300)); // the pick loads after the end
                let runs = mac.0.lock().unwrap().runs.clone();
                if runs.iter().any(|r| r.model != GGUF) || runs.len() != 4 {
                    failed.push(format!("{case}: runs on {:?}", runs.iter().map(|r| r.model.as_str()).collect::<Vec<_>>()));
                }
                if traces(&s)[0]["model"] != GGUF {
                    failed.push(format!("{case}: the trace's model {}", traces(&s)[0]["model"]));
                }
                let during = slot_changes(&mac, loaded, pasted);
                if !during.is_empty() {
                    failed.push(format!("{case}: during the dictation: {during:?}"));
                }
                let after: Vec<String> = slot_changes(&mac, pasted, Instant::now()).into_iter().filter(|w| w.starts_with("load ")).collect();
                let want = match swap {
                    Swap::Pick | Swap::Delete => vec![format!("load {APPLE}")],
                    Swap::Download => vec![format!("load {WHISPER}")],
                    Swap::Unload => vec![],
                };
                if after != want {
                    failed.push(format!("{case}: after the end loaded {after:?}, want {want:?}"));
                }
            }
        }
        // A preload queued before the press, behind a held job, that runs during the dictation.
        {
            let case = "a preload queued before the press";
            let (s, mac, _tmp) = live_session();
            mac.0.lock().unwrap().audio = Some(talk(3, 0.0));
            let gate = Arc::new(Mutex::new(()));
            let held = gate.lock().unwrap();
            let g = gate.clone();
            s.on_speech_later(move || drop(g.lock()));
            s.preload();
            let pressed = Instant::now();
            s.run(Do::Start { clean: false });
            pick(&s, &mac, APPLE); // the preload, when it runs, finds another pick
            drop(held);
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            let pasted = mac.when(&format!("paste {}", said_all(3, 0)), pressed);
            std::thread::sleep(Duration::from_millis(300));
            let runs = mac.0.lock().unwrap().runs.clone();
            match pasted {
                None => failed.push(format!("{case}: pasted {:?}", mac.0.lock().unwrap().pasted)),
                Some(pasted) => {
                    let during = slot_changes(&mac, pressed, pasted);
                    if during != [format!("load {GGUF}")] || runs.iter().any(|r| r.model != GGUF) {
                        failed.push(format!("{case}: during the dictation {during:?}, runs {:?}", runs.iter().map(|r| r.model.as_str()).collect::<Vec<_>>()));
                    }
                    let after: Vec<String> = slot_changes(&mac, pasted, Instant::now()).into_iter().filter(|w| w.starts_with("load ")).collect();
                    if after != [format!("load {APPLE}")] {
                        failed.push(format!("{case}: after the end loaded {after:?}"));
                    }
                }
            }
        }
        // A delete with no other model to take over: the dictation still pastes.
        {
            let case = "a delete with no model to take over";
            let (s, mac, tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                (l.audio, l.speech, l.check_files) = (Some(talk(3, 0.0)), System::default(), true); // Apple Speech can't
            }
            let pressed = Instant::now();
            s.run(Do::Start { clean: false });
            until(&mac, "the first chunk to run", |l| ran(l) == 1);
            let loaded = mac.when(&format!("load {GGUF}"), pressed).unwrap();
            delete_gguf(&s, &tmp);
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            std::thread::sleep(Duration::from_millis(300));
            let l = mac.0.lock().unwrap();
            if l.pasted != [said_all(3, 0)] || l.runs.iter().any(|r| r.model != GGUF) {
                failed.push(format!("{case}: pasted {:?}, shown {:?}", l.pasted, l.shown.last()));
            }
            drop(l);
            let changes = slot_changes(&mac, loaded, Instant::now());
            if changes.iter().any(|w| w.starts_with("load ")) {
                failed.push(format!("{case}: loaded {changes:?}"));
            }
        }
        assert!(failed.is_empty(), "{} cases fail:\n{}", failed.len(), failed.join("\n"));
    }

    // AC41 (Q30)
    #[test]
    fn a_pinned_model_that_cant_load_again_fails_the_dictation_with_the_load_error() {
        let (s, mac, _tmp) = live_session();
        let broken = "Couldn't load Parakeet TDT v3: broken";
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_fails, l.then_load_fails, l.check_hold) = (Some(talk(4, 0.0)), vec![1], Some(broken), Duration::from_millis(20));
        }
        s.run(Do::Start { clean: false });
        until(&mac, "the first chunk to fail", |l| l.fired == 1);
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        assert_eq!(mac.shown().last(), Some(&error("Couldn’t add your words", broken)));
        assert!(mac.0.lock().unwrap().pasted.is_empty());
    }

    // AC64 (Q30)
    #[test]
    fn a_pinned_model_deleted_before_it_loads_fails_the_dictation_with_the_load_error() {
        let (s, mac, tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.check_files) = (Some(talk(3, 0.0)), true);
        }
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        let g = gate.clone();
        s.on_speech_later(move || drop(g.lock())); // the press's load waits behind this
        let pressed = Instant::now();
        s.run(Do::Start { clean: false });
        delete_gguf(&s, &tmp);
        all_read(&mac, 0);
        s.run(Do::Stop);
        std::thread::sleep(Duration::from_millis(400)); // the tail is over
        drop(held);
        ended(&mac);
        let gone = "Couldn't load Parakeet TDT v3: its files are gone";
        assert_eq!(mac.shown().last(), Some(&error("Couldn’t add your words", gone)));
        let shown_at = mac.when("show Error", pressed).unwrap();
        let l = mac.0.lock().unwrap();
        assert!(l.pasted.is_empty());
        assert!(l.runs.is_empty(), "a model ran: {:?}", l.runs);
        assert!(!l.at.iter().any(|(w, t)| w.starts_with("load ") && *t < shown_at), "a model loaded");
        drop(l);
        let t = traces(&s);
        assert_eq!((t[0]["outcome"].as_str(), t[0]["model"].as_str()), (Some("failed"), Some(GGUF)));
    }

    // AC61 (Q26)
    #[test]
    fn a_second_dictation_on_another_model_waits_for_the_firsts_model() {
        for on in [true, false] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                (l.audios, l.run_hold) = ([talk(4, 0.0), talk(2, 1e6)].into(), Duration::from_millis(150));
            }
            s.run(Do::Start { clean: false });
            all_read(&mac, 0);
            s.run(Do::Stop);
            std::thread::sleep(Duration::from_millis(400)); // its tail is over, its chunks still queued
            assert!(ran(&mac.0.lock().unwrap()) < 4, "switch {on}: given: the first still has chunks queued");
            pick(&s, &mac, APPLE);
            s.preload(); // as `model_select` does
            switch(&s, on);
            s.run(Do::Start { clean: false });
            std::thread::sleep(Duration::from_millis(50));
            s.run(Do::Stop);
            until(&mac, "both pastes", |l| l.pasted.len() == 2);
            let l = mac.0.lock().unwrap();
            assert_eq!(l.pasted, [said_all(4, 0), "r1000000to1105599".to_string()], "switch {on}");
            let firsts: Vec<&Run> = l.runs.iter().zip(&l.clips).filter(|(_, c)| c.iter().any(|x| *x >= 1.0 && *x < 1e6)).map(|(r, _)| r).collect();
            let seconds: Vec<&Run> = l.runs.iter().zip(&l.clips).filter(|(_, c)| c.iter().any(|x| *x >= 1e6)).map(|(r, _)| r).collect();
            assert!(firsts.len() == 4 && firsts.iter().all(|r| r.model == GGUF), "switch {on}: the first's runs {firsts:?}");
            assert!(!seconds.is_empty() && seconds.iter().all(|r| r.model == APPLE), "switch {on}: the second's runs {seconds:?}");
            let first_done = firsts.iter().filter_map(|r| r.end).max().unwrap();
            let load = l.at.iter().find(|(w, _)| *w == format!("load {APPLE}")).map(|(_, t)| *t).unwrap();
            assert!(load >= first_done, "switch {on}: Apple Speech loaded before the first's release job ended");
        }
    }

    // AC42 (A12)
    #[test]
    fn a_meeting_chunk_on_another_model_never_swaps_the_pinned_model_out() {
        let (s, mac, _tmp) = live_session();
        mac.0.lock().unwrap().audio = Some(talk(3, 0.0));
        s.run(Do::Start { clean: false });
        until(&mac, "the first chunk to run", |l| ran(l) == 1);
        pick(&s, &mac, APPLE); // meeting notes follow voice typing's pick
        crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None).unwrap();
        let dictation = s.transcriber.lock().unwrap().as_ref().map(|(id, ..)| id.clone());
        let meeting = s.meeting_transcriber.lock().unwrap().as_ref().map(|(id, ..)| id.clone());
        assert_eq!((dictation.as_deref(), meeting.as_deref()), (Some(GGUF), Some(APPLE)));
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.pasted, [said_all(3, 0)]);
        let ours = l.runs.iter().zip(&l.clips).filter(|(_, c)| c.iter().any(|x| *x >= 1.0)).map(|(r, _)| r.model.as_str()).collect::<Vec<_>>();
        assert_eq!(ours, [GGUF; 3]);
    }

    // AC43 (A5)
    #[test]
    fn every_chunk_gets_the_words_to_remember() {
        let (s, mac, _tmp) = live_session();
        mac.0.lock().unwrap().audio = Some(talk(4, 0.0));
        let words = |spelling: &str| {
            let db = s.db.lock().unwrap();
            let mut w = rules::load(&db).unwrap();
            w.words = vec![rules::Word { spelling: spelling.into(), heard: None }];
            rules::save(&db, &w).unwrap();
        };
        words("Postgres");
        s.run(Do::Start { clean: false });
        until(&mac, "the first chunk to run", |l| ran(l) == 1);
        words("Kubernetes"); // after the press: not this dictation's
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        assert_eq!(l.runs.len(), 4, "given: three chunks and the last");
        let biases: Vec<Option<&str>> = l.runs.iter().map(|r| r.bias.as_deref()).collect();
        assert_eq!(biases, [Some("Postgres"); 4]);
    }

    // AC44 (Q28)
    #[test]
    fn listening_carries_the_dictations_id() {
        let (s, mac, _tmp) = live_session();
        mac.0.lock().unwrap().audio = Some(talk(2, 0.0));
        s.run(Do::Start { clean: false });
        all_read(&mac, 0);
        s.run(Do::Stop);
        ended(&mac);
        switch(&s, false); // today's path
        mac.0.lock().unwrap().shown.clear();
        s.run(Do::Start { clean: false });
        std::thread::sleep(Duration::from_millis(30));
        s.run(Do::Stop);
        ended(&mac);
        let started: Vec<i64> = s.db.lock().unwrap().prepare("SELECT started FROM trace ORDER BY id").unwrap()
            .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(mac.0.lock().unwrap().ids, started, "one Listening a dictation, its id the trace's started");
        // A discard followed at once by a press, as close together as a test can get them: the same millisecond.
        for _ in 0..20 {
            s.run(Do::Start { clean: false });
            s.run(Do::Discard);
        }
        let ids = mac.0.lock().unwrap().ids.clone();
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "two dictations share an id: {ids:?}");
    }

    // AC45
    #[test]
    fn the_lines_event_sends_the_last_three_chunk_texts() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            (l.audio, l.run_words) = (Some(talk(6, 0.0)), vec!["a", "b", "c", "d", "e"]);
        }
        s.run(Do::Start { clean: false });
        until(&mac, "the lines c, d and e", |l| l.lines.last().is_some_and(|x| x.1 == ["c", "d", "e"]));
        s.run(Do::Stop);
        ended(&mac);
        let l = mac.0.lock().unwrap();
        let letters = ["a", "b", "c", "d", "e"].map(String::from);
        for (id, lines, ..) in &l.lines {
            assert_eq!(*id, l.ids[0], "the dictation's id");
            let k = lines.first().map_or(0, |f| letters.iter().position(|x| x == f).unwrap_or(9));
            assert!(lines.len() <= 3 && letters.get(k..k + lines.len()) == Some(&lines[..]), "not the last texts, oldest first: {lines:?}");
        }
        assert_eq!(l.pasted, ["a b c d e r288000to335999"]);
    }

    // AC46
    #[test]
    fn more_says_whether_speech_still_waits_for_its_text() {
        let (s, mac, _tmp) = live_session();
        {
            let mut l = mac.0.lock().unwrap();
            // Reads at a pace, so a chunk's text comes back before the next speech is read.
            (l.audio, l.check_hold) = (Some(voiced(&[(0.0, 3.0), (8.0, 11.0)], 16.0, 0.0)), Duration::from_millis(20));
        }
        s.run(Do::Start { clean: false });
        all_read(&mac, 0);
        until(&mac, "the second chunk's text", |l| l.lines.last().is_some_and(|x| x.1.len() == 2));
        std::thread::sleep(Duration::from_millis(30));
        s.run(Do::Stop);
        let stopped = Instant::now();
        ended(&mac);
        let l = mac.0.lock().unwrap();
        let (one, two) = ("r0to47999".to_string(), "r128000to175999".to_string());
        let sent: Vec<(Vec<String>, bool)> = l.lines.iter().map(|x| (x.1.clone(), x.2)).collect();
        assert_eq!(sent, [(vec![], true), (vec![one.clone()], false), (vec![one.clone()], true), (vec![one, two], false)]);
        assert!(l.lines.iter().all(|x| x.3 <= stopped), "a lines event after the stop");
    }

    // AC65 (Q31)
    #[test]
    fn no_lines_event_after_a_failure() {
        for case in ["a chunk fails", "a chunk comes back empty", "the speech check fails"] {
            let (s, mac, _tmp) = live_session();
            {
                let mut l = mac.0.lock().unwrap();
                (l.audio, l.check_hold) = (Some(talk(4, 0.0)), Duration::from_millis(20));
                match case {
                    "a chunk fails" => l.run_fails = vec![1],
                    "a chunk comes back empty" => l.run_empty = vec![1],
                    _ => l.read_fails = vec![10],
                }
            }
            s.run(Do::Start { clean: false });
            until(&mac, "the failure", |l| l.fired == 1);
            all_read(&mac, 0);
            s.run(Do::Stop);
            ended(&mac);
            let l = mac.0.lock().unwrap();
            let failed = l.at.iter().find(|(w, _)| w.ends_with(" failed") || w.ends_with(" empty")).map(|(_, t)| *t).unwrap();
            let next_read = l.at.iter().find(|(w, t)| w.starts_with("read ") && *t > failed).map(|(_, t)| *t).expect("given: reads after the failure");
            assert!(l.lines.iter().any(|x| x.3 < failed), "{case}: given: lines events before the failure");
            let late: Vec<_> = l.lines.iter().filter(|x| x.3 >= next_read).map(|x| (&x.1, x.2)).collect();
            assert!(late.is_empty(), "{case}: lines events from reads after the failure: {late:?}");
        }
    }
}
