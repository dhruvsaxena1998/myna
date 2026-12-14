---
tier: high
blocking: [F3]
findings:
  F1: follow-up
  F2: follow-up
  F3: blocking
---

## Verdict

Tier high: the *Concurrency* row (new `Mutex` statics `POLL` and `LOOK` and their `.lock()` in `src-tauri/src/pill.rs`, the db lock moved in `src-tauri/src/lib.rs` setup); the *IPC* row also matches (the new `pill_frame` command).

Blocking: F3.

- F3: a reused glass view moves to a different element on the frame after the views are made, so a shown glass hides and fades back in once.

Follow-ups: https://github.com/dhruvsaxena1998/myna/issues/582 (F1, F2).

## Frozen tests

`node scripts/frozen-tests.mjs . docs/factory/517-rebuild-the-pill-two-styles/`: `18 frozen tests unchanged`.

The one test-support change since the freeze is in `tests/tauri.ts`: `pill_hit` left the default answers, as AC44 asks. The builder made it with `sed` after the Claude Code permission check refused the same edit; the owner was asked to rule on it.

## Spec

No findings. Each `[test]` criterion has its test and the gate ran it; AC42, AC43, AC44, AC59, AC60, AC61, AC72 and AC73 hold by reading; every changed line traces to a criterion; the wiki pages and ADR 0008 are there; `README.md` needs no change. AC45 and AC46 wait for the apply.

## Standards

No changed line breaks a rule (R1, R2, R4 must; R5, R6, R7, R9 should; R8 and R12 don't apply).

### F1: The new tests separate an old comment from its test

- axis: standards
- where: src-tauri/src/pill.rs:251
- failure: the comment `// Job 518, AC47: …` now sits above the AC39 test, not above `the_pill_payloads_add_the_id_and_the_lines`.
- impact: the trail from a criterion to its test points at the wrong test — the builder — normal use
- source: none (fit)
- ruling: follow-up

### F2: The choice between glass and tint is written twice

- axis: standards
- where: src-tauri/src/pill.rs:276-278, src-tauri/src/lib.rs:552
- failure: `pill_frame` and `glass_set` both choose `if glass_on(l) { glass } else { vec![] }` and `look::tint(l)`; a change in one place only makes the pill and Settings disagree.
- impact: the pill and Settings show the glass by different rules — the builder — rare
- source: smells.md #2
- ruling: follow-up (AC44 keeps `glass_set` unchanged in this job)

## Correctness

No failure in the poll (one poll at a time under the `POLL` lock; a clear and set before the next pass keeps it; the last pass gives the mouse back, AC73), the locks (the db guard is released before `remember` takes `LOOK`; `pill_frame` never touches the db; the poll thread never blocks on the main thread) or the reporter (an empty `hits` frame is sent when the pill goes; a new look forces a send). A stale empty snapshot from an ending poll can stop the window taking the mouse for at most one pass, 40 ms, after a new poll starts: dropped, no visible failure. `cargo test --lib pill::`: 7 passed.

### F3: A reused glass view moves to a different element on the frame after the views are made

- axis: correctness
- where: src-tauri/src/look.rs:147-161, 165
- failure: each new view is added with `addSubview_positioned_relativeTo(.., Below, None)`, which puts it first in `view.subviews()`. In the call that makes v0, v1 and v2, `have` is [v0, v1, v2], so rect 0 gets v0 and rect 2 gets v2. On the next call `have` is read back from `subviews()` as [v2, v1, v0], so rect 0 gets v2 and rect 2 gets v0. `setHidden(!g.shown)` acts at once, and a view newly shown is at alpha 0 and fades in over 0.18 s. Example: the user turns Liquid Glass on while a meeting pill shows; the next frame hides the meeting pill's glass and fades it back in. It breaks design.md's rule that a glass view never changes which element it is behind (AC43).
- impact: the glass behind the pill blinks once — the user — rare (the first frame after the glass is turned on while a pill shows)
- source: AC43, design.md
- ruling: blocking. The cited lines do what the finding says: `Below` with `None` inserts at the back of the list, and `have` is read from `subviews()` each call.

## Manual checks

None. AC45 and AC46 are `[after apply]`.
