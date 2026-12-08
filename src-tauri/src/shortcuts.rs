//! Shortcuts: the global keys and what each one does. It registers keys through a `Registrar`, keeps the
//! key-to-action map in memory, and answers "what does this key do" without the database or parsing.
//! Voice typing's keys and meeting notes' key live here.

use crate::meeting::Notes;
use crate::voice::{self, Voice};
use std::sync::Mutex;
use tauri_plugin_global_shortcut::Shortcut;

/// What a key press asks the app to do.
#[derive(Debug, PartialEq)]
pub enum Do {
    /// Run the Dictation session's `key(pressed, clean)`.
    Dictate { pressed: bool, clean: bool },
    /// fn let go while Settings records a key: tell the Settings page.
    TellSettings,
    /// The meeting key was pressed: start meeting notes, or stop if recording.
    ToggleMeeting,
}

const BUSY: &str = "Another app is using that shortcut. Pick a different one.";

/// What the module needs from the Mac.
pub trait Registrar: Send + Sync + 'static {
    /// Takes a key from macOS, or the plugin's error text.
    fn register(&self, key: &str) -> Result<(), String>;
    fn unregister(&self, key: &str);
    /// Starts the fn tap. It starts once; later calls do nothing.
    fn watch_fn(&self);
}

/// Which feature's settings are being saved.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Voice,
    Meeting,
}

/// Words for a key, as the Settings page says them to screen readers: "Control Shift D".
fn spoken(accel: &str) -> String {
    accel
        .split('+')
        .map(|k| match k {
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
        })
        .collect::<Vec<String>>()
        .join(" ")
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

/// One feature's keys: what's registered now, with whether each runs Dictate with cleanup (always false for meeting notes).
#[derive(Default)]
struct Group {
    keys: Vec<(String, bool)>,
    /// `keys` parsed once, without fn.
    parsed: Vec<(Shortcut, bool)>,
}

#[derive(Default)]
struct State {
    voice: Group,
    meeting: Group,
    paused: bool,
    /// The modifiers the tap last said are held.
    held: u8,
    /// The set of the modifier-only key whose press was answered, and its cleanup flag, until its release is.
    down: Option<(u8, bool)>,
}

/// Two voice keys are one key when they're the same string, or the same set of modifiers held alone.
fn same(a: &str, b: &str) -> bool {
    match (voice::mods(a), voice::mods(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

pub struct Shortcuts {
    reg: Box<dyn Registrar>,
    state: Mutex<State>,
}

impl Shortcuts {
    pub fn new(reg: Box<dyn Registrar>) -> Self {
        Self { reg, state: Default::default() }
    }

    /// Makes `g` hold exactly `want`. The new keys are taken before the old ones go, so a refusal leaves the old ones working.
    /// `who` prefixes the log line.
    fn swap(&self, g: &mut Group, want: Vec<(String, bool)>, who: &str) -> Result<(), String> {
        let have = |k: &str| g.keys.iter().any(|(h, _)| h == k);
        // fn and modifiers alone are watched by the tap, never registered.
        let tapped = |k: &str| k == voice::FN || voice::mods(k).is_some();
        let mut taken: Vec<&str> = vec![];
        for (k, _) in want.iter().filter(|(k, _)| !tapped(k) && !have(k)) {
            if let Err(e) = self.reg.register(k) {
                eprintln!("{who}: couldn't use {k}: {e}");
                taken.iter().for_each(|k| self.reg.unregister(k));
                return Err(BUSY.into());
            }
            taken.push(k);
        }
        for (k, _) in g.keys.iter().filter(|(k, _)| !tapped(k) && !want.iter().any(|(w, _)| w == k)) {
            self.reg.unregister(k);
        }
        g.parsed = want.iter().filter_map(|(k, c)| Some((k.parse().ok()?, *c))).collect();
        g.keys = want;
        Ok(())
    }

    /// Registers voice typing's keys while it's on and not paused, and drops them otherwise.
    pub fn sync_voice(&self, v: &Voice) -> Result<(), String> {
        let mut s = self.state.lock().unwrap();
        let want = if v.on && !s.paused { v.keys() } else { vec![] };
        self.swap(&mut s.voice, want, "dictation")?;
        // The recorder hears fn from the tap too, so it watches while paused.
        if v.on && (v.keys().iter().any(|(k, _)| k == voice::FN || voice::mods(k).is_some()) || s.paused) {
            self.reg.watch_fn();
        }
        Ok(())
    }

    /// Registers meeting notes' key while they're on, the key isn't "" and not paused, and drops it otherwise.
    /// A refusal here leaves voice typing's keys alone, and the other way round.
    pub fn sync_meeting(&self, n: &Notes) -> Result<(), String> {
        let mut s = self.state.lock().unwrap();
        let want = if n.on && !n.key.is_empty() && !s.paused { vec![(n.key.clone(), false)] } else { vec![] };
        self.swap(&mut s.meeting, want, "meeting notes")
    }

    /// Lets go of every key while Settings records a new one, and takes them back after. Each group syncs on its
    /// own: voice typing's result, then meeting notes'.
    pub fn pause(&self, paused: bool, v: &Voice, n: &Notes) -> (Result<(), String>, Result<(), String>) {
        self.state.lock().unwrap().paused = paused;
        (self.sync_voice(v), self.sync_meeting(n))
    }

/// A key from the plugin: what it does, or nothing if it isn't one of ours.
    pub fn dispatch(&self, key: &Shortcut, pressed: bool) -> Option<Do> {
        let s = self.state.lock().unwrap();
        if s.meeting.parsed.iter().any(|(k, _)| k == key) {
            return pressed.then_some(Do::ToggleMeeting);
        }
        let (_, clean) = s.voice.parsed.iter().find(|(k, _)| k == key)?;
        Some(Do::Dictate { pressed, clean: *clean })
    }

    /// The held modifiers changed: the release of the modifier-only key whose press was answered, once the set
    /// isn't its set any more (even when paused, off or changed since), then the press of a key whose set this
    /// now is exactly. Either, both in that order, or none.
    pub fn dispatch_mods(&self, held: u8) -> Vec<Do> {
        let mut s = self.state.lock().unwrap();
        let was = std::mem::replace(&mut s.held, held);
        let mut todo = vec![];
        if let Some((_, clean)) = s.down.filter(|(set, _)| *set != held) {
            todo.push(Do::Dictate { pressed: false, clean });
            s.down = None;
        }
        if s.paused || held == was {
            return todo;
        }
        if let Some(&(_, clean)) = s.voice.keys.iter().find(|(k, _)| voice::mods(k) == Some(held)) {
            todo.push(Do::Dictate { pressed: true, clean });
            s.down = Some((held, clean));
        }
        todo
    }

    /// fn going down or up.
    pub fn dispatch_fn(&self, down: bool) -> Option<Do> {
        let s = self.state.lock().unwrap();
        if s.paused {
            // On release, so the release of this press doesn't reach the new shortcut.
            return (!down).then_some(Do::TellSettings);
        }
        let (_, clean) = s.voice.keys.iter().find(|(k, _)| k == voice::FN)?;
        Some(Do::Dictate { pressed: down, clean: *clean })
    }
}

/// The real registrar: the global-shortcut plugin and the fn tap.
pub struct Mac(pub tauri::AppHandle);

impl Registrar for Mac {
    fn register(&self, key: &str) -> Result<(), String> {
        use tauri_plugin_global_shortcut::GlobalShortcutExt;
        self.0.global_shortcut().register(key).map_err(|e| e.to_string())
    }

    fn unregister(&self, key: &str) {
        use tauri_plugin_global_shortcut::GlobalShortcutExt;
        let _ = self.0.global_shortcut().unregister(key);
    }

    fn watch_fn(&self) {
        let app = self.0.clone();
        crate::fnkey::watch(move |c| match c {
            crate::fnkey::Change::Fn(down) => crate::on_fn(&app, down),
            crate::fnkey::Change::Held(set) => crate::on_mods(&app, set),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[derive(Default)]
    struct Record {
        calls: Vec<String>,
        refuse: Vec<String>,
        watches: usize,
    }

    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<Record>>);

    impl Registrar for Fake {
        fn register(&self, key: &str) -> Result<(), String> {
            let mut r = self.0.lock().unwrap();
            if r.refuse.iter().any(|k| k == key) {
                return Err("taken".into());
            }
            r.calls.push(format!("+{key}"));
            Ok(())
        }
        fn unregister(&self, key: &str) {
            self.0.lock().unwrap().calls.push(format!("-{key}"));
        }
        fn watch_fn(&self) {
            self.0.lock().unwrap().watches += 1;
        }
    }

    impl Fake {
        fn calls(&self) -> Vec<String> {
            std::mem::take(&mut self.0.lock().unwrap().calls)
        }
        fn refuse(&self, k: &str) {
            self.0.lock().unwrap().refuse.push(k.into());
        }
        fn watches(&self) -> usize {
            self.0.lock().unwrap().watches
        }
    }

    fn setup() -> (Shortcuts, Fake) {
        let f = Fake::default();
        (Shortcuts::new(Box::new(f.clone())), f)
    }

    fn voice(on: bool, key: &str, key2: Option<&str>, clean: Option<&str>, clean2: Option<&str>) -> Voice {
        let o = |k: Option<&str>| k.map(String::from);
        Voice { on, key: key.into(), clean: o(clean), key2: o(key2), clean2: o(clean2), mode: "hold".into(), paste: "clipboard".into(), rate: false, sounds: true }
    }

    fn notes(on: bool, key: &str) -> Notes {
        Notes { on, key: key.into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true }
    }

    fn all() -> Voice {
        voice(true, "Alt+Space", Some("Alt+D"), Some("Alt+C"), Some("Alt+E"))
    }

    fn key(k: &str) -> Shortcut {
        k.parse().unwrap()
    }

    #[test]
    fn voice_typing_on_registers_every_key_and_never_fn() {
        let (s, f) = setup();
        s.sync_voice(&voice(true, "Fn", Some("Alt+D"), Some("Alt+C"), Some("Alt+E"))).unwrap();
        assert_eq!(f.calls(), ["+Alt+D", "+Alt+C", "+Alt+E"]);
        let (s, f) = setup();
        s.sync_voice(&all()).unwrap();
        assert_eq!(f.calls(), ["+Alt+Space", "+Alt+D", "+Alt+C", "+Alt+E"]);
    }

    #[test]
    fn voice_typing_off_registers_nothing_and_drops_what_was_held() {
        let (s, f) = setup();
        s.sync_voice(&voice(false, "Alt+Space", None, None, None)).unwrap();
        assert!(f.calls().is_empty());
        s.sync_voice(&all()).unwrap();
        f.calls();
        s.sync_voice(&voice(false, "Alt+Space", None, None, None)).unwrap();
        assert_eq!(f.calls(), ["-Alt+Space", "-Alt+D", "-Alt+C", "-Alt+E"]);
        assert_eq!(s.dispatch(&key("Alt+Space"), true), None);
    }

    #[test]
    fn a_refused_key_says_so_gives_back_what_it_took_and_keeps_the_old_keys() {
        let (s, f) = setup();
        s.sync_voice(&voice(true, "Alt+Space", None, None, None)).unwrap();
        f.calls();
        f.refuse("Alt+C");
        let err = s.sync_voice(&voice(true, "Alt+F", Some("Alt+D"), Some("Alt+C"), None)).unwrap_err();
        assert_eq!(err, BUSY);
        assert_eq!(f.calls(), ["+Alt+F", "+Alt+D", "-Alt+F", "-Alt+D"]);
        assert_eq!(s.dispatch(&key("Alt+Space"), true), Some(Do::Dictate { pressed: true, clean: false }));
        assert_eq!(s.dispatch(&key("Alt+F"), true), None);
    }

    #[test]
    fn changing_only_the_action_of_a_held_key_leaves_it_registered() {
        let (s, f) = setup();
        s.sync_voice(&voice(true, "Alt+Space", None, None, None)).unwrap();
        f.calls();
        s.sync_voice(&voice(true, "Alt+D", None, Some("Alt+Space"), None)).unwrap();
        assert_eq!(f.calls(), ["+Alt+D"]);
        assert_eq!(s.dispatch(&key("Alt+Space"), true), Some(Do::Dictate { pressed: true, clean: true }));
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

    #[test]
    fn pausing_drops_every_key_and_resuming_takes_them_back() {
        let (s, f) = setup();
        s.sync_voice(&all()).unwrap();
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        f.calls();
        let (v, m) = s.pause(true, &all(), &notes(true, "Alt+M"));
        assert!(v.is_ok() && m.is_ok());
        assert_eq!(f.calls(), ["-Alt+Space", "-Alt+D", "-Alt+C", "-Alt+E", "-Alt+M"]);
        assert_eq!(s.dispatch(&key("Alt+M"), true), None, "nothing while paused");
        s.pause(false, &all(), &notes(true, "Alt+M")).0.unwrap();
        assert_eq!(f.calls(), ["+Alt+Space", "+Alt+D", "+Alt+C", "+Alt+E", "+Alt+M"]);
        assert_eq!(s.dispatch(&key("Alt+M"), true), Some(Do::ToggleMeeting));
    }

    #[test]
    fn meeting_notes_on_registers_the_key_off_or_no_key_registers_nothing_and_drops_a_held_one() {
        let (s, f) = setup();
        s.sync_meeting(&notes(false, "Alt+M")).unwrap();
        s.sync_meeting(&notes(true, "")).unwrap();
        assert!(f.calls().is_empty());
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        assert_eq!(f.calls(), ["+Alt+M"]);
        s.sync_meeting(&notes(false, "Alt+M")).unwrap();
        assert_eq!(f.calls(), ["-Alt+M"]);
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        s.sync_meeting(&notes(true, "")).unwrap();
        assert_eq!(f.calls(), ["+Alt+M", "-Alt+M"]);
        assert_eq!(s.dispatch(&key("Alt+M"), true), None);
    }

    #[test]
    fn changing_the_meeting_key_takes_the_new_one_before_dropping_the_old() {
        let (s, f) = setup();
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        f.calls();
        s.sync_meeting(&notes(true, "Alt+N")).unwrap();
        assert_eq!(f.calls(), ["+Alt+N", "-Alt+M"]);
        assert_eq!(s.dispatch(&key("Alt+M"), true), None);
        assert_eq!(s.dispatch(&key("Alt+N"), true), Some(Do::ToggleMeeting));
    }

    #[test]
    fn a_refused_meeting_key_says_so_and_keeps_the_old_one() {
        let (s, f) = setup();
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        f.calls();
        f.refuse("Alt+N");
        assert_eq!(s.sync_meeting(&notes(true, "Alt+N")).unwrap_err(), BUSY);
        assert!(f.calls().is_empty());
        assert_eq!(s.dispatch(&key("Alt+M"), true), Some(Do::ToggleMeeting));
        assert_eq!(s.dispatch(&key("Alt+N"), true), None);
    }

    #[test]
    fn a_refusal_in_one_group_leaves_the_other_alone() {
        let (s, f) = setup();
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        s.sync_voice(&voice(true, "Alt+Space", None, None, None)).unwrap();
        f.calls();
        f.refuse("Alt+D");
        f.refuse("Alt+N");
        assert!(s.sync_voice(&voice(true, "Alt+D", None, None, None)).is_err());
        assert_eq!(s.dispatch(&key("Alt+M"), true), Some(Do::ToggleMeeting));
        assert!(s.sync_meeting(&notes(true, "Alt+N")).is_err());
        assert_eq!(s.dispatch(&key("Alt+Space"), true), Some(Do::Dictate { pressed: true, clean: false }));
        assert!(f.calls().is_empty());
    }

    #[test]
    fn the_meeting_key_toggles_on_press_and_does_nothing_on_release() {
        let (s, _) = setup();
        s.sync_meeting(&notes(true, "Alt+M")).unwrap();
        assert_eq!(s.dispatch(&key("Alt+M"), true), Some(Do::ToggleMeeting));
        assert_eq!(s.dispatch(&key("Alt+M"), false), None);
    }

    #[test]
    fn a_key_press_and_release_run_dictate_or_cleanup() {
        let (s, _) = setup();
        s.sync_voice(&all()).unwrap();
        for k in ["Alt+Space", "Alt+D"] {
            assert_eq!(s.dispatch(&key(k), true), Some(Do::Dictate { pressed: true, clean: false }));
            assert_eq!(s.dispatch(&key(k), false), Some(Do::Dictate { pressed: false, clean: false }));
        }
        for k in ["Alt+C", "Alt+E"] {
            assert_eq!(s.dispatch(&key(k), true), Some(Do::Dictate { pressed: true, clean: true }));
            assert_eq!(s.dispatch(&key(k), false), Some(Do::Dictate { pressed: false, clean: true }));
        }
        assert_eq!(s.dispatch(&key("Alt+Q"), true), None);
    }

    #[test]
    fn fn_as_a_dictate_key_or_a_cleanup_key() {
        let (s, _) = setup();
        s.sync_voice(&voice(true, "Fn", None, None, None)).unwrap();
        assert_eq!(s.dispatch_fn(true), Some(Do::Dictate { pressed: true, clean: false }));
        assert_eq!(s.dispatch_fn(false), Some(Do::Dictate { pressed: false, clean: false }));
        s.sync_voice(&voice(true, "Alt+Space", None, Some("Fn"), None)).unwrap();
        assert_eq!(s.dispatch_fn(true), Some(Do::Dictate { pressed: true, clean: true }));
        assert_eq!(s.dispatch_fn(false), Some(Do::Dictate { pressed: false, clean: true }));
    }

    #[test]
    fn fn_while_paused_tells_settings_on_release_only() {
        let (s, _) = setup();
        s.pause(true, &voice(true, "Fn", None, None, None), &notes(false, "")).0.unwrap();
        assert_eq!(s.dispatch_fn(true), None);
        assert_eq!(s.dispatch_fn(false), Some(Do::TellSettings));
    }

    #[test]
    fn fn_that_is_not_a_key_does_nothing() {
        let (s, _) = setup();
        s.sync_voice(&all()).unwrap();
        assert_eq!((s.dispatch_fn(true), s.dispatch_fn(false)), (None, None));
    }

    #[test]
    fn the_fn_tap_starts_for_fn_keys_and_while_paused_but_not_when_off() {
        let (s, f) = setup();
        s.sync_voice(&all()).unwrap();
        assert_eq!(f.watches(), 0);
        s.sync_voice(&voice(false, "Fn", None, None, None)).unwrap();
        assert_eq!(f.watches(), 0);
        s.sync_voice(&voice(true, "Fn", None, None, None)).unwrap();
        assert_eq!(f.watches(), 1);
        let (s, f) = setup();
        s.pause(true, &all(), &notes(true, "Alt+M")).0.unwrap();
        assert_eq!(f.watches(), 1);
        let (s, f) = setup();
        s.pause(true, &voice(false, "Fn", None, None, None), &notes(false, "")).0.unwrap();
        assert_eq!(f.watches(), 0);
    }

    use crate::voice::{ALT, CTRL, SHIFT, SUPER};

    fn dictate(pressed: bool, clean: bool) -> Vec<Do> {
        vec![Do::Dictate { pressed, clean }]
    }

    // AC19
    #[test]
    fn two_spellings_of_one_modifier_set_clash_and_two_different_sets_dont() {
        let n = notes(false, "");
        let says = Some("Control Option is already the Dictate shortcut. Pick another key.");
        assert_eq!(clash(&voice(true, "Ctrl+Alt", Some("Ctrl+Alt"), None, None), &n, Side::Voice).as_deref(), says);
        assert!(clash(&voice(true, "Ctrl+Alt", None, Some("Alt+Ctrl"), None), &n, Side::Voice).is_some());
        assert_eq!(clash(&voice(true, "Ctrl+Alt", Some("Ctrl+Alt+Super"), None, None), &n, Side::Voice), None);
    }

    // AC20, AC21
    #[test]
    fn the_exact_set_presses_and_letting_go_of_either_modifier_releases() {
        for (v, clean) in [(voice(true, "Ctrl+Alt", None, None, None), false), (voice(true, "Alt+Space", None, Some("Ctrl+Alt"), None), true)] {
            for leftover in [CTRL, ALT] {
                let (s, _) = setup();
                s.sync_voice(&v).unwrap();
                assert_eq!(s.dispatch_mods(CTRL), vec![]);
                assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, clean));
                assert_eq!(s.dispatch_mods(leftover), dictate(false, clean));
                assert_eq!(s.dispatch_mods(0), vec![]);
            }
        }
    }

    // AC22, AC23
    #[test]
    fn a_part_or_a_larger_set_answers_nothing_and_one_more_modifier_releases() {
        let (s, _) = setup();
        s.sync_voice(&voice(true, "Ctrl+Alt", None, None, None)).unwrap();
        for held in [CTRL, CTRL | SUPER, CTRL | ALT | SUPER, CTRL | SUPER, 0] {
            assert_eq!(s.dispatch_mods(held), vec![], "{held}");
        }
        s.dispatch_mods(CTRL);
        assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
        assert_eq!(s.dispatch_mods(CTRL | ALT | SUPER), dictate(false, false));
        assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
    }

    // AC24: every sequence of four held sets; the checks after each step cover every shorter one too.
    #[test]
    fn over_every_sequence_presses_and_releases_alternate_and_match_the_held_set() {
        let v = voice(true, "Ctrl+Alt", None, None, None);
        for n in 0..16u32.pow(4) {
            let seq: Vec<u8> = (0..4).map(|i| (n >> (4 * i) & 15) as u8).collect();
            let (s, _) = setup();
            s.sync_voice(&v).unwrap();
            let mut last: Option<bool> = None;
            for &held in &seq {
                for d in s.dispatch_mods(held) {
                    let Do::Dictate { pressed, clean: false } = d else { panic!("{seq:?}: {d:?}") };
                    assert_eq!(pressed, last != Some(true), "{seq:?}: answers alternate, the first pressed");
                    last = Some(pressed);
                }
                assert_eq!(last == Some(true), held == CTRL | ALT, "{seq:?}");
            }
        }
    }

    // AC25
    #[test]
    fn a_press_gets_its_release_after_pause_off_or_a_new_key() {
        let v = voice(true, "Ctrl+Alt", None, Some("Ctrl+Alt+Super"), None);
        let n = notes(false, "");
        let changes: [&dyn Fn(&Shortcuts); 3] = [
            &|s| drop(s.pause(true, &v, &n)),
            &|s| s.sync_voice(&Voice { on: false, ..v.clone() }).unwrap(),
            &|s| s.sync_voice(&voice(true, "Alt+Space", None, None, None)).unwrap(),
        ];
        for change in changes {
            let (s, _) = setup();
            s.sync_voice(&v).unwrap();
            assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
            change(&s);
            assert_eq!(s.dispatch_mods(CTRL | ALT | SUPER), dictate(false, false));
            assert_eq!(s.dispatch_mods(CTRL), vec![]);
        }
    }

    // AC26, AC27
    #[test]
    fn while_paused_a_set_answers_nothing_and_after_it_waits_for_the_set_again() {
        let (v, n) = (voice(true, "Ctrl+Alt", None, None, None), notes(false, ""));
        let (s, _) = setup();
        s.pause(true, &v, &n).0.unwrap();
        assert_eq!(s.dispatch_mods(CTRL | ALT), vec![]);
        assert_eq!(s.dispatch_mods(0), vec![]);
        assert_eq!(s.dispatch_fn(false), Some(Do::TellSettings));
        assert_eq!(s.dispatch_mods(CTRL | ALT), vec![]);
        s.pause(false, &v, &n).0.unwrap();
        assert_eq!(s.dispatch_mods(CTRL | ALT | SHIFT), vec![]);
        assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
    }

    // AC28
    #[test]
    fn fn_and_a_set_both_dictate_and_nothing_fires_while_off() {
        let (s, _) = setup();
        s.sync_voice(&voice(true, "Fn", Some("Ctrl+Alt"), None, None)).unwrap();
        assert_eq!(s.dispatch_fn(true), Some(Do::Dictate { pressed: true, clean: false }));
        assert_eq!(s.dispatch_fn(false), Some(Do::Dictate { pressed: false, clean: false }));
        assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
        assert_eq!(s.dispatch_mods(0), dictate(false, false));
        s.sync_voice(&voice(false, "Fn", Some("Ctrl+Alt"), None, None)).unwrap();
        assert_eq!(s.dispatch_mods(CTRL | ALT), vec![]);
    }

    // AC29
    #[test]
    fn a_set_answers_the_same_in_hold_and_tap_mode() {
        for mode in ["hold", "tap"] {
            let (s, _) = setup();
            s.sync_voice(&Voice { mode: mode.into(), ..voice(true, "Ctrl+Alt", None, None, None) }).unwrap();
            assert_eq!(s.dispatch_mods(CTRL | ALT), dictate(true, false));
            assert_eq!(s.dispatch_mods(ALT), dictate(false, false));
        }
    }

    // AC30
    #[test]
    fn a_modifier_only_key_is_never_registered_and_starts_the_tap() {
        let (s, f) = setup();
        s.sync_voice(&voice(true, "Ctrl+Alt+Super+Shift", Some("Alt+KeyD"), None, None)).unwrap();
        assert_eq!(f.calls(), ["+Alt+KeyD"]);
        assert_eq!(f.watches(), 1);
        s.sync_voice(&voice(true, "Alt+Space", None, None, None)).unwrap();
        assert_eq!(f.calls(), ["+Alt+Space", "-Alt+KeyD"]);
    }

    // AC9 (backend words for the refusal)
    #[test]
    fn a_modifier_only_key_is_spoken_by_its_names() {
        assert_eq!(spoken("Ctrl+Alt+Super+Shift"), "Control Option Command Shift");
    }
}
