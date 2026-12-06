---
proved: 7/7
failing: []
---

7/7 proved. No failing rows. C2 is fixed: 31 passed with `TZ` unset, `Pacific/Kiritimati` and `Etc/GMT+12`.

## Round 2

Runs at 00:45 to 00:46 `IST` (`date +%Z`), inside 00:00 to 06:00 local.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `tests/history.spec.ts:28-30` | read: top-level `test.use({ timezoneId: "UTC" })` and one `test.beforeEach` calling `page.clock.setFixedTime("2026-06-15T12:00:00Z")`, before the first `test(`. In the pinned UTC page that is 12:00 local. Reverted both files → 3 red, restored → 31 green | pass |
| AC2 | `tests/traces.spec.ts:51-53` | read: the same two lines at top level, before the first `test(` | pass |
| AC3 | `git diff` of both files | read: each file adds 3 lines (a blank, `test.use`, `beforeEach`); no assertion changed, no test removed, skipped or `fixme` | pass |
| AC4 | `git diff --name-only` against the merge-base | read: nothing under `src/` or `src-tauri/`; `tests/coverage.ts`, `tests/tauri.ts`, `playwright.config.ts` unchanged | pass |
| AC5 | `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` | run at 00:45:34 (TZ unset), 00:45:46 (`Pacific/Kiritimati`), 00:45:56 (`Etc/GMT+12`) `IST`: 31 passed, 0 failed each. Bite: both files at the merge-base, 00:46:10 → 3 failed (`history.spec.ts:34`, `traces.spec.ts:76`, `traces.spec.ts:98`), 28 passed; restored, `git status` clean for `tests/` | pass |
| AC6 | `build.md` Round 2 *Gate* | read: `pnpm gate` UI tests row says 413 passed, 0 failed. Not re-run in full by Evidence | pass |
| AC7 | `docs/wiki/testing/coverage.md:87` | read: says both files run on a fixed clock (UTC zone, 2026-06-15 12:00 UTC, so 12:00 local in the page), why (failed between 00:00 and 06:00), and links `factory/453-.../spec.md`; the link target exists | pass |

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
