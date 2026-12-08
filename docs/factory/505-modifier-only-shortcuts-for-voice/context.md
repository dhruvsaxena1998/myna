# Context

- [Issue #505](https://github.com/dhruvsaxena1998/myna/issues/505): the request. It is wider than the job; the owner cut the scope.
- [`questions.md`](questions.md): the authority. Q14 is the scope. Q1 to Q13 are answered from it. Q15 (the two error texts) is open and not blocking. Q16 to Q19 are enrich's fixes.
- [`research/macos-modifier-shortcuts.md`](research/macos-modifier-shortcuts.md): why macOS's global shortcuts can't hold a key made only of modifiers, and why an event tap on modifier changes can. Its hold threshold and cancel advice is out of scope (Q2).
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys are only added, never renamed or reused. The job adds none: a modifier-only key is a new value of four keys that exist. *Tests*: Rust tests run with a time limit, and no test holds a lock while calling code that takes it. *Shipping*: `README.md` and the wiki page change in the same commit.
- [`GLOSSARY.md`](../../../GLOSSARY.md), *Shortcuts*: "One key runs one action", which is why `clash` must see two spellings of one set as the same key.
- [`src/lib/shortcut.ts`](../../../src/lib/shortcut.ts): `fromKey` returns `null` while only modifiers are down. `keycaps` and `spoken` turn the stored form into keycaps and words, and already split on `+`.
- [`src/lib/recorder.svelte.ts`](../../../src/lib/recorder.svelte.ts): the shared recorder. Its `fn` option lets voice typing take fn and makes meeting notes refuse it; the new `mods` option follows it. `record` calls `voice_pause`.
- [`src/lib/VoiceShortcut.svelte`](../../../src/lib/VoiceShortcut.svelte), [`src/lib/MeetingNotes.svelte`](../../../src/lib/MeetingNotes.svelte), [`src/routes/onboarding/+page.svelte`](../../../src/routes/onboarding/+page.svelte), [`src/lib/ShortcutButton.svelte`](../../../src/lib/ShortcutButton.svelte): the three users of the recorder and the button they share.
- [`src-tauri/src/voice.rs`](../../../src-tauri/src/voice.rs): `valid` accepts `Fn` or what `Shortcut` parses. `get` drops a key that is not valid: `voice_key` falls back to `Alt+Space`, the other three to none. This is what an older build does with a modifier-only key.
- [`src-tauri/src/shortcuts.rs`](../../../src-tauri/src/shortcuts.rs): `swap` registers keys and skips `voice::FN`. `sync_voice` starts the tap. `pause` drops every key while the recorder listens. `dispatch_fn` answers fn. `clash` and `spoken` build the refusal text. The tests use a fake `Registrar`.
- [`src-tauri/src/fnkey.rs`](../../../src-tauri/src/fnkey.rs): the one event tap. It lists `FlagsChanged` only and may change events, so its permission is Accessibility and not Input Monitoring.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): `menu_key` (line 1381) hides fn from the menu bar. `on_fn` and `act` (1619) carry the tap's answer to the Dictation session. `voice_pause` (733) is the recorder's pause.
- [`src-tauri/src/session.rs`](../../../src-tauri/src/session.rs): `key(pressed, clean)` (line 129). Hold mode starts on pressed and stops on released. Tap mode starts or stops on released. The job does not change it. `esc_keys` (line 43) names the keys that catch Esc during a dictation: Esc alone, and Esc with each shortcut's modifiers. It is the one function of this file the job changes (Q16).
- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs): `set` (line 61) refuses a key `Shortcut` can't parse, so it refuses a modifier-only key today.
- [`tests/voice.spec.ts`](../../../tests/voice.spec.ts), [`tests/meeting.spec.ts`](../../../tests/meeting.spec.ts): the UI tests of the recorder. They press keys with `page.keyboard.down` and `up`, and read the calls to `voice_set` and `voice_pause`. No UI test opens onboarding (Q17).
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the tier.

## Wiki pages

The issue has no milestone. The feature is voice typing's shortcut, which the Dictation page describes.

- `docs/wiki/product/stories/04-dictation.md`: under *How it works today*, two or more modifiers held alone (Hyper included) can be a voice typing shortcut, one modifier alone can't, and meeting notes refuses such a key; the decision about the event tap says it now also reports the held modifiers, still with Accessibility only; the known cost that the set held for another app's shortcut starts a dictation.

`README.md` is not a wiki page, and it changes too: the voice typing line says that fn or two or more modifiers held alone can be the shortcut.

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Shortcut | As in [`GLOSSARY.md`](../../../GLOSSARY.md#shortcuts): a key or key combination that runs one action from any app. |
| Modifier | One of ⌃ Control, ⌥ Option, ⇧ Shift and ⌘ Command. Left and right are the same modifier. fn and Caps Lock are not modifiers here. |
| Modifier-only key | A shortcut that is two or more modifiers and no other key. Stored as `Ctrl+Alt`, `Ctrl+Alt+Super+Shift` and so on. |
| Keyed shortcut | A shortcut with a key that is not a modifier, such as `Alt+Space`. What Myna has today, beside fn. |
| Hyper | The four modifiers together, ⌃ ⌥ ⌘ ⇧. Some keyboards and remapping tools send it from one key. |
| Set | The modifiers held at one moment. |
| Exact set | The held set is exactly a key's modifiers: none missing and none more. |
| Largest set | In the recorder: of the sets held since the first modifier went down, the one with the most modifiers; among equals, the first. |
| Recorder | The control in Settings and onboarding that listens for the next key press and saves it as a shortcut. |
| Pause | While a recorder listens, Myna lets go of every shortcut so the press reaches the page (`voice_pause`). |
| Tap (event tap) | The macOS event tap in `fnkey.rs` that tells Myna when modifier keys change. Not Tap mode. |
| Hold mode, Tap mode | Voice typing's two modes: hold the shortcut while speaking, or use it once to start and once to stop. |
| Dictate, Dictate with cleanup | Voice typing's two actions. Each has a key and an optional second key. |
