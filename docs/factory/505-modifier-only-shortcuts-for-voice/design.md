# Design

Round 2 reworks round 1. It does not patch it. One event tap hears every shortcut, and a Rust port of Hex's `HotKeyProcessor` decides what each event does ([Q22](questions.md)). Round 1's second system goes: the global-shortcut registrations, the held-set dispatch, and the Esc registrations.

Hex's source is the reference, cloned at `/tmp/hex-505/src` (github.com/kitlangton/Hex). Read these before any code:

- `docs/hotkey-semantics.md`
- `HexCore/Sources/HexCore/Logic/HotKeyProcessor.swift` and `HexCore/Tests/HexCoreTests/HotKeyProcessorTests.swift`
- `HexCore/Sources/HexCore/Logic/RecordingDecision.swift`
- `HexCore/Sources/HexCore/Models/HotKey.swift`
- `Hex/Clients/KeyEventMonitorClient.swift`
- `Hex/Features/Transcription/TranscriptionFeature.swift`, `startHotKeyMonitoringEffect`: which events Hex stops
- `Hex/Features/Settings/SettingsFeature.swift`, `handleCapture`: how Hex records a hotkey

When this file and Hex disagree, this file wins, because it records what the owner decided for Myna. When this file is silent, do what Hex does.

## Outputs

| File | Change |
|---|---|
| `src-tauri/src/hotkey.rs` (new) | The port: modifiers with sides, the exact match, the processor, the keep-or-discard rule. Pure, with the clock passed in. Hex's tests, ported |
| `src-tauri/src/voice.rs` | One parser for a key's text. `valid`, the three new settings, the cleanup order of [Q21](questions.md). Round 1's `mods` bitset goes |
| `src-tauri/src/shortcuts.rs` | Reworked: one processor for each voice typing key, the meeting key, the rules for several keys, the modes, pause. `event` in place of `dispatch`, `dispatch_fn` and `dispatch_mods`. `swap`, `BUSY`, `register` and `unregister` go |
| `src-tauri/src/fnkey.rs` | The one tap: key presses, modifier changes and clicks. The event adapter, the callback as a function, catching up after a re-enable, the once-a-second check, wake |
| `src-tauri/src/session.rs` | `start`, `stop`, `discard`, `cancel`, `toggle`, `lock` as the module's actions. `key`, `esc_keys` and `catch_esc` go |
| `src-tauri/src/lib.rs` | The plugin's handler and `on_mods` go. `act` runs the new actions. `menu_key`. `permission_ask` takes `input` |
| `src-tauri/src/permissions.rs` | Input Monitoring: state and request |
| `src-tauri/src/meeting.rs` | `set` uses the one parser and refuses a modifier-only key |
| `src-tauri/Cargo.toml` | `tauri-plugin-global-shortcut` stays for its `Shortcut` parser only |
| `src/lib/recorder.svelte.ts`, `src/lib/shortcut.ts` | Every modifier held, fn from the backend, sides in keycaps and spoken names, the error cleared on a pick |
| `src/lib/VoiceShortcut.svelte`, `src/lib/ShortcutButton.svelte` | The side choices, the three Hold settings |
| `src/lib/Permissions.svelte`, `src/lib/MeetingNotes.svelte`, `src/routes/onboarding/+page.svelte` | The Input Monitoring row, Accessibility for meeting notes |
| `tests/voice.spec.ts`, `tests/meeting.spec.ts`, an onboarding UI test | AC50 to AC62, AC81 |
| `README.md`, `GLOSSARY.md`, the wiki pages of [context.md](context.md#wiki-pages) | AC87 |

No migration, and no line of `storage.rs`.

## Rules for the builder

### Port Hex, then build Myna's parts around the port

- `hotkey.rs` is a port of `HotKeyProcessor`, `Modifiers` and `RecordingDecisionEngine`, with the same states (`idle`, `pressAndHold`, `doubleTapLock`), the same four outputs, the same `isDirty` and `lastTapAt`, and the same constants: 0.3 s for the double-tap window, 0.3 s for the modifier-only minimum, 1.0 s for the cancel window, 0.2 s for the default minimum key time.
- The clock is an argument (`now: Instant` or a duration since a start). No test sleeps.
- Port every test of `HotKeyProcessorTests.swift` as a table of steps, with Hex's name in snake case. The spec's rows name them. Keep Myna's parts out of `hotkey.rs`: several keys, Tap mode, the meeting key, pause and Esc while nothing is held live in `shortcuts.rs`.

### Where Hex's code and Hex's rule differ

Build the rule in these four places. Each has a criterion.

1. **A keyed press under the minimum key time.** Hex's `RecordingDecisionEngine` lets it through (`printableKeyShortPressStillProceeds`). Hex's `hotkey-semantics.md` and [Q22](questions.md) discard it. Discard it (AC17).
2. **An event's key.** Hex gives an event a key only on key-down, so the release of any other key reads as the release of the hotkey, and typing during a keyed hold stops it. Hex's rule and its test `pressAndHold_releasingModifierBeforeKeyStillStops` say the key stays in the event while it is down. For a keyed shortcut, an event that is not a key press carries the shortcut's own key when that key is still down. Ask macOS for that (`CGEventSource::key_state` with the HID state). Do not keep a flag: a flag sticks when a key release is lost (AC18, AC21).
3. **Double-tap only.** Hex's code starts the locked dictation at the first full release after one press, and stops it at any later full release. Its comments, its setting's name and [Q28](questions.md) say two taps. Build two taps: the first press only records its time, a second press less than 0.3 s after it answers Start and Lock, and the next press answers Stop (AC35, AC36).
4. **Lost events.** Hex switches a disabled tap back on and reads nothing. Myna also reads the modifiers held now and gives them to the module as an event with no key (AC74, AC75).

### The stored form

- A keyed shortcut is the text of today, read by the `Shortcut` parser of today, so the set of accepted keys does not move. It may start with `Fn+`: strip that token, parse the rest, and set fn as a modifier. Refuse a keyed shortcut whose key has no macOS key code, with "<key> can't be a shortcut."
- A modifier-only key is one or more tokens joined by `+`: `Fn`, and for each of Control, Option, Command and Shift one of `Ctrl`, `LCtrl`, `RCtrl`, `Alt`, `LAlt`, `RAlt`, `Super`, `LSuper`, `RSuper`, `Shift`, `LShift`, `RShift`. Each kind appears at most once. `Fn` alone is today's `Fn`.
- The recorder writes the tokens in this order: `Fn`, Control, Option, Command, Shift. The backend reads any order.
- Write one function that reads a key's text into one type (fn, the modifiers with their sides, an optional key code). `valid`, `clash`, `menu_key`, `meeting::set` and the Shortcuts module all use it. Trial 1's C30 was this rule written three times.
- An older build can't read a new form, because its parser needs a key as the last token and knows none of these names as a key (AC65). Keep a function `old(key)`: the text is `Fn` or parses as a `Shortcut`. Use it for the cleanup order below and in the tests.
- **The cleanup order ([Q21](questions.md)).** In `voice::set`, when `clean` is not `old` and `clean2` is, store them swapped. `voice::get` returns what is stored. The Settings page reads `voice_get` again after a save, so it shows the stored order.
- **Clash.** Two keys clash when one press can match both: the same key code or none, the same fn, the same modifier kinds, and for each kind the same side or one of them either.
- **The three settings.** `voice_min_key_ms` (text, 0 to 2000, default 200), `voice_double_tap_lock` (switch, default on), `voice_double_tap_only` (switch, default off). `Voice` gains three fields with `#[serde(default)]` functions that give those defaults. `set` stores double-tap only as off when the lock is off, as Hex's `normalizeDoubleTapSettings` does.

### The Shortcuts module

The module is pure: `event(event, now, env) -> (actions, consumed)`. `env` says whether a dictation is recording and whether Input Monitoring is allowed. It holds one processor for each voice typing key that is set, and the meeting key. It calls no registrar, no database and no session while it holds its lock.

Actions: `Start { clean }`, `Stop`, `Discard`, `Cancel`, `Lock`, `Toggle { clean }`, `ToggleMeeting`, `TellSettings { down }`, `NeedsInput`. None carries a key code.

One event runs in this order:

1. **Paused.** Answer `TellSettings` for an fn change and nothing else. Consume nothing.
2. **Esc.** A key press of Esc while a dictation is recording answers `Cancel` and is consumed. Every processor goes to idle and dirty. An Esc press while a press is in progress but nothing records resets the same way and is not consumed. Any other Esc press goes on as a normal key.
3. **The meeting key.** A key press with the meeting key's code and exactly its modifiers answers `ToggleMeeting` when it is not an auto-repeat, and is consumed either way. This is Hex's paste-last-transcript hotkey (`AppFeature.swift`). The event still goes to step 4.
4. **Voice typing keys.**
   - When one key's press is in progress or locked, only that key's processor sees the event.
   - When that processor ends by a discard, the same event then goes to the other keys' processors, clean. This is how ⌃⌥C starts after ⌃⌥ is discarded ([Q20](questions.md)).
   - When it ends by a stop or a cancel, the other keys' processors go dirty.
   - Otherwise every processor sees the event, in the order Dictate, its second key, cleanup, its second key. The first that answers a start wins.
   - Put the actions of one event in this order: `Discard`, `Stop` and `Cancel` before `Start` and `Toggle`.
5. **Consumed.** As Hex's `startHotKeyMonitoringEffect`: a keyed shortcut's start, its auto-repeats while it is matched, a press that double-tap only swallows, and a cancel. Never a modifier change, a click, a stop or a discard.
6. **The Input Monitoring hint.** See *Permissions*.

**Hold mode.** A processor's start is `Start`. Its stop is `Stop` when the time since that start is at least the minimum (the minimum key time for a keyed shortcut, the larger of it and 0.3 s for a modifier-only key), and `Discard` otherwise. Entering the lock is `Lock`.

**Tap mode.** Run the same processor with the lock and double-tap only off. A press that ends by a release is `Toggle`. A start, a discard, and a press that another key or modifier ended are nothing. The minimum times don't apply ([Q29](questions.md), the recommended option).

**Pause and changes.** When the recorder opens, voice typing goes off, or the keys, the mode or the three settings change, a press in progress or a locked dictation ends at once: answer `Stop` (or `Discard` under the minimum) and reset the processors. When the pause ends, every processor is dirty, so keys still held do nothing. A save that changes none of those (sounds, paste) resets nothing.

### The tap

- One tap, on its own thread as today: HID location, head insert, the default option (it may stop events), listing key down, key up, flags changed, and left, right and other mouse down. Until Accessibility is allowed macOS refuses the tap, and Myna tries again every second, as today.
- Start it when voice typing is on, when meeting notes is on with a key, or while the recorder listens.
- **The callback decides at once.** It turns the tap event into the module's event, calls `event`, and returns the event or drops it. It sends the actions on the channel, and the consumer thread runs them, as `on_fn` does today. The callback takes the Shortcuts lock only. It never takes a lock the Dictation session holds while it opens the mic or reads the database. The session shares "a dictation is recording" as an atomic flag.
- Make the callback body a function that takes the event's fields and a fake for "switch the tap on" and "the modifiers held now", so AC73 and AC74 are tests.
- **The adapter**, as Hex's `KeyEvent(cgEvent:)` and `Modifiers.from(carbonFlags:)`:
  - Sides come from the device bits of the flags: left Control `0x1`, left Shift `0x2`, right Shift `0x4`, left Command `0x8`, right Command `0x10`, left Option `0x20`, right Option `0x40`, right Control `0x2000`. With the general flag set and neither side bit, the side is either.
  - fn is held only after a flags-changed event whose key code is fn's (63) said so. Arrow and function keys set the fn flag by themselves.
  - Caps Lock is never a modifier.
  - Key codes: map `Code` to the macOS key code with the table of `global-hotkey` 0.8.0 (`platform_impl/macos/mod.rs`, `key_to_scancode`), so each key that worked before still works.
  - An event whose source process is Myna's own gives no module event and is returned unchanged. The paste (`dictation.rs`) posts ⌘V and typed characters at the HID location, and without this rule each paste makes the shortcuts dirty.
  - The first key-down or key-up that is not Myna's own sets "a key press has reached the tap" (AC79).
- **Catching up.** On "tap disabled by timeout" and "tap disabled by user input": switch the tap on, read the modifiers held now (`CGEventSource::flags_state`, HID state), and give the module an event with no key and those modifiers. Do the same in a check that runs once a second when it finds the tap off, and after the tap is made again on wake and on session-active (Hex's `registerSystemEventObservers`).
- Log nothing about an event. Round 1's `eprintln` lines about keys go.

### The Dictation session

- `start(hold, clean)` as today. `stop`, `cancel` and `toggle` as today, without the Esc registration. The mode no longer decides inside the session: `Session::key` goes, and the module answers the action for the mode.
- `discard`: as `cancel`, with no sound.
- `lock`: the recording dictation becomes hands-free. Show the pill's Tap form and apply the Tap limit from the start time ([Q30](questions.md), the recommended option). Its trace mode stays `hold`.
- `Start` while a dictation is recording does nothing, as today.
- `NeedsInput` shows `Pill::Error` with the title "Needs Input Monitoring" and the hint `pill::ALLOW`.
- The session's existing rule stays: audio shorter than a quarter second pastes nothing.

### Permissions

- `permissions::input()`: `IOHIDCheckAccess(kIOHIDRequestTypeListenEvent)` says granted, or a key press has reached the tap in this run. Hex's `currentInputMonitoringTrust` does this, because the check gives stale denials. `State` gains `input: bool`.
- `permission_ask("input")`: `IOHIDRequestAccess(kIOHIDRequestTypeListenEvent)`, then the pane `Privacy_ListenEvent`.
- The row "Input Monitoring" shows beside Accessibility's row for voice typing, on the Meeting notes page with Accessibility while meeting notes is on with a key, and in onboarding's Allow access step when voice typing or meeting notes is chosen. Description: "So Myna can hear a shortcut that has a key in it."
- **The hint.** The tap can't see a key press that macOS withholds. It can see the modifiers. With Input Monitoring not allowed: when the held modifiers become exactly those of a keyed voice typing shortcut and are then let go with no key event in between, answer `NeedsInput`, once in a run of the app. A keyed shortcut with no modifiers gets no hint. The row covers it.
- The module never reads the permission to decide what a modifier-only key does (AC78).
- Do not ask for Accessibility at launch. The rows and onboarding ask, as today.

### The recorder and Settings

- The recorder keeps every modifier pressed since it opened (Hex's `handleCapture`), in place of round 1's largest set. The `voice-fn` event now carries `true` for fn down and `false` for fn up, and the recorder counts fn as held between them.
- It saves a modifier-only key when no modifier and no fn is down any more and no key was pressed. It saves a keyed shortcut at the key press, through `fromKey` as today, with `Fn+` in front when fn is down. `fromKey`'s refusal of a typing key stays, and fn does not lift it.
- With `mods: false` (meeting notes): two or more modifiers, or fn with a modifier, end with the error of AC57. One of ⌃ ⌥ ⌘ ⇧ alone does nothing ([Q18](questions.md)). fn alone ends with today's text.
- `#pick` clears `error` before it saves, so every user of the recorder gets it (C61).
- **Sides.** Under a row whose key is modifier-only, one segmented choice for each of its ⌃ ⌥ ⌘ ⇧: Either, Left, Right, as Hex's `ModifierSideControls`. A choice rewrites the token and saves through the row's own save. A newly recorded key has every side either. Keycaps show the symbol alone. `spoken` says "Left Option" and "Right Option", in `shortcut.ts` and in `shortcuts.rs`.
- **The three Hold settings** sit under Activation, only while the mode is Hold: "Double-tap to lock" ("Tap twice to keep recording, tap again to stop."), "Double-tap only" ("For shortcuts with a key: hold does nothing, two taps start." and disabled while the lock is off), and "Ignore presses shorter than" from 0.0 to 2.0 s in steps of 0.1 s. Use the controls the page has.
- The Hold description keeps today's text. Tap's keeps today's.

### One source

A voice typing key lives in the `setting` table, in the Shortcuts module and on the Settings page.

- A change takes effect at one point: `Shortcuts::sync_voice`, which `voice_set` reaches after `voice::set` wrote the table. Nothing can fail after the write any more, because nothing is registered. Remove the write-back of the old settings.
- The page shows a key after `voice_set` returns, from `voice_get`.
- The state of each press has one writer, the tap's thread, under the Shortcuts lock. `sync_voice`, `sync_meeting` and `pause` take the same lock, only to swap the keys and reset.

## Order of steps

1. `hotkey.rs`: the port and Hex's tests. Red, then green.
2. `voice.rs`: the parser, `valid`, the three settings, the cleanup order (AC63 to AC68).
3. `shortcuts.rs`: `event`, the rules for several keys, the modes, pause, `clash` (AC1 to AC49, AC70, AC71, AC78, AC80).
4. `fnkey.rs`: the mask, the adapter, the callback function, catching up, the check, wake (AC73 to AC76).
5. `session.rs` and `lib.rs`: the actions, no plugin handler, no Esc registration, `menu_key` (AC26, AC28, AC37, AC38, AC40, AC77).
6. `permissions.rs`, the rows, onboarding (AC79, AC81).
7. The recorder, the side choices, the three settings, with the UI tests (AC50 to AC62).
8. `README.md`, `GLOSSARY.md`, the wiki pages.
9. The gate: `pnpm gate`. Run Rust tests with a time limit. No test holds the Shortcuts lock or the database lock while it calls code that takes it.

## Checks by reading

- AC28: `grep -n "esc_keys\|catch_esc" src-tauri/src` finds nothing.
- AC61: `src/routes/onboarding/+page.svelte` builds its `Recorder` as `VoiceShortcut.svelte` does and passes key-up.
- AC69: `git diff main -- src-tauri/src/storage.rs` is empty.
- AC72: `grep -n "eprintln\|println\|emit" src-tauri/src/fnkey.rs src-tauri/src/shortcuts.rs src-tauri/src/hotkey.rs` shows no line that prints or sends a key code or an event.
- AC75: the once-a-second check and the two observers in `fnkey.rs`.
- AC76: `grep -rn "CGEventTap::new" src-tauri/src` finds one call, and `grep -rn "global_shortcut()" src-tauri/src` finds none.

## Screenshots

- AC82: `settings-voice-modifier-key-light.png` and `settings-voice-modifier-key-dark.png`, with `voice_get` faked to return `key: "Ctrl+Alt"`, `mode: "hold"`, and `permissions_state` faked with `input: false`.
- AC83: `pill-needs-input-light.png` and `pill-needs-input-dark.png`.

## By hand

AC84, AC85 and AC86 need a real keyboard, Accessibility and Input Monitoring. The builder doesn't run them. Evidence writes their checklists in `verify.md`, and the owner signs them off. AC86 also answers [Q23](questions.md)'s open fact: whether this macOS withholds key presses without Input Monitoring. The builder writes the owner's answer into the Dictation wiki page when it is known.
