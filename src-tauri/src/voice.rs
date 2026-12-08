//! Voice typing's own settings: on or off, its two shortcuts (Dictate, and Dictate with cleanup), and whether you hold or tap them.

use crate::storage::{read_choice, read_switch, read_text, write_switch, write_text};
use rusqlite::Connection;
use tauri_plugin_global_shortcut::Shortcut;

pub const MODES: [&str; 2] = ["hold", "tap"];
/// How words are added: through the clipboard, or typed out key by key.
pub const PASTES: [&str; 2] = ["clipboard", "type"];
/// Tap mode stops by itself after this long: one Parakeet call, no chunking.
pub const TAP_LIMIT_SECS: u64 = 300;
/// fn on its own: no accelerator can hold it, so an event tap watches for it (`fnkey`).
pub const FN: &str = "Fn";

/// The modifiers of a modifier-only key, as bits of one set.
pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const SUPER: u8 = 4;
pub const SHIFT: u8 = 8;

/// The set of a modifier-only key: two or more of `Ctrl`, `Alt`, `Super` and `Shift`, each once, in any order, held
/// alone. None for any other key. No accelerator can hold it, so the fn tap watches for it too.
pub fn mods(key: &str) -> Option<u8> {
    let mut set = 0;
    for k in key.split('+') {
        let bit = match k {
            "Ctrl" => CTRL,
            "Alt" => ALT,
            "Super" => SUPER,
            "Shift" => SHIFT,
            _ => return None,
        };
        if set & bit != 0 {
            return None;
        }
        set |= bit;
    }
    (set.count_ones() > 1).then_some(set)
}

fn valid(key: &str) -> bool {
    key == FN || mods(key).is_some() || key.parse::<Shortcut>().is_ok()
}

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
    pub mode: String,
    pub paste: String,
    /// "Ask how it went": 👍/👎 on the pill after each dictation. Off unless turned on.
    #[serde(default)]
    pub rate: bool,
    /// A sound when voice typing starts and stops. On unless turned off; older builds never read it.
    #[serde(default = "on")]
    pub sounds: bool,
}

fn on() -> bool {
    true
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

    /// Whether `key` starts Dictate with cleanup (and not plain Dictate).
    pub fn is_clean(&self, key: &str) -> bool {
        self.keys().iter().any(|(k, c)| k == key && *c)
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
    let opt = |o: &Option<String>| o.clone().unwrap_or_default();
    let err = |e: rusqlite::Error| format!("Couldn't save voice typing's settings: {e}");
    for (k, on) in [("voice_on", v.on), ("voice_rate", v.rate), ("voice_sounds", v.sounds)] {
        write_switch(conn, k, on).map_err(err)?;
    }
    for (k, val) in [("voice_key", &v.key), ("voice_key_clean", &opt(&v.clean)), ("voice_key_2", &opt(&v.key2)), ("voice_key_clean_2", &opt(&v.clean2)), ("voice_mode", &v.mode), ("voice_paste", &v.paste)] {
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
        let v = |on, key: &str, mode: &str| Voice { on, key: key.into(), clean: None, key2: None, clean2: None, mode: mode.into(), paste: "clipboard".into(), rate: false, sounds: true };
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
        let fn_key = Voice { on: true, key: "Fn".into(), clean: None, key2: None, clean2: None, mode: "tap".into(), paste: "clipboard".into(), rate: false, sounds: true };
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
        assert!(v.is_clean("End") && v.is_clean("Alt+Space") && !v.is_clean("PageDown") && !v.is_clean("Fn"));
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

    // AC14
    #[test]
    fn two_or_more_modifiers_held_alone_are_a_key_in_each_of_the_four_slots() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let names = ["Ctrl", "Alt", "Shift", "Super"];
        let sets: Vec<String> = (0..16u32)
            .filter(|b| b.count_ones() >= 2)
            .map(|b| names.iter().enumerate().filter(|(i, _)| b & (1 << i) != 0).map(|(_, n)| *n).collect::<Vec<_>>().join("+"))
            .collect();
        assert_eq!(sets.len(), 11);
        for k in &sets {
            let base = get(&conn).unwrap();
            for v in [
                Voice { key: k.clone(), ..base.clone() },
                Voice { key2: Some(k.clone()), ..base.clone() },
                Voice { clean: Some(k.clone()), ..base.clone() },
                Voice { clean: Some("Alt+KeyC".into()), clean2: Some(k.clone()), ..base.clone() },
            ] {
                set(&conn, &v).unwrap();
                assert_eq!(get(&conn), Ok(v));
            }
        }
    }

    // AC15
    #[test]
    fn one_modifier_a_repeated_one_or_fn_with_one_is_refused_and_writes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let was = get(&conn).unwrap();
        for k in ["Ctrl", "Alt", "Shift", "Super", "Ctrl+Ctrl", "Fn+Ctrl"] {
            assert_eq!(set(&conn, &Voice { key: k.into(), ..was.clone() }), Err(format!("{k} can't be a shortcut.")));
            assert_eq!(set(&conn, &Voice { key2: Some(k.into()), ..was.clone() }), Err(format!("{k} can't be a shortcut.")));
            assert_eq!(get(&conn), Ok(was.clone()));
        }
    }

    // AC16
    #[test]
    fn a_stored_single_modifier_falls_back_to_the_default() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute("INSERT INTO setting(key, value) VALUES ('voice_key', 'Ctrl')", []).unwrap();
        assert_eq!(get(&conn).unwrap().key, "Alt+Space");
    }

    #[test]
    fn mods_reads_a_modifier_only_key_in_any_order_into_one_set() {
        assert_eq!(mods("Ctrl+Alt"), mods("Alt+Ctrl"));
        assert_eq!(mods("Ctrl+Alt+Super+Shift"), Some(CTRL | ALT | SUPER | SHIFT));
        for k in ["Ctrl", "Ctrl+Ctrl", "Fn+Ctrl", "Ctrl+Alt+KeyD", "Fn", "Alt+Space", ""] {
            assert_eq!(mods(k), None, "{k}");
        }
    }

    #[test]
    fn saving_writes_every_key_as_text_and_an_unset_key_as_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        set(&conn, &get(&conn).unwrap()).unwrap();
        let rows: Vec<(String, String)> = conn.prepare("SELECT key, value FROM setting ORDER BY key").unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        let want = [("voice_key", "Alt+Space"), ("voice_key_2", ""), ("voice_key_clean", ""), ("voice_key_clean_2", ""), ("voice_mode", "hold"), ("voice_on", "1"), ("voice_paste", "clipboard"), ("voice_rate", "0"), ("voice_sounds", "1")];
        assert_eq!(rows, want.map(|(k, v)| (k.to_string(), v.to_string())));
    }
}
