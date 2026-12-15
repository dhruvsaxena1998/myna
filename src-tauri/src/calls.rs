//! Calls without the extension (#214): which call apps hold the mic, read from Core Audio every 500 ms. A call app
//! that holds it long enough is offered as a meeting; during a recording, the call app leaving starts a 30 s
//! countdown to a stop the user can cancel. The timing lives in `Watcher`, which tests drive with a fake clock.

use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, c_char, c_void};

/// One app using the mic or playing sound, as Core Audio sees it (helpers folded into their app).
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
pub struct App {
    pub bundle: String,
    pub name: String,
    pub input: bool,
    pub output: bool,
}

unsafe extern "C" {
    fn myna_audio_apps() -> *mut c_char;
    fn myna_mic_buttons(labels: *const c_char) -> *mut c_char;
    fn myna_mic_buttons_done(last: bool);
    fn myna_gather_bar(prefix: *const c_char) -> *mut c_char;
    fn myna_gather_on_mic(prefix: *const c_char) -> i32;
    fn myna_webkit_on_mic() -> bool;
    fn myna_default_mic() -> *mut c_char;
    fn free(p: *mut c_void);
}

/// The apps using the mic or playing sound now; none when Core Audio couldn't be read.
pub fn read() -> Option<Vec<App>> {
    let p = unsafe { myna_audio_apps() };
    if p.is_null() {
        return None;
    }
    let json = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    serde_json::from_str(&json).ok()
}

const SLACK: &str = "com.tinyspeck.slackmacgap";
/// The call apps: bundle, how the offer names it, how long it must hold the mic (ms), and whether it lets go of the mic
/// when the user mutes: Gather does outside a conversation, which is what's left to go by when its toolbar can't be read. A
/// browser holds it and is read by its mic button only. Slack and Teams wait 1 s, so the offer shows as the call starts
/// (a clip held longer is offered too). Browsers wait 20 s because voice notes and dictation fields open the mic for a few
/// seconds; sitting in a Gather space holds it too.
const CALL_APPS: [(&str, &str, i64, bool); 12] = [
    (SLACK, "Slack", 1_000, false),
    ("com.microsoft.teams2", "Microsoft Teams", 1_000, false),
    ("com.microsoft.teams", "Microsoft Teams", 1_000, false),
    ("com.gather.GatherV2", "Gather", 20_000, true),
    ("com.gather.Gather", "Gather", 20_000, true),
    ("com.google.Chrome", "Call in Chrome", 20_000, false),
    ("company.thebrowser.Browser", "Call in Arc", 20_000, false),
    ("com.brave.Browser", "Call in Brave", 20_000, false),
    ("com.microsoft.edgemac", "Call in Edge", 20_000, false),
    ("com.apple.Safari", "Call in Safari", 20_000, false),
    ("org.mozilla.firefox", "Call in Firefox", 20_000, false),
    ("com.officecommun.search", "Call in Search", 20_000, false),
];

/// Whether `bundle` is a call app that lets go of the mic when the user mutes.
fn lets_go_when_muted(bundle: &str) -> bool {
    CALL_APPS.iter().any(|a| a.0 == bundle && a.3)
}

fn call_app(bundle: &str) -> Option<(&'static str, i64)> {
    // Safari's audio can show up as its WebKit GPU process.
    let bundle = if bundle == "com.apple.WebKit.GPU" { "com.apple.Safari" } else { bundle };
    CALL_APPS.iter().find(|a| a.0 == bundle).map(|a| (a.1, a.2))
}

/// A drop this short in holding the mic doesn't break a run.
const DROP: i64 = 2_000;
/// A gap this long between polls (sleep) restarts every clock.
const GAP: i64 = 10_000;
/// A dismissed app is asked about again only after it's been off the mic this long.
const SNOOZE: i64 = 60_000;
/// An app that lets go of the mic when the user mutes must be gone this long before the countdown starts. Any other
/// app's leaving starts it at once, so nothing said after the call is recorded.
const ABSENT: i64 = 3_000;
/// How long the countdown gives the user, or the app, to come back.
const GRACE: i64 = 30_000;
/// How long after the Mac's microphone changed a drop is taken for the switch: a browser let go 4 to 8 s after it, on a
/// real switch to AirPods.
const SWITCH: i64 = 10_000;
/// How long Gather must be off the mic for its toolbar to teach what muted and outside a conversation look like.
const LEARN: i64 = 10_000;
/// How long a read of Gather's toolbar counts.
const READ: i64 = 3_000;
/// How long after a start by hand a mic button can still say which app is the call.
const GUESS: i64 = 5_000;
/// Playing sound counts as in the call only this long after the app last held the mic: muted, some apps let go of
/// it, but Gather and browsers keep their sound open between calls, which would hold the recording open forever.
const MUTED: i64 = 10 * 60_000;

/// The offer: "Meeting detected" (or "Huddle detected"), what it is, and the app's name to tag the meeting with.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Offer {
    pub title: &'static str,
    pub label: String,
    pub name: String,
    /// The last recording was just ended and saved for this call.
    pub saved: bool,
}

/// What the watcher wants shown or done.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    Offer(Offer),
    /// The offer goes away: the call app left, or a recording started.
    Withdraw,
    /// "Call ended. Stopping in 30 s": nothing is recorded meanwhile, and the stop comes at this time (unix ms).
    Countdown(i64),
    /// The same app is in a call again: "Resume" or "New recording", or the stop at this time. Nothing is recorded
    /// meanwhile, since it may be another call.
    Back(i64),
    /// The recording goes on with its call, or it stopped: any question is off.
    Cancel,
    Stop,
    /// The call ended and nothing is asked ("Stop when the call ends" is off, or the user kept recording): the mic is
    /// live from here, whatever the call's button said last.
    Live,
    /// A new call while the recording goes on after its own: "New recording" ends this one for it. Ignored, this one goes on without the call.
    Fresh(Offer),
    /// The fresh offer timed out: the call state clears, the recording and its call state stay as they were.
    Expire,
}

/// Since when, and until when last, an app has held the mic.
struct Run {
    since: i64,
    last: i64,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    In,
    /// The call ended: the pill asks until this time.
    Ended(i64),
    /// The app is in a call again: the pill asks until this time.
    Back(i64),
    /// The call ended and the recording goes on without one.
    Over,
}

/// The call being recorded. One recording is one app's call: no other app's call is ever added to it.
struct End {
    bundle: String,
    /// When it was last in the call, and last on the mic.
    present: i64,
    mic: i64,
    /// Its mic button was read, so it holds the mic while muted: letting go is the end, whatever another tab plays.
    button: bool,
    /// Gather's toolbar said when this call was on: its mic alone never brings the call back.
    told: bool,
    phase: Phase,
    /// Since when it's been on the mic again after the call ended.
    again: Option<i64>,
    /// Until then, another app's mic button says that one is the call: a start by hand only guessed.
    guess: i64,
}

impl End {
    fn new(bundle: String, now: i64, button: bool, guess: i64) -> End {
        End { bundle, present: now, mic: now, button, told: false, phase: Phase::In, again: None, guess }
    }
}

#[derive(Default)]
pub struct Watcher {
    runs: HashMap<String, Run>,
    names: HashMap<String, String>,
    snoozed: HashSet<String>,
    offered: Option<String>,
    end: Option<End>,
    /// The recording goes on after its call: nothing is asked for the rest of it, and no call is added.
    kept: bool,
    recording: bool,
    last: Option<i64>,
    /// When each app's mic button was last read: it's in a call, not a voice search.
    buttons: HashMap<String, i64>,
    /// The Mac's microphone, and when it last changed.
    mic: Option<String>,
    switched: Option<i64>,
    /// A new call's offer while the recording goes on after its own, until this time.
    fresh: Option<(String, i64)>,
    /// A new call that came during a dictation: offered after it.
    owed: Option<String>,
    /// When a recording was ended for a new call, so its offer says it's saved.
    saved: Option<i64>,
    /// One recording is being stopped and the next started: nothing is said until that's done.
    renewing: bool,
    /// Whether the user is in a conversation in Gather, and when that was read.
    inside: Option<(bool, i64)>,
    /// When a stop was said: what's still read of that recording counts for nothing.
    stopping: Option<i64>,
}

impl Watcher {
    /// One poll at `now` (unix ms). `apps` is none when the read failed: that changes nothing, so an error never ends a
    /// call and never brings one back. `offer` and `stop` are the two settings; `offer` is also off while dictating.
    pub fn poll(&mut self, now: i64, apps: Option<&[App]>, recording: bool, offer: bool, stop: bool) -> Vec<Do> {
        let mut out = vec![];
        if self.renewing {
            return out;
        }
        if self.last.is_some_and(|l| now - l > GAP) {
            self.runs.clear();
            if let Some(e) = self.end.as_mut().filter(|e| e.phase == Phase::In) {
                (e.present, e.mic) = (now, now);
            }
        }
        self.last = Some(now);
        // Gather holds the mic outside a conversation, and its sound too. When its toolbar says which, that's the call.
        let gather = self.gather(now);
        let told: Option<Vec<App>> = apps.filter(|_| gather.is_some()).map(|apps| {
            apps.iter().cloned().map(|a| if lets_go_when_muted(&a.bundle) { App { input: gather == Some(true), output: false, ..a } } else { a }).collect()
        });
        let apps = told.as_deref().or(apps);
        if let Some(apps) = apps {
            for a in apps.iter().filter(|a| a.input && call_app(&a.bundle).is_some()) {
                let r = self.runs.entry(a.bundle.clone()).or_insert(Run { since: now, last: now });
                if now - r.last > DROP {
                    r.since = now;
                }
                r.last = now;
                self.names.insert(a.bundle.clone(), a.name.clone());
            }
            self.runs.retain(|_, r| now - r.last < SNOOZE);
            let runs = &self.runs;
            self.snoozed.retain(|b| runs.contains_key(b));
        }
        if recording != self.recording {
            self.recording = recording;
            if recording {
                self.watch(now);
            } else {
                let over = self.end.take().filter(|e| e.phase != Phase::In);
                if let Some(e) = &over {
                    self.snoozed.remove(&e.bundle); // its call was over: the next one is offered
                }
                let asking = over.is_some_and(|e| e.phase != Phase::Over);
                (self.stopping, self.owed) = (None, None);
                if self.fresh.take().is_some() || asking {
                    out.push(Do::Cancel);
                }
            }
        }
        self.offer(now, offer && !recording, &mut out);
        if let Some(t) = self.stopping {
            if now - t < DROP {
                return out;
            }
            self.stopping = None; // another recording began in between
            self.watch(now);
        }
        if recording {
            self.end(now, apps, offer, stop, &mut out);
        }
        out
    }

    /// A recording started: watch the offered call app, else the call app holding the mic; none, no end watch.
    /// That app won't be offered again until it has been off the mic a while.
    fn watch(&mut self, now: i64) {
        self.kept = false;
        let held = self.offered.clone().or_else(|| {
            let mut held: Vec<_> = self.runs.iter().filter(|(_, r)| r.last == now).map(|(b, _)| b.clone()).collect();
            held.sort();
            held.into_iter().next()
        });
        let offered = self.offered.is_some();
        self.end = held.map(|bundle| {
            self.snoozed.insert(bundle.clone());
            let guess = if offered { now } else { now + GUESS };
            End::new(bundle, now, false, guess)
        });
    }

    /// What the pill says about `bundle`'s call.
    fn words(&self, bundle: &str, saved: bool) -> Offer {
        let title = if bundle == SLACK { "Huddle detected" } else { "Meeting detected" };
        Offer { title, label: call_app(bundle).map(|a| a.0).unwrap_or_default().into(), name: self.names.get(bundle).cloned().unwrap_or_default(), saved }
    }

    fn offer(&mut self, now: i64, on: bool, out: &mut Vec<Do>) {
        if let Some(b) = &self.offered {
            let gone = self.runs.get(b).is_none_or(|r| now - r.last > DROP);
            if !on || gone {
                self.offered = None;
                out.push(Do::Withdraw);
            }
        }
        if !on || self.offered.is_some() {
            return;
        }
        if let Some(b) = self.ready(now) {
            let saved = self.saved.take().is_some_and(|at| now - at < GRACE);
            out.push(Do::Offer(self.words(&b, saved)));
            self.offered = Some(b);
        }
    }

    /// The call app holding the mic now, long enough to count as a call (first by bundle), unless snoozed.
    fn ready(&self, now: i64) -> Option<String> {
        self.calls(now).into_iter().find(|b| !self.snoozed.contains(b))
    }

    /// The apps in a call now: on the mic with a mic button read, or for as long as an offer needs.
    fn calls(&self, now: i64) -> Vec<String> {
        let call = |b: &String, r: &Run| r.last == now && (self.buttons.get(b).is_some_and(|t| *t >= r.since) || call_app(b).is_some_and(|(_, hold)| now - r.since >= hold));
        let mut calls: Vec<_> = self.runs.iter().filter(|(b, r)| call(b, r)).map(|(b, _)| b.clone()).collect();
        calls.sort();
        calls
    }

    /// The call that began after `e`'s ended, if one did: another app's that wasn't on the mic before, or the same app's.
    fn next_call(&self, now: i64, e: &End) -> Option<String> {
        // With nothing asked, an app that let go of the mic never counts as gone: a call since then is a later one.
        let left = if e.phase == Phase::In { e.mic } else { e.present };
        self.calls(now).into_iter().find(|b| if *b == e.bundle { self.again(now, e) } else { self.runs[b].since > left })
    }

    /// Whether `e`'s app is in a call again, not just on the mic for a moment.
    fn again(&self, now: i64, e: &End) -> bool {
        e.again.is_some_and(|t| self.buttons.get(&e.bundle).is_some_and(|b| *b >= t) || call_app(&e.bundle).is_some_and(|(_, hold)| now - t >= hold))
    }

    fn end(&mut self, now: i64, apps: Option<&[App]>, offer: bool, stop: bool, out: &mut Vec<Do>) {
        // Started before the call app took the mic: the first one to hold it as long as an offer needs is the call.
        // Gather's mic says its mute, so it's followed at once.
        if self.end.is_none() && let Some(b) = self.ready(now).or_else(|| self.runs.iter().find(|(b, r)| r.last == now && lets_go_when_muted(b)).map(|(b, _)| b.clone())) {
            self.snoozed.insert(b.clone());
            self.end = Some(End::new(b, now, false, now));
        }
        if self.fresh.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.fresh = None;
            out.push(Do::Expire);
        }
        if offer && let Some(b) = self.owed.take_if(|b| self.runs.get(b).is_none_or(|r| r.last == now)) && self.runs.contains_key(&b) {
            self.propose(now, b, offer, out);
        }
        let Some(mut e) = self.end.take() else { return };
        let ask = stop && !self.kept;
        e.told |= lets_go_when_muted(&e.bundle) && self.gather(now).is_some();
        let lets_go = lets_go_when_muted(&e.bundle) && self.gather(now).is_none() && !(e.told && e.phase != Phase::In);
        if let Some(apps) = apps {
            // Two copies of a browser are two entries: the call is over when neither is in it.
            let (input, output) = apps.iter().filter(|a| a.bundle == e.bundle).fold((false, false), |(i, o), a| (i || a.input, o || a.output));
            if input {
                e.mic = now;
            }
            // In the call while it holds the mic, or plays sound having held it lately (muted).
            let present = input || (!e.button && output && now - e.mic < MUTED);
            e.again = if e.phase == Phase::In || !input { None } else { e.again.or(Some(now)) };
            match e.phase {
                Phase::In if present && (input || ask || !lets_go) => e.present = now,
                // Gone from the mic may only be muted for an app that lets go of it, so it waits, and never goes live by
                // itself.
                Phase::In if lets_go && !ask => {
                    if let Some(b) = self.next_call(now, &e).filter(|b| !self.snoozed.contains(b)) {
                        self.propose(now, b, offer, out);
                    }
                }
                Phase::In if lets_go && now - e.present < ABSENT => {}
                Phase::In if ask => {
                    e.phase = Phase::Ended(now + GRACE);
                    out.push(Do::Countdown(now + GRACE));
                }
                // A short drop isn't the end, so it never unmutes someone still in the call.
                Phase::In if now - e.present >= DROP => {
                    // From here it's as if the user kept recording: only the mic, and no later call in this meeting.
                    (self.fresh, self.owed, self.kept) = (None, None, true);
                    e.phase = Phase::Over;
                    out.push(Do::Live);
                }
                Phase::In => {}
                // "Stop when the call ends" was turned off while the pill asked.
                Phase::Ended(_) | Phase::Back(_) if !ask => {
                    let back = present || lets_go;
                    (e.phase, e.present) = (if back { Phase::In } else { Phase::Over }, if back { now } else { e.present });
                    out.push(if back { Do::Cancel } else { Do::Live });
                }
                // Only two returns go on by themselves: an app that lets go of the mic for every mute, and a short drop
                // while the Mac's microphone changed. Any other may be a new call.
                Phase::Ended(_) if present && (lets_go || (now - e.present <= DROP && self.switched.is_some_and(|t| now - t <= SWITCH))) => {
                    (e.phase, e.present) = (Phase::In, now);
                    out.push(Do::Cancel);
                }
                Phase::Ended(_) if input && self.again(now, &e) => {
                    e.phase = Phase::Back(now + GRACE);
                    out.push(Do::Back(now + GRACE));
                }
                Phase::Back(until) if !input => {
                    e.phase = Phase::Ended(until);
                    out.push(Do::Countdown(until));
                }
                Phase::Over => {
                    if let Some(b) = self.next_call(now, &e) {
                        // Only its mute is followed: muted there, the mic is silent here too.
                        let button = self.buttons.get(&b).is_some_and(|t| *t > e.present);
                        self.propose(now, b.clone(), offer, out);
                        e = End::new(b, now, button, now);
                    }
                }
                _ => {}
            }
        }
        if let Phase::Ended(until) | Phase::Back(until) = e.phase {
            // Another app's call is another meeting: this one is saved at once, and that one is offered.
            let other = self.next_call(now, &e).filter(|b| *b != e.bundle);
            if other.is_some() || now >= until {
                // This call is over, so whatever comes next, in this app or that one, is offered.
                self.snoozed.remove(&e.bundle);
                if let Some(b) = other {
                    self.snoozed.remove(&b);
                }
                (self.saved, self.stopping) = (Some(now), Some(now));
                return out.push(Do::Stop);
            }
        }
        self.end = Some(e);
    }

    /// A later call, `b`'s, while the recording goes on after its own: it's offered as its own meeting, never added.
    fn propose(&mut self, now: i64, b: String, offer: bool, out: &mut Vec<Do>) {
        self.snoozed.insert(b.clone());
        if offer {
            out.push(Do::Fresh(self.words(&b, false)));
            self.fresh = Some((b, now + GRACE));
        } else {
            self.owed = Some(b);
        }
    }

    /// `app`'s mic button was read while it held the mic, at `now`: it's in a call for certain. When a start by hand
    /// only guessed which app is the call, or found none, this one is.
    pub fn button(&mut self, now: i64, app: &str) {
        let Some(bundle) = self.names.iter().find(|(b, n)| *n == app && self.runs.contains_key(*b)).map(|(b, _)| b.clone()) else { return };
        self.buttons.insert(bundle.clone(), now);
        if !self.recording || self.renewing || self.stopping.is_some() {
            return;
        }
        match &mut self.end {
            Some(e) if e.bundle == bundle => e.button |= e.phase == Phase::In,
            // A recording never moves to another app's call.
            Some(e) if e.phase != Phase::In || e.button || now >= e.guess => {}
            _ => {
                self.snoozed.insert(bundle.clone());
                self.end = Some(End::new(bundle, now, true, now));
            }
        }
    }

    /// Whether the user is in a conversation in Gather, read at `now`.
    pub fn inside(&mut self, now: i64, inside: bool) {
        self.inside = Some((inside, now));
    }

    /// Whether the user is in a conversation in Gather; none when its toolbar isn't read.
    fn gather(&self, now: i64) -> Option<bool> {
        self.inside.filter(|(_, t)| now - t <= READ).map(|(inside, _)| inside)
    }

    /// The Mac's microphone at `now`, so a drop from switching it isn't taken for the call's end.
    pub fn mic(&mut self, now: i64, mic: Option<String>) {
        if mic.is_some() && mic != self.mic {
            if self.mic.is_some() {
                self.switched = Some(now);
            }
            self.mic = mic;
        }
    }

    /// The app whose call is being recorded, by name: only its mute counts. None before a call and after one.
    pub fn app(&self) -> Option<(String, String)> {
        let e = self.end.as_ref().filter(|e| e.phase != Phase::Over)?;
        Some((e.bundle.clone(), self.names.get(&e.bundle).cloned().unwrap_or_default()))
    }

    /// "Resume": the app's new call is the same meeting. Whether its mute is read; if not, the last call's is over.
    pub fn resume(&mut self, now: i64) -> bool {
        let Some(e) = &mut self.end else { return true };
        e.button = self.buttons.get(&e.bundle).is_some_and(|b| e.again.is_some_and(|t| *b >= t));
        (e.phase, e.present, e.mic, e.again) = (Phase::In, now, now, None);
        e.button
    }

    /// "New recording": this one ends, and the call the pill asked about gets its own. Its app and name, for `renewed`
    /// and the meeting. Polls say nothing until `renewed`.
    pub fn renew(&mut self) -> Option<(String, String)> {
        let bundle = self.fresh.take().map(|f| f.0).or_else(|| self.end.as_ref().map(|e| e.bundle.clone()))?;
        (self.end, self.renewing) = (None, true);
        let name = self.names.get(&bundle).cloned().unwrap_or_default();
        Some((bundle, name))
    }

    /// The next recording runs, for `bundle`'s call.
    pub fn renewed(&mut self, bundle: String) {
        (self.recording, self.renewing, self.offered) = (false, false, Some(bundle));
    }

    /// Whether an offer or a question is on screen.
    pub fn showing(&self) -> bool {
        self.offered.is_some() || self.fresh.is_some() || self.end.as_ref().is_some_and(|e| matches!(e.phase, Phase::Ended(_) | Phase::Back(_)))
    }

    /// The offer was dismissed: that app isn't asked about again until it's been off the mic for a minute.
    pub fn dismiss(&mut self) {
        self.fresh = None;
        if let Some(b) = self.offered.take() {
            self.snoozed.insert(b);
        }
    }

    /// The offered call's app name, to tag the meeting it starts with.
    pub fn offered_name(&self) -> Option<String> {
        self.offered.as_ref().and_then(|b| self.names.get(b).cloned())
    }

    /// Keep recording: the recording goes on without a call, and no countdown comes for the rest of it.
    pub fn keep(&mut self) {
        self.kept = true;
        if let Some(e) = &mut self.end {
            (e.phase, e.again) = (Phase::Over, None);
        }
    }
}

/// The mic buttons of call apps, lowercase: (its label while the user is muted, its label while live). A button names
/// what it does, so "turn on microphone" means the mic is off. A label matches when the button's starts with it.
const MIC_LABELS: [(&str, &str); 1] = [
    ("turn on microphone", "turn off microphone"), // Google Meet, in English
];

/// A call app's mic button as Accessibility shows it now.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Button {
    pub app: String,
    pub label: String,
}

/// The mic buttons of the apps using the mic right now; none without the Accessibility permission.
pub fn mic_buttons() -> Option<Vec<Button>> {
    let labels: Vec<&str> = MIC_LABELS.iter().flat_map(|(m, l)| [*m, *l]).collect();
    let labels = std::ffi::CString::new(serde_json::to_string(&labels).ok()?).ok()?;
    let p = unsafe { myna_mic_buttons(labels.as_ptr()) };
    if p.is_null() {
        return None;
    }
    let json = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    serde_json::from_str(&json).ok()
}

/// The recording ended: apps whose accessibility Myna turned up get it back as it was.
pub fn mic_buttons_done() {
    unsafe { myna_mic_buttons_done(false) }
}

/// Myna quits: the same, and no button is read after it, so none turns it back up.
pub fn mic_buttons_quit() {
    unsafe { myna_mic_buttons_done(true) }
}

/// The Mac's microphone now, by its id; none when it can't be read.
pub fn default_mic() -> Option<String> {
    let p = unsafe { myna_default_mic() };
    if p.is_null() {
        return None;
    }
    let id = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    Some(id)
}

/// Whether a WebKit browser (Safari, Search) is using the mic, which turns it down for every other app.
pub fn webkit_on_mic() -> bool {
    unsafe { myna_webkit_on_mic() }
}

/// Whether the user is muted in the call, and the app whose button says so; None when no button says. A button that
/// says live wins, so a second app showing muted never silences the user in the call they're talking in.
pub fn muted(buttons: &[Button]) -> Option<(bool, String)> {
    let says = |b: &Button, live: bool| {
        let l = b.label.to_lowercase();
        MIC_LABELS.iter().any(|(m, on)| l.starts_with(if live { on } else { m }))
    };
    let pick = |live: bool| buttons.iter().find(|b| says(b, live)).map(|b| (!live, b.app.clone()));
    pick(true).or_else(|| pick(false))
}

/// The Gather app's toolbar as Accessibility shows it: the mic button's look (its classes) and how many buttons there are.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Bar {
    pub app: String,
    pid: i32,
    look: Vec<String>,
    buttons: usize,
}

/// Gather's toolbar now; none when the app isn't open or its bar can't be found.
pub fn gather_bar() -> Option<Bar> {
    let p = unsafe { myna_gather_bar(c"com.gather.".as_ptr()) };
    if p.is_null() {
        return None;
    }
    let json = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    serde_json::from_str(&json).ok()
}

/// The mic button's class while muted and while live, and the most items outside a conversation (7 alone, 8 near people,
/// 10 inside one), in Gather 2 as of December 2026. Its classes are generated and may change with any release: then
/// they're learned.
const GATHER_LOOK: (&str, &str, usize) = ("jroftrm", "jroftrn", 9);

/// Whether the Gather app is on the mic; none when it isn't using Core Audio at all, or that can't be read.
pub fn gather_on_mic() -> Option<bool> {
    let p = unsafe { myna_gather_on_mic(c"com.gather.".as_ptr()) };
    (p >= 0).then_some(p == 1)
}

/// What Gather's toolbar means. Off the mic for a while, Gather is muted and outside a conversation, so that teaches the
/// look when it isn't the known one, and a longer toolbar. A shorter toolbar only means nobody is near. A shorter time may
/// be a mic switch or Gather starting.
#[derive(Default)]
pub struct BarWatch {
    off: Option<Bar>,
    still: Option<(Bar, i64)>,
}

impl BarWatch {
    /// One read at `now`, with whether Gather is on the mic: whether the user is muted, and whether they're in a
    /// conversation, which adds buttons. None when the look isn't known yet.
    pub fn read(&mut self, now: i64, bar: &Bar, on_mic: bool) -> Option<(bool, bool)> {
        // Another start of Gather may be another version.
        self.off.take_if(|b| b.pid != bar.pid);
        let (muted, live, outside) = GATHER_LOOK;
        let has = |class: &str| bar.look.iter().any(|c| c == class);
        let known = (has(muted) != has(live)).then(|| has(muted));
        if on_mic || known == Some(false) {
            self.still = None;
        } else if let Some((_, since)) = self.still.as_ref().filter(|(b, _)| b == bar) {
            if now - since >= LEARN {
                self.off = Some(bar.clone());
            }
        } else {
            self.still = Some((bar.clone(), now));
        }
        let quiet = known.or_else(|| self.off.as_ref().map(|off| bar.look == off.look))?;
        Some((quiet, bar.buttons > self.off.as_ref().map_or(outside, |off| off.buttons.max(outside))))
    }
}

/// The mic button a toolbar stands for, in the words of one that has a label.
pub fn as_button(app: &str, muted: bool) -> Button {
    let (off, on) = MIC_LABELS[0];
    Button { app: app.into(), label: if muted { off } else { on }.into() }
}

/// Muted in the call, for one recording at a time. A readable mic button says it best. Without one, the call apps
/// that let go of the mic when muted (`CALL_APPS`, Gather while its toolbar can't be read) letting go of it all is muted,
/// and taking it back is live; holding it alone proves nothing, since Meet holds it while muted. Browsers go by their mic button alone: one lets go
/// of the mic after a voice search or a closed call tab too. Other apps on the mic, such as Voice Memos, never count.
#[derive(Default)]
pub struct MicWatch {
    meeting: i64,
    seen: HashSet<String>,
    /// The app whose letting go muted the mic, until it takes it back.
    released: Option<String>,
}

impl MicWatch {
    /// Nothing is recording: forget the last meeting, so a new one, even with a deleted meeting's id, starts clean.
    pub fn idle(&mut self) {
        *self = MicWatch::default();
    }

    /// Reads `bundle`'s call from here, named `name`. An app that lets go of the mic when muted says it from the first
    /// read: on the mic is live, off it is muted.
    pub fn follow(&mut self, bundle: &str, name: &str) {
        self.idle();
        if lets_go_when_muted(bundle) {
            self.seen.insert(name.into());
            self.released = Some(name.into());
        }
    }

    /// One read during meeting `meeting`: the apps on the mic (None when Core Audio couldn't be read) and the mic
    /// buttons read. Whether the user is muted and the app that says so, or None to keep the last state.
    pub fn read(&mut self, meeting: i64, apps: Option<&[App]>, buttons: Option<&[Button]>) -> Option<(bool, String)> {
        if meeting != self.meeting {
            *self = MicWatch { meeting, ..if self.meeting == 0 { std::mem::take(self) } else { Default::default() } };
        }
        let holding: Vec<&App> = apps.into_iter().flatten().filter(|a| a.input && lets_go_when_muted(&a.bundle)).collect();
        self.seen.extend(holding.iter().map(|a| a.name.clone()));
        let button = buttons.and_then(muted);
        if button.is_some() {
            self.released = None;
            return button;
        }
        if apps.is_some() && holding.is_empty() && !self.seen.is_empty() {
            // `seen` isn't empty here, so `min` always has an app.
            let app = self.released.clone().unwrap_or_else(|| self.seen.iter().min().unwrap().clone());
            self.released = Some(app.clone());
            return Some((true, app));
        }
        if !holding.is_empty() && let Some(app) = self.released.take() {
            return Some((false, app));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button(app: &str, label: &str) -> Button {
        Button { app: app.into(), label: label.into() }
    }

    /// An app on the mic, with its real bundle for the call apps; any other name isn't a call app.
    fn on_mic(name: &str) -> App {
        let bundle = match name {
            "Gather" => "com.gather.GatherV2",
            "Gather (classic)" => "com.gather.Gather",
            "Brave Browser" => "com.brave.Browser",
            other => other, // not a call app
        };
        App { bundle: bundle.into(), name: name.into(), input: true, output: true }
    }

    #[test]
    fn the_call_app_letting_go_of_the_mic_mutes_and_taking_it_back_unmutes() {
        let mut w = MicWatch::default();
        assert_eq!(w.read(1, Some(&[]), None), None, "no app on the mic yet: nothing to say");
        assert_eq!(w.read(1, Some(&[on_mic("Gather")]), None), None, "holding the mic alone isn't proof of live");
        assert_eq!(w.read(1, Some(&[]), None), Some((true, "Gather".into())), "Gather let go: muted");
        assert_eq!(w.read(1, Some(&[]), None), Some((true, "Gather".into())));
        assert_eq!(w.read(1, None, None), None, "a failed read says nothing");
        assert_eq!(w.read(1, Some(&[on_mic("Gather")]), None), Some((false, "Gather".into())), "took it back: live");
        assert_eq!(w.read(1, Some(&[on_mic("Gather")]), None), None, "then holding it says nothing again");
        assert_eq!(w.read(2, Some(&[]), None), None, "a new meeting starts with no app seen");
    }

    #[test]
    fn a_meeting_that_reuses_a_deleted_meetings_id_starts_clean() {
        let mut w = MicWatch::default();
        w.read(5, Some(&[on_mic("Gather")]), None);
        w.idle();
        assert_eq!(w.read(5, Some(&[]), None), None, "the new meeting 5 never saw Gather");
    }

    #[test]
    fn a_browser_using_the_mic_briefly_in_a_recording_with_no_call() {
        let chrome = App { bundle: "com.google.Chrome".into(), name: "Google Chrome".into(), input: true, output: false };
        let mut w = MicWatch::default();
        assert_eq!(w.read(1, Some(&[]), None), None);
        assert_eq!(w.read(1, Some(&[chrome]), None), None);
        for _ in 0..2400 {
            assert_eq!(w.read(1, Some(&[]), None), None, "a browser goes by its mic button alone: the mic stays live");
        }
    }

    #[test]
    fn a_readable_button_wins_over_the_mic_being_held() {
        let mut w = MicWatch::default();
        let brave = [on_mic("Brave Browser")];
        assert_eq!(w.read(1, Some(&brave), Some(&[button("Brave Browser", "Turn on microphone")])), Some((true, "Brave Browser".into())));
        assert_eq!(w.read(1, Some(&brave), None), None, "the button out of sight: the last state stands");
        assert_eq!(w.read(1, Some(&brave), Some(&[button("Brave Browser", "Turn off microphone")])), Some((false, "Brave Browser".into())));
        assert_eq!(w.read(1, Some(&[]), None), None, "a browser letting go of the mic (the Meet tab closed) keeps the last state read");
    }

    #[test]
    fn one_call_app_letting_go_while_another_holds_the_mic_isnt_muted() {
        let mut w = MicWatch::default();
        w.read(1, Some(&[on_mic("Gather"), on_mic("Gather (classic)")]), None);
        assert_eq!(w.read(1, Some(&[on_mic("Gather (classic)")]), None), None);
    }

    #[test]
    fn an_app_that_isnt_a_call_app_letting_go_of_the_mic_never_mutes() {
        let mut w = MicWatch::default();
        w.read(1, Some(&[on_mic("Voice Memos")]), None);
        assert_eq!(w.read(1, Some(&[]), None), None, "a meeting recorded by hand keeps the user's side");
    }

    #[test]
    fn the_search_browser_is_a_call_app_like_the_others() {
        assert_eq!(call_app("com.officecommun.search"), Some(("Call in Search", 20_000)));
    }

    #[test]
    fn meets_button_says_muted_or_live_and_live_wins() {
        assert_eq!(muted(&[button("Brave Browser", "Turn on microphone")]), Some((true, "Brave Browser".into())));
        assert_eq!(muted(&[button("Brave Browser", "Turn off microphone (⌘ + d)")]), Some((false, "Brave Browser".into())));
        let both = [button("Search", "Turn on microphone"), button("Brave Browser", "Turn off microphone")];
        assert_eq!(muted(&both), Some((false, "Brave Browser".into())));
        assert_eq!(muted(&[button("Brave Browser", "Mute tab")]), None);
        assert_eq!(muted(&[]), None);
    }

    const CHROME: &str = "com.google.Chrome";
    const TEAMS: &str = "com.microsoft.teams2";

    fn app(bundle: &str, input: bool, output: bool) -> App {
        App { bundle: bundle.into(), name: bundle.rsplit('.').next().unwrap().into(), input, output }
    }
    fn mic(bundle: &str) -> Vec<App> {
        vec![app(bundle, true, true)]
    }

    /// Polls every 500 ms from `from` to `to` (inclusive) with the same apps, and gathers what came out.
    fn run(w: &mut Watcher, from: i64, to: i64, apps: Option<&[App]>, recording: bool) -> Vec<(i64, Do)> {
        (from..=to).step_by(500).flat_map(|t| w.poll(t, apps, recording, true, true).into_iter().map(move |d| (t, d))).collect()
    }

    fn offered(d: &[(i64, Do)]) -> Vec<(i64, String, &'static str)> {
        d.iter().filter_map(|(t, d)| if let Do::Offer(o) = d { Some((*t, o.label.clone(), o.title)) } else { None }).collect()
    }

    #[test]
    fn slack_and_teams_are_offered_after_1_s_and_a_browser_after_20_s() {
        let mut w = Watcher::default();
        assert_eq!(offered(&run(&mut w, 0, 5_000, Some(&mic(SLACK)), false)), [(1_000, "Slack".into(), "Huddle detected")]);
        let mut w = Watcher::default();
        assert_eq!(offered(&run(&mut w, 0, 5_000, Some(&mic(TEAMS)), false)), [(1_000, "Microsoft Teams".into(), "Meeting detected")]);
        let mut w = Watcher::default();
        assert_eq!(offered(&run(&mut w, 0, 25_000, Some(&mic(CHROME)), false)), [(20_000, "Call in Chrome".into(), "Meeting detected")]);
    }

    #[test]
    fn other_apps_and_short_browser_use_are_never_offered() {
        let mut w = Watcher::default();
        assert!(offered(&run(&mut w, 0, 60_000, Some(&mic("com.apple.VoiceMemos")), false)).is_empty());
        // A browser voice note: 6 s on the mic, off for 5 s, again.
        let mut w = Watcher::default();
        let mut d = run(&mut w, 0, 6_000, Some(&mic(CHROME)), false);
        d.extend(run(&mut w, 6_500, 11_000, Some(&[]), false));
        d.extend(run(&mut w, 11_500, 17_000, Some(&mic(CHROME)), false));
        assert!(offered(&d).is_empty());
    }

    #[test]
    fn a_drop_of_up_to_2_s_keeps_the_run_and_a_longer_one_restarts_it() {
        let mut w = Watcher::default();
        let mut d = run(&mut w, 0, 10_000, Some(&mic(CHROME)), false);
        d.extend(run(&mut w, 10_500, 12_000, Some(&[]), false)); // last seen 10 s, back at 12.5 s: 2.5 s apart is > 2 s
        d.extend(run(&mut w, 12_500, 40_000, Some(&mic(CHROME)), false));
        assert_eq!(offered(&d)[0].0, 32_500);
        let mut w = Watcher::default();
        let mut d = run(&mut w, 0, 10_000, Some(&mic(CHROME)), false);
        d.extend(run(&mut w, 10_500, 11_500, Some(&[]), false)); // back at 12 s: 2 s apart
        d.extend(run(&mut w, 12_000, 40_000, Some(&mic(CHROME)), false));
        assert_eq!(offered(&d)[0].0, 20_000);
    }

    #[test]
    fn a_gap_over_10_s_between_polls_restarts_the_clock() {
        let mut w = Watcher::default();
        let mut d = run(&mut w, 0, 15_000, Some(&mic(CHROME)), false);
        d.extend(run(&mut w, 30_000, 60_000, Some(&mic(CHROME)), false)); // the Mac slept 15 s
        assert_eq!(offered(&d)[0].0, 50_000);
    }

    #[test]
    fn the_offer_goes_when_the_app_leaves_and_comes_once_per_run() {
        let mut w = Watcher::default();
        let mut d = run(&mut w, 0, 5_000, Some(&mic(SLACK)), false);
        assert_eq!(offered(&d).len(), 1);
        d = run(&mut w, 5_500, 9_000, Some(&[]), false);
        assert_eq!(d.iter().filter(|(_, d)| *d == Do::Withdraw).count(), 1);
    }

    #[test]
    fn dismissing_snoozes_the_app_until_it_has_been_off_the_mic_for_60_s() {
        let mut w = Watcher::default();
        run(&mut w, 0, 2_000, Some(&mic(SLACK)), false);
        w.dismiss();
        assert!(offered(&run(&mut w, 2_500, 30_000, Some(&mic(SLACK)), false)).is_empty());
        run(&mut w, 30_500, 60_000, Some(&[]), false); // off 30 s: still snoozed
        assert!(offered(&run(&mut w, 60_500, 70_000, Some(&mic(SLACK)), false)).is_empty());
        run(&mut w, 70_500, 131_000, Some(&[]), false); // off over 60 s
        assert_eq!(offered(&run(&mut w, 131_500, 140_000, Some(&mic(SLACK)), false)).len(), 1);
    }

    #[test]
    fn nothing_is_offered_while_recording_or_with_the_setting_off_and_a_start_withdraws_it() {
        let mut w = Watcher::default();
        assert!(offered(&run(&mut w, 0, 5_000, Some(&mic(SLACK)), true)).is_empty());
        let mut w = Watcher::default();
        let d: Vec<_> = (0..=5_000).step_by(500).flat_map(|t| w.poll(t, Some(&mic(SLACK)), false, false, true)).collect();
        assert!(d.is_empty());
        let mut w = Watcher::default();
        run(&mut w, 0, 2_000, Some(&mic(SLACK)), false);
        assert_eq!(w.poll(2_500, Some(&mic(SLACK)), true, true, true), [Do::Withdraw]);
    }

    /// Starts recording a Teams call at 0 (it's held the mic since -5 s).
    fn in_a_call() -> Watcher {
        let mut w = Watcher::default();
        run(&mut w, -5_000, -500, Some(&mic(TEAMS)), false);
        run(&mut w, 0, 0, Some(&mic(TEAMS)), true);
        w
    }

    #[test]
    fn the_call_app_leaving_starts_the_countdown_at_once_and_30_s_later_it_stops() {
        let mut w = in_a_call();
        let d = run(&mut w, 500, 40_000, Some(&[]), true);
        assert_eq!(d, [(500, Do::Countdown(30_500)), (30_500, Do::Stop)]);
    }

    #[test]
    fn playing_sound_without_the_mic_is_still_in_the_call() {
        let mut w = in_a_call();
        assert!(run(&mut w, 500, 60_000, Some(&[app(TEAMS, false, true)]), true).is_empty()); // muted in Meet
    }

    #[test]
    fn a_failed_read_never_stops_a_recording() {
        let mut w = in_a_call();
        assert!(run(&mut w, 500, 120_000, None, true).is_empty());
        let mut w = in_a_call();
        let mut d = run(&mut w, 500, 5_000, Some(&[]), true);
        d.extend(run(&mut w, 5_500, 20_000, None, true));
        assert_eq!(d, [(500, Do::Countdown(30_500))], "nor does it bring an ended call back");
    }

    #[test]
    fn keep_recording_turns_the_end_watch_off_for_this_recording_only() {
        let mut w = in_a_call();
        run(&mut w, 500, 5_000, Some(&[]), true);
        w.keep();
        assert!(run(&mut w, 5_500, 120_000, Some(&[]), true).is_empty());
        run(&mut w, 120_500, 120_500, Some(&mic(TEAMS)), false); // stopped
        run(&mut w, 121_000, 200_000, Some(&mic(TEAMS)), false);
        run(&mut w, 200_500, 200_500, Some(&mic(TEAMS)), true); // the next recording watches again
        assert_eq!(run(&mut w, 201_000, 210_000, Some(&[]), true)[0], (201_000, Do::Countdown(231_000)));
    }

    #[test]
    fn a_manual_recording_with_no_call_app_on_the_mic_has_no_end_watch() {
        let mut w = Watcher::default();
        assert!(run(&mut w, 0, 120_000, Some(&[]), true).is_empty());
    }

    #[test]
    fn sound_without_the_mic_for_over_10_min_is_no_longer_in_the_call() {
        // Gather and browsers keep their sound open after the call.
        let mut w = in_a_call();
        let d = run(&mut w, 500, 700_000, Some(&[app(CHROME, false, false), app(TEAMS, false, true)]), true);
        assert_eq!(d, [(600_000, Do::Countdown(630_000)), (630_000, Do::Stop)]);
    }

    #[test]
    fn a_recording_started_before_the_call_watches_the_app_that_then_holds_the_mic() {
        let mut w = Watcher::default();
        run(&mut w, 0, 10_000, Some(&[]), true);
        assert!(run(&mut w, 10_500, 20_000, Some(&mic(TEAMS)), true).is_empty());
        assert_eq!(run(&mut w, 20_500, 60_000, Some(&[]), true), [(20_500, Do::Countdown(50_500)), (50_500, Do::Stop)]);
        // A browser voice note isn't a call: the recording keeps going.
        let mut w = Watcher::default();
        run(&mut w, 0, 5_000, Some(&[]), true);
        run(&mut w, 5_500, 11_000, Some(&mic(CHROME)), true);
        assert!(run(&mut w, 11_500, 120_000, Some(&[]), true).is_empty());
    }

    #[test]
    fn a_recording_watches_the_offered_app_and_stopping_it_cancels_the_countdown() {
        let mut w = Watcher::default();
        let both = [app(SLACK, true, false), app(TEAMS, true, false)];
        let d = run(&mut w, 0, 2_000, Some(&both), false);
        assert_eq!(offered(&d), [(1_000, "Microsoft Teams".into(), "Meeting detected")]); // one offer, never two
        assert_eq!(w.offered_name().as_deref(), Some("teams2"));
        w.poll(2_500, Some(&both), true, true, true);
        let d = run(&mut w, 3_000, 7_000, Some(&both[..1]), true); // Teams left, Slack stays
        assert_eq!(d, [(3_000, Do::Countdown(33_000))]);
        assert_eq!(w.poll(7_500, Some(&both[..1]), false, true, true)[0], Do::Cancel); // then Slack, still on the mic, is offered
    }

    #[test]
    fn turning_stop_when_the_call_ends_off_ends_a_countdown_with_the_mic_live() {
        let mut w = in_a_call();
        run(&mut w, 500, 5_000, Some(&[]), true);
        assert_eq!(w.poll(5_500, Some(&[]), true, true, false), [Do::Live]);
        assert!((6_000..=60_000).step_by(500).flat_map(|t| w.poll(t, Some(&[]), true, true, false)).next().is_none());
    }

    /// Starts recording a Meet call in Chrome at 0, with its mic button read.
    fn in_a_meet() -> Watcher {
        let mut w = Watcher::default();
        run(&mut w, -500, -500, Some(&mic(CHROME)), false);
        run(&mut w, 0, 0, Some(&mic(CHROME)), true);
        w.button(0, "Chrome");
        w
    }

    const BRAVE: &str = "com.brave.Browser";

    #[test]
    fn the_same_app_in_a_call_again_asks_and_never_goes_on_by_itself() {
        let mut w = in_a_call();
        let mut d = run(&mut w, 500, 10_000, Some(&[]), true);
        d.extend(run(&mut w, 10_500, 60_000, Some(&mic(TEAMS)), true));
        assert_eq!(d[..3], [(500, Do::Countdown(30_500)), (11_500, Do::Back(41_500)), (41_500, Do::Stop)]);
        // Meet is known by its button, at once.
        let mut w = in_a_meet();
        run(&mut w, 500, 3_000, Some(&[]), true);
        assert!(run(&mut w, 3_500, 3_500, Some(&mic(CHROME)), true).is_empty());
        w.button(3_750, "Chrome");
        assert_eq!(run(&mut w, 4_000, 5_000, Some(&mic(CHROME)), true), [(4_000, Do::Back(34_000))]);
        assert_eq!(run(&mut w, 5_500, 40_000, Some(&[]), true), [(5_500, Do::Countdown(34_000)), (34_000, Do::Stop)], "left again: the same 30 s");
    }

    #[test]
    fn an_unanswered_return_is_saved_and_its_call_offered() {
        let mut w = in_a_meet();
        run(&mut w, 500, 3_000, Some(&[]), true);
        run(&mut w, 3_500, 3_500, Some(&mic(CHROME)), true);
        w.button(3_750, "Chrome");
        assert_eq!(run(&mut w, 4_000, 34_000, Some(&mic(CHROME)), true).last(), Some(&(34_000, Do::Stop)));
        let d = run(&mut w, 34_500, 35_000, Some(&mic(CHROME)), false);
        assert!(matches!(&d[..], [(34_500, Do::Offer(o))] if o.saved && o.label == "Call in Chrome"), "{d:?}");
    }

    #[test]
    fn resume_goes_on_with_the_call_and_its_end_asks_again() {
        let mut w = in_a_call();
        run(&mut w, 500, 10_000, Some(&[]), true);
        run(&mut w, 10_500, 12_000, Some(&mic(TEAMS)), true);
        w.resume(12_100);
        assert!(run(&mut w, 12_500, 60_000, Some(&mic(TEAMS)), true).is_empty());
        assert_eq!(run(&mut w, 60_500, 61_000, Some(&[]), true), [(60_500, Do::Countdown(90_500))]);
    }

    #[test]
    fn a_call_that_counts_only_after_the_stop_is_still_offered() {
        let mut w = in_a_meet();
        run(&mut w, 500, 14_500, Some(&[]), true);
        assert_eq!(run(&mut w, 15_000, 30_500, Some(&mic(CHROME)), true), [(30_500, Do::Stop)]);
        let d = run(&mut w, 31_000, 60_000, Some(&mic(CHROME)), false);
        assert!(matches!(&d[..], [(35_000, Do::Offer(o))] if o.saved), "{d:?}");
        // Also after Stop now.
        let mut w = in_a_meet();
        run(&mut w, 500, 5_000, Some(&[]), true);
        run(&mut w, 5_500, 9_500, Some(&[]), false);
        assert_eq!(offered(&run(&mut w, 10_000, 40_000, Some(&mic(CHROME)), false)).len(), 1);
    }

    #[test]
    fn a_button_read_while_the_recording_stops_never_takes_the_offer_away() {
        let mut w = in_a_meet();
        run(&mut w, 500, 3_000, Some(&[]), true);
        run(&mut w, 3_500, 3_500, Some(&mic(CHROME)), true);
        w.button(3_750, "Chrome");
        run(&mut w, 4_000, 34_000, Some(&mic(CHROME)), true);
        w.button(34_010, "Chrome");
        assert_eq!(offered(&run(&mut w, 34_500, 40_000, Some(&mic(CHROME)), false)).len(), 1);
    }

    #[test]
    fn resume_says_whether_the_new_calls_mute_can_be_read() {
        let mut w = in_a_meet();
        run(&mut w, 500, 3_000, Some(&[]), true);
        run(&mut w, 3_500, 24_000, Some(&mic(CHROME)), true);
        assert!(!w.resume(24_100), "another call page: the Meet's mute is over");
        let mut w = in_a_meet();
        run(&mut w, 500, 3_000, Some(&[]), true);
        run(&mut w, 3_500, 3_500, Some(&mic(CHROME)), true);
        w.button(3_750, "Chrome");
        run(&mut w, 4_000, 4_000, Some(&mic(CHROME)), true);
        assert!(w.resume(4_100));
    }

    const GATHER: &str = "com.gather.GatherV2";

    #[test]
    fn gather_is_followed_from_its_first_moment_on_the_mic() {
        let mut w = Watcher::default();
        run(&mut w, 0, 5_000, Some(&[]), true);
        run(&mut w, 5_500, 5_500, Some(&mic(GATHER)), true);
        assert_eq!(w.app().unwrap().0, GATHER);
    }

    #[test]
    fn a_recording_never_moves_to_another_apps_call() {
        let gather = |input: bool| vec![app(GATHER, input, true), app(CHROME, true, true)];
        // Started by hand or from the offer; in the call, or muted in it, for minutes, with a Meet left open beside it.
        for by_offer in [false, true] {
            let mut w = Watcher::default();
            run(&mut w, 0, 20_000, Some(&mic(GATHER)), !by_offer);
            run(&mut w, 20_500, 26_000, Some(&mic(GATHER)), true);
            for t in (26_500..=300_000).step_by(500) {
                assert!(w.poll(t, Some(&gather(t / 30_000 % 2 == 0)), true, true, true).is_empty(), "at {t}");
                w.button(t + 250, "Chrome");
                assert_eq!(w.app().unwrap().0, GATHER);
            }
            // Gather's call ends: it's asked about, and the Meet, open all along, isn't taken for a new one.
            assert_eq!(run(&mut w, 300_500, 303_500, Some(&mic(CHROME)), true).len(), 1);
            assert_eq!(w.app().unwrap().0, GATHER);
        }
        // And the other way round.
        let mut w = in_a_meet();
        for t in (500..=100_000).step_by(500) {
            assert!(w.poll(t, Some(&[app(CHROME, true, true), app(GATHER, t % 20_000 < 10_000, true)]), true, true, true).is_empty());
        }
        assert_eq!(w.app().unwrap().0, CHROME);
    }

    #[test]
    fn with_stop_when_the_call_ends_off_only_the_mic_goes_on_and_a_later_call_is_offered() {
        let mut w = in_a_meet();
        let off = |w: &mut Watcher, from: i64, to: i64, apps: &[App]| -> Vec<(i64, Do)> {
            (from..=to).step_by(500).flat_map(|t| w.poll(t, Some(apps), true, true, false).into_iter().map(move |d| (t, d))).collect()
        };
        assert!(off(&mut w, 500, 1_500, &[]).is_empty() && off(&mut w, 2_000, 5_000, &mic(CHROME)).is_empty(), "a short drop never unmutes");
        assert_eq!(off(&mut w, 5_500, 10_000, &[]), [(7_000, Do::Live)]);
        let d = off(&mut w, 10_500, 40_000, &mic(BRAVE));
        assert!(matches!(&d[..], [(30_500, Do::Fresh(_))]), "{d:?}");
        assert_eq!(off(&mut w, 40_500, 50_000, &[]), [(42_000, Do::Live)]);
    }

    #[test]
    fn with_it_off_gather_never_goes_live_by_itself_and_a_later_call_is_offered_once() {
        let off = |w: &mut Watcher, from: i64, to: i64, apps: &[App]| -> Vec<(i64, Do)> {
            (from..=to).step_by(500).flat_map(|t| w.poll(t, Some(apps), true, true, false).into_iter().map(move |d| (t, d))).collect()
        };
        for sound in [false, true] {
            let mut w = Watcher::default();
            off(&mut w, 0, 5_000, &mic(GATHER));
            assert!(off(&mut w, 5_500, 10_000, &[app(GATHER, false, sound)]).is_empty());
            let d = off(&mut w, 10_500, 120_000, &[app(GATHER, false, sound), app(CHROME, true, true)]);
            assert!(matches!(&d[..], [(30_500, Do::Fresh(_)), (60_500, Do::Expire)]), "{d:?}");
            assert_eq!(w.app().unwrap().0, GATHER, "its mute still counts");
        }
    }

    #[test]
    fn a_call_after_the_kept_recording_was_stopped_by_hand_is_offered() {
        let mut w = in_a_call();
        run(&mut w, 500, 5_000, Some(&[]), true);
        w.keep();
        run(&mut w, 5_500, 20_000, Some(&[]), true);
        run(&mut w, 20_500, 30_000, Some(&[]), false);
        assert_eq!(offered(&run(&mut w, 30_500, 40_000, Some(&mic(TEAMS)), false)).len(), 1);
    }

    #[test]
    fn a_new_call_during_a_dictation_is_offered_after_it() {
        let mut w = in_a_call();
        run(&mut w, 500, 5_000, Some(&[]), true);
        w.keep();
        run(&mut w, 5_500, 10_000, Some(&[]), true);
        let dictating = |t: i64| (10_500..=14_000).contains(&t);
        let d: Vec<_> = (10_500..=20_000).step_by(500).flat_map(|t| w.poll(t, Some(&mic(TEAMS)), true, !dictating(t), true).into_iter().map(move |d| (t, d))).collect();
        assert!(matches!(&d[..], [(14_500, Do::Fresh(_))]), "{d:?}");
    }

    #[test]
    fn gather_quitting_while_muted_asks_even_with_another_call_already_open() {
        let mut w = Watcher::default();
        run(&mut w, -500, -500, Some(&mic(GATHER)), false);
        run(&mut w, 0, 0, Some(&mic(GATHER)), true);
        run(&mut w, 500, 5_000, Some(&[app(GATHER, false, true)]), true);
        assert!(run(&mut w, 5_500, 60_000, Some(&[app(GATHER, false, true), app(TEAMS, true, true)]), true).is_empty());
        assert_eq!(run(&mut w, 60_500, 70_000, Some(&mic(TEAMS)), true), [(63_000, Do::Countdown(93_000))]);
    }

    fn bar(look: &str, buttons: usize) -> Bar {
        Bar { app: "Gather".into(), pid: 1, look: vec!["u51l8l0".into(), look.into()], buttons }
    }

    #[test]
    fn gathers_look_is_learned_only_from_a_long_quiet_and_for_that_start_of_gather() {
        let teach = |b: &mut BarWatch, bar: &Bar, secs: i64| (0..=secs * 4).for_each(|i| { b.read(i * 250, bar, false); });
        // Live in a conversation, with a mic switch: nothing to learn, and it stays live and inside.
        let mut b = BarWatch::default();
        teach(&mut b, &bar("jroftrn", 10), 60);
        assert_eq!(b.read(70_000, &bar("jroftrn", 10), true), Some((false, true)));
        let mut b = BarWatch::default();
        teach(&mut b, &bar("x2", 10), 9);
        assert_eq!(b.read(9_500, &bar("x2", 10), true), None, "a short drop teaches nothing");
        teach(&mut b, &bar("x1", 8), 10);
        assert_eq!(b.read(11_000, &bar("x2", 10), true), Some((false, true)));
        assert_eq!(b.read(11_000, &bar("x1", 10), true), Some((true, true)));
        assert_eq!(b.read(12_000, &Bar { pid: 2, ..bar("x1", 10) }, true), None, "perhaps an update");
        // A toolbar with one more outside a conversation.
        let mut b = BarWatch::default();
        teach(&mut b, &bar("jroftrm", 10), 10);
        assert_eq!(b.read(11_000, &bar("jroftrn", 10), true), Some((false, false)));
        assert_eq!(b.read(11_250, &bar("jroftrn", 11), true), Some((false, true)));
    }

    #[test]
    fn a_gather_call_that_ended_never_goes_on_because_its_window_was_closed() {
        let mut w = Watcher::default();
        let go = |w: &mut Watcher, from: i64, to: i64, inside: Option<bool>, recording: bool| -> Vec<(i64, Do)> {
            (from..=to).step_by(500).flat_map(|t| { inside.iter().for_each(|i| w.inside(t, *i)); w.poll(t, Some(&mic(GATHER)), recording, true, true).into_iter().map(move |d| (t, d)) }).collect()
        };
        go(&mut w, 0, 20_000, Some(true), false);
        go(&mut w, 20_500, 60_000, Some(true), true);
        assert_eq!(go(&mut w, 60_500, 65_000, Some(false), true), [(60_500, Do::Countdown(90_500))]);
        let d = go(&mut w, 65_500, 130_000, None, true);
        assert!(!d.iter().any(|(_, d)| *d == Do::Cancel), "{d:?}");
        assert!(matches!(d[0], (88_500, Do::Back(_))), "{d:?}");
    }

    /// A real call in Gather with someone else (2026-12-15), in seconds from the start of the recording: the mic button's
    /// look, the number of buttons, and whether Gather was on the mic and played sound.
    const CALL: [(f64, bool, usize, bool, bool); 11] = [
        (0.0, false, 10, true, true),
        (26.8, true, 10, true, true), // muted in the conversation: Gather keeps the mic
        (31.4, false, 10, true, true),
        (47.4, false, 8, true, true), // left it unmuted: Gather still keeps the mic
        (56.6, false, 10, true, true),
        (64.7, true, 10, true, true),
        (65.9, true, 8, false, true), // left it muted: off the mic, and its sound runs on
        (77.1, true, 8, false, false),
        (78.4, true, 8, false, true),
        (84.1, true, 10, true, true),
        (86.5, false, 10, true, true),
    ];

    #[test]
    fn a_real_gather_call_is_muted_and_ended_by_its_toolbar() {
        // As shipped, after time alone in the space, whose toolbar is shorter than near people, and after an update renamed
        // the classes.
        for (off, on, learned) in [("jroftrm", "jroftrn", false), ("jroftrm", "jroftrn", true), ("x1", "x2", true)] {
            let (mut b, mut w, mut m) = (BarWatch::default(), Watcher::default(), MicWatch::default());
            if learned {
                assert_eq!(b.read(-60_000, &bar(on, 10), true).is_none(), on == "x2", "not known yet");
                b.read(-50_000, &bar(off, 7), false);
                b.read(-40_000, &bar(off, 7), false);
            }
            let (mut said, mut muted, mut at_mute) = (vec![], false, vec![]);
            for t in (-25_000..=90_000).step_by(250) {
                let now = CALL.iter().rev().find(|c| c.0 * 1000.0 <= t as f64).unwrap_or(&CALL[0]);
                let (quiet, inside) = b.read(t, &bar(if now.1 { off } else { on }, now.2), now.3).unwrap();
                w.inside(t, inside);
                w.button(t, "GatherV2");
                if let Some((is, _)) = m.read(1, None, Some(&[as_button("GatherV2", quiet)])).filter(|r| r.0 != muted) {
                    muted = is;
                    at_mute.push((t, is));
                }
                if t % 500 == 0 {
                    let apps = [App { name: "GatherV2".into(), ..app(GATHER, now.3, now.4) }];
                    said.extend(w.poll(t, Some(&apps), t >= 0, true, true).into_iter().filter(|d| !matches!(d, Do::Offer(_) | Do::Withdraw)).map(|d| (t, d)));
                    if matches!(said.last(), Some((at, Do::Back(_))) if *at == t) {
                        w.resume(t);
                    }
                }
            }
            assert_eq!(at_mute, [(27_000, true), (31_500, false), (64_750, true), (86_500, false)]);
            assert_eq!(said, [(47_500, Do::Countdown(77_500)), (57_000, Do::Back(87_000)), (66_000, Do::Countdown(96_000)), (84_500, Do::Back(114_500))]);
        }
    }

    #[test]
    fn sitting_unmuted_in_a_gather_space_is_no_call() {
        let mut w = Watcher::default();
        let go = |w: &mut Watcher, from: i64, to: i64, inside: bool, recording: bool| -> Vec<(i64, Do)> {
            (from..=to).step_by(500).flat_map(|t| { w.inside(t, inside); w.poll(t, Some(&mic(GATHER)), recording, true, true).into_iter().map(move |d| (t, d)) }).collect()
        };
        assert!(go(&mut w, 0, 60_000, false, false).is_empty());
        assert_eq!(offered(&go(&mut w, 60_500, 90_000, true, false)), [(80_500, "Gather".into(), "Meeting detected")]);
        go(&mut w, 90_500, 100_000, true, true);
        // Left unmuted, unanswered: saved, and the space the user still sits in is no new call.
        assert_eq!(go(&mut w, 100_500, 130_500, false, true), [(100_500, Do::Countdown(130_500)), (130_500, Do::Stop)]);
        assert!(go(&mut w, 131_000, 200_000, false, false).is_empty());
        assert_eq!(offered(&go(&mut w, 200_500, 230_000, true, false)).len(), 1, "the next conversation is");
    }

    #[test]
    fn gathers_mute_is_known_as_soon_as_its_followed() {
        let mut w = MicWatch::default();
        w.follow(GATHER, "Gather");
        assert_eq!(w.read(1, Some(&[]), None), Some((true, "Gather".into())));
        w.follow(GATHER, "Gather");
        assert_eq!(w.read(1, Some(&[on_mic("Gather")]), None), Some((false, "Gather".into())));
        w.follow(CHROME, "Chrome");
        assert_eq!(w.read(1, Some(&[]), None), None);
    }

    #[test]
    fn only_a_2_s_drop_with_a_new_microphone_goes_on_by_itself() {
        let back = |gone: i64, switched: bool| {
            let mut w = in_a_meet();
            w.mic(0, Some("built-in".into()));
            let mut d = run(&mut w, 500, gone, Some(&[]), true);
            if switched {
                w.mic(gone, Some("airpods".into()));
            }
            d.extend(run(&mut w, gone + 500, gone + 500, Some(&mic(CHROME)), true));
            d
        };
        assert_eq!(back(1_000, true), [(500, Do::Countdown(30_500)), (1_500, Do::Cancel)]);
        assert_eq!(back(1_000, false), [(500, Do::Countdown(30_500))], "perhaps another call");
        assert_eq!(back(3_000, true), [(500, Do::Countdown(30_500))], "too long for a switch");
        // The browser lets go some seconds after the Mac switched.
        let mut w = in_a_meet();
        w.mic(0, Some("built-in".into()));
        run(&mut w, 500, 1_000, Some(&mic(CHROME)), true);
        w.mic(1_000, Some("airpods".into()));
        run(&mut w, 1_500, 8_000, Some(&mic(CHROME)), true);
        assert_eq!(run(&mut w, 8_500, 9_000, Some(&[]), true).len() + run(&mut w, 9_500, 20_000, Some(&mic(CHROME)), true).len(), 2, "asks, then goes on");
        assert_eq!(w.end.as_ref().map(|e| e.phase == Phase::In), Some(true));
    }

    #[test]
    fn another_apps_new_call_saves_this_one_at_once_and_is_offered() {
        let mut w = in_a_call();
        run(&mut w, 500, 5_000, Some(&[]), true);
        assert_eq!(run(&mut w, 5_500, 6_500, Some(&mic(SLACK)), true), [(6_500, Do::Stop)]);
        let d = run(&mut w, 7_000, 8_000, Some(&mic(SLACK)), false);
        assert!(matches!(&d[..], [(7_000, Do::Offer(o))] if o.saved && o.label == "Slack"), "{d:?}");
        // One that was open all along isn't a new call.
        let mut w = in_a_call();
        let both = [app(TEAMS, true, true), app(SLACK, true, true)];
        run(&mut w, 500, 5_000, Some(&both), true);
        assert_eq!(run(&mut w, 5_500, 40_000, Some(&both[1..]), true), [(5_500, Do::Countdown(35_500)), (35_500, Do::Stop)]);
    }

    #[test]
    fn a_meet_opened_beside_the_recorded_call_changes_nothing() {
        let mut w = in_a_call();
        let both = [app(CHROME, true, true), app(TEAMS, true, true)];
        assert!(run(&mut w, 500, 10_000, Some(&both), true).is_empty());
        w.button(10_000, "Chrome");
        assert_eq!(w.app().unwrap().0, TEAMS);
        assert!(run(&mut w, 10_500, 60_000, Some(&both[1..]), true).is_empty());
    }

    #[test]
    fn a_start_by_hand_with_two_apps_on_the_mic_records_the_one_with_a_mic_button() {
        let both = [app(BRAVE, true, true), app("com.gather.GatherV2", true, true)];
        let mut w = Watcher::default();
        run(&mut w, -500, -500, Some(&both[1..]), false);
        run(&mut w, 0, 500, Some(&both), true);
        w.button(750, "Browser");
        assert_eq!(w.app().unwrap().0, BRAVE);
    }

    #[test]
    fn after_keep_recording_a_new_call_is_only_offered_and_its_end_turns_the_mic_live() {
        for (bundle, name) in [(CHROME, "Chrome"), (BRAVE, "Browser")] {
            let mut w = in_a_meet();
            run(&mut w, 500, 2_000, Some(&[]), true);
            w.keep();
            assert!(w.app().is_none(), "no call mutes the mic");
            assert!(run(&mut w, 2_500, 10_000, Some(&[]), true).is_empty());
            assert!(run(&mut w, 10_500, 11_000, Some(&mic(bundle)), true).is_empty());
            w.button(11_250, name);
            let d = run(&mut w, 11_500, 60_000, Some(&mic(bundle)), true);
            assert!(matches!(&d[..], [(11_500, Do::Fresh(o)), (41_500, Do::Expire)] if !o.saved), "{d:?}");
            assert_eq!(run(&mut w, 60_500, 70_000, Some(&[]), true), [(62_000, Do::Live)]);
        }
    }

    #[test]
    fn a_new_recording_takes_the_call_the_pill_asked_about() {
        let mut w = in_a_call();
        run(&mut w, 500, 10_000, Some(&[]), true);
        run(&mut w, 10_500, 12_000, Some(&mic(TEAMS)), true);
        let (bundle, name) = w.renew().unwrap();
        assert_eq!((bundle.as_str(), name.as_str()), (TEAMS, "teams2"));
        assert!(run(&mut w, 12_500, 12_500, Some(&mic(TEAMS)), false).is_empty(), "the old one stopping offers nothing");
        w.renewed(bundle);
        assert_eq!(run(&mut w, 13_000, 20_000, Some(&mic(TEAMS)), true), [(13_000, Do::Withdraw)]);
        assert_eq!(run(&mut w, 20_500, 20_500, Some(&[]), true), [(20_500, Do::Countdown(50_500))]);
    }

    #[test]
    fn gather_taking_the_mic_back_is_an_unmute_so_it_goes_on() {
        let mut w = Watcher::default();
        run(&mut w, -500, -500, Some(&mic(GATHER)), false);
        run(&mut w, 0, 0, Some(&mic(GATHER)), true);
        let mut d = run(&mut w, 500, 10_000, Some(&[]), true);
        d.extend(run(&mut w, 10_500, 20_000, Some(&mic(GATHER)), true));
        assert_eq!(d, [(3_000, Do::Countdown(33_000)), (10_500, Do::Cancel)]);
    }

    #[test]
    fn meet_letting_go_of_the_mic_is_the_end_even_while_another_tab_plays_sound() {
        let mut w = in_a_meet();
        let d = run(&mut w, 500, 40_000, Some(&[app(CHROME, false, true)]), true);
        assert_eq!(d, [(500, Do::Countdown(30_500)), (30_500, Do::Stop)]);
    }

    #[test]
    fn a_second_copy_of_the_browser_only_playing_sound_doesnt_hide_the_one_on_the_call() {
        let mut w = in_a_meet();
        let two = [app(CHROME, false, true), app(CHROME, true, true)];
        assert!(run(&mut w, 500, 60_000, Some(&two), true).is_empty());
    }

    #[test]
    fn gather_letting_go_waits_3_s_and_never_goes_live_by_itself() {
        let start = || {
            let mut w = Watcher::default();
            run(&mut w, -500, -500, Some(&mic(GATHER)), false);
            run(&mut w, 0, 0, Some(&mic(GATHER)), true);
            w
        };
        let mut w = start();
        assert_eq!(run(&mut w, 500, 10_000, Some(&[]), true), [(3_000, Do::Countdown(33_000))]);
        let mut w = start();
        assert!((500..=60_000).step_by(500).flat_map(|t| w.poll(t, Some(&[]), true, true, false)).next().is_none(), "it may only be muted");
    }

    #[test]
    fn a_meet_joined_after_the_start_is_watched_as_soon_as_its_button_is_read() {
        let mut w = Watcher::default();
        run(&mut w, 0, 5_000, Some(&[]), true);
        run(&mut w, 5_500, 6_000, Some(&mic(CHROME)), true);
        w.button(6_000, "Chrome");
        assert_eq!(run(&mut w, 6_500, 10_000, Some(&[]), true), [(6_500, Do::Countdown(36_500))]);
    }

    #[test]
    fn safari_is_known_by_its_webkit_audio_process() {
        assert_eq!(call_app("com.apple.WebKit.GPU"), Some(("Call in Safari", 20_000)));
    }
}
