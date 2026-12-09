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
| `src-tauri/src/shortcuts.rs` | Reworked: one processor for each voice typing key, the meeting key, the rules for several keys, pause, the tick. `event` in place of `dispatch`, `dispatch_fn` and `dispatch_mods`. `swap`, `BUSY`, `register` and `unregister` go |
| `src-tauri/src/fnkey.rs` | The one tap: key presses, modifier changes and clicks. The event adapter, the callback as a function, catching up after a re-enable, the once-a-second check, wake |
| `src-tauri/src/session.rs` | `start`, `stop`, `discard`, `cancel`, `toggle` as the module's actions, and the "a dictation is recording" flag. `key`, `esc_keys` and `catch_esc` go |
| `src-tauri/src/lib.rs` | The plugin's handler and `on_mods` go. `act` runs the new actions. `menu_key`. `permission_ask` takes `input` |
| `src-tauri/src/permissions.rs` | Input Monitoring: state and request |
| `src-tauri/src/meeting.rs` | `set` uses the one parser and refuses a modifier-only key and a key with fn |
| `src-tauri/Cargo.toml` | `tauri-plugin-global-shortcut` stays for its `Shortcut` parser only |
| `src/lib/recorder.svelte.ts`, `src/lib/shortcut.ts` | Every modifier held, fn from the backend, sides in keycaps and spoken names, the error cleared on a pick |
| `src/lib/VoiceShortcut.svelte`, `src/lib/ShortcutButton.svelte` | The three settings; no Activation and no side choices (Q43, Q45) |
| `src/lib/Permissions.svelte`, `src/lib/MeetingNotes.svelte`, `src/routes/onboarding/+page.svelte` | The Input Monitoring row, Accessibility for meeting notes |
| `tests/voice.spec.ts`, `tests/meeting.spec.ts`, an onboarding UI test | AC50 to AC62, AC81 |
| `README.md`, `GLOSSARY.md`, the wiki pages of [context.md](context.md#wiki-pages) | AC87 |

No migration, and no line of `storage.rs`.

## Rules for the builder

### Port Hex, then build Myna's parts around the port

- `hotkey.rs` is a port of `HotKeyProcessor`, `Modifiers` and `RecordingDecisionEngine`, with Hex's states (`Idle`, `Hold` for `pressAndHold`, `Locked` for `doubleTapLock`) and Myna's two for the double tap (`Tapped`, `Second`, item 5 below), Hex's outputs plus `Drop` and `Lock`, the same `isDirty` and `lastTapAt`, and the same constants: 0.3 s for the double-tap window, 0.3 s for the modifier-only minimum, 1.0 s for the cancel window, 0.2 s for the default minimum key time.
- The clock is an argument (`now: Instant` or a duration since a start). No test sleeps.
- Port every test of `HotKeyProcessorTests.swift` as a table of steps, with Hex's name in snake case. The spec's rows name them. Keep Myna's parts out of `hotkey.rs`: several keys, the meeting key, pause, and Esc while nothing is held live in `shortcuts.rs`. The processor's `tick(now)` is in `hotkey.rs`, because only the processor knows when its quick tap expires; `shortcuts.rs` calls it.

### Where Hex's code and Hex's rule differ

Myna differs from Hex's code in these five places. Each has a criterion. Everywhere else, port the code as it is.

1. **A keyed press under the minimum key time.** Hex's `RecordingDecisionEngine` lets it through (`printableKeyShortPressStillProceeds`). Hex's `hotkey-semantics.md` and [Q22](questions.md) discard it. Myna treats it as a quick tap (item 5, AC17).
2. **Double-tap only.** Hex's code starts the locked dictation at the first full release after one press, and stops it at any later full release. Its comments and its setting's name say two taps. Build two taps: the first press only records its time, a second press less than 0.3 s after it answers Start and Lock, the release of that second press answers nothing, and the next press answers Stop (AC35, AC36). The owner chose this in [Q31](questions.md).
3. **Lost events.** Hex switches a disabled tap back on and reads nothing. Myna also reads the modifiers held now and gives them to the module as a catch-up event (AC74, AC75). Trial 1 proved the need (C12).
4. **The press that stops a locked dictation.** Hex passes this key press on to the app in front, so ⌘A would select everything there just before the paste. Myna consumes it (AC32).
5. **A short press and the lock ([Q44](questions.md)).** Hex discards a modifier-only press let go under 0.3 s, and a second press starts a second dictation, so a double tap plays two start sounds. Myna: a release under the minimum key time (for every key, no 0.3 s floor) moves the processor to `Tapped(at)`, still recording. A matching press less than `DOUBLE_TAP` after `at` answers nothing and moves to `Second`: the same dictation goes on, with no second `Start`. The release of that press answers `Lock` and moves to `Locked`, Hex's place for the lock ([Q47](questions.md)), however long the press was held. Any event, or a tick, at or after `at + DOUBLE_TAP` in `Tapped` answers `Drop` first and then handles the event from idle. In `Tapped`, another key, another modifier or a click answers `Discard`; a click there resets clean, since nothing is held. In `Second`, the same answer `Discard`, dirty, so ⌥ then ⌥D hands D to the cleanup key as Q20 does in a first press. With the lock off, the short release answers `Drop` at once. The 0.3 s floor stays for another key, a click or another modifier on a modifier-only key (`least`). The processor's outputs are `Start`, `Stop`, `Discard`, `Drop`, `Cancel` and `Lock`. Hex's `Up` and the Tap-mode mapping go (AC2, AC3, AC17, AC29 to AC31, AC34).

An event's key is Hex's: an event has a key only when it is a key press (`KeyEvent(cgEvent:)`). A key release and a modifier change have none. Hex's processor needs nothing more, because a press that saw another key is dirty and stops at the full release (AC21, AC39). `pressAndHold_releasingModifierBeforeKeyStillStops` stays a test of the processor (AC18). The one event that asks macOS about a key is the catch-up event, which Hex doesn't have (*The tap*).

### The stored form

- A keyed shortcut is the text of today, read by the `Shortcut` parser of today, so the set of accepted keys does not move. It may start with `Fn+`: strip that token, parse the rest, and set fn as a modifier. Refuse a keyed shortcut whose key has no macOS key code, with "<key> can't be a shortcut."
- A modifier-only key is one or more tokens joined by `+`: `Fn`, and for each of Control, Option, Command and Shift one of `Ctrl`, `LCtrl`, `RCtrl`, `Alt`, `LAlt`, `RAlt`, `Super`, `LSuper`, `RSuper`, `Shift`, `LShift`, `RShift`. Each kind appears at most once. `Fn` alone is today's `Fn`.
- The recorder writes the tokens in this order: `Fn`, Control, Option, Command, Shift. The backend reads any order.
- Write one function that reads a key's text into one type (fn, the modifiers with their sides, an optional key code). `valid`, `clash`, `menu_key`, `meeting::set` and the Shortcuts module all use it. Trial 1's C30 was this rule written three times.
- An older build can't read a new form, because its parser needs a key as the last token and knows none of these names as a key (AC65). Keep a function `old(key)`: the text is `Fn` or parses as a `Shortcut`. Use it for the cleanup order below and in the tests.
- **The cleanup order ([Q21](questions.md)).** In `voice::set`, when `clean` is not `old` and `clean2` is, store them swapped. `voice::get` returns what is stored. The Settings page reads `voice_get` again after a save, so it shows the stored order.
- **Clash.** Two keys clash when one press can match both: the same key code or none, the same fn, the same modifier kinds, and for each kind the same side or one of them either.
- **The three settings.** `voice_min_key_ms` (text, 100 to 500, default 200; a stored value outside reads as the nearest bound, and the row is not rewritten, [Q48](questions.md)), `voice_double_tap_lock` (switch, default on), `voice_double_tap_only` (switch, default off). `Voice` gains three fields with `#[serde(default)]` functions that give those defaults. `set` stores double-tap only as off when the lock is off, as Hex's `normalizeDoubleTapSettings` does.

### The Shortcuts module

The module is pure: `event(event, now, env) -> consumed`, and it sends its actions through the `send` it was built with. `env` reads whether the session records and says whether Input Monitoring is allowed. A dictation counts as recording when the session records or a Start the module sent hasn't run yet (`recording(live, starting)`). The module keeps that count, and reads it before the session's flag, under its lock (trial 3 C200, C221). It holds one processor for each voice typing key that is set, and the meeting key. It calls no registrar, no database and no session while it holds its lock.

Actions: `Start { clean }`, `Stop`, `Discard`, `Drop`, `Cancel`, `Lock`, `ToggleMeeting`, `TellSettings { down }`, `NeedsInput`. None carries a key code.

`tick(now)` checks the time with no event: a processor in `Tapped` whose window has passed answers `Drop`. `Shortcuts::wait(now)` gives how long the reading loop may wait for an answer: until a `Tapped` processor's window ends, 50 ms while a press is held (letting go quickly answers nothing that would wake the loop), and none otherwise (idle, locked, paused, or a second press, whose release always sends `Lock` and so wakes the loop). The reading loop (`Shortcuts::step`) blocks on the channel when `wait` gives none, and otherwise waits at most that long. Every turn then ticks, whether an answer came or not (trial 5 C424, trial 6 C500).

One event runs in this order:

1. **Paused.** Answer `TellSettings` for an fn change and nothing else. Consume nothing.
2. **Esc.** A key press of Esc, with any modifiers, answers `Cancel` and is consumed in two cases, and every processor goes to idle and dirty:
   - A processor is not idle: a press that answered `Start` is in progress, waits for a second tap, or a dictation is locked. This is Hex's rule (`state != .idle`). Do not wait for `env` to say a dictation is recording: the session's start runs on the consumer thread and may not have landed, and an Esc that only reset the processors would leave that dictation recording with nothing held. The consumer thread runs `Start` and then `Cancel`, in that order.
   - `env` says a dictation is recording. Myna's own, for a dictation the menu bar started, where every processor is idle while it records.

   Any other Esc press goes on as a normal key (AC23 to AC27).
3. **The meeting key.** A key press with the meeting key's code and exactly its modifiers answers `ToggleMeeting` when it is not an auto-repeat, and is consumed either way. This is Hex's paste-last-transcript hotkey (`AppFeature.swift`). The event still goes to step 4.
4. **Voice typing keys.**
   - When one key's press is in progress, waits for a second tap, or is locked, only that key's processor sees the event.
   - When that processor ends by a discard, the same event then goes to the other keys' processors, clean. This is how ⌃⌥C starts after ⌃⌥ is discarded ([Q20](questions.md)).
   - When it ends by a stop or a cancel, the other keys' processors go dirty.
   - Otherwise every processor sees the event, in the order Dictate, its second key, cleanup, its second key. The first that answers a start wins.
   - Put the actions of one event in this order: `Discard`, `Drop`, `Stop` and `Cancel` before `Start`.
5. **Consumed.** As Hex's `startHotKeyMonitoringEffect`: a keyed shortcut's start, a key press of the exact shortcut that its own processor saw and answered nothing for (its auto-repeats, a press while it is dirty, a press that double-tap only swallows), and a cancel. Myna's own: the key press that stops a locked dictation, and the meeting key. Never a modifier change, a click, a key release, a discard, or the other key whose press stops a dictation.
6. **The Input Monitoring hint.** See *Permissions*.

**One mode ([Q45](questions.md)).** Every processor runs as Hold, with the lock and double-tap only as set. `Voice` keeps its `mode` field, read and written back as stored, so an older build finds `voice_mode` as it left it. Nothing outside `voice.rs` reads it. A stored `tap` gets the lock on through the lock's default: its row did not exist before this job.

**Pause and changes.** When the recorder opens, voice typing goes off, or the keys or the three settings change, a press in progress or a locked dictation ends at once: answer `Stop` (`Discard` under the minimum, or while it waits for a second tap) and reset the processors. When the pause ends, every processor is dirty, so keys still held do nothing. A save that changes none of those (sounds, paste) resets nothing.

### The tap

- One tap, on its own thread as today: HID location, head insert, the default option (it may stop events), listing key down, key up, flags changed, and left, right and other mouse down. Until Accessibility is allowed macOS refuses the tap, and Myna tries again every second, as today.
- Start it when voice typing is on, when meeting notes is on with a key, or while the recorder listens.
- **The callback decides at once.** It turns the tap event into the module's event, calls `event`, and returns the event or drops it. The module sends every answer, the tap's and the commands' (`pause`, `sync_voice`), into one channel while it holds its lock, and one thread runs them in that order (`fnkey::stream`, trial 2 C111). That thread's loop is `Shortcuts::step`: it runs one answer and reports it with `ran`, and ticks at the end of every turn, so a test can drive it (trial 4 C300). `fnkey::stream` returns the sender and the receiver, and `lib.rs` starts the loop after it manages the module, so the thread never waits for it (trial 5 C423). No command runs an answer itself. The callback takes the Shortcuts lock only. It never takes a lock the Dictation session holds while it opens the mic or reads the database. The session shares "a dictation is recording" as an atomic flag. The stream's thread tells the module each answer it ran (`ran`), after the session set that flag.
- Make the callback body a function that takes the event's fields and a fake for "switch the tap on" and "the modifiers held now", so AC73 and AC74 are tests.
- **The adapter**, as Hex's `KeyEvent(cgEvent:)` and `Modifiers.from(carbonFlags:)`:
  - Sides come from the device bits of the flags: left Control `0x1`, left Shift `0x2`, right Shift `0x4`, left Command `0x8`, right Command `0x10`, left Option `0x20`, right Option `0x40`, right Control `0x2000`. With the general flag set and neither side bit, the side is either.
  - fn is held only after a flags-changed event whose key code is fn's (63) said so. Arrow and function keys set the fn flag by themselves.
  - Caps Lock is never a modifier.
  - Key codes: map `Code` to the macOS key code with the table of `global-hotkey` 0.8.0 (`platform_impl/macos/mod.rs`, `key_to_scancode`), so each key that worked before still works.
  - An event whose source process is Myna's own gives no module event and is returned unchanged. The paste (`dictation.rs`) posts ⌘V and typed characters at the HID location, and without this rule each paste makes the shortcuts dirty.
  - The first key-down or key-up that is not Myna's own sets "a key press has reached the tap" (AC79).
- **Catching up.** On "tap disabled by timeout" and "tap disabled by user input": switch the tap on, read the modifiers held now (`CGEventSource::flags_state`, HID state), and give the module a catch-up event with those modifiers. It has no key, except that a keyed shortcut whose press is in progress keeps its key when macOS says that key is still down (`CGEventSource::key_state`, HID state). Without that, a tap that came back in the middle of a hold would read as a release. Ask macOS each time and keep no flag: a flag sticks when a key release is lost. A catch-up event is never consumed. Do the same in a check that runs once a second when it finds the tap off, and after the tap is made again on wake and on session-active (Hex's `registerSystemEventObservers`).
- Log nothing about an event. Round 1's `eprintln` lines about keys go.

### The Dictation session

- `start(hold, clean)` as today. `stop`, `cancel` and `toggle` as today, without the Esc registration. `Session::key` goes: the module answers the action, and there is one mode ([Q45](questions.md)).
- `Discard`: as `cancel`, with no sound, and the pill hides. `Drop`: the same, and the pill says "Didn’t hear anything" ([Q44](questions.md)).
- `Toggle` goes from the module. `Session::toggle` stays for the menu bar's Start dictation item, with its 5-minute limit.
- `Lock` changes nothing in the session ([Q30](questions.md)): the dictation keeps recording as the Hold dictation it started as, with the Hold pill, no time limit and the trace mode `hold`. Only the module knows it is locked. Write no `lock` function that does nothing.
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
- With `mods: false` (meeting notes): a key pressed with fn down is saved with `Fn+` in front like any other, `meeting::set` refuses it, and the page shows that refusal as it shows any refused key ([Q36](questions.md)). Two or more modifiers, or fn with a modifier, end with the error of AC57. One of ⌃ ⌥ ⌘ ⇧ alone does nothing ([Q18](questions.md)). fn alone ends with today's text.
- `#pick` clears `error` before it saves, so every user of the recorder gets it (C61).
- **Sides ([Q43](questions.md)).** The recorder reads the side from `KeyboardEvent.code` of each modifier's key press (`AltRight` saves `RAlt`, `ControlLeft` `LCtrl`). A modifier held whose press the page never saw is saved with no side, from the event's flags. The first side pressed of a kind is kept. Settings has no side choices. A keycap shows its symbol, and a sided one a small L or R after it; the button's `title` is the spoken name, so hovering shows "Right Option" ([Q49](questions.md)). `spoken` says "Left Option" and "Right Option", in `shortcut.ts` and in `shortcuts.rs`.
- **The three settings** sit where Activation was, which goes ([Q45](questions.md)): "Double-tap to lock" ("Tap twice to keep recording, tap again to stop. Esc cancels."), "Double-tap only" ("For shortcuts with a key: hold does nothing, two taps start." and disabled while the lock is off), and "Count as a tap under" from 0.1 to 0.5 s in steps of 0.1 s, described "A shorter press is a tap: tap twice to lock.", or "A shorter press adds nothing." with the lock off ([Q48](questions.md)).

### One source

A voice typing key lives in the `setting` table, in the Shortcuts module and on the Settings page.

- A change takes effect at one point: `Shortcuts::sync_voice`, which `voice_set` reaches after `voice::set` wrote the table. Nothing can fail after the write any more, because nothing is registered. Remove the write-back of the old settings.
- The page shows a key after `voice_set` returns, from `voice_get`.
- The state of each press has one writer, the tap's thread, under the Shortcuts lock. `sync_voice`, `sync_meeting` and `pause` take the same lock, only to swap the keys and reset.

Whether a dictation is recording lives in the session's recording slot and in the flag the tap's callback reads.

- The slot is the source. The flag has one writer, the session, and it changes at one point: under the recording lock, in the same place the slot is filled and emptied. Fill the slot and then set the flag. Clear the flag and then empty the slot.
- A start that fails (no microphone, no model) never sets the flag.
- In each state between the two writes the flag says "not recording" while the slot is full, never the reverse. So the callback can miss an Esc for a moment during a dictation the menu bar started, and the user presses it again. It can never consume an Esc with no dictation (*Must never happen*, item 1).

## Order of steps

1. `hotkey.rs`: the port and Hex's tests. Red, then green.
2. `voice.rs`: the parser, `valid`, the three settings, the cleanup order (AC63 to AC68).
3. `shortcuts.rs`: `event`, the rules for several keys, pause, the tick, `clash` (AC1 to AC49, AC70, AC71, AC78, AC80, AC90).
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
