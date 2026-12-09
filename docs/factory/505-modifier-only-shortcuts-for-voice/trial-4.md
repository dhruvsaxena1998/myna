---
tier: high
blocking: []
charges:
  C300: guilty
  C320: unproven
---

## Verdict

High tier. No blocking charges. Trial 3's blocking charges C200 and C201 are fixed, as are Q41, C220, C221 (except the part named in C300), C230 and C231. C300 and C320 are quality and don't block. AC84 to AC86 wait on the owner's keyboard checks.

## Tier

High, as in trials 2 and 3: the diff still touches the event tap (`fnkey.rs`) and the permission UI. This round is a retrial (trial skill step 9) of trial 3's blocking charges C200 and C201, the owner's ruling Q41, and the quality fixes C220, C221, C230 and C231, on the round 4 diff `8366527..3374462`.

## Testimony

Author: the Oath in `build.md` *Round 4*. The fresh witness from trial 2 stands.

## Charges

Phase one: only architecture filed a charge (C320). Correctness, ui, ux, security, compatibility and standards filed none. Evidence filed C300.

### C300: The Starts count's decrement, which the stale-lock rule needs in production, is still reached only by the running app
- prosecutor: evidence
- class: quality
- where: src-tauri/src/fnkey.rs:166-175 (`stream`'s thread: `if let Some(sh) = app.try_state::<Shortcuts>() { sh.ran(d); }`)
- evidence: deleting `sh.ran(d);` from `stream` gives `cargo test --lib`: 685 passed, 0 failed. Without it `starting` never goes back down, `recording(live, starting)` stays true, and the C110 stale-lock rule stops working. The tests call `ran` only through `Rec::took`. build.md *Round 4* *Not tested* says so.
- experiment: delete `sh.ran(d);` in `fnkey::stream`, run `cargo test`, and expect every test to pass.
- fix: have `Shortcuts` own the reading loop (a method taking the receiver and an `act` closure that calls `ran` itself), so a test can drive it with a fake `act`.
- phase two: Evidence ran it in phase zero: with `sh.ran(d);` deleted, `cargo test --lib` gives 685 passed, 0 failed.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 4* *Oath*) gives no test, output or code reference against it.

### C320: The C111/C130 ordering test still hand-rolls its own recording `send` next to the new `Rec` helper, so the same test fake exists twice
- prosecutor: architecture
- class: quality
- where: src-tauri/src/session.rs:1286-1288 against src-tauri/src/shortcuts.rs `tests::Rec` / `with`
- evidence: `a_commands_stop_never_overtakes_the_taps_start` builds its own queue fake, while `keys` in the same file uses `Rec`. The hand-made one never calls `ran`, so `starting` stays above 0 for the whole test: the two fakes have already drifted. The test's result doesn't change, because it involves no lock.
- experiment: replace the queue with `crate::shortcuts::tests::with(&v, &n)` and `sh.took()`, then run the test. It should still pass.
- fix: use `Rec` there.
- phase two: not run. Phase one filed only this quality charge, and quality never blocks, so no Evidence run was started for it. Its claim, two fakes for one thing, stands by reading.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 4* *Oath*) gives no test, output or code reference against it.


## Rulings

The judge's rulings, verbatim.

- C300: guilty. Evidence ran the experiment: with `sh.ran(d);` deleted from `fnkey::stream` (src-tauri/src/fnkey.rs:166-175), `cargo test --lib` gives 685 passed, 0 failed. So no test covers the decrement the C110 stale-lock rule depends on. There was no rebuttal. Next: move the reading loop into `Shortcuts` (a method that takes the receiver and an `act` closure and calls `ran` itself), then add a test that fails when `ran` is removed. Class is quality, so it doesn't block.
- C320: unproven. The duplicate-fake claim at src-tauri/src/session.rs:1286-1288 is backed only by reading. No Evidence run was made. There was no rebuttal. Next: swap in `crate::shortcuts::tests::with(&v, &n)` and `sh.took()`, and run the test, which should still pass. Class is quality, so it never blocks.

Architecture debt: none filed.

Precedents: none applied by a guilty charge; none proposed.

## Retro

None.

- C300: skipped. It is about a test seam, which design.md already covers.
