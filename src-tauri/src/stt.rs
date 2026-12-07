//! Meeting speech-to-text: which transcriber writes a meeting up, from meeting notes' setting or a one-off pick
//! (Transcribe again), or a meeting's own pick on the pill (#478). The setting is stored as before: `ai::STT` for the
//! Endpoint, `models::MEETING_STT` for the Local model. `ai::STT` holds an Endpoint only while it is the setting, so an
//! older build never sends a meeting off this Mac against it; the Endpoint the pill offers is kept in `ai::OFFER`.

use crate::ai::{self, Keys, Own, SttEndpoint};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

/// Meeting speech-to-text as Settings and Transcribe again see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Pick {
    /// A model on this Mac; none is meeting notes' own (Settings › Meeting notes › Speech-to-text).
    Local {
        #[serde(default)]
        model: Option<String>,
    },
    Endpoint { provider: i64, model: String },
    /// The setting's Endpoint lost its provider: new meetings wait until a model is picked again.
    NotSet,
}

/// What a write-up transcribes with.
pub enum Transcriber {
    /// On this Mac; none is meeting notes' own model.
    Local(Option<String>),
    Endpoint(SttEndpoint),
    /// The setting picks an Endpoint that can't be used, and why: its chunks fail with this, and the meeting offers
    /// Transcribe locally.
    Unavailable(String),
}

/// The setting for new meetings.
pub fn saved(db: &Connection) -> Result<Pick, String> {
    Ok(match ai::own(db, ai::STT)? {
        Own::Slot => Pick::Local { model: None },
        Own::NotSet => Pick::NotSet,
        Own::Pick(provider, model) => Pick::Endpoint { provider, model },
    })
}

/// The saved Endpoint the pill offers: the setting's while it is an Endpoint, else the last one that passed Test.
/// None once its provider is gone, or when nothing parses. Reads only.
pub fn offer(db: &Connection) -> Result<Option<(ai::Record, String)>, String> {
    let (provider, model) = match (ai::own(db, ai::STT)?, ai::own(db, ai::OFFER)?) {
        (Own::Pick(p, m), _) | (_, Own::Pick(p, m)) => (p, m),
        _ => return Ok(None),
    };
    Ok(ai::find(db, provider).ok().map(|r| (r, model)))
}

/// The saved Endpoint as Settings shows it, or none.
pub fn offered(db: &Connection) -> Result<Option<Pick>, String> {
    Ok(offer(db)?.map(|(r, model)| Pick::Endpoint { provider: r.id, model }))
}

/// Back to the Local model for new meetings; the saved Endpoint is kept for the pill.
pub fn use_local(db: &Connection) -> Result<(), String> {
    let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
    if let Own::Pick(p, m) = ai::own(&tx, ai::STT)? {
        ai::save_endpoint(&tx, ai::OFFER, p, &m)?; // a user coming from an older build has it only here
    }
    ai::feature_set(&tx, ai::STT, "local")?;
    tx.commit().map_err(|e| e.to_string())
}

/// The saved Endpoint becomes the setting for new meetings; refused when none is saved.
pub fn use_endpoint(db: &Connection) -> Result<(), String> {
    let (r, model) = offer(db)?.ok_or("Test a model first: no Endpoint is saved.")?;
    let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
    ai::save_endpoint(&tx, ai::OFFER, r.id, &model)?;
    ai::save_endpoint(&tx, ai::STT, r.id, &model)?;
    tx.commit().map_err(|e| e.to_string())
}

/// Remove on the Endpoint row: forgets the saved Endpoint, so new meetings use the Local model and the pill asks nothing.
pub fn forget(db: &Connection) -> Result<(), String> {
    db.execute("DELETE FROM setting WHERE key IN (?1, ?2)", [ai::STT, ai::OFFER]).map(drop).map_err(|e| format!("Couldn't remove the Endpoint: {e}"))
}

/// Meeting `id`'s pick on the pill, or none: NULL, a value that doesn't parse, or no such meeting. A read that fails is
/// an error, never no pick: no pick means the setting, which may be the Endpoint a Local pick kept the audio from.
pub fn picked(db: &Connection, id: i64) -> Result<Option<Pick>, String> {
    use rusqlite::OptionalExtension;
    let v: Option<Option<String>> = db.query_row("SELECT stt_pick FROM meeting WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(|e| format!("Couldn't read the meeting's pick: {e}"))?;
    Ok(v.flatten().and_then(|v| serde_json::from_str(&v).ok()))
}

/// Keeps `pick` with meeting `id`, or clears it (none).
pub fn keep(db: &Connection, id: i64, pick: Option<&Pick>) -> Result<(), String> {
    let json = match pick {
        // `{"kind":"local"}`, without the `"model":null` serde would add.
        Some(Pick::Local { model: None }) => Some(r#"{"kind":"local"}"#.to_string()),
        Some(p) => Some(serde_json::to_string(p).map_err(|e| e.to_string())?),
        None => None,
    };
    db.execute("UPDATE meeting SET stt_pick = ?1 WHERE id = ?2", rusqlite::params![json, id]).map(drop).map_err(|e| e.to_string())
}

/// The setting's transcriber, or `pick`'s for this once. A setting that can't be used still writes up (Unavailable);
/// a pick that can't is refused.
pub fn resolve(db: &Connection, keys: &dyn Keys, pick: Option<&Pick>) -> Result<Transcriber, String> {
    match pick {
        None => Ok(match ai::stt_endpoint(db, keys) {
            Ok(None) => Transcriber::Local(None),
            Ok(Some(e)) => Transcriber::Endpoint(e),
            Err(e) => Transcriber::Unavailable(e),
        }),
        Some(Pick::Local { model }) => Ok(Transcriber::Local(model.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(Into::into))),
        Some(Pick::Endpoint { provider, model }) if !model.trim().is_empty() => ai::stt_endpoint_for(db, keys, *provider, model.trim()).map(Transcriber::Endpoint),
        Some(_) => Err("Pick a model to transcribe with.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tests::{add_ok, db, Memory};

    fn endpoint(t: Result<Transcriber, String>) -> (String, String) {
        match t {
            Ok(Transcriber::Endpoint(e)) => (e.provider, e.model),
            _ => panic!("not an Endpoint"),
        }
    }

    #[test]
    fn the_setting_is_the_local_model_until_an_endpoint_is_picked_and_not_set_once_its_provider_goes() {
        let (_t, mut c) = db();
        let keys = Memory::default();
        assert_eq!(saved(&c).unwrap(), Pick::Local { model: None });
        assert!(matches!(resolve(&c, &keys, None), Ok(Transcriber::Local(None))));
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        ai::feature_set(&c, ai::STT, &format!("{p}|whisper-1")).unwrap();
        assert_eq!(saved(&c).unwrap(), Pick::Endpoint { provider: p, model: "whisper-1".into() });
        assert_eq!(endpoint(resolve(&c, &keys, None)), ("Whisper".into(), "whisper-1".into()));
        ai::remove(&mut c, &keys, p).unwrap();
        assert_eq!(saved(&c).unwrap(), Pick::NotSet);
        assert!(matches!(resolve(&c, &keys, None), Ok(Transcriber::Unavailable(e)) if e == "Meeting speech-to-text: Not set"), "the write-up still runs, offering Transcribe locally");
        use_local(&c).unwrap();
        assert_eq!(saved(&c).unwrap(), Pick::Local { model: None });
    }

    #[test]
    fn a_pick_for_this_once_wins_over_the_setting_and_a_bad_one_is_refused() {
        let (_t, c) = db();
        let keys = Memory::default();
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        let local = |m: &str| resolve(&c, &keys, Some(&Pick::Local { model: Some(m.into()) }));
        assert!(matches!(local(" whisper-turbo "), Ok(Transcriber::Local(Some(m))) if m == "whisper-turbo"));
        assert!(matches!(local(" "), Ok(Transcriber::Local(None))), "a blank local model is meeting notes' own");
        assert_eq!(endpoint(resolve(&c, &keys, Some(&Pick::Endpoint { provider: p, model: " large-v3 ".into() }))), ("Whisper".into(), "large-v3".into()));
        assert_eq!(saved(&c).unwrap(), Pick::Local { model: None }, "the setting for new meetings stays");
        let refused = |pick: Pick| resolve(&c, &keys, Some(&pick)).err().unwrap();
        assert_eq!(refused(Pick::Endpoint { provider: p, model: "  ".into() }), "Pick a model to transcribe with.");
        assert_eq!(refused(Pick::NotSet), "Pick a model to transcribe with.");
        assert_eq!(refused(Pick::Endpoint { provider: p + 1, model: "m".into() }), "That provider no longer exists");
    }

    fn read(c: &Connection, key: &str) -> Option<String> {
        crate::storage::read_text(c, key).unwrap()
    }
    fn plant(c: &Connection, key: &str, p: i64, m: &str) {
        crate::storage::write_text(c, key, &format!(r#"{{"provider":{p},"model":"{m}"}}"#)).unwrap();
    }
    fn offered_of(c: &Connection) -> Option<(i64, String)> {
        offer(c).unwrap().map(|(r, m)| (r.id, m))
    }

    #[test]
    fn an_older_builds_endpoint_is_the_setting_and_the_saved_endpoint_and_reading_writes_nothing() {
        // AC27, AC32
        let (_t, c) = db();
        let keys = Memory::default();
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        let q = add_ok(&c, &keys, "openai", "Other", "http://localhost:8001/v1", "").id;
        plant(&c, ai::STT, p, "whisper-1");
        let rows = || c.query_row("SELECT group_concat(key || '=' || value, ';') FROM setting", [], |r| r.get::<_, Option<String>>(0)).unwrap();
        let before = rows();
        assert_eq!(saved(&c).unwrap(), Pick::Endpoint { provider: p, model: "whisper-1".into() });
        assert_eq!(offered_of(&c), Some((p, "whisper-1".into())));
        assert_eq!(rows(), before, "reading writes nothing");
        plant(&c, ai::OFFER, q, "other-1");
        assert_eq!(offered_of(&c), Some((p, "whisper-1".into())), "the setting's Endpoint wins over the key an older build left alone");
    }

    #[test]
    fn local_keeps_the_endpoint_for_the_pill_and_endpoint_brings_it_back() {
        // AC28, AC29, AC30
        let (_t, c) = db();
        let keys = Memory::default();
        assert_eq!(use_endpoint(&c).unwrap_err(), "Test a model first: no Endpoint is saved.");
        assert_eq!(read(&c, ai::STT), None, "a refused default writes nothing");
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        plant(&c, ai::STT, p, "whisper-1"); // as an older build left it
        use_local(&c).unwrap();
        assert_eq!((read(&c, ai::STT), read(&c, ai::OFFER).as_deref()), (None, Some(r#"{"provider":1,"model":"whisper-1"}"#)));
        assert_eq!(saved(&c).unwrap(), Pick::Local { model: None });
        assert_eq!(offered(&c).unwrap(), Some(Pick::Endpoint { provider: p, model: "whisper-1".into() }));
        use_endpoint(&c).unwrap();
        assert_eq!(read(&c, ai::STT).as_deref(), Some(r#"{"provider":1,"model":"whisper-1"}"#), "the form an older build reads");
        assert_eq!(saved(&c).unwrap(), Pick::Endpoint { provider: p, model: "whisper-1".into() });
    }

    #[test]
    fn a_removed_provider_takes_its_saved_endpoint_with_it_and_leaves_another_ones() {
        // AC33
        let (_t, mut c) = db();
        let keys = Memory::default();
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        let q = add_ok(&c, &keys, "openai", "Other", "http://localhost:8001/v1", "").id;
        plant(&c, ai::STT, p, "whisper-1");
        plant(&c, ai::OFFER, q, "other-1");
        ai::remove(&mut c, &keys, p).unwrap();
        assert_eq!((saved(&c).unwrap(), read(&c, ai::OFFER).is_some()), (Pick::NotSet, true));
        assert_eq!(offered_of(&c), Some((q, "other-1".into())));
        ai::remove(&mut c, &keys, q).unwrap();
        assert_eq!((read(&c, ai::OFFER), offered_of(&c)), (None, None));
    }

    #[test]
    fn a_saved_endpoint_that_doesnt_parse_or_lost_its_provider_is_none() {
        // AC34, AC23
        let (_t, c) = db();
        crate::storage::write_text(&c, ai::OFFER, "garbage").unwrap();
        assert_eq!(offered_of(&c), None);
        plant(&c, ai::OFFER, 42, "m");
        assert_eq!(offered_of(&c), None);
    }

    #[test]
    fn forget_deletes_both_keys_and_with_nothing_saved_does_nothing() {
        // AC58
        let (_t, c) = db();
        let keys = Memory::default();
        forget(&c).unwrap();
        let p = add_ok(&c, &keys, "openai", "Whisper", "http://localhost:8000/v1", "").id;
        plant(&c, ai::STT, p, "whisper-1");
        plant(&c, ai::OFFER, p, "whisper-1");
        forget(&c).unwrap();
        assert_eq!((read(&c, ai::STT), read(&c, ai::OFFER), offered_of(&c)), (None, None, None));
        assert_eq!(saved(&c).unwrap(), Pick::Local { model: None });
    }

    #[test]
    fn meeting_stt_endpoint_holds_an_endpoint_only_while_it_is_the_setting_whatever_the_order() {
        // AC31: Test passing (as the default or not), Test failing, Local, Endpoint, a pick, Transcribe again, Remove.
        let (base, _) = crate::ai::tests::server(|_, _, _| (200, r#"{"segments":[{"start":0.1,"end":0.5,"text":"hi"}]}"#.into()));
        let (_t, c) = db();
        let keys = Memory::default();
        let p = add_ok(&c, &keys, "openai", "Cloud", &base, "").id;
        let id: i64 = c.query_row("INSERT INTO meeting(started, state) VALUES (1, 'done') RETURNING id", [], |r| r.get(0)).unwrap();
        let db = std::sync::Mutex::new(c);
        // Each step gives the default it leaves (Some(true) for the Endpoint), or none when it leaves the default as it was.
        type Step = fn(&std::sync::Mutex<Connection>, &Memory, i64, i64) -> Option<bool>;
        let steps: [Step; 8] = [
            |db, k, p, _| ai::stt_test(db, k, p, "w", true).ok().map(|_| true),
            |db, k, p, _| ai::stt_test(db, k, p, "w", false).ok().and(None),
            |db, k, p, _| ai::stt_test(db, k, p, " ", true).ok().map(|_| true),
            |db, _, _, _| use_local(&db.lock().unwrap()).ok().map(|_| false),
            |db, _, _, _| use_endpoint(&db.lock().unwrap()).ok().map(|_| true),
            |db, _, p, id| keep(&db.lock().unwrap(), id, Some(&Pick::Endpoint { provider: p, model: "w".into() })).ok().and(None),
            |db, _, _, id| keep(&db.lock().unwrap(), id, None).ok().and(None),
            |db, _, _, _| forget(&db.lock().unwrap()).ok().map(|_| false),
        ];
        for order in [[0, 3, 4, 5, 6, 7, 1, 2], [1, 4, 3, 0, 7, 4, 5, 2], [2, 7, 0, 5, 3, 1, 4, 6], [7, 6, 5, 4, 3, 2, 1, 0]] {
            let mut endpoint = false;
            forget(&db.lock().unwrap()).unwrap();
            for i in order {
                endpoint = steps[i](&db, &keys, p, id).unwrap_or(endpoint);
                // The rule an older build relies on, checked against what the step did, not against a read of the same key.
                assert_eq!(read(&db.lock().unwrap(), ai::STT).is_some_and(|v| v != "none"), endpoint, "after step {i} of {order:?}");
            }
        }
    }

    #[test]
    fn a_meetings_pick_is_kept_as_the_page_sends_it_and_a_bad_one_is_no_pick() {
        // AC46, AC53
        let (_t, c) = db();
        let id: i64 = c.query_row("INSERT INTO meeting(started, state) VALUES (1, 'done') RETURNING id", [], |r| r.get(0)).unwrap();
        let raw = || c.query_row("SELECT stt_pick FROM meeting WHERE id = ?1", [id], |r| r.get::<_, Option<String>>(0)).unwrap();
        assert_eq!(picked(&c, id), Ok(None));
        keep(&c, id, Some(&Pick::Local { model: None })).unwrap();
        assert_eq!((raw().as_deref(), picked(&c, id)), (Some(r#"{"kind":"local"}"#), Ok(Some(Pick::Local { model: None }))));
        keep(&c, id, Some(&Pick::Endpoint { provider: 3, model: "m".into() })).unwrap();
        assert_eq!(raw().as_deref(), Some(r#"{"kind":"endpoint","provider":3,"model":"m"}"#));
        c.execute("UPDATE meeting SET stt_pick = 'nonsense' WHERE id = ?1", [id]).unwrap();
        assert_eq!(picked(&c, id), Ok(None));
        keep(&c, id, None).unwrap();
        assert_eq!(raw(), None);
        assert_eq!(picked(&c, 99), Ok(None), "no such meeting");
        c.execute_batch("ALTER TABLE meeting RENAME COLUMN stt_pick TO x").unwrap();
        assert!(picked(&c, id).unwrap_err().starts_with("Couldn't read the meeting's pick"), "AC65: a read that fails is not no pick");
    }

    #[test]
    fn a_pick_reads_and_writes_as_the_page_sends_it() {
        let read = |s: &str| serde_json::from_str::<Pick>(s).unwrap();
        assert_eq!(read(r#"{"kind":"local"}"#), Pick::Local { model: None });
        assert_eq!(read(r#"{"kind":"local","model":"a"}"#), Pick::Local { model: Some("a".into()) });
        assert_eq!(read(r#"{"kind":"endpoint","provider":3,"model":"m"}"#), Pick::Endpoint { provider: 3, model: "m".into() });
        assert_eq!(serde_json::to_string(&Pick::NotSet).unwrap(), r#"{"kind":"not_set"}"#);
    }
}
