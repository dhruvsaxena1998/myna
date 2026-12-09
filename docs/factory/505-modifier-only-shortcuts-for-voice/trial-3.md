---
tier: high
blocking: [C200, C201]
charges:
  C200: guilty
  C201: guilty
  C220: guilty
  C221: guilty
  C230: guilty
  C231: guilty
  C232: escalated
---

## Verdict

High tier. Blocking: C200, C201. C232 is escalated to the owner (spec change). Trial 2's blocking charges C101, C102, C110, C111 and C112 are fixed.

- C200: `env()` reads `live` before `STARTING`, so for a moment a locked dictation can look stale while it records, and its lock is dropped.
- C201: no test pins that the side choices are disabled while the recorder listens.

Not blocking: C220, C221, C230, C231 (quality, guilty). AC84 to AC86 wait on the owner's keyboard checks. Round 3 was the last of `max_rounds` 3.

## Tier

High, as in trial 2: the diff still touches the event tap (`fnkey.rs`), the Permissions & signing row (`permissions.rs`) and stored settings (`voice.rs`). This round is a retrial (trial skill step 9): trial 2's blocking charges C101, C102, C110, C111 and C112, the owner's rulings Q38, Q39 and Q40, and the round 3 diff `0a8ba64..bb27d44`.

## Testimony

Author: the Oath in `build.md` *Round 3*. The fresh witness from trial 2 stands, because a retrial reruns steps 4 to 7 only.

## Charges

Phase one: architecture and ui filed charges. Correctness, ux, security, compatibility and standards filed none. Security's locked-screen and user-switching leads from trial 2 still need a real Mac.

### C200: `env()` reads `live` before `STARTING`, so for a moment a lock can look stale while its dictation records
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/fnkey.rs:156-158 (`env`) against :168-172 (`stream`'s thread); fnkey.rs:196 (`catch_up_app`)
- evidence: `env` loads `s.recording()` (`live`) first and `STARTING` second. The stream thread runs `act(Start)`, which sets `live`, and decrements `STARTING` only after that. A tap read of `live=false` just before the Start, followed by a read of `STARTING` just after the decrement, gives `recording=false` for a recording dictation. If that event's `decide` then sees `Press::Locked`, it drops the lock (the C110 block). `catch_up_app` builds `env(app)` before `catch_up` takes the Shortcuts lock, which leaves a similar gap. The effect: the dictation keeps recording, and only Esc or the next press ends it. Both windows are very small. This is by reading only, because `env` needs an `AppHandle`.
- experiment: swap the two loads (`STARTING` first, then `live`), or add a seam to `env` with a hook between the loads that runs a queued Start.
- phase two: by reading only, because there is no seam (`env` needs a real AppHandle). `session.rs:266` sets `live` inside `start`, and `fnkey.rs:171-174` decrements `STARTING` after `act` returns, while `env` loads `live` first and `STARTING` second. So `live=false` (Start queued), then the stream sets live and decrements, then the tap reads STARTING=0, gives recording=false while recording. All the atomics are SeqCst, so reading STARTING first closes the gap. `catch_up_app` has the same kind of gap. The claim holds by reading; it was not proved by running.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C201: "the side choices are disabled while the recorder listens" has no test
- prosecutor: evidence
- class: correctness
- where: src/lib/VoiceShortcut.svelte:150 (`disabled={recording !== null}`)
- evidence: mutation U30 removed the `disabled` attribute, and all 113 tests in voice, meeting, onboarding and dictation passed. Without it, a side pick while the recorder listens saves the old key with a new side, mid-recording. This is stated in build.md *Round 3*, not in an AC.
- experiment: in the C151 test, assert that the Option side radio "Left" is disabled after the recorder opens, then rerun U30.
- phase two: proved. Adding `expect(…Option side… radio Left).toBeDisabled()` to the C151 test: 1 passed at HEAD. With U30 (`disabled` removed at VoiceShortcut.svelte:150): `Expected: disabled Received: enabled`, 1 failed. No such test exists today.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C220: Every Shortcuts method now has two outputs, `send` and the returned `Vec<Do>`. Production reads only `send`, while most tests read only the return
- prosecutor: architecture
- class: quality
- where: src-tauri/src/shortcuts.rs:332-337, :347-370, :381-396; src-tauri/src/fnkey.rs:108-113, :116, :199, :218; src-tauri/src/lib.rs:717, 727, 744, 754, 1359; src-tauri/src/session.rs:1282-1285, :1306-1310
- evidence: no non-test caller reads a returned `Vec<Do>` (the oath: "kept for tests"). The shortcuts and fnkey tests assert on the return with `send` set to `Box::new(|_| {})`, so a path that builds `out` but leaves out `send` passes them. That is the C111 defect class. Only `a_commands_stop_never_overtakes_the_taps_start` covers `send`. `drive`'s doc still names the consumer thread.
- experiment: remove `out.iter().for_each(|d| (self.send)(*d));` from `sync_voice` (shortcuts.rs:367), then run `cargo test shortcuts:: fnkey::`. Only the one session test should fail.
- fix: return only what production reads, and have the test helpers build `Shortcuts` with a recording `send` and assert on it.
- phase two: proved. With `send` removed from `sync_voice`, `cargo test --lib -- shortcuts:: fnkey:: session::` gives 157 passed, 1 failed (`session::tests::a_commands_stop_never_overtakes_the_taps_start`). The full suite gives 682 passed, 1 failed, the same test.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C221: The pending-Start counter `STARTING`, behind the C110 stale-lock rule, is a process global in fnkey that only the running app reaches
- prosecutor: architecture
- class: quality
- where: src-tauri/src/fnkey.rs:154-180 (`env`, `STARTING`, `stream`)
- evidence: `stream` is the sink for the whole Shortcuts module but sits in the tap module. Its `static AtomicUsize` is added to `live` to make `Env.recording`. build.md *Not tested*: "`fnkey::stream`, `env` and `STARTING` run only in the app." C200 comes from that split.
- experiment: delete `|| STARTING.load(Ordering::SeqCst) > 0` in `env`, then run `cargo test`. Every test should still pass.
- fix: put the counter with the stream's owner, and expose `recording(live)` as a pure, tested function.
- phase two: proved. With `|| STARTING… > 0` removed from `env`, the full `cargo test` gives 683 passed, 0 failed.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C230: Every side row repeats the same description, "Pick which side's key counts."
- prosecutor: ui
- class: quality
- where: src/lib/VoiceShortcut.svelte, the `sides` snippet (`{@render desc("Pick which side's key counts.")}` inside `{#each sideKinds(...)}`)
- evidence: exhibits/settings-voice-sides-hyper-880-* and -640-*. A ⌃⌥⌘⇧ key shows the sentence on four rows in a row (eight with a second key). DESIGN.md:124 *Say a thing once*.
- experiment: screenshot /settings Listen, Hold mode, Dictate `Ctrl+Alt+Super+Shift` with a second key `Ctrl+Alt`, at 880px, and count the rows that show the sentence.
- phase two: proved. Listen, Hold, `Ctrl+Alt+Super+Shift` plus `Ctrl+Alt`, 880px: the sentence shows on 6 rows (4 + 2), light and dark. Exhibits settings-voice-sides-hyper-second-key-880-{light,dark}.png.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C231: At narrow widths the Input Monitoring warning row squeezes its text beside a 215px button
- prosecutor: ui
- class: quality
- where: src/lib/Permissions.svelte:66-72; design/tokens.css:301, :392 (a `.btn` row keeps `1fr auto` below 480px)
- evidence: exhibits/settings-listen-input-warning-*.png. At 880px the text already wraps to two lines. No exhibit shows 640px, where about 125px is left for the text.
- experiment: screenshot /settings Listen with `input: false`, Dictate `F5`, at 640px, light and dark. Measure the row's height and its number of text lines, and check that the button stays inside the list. Repeat on Meeting notes with a key set.
- phase two: proved. At 640px, `input: false`: the warning text is 122px wide and wraps to 5 lines, the row is 114px tall (about 60px for the others), and the button stays inside the list (600 against 616). Listen and Meeting notes are the same, light and dark. Exhibits settings-{listen,meeting}-input-warning-640-{light,dark}.png.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.

### C232: Two adjacent buttons with different labels do the same thing
- prosecutor: ui
- class: quality
- spec-change: yes (AC81 and AC88 each ask for their own button)
- where: src/lib/Permissions.svelte:63 ("Open System Settings", `ask("input")`) and :70 ("Open Input Monitoring Settings", `ask("input")`)
- evidence: exhibits/settings-listen-input-warning-*.png. DESIGN.md *Say a thing once*. The ux prosecutor saw the same and acquitted it under P4. A fix: the row drops its button while the warning shows.
- experiment: click each button on /settings Listen with `input: false` and record the `permission_ask` call. Expect `input` both times.
- phase two: proved. Clicking the row button and the warning button records `[{kind:"input"}]`, then `[{kind:"input"},{kind:"input"}]`.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 3* *Oath*) gives no test, output or code reference against it.


## Rulings

The judge's rulings, verbatim.

- C200: guilty. The prosecutor gives a concrete interleaving that follows cited lines. `env` loads `live` before `STARTING` (fnkey.rs:156-158). `session.rs:266` sets `live` inside `start`, and fnkey.rs:171-174 decrements `STARTING` only after `act` returns. So a tap can read `live=false`, then `STARTING=0`, and get `recording=false` while dictation records. A `Press::Locked` decide then drops the lock. There is no rebuttal. Next: load `STARTING` before `live` in `env`, close the same gap in `catch_up_app` (fnkey.rs:196), and add a seam with a hook between the loads, so a test runs a queued Start in that gap and fails before the fix.
- C201: guilty. Mutation U30 removed `disabled` at VoiceShortcut.svelte:150, and all 113 tests passed. With the proposed assertion added, the test passes at HEAD and fails under U30. Next: add the `toBeDisabled()` assertion on the Option side radio to the C151 test.
- C220: guilty. With `send` removed from `sync_voice`, only `session::tests::a_commands_stop_never_overtakes_the_taps_start` fails. No production caller reads the returned `Vec<Do>`. Quality, so it does not block. Next: return only what production reads, and give the test helpers a recording `send` to assert on.
- C221: guilty. With `|| STARTING… > 0` removed from `env`, `cargo test` gives 683 passed, 0 failed. Quality, so it does not block. Next: move the counter to the stream's owner and expose `recording(live)` as a pure, tested function.
- C230: guilty. The same sentence shows on 6 rows, against DESIGN.md:124 *Say a thing once*. Quality, so it does not block. Next: render the description once per sides group.
- C231: guilty. At 640px the warning text is 122px wide and wraps to 5 lines in a 114px row. Quality, so it does not block. Next: below 480px, stack the warning's button under its text.
- C232: escalated. It carries `spec-change: yes` (AC81 and AC88 each ask for their own button). Both buttons call `permission_ask` with `input`. The owner decides.

Remarks from the judge: C200 is the race that C221's missing test let through. One seam on `env` would let the fix for C200 also cover C221.

Architecture debt: none filed.

Precedents: none applied by a guilty charge; none proposed.

## Retro

None.

- C220, C221: skipped. They are about test seams, which design.md already covers.
- C230, C231: skipped. DESIGN.md already holds the rules.
