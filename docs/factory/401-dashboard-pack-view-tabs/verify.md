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
