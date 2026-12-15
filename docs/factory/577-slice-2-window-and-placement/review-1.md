# Review, round 1 (slice 2a)

Tier: low (spec.md Risk). Verdict: **No blocking findings.** Follow-up: https://github.com/dhruvsaxena1998/myna/issues/594.

Frozen tests: 15 unchanged (`node scripts/frozen-tests.mjs`).

Rule matches: the changed lines match the window-size and page rows only; no thread, lock, command, event or stored data.

## Spec

No findings.

## Standards

- F1 (follow-up, R12, should): the 8-point margin is written in three CSS rules of `src/routes/pill/+page.svelte:240, 241, 244`. Filed as https://github.com/dhruvsaxena1998/myna/issues/594.

## Correctness

No findings.

## Manual checks

None of 2a's criteria is `[screenshot]`. Not verified by a builder (no screen): `pnpm tauri dev` at each Position, the meeting pill's Stop button, and a meeting pill drag (drag is out of 2a). Listed in the PR body for the owner.
