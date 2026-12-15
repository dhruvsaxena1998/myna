---
tier: high
blocking: []
findings: {}
---

## Verdict

Tier: **high**, as in rounds 1 and 2. No blocking findings.

Round 3 (`63cf59b2..a6076b89`) fixes F6 and F7 of `review-2.md`, and builds Q29's icon in the same pass (Q30). The diff is 15 lines of CSS and markup in `src/lib/Pill.svelte`, four new tests in `tests/pill-buttons.spec.ts`, Q29's edits to three frozen tests, one wiki line and two screenshots. The foreman reviewed it by reading the whole diff, in proportion to its size, and started no reviewer agents.

Follow-ups: none new; #588 still holds round 1's.

## Frozen tests

The owner let the builder change the frozen tests that name the chip, for Q29 only (Q30). Each change is listed in `build.md` Round 3, and the foreman checked each one against the diff:

- `tests/calls.spec.ts`: the locator is the icon (`role="img"`, "Sends audio off this Mac"), and the check is `toBeVisible()` in place of the text "Off Mac".
- `tests/pill-states.spec.ts`: the same locator, and the text assert is gone.
- `tests/pill-glass-contrast.spec.ts`: the chip's 4.5:1 floor is gone, and the icon is held to 3:1.

No other frozen line changed. The tests are frozen again at `a6076b89`.

## Spec

F7 and Q29 are met. Both Transcribe rows show the cloud icon of `HostPill`, centred, with the name and tooltip "Sends audio off this Mac". The button text sits on one baseline, as the new tests and the retaken `exhibits/pill-{capsule,wave}-meeting-dark.png` show. `spec.md` and `context.md` still say "chip" in places; Q29 overrides them.

## Standards

No finding. The new rule `.b.danger, .b.danger:hover:not(:disabled)` keeps one value. `.off` reuses `HostPill` in place of a second copy of the icon.

## Correctness

No finding.

- F6: Stop? keeps `#ff453a` while hovered, tested in both styles.
- `1lh` needs Safari 16.4 or later, and the app's minimum, macOS 14.2, has it.
- A first UI run split ", default" from the button's name when `.b` was `inline-flex`. The builder reverted that, and the full run passed with 576 tests.

## Manual checks

- AC19: the dictation sheet signed off by the owner; the meeting sheet, retaken in round 3, waits for the owner.
- AC20: the dictation sheet signed off by the owner; the meeting sheet, retaken in round 3, waits for the owner.
- AC53: signed off by the owner.
