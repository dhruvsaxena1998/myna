---
tier: high
blocking: [C401, C402, C411]
charges:
  C400: guilty
  C401: guilty
  C402: guilty
  C403: escalated
  C430: escalated
  C431: escalated
  C432: escalated
  C433: escalated
  C434: guilty
  C420: guilty
  C421: guilty
  C422: guilty
  C423: guilty
  C424: guilty
  C410: escalated
  C411: guilty
  C450: escalated
---

## Verdict

High tier. Blocking: C401, C402, C411. C403, C410, C430, C431, C432, C433 and C450 are escalated to the owner (spec changes). The owner's Q43, Q44 and Q45 are built as ruled, and trial 4's C300 and C320 are fixed.

- C401: no test pins that a quick tap is dropped when another voice key's press comes before the tick.
- C402: AC62's test can't see whether turning the lock off saves double-tap only as off.
- C411: onboarding still reads `voice.mode`, so a stored `tap` gets "press it again", which drops the dictation.

Not blocking: C400, C420, C421, C422, C423, C424 and C434 (quality, guilty).

## Tier

High: the diff changes the shortcut processor (`hotkey.rs`, `shortcuts.rs`), how a stored setting (`voice_mode`) is read, and the recorder. This round reviews the owner's spec changes Q43, Q44 and Q45 and the fixes for C300 and C320, on the round 5 diff `ac9c999..dff348e`.

## Testimony

Author: the Oath in `build.md` *Round 5*. The fresh witness from trial 2 stands for the code this round doesn't change.

## Charges

Phase one: correctness, architecture, ui and ux filed charges. Security, compatibility and standards filed none; their two leads went to correctness (C411) and architecture (C424).

### C400: The C300 loop test hangs `cargo test` instead of failing when the tick or the drop breaks
- prosecutor: evidence
- class: quality
- where: src-tauri/src/shortcuts.rs:904 and :918 (`while s.step(&rx, &act, &|| …) && ran.lock().unwrap().len() < 2 {}`)
- evidence: the sender lives inside `s`, so `step` never sees Disconnected, and if the second answer never comes the loop spins forever. Mutations H5 (window ×10), S2 (`tick` sends nothing) and S6 (`step` doesn't tick) hung the suite at 150 s ("has been running for over 60 seconds"). AGENTS.md *Tests*: a hang is a bug.
- experiment: apply S6 (delete `self.tick(now());` in `step`) and run `cargo test --lib`. Expect a hang instead of a failure.
- fix: bound the loop (at most N steps, or a deadline), then assert on `ran`.
- phase two: run in phase zero: mutations H5, S2 and S6 hung the suite at 150 s.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C401: A quick tap dropped by another voice key's press (before the stream's tick) has no test
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/shortcuts.rs:281 (`matches!(o, Out::Discard | Out::Drop)`)
- evidence: S8 drops `Out::Drop` from that check, and all 688 tests pass. In that case, ⌥ tapped, then ⌃D pressed 0.42 s later (window over, tick not yet run), marks ⌃D dirty and lets D reach the app instead of answering `[Drop, Start{clean}]`. Today the code is right: a throwaway assertion `press(0.42, D, ⌃) == ([Drop, CLEAN], true)` passes, but it isn't kept.
- experiment: apply S8 and run `cargo test --lib`. Expect 688 passed.
- fix: add that assertion to `the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then`.
- phase two: run in phase zero: S8 survived, 688 passed.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C402: AC62's test can't see whether turning the lock off saves double-tap only as off
- prosecutor: evidence
- class: correctness
- where: tests/voice.spec.ts:684 against src/lib/VoiceShortcut.svelte (lock switch `onchange`)
- evidence: the test starts with `double_tap_only` unset, so it checks `false` trivially. U5 (`e.currentTarget.checked && !!voice.double_tap_only` → `!!voice.double_tap_only`) gives 108 passed, 0 failed. The backend still forces it off on save (AC68), so no harm to users today. AC62 is failing in the matrix.
- experiment: apply U5 and run `tests/voice.spec.ts`. Expect "AC62" to pass.
- fix: open the page with `double_tap_only: true` in the fake, then assert that the save has `false`.
- phase two: run in phase zero: U5 survived, 108 passed. AC62 is failing in the matrix.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C403: With "Ignore presses shorter than" at 0.0 s, the double-tap lock can never happen, and the switch still shows on
- prosecutor: evidence
- class: quality
- where: src-tauri/src/hotkey.rs:236 (`if now - start >= self.min { … Stop }`); src/lib/VoiceShortcut.svelte:58 (`SECONDS` starts at 0)
- evidence: a throwaway test with `min_key_ms: 0` and ⌥ double-tapped at 0/0.1/0.2/0.3 answered `[Start, Stop, Start, Stop]`, against the expected `[Start, Lock]`. This follows from Q44 (the quick tap is the minimum key time), but Settings offers 0.0 s next to an enabled lock that then does nothing.
- experiment: the assertion `lock(&of(&Voice{min_key_ms:0,..}),0.0,m(&[ALT])) == [START, Do::Lock]` fails as above.
- fix: start the options at 0.1 s, or have the lock row say it needs a minimum above 0.
- phase two: run in phase zero: with `min_key_ms: 0`, a double tap answered `[Start, Stop, Start, Stop]`.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C430: A recorded side can't be seen: right ⌥ and an older "either side" ⌥ show the same keycap
- prosecutor: ux
- class: quality
- where: src/lib/shortcut.ts:21-22 (`keycaps` drops the side); src/lib/ShortcutButton.svelte:9-12 (side only in `aria-label`, no `title`); exhibits settings-voice-right-option-*
- evidence: Q43 removed the Sides rows, the only visible place that showed a side. A user can't check what the recorder saved, so the owner's own checklist item ("press right ⌥ alone: the key saves") can't be confirmed on screen. Only a screen reader hears "Right Option" (AC59). AC50 and AC58 pin the ⌥ glyph (P4 for the glyph).
- experiment: open Listen with `key: "RAlt"`, then `key: "Alt"`. The screenshots are identical.
- fix: `title={spoken(key)}` on the ShortcutButton, or a small left or right label in the kbd.
- phase two: proved. RAlt gives `text="⌥" label=Dictate shortcut: Right Option title=null`. Alt gives `text="⌥" label=Dictate shortcut: Option title=null`. The screenshots are byte-identical.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C431: "Ignore presses shorter than" no longer ignores anything
- prosecutor: ux
- class: quality
- where: src/lib/VoiceShortcut.svelte:448 (label); spec.md:50
- evidence: since Q44, a shorter press starts at once with a sound and the Listening pill, then is dropped with "Didn't hear anything". The label promises the opposite. No AC fixes the wording and no Q chose it, so P4 does not apply.
- fix: rename it to the quick-tap meaning (for example "Count as a tap under"), with a matching description.
- phase two: no experiment requested. By reading, VoiceShortcut.svelte:448 has the label.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C432: With the lock off, the description still says "unless you tap again to lock"
- prosecutor: ui
- class: quality
- where: src/lib/VoiceShortcut.svelte:448; exhibits settings-voice-lock-off-*
- evidence: with the lock off, a quick release is dropped at once (AC34, H9), and a second tap does not lock.
- fix: `desc(lock ? "A quicker tap adds nothing, unless you tap again to lock." : "A quicker tap adds nothing.")`.
- phase two: proved by reading: VoiceShortcut.svelte:110 always shows the lock wording, with no dependence on `lock`.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C433: With the minimum set high, a press where the user talked ends in "Didn't hear anything / Hold the keys while you talk"
- prosecutor: ux
- class: quality
- where: src-tauri/src/session.rs:79 (`Do::Drop` → that pill); src/lib/VoiceShortcut.svelte:58 (`SECONDS` up to 2.0 s)
- evidence: holding ⌥ for 1.5 s while speaking, with the minimum at 2.0 s, is a Drop. The pill says nothing was heard and to hold the keys, which the user did, and it is the same text as a real empty transcript. Q44 covers the title (P4) but was written about a 0.2 s tap.
- fix: a Drop hint that names the cause ("Hold longer than <min> s, or tap twice to lock"), or cap `SECONDS` at about 0.5 s.
- phase two: no experiment requested. By reading, session.rs:79 maps `Do::Drop` to that pill, and `SECONDS` goes to 2.0.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C434: The wiki uses "drops" for a discard, but the glossary gives Drop another meaning
- prosecutor: ux
- class: quality
- where: docs/wiki/product/stories/04-dictation.md:34
- evidence: in context.md's glossary, a drop shows "Didn't hear anything" and a discard hides the pill (context.md:55-60, AC48). Line 34 says ⌥E "drops the dictation silently", where the behaviour is a discard.
- fix: "…ends the dictation silently and hides the pill".
- phase two: no experiment requested. By reading, wiki line 34 says "drops" for a discard.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C420: The session tests still set a stored mode that nothing reads, so `session("tap")` looks like it tests Tap mode
- prosecutor: architecture
- class: quality
- where: src-tauri/src/session.rs:693-702 (`session(mode)`, `session_timed`), callers :778, :800, :1030, :1047, :1052, :1104, :1158, :1177, :1202, and the comment at :865
- evidence: after Q45 nothing outside `voice.rs` reads `Voice.mode`. What a test checks is set by the `tap: bool` it gives `press` and `dictate`, or by calling `toggle`. Loops like `for mode in ["hold", "tap"]` suggest two stored modes.
- experiment: delete the `v.mode = …; voice::set(…)` lines in `session_timed` and run `cargo test --lib session`. Every test should pass.
- fix: drop the `mode` parameter and rename the loops' variable.
- phase two: proved. With the stored mode ignored in `session_timed`, `cargo test --lib session` gives 122 passed, 0 failed.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C421: `modsOnly` is dead after the side rows went, and the recorder writes the same check again inline
- prosecutor: architecture
- class: quality
- where: src/lib/shortcut.ts:29; src/lib/recorder.svelte.ts:110
- evidence: `git grep modsOnly` finds only its definition. This job added it, and its one caller (`sideKinds`) was removed this round. `#pick` repeats the check against `ORDER`.
- experiment: `git grep -n modsOnly -- src tests` gives one line.
- fix: delete it, or use it in `#pick`.
- phase two: proved. `git grep -n modsOnly -- src tests` gives one line, the definition. recorder.svelte.ts:111 repeats the check inline.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C422: design.md no longer matches the code in several places
- prosecutor: architecture
- class: quality
- where: design.md lines 23, 42, 44, 54, 75/103, 117, 141, 161
- evidence: L42 lists three states and four outputs, but the code has `Tapped` and `Out::Drop`. L44 keeps the tick out of hotkey.rs, but `Processor::tick` is in hotkey.rs:173. L54 says a click in `Tapped` resets dirty, but the code resets clean (the better choice). L75/L103 say the loop ticks after 50 ms with no answer, but it ticks on every turn. L23, L117 and L161 still speak of modes. L141's lock description differs from the UI.
- experiment: read the cited lines against hotkey.rs:85-260 and shortcuts.rs:363-391.
- fix: update those lines.
- phase two: proved by reading. Each cited line differs from hotkey.rs and shortcuts.rs as stated.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C423: The stream's thread sleep-polls for the managed `Shortcuts`, because the loop is spawned before the module exists
- prosecutor: architecture
- class: quality
- where: src-tauri/src/fnkey.rs:167-174 (`None => sleep(10 ms)`), with src-tauri/src/lib.rs:1715
- evidence: the 10 ms poll only bridges the build order. If `Shortcuts` were never managed, the thread would wake every 10 ms forever (Oath item 3). No test reaches it.
- fix: start the loop after `manage` (`stream` returns `(send, rx)`, and lib.rs spawns `while sh.step(&rx, …) {}`).
- phase two: no experiment requested. By reading, fnkey.rs:167-174 sleep-polls every 10 ms.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C424: The stream's loop wakes 20 times a second for the whole life of the app and takes the Shortcuts lock each time, though a tick only matters during a quick tap's 0.3 s window
- prosecutor: architecture
- class: quality
- where: src-tauri/src/shortcuts.rs:385-391 (`step`: `recv_timeout(50 ms)`, then `self.tick(now())`), :364-366 (`tick` locks before it checks `active`); src-tauri/src/fnkey.rs:174
- evidence: by reading. With voice typing idle, the loop still wakes every 50 ms and locks the Mutex that the tap callback takes on every key system-wide. The hold is microseconds, but the constant wakeups in a menu bar app work against timer coalescing. Oath item 2 weighed lag, not idle cost.
- experiment: not run. Count the stream thread's wakeups with the app idle (`sample <pid>` or Instruments).
- fix: block on `rx.recv()` when nothing is `Tapped`, and use `recv_timeout(at + DOUBLE_TAP - now)` when a processor is `Tapped`.
- phase two: proved in a harness only: an idle module run through `step` for 2 s ticked 38 times (about 19 a second), each tick taking the lock. Not measured in the real app.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C410: A quick ⌥ tap followed within 0.3 s by another voice key that shares its modifiers (⌥D cleanup, or meeting notes on ⌥M) locks the first dictation, and the second shortcut never starts
- prosecutor: correctness
- class: correctness
- spec-change: yes (Q44 says a second press locks; the owner did not consider a second press that starts a different shortcut)
- where: src-tauri/src/hotkey.rs:215 (`State::Tapped(_) => Lock` in `matching`), with src-tauri/src/shortcuts.rs `decide`, the `(_, Some(i))` branch (only the active slot sees events)
- evidence: Dictate `Alt`, cleanup `Alt+KeyD`. ⌥ at 0.0 (Start), let go at 0.1 (Tapped). At 0.2 the user presses ⌥ to start ⌥D: slot 0 answers `Lock`. At 0.25 D arrives: slot 0 is `Locked`, `nonmatching` returns `[]`, and slot 1 never sees it. D is not consumed, so ∂ reaches the app, and the Dictate dictation stays locked. Before this round, D within 0.3 s discarded the hold and `feed_all` started ⌥D (Q20/AC38). A meeting key of ⌥+letter has the same problem. Hex locks at the second release, so in Hex the D would discard.
- experiment: `with(&voice(true, "Alt", None, Some("Alt+KeyD"), None), &notes(false, ""))`, then Flags ⌥ at 0.0, none at 0.1, ⌥ at 0.2 (REC), Press D with ⌥ at 0.25 (REC). Expect `([Discard, Start{clean: true}], true)`.
- fix: lock at the second press only when no other key starts with the same modifiers, otherwise at its release (Hex's place), or ask the owner.
- phase two: proved for ⌥D: `a=([Start],false) b=([],false) c=([Lock],false) d=([],false)`, against the expected `([Discard, Start{clean:true}], true)`. The meeting-key variant is C450.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C411: Onboarding still reads `voice.mode`, so a user with `tap` stored is told to press the key, talk, then press it again, which now drops the dictation
- prosecutor: correctness
- class: correctness
- where: src/routes/onboarding/+page.svelte:149 and :167; src-tauri/src/voice.rs:103 (doc comment "nothing in this build reads it", which is false)
- evidence: with `voice_mode = tap`, the Try-it step says "press your key, say …, then press it again". Following it, the quick release enters `Tapped`, the tick answers `Drop` 0.3 s later, and the press "again" starts a new dictation. The phrase never pastes, which contradicts Q45. The file is not in the diff.
- experiment: a Playwright onboarding test with the fake's `voice.mode: "tap"`. Expect "hold your key … then let go".
- fix: drop both ternaries and always use the Hold wording.
- phase two: proved. Onboarding with a stored `tap` shows "Click the box, press your key, say …, then press it again."
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.

### C450: A quick ⌥ tap followed within 0.3 s by the meeting key ⌥M locks a dictation and starts meeting notes at once
- prosecutor: evidence
- class: correctness
- spec-change: yes (the same question as C410)
- where: src-tauri/src/hotkey.rs:215 (`State::Tapped(_) => Lock`), with the meeting key handled apart from the active voice slot in shortcuts.rs `decide`
- evidence: `zz_c410_meeting`: ⌥ at 0.0 answers `[Start]`, none at 0.1 answers `[]`, ⌥ at 0.2 answers `[Lock]`, and M with ⌥ at 0.25 answers `([ToggleMeeting], true)`. The user wanted meeting notes, but also gets a locked Dictate recording that only a third tap or Esc ends, and its text pastes later.
- fix: as C410.
- phase two: filed in phase two with its own experiment (above).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 5* *Oath*) gives no test, output or code reference against it.


## Rulings

The judge's rulings, verbatim.

- C400: guilty. Mutations H5, S2 and S6 hung `cargo test` for 150 s, because the loops at shortcuts.rs:904 and :918 have no bound. Next: limit the loop to N steps or a deadline, then assert on `ran`, and prove it by rerunning S6 and getting a failure instead of a hang.
- C401: guilty. Mutation S8 survived with all 688 tests passing, so nothing tests the `Out::Drop` check at shortcuts.rs:281. Next: keep the assertion `press(0.42, D, ⌃) == ([Drop, CLEAN], true)` in `the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then`.
- C402: guilty. Mutation U5 survived with 108 passing, and AC62 is failing in the matrix. Next: start the fake with `double_tap_only: true` and assert that the save sends `false`.
- C403: escalated (spec-change). With `min_key_ms: 0` the lock can never happen. Both fixes change what Settings shows, so the owner picks. Quality; doesn't block.
- C430: escalated (spec-change). Right ⌥ and either-side ⌥ give byte-identical screenshots. Showing the side changes the UI. Doesn't block.
- C431: escalated (spec-change). The label "Ignore presses shorter than" is wrong since Q44. Renaming is a UI copy change. Doesn't block.
- C432: escalated (spec-change). The lock wording shows even with the lock off. The conditional `desc` is visible copy. Doesn't block.
- C433: escalated (spec-change). A 1.5 s spoken press with the minimum at 2.0 s gets "Didn't hear anything". Both fixes change what the user sees. Doesn't block.
- C434: guilty. Wiki line 34 calls a discard a "drop". Next: "…ends the dictation silently and hides the pill". Quality, but fix it this round (a wrong wiki page blocks a trial).
- C420: guilty. With the stored mode ignored, all 122 session tests pass. Next: drop the `mode` parameter. Doesn't block.
- C421: guilty. `modsOnly` is dead and repeated inline. Next: delete it or use it in `#pick`. Doesn't block.
- C422: guilty. design.md lines 23, 42, 44, 54, 75/103, 117, 141 and 161 differ from the code. Next: update them. Doesn't block.
- C423: guilty. fnkey.rs:167-174 sleep-polls until `Shortcuts` is managed. Next: spawn the loop in lib.rs after `manage`. Doesn't block.
- C424: guilty. An idle module ticks about 19 times a second, taking the lock each time (harness only). Next: block on `rx.recv()` while nothing is `Tapped`, and use a deadline `recv_timeout` while one is. Doesn't block.
- C410: escalated (spec-change). ⌥ tapped then ⌥D within 0.3 s gave `[Start],[],[Lock],[]` against the expected `([Discard, Start{clean:true}], true)`. Q44 never considered a second press that starts a different shortcut. The owner chooses.
- C411: guilty. With `tap` stored, onboarding shows "…then press it again", which contradicts Q45. Next: remove both ternaries at onboarding/+page.svelte:149 and :167, add a Playwright test with `voice.mode: "tap"`, and fix the voice.rs:103 doc comment.
- C450: escalated (spec-change). ⌥ tap, ⌥, then ⌥M gave `[Start],[],[Lock],([ToggleMeeting],true)`. The same owner question as C410.

Remarks from the judge: C403, C430, C431, C432 and C433 are UI and copy questions that don't block, so they could go to the owner as one batch. C410 and C450 are one decision.

Architecture debt: none filed.

Precedents: none applied by a guilty charge; none proposed.

## Retro

None.

- C420, C421, C422, C423, C424: skipped. Leftovers of a removed feature and design notes; design.md and the existing rules cover them.
- C434: skipped. Wording against the glossary, which AGENTS.md already requires.
