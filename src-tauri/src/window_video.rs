//! A meeting's window video: which windows the call's app has, and recording one of them to an MP4 through the Swift
//! bridge (`swift/Sources/MynaSwift/WindowVideo.swift`). It never touches the meeting's audio.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn myna_windows(bundle: *const c_char) -> *mut c_char;
    fn myna_window_video_start(path: *const c_char, at_ms: isize) -> *mut c_char;
    fn myna_window_video_point(window: u32) -> *mut c_char;
    fn myna_window_video_state() -> *mut c_char;
    fn myna_window_video_stop(at_ms: isize) -> *mut c_char;
    fn free(p: *mut c_void);
}

/// A window to pick from.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u32,
    pub title: String,
    /// A JPEG data URL, for picking only: it's never saved. None when macOS has no picture, as while it's minimised.
    pub preview: Option<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    /// Nothing is being captured.
    Off,
    Recording,
    /// The window can't be seen (covered or minimised), so its picture stands still.
    Paused,
    Closed,
    /// macOS ended the capture (sleep, a display gone): point it again.
    Lost { error: String },
    /// The file can't be written, or the user stopped the capture from the menu bar.
    Failed { error: String },
}

/// The bridge's answer: `{"error": "…"}`, or what was asked for.
fn answer<T: DeserializeOwned>(json: &str) -> Result<T, String> {
    #[derive(Deserialize)]
    struct Failed {
        error: String,
    }
    // Read first as `T`: a failed `State` has an error in it too.
    serde_json::from_str(json).map_err(|e| serde_json::from_str::<Failed>(json).map_or(format!("The window video answered oddly: {e}"), |f| f.error))
}

/// Takes the string over from the bridge.
fn take<T: DeserializeOwned>(p: *mut c_char) -> Result<T, String> {
    let json = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    answer(&json)
}

/// `{}`, and nothing else: an error must not pass for it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Done {}

/// What records windows: the Swift bridge, or a fake in tests.
pub trait Camera: Send {
    /// Whether macOS lets Myna record the screen.
    fn allowed(&self) -> bool;
    /// The windows of the app `bundle`, the ones on screen first. Takes a few hundred ms.
    fn windows(&self, bundle: &str) -> Result<Vec<Window>, String>;
    /// Starts the file, black until `point`. `at_ms` is how far into the meeting this is.
    fn start(&self, file: &Path, at_ms: i64) -> Result<(), String>;
    /// Records this window from now on; none records nothing, and the last picture stays.
    fn point(&self, window: Option<u32>) -> Result<(), String>;
    /// Asked for about twice a second: that also keeps a resized window centred.
    fn state(&self) -> Result<State, String>;
    /// Closes the file; the video lasts until `at_ms` into the meeting.
    fn stop(&self, at_ms: i64) -> Result<(), String>;
    /// The bytes free where `file` goes; none when that can't be read.
    fn room(&self, file: &Path) -> Option<u64>;
}

pub struct Bridge;

impl Camera for Bridge {
    fn allowed(&self) -> bool {
        crate::permissions::screen()
    }

    fn windows(&self, bundle: &str) -> Result<Vec<Window>, String> {
        #[derive(Deserialize)]
        struct Found {
            windows: Vec<Window>,
        }
        let bundle = CString::new(bundle).map_err(|e| e.to_string())?;
        take::<Found>(unsafe { myna_windows(bundle.as_ptr()) }).map(|f| f.windows)
    }

    fn start(&self, file: &Path, at_ms: i64) -> Result<(), String> {
        let file = CString::new(file.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        take::<Done>(unsafe { myna_window_video_start(file.as_ptr(), at_ms as isize) }).map(|_| ())
    }

    fn point(&self, window: Option<u32>) -> Result<(), String> {
        take::<Done>(unsafe { myna_window_video_point(window.unwrap_or(0)) }).map(|_| ())
    }

    fn state(&self) -> Result<State, String> {
        take(unsafe { myna_window_video_state() })
    }

    fn stop(&self, at_ms: i64) -> Result<(), String> {
        take::<Done>(unsafe { myna_window_video_stop(at_ms as isize) }).map(|_| ())
    }

    fn room(&self, file: &Path) -> Option<u64> {
        let dir = CString::new(file.parent()?.to_string_lossy().as_bytes()).ok()?;
        let mut s = std::mem::MaybeUninit::<libc::statvfs>::uninit();
        // SAFETY: `s` is read only once statvfs says it filled it in.
        (unsafe { libc::statvfs(dir.as_ptr(), s.as_mut_ptr()) } == 0).then(|| unsafe { s.assume_init() }).map(|s| s.f_bavail as u64 * s.f_frsize)
    }
}

/// The video's file in a meeting's folder.
pub const FILE: &str = "window.mp4";
/// Below this the video stops, so the audio keeps its room.
const ROOM: u64 = 2_000_000_000;
/// Between two looks for a window while the app has none.
const LOOK: Duration = Duration::from_secs(2);
/// A capture macOS ended is started again this many times in a row.
const TRIES: u32 = 3;

/// The meeting recording now.
#[derive(Clone, Debug)]
pub struct Meeting {
    pub id: i64,
    pub file: PathBuf,
    /// The meeting's 0:00, on the clock the transcript uses.
    pub origin: Instant,
    /// Paused, or waiting on the call-ended question: nothing is recorded.
    pub held: bool,
    /// The call is over and the recording goes on with only the mic.
    pub over: bool,
}

/// What the pill says about the video.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Status {
    None,
    /// The app has several windows, and none is picked yet.
    Pick,
    Recording,
    Paused,
    /// Screen Recording isn't allowed.
    Denied,
    Failed { error: String },
}

/// What the watcher wants shown.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    Status(Status),
    /// Show the picker with these windows.
    Ask(Vec<Window>),
    /// The picker goes away.
    Close,
}

struct Rec {
    meeting: Meeting,
    app: Option<String>,
    window: Option<u32>,
    /// The file was started.
    started: bool,
    /// The window is being captured now.
    live: bool,
    /// The picker was shown for this app, so it isn't shown again by itself.
    asked: bool,
    /// The picker is on screen now.
    open: bool,
    /// Only the user picks from here: the recorded window closed, or they asked to change it.
    by_hand: bool,
    /// The user asked to change the window.
    change: bool,
    /// No video for the rest of this meeting.
    done: bool,
    tries: u32,
    looked: Option<Instant>,
}

/// Follows each recording with its video. Polled on its own thread, so a slow capture never holds up the audio.
pub struct Video {
    camera: Box<dyn Camera>,
    rec: Option<Rec>,
    status: Status,
    /// A dictation is running: the pill is busy with it.
    pub dictating: bool,
}

impl Video {
    pub fn new(camera: Box<dyn Camera>) -> Video {
        Video { camera, rec: None, status: Status::None, dictating: false }
    }

    /// One poll. `on` is the setting; `app` is the bundle of the call app being recorded, once known.
    pub fn poll(&mut self, meeting: Option<Meeting>, on: bool, app: Option<String>) -> Vec<Do> {
        let mut out = vec![];
        if self.rec.as_ref().map(|r| r.meeting.id) != meeting.as_ref().map(|m| m.id) {
            if self.rec.is_some() {
                self.finish(Status::None, &mut out);
            }
            // Switched on during a meeting, it starts with the next one.
            self.rec = meeting.clone().map(|meeting| Rec { meeting, app: None, window: None, started: false, live: false, asked: false, open: false, by_hand: false, change: false, done: !on, tries: 0, looked: None });
        }
        let (Some(m), Some(r)) = (meeting, self.rec.as_mut()) else { return out };
        if r.done {
            return out;
        }
        r.meeting = m;
        if !on || r.meeting.over {
            self.finish(Status::None, &mut out);
            return out;
        }
        if app.is_some() && app != r.app {
            // A start by hand only guessed the app, or had none yet.
            if std::mem::take(&mut r.live) {
                let _ = self.camera.point(None);
            }
            if r.asked {
                out.push(Do::Close);
            }
            (r.app, r.window, r.asked, r.by_hand, r.looked) = (app, None, false, false, None);
        }
        let Some(app) = r.app.clone() else { return out }; // no call app: only audio
        if !self.camera.allowed() {
            self.say(Status::Denied, &mut out);
            return out;
        }
        // The pill is asking about the call or dictating: the picker steps aside, and is asked again after.
        if (r.meeting.held || self.dictating) && std::mem::take(&mut r.open) {
            (r.asked, r.looked) = (false, None);
            out.push(Do::Close);
        }
        if r.meeting.held {
            if std::mem::take(&mut r.live) {
                let _ = self.camera.point(None);
            }
            return out;
        }
        let look = r.window.is_none() && !r.asked && r.looked.is_none_or(|t| t.elapsed() >= LOOK);
        if (look || r.change) && !self.dictating {
            r.looked = Some(Instant::now());
            match self.camera.windows(&app) {
                Ok(found) if found.is_empty() => {}
                Ok(found) if found.len() == 1 && !r.by_hand && !r.change => r.window = Some(found[0].id),
                Ok(found) => {
                    (r.asked, r.open, r.change) = (true, true, false);
                    out.push(Do::Ask(found));
                }
                Err(e) => eprintln!("window video: can't list the windows: {e}"),
            }
        }
        let Some(window) = r.window else {
            let status = if r.asked { Status::Pick } else { Status::None };
            self.say(status, &mut out);
            return out;
        };
        let at = r.meeting.origin.elapsed().as_millis() as i64;
        if !r.live {
            if self.camera.room(&r.meeting.file).is_some_and(|free| free < ROOM) {
                self.finish(Status::Failed { error: "The disk is almost full.".into() }, &mut out);
                return out;
            }
            if !r.started {
                if let Err(error) = self.camera.start(&r.meeting.file, at) {
                    self.finish(Status::Failed { error }, &mut out);
                    return out;
                }
                r.started = true;
            }
            if let Err(e) = self.camera.point(Some(window)) {
                eprintln!("window video: {e}");
                self.gone();
                return out;
            }
            r.live = true;
        }
        match self.camera.state() {
            Ok(State::Recording) => {
                r.tries = 0;
                self.say(Status::Recording, &mut out);
            }
            Ok(State::Paused) => self.say(Status::Paused, &mut out),
            Ok(State::Closed) => self.gone(),
            Ok(State::Lost { .. }) if r.tries < TRIES => (r.live, r.tries) = (false, r.tries + 1),
            Ok(State::Lost { error } | State::Failed { error }) | Err(error) => self.finish(Status::Failed { error }, &mut out),
            Ok(State::Off) => r.live = false,
        }
        if self.rec.as_ref().is_some_and(|r| r.live && self.camera.room(&r.meeting.file).is_some_and(|free| free < ROOM)) {
            self.finish(Status::Failed { error: "The disk is almost full.".into() }, &mut out);
        }
        out
    }

    /// The recorded window is gone: the next poll asks which one to go on with, since any other may be private.
    fn gone(&mut self) {
        let _ = self.camera.point(None);
        if let Some(r) = &mut self.rec {
            (r.window, r.live, r.asked, r.by_hand, r.looked) = (None, false, false, true, None);
        }
    }

    /// The user picked `window`, or no video for the rest of this meeting.
    pub fn pick(&mut self, window: Option<u32>) -> Vec<Do> {
        let mut out = vec![];
        match (window, self.rec.as_mut().filter(|r| !r.done)) {
            (Some(w), Some(r)) => {
                if r.window != Some(w) {
                    (r.window, r.live) = (Some(w), false);
                }
                (r.asked, r.open) = (true, false);
                out.push(Do::Close);
            }
            (None, Some(_)) => self.finish(Status::None, &mut out),
            (_, None) => out.push(Do::Close), // the meeting ended meanwhile
        }
        out
    }

    /// The picker put away with nothing picked: the pill's window button brings it back.
    pub fn later(&mut self) {
        if let Some(r) = &mut self.rec {
            r.open = false;
        }
    }

    /// The picker again, from the pill: to pick a window or change it.
    pub fn change(&mut self) {
        if let Some(r) = &mut self.rec {
            r.change = true;
        }
    }

    /// Closes the file. Myna is quitting, or the meeting or its video is over.
    pub fn close(&mut self) {
        let Some(r) = self.rec.as_mut() else { return };
        r.done = true;
        if std::mem::take(&mut r.started)
            && let Err(e) = self.camera.stop(r.meeting.origin.elapsed().as_millis() as i64)
        {
            eprintln!("window video: couldn't close the file: {e}"); // what was written every 10 s may still play
        }
        r.live = false;
    }

    fn finish(&mut self, status: Status, out: &mut Vec<Do>) {
        self.close();
        out.push(Do::Close);
        self.say(status, out);
    }

    fn say(&mut self, status: Status, out: &mut Vec<Do>) {
        if status != self.status {
            self.status = status.clone();
            out.push(Do::Status(status));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct World {
        denied: bool,
        windows: Vec<Window>,
        state: Option<State>,
        free: Option<u64>,
        /// A window `point` refuses.
        closed: Option<u32>,
        said: Vec<String>,
    }

    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<World>>);

    impl Camera for Fake {
        fn allowed(&self) -> bool {
            !self.0.lock().unwrap().denied
        }
        fn windows(&self, bundle: &str) -> Result<Vec<Window>, String> {
            let mut w = self.0.lock().unwrap();
            w.said.push(format!("windows {bundle}"));
            Ok(w.windows.clone())
        }
        fn start(&self, _: &Path, _: i64) -> Result<(), String> {
            self.0.lock().unwrap().said.push("start".into());
            Ok(())
        }
        fn point(&self, window: Option<u32>) -> Result<(), String> {
            let mut w = self.0.lock().unwrap();
            w.said.push(format!("point {}", window.unwrap_or(0)));
            if window.is_some() && window == w.closed { Err("That window is closed.".into()) } else { Ok(()) }
        }
        fn state(&self) -> Result<State, String> {
            Ok(self.0.lock().unwrap().state.clone().unwrap_or(State::Recording))
        }
        fn stop(&self, _: i64) -> Result<(), String> {
            self.0.lock().unwrap().said.push("stop".into());
            Ok(())
        }
        fn room(&self, _: &Path) -> Option<u64> {
            self.0.lock().unwrap().free
        }
    }

    impl Fake {
        fn with(ids: &[u32]) -> (Fake, Video) {
            let f = Fake::default();
            f.0.lock().unwrap().windows = ids.iter().map(|&id| win(id)).collect();
            (f.clone(), Video::new(Box::new(f)))
        }
        fn said(&self) -> Vec<String> {
            std::mem::take(&mut self.0.lock().unwrap().said)
        }
        fn set(&self, f: impl FnOnce(&mut World)) {
            f(&mut self.0.lock().unwrap());
        }
    }

    fn win(id: u32) -> Window {
        Window { id, title: format!("Window {id}"), preview: None }
    }

    fn meeting(id: i64) -> Option<Meeting> {
        Some(Meeting { id, file: "/m/window.mp4".into(), origin: Instant::now(), held: false, over: false })
    }

    fn arc() -> Option<String> {
        Some("arc".into())
    }

    #[test]
    fn the_only_window_is_recorded_without_asking() {
        let (f, mut v) = Fake::with(&[7]);
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Status(Status::Recording)]);
        assert_eq!(f.said(), ["windows arc", "start", "point 7"]);
        assert_eq!(v.poll(None, true, None), [Do::Close, Do::Status(Status::None)]);
        assert_eq!(f.said(), ["stop"]);
    }

    #[test]
    fn with_the_setting_off_nothing_is_looked_at_and_switching_it_on_waits_for_the_next_meeting() {
        let (f, mut v) = Fake::with(&[7]);
        assert_eq!(v.poll(meeting(1), false, arc()), []);
        assert_eq!(v.poll(meeting(1), true, arc()), []);
        assert!(f.said().is_empty());
        v.poll(meeting(2), true, arc());
        assert_eq!(f.said(), ["windows arc", "start", "point 7"]);
    }

    #[test]
    fn several_windows_record_nothing_until_one_is_picked() {
        let (f, mut v) = Fake::with(&[7, 8]);
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Ask(vec![win(7), win(8)]), Do::Status(Status::Pick)]);
        assert_eq!(v.poll(meeting(1), true, arc()), [], "it asks once");
        assert_eq!(f.said(), ["windows arc"]);
        assert_eq!(v.pick(Some(8)), [Do::Close]);
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Status(Status::Recording)]);
        assert_eq!(f.said(), ["start", "point 8"]);
    }

    #[test]
    fn no_video_holds_for_the_rest_of_the_meeting() {
        let (f, mut v) = Fake::with(&[7, 8]);
        v.poll(meeting(1), true, arc());
        assert_eq!(v.pick(None), [Do::Close, Do::Status(Status::None)]);
        v.change();
        assert_eq!(v.poll(meeting(1), true, arc()), []);
        assert_eq!(f.said(), ["windows arc"], "no file was ever started");
    }

    #[test]
    fn a_pause_and_the_call_ended_question_capture_nothing_then_the_same_window_goes_on() {
        let (f, mut v) = Fake::with(&[7]);
        v.poll(meeting(1), true, arc());
        f.said();
        let held = meeting(1).map(|m| Meeting { held: true, ..m });
        v.poll(held.clone(), true, arc());
        v.poll(held, true, arc());
        assert_eq!(f.said(), ["point 0"]);
        v.poll(meeting(1), true, arc());
        assert_eq!(f.said(), ["point 7"]);
    }

    #[test]
    fn the_video_ends_with_the_call_when_the_recording_goes_on() {
        let (f, mut v) = Fake::with(&[7]);
        v.poll(meeting(1), true, arc());
        let over = meeting(1).map(|m| Meeting { over: true, ..m });
        assert_eq!(v.poll(over.clone(), true, None), [Do::Close, Do::Status(Status::None)]);
        assert_eq!(v.poll(over, true, None), []);
        v.poll(None, true, None);
        assert_eq!(f.said(), ["windows arc", "start", "point 7", "stop"], "the file is closed once");
    }

    #[test]
    fn a_closed_window_asks_again_even_with_one_left() {
        let (f, mut v) = Fake::with(&[7]);
        v.poll(meeting(1), true, arc());
        f.said();
        f.set(|w| (w.windows, w.state) = (vec![win(9)], Some(State::Closed)));
        v.poll(meeting(1), true, arc());
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Ask(vec![win(9)]), Do::Status(Status::Pick)]);
        assert_eq!(f.said(), ["point 0", "windows arc"]);
    }

    #[test]
    fn the_picker_steps_aside_while_the_pill_asks_about_the_call_and_comes_back_after() {
        let (f, mut v) = Fake::with(&[7, 8]);
        v.poll(meeting(1), true, arc());
        let held = meeting(1).map(|m| Meeting { held: true, ..m });
        assert_eq!(v.poll(held.clone(), true, arc()), [Do::Close]);
        assert_eq!(v.poll(held, true, arc()), [], "it stays away while the pill asks");
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Ask(vec![win(7), win(8)])], "a resumed recording asks again");
        assert_eq!(f.said(), ["windows arc", "windows arc"]);
    }

    #[test]
    fn the_picker_steps_aside_during_a_dictation_and_comes_back_after() {
        let (f, mut v) = Fake::with(&[7, 8]);
        v.poll(meeting(1), true, arc());
        v.dictating = true;
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Close, Do::Status(Status::None)]);
        assert_eq!(v.poll(meeting(1), true, arc()), [], "no windows are looked at while dictating");
        v.dictating = false;
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Ask(vec![win(7), win(8)]), Do::Status(Status::Pick)]);
        assert_eq!(f.said(), ["windows arc", "windows arc"]);
    }

    #[test]
    fn a_picker_put_away_stays_away_after_a_dictation() {
        let (_, mut v) = Fake::with(&[7, 8]);
        v.poll(meeting(1), true, arc());
        v.later();
        v.dictating = true;
        assert_eq!(v.poll(meeting(1), true, arc()), []);
        v.dictating = false;
        assert_eq!(v.poll(meeting(1), true, arc()), [], "the pill's window button brings it back");
    }

    #[test]
    fn a_pick_that_closed_meanwhile_asks_again_and_takes_no_other() {
        let (f, mut v) = Fake::with(&[7, 8]);
        v.poll(meeting(1), true, arc());
        f.set(|w| (w.closed, w.windows) = (Some(8), vec![win(7)]));
        v.pick(Some(8));
        v.poll(meeting(1), true, arc());
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Ask(vec![win(7)])]);
    }

    #[test]
    fn a_corrected_app_drops_the_wrong_apps_window() {
        let (f, mut v) = Fake::with(&[7]);
        v.poll(meeting(1), true, arc());
        f.said();
        f.set(|w| w.windows = vec![win(3)]);
        v.poll(meeting(1), true, Some("slack".into()));
        assert_eq!(f.said(), ["point 0", "windows slack", "point 3"]);
    }

    #[test]
    fn without_a_call_app_or_the_permission_there_is_no_file() {
        let (f, mut v) = Fake::with(&[7]);
        assert_eq!(v.poll(meeting(1), true, None), []);
        f.set(|w| w.denied = true);
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Status(Status::Denied)]);
        assert!(f.said().is_empty());
    }

    #[test]
    fn a_full_disk_stops_the_video() {
        let (f, mut v) = Fake::with(&[7]);
        v.poll(meeting(1), true, arc());
        f.set(|w| w.free = Some(ROOM - 1));
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Close, Do::Status(Status::Failed { error: "The disk is almost full.".into() })]);
        assert_eq!(f.said().last().unwrap(), "stop");
    }

    #[test]
    fn a_capture_macos_ended_is_started_again_a_few_times_then_fails() {
        let (f, mut v) = Fake::with(&[7]);
        f.set(|w| w.state = Some(State::Lost { error: "gone".into() }));
        for _ in 0..TRIES {
            assert_eq!(v.poll(meeting(1), true, arc()), []);
        }
        assert_eq!(v.poll(meeting(1), true, arc()), [Do::Close, Do::Status(Status::Failed { error: "gone".into() })]);
        assert_eq!(f.said().iter().filter(|s| *s == "point 7").count(), TRIES as usize + 1);
    }

    #[test]
    fn an_error_from_the_bridge_is_never_taken_for_an_answer() {
        assert_eq!(answer::<Done>(r#"{"error":"That window is closed."}"#).map(|_| ()), Err("That window is closed.".into()));
        assert!(answer::<Done>("{}").is_ok());
        assert!(answer::<Done>("nonsense").map(|_| ()).unwrap_err().starts_with("The window video answered oddly"));
    }

    #[test]
    fn every_state_the_bridge_names_is_read() {
        for (json, state) in [
            (r#"{"state":"off"}"#, State::Off),
            (r#"{"state":"recording"}"#, State::Recording),
            (r#"{"state":"paused"}"#, State::Paused),
            (r#"{"state":"closed"}"#, State::Closed),
            (r#"{"state":"lost","error":"The display is gone."}"#, State::Lost { error: "The display is gone.".into() }),
            (r#"{"state":"failed","error":"The disk is full."}"#, State::Failed { error: "The disk is full.".into() }),
        ] {
            assert_eq!(answer::<State>(json), Ok(state));
        }
    }

    /// Needs Screen Recording for whatever runs it, and `MYNA_WINDOW_APP=<bundle id>` of an app with a window open:
    /// `cargo test --lib records_a_window -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn records_a_window() {
        unsafe extern "C" {
            fn CGMainDisplayID() -> u32;
        }
        unsafe { CGMainDisplayID() }; // connects to the window server, as Tauri does in the app
        let bundle = std::env::var("MYNA_WINDOW_APP").expect("MYNA_WINDOW_APP is set");
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("window.mp4");
        let found = Bridge.windows(&bundle).unwrap();
        eprintln!("{} windows, {} with a preview", found.len(), found.iter().filter(|w| w.preview.is_some()).count());
        let began = Instant::now();
        let at = || began.elapsed().as_millis() as i64;
        Bridge.start(&file, 0).unwrap();
        Bridge.point(Some(found[0].id)).unwrap();
        std::thread::sleep(Duration::from_secs(3));
        assert_eq!(Bridge.state(), Ok(State::Recording));
        Bridge.point(None).unwrap();
        assert_eq!(Bridge.state(), Ok(State::Off));
        Bridge.stop(at()).unwrap();
        assert!(std::fs::metadata(&file).unwrap().len() > 1_000);
        assert!(Bridge.point(Some(found[0].id)).is_err());
    }
}
