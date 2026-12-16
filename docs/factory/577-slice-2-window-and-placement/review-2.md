---
tier: high
blocking: []
findings:
  F1: follow-up
  F2: follow-up
  F3: follow-up
---

# Review, build round 1 (slice 2b)

This is the review of the slice 2b build (`## Round 1 (slice 2b)` in `build.md`). `review-1.md` is slice 2a's review.

## Verdict

Tier: high (concurrency rows of `risk.md`: `spawn` in `place_on`, the `PLACING` and `POLL` locks, the database locks in `lib.rs`).

No blocking findings.

Follow-ups F1 to F3 (three smells, none changes behaviour): https://github.com/dhruvsaxena1998/myna/issues/596

Open for the owner, not a finding: the correctness reviewer could not prove whether AppKit moves the window itself on a screen unplug before the screen-change block runs. If it does, a pill at its Position is clamped instead of placed again at its Position. The owner's two-screen and unplug hand check (A5, A11, A12) settles it.

## Frozen tests

`scripts/frozen-tests.mjs`: 14 frozen tests unchanged.

## Spec

No findings. The spec reviewer checked the reading criteria (AC22, AC23, AC26, AC35, AC36, AC43, AC45, AC49, AC50, AC52), the 14 test rows, and the trace from changed lines to `design.md` *Outputs*. Left for the owner: the eight `[after apply]` criteria (AC24, AC25, AC37, AC38, AC39, AC44, AC51, AC53) and the two-screen hand check of A5, A11 and A12. The spec reviewer did not check the README or wiki pages.

## Standards

### F1: on_screens checks for the main thread twice
- axis: standards
- where: src-tauri/src/pill.rs:125-130
- failure: `if MainThreadMarker::new().is_none() { return; }` is followed by `let Some(mtm) = MainThreadMarker::new() else { return };`. The first check does nothing. No behaviour change.
- impact: a reader thinks the first check guards something the second does not — developers reading the screen-change path, rarely.
- source: smell 2 (duplicated code)
- ruling: follow-up

### F2: The AXValue kinds are bare numbers
- axis: standards
- where: src-tauri/src/pill.rs:345-346 and `fn pair` at line 320
- failure: `pair(..., 1)` and `pair(..., 2)` pass bare `u32` values for `kAXValueCGPointType` and `kAXValueCGSizeType`. A swap makes `AXValueGetValue` return false and the pill falls back to the main screen.
- impact: a developer editing this code could swap them and miss it — rarely.
- source: smell 5 (primitive obsession)
- ruling: follow-up

### F3: lib.rs reads the look and places the pill the same way in two places
- axis: standards
- where: src-tauri/src/lib.rs:1100-1103 and lib.rs:1913-1916
- failure: both sites read the look under the database lock, then place with `look.place…`. Only the `Which` differs. A change to how the saved Position is read must be made twice.
- impact: a future change to the read is made in one place and missed in the other — rarely.
- source: smell 2 (duplicated code)
- ruling: follow-up

## Correctness

No findings. The correctness reviewer checked the lock order (no lock held across another; the database guards dropped before `place_on`), thread use (the read runs off the main thread with a 0.1 s timeout on each element), the coordinate math (`flip`, `pick`, `screen_of`, `clamp`), and the screen-change paths. Its one open point is the unplug order above, which it could not prove from the code.

## Manual checks

None from the review. The `[screenshot]` and `[after apply]` criteria are the owner's checks listed under Spec; they wait for the owner.
