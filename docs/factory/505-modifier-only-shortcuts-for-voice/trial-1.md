---
tier: high
blocking: [C1, C11, C12]
charges:
  C1: guilty
  C10: escalated
  C11: guilty
  C12: guilty
  C20: escalated
  C30: guilty
  C31: unproven
  C60: escalated
  C61: guilty
---

## Verdict

High tier. Blocking: C1, C11, C12. C10, C60 and C20 are escalated to the owner (spec changes).

- C1: the duplicate-modifier check in `voice::mods` has no test that catches its removal.
- C11: in Tap mode, Esc with the set held cancels, and letting go of the set starts a new dictation.
- C12: a lost modifier release is never resynced when the tap is turned back on, so a Hold dictation keeps recording.

Not blocking: C30 and C61 (quality, guilty: fix if cheap), C31 (architecture debt, filed as #507). AC34 waits on the owner's check on a real keyboard.

## Tier

High.

- Stored data: `src-tauri/src/voice.rs` changes what `valid()` accepts for the `voice_key`, `voice_key_clean`, `voice_key_2` and `voice_key_clean_2` settings, and `Voice` is saved.
- Concurrency: `src-tauri/src/fnkey.rs` changes the event tap thread and its channel, and `src-tauri/src/session.rs` (`esc_keys`) is in the dictation session lifecycle.
- Shared frontend state (medium): `src/lib/recorder.svelte.ts`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux (`.svelte` files change), standards (`CODE_STANDARDS.md` has rules R1 to R10). Security: neither *Agent sandbox* nor *Permissions & signing* matched.

## Testimony

### Author witness

The oath in `build.md`, *Round 1*, *Oath*.

### Fresh witness

1. **Architecture.** The fn tap (`fnkey.rs`, `watch` → `run`, FlagsChanged only) now sends `fnkey::Change::{Fn(bool), Held(u8)}`. `held()` turns the Control, Option, Command and Shift flags into a bitset and leaves out Caps Lock and fn. A `Held` message is sent only when the static `HELD: AtomicU8` changes. `Mac::watch_fn` routes `Held` to `lib.rs::on_mods` → `Shortcuts::dispatch_mods(held)` → `act` for each returned `Do`, release first. State lives in `shortcuts::State` under the `Shortcuts` mutex: `held: u8` and `down: Option<(u8, bool)>`. `voice::mods(key)` parses two or more distinct modifiers, in any order, into a set, and `voice::valid` accepts it. `swap` never registers a modifier-only key, `sync_voice` starts the tap for one, and `clash` compares keys through `same()`. `session.rs::esc_keys` registers `<set>+Escape`, and `menu_key` hides modifier-only keys. In the frontend, `recorder.svelte.ts` tracks `#most`, and a new `onkeyup` picks it once every modifier is up if it has two or more. One modifier alone gives an error when `mods: true`. `#pick` refuses a modifier set when `mods: false` (meeting notes). The key is stored as accelerator text in the same `setting` rows.
2. **Why this approach.** Global shortcuts need a non-modifier key. Reusing the fn tap keeps Accessibility as the only permission, while a listen-only tap would need Input Monitoring. Watching FlagsChanged only is the cheapest choice, and it is why another app's ⌃⌥⌘← starts dictation (accepted in Q2). Q14 cut the other options. Saving on the last key-up lets a set grow. Other designs weighed: don't know.
3. **Assumptions.** (a) Every modifier change reaches the tap. A lost release (tap timeout, Secure Event Input, sleep) leaves `down` set, so Hold mode keeps dictating until the next modifier change. (b) `HELD` starts at 0, which is harmless. (c) Myna's own synthetic Cmd+V (`dictation.rs:265`, `set_flags`) produces no FlagsChanged the tap sees. Don't know: if it does, a paste could fire or release a set that has ⌘. (d) A keyed voice shortcut on the same modifiers (Dictate `Ctrl+Alt`, cleanup `Ctrl+Alt+KeyC`): ⌃⌥C starts plain dictation first, then `Session::start` returns early, so cleanup is silently skipped. (e) WebKit reports modifier flags correctly on keyup. (f) Older builds reject `Ctrl+Alt` and fall back to `Alt+Space`, which could clash with another key in that build.
4. **Races & failure.** Tap messages run in order on one consumer thread. Keyed shortcuts come on the plugin's thread, and both meet in `Session::key`'s mutex. A press answered before a pause, an off or a key change still gets its release (AC25). A key change while the set is held fires nothing until the set changes. After Esc, the later release calls `stop(None)` with no recording, presumably a no-op (not verified). A crash leaves nothing behind. Recorder blur resets `#most`. An older build falls back and never rewrites the data.
5. **Proof.** `cargo test`: the new `voice`, `shortcuts` (including the exhaustive 65,536-sequence test), `fnkey`, `menu_key`, `esc_keys` and meeting refusal tests. `pnpm test:ui`: voice.spec AC1–AC7 and AC9, meeting.spec AC12. Also `pnpm check` and `pnpm gate`. Manual: `pnpm tauri dev`, record ⌃⌥, hold it in another app, and the pill shows and the words paste on release. Ran none.
6. **Blast radius.** Every fn user's tap now also sends `Held` on every modifier change and takes the `Shortcuts` lock. `voice::valid`, `clash` (voice and meeting saves), `swap` (both groups), `esc_keys` (takes `<set>+Escape` from other apps while recording), `menu_key`, and the shared Recorder (voice, meeting notes, onboarding). Meeting notes now refuses two modifiers with a message where nothing happened before.
7. **Not tested.** The real tap end to end (`Mac::watch_fn`, `on_mods`). Lost events leaving `down` stuck. Synthetic Cmd+V producing FlagsChanged. The keyed/modifier-set overlap (3d). Onboarding's recorder (reading only, Q17). Real WebKit keyup flags. The older-build fallback (only indirectly).

## Leads

1. Architecture: agree.
2. Why this approach: agree.
3. Assumptions:
   - L1: Myna's own synthetic Cmd+V (`dictation.rs`, `set_flags`) may reach the tap as a FlagsChanged and press or release a set that has ⌘. Raised by the fresh witness only.
   - L2: a modifier-only key and a keyed voice key on the same modifiers (Dictate `Ctrl+Alt`, cleanup `Ctrl+Alt+KeyC`). Pressing ⌃⌥C starts plain Dictate, and cleanup is silently skipped. Raised by the fresh witness only.
   - L3: a lost release (tap disabled by timeout, Secure Event Input, sleep) leaves a Hold dictation running. The author says the next change sends the release, and the fresh witness says it is stuck until then. Is `HELD` resynced when the tap is re-enabled?
   - L4: an older build's fallback to `Alt+Space` may clash with another key in that build.
4. Races & failure:
   - L5: after Esc cancels, the release calls `stop(None)` with no recording. Not verified to be a no-op.
5. Proof: agree. The author ran the tests and the fresh witness ran none.
6. Blast radius:
   - L6: every fn user's tap now takes the `Shortcuts` lock on every modifier change. And `esc_keys` takes `<set>+Escape` from other apps while recording.
7. Not tested (both witnesses):
   - L7: the real tap end to end (`Mac::watch_fn`, `on_mods`), real WKWebView keyup flags, Hyper from remapping software (AC34, by hand), and onboarding's recorder (AC8, by reading).

## Charges

Phase one: correctness, compatibility, architecture, ux. Security, ui and standards filed no charges. Phase two: Evidence ran every requested experiment except C31, which needs a real keyboard. L1 (synthetic Cmd+V): no charge, because the paste posts only KeyDown/KeyUp and the tap reads FlagsChanged only. L4: no charge, because *Out of scope* names the cost. L6: no charge, because `dispatch_mods` runs on the consumer thread and releases its guard before `act`. L7: AC34 (manual) and C31.

### C1: The duplicate-modifier check in `voice::mods` has no test that catches its removal
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/voice.rs:33
- evidence: deleting `if set & bit != 0 { return None; }` from `mods` leaves `cargo test --lib voice::` at 12 passed, 0 failed. The only duplicate case tested is `Ctrl+Ctrl`, which `count_ones() > 1` already refuses. Without the check, `voice::set` would store `Ctrl+Ctrl+Alt`. The recorder never writes such a string, so users can't reach it today.
- experiment: add `Ctrl+Ctrl+Alt` to the refused lists in `one_modifier_a_repeated_one_or_fn_with_one_is_refused_and_writes_nothing` and `mods_reads_…`, and check it goes red with the duplicate check deleted.
- phase two: proved. With the duplicate check deleted, today's tests stay green (12 passed). With `Ctrl+Ctrl+Alt` added to both lists, deleting the check gives 2 failed (`mods` returns `Some(3)`, and `set` returns `Ok(())` instead of the refusal).
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C30: The rule "watched by the tap, never registered" (`k == FN || voice::mods(k).is_some()`) is written out in three places
- prosecutor: architecture
- class: quality
- where: src-tauri/src/shortcuts.rs:143, src-tauri/src/shortcuts.rs:166, src-tauri/src/lib.rs:1382
- evidence: the `tapped` closure in `swap`, `sync_voice`'s watch condition and `menu_key` each repeat the test. The next key kind the tap watches must be added in three places, and a missed one breaks quietly. A single `voice::tapped(key)` beside `FN` and `mods` keeps it in one place. The `Registrar::watch_fn` doc ("Starts the fn tap") now also covers modifier sets.
- experiment: none
- phase two: no experiment requested.
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C31: `esc_keys` grabs `<set>+Escape` while recording, and for ⌥⌘ that is macOS Force Quit (⌥⌘⎋)
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/session.rs:46
- evidence: with key `Alt+Super`, `esc_keys` returns `Alt+Super+Escape`, which `catch_esc` registers for the whole recording (session.rs:250-253, 514). A keyed `Alt+Super+KeyD` already did the same before this diff, so the pattern isn't new, but ⌥⌘ held alone makes it likelier. While dictating, ⌥⌘⎋ cancels dictation instead of opening Force Quit, or fails to register. Including the set is required by AC36. Deeper fix: skip system-reserved combos in `esc_keys`, or read bare Esc from the tap.
- experiment: with key `Alt+Super` in `pnpm tauri dev`, start a dictation, press ⌥⌘⎋, and see whether Force Quit opens or dictation cancels.
- phase two: not run. It needs a real keyboard (⌥⌘⎋ during a live dictation, in Hold and Tap mode).
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C60: A keyed voice key whose modifiers match a modifier-only voice key saves silently, and then neither key works
- prosecutor: ux
- class: correctness
- where: src/lib/recorder.svelte.ts:60-82; src-tauri/src/session.rs:130-138 (`Session::key`); src-tauri/src/shortcuts.rs `dispatch_mods`, `clash`
- evidence: Dictate = `Ctrl+Alt`, cleanup = `Ctrl+Alt+KeyC`. `clash` compares only equal keys, so both save with no error. In Hold mode, ⌃⌥ starts plain Dictate, C's press is ignored (`start` returns early), and C's release calls `stop(None)` while ⌃⌥ is still held: a near-empty dictation with no cleanup. In Tap mode, C's release starts cleanup and letting go of ⌃⌥ stops it at once. The cleanup key never works, and Settings doesn't say why. Q11 answered only one modifier-only key inside another.
- experiment: unit-level, with the `Shortcuts` fake: `dispatch_mods(Ctrl|Alt)`, then a keyed `Ctrl+Alt+KeyC` press and release, and show the `Do` sequence. Or by hand in `pnpm tauri dev`.
- precedent: P4 (escalate: an unforeseen case)
- spec-change: yes. Refuse a keyed voice key whose modifier set equals a modifier-only voice key, or the owner accepts the cost in *Out of scope*.
- phase two: proved by the same experiment as C10 (see C10).
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C61: In onboarding, the one-modifier error stays on screen after a valid key is then recorded
- prosecutor: ux
- class: quality
- where: src/routes/onboarding/+page.svelte:75-82; src/lib/recorder.svelte.ts:71-73
- evidence: Settings clears `rec.error` before each save (`VoiceShortcut.svelte:39`). Onboarding's `save` sets it only on failure, and `#pick` doesn't clear it. Tapping ⌃ and then holding ⌃⌥ saves ⌃⌥ with the red error still below it.
- experiment: in onboarding's shortcut step, press and release ⌃, then hold ⌃⌥ and let go, and check whether the red line is still shown.
- phase two: proved. Playwright on /onboarding: tapping ⌃ shows the error, and holding ⌃⌥ saves `Ctrl+Alt` (voice_set) while the error text stays "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key."
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C10: A modifier-only Dictate key and a keyed voice key on the same modifiers break each other: in Hold mode cleanup is skipped silently, and in Tap mode it starts and stops at once
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/shortcuts.rs:76 (`clash` through `same()`), src-tauri/src/shortcuts.rs:188-207 (`dispatch_mods`), src-tauri/src/session.rs:130-138 (`key`)
- evidence: code trace with Dictate `Ctrl+Alt` and cleanup `Ctrl+Alt+KeyC`, which `clash` allows. Hold mode: ⌃⌥ → `start(hold, false)`, C's press returns early, and C's release → `stop(None)`, so the text is plain with no cleanup and no message. Tap mode: C's release → `toggle(true)` starts cleanup, and letting go of ⌃ → `Dictate{pressed:false}` → `toggle(false)` stops it at once (`Pill::Idle`). The meeting key does the same (`Ctrl+Alt+KeyM` with Dictate `Ctrl+Alt`).
- experiment: a `shortcuts` and `Session` test with a fake World, in Tap and Hold modes. Feed `dispatch_mods(CTRL|ALT)`, then the keyed press and release of `Ctrl+Alt+KeyC`, then `dispatch_mods(ALT)`, applying each `Do`. Assert that a `clean=true` recording runs (expected to fail).
- precedent: P4 (escalated: an unforeseen case)
- spec-change: yes
- phase two: proved. A throwaway `session.rs` test with real `Shortcuts`, Dictate `Ctrl+Alt` and cleanup `Ctrl+Alt+KeyC` (`voice::set` accepted it). Hold mode: mods(⌃⌥) → recording clean=false. C press → still false. C release → None, so a clean=true recording never ran. Tap mode: C release → Some(true), then mods(⌥) → None, so cleanup is stopped at once. Both asserts failed as the charge predicted.
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C11: In Tap mode, Esc pressed while the set is held cancels the dictation, and letting go of the set then starts a new one
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/shortcuts.rs:188-207 (`down` survives a cancel), src-tauri/src/session.rs:150 (`cancel` doesn't tell Shortcuts), src-tauri/src/session.rs:130-138 (`(false, true) => self.toggle(clean)`)
- evidence: in Tap mode AC36 registers `Ctrl+Alt+Escape` so that Esc works with the set held. With a dictation running, hold ⌃⌥ (`down=Some`, the press does nothing), then press Esc → `cancel()`. Letting go of ⌃⌥ → `Dictate{pressed:false}` → `toggle` → no recording → `start`. A new dictation starts right after a cancel. Hold mode is a no-op (`stop(None)`, session.rs:286).
- experiment: a Session test with a fake World, in Tap mode with Dictate `Ctrl+Alt`. Call `key(false,false)`, then `dispatch_mods(CTRL|ALT)`, then `cancel()`, then `dispatch_mods(0)`, applying each. Assert that no recording is active (expected to fail).
- phase two: proved. Tap mode, Dictate `Ctrl+Alt`: key(false,false) → Some(false); mods(⌃⌥) → esc caught ["Ctrl+Alt+Escape","Escape"]; cancel → None; mods(0) → Some(false), recorded=2. A second dictation starts after the cancel.
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C12: A lost modifier release is never resynced when the tap is turned back on, so a Hold dictation on a set keeps recording with no limit
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/fnkey.rs:68 (re-enable without reading the current flags), src-tauri/src/session.rs:259 (time limit only when `!hold`)
- evidence: `TapDisabledByTimeout` and `TapDisabledByUserInput` re-enable the tap, but FlagsChanged events missed while it was off are lost, and `HELD` and `down` keep the old set until the next modifier change. A Hold recording has no time limit. fn had the same gap before this diff (`DOWN`), but a set is held far more often. Fix: on re-enable, read `CGEventSource::flags_state(HIDSystemState)` and send `Held` (and `Fn`) when it differs.
- experiment: pull the callback body into a function, feed FlagsChanged(⌃⌥), then TapDisabledByTimeout with the release dropped, then the re-enable, and assert that `Held(0)` is sent (expected to fail).
- phase two: proved. (A) The callback body moved into `on_event`. FlagsChanged(⌃⌥), the release dropped, then TapDisabledByTimeout → sent ["Held(3)"], reenabled=1, HELD now=3, so there is no resync. (B) `session_timed("hold", 10 ms limit)`, key(true,false), sleep 300 ms → still Some(false), so a Hold recording has no limit.
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

### C20: In an older build, a modifier-only first cleanup key plus a set second cleanup key makes every voice typing save fail with an unrelated error
- prosecutor: compatibility
- class: compatibility
- where: src-tauri/src/voice.rs:41 (`valid` now accepts `Ctrl+Alt` in `clean`); the refusal is in v0.0.2-beta.28 `src-tauri/src/voice.rs:94`
- evidence: this build allows `voice_key_clean` = `Ctrl+Alt` beside a keyed `voice_key_clean_2`. v0.0.2-beta.28's `valid` refuses `Ctrl+Alt` (global-hotkey `InvalidFormat`), so its `get` reads `clean: None, clean2: Some("Alt+KeyC")`, and its `set` rejects `clean2.is_some() && clean.is_none()`. Every Settings save sends the whole Voice (`VoiceShortcut.svelte:42`, `Write.svelte:30`, onboarding). So in the older build every voice typing change fails with "Set the first Dictate with cleanup key before a second one." No data is lost and it can be recovered, but Q6 said the older build only falls back.
- experiment: in a checkout of v0.0.2-beta.28, a `voice.rs` test: INSERT `voice_key_clean`='Ctrl+Alt' and `voice_key_clean_2`='Alt+KeyC', then `set(&conn, &Voice { sounds: false, ..get(&conn).unwrap() })` returns that error.
- precedent: P4 (escalated: an unforeseen case)
- spec-change: yes. Refuse a modifier-only `clean` while `clean2` is set (changes AC7 and AC14), or the owner accepts the cost in *Out of scope*.
- phase two: proved. beta.28's `voice.rs` (tag at ab217b7, with the same global-hotkey and storage helpers) read a database this branch wrote with clean=`Ctrl+Alt` and clean2=`Alt+KeyC`. beta.28 get: clean=None, clean2=Some("Alt+KeyC"). beta.28 set(sounds:false): Err("Set the first Dictate with cleanup key before a second one.").
- rebuttal: no rebuttal. The author testimony (`build.md`, *Oath*) gives no test, output or code reference against it.

## Rulings

The judge's rulings, verbatim.

- C1: guilty. Phase two proves it. With the duplicate check at voice.rs:33 deleted, the tests stay green (12 passed). With `Ctrl+Ctrl+Alt` added to both refused lists, the same deletion gives 2 failed (`mods` → `Some(3)`, `set` → `Ok(())`). No rebuttal. Next: add `Ctrl+Ctrl+Alt` to both refused lists.
- C30: guilty. The charge cites the same test, `k == FN || voice::mods(k).is_some()`, at three exact places (shortcuts.rs:143, shortcuts.rs:166, lib.rs:1382). No rebuttal disputes it. It is a quality charge, so it does not block. Next: one `voice::tapped(key)` used in all three places, and update the `Registrar::watch_fn` doc.
- C31: unproven. No one has run it: it needs ⌥⌘⎋ pressed by hand during a live dictation, and no one has seen the effect. It is architecture-debt, so it does not block. Next: in `pnpm tauri dev` with key `Alt+Super`, start a dictation in Hold and in Tap mode, press ⌥⌘⎋, and record whether Force Quit opens or the dictation cancels.
- C60: escalated. Proved by C10's test (Dictate `Ctrl+Alt` plus cleanup `Ctrl+Alt+KeyC` saves, and then neither key works). It carries `spec-change: yes`: either refuse a keyed voice key whose modifiers equal a modifier-only voice key, or the owner accepts the cost under *Out of scope*. The user decides.
- C61: guilty. Phase two proves it with Playwright on /onboarding: after tapping ⌃, holding ⌃⌥ saves `Ctrl+Alt`, but the error "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." stays on screen. No rebuttal. It is a quality charge, so it does not block. Next: clear `rec.error` before saving in onboarding, as `VoiceShortcut.svelte:39` does.
- C10: escalated. A throwaway Session test with the real `Shortcuts` proves it. In Hold mode a clean=true recording never runs. In Tap mode cleanup starts on C's release and stops on `mods(⌥)`. Both asserts failed. It carries `spec-change: yes` (P4, an unforeseen case), so it waits on the user together with C60.
- C11: guilty. Phase two proves it. In Tap mode with Dictate `Ctrl+Alt`: start → mods(⌃⌥) → `cancel` → mods(0) gives `Some(false)` and recorded=2, so a new dictation starts right after the cancel. Cited at shortcuts.rs:188-207 (`down` survives the cancel) and session.rs:130-138. No rebuttal. Next: clear `down` in Shortcuts on cancel, or ignore the next release. Prove it with the charge's test turned into a regression test.
- C12: guilty. Phase two proves both halves. (A) `on_event`: FlagsChanged(⌃⌥), then the release is dropped, then TapDisabledByTimeout → the tap is re-enabled but HELD stays 3, so nothing resyncs. (B) A Hold session with a 10 ms limit is still recording after 300 ms. The same gap existed for fn before this diff, but the diff widens it to modifier sets. No rebuttal. Next: on re-enable, read `CGEventSource::flags_state(HIDSystemState)` and send `Held`/`Fn` when they differ, with test (A) as the regression test.
- C20: escalated. Proved against the real beta.28 `voice.rs`: on a database this branch wrote, its `get` gives clean=None and clean2=Some("Alt+KeyC"), and every `set` fails with "Set the first Dictate with cleanup key before a second one." This is a compatibility charge, guilty at high tier, and it carries `spec-change: yes` (it would change AC7 and AC14). Either refuse a modifier-only `clean` while `clean2` is set, or the owner accepts the cost under *Out of scope*.

Remark from the judge: C10 and C60 are one defect and should get one decision.

Architecture debt: C31 filed as https://github.com/dhruvsaxena1998/myna/issues/507 (`needs-triage`, Architecture follow-ups).

Precedents: no guilty charge applied a precedent, so no hit counts change. None proposed.

## Retro

None.

- C30: skipped. A one-off duplicated predicate, not a pattern of how code is written here.
- C61: skipped. A missed error reset is a bug, not style.
