---
proved: 7/7
failing: []
---

7/7 proved. No failing rows.

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `tests/history.spec.ts:28` | read: one top-level `test.beforeEach` calling `page.clock.setFixedTime("2026-06-15T12:00:00")`, before the first `test(`. Reverted → 3 red, restored → 31 green | pass |
| AC2 | `tests/traces.spec.ts:51` | read: same line at top level, before the first `test(` | pass |
| AC3 | `git diff` of both files | read: the diff adds only the two `beforeEach` lines, no assertion removed, no test skipped or `fixme` | pass |
| AC4 | `git diff --stat` | read: the diff touches `tests/history.spec.ts`, `tests/traces.spec.ts`, `docs/wiki/testing/coverage.md` and the pack; nothing under `src/` or `src-tauri/`, and `tests/coverage.ts`, `tests/tauri.ts`, `playwright.config.ts` unchanged | pass |
| AC5 | `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` | run at 00:33:48 local (inside 00:00-06:00): 31 passed, 0 failed. Bite: both files reverted to the merge-base at 00:34 → 3 failed (`history.spec.ts:34`, `traces.spec.ts:76`, `traces.spec.ts:98`), 28 passed; restored | pass |
| AC6 | `build.md` Round 1 *Gate* | read: `pnpm gate` UI tests row says 413 passed, 0 failed. Not re-run in full by Evidence | pass |
| AC7 | `docs/wiki/testing/coverage.md:87` | read: says both files run on a fixed clock, 2026-06-15 12:00 local, why (failed between 00:00 and 06:00), and links `factory/453-.../spec.md` | pass |
