---
proved: 45/46
failing: []
---

45/46 proved. AC46 waits for the apply step (the PR must merge first). No criterion fails. One proof is weak: AC1 passes on `main` too (see its row).

## Round 1

The tests are `factory/dashboard/timeline.test.mjs` (`T`) and `factory/dashboard/pack.test.mjs` (`P`). A bite is a one-line mutation of `src/lib/timeline.ts` (or `pack.mjs`), run with `node --test timeline.test.mjs pack.test.mjs`, then restored. Exhibits come from a throwaway root served by `start({ root, port: 0, otlpPort: 0 })` and Chromium through Playwright. Three jobs: measured and done (two days, two build rounds, one marker of each kind), no usage data, and active.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `P` `#406 AC1: one Timeline tab and no Analytics tab` | green; but the Timeline tab and the absence of an Analytics tab are also true on `main`, so the test guards and does not bite | pass (weak) |
| AC2 | `exhibits/timeline-measured-light.png`, `exhibits/timeline-measured-dark.png` | screenshot: headline, chart, per-step table, raw events, in that order | pass |
| AC3 | `exhibits/timeline-nousage-light.png`, `exhibits/timeline-nousage-dark.png` | screenshot of a job with no `sessions` and no `steps`: four parts, chart from the fallback, run times shown, `not measured` for agents, tokens and cost | pass |
| AC4 | `T` `AC4: the headline numbers of a measured job` | tokens format 2 to 1 decimals → red, restored → green | pass |
| AC5 | `T` `AC5: a null usage field reads not measured…` | null cost shown as `$0.00` → red, restored → green | pass |
| AC6 | `T` `AC6: a job without steps has its wall time…` | fallback wall time forced to `not measured` → red, restored → green | pass |
| AC7 | `T` `AC7: one stage bar per step…` | bar end ignores `run_ms` → red (AC7, AC9, AC24), restored → green | pass |
| AC8 | `T` `AC8: lanes in a fixed order…` | Waiting and Apply swapped → red, restored → green. A Foreman lane can only appear from a bar, none is built | pass |
| AC9 | `T` `AC9: a stage bar's label…` | label always in the full form → red, restored → green | pass |
| AC10 | `T` `AC10: Waiting on owner stretches` | `approved by owner` rule dropped → red, restored → green | pass |
| AC11 | `T` `AC11: a wait under 2 minutes folds…` | fold threshold 2 to 1 min → red, restored → green | pass |
| AC12 | `T` `AC12: an Apply bar between two events…` | `apply` removed from the non-stage lanes → red (AC8), restored → green | pass |
| AC13 | `T` `AC13: fallback from tagged lines…` | joining of consecutive stretches removed → red (AC10, AC11, AC13, AC14), restored → green | pass |
| AC14 | `T` `AC14: fallback from older lines by actor…` | `gate` mapped to Trial → red, restored → green | pass |
| AC15 | `T` `AC15: fewer than two events…` | chart built with no bars → red, restored → green | pass |
| AC16 | `exhibits/timeline-chart-light.png`, `exhibits/timeline-chart-dark.png` | screenshot of the measured job with two build rounds: lane names at the left, labels on the bars with room, tick labels on the axis. The two PR/Merge bars are too short for a label and have none | pass |
| AC17 | reading `factory/dashboard/src/app.css` lines 41 to 48 and 83 to 89 | seven `--lane-*` and `--lane-*-ink` variables, once each, light hex values in `:root`, dark in `.dark`; compared with the table in `design.md`: all 28 values equal | pass |
| AC18 | reading `factory/dashboard/src/lib/Timeline.svelte`, `git diff 77f66cf..HEAD -- factory/dashboard/package.json` | the chart is an `<svg>` in the component; the only change in `package.json` is the `test` script, so `dependencies` and `devDependencies` are the same as on `main` | pass |
| AC19 | `T` `AC19: ticks on whole hours…` | step forced to 1 h → red, restored → green | pass |
| AC20 | `T` `AC20: an active job's last stage bar runs to now` (three assertions) | `running` forced false → red (AC20, AC21), restored → green | pass |
| AC21 | `T` `AC21: an active job whose last line waits…` (three assertions) | wait-to-now branch disabled → red, restored → green | pass |
| AC22 | reading `src/lib/Timeline.svelte` lines 32 to 53, `src/lib/JobSheet.svelte` lines 13, 141, 243 | the first effect calls `load` when `job.id` or `version` changes; the second sets a 30 s interval only while `active` and its cleanup clears it; `active` turns false at `done` or `abandoned`; `Timeline` sits inside `{#if job}`, so it unmounts when the sheet closes and a new `job.id` re-runs the effects | pass |
| AC23 | `exhibits/timeline-active-light.png`, `exhibits/timeline-active-dark.png` | screenshot of an active job: the last Build bar runs to the right end of the chart and has `running` beside it | pass |
| AC24 | `T` `AC24: each bar carries its lane name, span…` | six events cut to five → red, restored → green | pass |
| AC25 | `T` `AC25: the last PR/Merge bar carries the foreman…` | foreman set on every PR/Merge bar → red, restored → green | pass |
| AC26 | `exhibits/timeline-hover-build-light.png`, `exhibits/timeline-hover-build-dark.png` | pointer over the first Build bar: span `19:30 to 21:00`, duration `1 h 30 min`, three events, two agents with model, tokens and cost | pass |
| AC27 | reading `src/lib/Timeline.svelte` | every bar `<rect>` and marker `<g>` has `tabindex="0"`, `onfocus` sets the same `hover` state as the pointer, `Escape` clears it; `grep -c '@html' Timeline.svelte` is 0, all values go through `{value}` or attribute binding | pass |
| AC28 | `T` `AC28: one stop marker per stopped run…` | `rounds` pattern disabled → red, restored → green | pass |
| AC29 | `T` `AC29: lines that look close give no marker` | `gate fail` loosened to `gate` → red; `foreman` requirement dropped from `stopped` → red; restored → green | pass |
| AC30 | `exhibits/timeline-markers-light.png`, `exhibits/timeline-markers-dark.png` | screenshot with one marker of each kind: dashed vertical line plus `⚠ stop`, `✕ gate`, `■ rounds` | pass |
| AC31 | `T` `AC31: one table row per stage bar…` | round suffix dropped → red, restored → green | pass |
| AC32 | `T` `AC32: an unmeasured step's row…` | null agents shown as `0 agents` → red, restored → green | pass |
| AC33 | `T` `AC33: the inline bar's share…` | foreman left out of the maximum → red, restored → green | pass |
| AC34 | `T` `AC34: a row opens to one line per agent…` | `unnamed` changed to empty → red (AC24, AC34), restored → green | pass |
| AC35 | `T` `AC35: the foreman's row is last…` | foreman run time set to `not measured` → red, restored → green | pass |
| AC36 | `exhibits/timeline-table-light.png`, `exhibits/timeline-table-dark.png` | screenshot with the Enrich row open; each row's inline bar has its lane colour, the Foreman row's is grey | pass |
| AC37 | `T` `AC37: raw events by day…` | day sort removed → red (AC37, AC38), restored → green | pass |
| AC38 | `T` `AC38: each row has time, time since…` | time since counted inside a day only → red, restored → green | pass |
| AC39 | `T` `AC39: a gap of 30 minutes or more…` | threshold 30 to 31 min → red, restored → green | pass |
| AC40 | `P` `#406 AC40: the older lines in their own field` | `t.older` assignment removed → red, restored → green | pass |
| AC41 | `exhibits/timeline-events-light.png`, `exhibits/timeline-events-dark.png` | screenshot of a job on two days: two tables with their dates; a long gap has bold text, an amber chip and a `▲` | pass |
| AC42 | reading `src/lib/Timeline.svelte` lines 16 to 31 and 59, 69 to 70 | the error handler sets `error` and leaves `analytics`; with none the model gets `null` and draws the fallback with `not measured`; `Couldn't load usage ({error}).` is the first element, above the headline, with `role="status"` | pass |
| AC43 | reading `factory/dashboard/CONTRACT.md` | `older` row in the `Tab` table, and a section `## The Timeline tab` with what it reads from `/view` and `/analytics` and that all of it is text | pass |
| AC44 | reading `git diff 77f66cf..HEAD -- .claude/skills/factory/format.md` | one added sentence after the *`events.md`* list, nothing else changed | pass |
| AC45 | `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` | tests 114 pass, 0 fail, and they include the new timeline tests; svelte-check 659 files, 0 errors, 0 warnings | pass |
| AC46 | after apply: issues #406 and #411 both closed | both are open now (`gh issue view`), as expected before the merge | waiting |

### Manual checklist

None. Every row has a proof that ran.

### Notes for the other prosecutors

- The marker's wider invisible hit line (`stroke-width="8"`, transparent) sits over the bars it crosses. Playwright could not hover the Build bar at its centre because the `stop` marker line intercepted the pointer. A reader cannot open the hover panel of a bar at the points where a marker crosses it. The panel still opens by keyboard focus, and from the bar's other points.
- The 30-minute rule marks every row of exactly 30 minutes in amber. A job whose steps each take about 30 minutes gets most rows highlighted. This is what AC39 asks for.
