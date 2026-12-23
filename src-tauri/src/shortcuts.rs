//! Shortcuts: every global key and what it does (#505). The one event tap (`fnkey.rs`) gives each key press, key
//! release, modifier change and click to `event`, which answers the actions to run and whether the tap stops the event.
//! Each voice typing key runs a processor ported from Hex (`hotkey.rs`). Myna's own parts live here: several keys, the
//! meeting key, pause, the tick that drops a quick tap, and Esc. Pure: no database, no session, no Mac, and it keeps no key code but the keys.

use crate::hotkey::{self, FN, Hotkey, Mods, Out, Processor, State as Press};
use crate::meeting::Notes;
use crate::voice::{self, Voice};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

/// What an event asks the app to do. None carries a key code.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Do {
    /// Begin a dictation, with its start sound.
    Start { clean: bool },
    /// End it and paste.
    Stop,
    /// End it with no paste and no sound: a press Hex's rules count as an accident.
    Discard,
    /// End it with no paste and no sound, and say nothing was heard: a quick tap no second press followed (Q44).
    Drop,
    /// Esc: end it with no paste.
    Cancel,
    /// The double-tap lock: the dictation keeps recording with nothing held. Only this module needs to know.
    Lock,
    ToggleMeeting,
    /// fn went down or up while the recorder listens: tell the Settings page.
    TellSettings { down: bool },
    /// A keyed voice typing shortcut's modifiers were pressed and let go with no key seen: show "Needs Input Monitoring".
    NeedsInput,
}

/// One event from the tap. A key press has a key code; a release, a modifier change and a click don't, as in Hex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    Press { code: u16, mods: Mods, repeat: bool },
    Release { mods: Mods },
    Flags { mods: Mods },
    Click,
    /// After the tap was off: the modifiers held now, and the key of the keyed shortcut in progress when macOS says
    /// that key is still down.
    CatchUp { code: Option<u16>, mods: Mods },
}

impl Input {
    fn mods(self) -> Option<Mods> {
        match self {
            Input::Press { mods, .. } | Input::Release { mods } | Input::Flags { mods } | Input::CatchUp { mods, .. } => Some(mods),
            Input::Click => None,
        }
    }
}

/// What the module reads from the rest of the app for each event.
#[derive(Clone, Copy)]
pub struct Env<'a> {
    /// Whether a dictation records now (the Dictation session's `live` flag). Read under the lock, after the Starts.
    pub live: &'a dyn Fn() -> bool,
    /// Input Monitoring counts as allowed.
    pub input: bool,
}

/// Whether a dictation counts as recording: the session records, or a Start is on its way to it, so a lock decided
/// before its dictation opened the mic isn't stale (trial 2 C110).
pub fn recording(live: bool, starting: usize) -> bool {
    live || starting > 0
}

/// Which feature's settings are being saved.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Voice,
    Meeting,
}

/// Words for a key, as the Settings page says them to screen readers: "Control Shift D", "Control Left Option".
fn spoken(accel: &str) -> String {
    let name = |k: &str| -> String {
        match k {
            "Ctrl" => "Control".into(),
            "Alt" => "Option".into(),
            "Shift" => "Shift".into(),
            "Super" => "Command".into(),
            "Fn" => "fn".into(),
            "Comma" => ",".into(), "Period" => ".".into(), "Slash" => "/".into(), "Semicolon" => ";".into(), "Quote" => "'".into(),
            "BracketLeft" => "[".into(), "BracketRight" => "]".into(), "Backslash" => "\\".into(), "Minus" => "-".into(),
            "Equal" => "=".into(), "Backquote" => "`".into(), "Enter" => "Return".into(),
            "ArrowUp" => "↑".into(), "ArrowDown" => "↓".into(), "ArrowLeft" => "←".into(), "ArrowRight" => "→".into(),
            "PageUp" => "Page Up".into(), "PageDown" => "Page Down".into(),
            _ => k.strip_prefix("Key").or_else(|| k.strip_prefix("Digit")).unwrap_or(k).to_string(),
        }
    };
    let side = |k: &str| -> Option<String> {
        let (word, rest) = [("L", "Left"), ("R", "Right")].into_iter().find_map(|(p, w)| k.strip_prefix(p).map(|r| (w, r)))?;
        ["Ctrl", "Alt", "Super", "Shift"].contains(&rest).then(|| format!("{word} {}", name(rest)))
    };
    accel.split('+').map(|k| side(k).unwrap_or_else(|| name(k))).collect::<Vec<String>>().join(" ")
}

/// What a save from `side` is refused with: a clash the save brings in, not one the saved settings already had (data
/// from before the check), so a user with an old clash can still flip a switch or fix one of the two keys.
pub fn refused(was: (&Voice, &Notes), now: (&Voice, &Notes), side: Side) -> Option<String> {
    let e = clash(now.0, now.1, side)?;
    (clash(was.0, was.1, side).as_ref() != Some(&e)).then_some(e)
}

/// The refusal for giving two actions one key, or None. Takes both features' settings as they'd be after the save, and
/// the side being saved. Keys clash whether each feature is on or off. Voice typing's keys are walked in order (Dictate,
/// its second, cleanup, its second); the first repeat names the earlier key's action. The meeting action is "Recording".
pub fn clash(v: &Voice, n: &Notes, side: Side) -> Option<String> {
    let msg = |key: &str, action: &str| Some(format!("{} is already the {action} shortcut. Pick another key.", spoken(key)));
    let name = |clean: bool| if clean { "Dictate with cleanup" } else { "Dictate" };
    let keys = v.keys();
    if side == Side::Voice {
        for (i, (k, _)) in keys.iter().enumerate() {
            if let Some((_, was)) = keys[..i].iter().find(|(o, _)| same(o, k)) {
                return msg(k, name(*was));
            }
        }
    }
    if n.key.is_empty() {
        return None;
    }
    let (k, clean) = keys.iter().find(|(k, _)| same(k, &n.key))?;
    match side {
        Side::Voice => msg(k, "Recording"),
        Side::Meeting => msg(k, name(*clean)),
    }
}

/// Two keys are one when one press can match both: the same key or none, and the same modifiers, each on the same side
/// or one of the two on either. Text that isn't a key is compared as text.
fn same(a: &str, b: &str) -> bool {
    match (voice::parse(a), voice::parse(b)) {
        (Some(x), Some(y)) => x.key == y.key && x.mods.exactly(y.mods),
        _ => a == b,
    }
}

/// One voice typing key: its processor, and whether it runs Dictate with cleanup.
struct Slot {
    p: Processor,
    clean: bool,
}

/// What the voice slots were built from: the keys, the minimum key time, the lock and double-tap only.
type Built = (Vec<(String, bool)>, u32, bool, bool);

#[derive(Default)]
struct State {
    slots: Vec<Slot>,
    built: Option<Built>,
    meeting: Option<Hotkey>,
    paused: bool,
    /// The slot whose press is in progress or locked; only it sees events until it ends.
    active: Option<usize>,
    fn_down: bool,
    /// The modifiers the last event held.
    held: Mods,
    /// Input Monitoring hint: the modifiers of a keyed shortcut now held with no key seen since, and whether it was shown.
    armed: Option<Mods>,
    hinted: bool,
}

impl State {
    /// Ends a press in progress or a lock at once (the recorder opened, or the keys or settings changed) and resets
    /// every processor, dirty while anything is held.
    fn end(&mut self, now: f64) -> Vec<Do> {
        let mut out = vec![];
        if let Some(i) = self.active.take() {
            let p = &self.slots[i].p;
            match p.state {
                Press::Hold(start) => out.push(if now - start >= p.min { Do::Stop } else { Do::Discard }),
                Press::Tapped(_) | Press::Second => out.push(Do::Discard),
                Press::Locked => out.push(Do::Stop),
                Press::Idle => {}
            }
        }
        let dirty = !self.held.is_empty();
        self.slots.iter_mut().for_each(|x| x.p.reset(dirty));
        out
    }

    /// Gives `e` to every slot but `skip`; the first that starts becomes the active one.
    fn feed_all(&mut self, e: Input, now: f64, skip: Option<usize>, saw: &mut [bool], out: &mut Vec<Do>) {
        for j in (0..self.slots.len()).filter(|j| Some(*j) != skip) {
            saw[j] = true;
            let outs = feed(&mut self.slots[j].p, e, now);
            if outs.is_empty() {
                continue;
            }
            if self.active.is_some() {
                self.slots[j].p.reset(false); // a clash saved before the check: one press, one action
                continue;
            }
            self.active = Some(j);
            out.extend(acts(&outs, self.slots[j].clean));
        }
    }
}

/// A processor's answer as actions.
fn acts(outs: &[Out], clean: bool) -> Vec<Do> {
    outs.iter()
        .map(|o| match o {
            Out::Start => Do::Start { clean },
            Out::Stop => Do::Stop,
            Out::Discard => Do::Discard,
            Out::Drop => Do::Drop,
            Out::Cancel => Do::Cancel,
            Out::Lock => Do::Lock,
        })
        .collect()
}

/// One event through one processor.
fn feed(p: &mut Processor, e: Input, now: f64) -> Vec<Out> {
    match e {
        Input::Press { code, mods, .. } => p.process(Some(code), mods, now),
        Input::Release { mods } | Input::Flags { mods } => p.process(None, mods, now),
        Input::CatchUp { code, mods } => p.process(code, mods, now),
        Input::Click => p.click(now),
    }
}

/// What `Shortcuts::event` answers, under its lock.
fn decide(s: &mut State, e: Input, now: f64, recording: bool, input: bool) -> (Vec<Do>, bool) {
    let mut out = vec![];
    if let Some(m) = e.mods() {
        s.held = m;
        let down = m.side(FN).is_some();
        if down != s.fn_down {
            s.fn_down = down;
            if s.paused {
                out.push(Do::TellSettings { down });
            }
        }
    }
    if s.paused {
        return (out, false);
    }
    // A lock the session no longer records (the menu stopped it, or its start returned early) is over (trial 2 C110).
    if let Some(i) = s.active
        && !recording
        && s.slots[i].p.state == Press::Locked
    {
        s.active = None;
        s.slots[i].p.reset(false);
    }
    if let Input::Press { code: hotkey::ESC, .. } = e {
        let busy = s.slots.iter().any(|x| x.p.state != Press::Idle);
        if busy || recording {
            s.active = None;
            s.slots.iter_mut().for_each(|x| x.p.reset(true));
            // Hex cancels a press in progress before the session says it records.
            return (vec![Do::Cancel], true);
        }
    }
    let mut consumed = false;
    let mut meeting = false;
    if let (Input::Press { code, mods, repeat }, Some(m)) = (e, s.meeting)
        && m.key == Some(code) && mods.exactly(m.mods)
    {
        consumed = true;
        meeting = !repeat;
    }
    let n = s.slots.len();
    let mut saw = vec![false; n];
    match (e, s.active) {
        // An auto-repeat changes no press; it's only stopped with its shortcut's own.
        (Input::Press { repeat: true, .. }, active) => saw.iter_mut().enumerate().for_each(|(i, w)| *w = active.is_none_or(|a| a == i)),
        (Input::CatchUp { .. }, None) => {}
        (_, Some(i)) => {
            saw[i] = true;
            let outs = feed(&mut s.slots[i].p, e, now);
            out.extend(acts(&outs, s.slots[i].clean));
            if s.slots[i].p.state == Press::Idle {
                s.active = None;
                let discarded = outs.iter().any(|o| matches!(o, Out::Discard | Out::Drop));
                // Hex's full release: no key and no modifier. Ended by one, nothing is left to be dirty about.
                let full = !matches!(e, Input::Press { .. } | Input::CatchUp { code: Some(_), .. }) && e.mods().is_some_and(Mods::is_empty);
                for j in (0..n).filter(|j| *j != i) {
                    s.slots[j].p.reset(!discarded && !full);
                }
                // ⌃⌥ discarded by C in its first moments: the same C may start ⌃⌥C (Q20).
                if discarded && !matches!(e, Input::CatchUp { .. }) {
                    s.feed_all(e, now, Some(i), &mut saw, &mut out);
                }
            }
        }
        (_, None) => s.feed_all(e, now, None, &mut saw, &mut out),
    }
    if let Input::Press { code, mods, .. } = e {
        consumed |= s.slots.iter().zip(&saw).any(|(x, saw)| *saw && x.p.hk.key == Some(code) && mods.exactly(x.p.hk.mods));
    }
    if !input {
        match e {
            Input::Press { .. } | Input::Release { .. } => s.armed = None,
            Input::Flags { mods } => {
                if s.armed.take().is_some_and(|a| mods != a && mods.subset_of(a)) && !s.hinted {
                    s.hinted = true;
                    out.push(Do::NeedsInput);
                }
                if s.slots.iter().any(|x| x.p.hk.key.is_some() && !x.p.hk.mods.is_empty() && mods.exactly(x.p.hk.mods)) {
                    s.armed = Some(mods);
                }
            }
            _ => {}
        }
    }
    if meeting {
        out.push(Do::ToggleMeeting);
    }
    // Ends first, so one event that ends ⌃⌥ and starts ⌃⌥C reaches the session in that order.
    out.sort_by_key(|d| !matches!(d, Do::Discard | Do::Drop | Do::Stop | Do::Cancel));
    (out, consumed)
}

pub struct Shortcuts {
    state: Mutex<State>,
    /// Starts the tap. It starts once; later calls do nothing.
    watch: Box<dyn Fn() + Send + Sync>,
    /// Takes every answer, under the lock, so the tap's and the commands' answers reach the app in the order they
    /// were given (trial 2 C111).
    send: Box<dyn Fn(Do) + Send + Sync>,
    /// Starts sent and not yet run: `send`'s reader reports each one it ran with `ran` (trial 3 C221).
    starting: AtomicUsize,
}

impl Shortcuts {
    pub fn new(watch: Box<dyn Fn() + Send + Sync>, send: Box<dyn Fn(Do) + Send + Sync>) -> Self {
        Self { state: Default::default(), watch, send, starting: AtomicUsize::new(0) }
    }

    fn put(&self, d: Do) {
        if matches!(d, Do::Start { .. }) {
            self.starting.fetch_add(1, Ordering::SeqCst);
        }
        (self.send)(d);
    }

    /// `send`'s reader ran `d`.
    pub fn ran(&self, d: Do) {
        if matches!(d, Do::Start { .. }) {
            self.starting.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// One event from the tap at `now` (seconds): whether the tap stops it. Its actions are sent, in order, before
    /// the lock is let go.
    pub fn event(&self, e: Input, now: f64, env: Env) -> bool {
        let mut s = self.state.lock().unwrap();
        // The Starts first: the stream sets `live` before it reports a Start ran, so a Start it runs between the two
        // reads still counts (trial 3 C200).
        let starting = self.starting.load(Ordering::SeqCst);
        let (out, consumed) = decide(&mut s, e, now, recording((env.live)(), starting), env.input);
        out.into_iter().for_each(|d| self.put(d));
        consumed
    }

    /// The time passed with no event: a quick tap whose double-tap window is over is dropped (Q44).
    pub fn tick(&self, now: f64) {
        let mut s = self.state.lock().unwrap();
        let Some(i) = s.active.filter(|_| !s.paused) else { return };
        let outs = s.slots[i].p.tick(now);
        if s.slots[i].p.state == Press::Idle {
            s.active = None;
            // The others saw none of the events since the press: clean unless something is still held.
            let dirty = !s.held.is_empty();
            s.slots.iter_mut().enumerate().filter(|(j, _)| *j != i).for_each(|(_, x)| x.p.reset(dirty));
        }
        acts(&outs, s.slots[i].clean).into_iter().for_each(|d| self.put(d));
    }

    /// How long the stream's loop may wait for an answer before it ticks: until a quick tap's window ends, 50 ms while
    /// a press is held (letting go quickly answers nothing that would wake the loop), and otherwise none, so an idle
    /// or locked module never wakes it (trial 5 C424).
    fn wait(&self, now: f64) -> Option<Duration> {
        let s = self.state.lock().unwrap();
        match s.active.filter(|_| !s.paused).map(|i| s.slots[i].p.state) {
            Some(Press::Tapped(at)) => Some(Duration::from_secs_f64((at + hotkey::DOUBLE_TAP - now).max(0.0))),
            Some(Press::Hold(_)) => Some(Duration::from_millis(50)),
            _ => None,
        }
    }

    /// One turn of the loop that runs every answer `send` was given, in order (trial 2 C111): runs one with `act` and
    /// reports it with `ran`, then ticks. False once nothing can send any more. The stream's thread is this loop, so a
    /// test can drive it (trial 4 C300).
    pub fn step(&self, rx: &mpsc::Receiver<Do>, act: &dyn Fn(Do), now: &dyn Fn() -> f64) -> bool {
        let got = match self.wait(now()) {
            Some(d) => rx.recv_timeout(d),
            None => rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
        };
        if let Ok(d) = got {
            act(d);
            self.ran(d);
        }
        self.tick(now());
        got != Err(mpsc::RecvTimeoutError::Disconnected)
    }

    /// The key of the keyed shortcut whose press is in progress: the catch-up event asks macOS whether it's still down.
    pub fn held_key(&self) -> Option<u16> {
        let s = self.state.lock().unwrap();
        let x = &s.slots[s.active?];
        matches!(x.p.state, Press::Hold(_) | Press::Second).then_some(x.p.hk.key).flatten()
    }

    /// Takes voice typing's keys and settings while it's on. A change ends a press in progress or a lock at once,
    /// and sends its Stop or Discard; a save that changes none of them (sounds, paste) changes nothing.
    pub fn sync_voice(&self, v: &Voice, now: f64) {
        let mut s = self.state.lock().unwrap();
        let keys = if v.on { v.keys() } else { vec![] };
        let built = (keys, v.min_key_ms, v.double_tap_lock, v.double_tap_only);
        if s.built.as_ref() == Some(&built) {
            return;
        }
        let out = s.end(now);
        let (lock, only, min) = (v.double_tap_lock, v.double_tap_only, f64::from(v.min_key_ms) / 1000.0);
        let dirty = !s.held.is_empty();
        s.slots = built.0.iter().filter_map(|(k, clean)| {
            let mut p = Processor::new(voice::parse(k)?, lock, only, min);
            p.dirty = dirty;
            Some(Slot { p, clean: *clean })
        }).collect();
        s.built = Some(built);
        out.into_iter().for_each(|d| self.put(d));
        drop(s);
        self.watch_if_needed();
    }

    /// Takes meeting notes' key while they're on and it isn't "".
    pub fn sync_meeting(&self, n: &Notes) {
        let key = (n.on && !n.key.is_empty()).then(|| voice::parse(&n.key)).flatten().filter(|h| h.key.is_some());
        self.state.lock().unwrap().meeting = key;
        self.watch_if_needed();
    }

    /// While the recorder listens no shortcut fires: a press in progress or a lock ends at once. After, every key still
    /// held is dirty, so it does nothing until let go. Then both features' settings are taken again.
    pub fn pause(&self, paused: bool, v: &Voice, n: &Notes, now: f64) {
        {
            let mut s = self.state.lock().unwrap();
            if paused && !s.paused {
                s.end(now).into_iter().for_each(|d| self.put(d));
            } else if !paused && s.paused && !s.held.is_empty() {
                s.slots.iter_mut().for_each(|x| x.p.dirty = true);
            }
            s.paused = paused;
        }
        self.sync_voice(v, now);
        self.sync_meeting(n);
    }

    fn watch_if_needed(&self) {
        let s = self.state.lock().unwrap();
        let want = s.paused || !s.slots.is_empty() || s.meeting.is_some();
        drop(s);
        if want {
            (self.watch)();
        }
    }
}

/// Seconds since the app started: the clock `event` and the syncs read.
pub fn now() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::hotkey::tests::{A, B, C, m};
    use crate::hotkey::{ALT, CTRL, ESC, LEFT, RIGHT, SHIFT, SUPER};

    const SPACE: u16 = 0x31;
    const D: u16 = 0x02;
    const M: u16 = 0x2e;
    const N: Mods = Mods::NONE;
    pub const ENV: Env = Env { live: &|| false, input: true };
    /// The session records: what a locked dictation sees.
    const REC: Env = Env { live: &|| true, input: true };

    pub fn voice(on: bool, key: &str, key2: Option<&str>, clean: Option<&str>, clean2: Option<&str>) -> Voice {
        let o = |k: Option<&str>| k.map(String::from);
        Voice { on, key: key.into(), clean: o(clean), key2: o(key2), clean2: o(clean2), mode: "hold".into(), paste: "clipboard".into(), rate: false, sounds: true, min_key_ms: 200, double_tap_lock: true, double_tap_only: false, live: true }
    }

    pub fn notes(on: bool, key: &str) -> Notes {
        Notes { on, key: key.into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }
    }

    fn all() -> Voice {
        voice(true, "Alt+Space", Some("Alt+D"), Some("Alt+C"), Some("Alt+E"))
    }

    /// The module with a `send` that records what it was given, as the app's stream would take it (trial 3 C220).
    pub struct Rec {
        s: Shortcuts,
        sent: std::sync::Arc<Mutex<Vec<Do>>>,
    }

    impl std::ops::Deref for Rec {
        type Target = Shortcuts;
        fn deref(&self) -> &Shortcuts {
            &self.s
        }
    }

    impl Rec {
        /// What was sent since the last call, which the stream now ran.
        pub fn took(&self) -> Vec<Do> {
            let out = std::mem::take(&mut *self.sent.lock().unwrap());
            out.iter().for_each(|d| self.ran(*d));
            out
        }

        /// One event: what it sent, and whether it's consumed.
        pub fn ev(&self, e: Input, t: f64, env: Env) -> (Vec<Do>, bool) {
            let consumed = self.event(e, t, env);
            (self.took(), consumed)
        }
    }

    pub fn with(v: &Voice, n: &Notes) -> Rec {
        let sent = std::sync::Arc::new(Mutex::new(vec![]));
        let q = sent.clone();
        let s = Rec { s: Shortcuts::new(Box::new(|| {}), Box::new(move |d| q.lock().unwrap().push(d))), sent };
        s.sync_voice(v, 0.0);
        s.sync_meeting(n);
        s
    }

    fn of(v: &Voice) -> Rec {
        with(v, &notes(false, ""))
    }

    fn mods(s: &Rec, t: f64, ms: Mods) -> Vec<Do> {
        let (out, consumed) = s.ev(Input::Flags { mods: ms }, t, ENV);
        assert!(!consumed, "a modifier change is never consumed");
        out
    }

    fn press(s: &Rec, t: f64, code: u16, ms: Mods) -> (Vec<Do>, bool) {
        s.ev(Input::Press { code, mods: ms, repeat: false }, t, ENV)
    }

    /// A double tap of the modifier-only key `ms` from `t`, the session recording after the first press, as in the app.
    fn lock(s: &Rec, t: f64, ms: Mods) -> Vec<Do> {
        let mut out = mods(s, t, ms);
        for (dt, held) in [(0.1, N), (0.2, ms), (0.3, N)] {
            out.extend(s.ev(Input::Flags { mods: held }, t + dt, REC).0);
        }
        out
    }

    fn release(s: &Rec, t: f64, ms: Mods) -> Vec<Do> {
        let (out, consumed) = s.ev(Input::Release { mods: ms }, t, ENV);
        assert!(!consumed, "a key release is never consumed");
        out
    }

    const START: Do = Do::Start { clean: false };
    const CLEAN: Do = Do::Start { clean: true };

    // AC1
    #[test]
    fn a_modifier_only_key_starts_dictate_or_cleanup() {
        let alt = m(&[ALT]);
        assert_eq!(mods(&of(&voice(true, "Alt", None, None, None)), 0.0, alt), [START]);
        assert_eq!(mods(&of(&voice(true, "Fn", None, Some("Alt"), None)), 0.0, alt), [CLEAN]);
    }

    // AC23, AC24
    #[test]
    fn esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing() {
        let cmd = m(&[SUPER]);
        let s = of(&voice(true, "Super+KeyA", None, None, None));
        assert_eq!(press(&s, 0.0, A, cmd), (vec![START], true));
        assert_eq!(press(&s, 0.5, ESC, cmd), (vec![Do::Cancel], true), "a press in progress is enough");
        assert_eq!(press(&s, 0.6, A, cmd).0, []);
        assert_eq!(release(&s, 0.7, N), []);
        assert_eq!(press(&s, 0.8, A, cmd).0, [START]);
        for at in [0.5, 0.1] {
            let ca = m(&[CTRL, ALT]);
            let s = of(&voice(true, "Ctrl+Alt", None, None, None));
            assert_eq!(mods(&s, 0.0, ca), [START]);
            assert_eq!(press(&s, at, ESC, ca), (vec![Do::Cancel], true));
            assert_eq!(mods(&s, at + 0.1, m(&[ALT])), []);
            assert_eq!(mods(&s, at + 0.2, N), []);
        }
    }

    // AC25
    #[test]
    fn esc_cancels_a_locked_dictation() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt", None, None, None));
        assert_eq!(lock(&s, 0.0, alt), [START, Do::Lock]);
        assert_eq!(s.ev(Input::Press { code: ESC, mods: N, repeat: false }, 1.0, REC), (vec![Do::Cancel], true));
    }

    // AC27
    #[test]
    fn esc_with_nothing_recording_and_nothing_held_is_left_alone() {
        let s = of(&voice(true, "Ctrl+Alt", None, None, None));
        assert_eq!(press(&s, 0.0, ESC, N), (vec![], false));
        // A dictation the menu bar started records with no press: Esc cancels it.
        assert_eq!(s.ev(Input::Press { code: ESC, mods: N, repeat: false }, 0.1, REC), (vec![Do::Cancel], true));
    }

    // AC22, trial 2 C101: as in Hex, the exact shortcut's key press is consumed while the press is dirty.
    #[test]
    fn a_backslide_key_press_answers_nothing_and_is_consumed() {
        let s = of(&voice(true, "Super+KeyA", None, None, None));
        assert_eq!(press(&s, 0.0, A, m(&[SUPER, SHIFT])), (vec![], false));
        assert_eq!(press(&s, 0.1, A, m(&[SUPER])), (vec![], true));
    }

    // Must never happen 7, trial 2 C102: a press ended early by another of Myna's keys leaves the others dirty until a
    // full release.
    #[test]
    fn a_press_ended_by_another_voice_key_leaves_that_key_dirty_until_everything_is_let_go() {
        let (cmd, cs) = (m(&[SUPER]), m(&[SUPER, SHIFT]));
        let s = of(&voice(true, "Super+KeyA", Some("Super+Shift+KeyA"), None, None));
        assert_eq!(press(&s, 0.0, A, cmd), (vec![START], true));
        assert_eq!(press(&s, 0.5, A, cs), (vec![Do::Stop], false));
        assert_eq!(release(&s, 0.6, cs), []);
        assert_eq!(press(&s, 0.7, A, cs), (vec![], true), "dirty: the press ended early");
        release(&s, 0.8, cs);
        assert_eq!(mods(&s, 0.9, N), []);
        assert_eq!(press(&s, 1.0, A, cs).0, [START]);
    }

    // Trial 2 C110: a lock the session no longer records (stopped from the menu, or its start returned early) is
    // dropped, so Esc goes on to the app and the next press starts.
    #[test]
    fn a_lock_the_session_isnt_recording_is_dropped() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt", None, None, None));
        assert_eq!(lock(&s, 0.0, alt), [START, Do::Lock]);
        assert_eq!(press(&s, 1.0, ESC, N), (vec![], false));
        release(&s, 1.1, N);
        assert_eq!(mods(&s, 2.0, alt), [START]);
        // Without the Esc, the next press starts.
        let s = of(&voice(true, "Alt", None, None, None));
        lock(&s, 0.0, alt);
        assert_eq!(mods(&s, 2.0, alt), [START]);
        // While the session records, the lock holds.
        let s = of(&voice(true, "Alt", None, None, None));
        lock(&s, 0.0, alt);
        assert_eq!(s.ev(Input::Click, 1.0, REC), (vec![], false));
        assert_eq!(s.ev(Input::Flags { mods: alt }, 2.0, REC), (vec![Do::Stop], false));
    }

    // Trial 3 C221
    #[test]
    fn a_dictation_counts_as_recording_while_the_session_records_or_a_start_is_on_its_way() {
        assert!(!recording(false, 0));
        assert!(recording(true, 0));
        assert!(recording(false, 1));
        assert!(recording(true, 2));
    }

    // Trial 3 C200, C221: a lock whose Start is still on its way to the session holds, also when the stream runs that
    // Start between the module's two reads (here, inside the read of `live`).
    #[test]
    fn a_lock_whose_start_runs_while_the_module_reads_stays() {
        use std::sync::atomic::AtomicBool;
        let alt = m(&[ALT]);
        let lock = |s: &Rec| [(0.0, alt), (0.1, N), (0.2, alt), (0.3, N)].into_iter().for_each(|(t, mods)| assert!(!s.event(Input::Flags { mods }, t, ENV)));
        let s = of(&voice(true, "Alt", None, None, None));
        lock(&s); // its Starts are on their way: the stream hasn't run them
        let session = AtomicBool::new(false);
        let live = || {
            let was = session.load(Ordering::SeqCst);
            session.store(true, Ordering::SeqCst); // the stream runs the queued answers now
            assert_eq!(s.took(), [START, Do::Lock]);
            was
        };
        assert_eq!(s.ev(Input::Click, 1.0, Env { live: &live, input: true }), (vec![], false));
        assert_eq!(s.ev(Input::Flags { mods: alt }, 2.0, REC), (vec![Do::Stop], false), "the lock held");
        // The session not recording yet, with the Starts still on their way: the lock holds.
        let s = of(&voice(true, "Alt", None, None, None));
        lock(&s);
        assert!(!s.event(Input::Click, 1.0, ENV));
        assert_eq!(s.took(), [START, Do::Lock]);
        assert_eq!(s.ev(Input::Flags { mods: alt }, 2.0, REC), (vec![Do::Stop], false), "the lock held");
    }

    // AC35 through the module: a press double-tap only swallows is consumed.
    #[test]
    fn double_tap_only_consumes_the_first_press() {
        let cmd = m(&[SUPER]);
        let s = of(&Voice { double_tap_only: true, ..voice(true, "Super+KeyA", None, None, None) });
        assert_eq!(press(&s, 0.0, A, cmd), (vec![], true));
        release(&s, 0.1, cmd);
        assert_eq!(press(&s, 0.2, A, cmd), (vec![START, Do::Lock], true));
        assert_eq!(s.ev(Input::Release { mods: cmd }, 0.3, REC), (vec![], false));
        assert_eq!(s.ev(Input::Press { code: A, mods: cmd, repeat: false }, 1.0, REC), (vec![Do::Stop], true));
    }

    // AC16, AC32: an auto-repeat answers nothing and is consumed; the press that stops a lock is consumed.
    #[test]
    fn a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed() {
        let cmd = m(&[SUPER]);
        let s = of(&voice(true, "Super+KeyA", None, None, None));
        assert_eq!(press(&s, 0.0, A, cmd), (vec![START], true));
        assert_eq!(s.ev(Input::Press { code: A, mods: cmd, repeat: true }, 0.05, ENV), (vec![], true));
        assert_eq!(s.ev(Input::Release { mods: cmd }, 0.1, REC), (vec![], false));
        assert_eq!(s.ev(Input::Press { code: A, mods: cmd, repeat: false }, 0.2, REC), (vec![], true));
        assert_eq!(s.ev(Input::Release { mods: cmd }, 0.3, REC), (vec![Do::Lock], false));
        assert_eq!(s.ev(Input::Press { code: A, mods: cmd, repeat: false }, 1.0, REC), (vec![Do::Stop], true));
        assert_eq!(s.ev(Input::Press { code: A, mods: cmd, repeat: true }, 1.1, ENV), (vec![], true), "a repeat after the stop starts nothing");
    }

    // AC33: a press of another voice typing key does nothing to a locked dictation.
    #[test]
    fn a_locked_dictation_ignores_the_other_keys() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt", None, Some("Ctrl+KeyD"), None));
        lock(&s, 0.0, alt);
        let at = |t: f64, e: Input| s.ev(e, t, REC);
        assert_eq!(at(0.5, Input::Flags { mods: m(&[CTRL]) }), (vec![], false));
        assert_eq!(at(0.6, Input::Press { code: D, mods: m(&[CTRL]), repeat: false }), (vec![], false));
        assert_eq!(at(0.7, Input::Click), (vec![], false));
        assert_eq!(at(0.8, Input::Flags { mods: N }), (vec![], false));
        assert_eq!(at(1.0, Input::Flags { mods: alt }), (vec![Do::Stop], false));
    }

    // AC38, trial 1 C10 and C60
    #[test]
    fn a_key_in_the_first_moments_of_a_set_hands_over_to_the_keyed_cleanup_shortcut() {
        let ca = m(&[CTRL, ALT]);
        let s = of(&voice(true, "Ctrl+Alt", None, Some("Ctrl+Alt+KeyC"), None));
        assert_eq!(mods(&s, 0.0, ca), [START]);
        assert_eq!(press(&s, 0.1, C, ca), (vec![Do::Discard, CLEAN], true));
        assert_eq!(release(&s, 1.0, ca), [Do::Stop]);
        assert_eq!(mods(&s, 1.1, m(&[ALT])), []);
        assert_eq!(mods(&s, 1.2, N), []);
    }

    // AC39
    #[test]
    fn after_the_first_moments_the_key_is_ignored_and_dictate_stops_at_the_full_release() {
        let ca = m(&[CTRL, ALT]);
        let s = of(&voice(true, "Ctrl+Alt", None, Some("Ctrl+Alt+KeyC"), None));
        mods(&s, 0.0, ca);
        assert_eq!(press(&s, 0.5, C, ca), (vec![], false));
        assert_eq!(release(&s, 0.6, ca), []);
        assert_eq!(mods(&s, 2.0, m(&[ALT])), []);
        assert_eq!(mods(&s, 2.1, N), [Do::Stop]);
    }

    // AC41
    #[test]
    fn the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording() {
        let ca = m(&[CTRL, ALT]);
        let n = notes(true, "Ctrl+Alt+KeyM");
        let s = with(&voice(true, "Ctrl+Alt", None, None, None), &n);
        mods(&s, 0.0, ca);
        assert_eq!(press(&s, 0.1, M, ca), (vec![Do::Discard, Do::ToggleMeeting], true));
        let s = with(&voice(true, "Ctrl+Alt", None, None, None), &n);
        mods(&s, 0.0, ca);
        assert_eq!(press(&s, 0.5, M, ca), (vec![Do::ToggleMeeting], true));
        assert_eq!(s.held_key(), None);
        assert_eq!(mods(&s, 2.0, N), [Do::Stop], "it was still recording");
    }

    // AC90, Q47, trial 5 C410 and C450: ⌥ tapped, then ⌥D or ⌥M: the second press goes on with the dictation, and the
    // key discards it and starts its own shortcut. No locked dictation is left.
    #[test]
    fn a_key_during_the_second_press_of_a_double_tap_discards_it_and_starts_that_shortcut() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt", None, Some("Alt+KeyD"), None));
        assert_eq!(mods(&s, 0.0, alt), [START]);
        assert_eq!(s.ev(Input::Flags { mods: N }, 0.1, REC), (vec![], false));
        assert_eq!(s.ev(Input::Flags { mods: alt }, 0.2, REC), (vec![], false));
        assert_eq!(s.ev(Input::Press { code: D, mods: alt, repeat: false }, 0.25, REC), (vec![Do::Discard, CLEAN], true));
        assert_eq!(s.ev(Input::Release { mods: alt }, 1.0, REC), (vec![Do::Stop], false), "cleanup holds and stops");
        let s = with(&voice(true, "Alt", None, None, None), &notes(true, "Alt+KeyM"));
        assert_eq!(mods(&s, 0.0, alt), [START]);
        s.ev(Input::Flags { mods: N }, 0.1, REC);
        s.ev(Input::Flags { mods: alt }, 0.2, REC);
        assert_eq!(s.ev(Input::Press { code: M, mods: alt, repeat: false }, 0.25, REC), (vec![Do::Discard, Do::ToggleMeeting], true));
        assert_eq!(release(&s, 0.3, alt), []);
        assert_eq!(mods(&s, 0.4, N), [], "nothing locked");
        assert_eq!(mods(&s, 1.0, alt), [START]);
    }

    // AC42
    #[test]
    fn another_voice_key_during_a_late_hold_does_nothing_until_everything_is_let_go() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt+Space", None, Some("Ctrl+KeyD"), None));
        mods(&s, 0.0, alt);
        assert_eq!(press(&s, 0.1, SPACE, alt), (vec![START], true));
        let ac = m(&[ALT, CTRL]);
        assert_eq!(mods(&s, 1.6, ac), []);
        assert_eq!(press(&s, 1.7, D, ac), (vec![], false));
        assert_eq!(release(&s, 1.8, ac), []);
        assert_eq!(mods(&s, 1.9, alt), []);
        assert_eq!(release(&s, 2.0, alt), [], "Space let go, ⌥ still held");
        assert_eq!(mods(&s, 2.1, N), [Do::Stop]);
    }

    // AC43
    #[test]
    fn off_features_answer_nothing_and_consume_nothing() {
        let alt = m(&[ALT]);
        let s = with(&voice(false, "Alt+Space", None, None, None), &notes(false, "Alt+KeyM"));
        assert_eq!(press(&s, 0.0, SPACE, alt), (vec![], false));
        assert_eq!(press(&s, 0.1, M, alt), (vec![], false));
        let s = with(&voice(false, "Alt+Space", None, None, None), &notes(true, ""));
        assert_eq!(press(&s, 0.0, M, alt), (vec![], false));
    }

    // AC44, AC45
    #[test]
    fn while_paused_nothing_fires_fn_tells_settings_and_after_it_held_keys_wait_for_a_full_release() {
        let ca = m(&[CTRL, ALT]);
        let v = voice(true, "Ctrl+Alt", None, None, None);
        let n = notes(true, "Alt+KeyM");
        let s = with(&v, &n);
        s.pause(true, &v, &n, 0.0);
        assert_eq!(mods(&s, 0.1, ca), []);
        assert_eq!(press(&s, 0.2, M, m(&[ALT])), (vec![], false));
        assert_eq!(mods(&s, 0.3, m(&[FN])), [Do::TellSettings { down: true }]);
        assert_eq!(mods(&s, 0.4, N), [Do::TellSettings { down: false }]);
        mods(&s, 0.5, ca);
        s.pause(false, &v, &n, 0.6);
        assert_eq!(mods(&s, 0.7, m(&[CTRL])), []);
        assert_eq!(mods(&s, 0.8, ca), [], "held since the recorder closed");
        assert_eq!(mods(&s, 0.9, N), []);
        assert_eq!(mods(&s, 1.0, ca), [START]);
        // Nothing held when it closes: the first press works.
        let s = with(&v, &n);
        s.pause(true, &v, &n, 0.0);
        s.pause(false, &v, &n, 0.1);
        assert_eq!(mods(&s, 0.2, ca), [START]);
    }

    // AC46, Must never happen 2
    #[test]
    fn a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_setting_changes() {
        let ca = m(&[CTRL, ALT]);
        let v = voice(true, "Ctrl+Alt", None, None, None);
        let n = notes(false, "");
        type Change<'a> = &'a dyn Fn(&Rec);
        let changes: [Change; 5] = [
            &|s| s.pause(true, &v, &n, 1.0),
            &|s| s.sync_voice(&Voice { on: false, ..v.clone() }, 1.0),
            &|s| s.sync_voice(&Voice { key: "Ctrl+Shift".into(), ..v.clone() }, 1.0),
            &|s| s.sync_voice(&Voice { double_tap_lock: false, ..v.clone() }, 1.0),
            &|s| s.sync_voice(&Voice { min_key_ms: 300, ..v.clone() }, 1.0),
        ];
        for (i, change) in changes.iter().enumerate() {
            let s = of(&v);
            mods(&s, 0.0, ca);
            change(&s);
            assert_eq!(s.took(), [Do::Stop], "change {i}");
            assert_eq!(mods(&s, 1.5, N), [], "change {i}: the release answers nothing");
            // Locked.
            let s = of(&v);
            lock(&s, 0.0, ca);
            change(&s);
            assert_eq!(s.took(), [Do::Stop], "change {i}, locked");
            // A quick tap waiting for its second press.
            let s = of(&v);
            [mods(&s, 0.0, ca), mods(&s, 0.1, N)].concat();
            change(&s);
            assert_eq!(s.took(), [Do::Discard], "change {i}, a quick tap");
            s.tick(1.0);
            assert_eq!(s.took(), [], "change {i}: nothing is dropped later");
            // The second press of a double tap, held (Q47).
            let s = of(&v);
            [mods(&s, 0.0, ca), mods(&s, 0.1, N), mods(&s, 0.2, ca)].concat();
            change(&s);
            assert_eq!(s.took(), [Do::Discard], "change {i}, a second press");
        }
        let s = of(&v);
        mods(&s, 0.0, ca);
        s.sync_voice(&Voice { sounds: false, paste: "type".into(), ..v.clone() }, 1.0);
        assert_eq!(s.took(), [], "sounds and paste reset nothing");
        assert_eq!(mods(&s, 1.5, N), [Do::Stop]);
    }

    // AC47, Q45: a stored Tap mode works as the one mode: the double tap locks, a held press stops.
    #[test]
    fn a_voice_stored_in_tap_mode_works_as_the_one_mode() {
        let alt = m(&[ALT]);
        let tap = Voice { mode: "tap".into(), ..voice(true, "Alt+Space", None, None, None) };
        let s = of(&tap);
        assert_eq!(press(&s, 0.0, SPACE, alt), (vec![START], true));
        assert_eq!(release(&s, 0.1, alt), []);
        assert_eq!(press(&s, 0.2, SPACE, alt), (vec![], true));
        assert_eq!(release(&s, 0.3, alt), [Do::Lock]);
        let s = of(&tap);
        press(&s, 0.0, SPACE, alt);
        assert_eq!(release(&s, 0.5, alt), [Do::Stop]);
    }

    // AC2, AC31, Q44 through the module: with no event, the tick drops a quick tap once its window is over.
    #[test]
    fn the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then() {
        let alt = m(&[ALT]);
        let s = of(&voice(true, "Alt", None, Some("Ctrl+KeyD"), None));
        assert_eq!([mods(&s, 0.0, alt), mods(&s, 0.1, N)].concat(), [START]);
        assert_eq!(press(&s, 0.2, D, m(&[CTRL])), (vec![Do::Discard, CLEAN], true), "another key in the window discards, and starts its own");
        let s = of(&voice(true, "Alt", None, Some("Ctrl+KeyD"), None));
        [mods(&s, 0.0, alt), mods(&s, 0.1, N)].concat();
        s.tick(0.3);
        assert_eq!(s.took(), []);
        s.tick(0.4);
        assert_eq!(s.took(), [Do::Drop]);
        s.tick(0.5);
        assert_eq!(s.took(), [], "once");
        assert_eq!(press(&s, 0.6, D, m(&[CTRL])), (vec![CLEAN], true), "the other keys work again");
        // Trial 5 C401: the window is over and no tick ran yet: another voice key's press drops the tap first.
        let s = of(&voice(true, "Alt", None, Some("Ctrl+KeyD"), None));
        [mods(&s, 0.0, alt), mods(&s, 0.1, N)].concat();
        assert_eq!(press(&s, 0.42, D, m(&[CTRL])), (vec![Do::Drop, CLEAN], true));
        // Paused: the tick does nothing.
        let (v, n) = (voice(true, "Alt", None, None, None), notes(false, ""));
        let s = of(&v);
        [mods(&s, 0.0, alt), mods(&s, 0.1, N)].concat();
        s.pause(true, &v, &n, 0.15);
        assert_eq!(s.took(), [Do::Discard]);
        s.tick(1.0);
        assert_eq!(s.took(), []);
    }

    /// Runs `f` on its own thread and fails after 5 s, so a broken loop fails the test instead of hanging the suite
    /// (trial 5 C400).
    fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || tx.send(f()));
        rx.recv_timeout(Duration::from_secs(5)).expect("the loop hung, or failed")
    }

    /// A module whose answers go down a channel, as in the app, with Dictate `Alt`.
    fn streamed() -> (Shortcuts, mpsc::Receiver<Do>) {
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let s = Shortcuts::new(Box::new(|| {}), Box::new(move |d| tx.lock().unwrap().send(d).unwrap()));
        s.sync_voice(&voice(true, "Alt", None, None, None), 0.0);
        (s, rx)
    }

    /// At most 10 turns of the loop at the time `t`, until two answers ran: what ran.
    fn turns(s: &Shortcuts, rx: &mpsc::Receiver<Do>, t: f64) -> Vec<Do> {
        let ran = Mutex::new(vec![]);
        let act = |d| ran.lock().unwrap().push(d);
        for _ in 0..10 {
            if ran.lock().unwrap().len() == 2 || !s.step(rx, &act, &|| t) {
                break;
            }
        }
        ran.into_inner().unwrap()
    }

    // Trial 4 C300: the stream's loop runs each answer and reports it with `ran`, so the count of Starts on their way
    // goes back down and a lock the session no longer records is dropped (trial 2 C110).
    #[test]
    fn the_streams_loop_runs_each_answer_reports_it_and_ticks() {
        let alt = m(&[ALT]);
        let (ran, starting, esc) = within(move || {
            let (s, rx) = streamed();
            for (t, mods) in [(0.0, alt), (0.1, N), (0.2, alt), (0.3, N)] {
                s.event(Input::Flags { mods }, t, ENV);
            }
            let ran = turns(&s, &rx, 0.5);
            // The session isn't recording, and no Start is on its way: the lock is stale, so Esc goes on.
            (ran, s.starting.load(Ordering::SeqCst), s.event(Input::Press { code: ESC, mods: N, repeat: false }, 1.0, ENV))
        });
        assert_eq!(ran, [START, Do::Lock]);
        assert_eq!(starting, 0, "the Start that ran was reported");
        assert!(!esc);
        // A quick tap with no answer to run: the loop's tick drops it.
        let ran = within(move || {
            let (s, rx) = streamed();
            s.event(Input::Flags { mods: alt }, 0.0, ENV);
            s.event(Input::Flags { mods: N }, 0.1, ENV);
            turns(&s, &rx, 1.0)
        });
        assert_eq!(ran, [START, Do::Drop]);
    }

    // Trial 5 C424: the loop waits with no timeout while nothing is held, recording locked or waiting for a second tap,
    // polls while a press is held, and waits for a quick tap only until its window ends.
    #[test]
    fn the_streams_loop_wakes_only_for_a_press_held_or_a_quick_taps_window() {
        let alt = m(&[ALT]);
        let (s, _rx) = streamed();
        assert_eq!(s.wait(0.0), None, "idle");
        s.event(Input::Flags { mods: alt }, 0.0, ENV);
        assert_eq!(s.wait(0.05), Some(Duration::from_millis(50)), "held");
        s.event(Input::Flags { mods: N }, 0.1, ENV);
        let left = s.wait(0.2).unwrap().as_secs_f64();
        assert!((left - 0.2).abs() < 1e-9, "the window ends at 0.4: {left}");
        assert_eq!(s.wait(0.5), Some(Duration::ZERO), "overdue: tick at once");
        s.event(Input::Flags { mods: alt }, 0.2, REC);
        s.event(Input::Flags { mods: N }, 0.3, REC);
        assert_eq!(s.wait(0.4), None, "locked");
    }

    // AC49
    #[test]
    fn the_meeting_key_toggles_once_per_press_and_only_exactly() {
        let ca = m(&[CTRL, ALT]);
        let s = with(&voice(true, "Fn", None, None, None), &notes(true, "Ctrl+Alt+KeyM"));
        assert_eq!(press(&s, 0.0, M, ca), (vec![Do::ToggleMeeting], true));
        assert_eq!(s.ev(Input::Press { code: M, mods: ca, repeat: true }, 0.1, ENV), (vec![], true));
        assert_eq!(release(&s, 0.2, ca), []);
        assert_eq!(press(&s, 0.3, M, m(&[CTRL, ALT, SHIFT])), (vec![], false));
    }

    // AC70
    #[test]
    fn one_press_that_matches_two_keys_is_a_clash() {
        let n = notes(false, "");
        let says = |a: &str, b: &str| clash(&voice(true, a, Some(b), None, None), &n, Side::Voice).is_some();
        assert!(says("Ctrl+Alt", "Alt+Ctrl"));
        assert!(says("Alt", "LAlt"));
        assert!(says("Alt+Space", "Alt+Space"));
        assert!(says("Cmd+Shift+D", "Super+Shift+KeyD"));
        assert!(!says("LAlt", "RAlt"));
        assert!(!says("Ctrl+Alt", "Ctrl+Alt+Super"));
        assert!(!says("Ctrl+Alt", "Ctrl+Alt+KeyC"));
        assert!(!says("Fn", "Fn+Ctrl"));
    }

    // AC78
    #[test]
    fn fn_and_a_set_work_without_input_monitoring() {
        let ca = m(&[CTRL, ALT]);
        let s = of(&voice(true, "Fn", Some("Ctrl+Alt"), None, None));
        let no = Env { live: &|| false, input: false };
        assert_eq!(s.ev(Input::Flags { mods: m(&[FN]) }, 0.0, no).0, [START]);
        assert_eq!(s.ev(Input::Flags { mods: N }, 0.5, no).0, [Do::Stop]);
        assert_eq!(s.ev(Input::Flags { mods: ca }, 1.0, no).0, [START]);
        assert_eq!(s.ev(Input::Flags { mods: N }, 1.5, no).0, [Do::Stop]);
    }

    // AC80
    #[test]
    fn a_keyed_shortcuts_modifiers_let_go_with_no_key_seen_ask_for_input_monitoring_once() {
        let alt = m(&[ALT]);
        let no = Env { live: &|| false, input: false };
        let s = of(&voice(true, "Alt+Space", None, None, None));
        assert_eq!(s.ev(Input::Flags { mods: alt }, 0.0, no).0, []);
        assert_eq!(s.ev(Input::Flags { mods: N }, 0.3, no).0, [Do::NeedsInput]);
        s.ev(Input::Flags { mods: alt }, 1.0, no);
        assert_eq!(s.ev(Input::Flags { mods: N }, 1.3, no).0, [], "once in a run");
        let s = of(&voice(true, "Alt+Space", None, None, None));
        s.ev(Input::Flags { mods: alt }, 0.0, ENV);
        assert_eq!(s.ev(Input::Flags { mods: N }, 0.3, ENV).0, [], "allowed");
        let s = of(&voice(true, "Alt+Space", None, None, None));
        s.ev(Input::Flags { mods: alt }, 0.0, no);
        s.ev(Input::Release { mods: alt }, 0.1, no);
        assert_eq!(s.ev(Input::Flags { mods: N }, 0.3, no).0, [], "a key was seen");
    }

    #[test]
    fn a_side_named_key_is_spoken_with_its_side() {
        assert_eq!(spoken("Ctrl+Alt+Super+Shift"), "Control Option Command Shift");
        assert_eq!(spoken("Ctrl+LAlt"), "Control Left Option");
        assert_eq!(spoken("RShift"), "Right Shift");
        assert_eq!(spoken("Fn+Ctrl"), "fn Control");
    }

    #[test]
    fn the_tap_starts_for_a_voice_key_a_meeting_key_or_the_recorder_and_not_when_both_are_off() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();
        let s = Shortcuts::new(Box::new(move || { c.fetch_add(1, Ordering::SeqCst); }), Box::new(|_| {}));
        s.sync_voice(&voice(false, "Alt+Space", None, None, None), 0.0);
        s.sync_meeting(&notes(true, ""));
        assert_eq!(count.load(Ordering::SeqCst), 0);
        s.pause(true, &voice(false, "Alt+Space", None, None, None), &notes(false, ""), 0.0);
        assert!(count.load(Ordering::SeqCst) > 0);
        let s = Shortcuts::new(Box::new(move || { count.fetch_add(1, Ordering::SeqCst); }), Box::new(|_| {}));
        s.sync_meeting(&notes(true, "Alt+KeyM"));
    }

    /// A tiny random source for the property test.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    // AC71, Must never happen 1
    #[test]
    fn over_random_events_only_a_shortcuts_own_key_press_or_a_cancelling_esc_is_consumed() {
        let pool = ["Alt", "Ctrl+Alt", "LAlt", "RCtrl+Shift", "Fn", "Fn+Ctrl", "Alt+Space", "Ctrl+KeyD", "Super+KeyA", "Ctrl+Alt+KeyC", "F5", "Fn+KeyD"];
        let codes = [A, B, C, D, M, SPACE, ESC, 0x60];
        let sides = [Mods::of(CTRL, LEFT), Mods::of(CTRL, RIGHT), Mods::of(ALT, LEFT), Mods::of(ALT, RIGHT), Mods::of(SUPER, LEFT), Mods::of(SHIFT, RIGHT), m(&[FN])];
        let mut r = Rng(0x9E37_79B9_7F4A_7C15);
        for run in 0..400 {
            let pick = |r: &mut Rng| pool[r.next(pool.len() as u64) as usize].to_string();
            let opt = |r: &mut Rng| (r.next(2) == 0).then(|| pick(r));
            let state = r.next(6); // 0 the lock on, 1 the lock off, 2 paused, 3 voice off, 4 meeting off, 5 no key events
            let (key, key2, clean) = (pick(&mut r), opt(&mut r), opt(&mut r));
            let mut v = voice(state != 3, &key, key2.as_deref(), clean.as_deref(), None);
            v.double_tap_lock = state != 1;
            v.double_tap_only = r.next(3) == 0;
            let n = notes(state != 4, ["Ctrl+Alt+KeyM", "Alt+KeyM", "F5"][r.next(3) as usize]);
            let s = with(&v, &n);
            if state == 2 {
                s.pause(true, &v, &n, 0.0);
            }
            let mut held = Mods::NONE;
            let mut t = 0.0;
            for _ in 0..60 {
                t += r.next(600) as f64 / 1000.0;
                let e = match r.next(if state == 5 { 3 } else { 6 }) {
                    0 | 1 => {
                        let side = sides[r.next(sides.len() as u64) as usize];
                        // Sometimes everything is let go at once, so quick taps, second presses and locks come up (trial 6 C521).
                        held = if r.next(3) == 0 { Mods::NONE } else { Mods(held.0 ^ side.0) };
                        Input::Flags { mods: held }
                    }
                    2 => match r.next(3) {
                        0 => Input::Click,
                        1 => Input::CatchUp { code: (r.next(2) == 0).then_some(A), mods: held },
                        _ => {
                            s.tick(t); // a moment with no event
                            continue;
                        }
                    },
                    3 | 4 => Input::Press { code: codes[r.next(codes.len() as u64) as usize], mods: held, repeat: r.next(4) == 0 },
                    _ => Input::Release { mods: held },
                };
                let recording = r.next(2) == 0;
                let busy = !s.state.lock().unwrap().paused && s.state.lock().unwrap().slots.iter().any(|x| x.p.state != Press::Idle);
                let consumed = s.event(e, t, Env { live: &|| recording, input: r.next(2) == 0 });
                s.took(); // the stream ran them, so `recording` alone says whether a dictation records
                // With no wait, the loop blocks until an answer comes: a tick then would have had nothing to do (trial 6 C521).
                if s.wait(t).is_none() {
                    s.tick(t + 1.0);
                    assert_eq!(s.took(), [], "run {run}: a tick took something while the loop would block");
                }
                let paused = state == 2;
                let own = |k: &str, on: bool| on && voice::parse(k).is_some_and(|h| matches!(e, Input::Press { code, mods, .. } if h.key == Some(code) && mods.exactly(h.mods)));
                let allowed = !paused
                    && (v.keys().iter().any(|(k, _)| own(k, v.on))
                        || own(&n.key, n.on)
                        || matches!(e, Input::Press { code: ESC, .. }) && (recording || busy));
                assert!(!consumed || allowed, "run {run}: {e:?} consumed with {v:?} {n:?}");
                if matches!(e, Input::Flags { .. } | Input::Click | Input::Release { .. } | Input::CatchUp { .. }) {
                    assert!(!consumed);
                }
            }
        }
    }
    #[test]
    fn spoken_keys_read_as_the_settings_page_says_them() {
        for (k, says) in [
            ("Alt+Space", "Option Space"), ("Ctrl+Shift+KeyC", "Control Shift C"), ("PageDown", "Page Down"), ("PageUp", "Page Up"),
            ("Fn", "fn"), ("Ctrl+Alt+KeyM", "Control Option M"), ("Super+Digit1", "Command 1"), ("Alt+Enter", "Option Return"),
            ("Ctrl+ArrowLeft", "Control ←"), ("Alt+Comma", "Option ,"), ("Alt+Backslash", "Option \\"), ("End", "End"),
        ] {
            assert_eq!(spoken(k), says);
        }
    }

    #[test]
    fn a_repeated_voice_key_names_the_action_that_had_it_first_on_or_off() {
        let n = notes(false, "");
        for (v, says) in [
            (voice(true, "Alt+Space", Some("Fn"), Some("Alt+C"), None), None),
            (voice(true, "Fn", Some("Fn"), None, None), Some("fn is already the Dictate shortcut. Pick another key.")),
            (voice(false, "Alt+Space", None, Some("Alt+Space"), None), Some("Option Space is already the Dictate shortcut. Pick another key.")),
            (voice(true, "Fn", Some("PageDown"), Some("Alt+Space"), Some("PageDown")), Some("Page Down is already the Dictate shortcut. Pick another key.")),
            (voice(true, "Fn", Some("PageDown"), Some("Alt+Space"), Some("Alt+Space")), Some("Option Space is already the Dictate with cleanup shortcut. Pick another key.")),
        ] {
            assert_eq!(clash(&v, &n, Side::Voice).as_deref(), says);
        }
    }

    #[test]
    fn any_voice_key_equal_to_the_meeting_key_is_refused_from_the_voice_side_naming_recording() {
        let n = notes(true, "Ctrl+Alt+KeyM");
        let m = "Ctrl+Alt+KeyM";
        for v in [
            voice(true, m, None, None, None),
            voice(true, "Alt+Space", Some(m), None, None),
            voice(true, "Alt+Space", None, Some(m), None),
            voice(true, "Alt+Space", None, Some("Alt+C"), Some(m)),
        ] {
            assert_eq!(clash(&v, &n, Side::Voice).as_deref(), Some("Control Option M is already the Recording shortcut. Pick another key."));
        }
    }

    #[test]
    fn the_meeting_key_equal_to_a_voice_key_is_refused_from_the_meeting_side_naming_that_action() {
        let n = notes(true, "Ctrl+Alt+KeyM");
        let m = "Ctrl+Alt+KeyM";
        assert_eq!(clash(&voice(true, "Alt+Space", Some(m), None, None), &n, Side::Meeting).as_deref(), Some("Control Option M is already the Dictate shortcut. Pick another key."));
        assert_eq!(clash(&voice(true, "Alt+Space", None, Some(m), None), &n, Side::Meeting).as_deref(), Some("Control Option M is already the Dictate with cleanup shortcut. Pick another key."));
        assert_eq!(clash(&all(), &n, Side::Meeting), None);
    }

    #[test]
    fn keys_clash_whether_a_feature_is_on_or_off_but_no_key_never_clashes() {
        let m = "Alt+Space";
        for (von, non) in [(true, true), (true, false), (false, true), (false, false)] {
            let (v, n) = (voice(von, "Alt+Space", None, None, None), notes(non, m));
            assert!(clash(&v, &n, Side::Voice).is_some() && clash(&v, &n, Side::Meeting).is_some(), "voice {von}, notes {non}");
        }
        assert_eq!(clash(&voice(true, "Alt+Space", None, None, None), &notes(true, ""), Side::Voice), None);
        assert_eq!(clash(&voice(true, "Alt+Space", None, None, None), &notes(true, ""), Side::Meeting), None);
    }

    #[test]
    fn a_save_is_refused_only_for_a_clash_it_brings_in() {
        let (n, m) = (notes(false, "Ctrl+Alt+KeyM"), "Ctrl+Alt+KeyM");
        let (old, clashing) = (voice(true, "Alt+Space", None, None, None), voice(true, m, None, None, None));
        let says = Some("Control Option M is already the Recording shortcut. Pick another key.".to_string());
        assert_eq!(refused((&old, &n), (&clashing, &n), Side::Voice), says, "picking the meeting key");
        // Saved before the check existed: turning voice typing off, or back on, still saves.
        let off = voice(false, m, None, None, None);
        assert_eq!(refused((&clashing, &n), (&off, &n), Side::Voice), None);
        assert_eq!(refused((&off, &n), (&clashing, &n), Side::Voice), None);
        assert_eq!(refused((&clashing, &n), (&clashing, &notes(true, m)), Side::Meeting), None, "turning notes on");
        // A second, different clash is still refused.
        let both = voice(true, m, None, Some("Alt+Space"), Some("Alt+Space"));
        assert!(refused((&clashing, &n), (&both, &n), Side::Voice).is_some());
    }

}
