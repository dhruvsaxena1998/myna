# Evidence: #401 dashboard pack view tabs

## Round 1

Run in `myna.trial-401-pack-view` (branch at 36ab403). Dashboard served on port 4399 from a throwaway git root (`/tmp/fx401`: #258's pack from main plus a fixture job 900 with every file kind, and job 901 with no pack). Browser: Playwright WebKit (Chromium isn't installed here). The 4317 dashboard was not touched. Script: `/tmp/pw/run.mjs` (throwaway, not committed).

Done-checks: `pnpm --dir factory/dashboard test` 17/17 pass; `pnpm --dir factory/dashboard check` 654 files, 0 errors, 0 warnings.

Bite: each mutation applied to `server.mjs`, `node --test server.test.mjs` run, file restored (clean tree confirmed). Red means at least one test failed.

| Mutation | Result |
|---|---|
| latest round open: `n === lastRound + 1` | red (2) |
| chips also inside code | red (1) |
| trial sort not numeric | red (1) |
| `## Open` items not open | red (1) |
| answered-by chip regex broken | red (1) |
| Questions badge always 0 | red (2) |
| frontmatter-only files counted as content | red (1) |
| subfolders (`gen/`, `migration/`) read and allowed as unknown tabs | red (3) |
| markdown-it `html: true` | red (1) |
| latest trial open → first trial open | red (1) |
| sidebar nesting depth 1 → 0 | red (1) |
| unknown top-level files dropped | red (5) |
| Exhibits tab never added | red (1) |
| round detection disabled | red (2) |
| Timeline events emptied | red (1) |
| missing-pack early return removed | green: equivalent mutation, `list`/`read` already tolerate a missing folder, so the test still holds on output |

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `packView: tabs in fixed order…` (server.test.mjs); fixture 900 in browser | bite: unknown-files mutation red; browser tab strip matches the order | pass |
| AC2 | `packView on #258…` (`migration` after Timeline); fixture `alpha`, `zeta` | bite: unknown-files mutation red; browser on #258 and 900 | pass |
| AC3 | `packView: empty files give no tab…` | bite: fm-only mutation red. But the browser run on fixture 900 shows a tab `blank` for a file that is exactly `---` / `---` (empty frontmatter). See C-v1 | fail |
| AC4 | #258 test (gen/, migration/, apply.sh, .tsv ignored) | bite: subfolder mutation red; browser on #258: no extra tabs | pass |
| AC5 | `packView: no exhibits, no Exhibits tab` + first test; `exhibits/job-sheet-exhibits-dark.png` | bite: red; screenshot shows last tab Exhibits (1) with the image | pass |
| AC6 | `exhibits/job-sheet-spec-filled-dark.png`, `...-258-spec-dark.png` | Playwright: first tab active on open (`Spec`) | pass |
| AC7 | `exhibits/job-sheet-empty-dark.png`; `packView: empty files…` | job 901 (no pack folder): "Nothing in this pack yet", no tabs | pass |
| AC8 | `exhibits/job-sheet-loading-dark.png`, `job-sheet-error-dark.png` | view request delayed 1.5 s → "Loading the pack…"; request answered 500 → "Couldn't load the pack: boom", no tabs | pass |
| AC9 | sidebar test + `research nav`/`trials nav` Playwright checks; `exhibits/job-sheet-258-trials-dark.png` | bite: depth mutation red; browser: Build sidebar click on "Round 1" opened the fold and scrolled it into view; Research nav `a-topic, Findings, b-topic, Summary, Sources`; Trials entries per file in numeric order; no sidebar on Timeline | pass |
| AC10 | `packView: sidebar lists ## only…` (migration.md `Built:` line and `#` heading) | test passes; no mutation run | pass |
| AC11 | `packView: ### items fold…` | bite: openItems mutation red; browser Questions: Q1, Q2 open, answered ones folded | pass |
| AC12 | `packView: rounds fold…` (suffixed heading, verify.md round 1) | bite: lastRound and round-detection mutations red; browser Build: Round 10 open, others folded (`Round 2 (retrial of abc)` folds) | pass |
| AC13 | `packView: trials fold, ordered numerically…` | bite: numeric-sort and latest-open mutations red | pass |
| AC14 | `exhibits/job-sheet-build-dark.png` | Playwright: Expand all in Build opened all its folds, Trials folds unchanged; Collapse all in Trials folded all. No committed test covers the buttons, so no bite | pass |
| AC15 | research nav test (`a-topic`, `b-topic`, empty file skipped) | bite: depth mutation red; `exhibits/job-sheet-research-dark.png` | pass |
| AC16 | `packView: chips outside code only…` | bite: red; browser Evidence tab: four chips from a table cell, inline `[test]` stays text | pass |
| AC17 | `packView: answered-by chip…` | bite: red; browser: "Q3 user", "Q4 enrich" | pass |
| AC18 | #258 test `Questions (0)`, fixture `Questions (2)` | bite: badge mutation red; browser tab labels show both | pass |
| AC19 | `packView: Timeline carries the parsed events` | bite: red; browser Timeline lists 10:05 then 10:00 | pass |
| AC20 | `packView: chips outside code only, raw HTML escaped…` | bite: `html: true` red; browser: `<script>` shown as text, no script or img element in the DOM, no dialog fired | pass |
| AC21 | Playwright run on the live server | appended a round to build.md and a section to context.md with the sheet open: the new round appeared without reopening. No committed test, so no bite | pass |
| AC22 | Playwright run | with Build open, one round folded and another opened: after the file change tab stayed Build, both folds kept, new Round 11 took its default (open, latest). Emptying build.md moved the sheet to Spec. No committed test, so no bite | pass |
| AC23 | `server.test.mjs` (17 tests incl. all topics listed) | every listed topic bites except: the missing-pack case (equivalent mutation, above) and the frontmatter-only case, whose test misses `---\n---` (C-v1) | pass |
| AC24 | test 17/17, check 0 errors; build.md "Gate" section says the app gate was skipped by decision Q1 | ran both commands; read build.md | pass |

Not a charge: the first 258-trials screenshot caught the tab strip mid-transition (Spec looked highlighted); re-querying shows `data-state=active` on Trials immediately and after 500 ms.

## Exhibits

All in `exhibits/`, route `job-sheet`, dark and light unless noted:

- `job-sheet-loading-*`: loading line
- `job-sheet-error-*`: request failed
- `job-sheet-empty-*`: no pack folder
- `job-sheet-spec-filled-*`: fixture, first tab
- `job-sheet-questions-*`, `-research-*`, `-build-*`: fixture tabs
- `job-sheet-evidence-dark`, `-timeline-dark`, `-exhibits-dark`: fixture, dark only
- `job-sheet-258-spec-*`, `-258-trials-*`, `-258-questions-*`, `-258-migration-*`: #258's pack

## Manual checklist

No hardware or permission needed: none.

## Phase zero charges

### C-v1: A frontmatter-only file with an empty frontmatter block (`---` then `---`) gets a tab
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs:98
- evidence: `stripFront` uses `/^---\n[\s\S]*?\n---(\n|$)/`, which needs a newline before the closing `---`, so `"---\n---\n"` isn't stripped and `has()` counts it as content. Fixture `blank.md` containing exactly `---\n---\n` produced a tab `blank` (curl `/api/jobs/900/view`: `... Timeline | alpha | blank | zeta | Exhibits (1)`; also seen in the browser). `---\n\n---\n` and `---\nx: 1\n---\n` work. AC3 says a frontmatter-only file gives no tab.
- experiment: none (reproduced)
- spec-change: no

## Round 2

Run in `myna.trial-401-pack-view` at f7a2742 (the job branch head). Dashboard on port 4399 from `/tmp/fx401` (server.mjs and rebuilt dist copied in), WebKit via Playwright (`/tmp/pw/r2.mjs`, `/tmp/pw/r2b.mjs`, throwaway). Port 4317 not touched. Round 2 added fixtures: an empty `---`/`---` file (`blank.md`), `research/<img src=x onerror=alert(1)>.md`, a dangling symlink `dangling.md`, and `x3.md` (prose and inline code mentioning `data-fold`).

Done-checks: `pnpm --dir factory/dashboard test` 20/20 pass; `check` 654 files, 0 errors, 0 warnings. No mutation (bite) runs this round; round 1's bite table stands, and the three new tests were read, not mutated.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | tab labels `Spec\|Design\|Questions (2)\|Context\|Research\|Prototype\|Evidence\|Trials\|Build\|Timeline\|alpha\|x3\|zeta\|Exhibits (1)` | browser, fixture 900; order fixed | pass |
| AC2 | `alpha`, `x3`, `zeta` after Timeline; #258 `migration` | browser | pass |
| AC3 | no `blank` tab for `---\n---`; new test `an empty frontmatter block gives no tab` | browser + test (V1 fixed) | pass |
| AC4 | #258 tabs: no gen/, apply.sh, tsv tabs | browser | pass |
| AC5 | `Exhibits (1)` last, image present; `job-sheet-r2-exhibits-dark.png` | browser | pass |
| AC6 | first tab `Spec` active on open | browser | pass |
| AC7 | job 901: "Nothing in this pack yet", no tabs; `job-sheet-r2-empty-*` | browser | pass |
| AC8 | loading line; first-load 500 shows the error alone (0 tabs, no loading line); live refresh failing keeps 14 tabs and active Build with one error line, cleared by the next good refresh; `job-sheet-r2-q15-*`, `-error-*`, `-loading-*` | browser with routed 500s | pass |
| AC9 | Build nav click opened Round 1 fold and scrolled; Research nav `a-topic,Findings,b-topic,Summary,Sources`; Trials nav `trial-2,Verdict,trial-9,Verdict,trial-10,Verdict`; no sidebar on Timeline | browser | pass |
| AC10 | unchanged code; tests pass | tests (20/20) | pass |
| AC11 | Questions folds Q1, Q2 open; Q3, Q4 folded | browser | pass |
| AC12 | Build: Round 10 open, others folded | browser | pass |
| AC13 | trials numeric order, latest open | browser nav + tests | pass |
| AC14 | Expand all opened every Build fold, Trials folds unchanged; Collapse all folded all Trials. Buttons shown only with folds: fixture Context, Spec, x3 (no folds): none; Build (4 folds): 1; #258 Context, Timeline, migration: none; #258 Spec, Questions, Evidence, Trials, Build: present. See X3 caveat in the trial evidence (buttons also render on a tab that only mentions `data-fold`) | browser | pass (X3 raised) |
| AC15 | research nav lists each file and its `##` headings; empty file skipped | browser | pass |
| AC16 | chips: test, reading, screenshot, after apply; code stays text | browser | pass |
| AC17 | answered-by chips Q3 user, Q4 enrich | browser | pass |
| AC18 | `Questions (2)` fixture, `Questions (0)` on #258 | browser | pass |
| AC19 | Timeline newest first (10:05 then 10:00) | browser | pass |
| AC20 | `<script>` in zeta shown as text; research file named `<img src=x onerror=alert(1)>` renders as an h2 text, 0 img elements, 0 dialogs (S1 fixed); trial file names are `trial-<digits>.md` only, so cannot carry HTML | browser, both themes | pass |
| AC21 | appended a round and a section with the sheet open: new round appeared without reopening | browser | pass |
| AC22 | tab Build kept, folds kept, new Round 11 open; emptying build.md moved the sheet to Spec. The script's own label check was off by one character (`Round 2 ` vs `Round 2 (`); fold states matched | browser | pass |
| AC23 | 20 tests incl. the three added for V1, S1, A2; dangling symlink fixture gives no server error and no tab | tests + browser | pass |
| AC24 | test 20/20, check 0 errors; build.md notes the app gate skipped (Q1) | ran both | pass |

Also checked: A3 (a refresh answered 2.5 s late with stale data does not overwrite the newer one; Context ends with the newest marker), U3 (every sidebar button is 24 px high, was ~20).

Exhibits: `job-sheet-r2-<state>-<theme>.png`, all round 1 states plus `s1-research`, `q14-x3`, `q14-build-buttons`, `q14-258-context`, `q15-refresh-failed`, `q15-first-load`.

## Round 3

Run in `myna.trial-401-pack-view` at b35854b (job branch head; new diff `f0a74c8`). Dashboard on port 4399 from `/tmp/fx401` (server.mjs and rebuilt dist copied in), WebKit via Playwright (`/tmp/pw/r3.mjs`, `/tmp/pw/r3b.mjs`, throwaway), dark and light. Port 4317 not touched. Fixture `x3.md` (prose, inline code and a `<details data-fold>` code span mentioning `data-fold`) added back.

Done-checks: `pnpm --dir factory/dashboard test` 21/21 pass; `check` 654 files, 0 errors, 0 warnings. Bite: changing `foldable: html.includes("<details ")` to `html.includes("data-fold")` turns `packView: foldable flag per tab` red (20 pass, 1 fail); restored, 21/21.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | labels `Spec\|Design\|Questions (2)\|Context\|Research\|Prototype\|Evidence\|Trials\|Build\|Timeline\|alpha\|x3\|zeta\|Exhibits (1)` | browser, fixture 900 | pass |
| AC2 | `alpha`, `x3`, `zeta` after Timeline; #258 `migration` | browser | pass |
| AC3 | no `blank`/`dangling` tab; test `an empty frontmatter block gives no tab` | browser + tests | pass |
| AC4 | #258 tabs: no gen/, apply.sh, tsv tabs | browser | pass |
| AC5 | `Exhibits (1)` last with image; `exhibits/job-sheet-r3-exhibits-dark.png` | browser | pass |
| AC6 | `Spec` active on open | browser | pass |
| AC7 | job 901: "Nothing in this pack yet", no tabs; `job-sheet-r3-empty-*` | browser | pass |
| AC8 | loading line; first-load 500: `Couldn't load the pack: boom` alone, 0 tabs, no loading line; refresh 500: 14 tabs and Build kept, one status line; cleared by next good refresh; `job-sheet-r3-first-load-error-*`, `-refresh-failed-*`, `-error-*`, `-loading-*` | browser, routed 500s | pass |
| AC9 | Build nav opens Round 1 fold and scrolls; Research and Trials navs correct; no sidebar on Timeline | browser | pass |
| AC10 | unchanged code; tests pass | 21/21 | pass |
| AC11 | Questions Q1, Q2 open; Q3, Q4 folded | browser | pass |
| AC12 | Build: Round 10 open, others folded | browser | pass |
| AC13 | trials numeric order `trial-2, trial-9, trial-10` | browser + tests | pass |
| AC14 | Expand all in Build leaves Trials folds unchanged; Collapse all folds all Trials. Buttons only on tabs with folds: x3, Context, Spec(900), Research, Timeline, zeta: none (X3 fixed); Build 4 folds, Trials 6, Questions 4, Evidence 2, Design 1: Expand/Collapse present. #258 Context, Timeline, migration: none; Spec, Questions, Evidence, Trials, Build: present. `job-sheet-r3-x3-no-buttons-*`, `-x3-build-buttons-*` | browser | pass |
| AC15 | research nav `a-topic, Findings, b-topic, Summary, Sources` | browser | pass |
| AC16 | chips test, reading, screenshot, after apply; code stays text | browser | pass |
| AC17 | answered-by chips Q3 user, Q4 enrich | browser | pass |
| AC18 | `Questions (2)` fixture, `Questions (0)` #258 | browser | pass |
| AC19 | Timeline newest first | browser | pass |
| AC20 | `<script>` in zeta shown as text, 0 img/script, 0 dialogs | browser | pass |
| AC21 | appended round appeared without reopening | browser | pass |
| AC22 | Build kept, folds kept, new Round 11 open; emptying build.md moves to Spec. Script label check off by one char again (`Round 2 ` vs `Round 2 (`); fold states match | browser | pass |
| AC23 | 21 tests incl. `foldable flag per tab` | tests + bite | pass |
| AC24 | test 21/21, check 0 errors | ran both | pass |

Charges: X3 fixed (`x3` tab shows 0 buttons, tabs with folds show both). U5 fixed: status `<p role=status aria-live=polite>` present before, during and after the error. X4 fixed: refresh error reads "Couldn't refresh the pack (boom). Showing the last copy; it retries on the next file change."; first load still "Couldn't load the pack: boom", seen in the browser.

Exhibits: `job-sheet-r3-<state>-<theme>.png`.
