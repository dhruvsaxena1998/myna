//! Voice typing's own settings: on or off, its two shortcuts (Dictate, and Dictate with cleanup), and how a press counts.

use crate::storage::{read_choice, read_switch, read_text, write_switch, write_text};
use rusqlite::Connection;
use crate::hotkey::{ALT, CTRL, EITHER, FN as FN_KIND, Hotkey, LEFT, Mods, RIGHT, SHIFT, SUPER};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

/// What `voice_mode` may hold. Tap mode is gone (Q45): every key works as Hold, but the row stays as an older build left it.
pub const MODES: [&str; 2] = ["hold", "tap"];
/// How words are added: through the clipboard, or typed out key by key.
pub const PASTES: [&str; 2] = ["clipboard", "type"];
/// A dictation from the menu bar stops by itself after this long: one Parakeet call, no chunking.
pub const TAP_LIMIT_SECS: u64 = 300;
/// fn on its own: no accelerator can hold it, so an event tap watches for it (`fnkey`).
pub const FN: &str = "Fn";

/// The names of a modifier-only key's tokens: fn, and each of Control, Option, Command and Shift on either side, the left
/// or the right. The recorder writes them in this order; `parse` reads any order.
const TOKENS: [(&str, usize, usize); 13] = [
    ("Fn", FN_KIND, EITHER),
    ("Ctrl", CTRL, EITHER), ("LCtrl", CTRL, LEFT), ("RCtrl", CTRL, RIGHT),
    ("Alt", ALT, EITHER), ("LAlt", ALT, LEFT), ("RAlt", ALT, RIGHT),
    ("Super", SUPER, EITHER), ("LSuper", SUPER, LEFT), ("RSuper", SUPER, RIGHT),
    ("Shift", SHIFT, EITHER), ("LShift", SHIFT, LEFT), ("RShift", SHIFT, RIGHT),
];

/// Reads a key's text, the one place that does (#505). A keyed shortcut is today's text, read by the `Shortcut` parser
/// an older build uses, with an optional `Fn+` in front; its key needs a macOS key code. A modifier-only key is one or
/// more of `TOKENS` joined by `+`, each kind once. None for anything else.
pub fn parse(text: &str) -> Option<Hotkey> {
    let (with_fn, rest) = text.strip_prefix("Fn+").map_or((false, text), |r| (true, r));
    if let Ok(s) = rest.parse::<Shortcut>() {
        let start = if with_fn { Mods::of(FN_KIND, EITHER) } else { Mods::NONE };
        let flags = [(Modifiers::CONTROL, CTRL), (Modifiers::ALT, ALT), (Modifiers::SUPER | Modifiers::META, SUPER), (Modifiers::SHIFT, SHIFT)];
        let mods = flags.into_iter().filter(|(f, _)| s.mods.intersects(*f)).fold(start, |m, (_, k)| m.with(k, EITHER));
        return Some(Hotkey { key: Some(key_code(s.key)?), mods });
    }
    let mut mods = Mods::NONE;
    for t in text.split('+') {
        let &(_, kind, side) = TOKENS.iter().find(|(name, ..)| *name == t)?;
        if mods.side(kind).is_some() {
            return None; // a kind named twice
        }
        mods = mods.with(kind, side);
    }
    (!mods.is_empty()).then_some(Hotkey { key: None, mods })
}

/// Whether an older build can read `key`: it keeps a key only when it's `Fn` or the `Shortcut` parser reads it.
pub fn old(key: &str) -> bool {
    key == FN || key.parse::<Shortcut>().is_ok()
}

/// A keyed shortcut with no fn: what an older build reads as a `Shortcut`, what meeting notes takes (Q36) and what a
/// menu can show.
pub fn plain(key: &str) -> bool {
    parse(key).is_some_and(|h| h.key.is_some() && h.mods.side(FN_KIND).is_none())
}

fn valid(key: &str) -> bool {
    parse(key).is_some()
}

/// The macOS key code of `code`, from global-hotkey 0.8.0's `key_to_scancode`, so each key that worked before still does.
fn key_code(code: Code) -> Option<u16> {
    use Code::*;
    Some(match code {
        KeyA => 0x00, KeyS => 0x01, KeyD => 0x02, KeyF => 0x03, KeyH => 0x04, KeyG => 0x05, KeyZ => 0x06, KeyX => 0x07,
        KeyC => 0x08, KeyV => 0x09, KeyB => 0x0b, KeyQ => 0x0c, KeyW => 0x0d, KeyE => 0x0e, KeyR => 0x0f, KeyY => 0x10,
        KeyT => 0x11, Digit1 => 0x12, Digit2 => 0x13, Digit3 => 0x14, Digit4 => 0x15, Digit6 => 0x16, Digit5 => 0x17,
        Equal => 0x18, Digit9 => 0x19, Digit7 => 0x1a, Minus => 0x1b, Digit8 => 0x1c, Digit0 => 0x1d, BracketRight => 0x1e,
        KeyO => 0x1f, KeyU => 0x20, BracketLeft => 0x21, KeyI => 0x22, KeyP => 0x23, Enter => 0x24, KeyL => 0x25,
        KeyJ => 0x26, Quote => 0x27, KeyK => 0x28, Semicolon => 0x29, Backslash => 0x2a, Comma => 0x2b, Slash => 0x2c,
        KeyN => 0x2d, KeyM => 0x2e, Period => 0x2f, Tab => 0x30, Space => 0x31, Backquote => 0x32, Backspace => 0x33,
        Escape => 0x35, F17 => 0x40, NumpadDecimal => 0x41, NumpadMultiply => 0x43, NumpadAdd => 0x45, NumLock => 0x47,
        AudioVolumeUp => 0x48, AudioVolumeDown => 0x49, AudioVolumeMute => 0x4a, NumpadDivide => 0x4b, NumpadEnter => 0x4c,
        NumpadSubtract => 0x4e, F18 => 0x4f, F19 => 0x50, NumpadEqual => 0x51, Numpad0 => 0x52, Numpad1 => 0x53,
        Numpad2 => 0x54, Numpad3 => 0x55, Numpad4 => 0x56, Numpad5 => 0x57, Numpad6 => 0x58, Numpad7 => 0x59, F20 => 0x5a,
        Numpad8 => 0x5b, Numpad9 => 0x5c, F5 => 0x60, F6 => 0x61, F7 => 0x62, F3 => 0x63, F8 => 0x64, F9 => 0x65,
        F11 => 0x67, F13 => 0x69, F16 => 0x6a, F14 => 0x6b, F10 => 0x6d, F12 => 0x6f, F15 => 0x71, Insert => 0x72,
        Home => 0x73, PageUp => 0x74, Delete => 0x75, F4 => 0x76, End => 0x77, F2 => 0x78, PageDown => 0x79, F1 => 0x7a,
        ArrowLeft => 0x7b, ArrowRight => 0x7c, ArrowDown => 0x7d, ArrowUp => 0x7e, CapsLock => 0x39, PrintScreen => 0x46,
        _ => return None,
    })
}

/// The minimum key times Settings offers, in milliseconds: from 0.1 s, so a quick tap and the lock always exist, to
/// 0.5 s, so a press where the user talked is never dropped (Q48).
pub const MIN_KEY_MS: std::ops::RangeInclusive<u32> = 100..=500;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Voice {
    pub on: bool,
    /// An accelerator like "Alt+Space", the form both the global shortcut and the menu read, or `FN`.
    pub key: String,
    /// The Dictate with cleanup shortcut, in the same form; none until the user sets one.
    pub clean: Option<String>,
    /// A second key for Dictate, e.g. one on another keyboard; same form. Older builds never read it.
    #[serde(default)]
    pub key2: Option<String>,
    /// A second key for Dictate with cleanup.
    #[serde(default)]
    pub clean2: Option<String>,
    /// `voice_mode`, read and written back as stored, so an older build finds it as it left it. It changes nothing in this
    /// build: every key is held, with the double-tap lock (Q45).
    pub mode: String,
    pub paste: String,
    /// "Ask how it went": 👍/👎 on the pill after each dictation. Off unless turned on.
    #[serde(default)]
    pub rate: bool,
    /// A sound when voice typing starts and stops. On unless turned off; older builds never read it.
    #[serde(default = "on")]
    pub sounds: bool,
    /// A press let go sooner than this, in milliseconds, is a quick tap: dropped unless a second press locks (#505, Q44).
    #[serde(default = "min_key_ms")]
    pub min_key_ms: u32,
    /// A quick tap and a second press keep recording until the next press.
    #[serde(default = "on")]
    pub double_tap_lock: bool,
    /// A keyed shortcut: one press does nothing, two quick taps start a locked dictation.
    #[serde(default)]
    pub double_tap_only: bool,
    /// Transcribe while you talk: a dictation on a model that can is cut at pauses while it records (#518). On unless
    /// turned off; older builds never read it.
    #[serde(default = "on")]
    pub live: bool,
}

fn on() -> bool {
    true
}

fn min_key_ms() -> u32 {
    200
}

pub fn get(conn: &Connection) -> Result<Voice, String> {
    let err = |e: rusqlite::Error| format!("Couldn't read voice typing's settings: {e}");
    let shortcut = |k: &str| read_text(conn, k).map(|v| v.filter(|k| valid(k)));
    Ok(Voice {
        on: read_switch(conn, "voice_on", true).map_err(err)?,
        key: shortcut("voice_key").map_err(err)?.unwrap_or("Alt+Space".into()),
        clean: shortcut("voice_key_clean").map_err(err)?,
        key2: shortcut("voice_key_2").map_err(err)?,
        clean2: shortcut("voice_key_clean_2").map_err(err)?,
        mode: read_choice(conn, "voice_mode", &MODES, MODES[0]).map_err(err)?,
        paste: read_choice(conn, "voice_paste", &PASTES, PASTES[0]).map_err(err)?,
        rate: read_switch(conn, "voice_rate", false).map_err(err)?,
        sounds: read_switch(conn, "voice_sounds", true).map_err(err)?,
        // Outside the range (stored by an earlier build of this job) reads as the nearest bound; the row stays (Q48).
        min_key_ms: read_text(conn, "voice_min_key_ms").map_err(err)?.and_then(|t| t.parse::<i64>().ok())
            .map_or(200, |ms| ms.clamp(i64::from(*MIN_KEY_MS.start()), i64::from(*MIN_KEY_MS.end())) as u32),
        double_tap_lock: read_choice(conn, "voice_double_tap_lock", &["0", "1"], "1").map_err(err)? == "1",
        double_tap_only: read_switch(conn, "voice_double_tap_only", false).map_err(err)?,
        live: read_switch(conn, "voice_live", true).map_err(err)?,
    })
}

impl Voice {
    /// Every key that's set, with whether it starts Dictate with cleanup: Dictate's first.
    pub fn keys(&self) -> Vec<(String, bool)> {
        [(Some(&self.key), false), (self.key2.as_ref(), false), (self.clean.as_ref(), true), (self.clean2.as_ref(), true)]
            .into_iter()
            .filter_map(|(k, c)| k.map(|k| (k.clone(), c)))
            .collect()
    }
}

pub fn set(conn: &Connection, v: &Voice) -> Result<(), String> {
    if !MODES.contains(&v.mode.as_str()) {
        return Err(format!("{} isn't one of the choices.", v.mode));
    }
    if !PASTES.contains(&v.paste.as_str()) {
        return Err(format!("{} isn't one of the choices.", v.paste));
    }
    if !valid(&v.key) {
        return Err(format!("{} can't be a shortcut.", v.key));
    }
    let keys = v.keys();
    for (k, _) in &keys {
        if !valid(k) {
            return Err(format!("{k} can't be a shortcut."));
        }
    }
    if v.clean2.is_some() && v.clean.is_none() {
        return Err("Set the first Dictate with cleanup key before a second one.".into());
    }
    if !MIN_KEY_MS.contains(&v.min_key_ms) {
        return Err("Pick a time from 0.1 to 0.5 seconds.".into());
    }
    // An older build keeps a second cleanup key only beside a first it can read (Q21): store the readable one first.
    let swap = v.clean.as_deref().is_some_and(|c| !old(c)) && v.clean2.as_deref().is_some_and(old);
    let (clean, clean2) = if swap { (&v.clean2, &v.clean) } else { (&v.clean, &v.clean2) };
    let opt = |o: &Option<String>| o.clone().unwrap_or_default();
    let err = |e: rusqlite::Error| format!("Couldn't save voice typing's settings: {e}");
    // Double-tap only needs the lock, as Hex's `normalizeDoubleTapSettings` keeps it.
    for (k, on) in [("voice_on", v.on), ("voice_rate", v.rate), ("voice_sounds", v.sounds), ("voice_double_tap_lock", v.double_tap_lock), ("voice_double_tap_only", v.double_tap_only && v.double_tap_lock), ("voice_live", v.live)] {
        write_switch(conn, k, on).map_err(err)?;
    }
    for (k, val) in [("voice_key", &v.key), ("voice_key_clean", &opt(clean)), ("voice_key_2", &opt(&v.key2)), ("voice_key_clean_2", &opt(clean2)), ("voice_mode", &v.mode), ("voice_paste", &v.paste), ("voice_min_key_ms", &v.min_key_ms.to_string())] {
        write_text(conn, k, val).map_err(err)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_on_holding_option_space_and_saves_only_valid_choices() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let v = |on, key: &str, mode: &str| Voice { on, key: key.into(), clean: None, key2: None, clean2: None, mode: mode.into(), paste: "clipboard".into(), rate: false, sounds: true, min_key_ms: 200, double_tap_lock: true, double_tap_only: false, live: true };
        assert_eq!(get(&conn), Ok(v(true, "Alt+Space", "hold")));
        set(&conn, &v(false, "Ctrl+Shift+KeyD", "tap")).unwrap();
        assert_eq!(get(&conn), Ok(v(false, "Ctrl+Shift+KeyD", "tap")));
        assert!(set(&conn, &v(true, "Alt+Nope", "tap")).is_err());
        assert!(set(&conn, &v(true, "Alt+Space", "toggle")).is_err());
        assert_eq!(get(&conn), Ok(v(false, "Ctrl+Shift+KeyD", "tap")));
        let typed = Voice { paste: "type".into(), ..v(true, "Alt+Space", "hold") };
        set(&conn, &typed).unwrap();
        assert_eq!(get(&conn), Ok(typed.clone()));
        assert!(set(&conn, &Voice { paste: "fax".into(), ..typed.clone() }).is_err());
        assert_eq!(get(&conn), Ok(typed));
    }

    #[test]
    fn the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let v = get(&conn).unwrap();
        assert_eq!(v.clean, None);
        let with = |c: Option<&str>| Voice { clean: c.map(Into::into), ..v.clone() };
        set(&conn, &with(Some("Alt+Shift+Space"))).unwrap();
        assert_eq!(get(&conn).unwrap().clean.as_deref(), Some("Alt+Shift+Space"));
        assert!(set(&conn, &with(Some("Alt+Nope"))).is_err());
        assert_eq!(get(&conn).unwrap().clean.as_deref(), Some("Alt+Shift+Space"), "a refused save changes nothing");
        set(&conn, &with(None)).unwrap();
        assert_eq!(get(&conn).unwrap().clean, None);
    }

    #[test]
    fn fn_alone_is_a_shortcut() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let fn_key = Voice { on: true, key: "Fn".into(), clean: None, key2: None, clean2: None, mode: "tap".into(), paste: "clipboard".into(), rate: false, sounds: true, min_key_ms: 200, double_tap_lock: true, double_tap_only: false, live: true };
        set(&conn, &fn_key).unwrap();
        assert_eq!(get(&conn), Ok(fn_key));
    }

    #[test]
    fn each_action_takes_a_second_key() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let v = Voice { key: "Fn".into(), key2: Some("PageDown".into()), clean: Some("Alt+Space".into()), clean2: Some("End".into()), ..get(&conn).unwrap() };
        set(&conn, &v).unwrap();
        assert_eq!(get(&conn), Ok(v.clone()));
        assert_eq!(v.keys().into_iter().filter(|(_, c)| *c).map(|(k, _)| k).collect::<Vec<_>>(), ["Alt+Space", "End"]);
        for (bad, says) in [
            (Voice { key2: Some("Alt+Nope".into()), ..v.clone() }, "can't be a shortcut"),
            (Voice { clean: None, ..v.clone() }, "first Dictate with cleanup key"),
        ] {
            assert!(set(&conn, &bad).unwrap_err().contains(says), "{bad:?}");
        }
        assert_eq!(get(&conn), Ok(v), "a refused save changes nothing");
    }

    #[test]
    fn settings_from_a_build_without_second_keys_still_load() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        for (k, val) in [("voice_key", "Fn"), ("voice_key_clean", "Alt+Space")] {
            conn.execute("INSERT INTO setting(key, value) VALUES (?1, ?2)", [k, val]).unwrap();
        }
        let v = get(&conn).unwrap();
        assert_eq!((v.key2, v.clean2, v.rate), (None, None, false));
        // and what the Settings page of that build sends
        let old: Voice = serde_json::from_str(r#"{"on":true,"key":"Fn","clean":null,"mode":"hold","paste":"clipboard"}"#).unwrap();
        assert_eq!((&old.key2, &old.clean2, old.rate), (&None, &None, false));
        set(&conn, &Voice { rate: true, ..old }).unwrap();
        assert!(get(&conn).unwrap().rate, "Ask how it went saves");
    }

    #[test]
    fn sounds_are_on_unless_switched_off() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        assert!(get(&conn).unwrap().sounds, "new users, and anyone from before the switch");
        set(&conn, &Voice { sounds: false, ..get(&conn).unwrap() }).unwrap();
        assert!(!get(&conn).unwrap().sounds);
        let saved: String = conn.query_row("SELECT value FROM setting WHERE key = 'voice_sounds'", [], |r| r.get(0)).unwrap();
        assert_eq!(saved, "0");
        let old: Voice = serde_json::from_str(r#"{"on":true,"key":"Alt+Space","clean":null,"mode":"hold","paste":"clipboard"}"#).unwrap();
        assert!(old.sounds, "a page from before the switch leaves it on");
    }

    #[test]
    fn missing_unknown_and_invalid_saved_values_fall_back() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let plant = |rows: &[(&str, &str)]| for (k, val) in rows {
            conn.execute("INSERT INTO setting(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2", [k, val]).unwrap();
        };
        plant(&[("voice_on", "maybe"), ("voice_rate", "yes"), ("voice_sounds", "maybe"), ("voice_key", ""), ("voice_key_clean", ""), ("voice_key_2", ""), ("voice_key_clean_2", "Alt+Nope"), ("voice_mode", "shout"), ("voice_paste", "fax")]);
        let v = get(&conn).unwrap();
        assert!(!v.on && !v.rate && !v.sounds, "anything but 1 is off");
        assert_eq!((v.key.as_str(), v.clean, v.key2, v.clean2), ("Alt+Space", None, None, None));
        assert_eq!((v.mode.as_str(), v.paste.as_str()), ("hold", "clipboard"));
        plant(&[("voice_key", "Nope+Nope")]);
        assert_eq!(get(&conn).unwrap().key, "Alt+Space");
        plant(&[("voice_on", "1"), ("voice_key", "Fn"), ("voice_mode", "tap"), ("voice_paste", "type"), ("voice_key_2", "Ctrl+KeyD")]);
        let v = get(&conn).unwrap();
        assert_eq!((v.on, v.key.as_str(), v.mode.as_str(), v.paste.as_str(), v.key2.as_deref()), (true, "Fn", "tap", "type", Some("Ctrl+KeyD")));
    }

    // AC47, Q45: Tap mode stored by an older build reads as the one mode with the lock on, and its row stays.
    #[test]
    fn a_stored_tap_mode_gets_the_lock_and_is_written_back_unchanged() {
        let (conn, _tmp) = db();
        conn.execute("INSERT INTO setting(key, value) VALUES ('voice_mode', 'tap')", []).unwrap();
        let v = get(&conn).unwrap();
        assert!(v.double_tap_lock);
        set(&conn, &Voice { min_key_ms: 300, ..v }).unwrap();
        let mode: String = conn.query_row("SELECT value FROM setting WHERE key = 'voice_mode'", [], |r| r.get(0)).unwrap();
        assert_eq!(mode, "tap");
    }

    fn db() -> (Connection, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        (crate::storage::open(tmp.path()).unwrap(), tmp)
    }

    const NAMES: [&str; 5] = ["Fn", "Ctrl", "Alt", "Super", "Shift"];

    // AC63
    #[test]
    fn every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots() {
        let (conn, _tmp) = db();
        let sets: Vec<String> = (1..32u32).map(|b| NAMES.iter().enumerate().filter(|(i, _)| b & (1 << i) != 0).map(|(_, n)| *n).collect::<Vec<_>>().join("+")).collect();
        assert_eq!(sets.len(), 31);
        let more = ["LAlt", "RAlt", "Ctrl+RShift", "Fn+LSuper", "Fn+KeyD", "Fn+Alt+KeyD", "Alt+Ctrl"].map(String::from);
        let base = get(&conn).unwrap();
        for k in sets.iter().chain(&more) {
            for v in [
                Voice { key: k.clone(), ..base.clone() },
                Voice { key2: Some(k.clone()), ..base.clone() },
                Voice { clean: Some(k.clone()), ..base.clone() },
                Voice { clean: Some(k.clone()), clean2: Some(k.clone()), ..base.clone() },
            ] {
                set(&conn, &v).unwrap();
                assert_eq!(get(&conn), Ok(v), "{k}");
            }
        }
    }

    // AC64
    #[test]
    fn every_key_an_older_build_could_store_still_saves_and_loads() {
        let (conn, _tmp) = db();
        for k in ["Fn", "Alt+Space", "Ctrl+Shift+KeyD", "Cmd+Shift+D", "Alt+D", "F5", "PageDown", "End"] {
            let v = Voice { key: k.into(), ..get(&conn).unwrap() };
            set(&conn, &v).unwrap();
            assert_eq!(get(&conn), Ok(v), "{k}");
            assert!(old(k), "{k}");
        }
    }

    // AC65: an older build keeps a key only when it's Fn or parses as a Shortcut.
    #[test]
    fn each_new_form_fails_the_older_builds_check() {
        for k in ["Alt", "Ctrl+Alt", "Ctrl+Alt+Super+Shift", "LAlt", "Ctrl+RShift", "Fn+Ctrl", "Fn+KeyD", "Fn+Alt+KeyD"] {
            assert!(k.parse::<Shortcut>().is_err() && k != "Fn" && !old(k), "{k}");
        }
    }

    /// Keys that can't be a shortcut. The same list for `set` and for `parse` (C1).
    const REFUSED: [&str; 8] = ["Ctrl+Ctrl", "Ctrl+Ctrl+Alt", "Fn+Fn", "Alt+LAlt", "LAlt+RAlt", "Ctrl+", "Hyper", "KeyD+Fn"];

    // AC66, trial 1 C1
    #[test]
    fn a_kind_named_twice_or_an_unknown_name_is_refused_and_writes_nothing() {
        let (conn, _tmp) = db();
        let was = get(&conn).unwrap();
        for k in REFUSED {
            for v in [Voice { key: k.into(), ..was.clone() }, Voice { key2: Some(k.into()), ..was.clone() }, Voice { clean: Some(k.into()), ..was.clone() }] {
                assert_eq!(set(&conn, &v), Err(format!("{k} can't be a shortcut.")));
            }
            assert_eq!(get(&conn), Ok(was.clone()));
        }
    }

    // AC66, trial 1 C1
    #[test]
    fn parse_reads_a_modifier_only_key_in_any_order_and_nothing_named_twice() {
        use crate::hotkey::tests::m;
        assert_eq!(parse("Ctrl+Alt"), parse("Alt+Ctrl"));
        assert_eq!(parse("Ctrl+Alt"), Some(Hotkey { key: None, mods: m(&[CTRL, ALT]) }));
        assert_eq!(parse("Ctrl+LAlt"), Some(Hotkey { key: None, mods: Mods::of(CTRL, EITHER).with(ALT, LEFT) }));
        assert_eq!(parse("Fn"), Some(Hotkey { key: None, mods: m(&[FN_KIND]) }));
        assert_eq!(parse("Fn+Alt+KeyD"), Some(Hotkey { key: Some(0x02), mods: m(&[FN_KIND, ALT]) }));
        assert_eq!(parse("Cmd+Shift+D"), Some(Hotkey { key: Some(0x02), mods: m(&[SUPER, SHIFT]) }));
        for k in REFUSED.iter().chain(&["", "Alt+Nope", "Ctrl+Alt+KeyD+KeyE"]) {
            assert_eq!(parse(k), None, "{k}");
        }
    }

    // AC67, trial 1 C20, Q21
    #[test]
    fn a_readable_cleanup_key_is_stored_first() {
        let (conn, _tmp) = db();
        let base = get(&conn).unwrap();
        let with = |c: &str, c2: &str| Voice { clean: Some(c.into()), clean2: Some(c2.into()), ..base.clone() };
        set(&conn, &with("Ctrl+Alt", "Alt+KeyC")).unwrap();
        let row = |k: &str| read_text(&conn, k).unwrap().unwrap();
        assert_eq!((row("voice_key_clean"), row("voice_key_clean_2")), ("Alt+KeyC".into(), "Ctrl+Alt".into()));
        let v = get(&conn).unwrap();
        assert_eq!((v.clean.as_deref(), v.clean2.as_deref()), (Some("Alt+KeyC"), Some("Ctrl+Alt")));
        // What an older build reads: a first cleanup key and no second one.
        let keep = |k: String| Some(k).filter(|k| old(k));
        assert_eq!((keep(row("voice_key_clean")), keep(row("voice_key_clean_2"))), (Some("Alt+KeyC".into()), None));
        for (c, c2) in [("Alt+KeyC", "Alt+KeyE"), ("Ctrl+Alt", "LAlt"), ("Alt+KeyC", "Ctrl+Alt")] {
            set(&conn, &with(c, c2)).unwrap();
            assert_eq!((row("voice_key_clean"), row("voice_key_clean_2")), (c.into(), c2.into()), "order kept");
        }
    }

    // AC68
    #[test]
    fn the_three_hold_settings_default_and_are_stored_under_their_own_keys() {
        let (conn, _tmp) = db();
        let v = get(&conn).unwrap();
        assert_eq!((v.min_key_ms, v.double_tap_lock, v.double_tap_only), (200, true, false));
        let old_json: Voice = serde_json::from_str(r#"{"on":true,"key":"Fn","clean":null,"mode":"hold","paste":"clipboard"}"#).unwrap();
        assert_eq!((old_json.min_key_ms, old_json.double_tap_lock, old_json.double_tap_only), (200, true, false));
        set(&conn, &Voice { min_key_ms: 500, double_tap_lock: true, double_tap_only: true, ..v.clone() }).unwrap();
        let row = |k: &str| read_text(&conn, k).unwrap().unwrap();
        assert_eq!((row("voice_min_key_ms"), row("voice_double_tap_lock"), row("voice_double_tap_only")), ("500".into(), "1".into(), "1".into()));
        set(&conn, &Voice { double_tap_lock: false, double_tap_only: true, ..v.clone() }).unwrap();
        assert_eq!(row("voice_double_tap_only"), "0", "double-tap only needs the lock");
        // Q48: 0.1 s to 0.5 s only.
        for ms in [0, 99, 501, 2000] {
            assert!(set(&conn, &Voice { min_key_ms: ms, ..v.clone() }).is_err(), "{ms}");
        }
        assert_eq!(row("voice_min_key_ms"), "200");
        for ms in [100, 500] {
            set(&conn, &Voice { min_key_ms: ms, ..v.clone() }).unwrap();
        }
        for (k, val) in [("voice_min_key_ms", "soon"), ("voice_double_tap_lock", "maybe"), ("voice_double_tap_only", "maybe")] {
            write_text(&conn, k, val).unwrap();
        }
        let v = get(&conn).unwrap();
        assert_eq!((v.min_key_ms, v.double_tap_lock, v.double_tap_only), (200, true, false));
        // Q48: a value stored outside 0.1 s to 0.5 s (by this job's earlier rounds) reads as the nearest bound, and
        // reading leaves the row as it was.
        for (stored, reads) in [("3000", 500), ("501", 500), ("0", 100), ("-5", 100), ("99", 100), ("300", 300)] {
            write_text(&conn, "voice_min_key_ms", stored).unwrap();
            assert_eq!(get(&conn).unwrap().min_key_ms, reads, "{stored}");
            assert_eq!(row("voice_min_key_ms"), stored, "not rewritten");
        }
    }

    #[test]
    fn saving_writes_every_key_as_text_and_an_unset_key_as_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        set(&conn, &get(&conn).unwrap()).unwrap();
        let rows: Vec<(String, String)> = conn.prepare("SELECT key, value FROM setting ORDER BY key").unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        // Job 518, AC2: Transcribe while you talk under `voice_live`, beside the other switches.
        let want = [("voice_double_tap_lock", "1"), ("voice_double_tap_only", "0"), ("voice_key", "Alt+Space"), ("voice_key_2", ""), ("voice_key_clean", ""), ("voice_key_clean_2", ""), ("voice_live", "1"), ("voice_min_key_ms", "200"), ("voice_mode", "hold"), ("voice_on", "1"), ("voice_paste", "clipboard"), ("voice_rate", "0"), ("voice_sounds", "1")];
        assert_eq!(rows, want.map(|(k, v)| (k.to_string(), v.to_string())));
        set(&conn, &Voice { live: false, ..get(&conn).unwrap() }).unwrap();
        assert_eq!(read_text(&conn, "voice_live").unwrap().as_deref(), Some("0"));
    }

    // Job 518, AC1
    #[test]
    fn transcribe_while_you_talk_is_on_unless_switched_off() {
        let (conn, _tmp) = db();
        assert!(get(&conn).unwrap().live, "no voice_live row: on");
        conn.execute("INSERT INTO setting(key, value) VALUES ('voice_live', '0')", []).unwrap();
        assert!(!get(&conn).unwrap().live, "stored off");
        let old: Voice = serde_json::from_str(r#"{"on":true,"key":"Alt+Space","clean":null,"mode":"hold","paste":"clipboard"}"#).unwrap();
        assert!(old.live, "a Voice with no live field, as a page from before the switch sends");
    }
}
