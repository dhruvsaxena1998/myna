---
tier: high
blocking: []
findings:
  F4: follow-up
---

## Verdict

Tier high, as round 1 (*Concurrency*, *IPC*). No blocking findings. Round 1's F3 is fixed.

Follow-ups: https://github.com/dhruvsaxena1998/myna/issues/582 (F4 added).

## Frozen tests

`node scripts/frozen-tests.mjs . docs/factory/517-rebuild-the-pill-two-styles/`: `18 frozen tests unchanged`.

## Spec

No findings. AC43 holds: the views read back are in rect order, a shrink drops only the extra views and a grow adds only the missing ones (traced for make, repeat, shrink and grow). F3 is fixed for the reason it gave; that the real glass stays still is part of AC45 at the apply. Every changed line traces to AC43 and F3. No README or wiki change is needed.

## Standards

R5, R7 and R10 apply and hold.

### F4: The test checks a copy of `glass`'s keep, drop and add logic, not `glass` itself

- axis: standards
- where: src-tauri/src/look.rs:202-214, against look.rs:154-171
- failure: `glass_call` in the test rewrites the drain and the insert from `glass`, so a `glass` that stopped calling `in_rect_order` would still pass `a_glass_view_stays_behind_its_rect_from_call_to_call`.
- impact: a later regression in the view order goes uncaught by `cargo test` — the builder — rare
- source: smells.md #2
- ruling: follow-up. AppKit's calls can't run without a window (build.md, Round 2); a pure plan function both could call would close it.

## Correctness

No findings. The order holds by induction over make, same count, shrink and grow; other subviews are filtered out by the `NSGlassEffectView` downcast, which keeps relative order. `cargo test --lib look::tests`: 10 passed, the new test included. Not run on a real window: that a view added `Below` with no sibling goes to `subviews[0]` is Apple's documented behaviour.

## Manual checks

None. AC45 and AC46 are `[after apply]`.
