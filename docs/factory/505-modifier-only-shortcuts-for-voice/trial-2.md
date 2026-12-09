---
tier: high
blocking: [C101, C102, C110, C111, C112]
charges:
  C101: guilty
  C102: guilty
  C150: guilty
  C151: guilty
  C130: guilty
  C131: guilty
  C132: acquitted
  C160: escalated
  C161: escalated
  C162: escalated
  C163: guilty
  C110: guilty
  C111: guilty
  C112: unproven
---

## Verdict

High tier. Blocking: C101, C102, C110, C111, C112. C160, C161 and C162 are escalated to the owner (spec changes).

- C101: no test pins that the backslide key press is consumed (AC22).
- C102: no test pins that other voice keys stay dirty when a press ends early.
- C110: a locked dictation stopped from the menu, or whose start failed, leaves Shortcuts locked: the next Esc anywhere is swallowed and the next press does nothing.
- C111: a Stop from a command thread can overtake the tap's queued Start, and a Hold dictation keeps recording with nothing tracking it (same defect as C130).
- C112: `fnkey::check` can use the tap's mach port after `run` released it (unproven, by reading).

Not blocking: C130, C131, C150, C151 and C163 (quality, guilty: fix if cheap; C130 shares C111's fix). C132 acquitted. Trial 1's C1, C11, C12 and C20 are fixed. AC84 to AC86 wait on the owner's keyboard checks.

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

## Charges

Phase one: correctness, architecture, ui and ux filed charges. Compatibility, security and standards filed none. Trial 1 C1, C11, C12 and C20 are confirmed fixed. L1: C162 for Settings, and the missing press message is *Out of scope*. L2: C160. L3: no charge, because `voice::key_code` matches global-hotkey's 105 codes, so no older build stored such a key. L4: no charge, because own-pid events are dropped before matching. L5: C111, C130. L6: C112. L7: no charge, because nothing slow runs under the lock. L8: by-hand rows AC84 to AC86.

Security (round 2) filed no charges. Two leads, not charged, since no boundary crossing is proven:
- Locked screen: Secure Input withholds key presses but not modifier changes, so anyone at a locked Mac can hold a modifier-only Dictate key (now ⌃⌥ and others, not only fn) to record from the mic into the owner's history. The fn tap allowed this before; it is now broader. Check: set Dictate to ⌃⌥, lock the screen, hold ⌃⌥ 2 s while speaking, unlock, check History.
- Fast User Switching: the tap moved from Session to HID location and is rebuilt when a session becomes active, but nothing handles a session going inactive. Check: two users logged in, switch to user B, press A's keyed Dictate shortcut, and see whether A's Myna records.

### C101: AC22's "the backslide key press is consumed" has no test
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/shortcuts.rs:296
- evidence: mutation S20 changed `*saw && x.p.hk.key == Some(code)` to `*saw && !x.p.dirty && x.p.hk.key == Some(code)`, so a dirty shortcut's own key press is no longer consumed. `cargo test --lib`: 677 passed, 0 failed. AC71's property test checks only that nothing else is consumed. The code consumes it today, but no test pins it.
- experiment: assert that `press(&s, 0.1, A, ⌘)` after `press(&s, 0.0, A, ⌘⇧)` returns `(vec![], true)`, then rerun S20 and see it go red.
- phase two: proved. A test `press(⌘⇧A)` then `press(⌘A)` == `([], true)` passes at HEAD. With mutation S20 it is the only new failure (`left: ([], false) right: ([], true)`). No existing test catches S20.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C102: other voice keys left dirty when a press ends early has no test
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/shortcuts.rs:285
- evidence: mutation S15 changed `s.slots[j].p.reset(!discarded && !full);` to `s.slots[j].p.reset(false);` and every test stayed green (677 passed). This line is behind *What changes* item 9 and *Must never happen* 7 when a press is stopped by a partial release or another modifier rather than a full release.
- experiment: a test where `Super+KeyA` is stopped at 0.5 by ⌘⇧A, with a second key `Super+Shift+KeyA`, asserting that the second key answers nothing until a full release. Rerun S15.
- phase two: proved. Keys `Super+KeyA` and `Super+Shift+KeyA`: ⌘A → [Start]; ⌘⇧A at 0.5 → ([Stop], false); release → []; ⌘⇧A at 0.7 → ([], true); after a full release ⌘⇧A → [Start]. Green at HEAD. With mutation S15 it is the only new failure. No existing test catches S15.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C150: The Sides row for a four-modifier key spills out of the grouped list at the Settings window's default and minimum widths
- prosecutor: ui
- class: quality
- where: src/lib/VoiceShortcut.svelte (`sides` snippet); design/tokens.css:310 and :390-395 (`.prefs .end` is flex with no wrap)
- evidence: exhibits/settings-voice-hyper-key-{light,dark}.png. At 1280px the ⌃⌥⌘⇧ Sides controls take about 940px, and the description is cut to "Pi…". Settings opens at 880px (list about 600px) and shrinks to 640px, so the row runs about 330px past the list. DESIGN.md *Grouped list* lets a wide control drop under its text, not spill out. A fix: let `.end` wrap in this row, or give each modifier its own row.
- experiment: screenshot /settings Listen, Hold mode, Dictate `Ctrl+Alt+Super+Shift` and `Ctrl+Alt`, at window widths 880px and 640px, light and dark. Check whether the Sides controls stay inside the list.
- phase two: proved. Playwright webkit. At 880px the ⌃⌥⌘⇧ Sides `.end` runs to x=1147 against a list edge of 848 (299px out, past the window), and the description width is 0. At 640px: 511px out, and the 2-modifier row 67px out. Light and dark are the same. Exhibits settings-voice-sides-hyper-{880,640}-{light,dark}.png.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C151: Opening the recorder on a modifier-only key removes the Sides row, so the rows below jump 60px
- prosecutor: ui
- class: quality
- where: src/lib/VoiceShortcut.svelte, the `sides` snippet condition `sideKinds(voice[which]).length && recording !== which`
- evidence: the Sides row is removed while recording and comes back after the pick, so Dictate with cleanup, Activation and the Hold settings move up and down 60px (120px with two modifier-only keys). DESIGN.md *No jitter*.
- experiment: screenshot /settings Listen, Dictate `Ctrl+Alt`, Hold mode, before and after clicking the Dictate keycap, and compare the y-position of the Activation row.
- phase two: proved. At 880px, Dictate `Ctrl+Alt`: the Activation row's y goes from 474 to 414 when the recorder opens (60px). Exhibits settings-voice-recorder-{before,open}-{light,dark}.png.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C130: Shortcut answers reach `Session::run` by two unordered paths (the tap's channel and command threads), so a Stop can run before the Start it should follow
- prosecutor: architecture
- class: quality
- where: `src-tauri/src/lib.rs` `voice_set`, `voice_pause`, `meeting_set`, `sync_shortcut` (each calls `act` on the command thread); `src-tauri/src/fnkey.rs` `watch`/`run`/`check`/`catch_up_app` (`send_all` after `Shortcuts::event` dropped the lock)
- evidence: the tap's answers queue on the mpsc channel for the consumer thread, while `pause`/`sync_voice` answers (`State::end` → `Stop`/`Discard`) run at once on the command thread. Sequence: the tap answers `Start` (`active = Some(i)`), and the `Start` waits in the channel. Then `voice_pause(true)` → `State::end` answers `Stop`, which runs first and finds nothing. The queued `Start` then runs, so a Hold dictation records with every processor reset, and no release will stop it (only Esc). Catch-up `Stop`s can likewise land after a later `Start`. design.md promises one ordered stream.
- experiment: a 300 ms sleep before `crate::act` in the consumer, hold ⌥Space, open a recorder within 300 ms, release, close the recorder: the pill stays Listening. Or a unit test: `sh.event(Press ⌥Space)` → `Start`, then `sh.pause(true, …)` → `Stop`, by different routes with nothing ordering them.
- precedent: P6
- fix: `Shortcuts` owns the `Sender<Do>` and pushes every answer while it holds its lock. The commands stop calling `act` directly.
- phase two: proved (shared with C111). Real Shortcuts with a fake session copying `Session::start`'s early return: the tap answers [Start] (queued), pause(true) answers [Discard] (run at once), and the session ends with recording=true, hold=true. A release and Esc while paused answer ([], false). After unpause the first ⌃⌥ press and release answer nothing. Only a second hold, or Esc, stops it.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C131: "Input Monitoring counts as allowed" is written twice, and the copy the module decides with is untested
- prosecutor: architecture
- class: quality
- where: `src-tauri/src/fnkey.rs` `env()` and `callback` (`env.input || t.key_seen`); `src-tauri/src/permissions.rs` `input()`/`input_from`; `src-tauri/src/lib.rs` `act` (`Do::NeedsInput if permissions::input()`)
- evidence: `permissions::input()` is `input_from(input_check(), key_seen)`, `fnkey::callback` rebuilds it as `INPUT_OK || TAP.key_seen`, and `act` checks again. AC79's test covers only `input_from`.
- experiment: change `input_from` to `&&`, and only `permissions::` tests fail. Or change `callback`'s `||`, and AC79 still passes.
- phase two: proved. Mutation M1 (`input_from` → `&&`) fails only AC79's test. Mutation M2 (dropping `|| key_seen` in `callback`, fnkey.rs:123) fails no test. The copy the tap decides with is untested.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C132: `voice_double_tap_lock` is read with `read_choice` and a string compare instead of `read_switch`
- prosecutor: architecture
- class: quality
- where: `src-tauri/src/voice.rs` `get`
- evidence: `read_switch` exists, the line beside it uses it, and `set` writes this key with `write_switch`.
- experiment: replace it with `read_switch(conn, "voice_double_tap_lock", true)`, and `cargo test voice::` stays green.
- phase two: disproved. With `read_switch`, `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` fails (`left: (200, false, false) right: (200, true, false)`). `read_switch` reads an unknown value as false, while `read_choice` falls back to the default of on, which the test pins. The charge's claim that the tests stay green is false.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C160: Without Input Monitoring, a voice key with no modifier (F5, PageDown, End) and meeting notes' key stop working, and the user never gets a message
- prosecutor: ux
- class: correctness
- where: src-tauri/src/shortcuts.rs:306 (only slots whose key has modifiers are armed for the hint); src-tauri/src/shortcuts.rs:263-267 (`meeting` is not a slot, so it is never armed)
- evidence: NeedsInput is armed only by a FlagsChanged matching the modifiers of a voice slot with `hk.key.is_some() && !hk.mods.is_empty()`. Dictate `F5` has no modifiers, so with key presses withheld the tap sees nothing and `Do::NeedsInput` can't fire. Spec item 12 promises the pill shows the first time "a keyed voice typing shortcut can't be heard", and AC64 accepts F5. AC80 tests only `Alt+Space`. Meeting notes' key (`Ctrl+Alt+KeyM`) never arms the hint, so an updating meeting user presses it and nothing happens.
- experiment: a `shortcuts::tests` case with `env.input = false` and Dictate `F5`, fed nothing (as the tap would be), asserting that no `NeedsInput` comes. A second case with meeting notes on with `Ctrl+Alt+KeyM` and voice keys `Fn` only: feed `Flags ⌃⌥`, then `Flags none`, and assert no `NeedsInput`.
- phase two: proved. Dictate `F5` with `input: false`, fed only unrelated modifier changes: every answer is [], with no NeedsInput. Voice `Fn` with meeting `Ctrl+Alt+KeyM`: Flags ⌃⌥ → [], none → []. Both pass at HEAD, so the hint can never fire.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C161: In Tap mode the minimum key time decides whether a press toggles, but its setting is hidden
- prosecutor: ux
- class: quality
- where: src/lib/VoiceShortcut.svelte:116 (`{#if voice.mode === "hold"}` wraps "Ignore presses shorter than"); exhibits/settings-voice-tap-mode-light.png
- evidence: Q29 (b) applies the minimum key time in Tap mode, and AC62 hides the setting in Tap mode. A Tap user whose quick taps are now ignored has to switch to Hold, change the setting and switch back. Hex has no Tap mode, so P4 doesn't cover this.
- experiment: none
- spec-change: yes (AC62: show "Ignore presses shorter than" in Tap mode too)
- phase two: no experiment requested. By reading, VoiceShortcut.svelte:116 puts "Ignore presses shorter than" inside `{#if voice.mode === "hold"}`.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C162: Accessibility now gates every shortcut, but Settings › Listen doesn't show it, and Meeting notes gives the wrong reason for it
- prosecutor: ux
- class: quality
- where: src/lib/VoiceShortcut.svelte:80 (`kinds={["mic", "input"]}`); src/lib/MeetingNotes.svelte:109; src/lib/Permissions.svelte:42
- evidence: spec item 1: no shortcut is heard until Accessibility is allowed. Listen shows Microphone and Input Monitoring, not Accessibility (that row is on Write). Hex keeps Accessibility and Input Monitoring together ("Accessibility + Keyboard" card, `PermissionsSectionView.swift`). Meeting notes' Accessibility row reads "So Myna can put your words into your app.", but meeting notes pastes nothing.
- experiment: screenshot Settings › Listen with `{ax: false, input: true, mic: "allowed"}` and Dictate `Ctrl+Alt`, and Meeting notes with a key and `ax: true`.
- spec-change: yes (*Out of scope* keeps the Accessibility row as today)
- phase two: proved. Listen with `{ax:false, input:true, mic:"allowed"}`: the rows are Use voice typing, Microphone and Input Monitoring, with no Accessibility. Meeting notes with a key and ax true: "Accessibility / So Myna can put your words into your app. / Allowed". Exhibits settings-listen-no-ax-*.png, settings-meeting-ax-row-*.png.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C163: The Input Monitoring row doesn't say what to do when it isn't allowed, and setup's step names only Accessibility
- prosecutor: ux
- class: quality
- where: src/lib/Permissions.svelte (Input Monitoring row `desc`); src/routes/onboarding/+page.svelte:130
- evidence: the Accessibility row switches to "Switch Myna on in System Settings, then come back." when it isn't allowed, but Input Monitoring keeps its reason text in both states (exhibits onboarding-perms-input-light.png, settings-voice-modifier-key-light.png). Setup's lead names only Accessibility.
- experiment: none
- phase two: no experiment requested. The cited exhibits onboarding-perms-input-* and settings-voice-modifier-key-* show it.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C110: A locked dictation stopped from the menu (or one whose start failed) leaves Shortcuts Locked, so the next Esc anywhere is swallowed and the next key press does nothing
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/shortcuts.rs:249-257, :271-279; src-tauri/src/lib.rs:1782-1783; src-tauri/src/session.rs:139-145
- evidence: Shortcuts clears `active` and Locked only on its own events. The menu items "dictate"/"dictate-clean" call `Session::toggle` directly, so a locked dictation stopped there leaves Shortcuts Locked. So does a double tap whose `start` returns early (mic denied, no Accessibility, no model). `busy` stays true, so an Esc in any app returns `([Cancel], true)` and is dropped, and the next press answers `Stop`, which does nothing (a keyed press is consumed). The lock is new in this diff.
- experiment: Dictate `Alt`: 0.0 Flags ⌥ → Start; 0.1 none → Discard; 0.2 ⌥ → Start; 0.3 none → Lock. With `Env { recording: false }`, 1.0 Press ESC: expect `([], false)`. Then 2.0 Flags ⌥: expect `[Start]`.
- phase two: proved. Dictate `Alt`: ⌥ → Start, none → Discard, ⌥ → Start, none → Lock. With recording false, Esc → ([Cancel], true) where ([], false) is expected: FAILED. Without the Esc, the next ⌥ → [Stop] (a no-op), and only a third press starts.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C111: Actions from command threads run at once while the tap's wait in the consumer queue, so a Stop can overtake its Start and leave a Hold dictation recording with nothing tracking it
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/fnkey.rs:200-201, :164; src-tauri/src/lib.rs:717-718, 728-729, 746-747, 757-758, 1363-1364
- evidence: the tap decides Start under the mutex, releases it, then `send_all`s to the consumer. `voice_pause`, `voice_set`, `meeting_set` and `sync_shortcut` get `end()`'s Stop/Discard (setting `active = None`) and run `act` on the command thread. If that Stop reaches the session first, it finds nothing, and the queued Start then records with `hold = true` (no tap limit). While paused, every event returns early, so not even Esc stops it. The mic stays on.
- experiment: real Shortcuts with a fake Session: `sh.event(Flags ⌃⌥)` → `[Start]` (held back), `sh.pause(true, …)` → `[Stop]`, run it, then run the Start, then `sh.event(Flags none)` while paused. Assert that recording is still true and that nothing answers Stop or Cancel.
- precedent: P6
- phase two: proved by the same experiment as C130 (see C130).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

### C112: `fnkey::check` can call CGEventTapIsEnabled/CGEventTapEnable on a mach port that `run` has just released
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/fnkey.rs:229-231 (`Real::enable`, :136-140) against :217-221
- evidence: `check` loads `PORT` and then uses it. In between, `run` (after a wake or session-active) can null it, invalidate the port and drop the tap (its CFRelease). `check` then passes freed memory to an FFI call. The window is small (once per wake).
- experiment: none (needs a real tap. By reading: nothing keeps the port alive between :229 and :230)
- phase two: proved by reading only (needs a real tap and a wake). `check` loads `PORT` and calls `CGEventTapIsEnabled(port)` on its local copy with no null recheck. `run` nulls `PORT`, invalidates the port and drops `source` and `tap`, the only references keeping it alive. Nothing keeps it alive between the load and the use.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 2* *Oath*) gives no test, output or code reference against it.

## Rulings

The judge's rulings, verbatim.

- C101: guilty. Phase two: mutation S20 survives the full suite (677 passed). A new test, press ⌘⇧A then press ⌘A returning ([], true), passes at HEAD and is the only test that fails under S20. Nothing pins AC22's "the key press is consumed". Next: add that test.
- C102: guilty. Phase two: mutation S15 (`reset(false)`) survives the full suite. The Super+KeyA / Super+Shift+KeyA sequence passes at HEAD and is the only test that fails under S15. Nothing pins *Must never happen* 7 when a press ends early. Next: add that test.
- C150: guilty. Playwright measurements: at 880px the ⌃⌥⌘⇧ Sides `.end` runs 299px past the list and the description width is 0. At 640px it runs 511px out. Light and dark are the same. This breaks DESIGN.md *Grouped list*. Quality, so it doesn't block.
- C151: guilty. When the recorder opens, the Activation row's y goes from 474 to 414 (60px, exhibits settings-voice-recorder-*). This breaks DESIGN.md *No jitter*. Quality, so it doesn't block.
- C130: guilty. Phase two: real Shortcuts with a fake session. The tap's [Start] is queued, pause(true) runs [Discard] at once, and the session ends with recording=true and hold=true. Release and Esc while paused answer ([], false). This is the same defect as C111, and its suggested fix (Shortcuts owns the Sender and pushes every answer under its lock) is the fix for C111. Quality class, so it doesn't block by itself.
- C131: guilty. Mutation M2 (dropping `|| key_seen` in fnkey.rs:123 `callback`) fails no test. The copy the tap decides with is untested and duplicates `input_from`. Quality, so it doesn't block. Next: have `callback` call `permissions::input_from`, or test it.
- C132: acquitted. Phase two disproved it: with `read_switch`, `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` fails ((200,false,false) against (200,true,false)). `read_choice` is needed for the default of on.
- C160: escalated. Proved: with input:false, Dictate `F5` and the meeting key `Ctrl+Alt+KeyM` never arm NeedsInput (both tests pass at HEAD), which breaks spec item 12 for keys AC64 accepts. Keys with no modifiers send the tap no event at all, so meeting the promise needs a trigger that isn't an event (for example, check when settings load). Covering meeting notes' key widens item 12's scope beyond voice typing. spec-change: yes. The user decides the trigger and whether meeting notes is in scope. It blocks until ruled.
- C161: escalated. It carries spec-change: yes (AC62). By reading, VoiceShortcut.svelte:116 hides "Ignore presses shorter than" in Tap mode, even though Q29(b) applies the setting there. The user decides whether AC62 changes.
- C162: escalated. It carries spec-change: yes (*Out of scope* keeps the Accessibility row as it is today). The exhibits show Listen has no Accessibility row with ax:false, and Meeting notes gives a paste reason for it. The user decides.
- C163: guilty. Exhibits onboarding-perms-input-* and settings-voice-modifier-key-* show the Input Monitoring row keeps its reason text when not allowed, and setup's lead (onboarding +page.svelte:130) names only Accessibility. Quality, so it doesn't block.
- C110: guilty. Phase two: Dictate `Alt`, Start→Discard→Start→Lock. With recording:false, Esc answers ([Cancel], true) where ([], false) was expected (FAILED), and the next ⌥ answers [Stop], which does nothing. The lock goes stale when the menu stops the dictation or `start` returns early (shortcuts.rs:249-257, :271-279). Next: clear Locked/active when the session is not recording (Env.recording), and add the stated test.
- C111: guilty. Proved by C130's experiment. A Stop from a command thread overtakes the queued Start. Hold dictation keeps recording (recording=true, hold=true), and nothing stops it while paused, not even Esc. The mic stays on. Next: one ordered stream, with Shortcuts sending every answer under its lock (C130's fix). Test it with the stated fake-session sequence.
- C112: unproven. Evidence comes from reading only. fnkey.rs:229-231 loads `PORT` and uses it with no recheck, while :217-221 can release the port in between. The path is plausible, but no run shows the use-after-free. Next: put the port behind the test seam (or add a sleep hook between the load and `CGEventTapIsEnabled`), run `run`'s release in that window under ASan or NSZombie, or else hold a retain/lock across the check so the window can't exist.

Remarks from the judge: C130 and C111 are one defect, so a single fix should close both. C160 is correctness at high tier, so it stays unresolved and blocks the merge until the user rules.

Architecture debt: none filed this round.

Precedents: C111 and C130 applied P6 and are guilty, so P6's hit count goes up by one. None proposed.

## Retro

None.

- C131: skipped. A duplicated predicate, already covered by design.md *One source*.
- C150, C151, C163: skipped. Layout and copy fixes against DESIGN.md, which already holds the rules.
