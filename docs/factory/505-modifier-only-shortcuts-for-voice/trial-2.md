## Tier

High.

- Stored data: `src-tauri/src/voice.rs` and `meeting.rs` change what the shortcut settings accept, and new settings are added (minimum key time, double-tap options).
- Concurrency: `src-tauri/src/fnkey.rs` (the single event tap, its thread and channel), the new `hotkey.rs` state machine, `shortcuts.rs` under its `Mutex`, and `session.rs` (Esc and the dictation lifecycle).
- Permissions & signing: `src-tauri/src/permissions.rs` changes (Input Monitoring, Q23).

Panel: correctness, compatibility, architecture, security, evidence, ui, ux (`.svelte` files change), standards (R1 to R10).

This round reviews the whole diff from the merge base `52a6a7a` to `0a8ba64`, not only the fixes: round 2 rebuilt round 1 to a rewritten spec (Q22). Trial 1's blocking charges C1, C11 and C12 are rechecked in it.

## Testimony

### Author witness

The oath in `build.md`, *Round 2*, *Oath*.

### Fresh witness

1. **Architecture.** The global-shortcut plugin is no longer registered (the crate stays only for `Shortcut` parsing in `voice::parse`). `fnkey::run` makes one HID-level, HeadInsert, Default tap for KeyDown, KeyUp, FlagsChanged and mouse-down. Its callback runs `fnkey::adapt` → `shortcuts::Input` → `Shortcuts::event` (`Mutex<State>`: slots, active, held, armed, paused), with one `hotkey::Processor` per voice key, ported from Hex. The callback returns `(Vec<Do>, consumed)`, and the `Do`s go over an mpsc channel to a consumer thread running `lib.rs act` → `Session::run`, `toggle_meeting` or `voice-fn`. `fnkey::check` runs every second (the `INPUT_OK` check, re-enabling a disabled tap, `catch_up`). `observe_wake` rebuilds the tap on wake or session-active. New settings: `voice_min_key_ms`, `voice_double_tap_lock`, `voice_double_tap_only`.
2. **Why this approach.** Q22. One ordered stream is needed for Hex's dirty, cancel-window and handover rules (e.g. a ⌃⌥ press handing over to ⌃⌥C). Registration failures are gone. Other options considered: don't know.
3. **Assumptions.** Accessibility now gates every shortcut: a meeting-notes or ⌥Space user without it, whose shortcut worked before through Carbon, gets nothing and no message. Without Input Monitoring keyed shortcuts go dead, and the only signal is `Do::NeedsInput`, once per run and only after a modifier release with no key seen. A saved key whose `Code` isn't in `voice::key_code` (F21–F24, Intl*, media keys, Pause) parses to None: `voice::get` falls back to ⌥Space and `sync_meeting` drops the meeting key, both silently. The own-pid check identifies Myna's paste events. Device side bits are reliable. Secure Input: don't know.
4. **Races & failure.** `act` runs on the tap's consumer thread and on command threads (`voice_set`, `voice_pause` and `meeting_set` call it directly), so a Stop from `sync_voice` and a Start from the tap can reach `Session::run` in either order. `fnkey::check` loads `PORT` while `run` may null it and drop the tap: a small use-after-release window. The callback takes the `Shortcuts` mutex on every key system-wide. A missed release is caught up from `CGEventSourceFlagsState` and `KeyState`. An older build reads the new forms as invalid and falls back. Cleanup keys are stored readable-first, and the new keys are additive.
5. **Proof.** `cargo test hotkey::` (25 processor tests), `shortcuts::` (29), `fnkey::` (6), `session::`, `voice::`, `meeting::`, `permissions::`, `pnpm check`, and `pnpm test:ui` (voice, meeting, onboarding, pill). Manual: hold ⌃⌥ over 0.3 s, a quick tap discarded, a double tap locks, Esc cancels. Ran none.
6. **Blast radius.** Every global key goes through the tap: the 4 voice slots, the meeting key, Esc while recording (consumed), and the recorder (`voice-fn` payload is now a bool). Removed: `Session::key`, `Session::cancel`, `World::catch_esc`. New: `Session::run(Do)`. Changed: `act`, `sync_shortcut`, `menu_key` (now `voice::plain`), `asks("input")`, `permissions::State.input`. The tap drops the shortcut's key press and its repeats, while its KeyUp passes through. A new Input Monitoring row, new Hold settings, and meeting notes now refuse fn and modifier-only keys.
7. **Not tested.** The real tap (creation with only Accessibility, KeyDown without Input Monitoring, `IOHIDCheckAccess` staleness, the wake rebuild, `CGEventTapIsEnabled` from the watchdog, the own-pid filter against the real paste). `run`, `check` and `observe_wake` have no tests. The upgrade path without Accessibility or Input Monitoring. Cross-thread `act` ordering. The `PORT` window. An unmapped `Code` falling back.

## Leads

1. Architecture: agree.
2. Why this approach: agree.
3. Assumptions:
   - L1: users without Accessibility lose shortcuts that worked before through Carbon (the meeting key, ⌥Space) and see no message. Fresh only.
   - L2: without Input Monitoring keyed shortcuts go dead, and `NeedsInput` shows once per run and only after a modifier release with no key seen. The author calls it "the pill hint". Is it enough?
   - L3: a saved key whose `Code` is missing from `voice::key_code` silently falls back to ⌥Space, or drops the meeting key. Fresh only.
   - L4: the own-pid filter for Myna's paste events, never tested against the real paste.
4. Races & failure:
   - L5: `act` runs on command threads as well as the consumer thread. The author says "the consumer thread runs `act` in event order", and the fresh witness says a Stop from `sync_voice` and a Start from the tap can reach `Session::run` in either order. Disagreement.
   - L6: `fnkey::check` may use the tap's mach port after `run` released it.
   - L7: the tap callback takes the `Shortcuts` mutex on every key press system-wide, so a slow holder delays all typing.
5. Proof: agree. The author ran the tests (642 Rust, 456 UI) and the fresh witness ran none.
6. Blast radius: agree.
7. Not tested (both): L8: `run`, `check` and `observe_wake` have no tests, Secure Input is unchecked, and the author says most tests were written beside the code, not red first.
