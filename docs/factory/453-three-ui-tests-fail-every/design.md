# Design

Two lines of test code, one per file, a run in the night window, and one wiki line. The criteria are in [`spec.md`](spec.md).

## Outputs

| File | Change |
|---|---|
| `tests/history.spec.ts` | A top-level `test.beforeEach` that fixes the page's clock. |
| `tests/traces.spec.ts` | The same `test.beforeEach`. |
| `docs/wiki/testing/coverage.md` | One line under `## UI` on the fixed clock (AC7). |
| `docs/factory/453-three-ui-tests-fail-every/build.md` | The round, with the night run's start time and counts (AC5). |

Nothing else changes (AC4). Don't touch `tests/coverage.ts`, `tests/tauri.ts`, `playwright.config.ts` or anything under `src/`.

## Rules

- Use `page.clock.setFixedTime`, not `page.clock.install`. `setFixedTime` fixes `Date` and `Date.now()` in the page and leaves `setTimeout`, `setInterval` and `requestAnimationFrame` real, so waits and animations in the tests behave as today. `install` fakes the timers too, and a test would then need `runFor` to move them.
- Give the time as a string with no zone offset: `"2026-06-15T12:00:00"`. A string without an offset is local time, which is what Q3 asks for. Don't pass a number of milliseconds or a `Z` time: those are a fixed instant in UTC, and the local time of day would then depend on the machine's zone.
- Put the call in a `test.beforeEach` at the top level of each file, after the imports and helpers and before the first `test(`. A `beforeEach` runs before the test body, so the clock is fixed before `fakeTauri` and `page.goto`. `setFixedTime` works when called before navigation, and it holds across `page.goto` and reloads.
- Use the `test` that each file already imports from `./coverage`. Add no import.
- Leave every assertion as it is (AC3). Don't change the fixtures (`ago(h)` keeps reading `Date.now()`, which is now fixed).
- Write the line in the form of the code around it:

  ```ts
  test.beforeEach(async ({ page }) => page.clock.setFixedTime("2026-06-15T12:00:00")); // day labels ("Today", "Yesterday") must not depend on the hour the suite runs
  ```

### Checked before writing this design

- Neither file calls `page.clock` today. The only users of `page.clock` are `tests/calls.spec.ts` and `tests/meeting.spec.ts`, which this job doesn't touch.
- Neither file calls `waitForTimeout`, `setTimeout` or `setInterval`, and no test moves time forward. With real timers kept, nothing in them needs a running clock.
- The other uses of `Date.now()` in these files only build "now" for fixtures: `ago(h)` in both files, and the new dictation in the history test "coming back to the window picks up dictations made since". A fixed "now" keeps them valid.
- The labels come from `when` in `src/lib/trace.ts`, which takes the calendar day of `new Date()` in the page. At 12:00 local, 1 hour ago is 11:00 the same day ("Today") and 30 hours ago is 06:00 the day before ("Yesterday").
- `rebuilding the cleaned text from raw + edits` in `tests/traces.spec.ts` takes no `page`. A `beforeEach` that asks for `page` opens one for it too. That costs one blank page and changes nothing it checks.
- `@playwright/test` is 1.64.1, which has `page.clock.setFixedTime`.

## Steps

1. Add the `beforeEach` to `tests/history.spec.ts` and to `tests/traces.spec.ts`.
2. Run the two files: `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts`. Every test passes.
3. The night run (AC5). Run `date "+%Y-%m-%d %H:%M"`, then the command of step 2.
   - When the hour is 00 to 05, record in `build.md`, under the round's *Gate*, the time printed and the passed and failed counts.
   - When it isn't, record the run as made outside the window, say AC5 is not proved yet, and take the recommended option of [Q5](questions.md) (`**Taken for the build:**` in `questions.md`, a line under *Defaults taken* in `build.md`).
4. Add the line to `docs/wiki/testing/coverage.md`, under `## UI`, after the paragraph on the tests' counts: the two files run on a fixed clock, 2026-06-15 12:00 local time, so that their "Today" and "Yesterday" checks pass between 00:00 and 06:00, linking [`spec.md`](spec.md) of this pack. Don't change the coverage numbers on the page: this job measures nothing.
5. Run the gate (`pnpm gate`, in the background, watched by Monitor) as `.claude/factory/config.md` *Gate* says. The UI tests check runs, since the diff touches `tests/`. Record it in `build.md` with the test counts (AC6).

## Scripts

None. The job needs no script.
