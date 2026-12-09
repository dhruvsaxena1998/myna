# Context

- [Issue #505](https://github.com/dhruvsaxena1998/myna/issues/505): the request. The job is now wider than it: the owner ruled to copy Hex's shortcut model.
- [`questions.md`](questions.md): the authority. Q22 is the ruling. Q21 and Q23 to Q28 follow from it. Q14 and the entries marked superseded no longer apply. Q5, Q6, Q7, Q11, Q13, Q17 and Q18 still stand. Q4, Q10, Q16 and Q19 give way to Q22 to Q25 where they differ: the exact set, the recorder's two-modifier rule, and Esc through `esc_keys`. Q29 and Q30 are answered as Hex does: Hex's minimum times in Tap mode, and no time limit on a locked dictation. Q31 (what double-tap only does) is open and not blocking. Q32 to Q37 are enrich's fixes.
- [`trial-1.md`](trial-1.md), *Charges*: the bugs round 1 had. The spec has a criterion for each of C1, C10, C11, C12, C20, C60 and C61.
- Hex's source, cloned at `/tmp/hex-505/src` (github.com/kitlangton/Hex): the reference. [`design.md`](design.md) lists the files to read and the four places where Hex's code and Hex's rule differ.
- [`research/macos-modifier-shortcuts.md`](research/macos-modifier-shortcuts.md): section 4 has the two sources that disagree on whether key presses need Input Monitoring, and what Secure Input hides. Section 2 is why fn on an external keyboard is out of scope.
- [Issue #507](https://github.com/dhruvsaxena1998/myna/issues/507): `<set>+Escape` taken from other apps during a dictation. Reading Esc from the tap does not settle it: as in Hex, Esc with any modifiers is consumed while a dictation records ([Q33](questions.md)).
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys are only added, a new field gets `#[serde(default)]`, and an older build must keep working on what this build stores. *Tests*: Rust tests run with a time limit, and no test holds a lock while it calls code that takes it. *Shipping*: `README.md` and the wiki pages change in the same commit.
- [`GLOSSARY.md`](../../../GLOSSARY.md), *Shortcuts*: "One key runs one action", which is the clash rule. Its line "The Shortcuts module registers them with macOS" becomes wrong, and the job rewrites it.
- [`docs/adr/`](../../adr/): no ADR is about shortcuts. The decision the job changes is on the Dictation wiki page (the event tap that sees modifier changes only).
- [`src-tauri/src/shortcuts.rs`](../../../src-tauri/src/shortcuts.rs): the Shortcuts module. Today it registers keys through a `Registrar` and answers the plugin, fn and the held set in three functions. The job makes it one function over tap events. `clash`, `refused` and `spoken` stay.
- [`src-tauri/src/fnkey.rs`](../../../src-tauri/src/fnkey.rs): the one event tap. Today it lists modifier changes only and switches itself back on without reading the modifiers (C12). `globe_ok` stays.
- [`src-tauri/src/voice.rs`](../../../src-tauri/src/voice.rs): `valid`, `get` (drops a key that is not valid: `voice_key` falls back to `Alt+Space`, the others to none) and `set` (refuses a second cleanup key with no first one, which is what C20 hit in an older build). Round 1's `mods` is a bitset with no fn and no sides.
- [`src-tauri/src/session.rs`](../../../src-tauri/src/session.rs): the Dictation session. `key` reads the mode, `esc_keys` and `catch_esc` register Esc combinations while recording, `start` opens the mic under the recording lock, and Tap mode's limit runs in the level loop.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): the plugin's handler (line 1739), `on_fn`, `on_mods` and `act` (1619), `voice_set` and `voice_pause` (708), `meeting_set` (749), `menu_key` (1381), `permission_ask` (458).
- [`src-tauri/src/permissions.rs`](../../../src-tauri/src/permissions.rs): the Microphone, Accessibility and System Audio states. Input Monitoring joins them.
- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs): `set` (line 61) refuses a key the `Shortcut` parser can't read.
- [`src-tauri/src/dictation.rs`](../../../src-tauri/src/dictation.rs): the paste posts ⌘V and typed characters at the HID location (lines 258 to 316). The tap will see them, so it must skip Myna's own events.
- [`src/lib/recorder.svelte.ts`](../../../src/lib/recorder.svelte.ts), [`src/lib/shortcut.ts`](../../../src/lib/shortcut.ts): the shared recorder, `fromKey`, `keycaps` and `spoken`. The recorder hears fn through the `voice-fn` event.
- [`src/lib/VoiceShortcut.svelte`](../../../src/lib/VoiceShortcut.svelte), [`src/lib/MeetingNotes.svelte`](../../../src/lib/MeetingNotes.svelte), [`src/routes/onboarding/+page.svelte`](../../../src/routes/onboarding/+page.svelte), [`src/lib/Permissions.svelte`](../../../src/lib/Permissions.svelte): the three users of the recorder, and the Permissions rows each of them shows.
- [`tests/voice.spec.ts`](../../../tests/voice.spec.ts), [`tests/meeting.spec.ts`](../../../tests/meeting.spec.ts): the UI tests of the recorder. No UI test opens onboarding yet. Trial 1 ran one by hand for C61, so AC60 adds one.
- `global-hotkey` 0.8.0 in the cargo registry: `src/hotkey.rs` is the parser an older build uses, and `src/platform_impl/macos/mod.rs` has the table of key codes.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the tier.

## Wiki pages

The issue has no milestone. The feature is voice typing's shortcut, on the Dictation page. Meeting notes' key and the onboarding step change too.

- `docs/wiki/product/stories/04-dictation.md`: under *How it works today*, what can be a shortcut (one modifier, a set, sides, fn), Hold's timing rules, the double-tap lock and its three settings, Esc from the tap, Tap mode, and Input Monitoring. The line round 1 added about two or more modifiers is replaced. Under *Decisions*, the event tap decision is rewritten: one tap hears every shortcut, as Hex does, why not the two systems of round 1 (trial 1), and what that costs (Input Monitoring, no "another app uses it" refusal, password fields).
- `docs/wiki/product/stories/05-meeting-capture.md`: the meeting notes shortcut goes through the same tap, needs Accessibility and Input Monitoring, and stays a keyed shortcut.
- `docs/wiki/product/stories/02-onboarding.md`: the Allow access step asks for Accessibility when meeting notes is chosen, and for Input Monitoring.

`README.md` and `GLOSSARY.md` are not wiki pages, and they change too: the voice typing lines of `README.md`, and the *Shortcut* entry of `GLOSSARY.md`.

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Shortcut | As in [`GLOSSARY.md`](../../../GLOSSARY.md#shortcuts): a key or key combination that runs one action from any app. |
| Hex | The open-source macOS dictation app at github.com/kitlangton/Hex. Its shortcut handling is what this job copies. |
| Modifier | One of fn, ⌃ Control, ⌥ Option, ⌘ Command and ⇧ Shift. Caps Lock is not a modifier here. |
| Side | Left, right or either, for ⌃, ⌥, ⌘ and ⇧ in a modifier-only key. The recorder saves the side pressed ([Q43](questions.md)); either is a key saved before with no side. fn has no side. |
| Modifier-only key | A shortcut that is one or more modifiers and no other key. Stored as `Alt`, `Ctrl+Alt`, `Fn+Ctrl`, `Ctrl+LAlt` and so on. Voice typing only. |
| Keyed shortcut | A shortcut with a key that is not a modifier, such as `Alt+Space` or `F5`. |
| Hyper | The four modifiers ⌃ ⌥ ⌘ ⇧ together. Some keyboards and remapping tools send it from one key. |
| Exact match | The modifiers held are the shortcut's, none missing and none more, and the key is the shortcut's key or, for a modifier-only key, no key. |
| Press | From the moment a shortcut matches exactly until it is let go, discarded or cancelled. |
| Dirty | The state of a shortcut after a press that had more keys or modifiers, a discard caused by another key, modifier or click, or a cancel. It does nothing until every key and modifier is let go. A press that is still recording can be dirty too: it then stops when every key and modifier is let go. |
| Action | What the Shortcuts module answers to an event or a tick: Start, Stop, Discard, Drop, Cancel, Lock, ToggleMeeting, NeedsInput, or telling the Settings page about fn. |
| Start | Begin a dictation, with or without cleanup. |
| Stop | End the dictation and paste what was said. |
| Discard | End the dictation with no paste and no sound, and hide the pill. Used for a press another key, a click or another modifier ended. |
| Drop | End the dictation with no paste and no sound, and show "Didn’t hear anything". Used for a quick tap no second press followed ([Q44](questions.md)). |
| Quick tap | A press let go before the minimum key time. Its dictation waits 0.3 s for a second press, which goes on with it and locks it when let go ([Q47](questions.md)). |
| Cancel | What Esc does: end the dictation with no paste, as Myna's Esc does today. |
| Consumed | The tap stops the event, so the app in front never gets it. |
| Minimum key time | The setting "Count as a tap under", 0.2 s at first, 0.1 s to 0.5 s ([Q48](questions.md)). A press let go sooner is a quick tap. A modifier-only press is discarded by another key, a click or another modifier for the larger of it and 0.3 s. |
| Double-tap lock | The hands-free gesture: a quick tap and a second press less than 0.3 s after it keep the first tap's dictation recording until the shortcut is pressed again ([Q44](questions.md)). It locks when the second press is let go ([Q47](questions.md)). |
| Locked dictation | A dictation the double-tap lock keeps recording with nothing held. It has no time limit. |
| Double-tap only | A setting for keyed shortcuts in Hold mode: one press does nothing, and two taps start a locked dictation. |
| Tap (event tap) | The macOS event tap in `fnkey.rs` that shows Myna key presses, modifier changes and clicks, and can stop an event. Not Tap mode. |
| Recorder | The control in Settings and onboarding that listens for the next key press and saves it as a shortcut. |
| Pause | While a recorder listens, no shortcut fires (`voice_pause`). |
| Catch-up event | The event Myna makes after the tap was off: the modifiers held now, read from macOS. |
| Hold mode, Tap mode | Voice typing's two modes before [Q45](questions.md). Tap mode is gone: every key works as Hold, with the double-tap lock. |
| Dictate, Dictate with cleanup | Voice typing's two actions. Each has a key and an optional second key. |
| Input Monitoring | The macOS permission that lets an app see key presses in other apps. Accessibility alone shows modifier changes. |
| Secure Input | What macOS turns on in a password field. It hides key presses from every tap. |
| Older build | A Myna from before this job. It reads a key only when it is `Fn` or the `Shortcut` parser reads it. |
