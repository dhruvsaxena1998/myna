---
proved: 36/36
failing: []
---

36/36 proved. No failing rows. Nothing waits for the owner.

## Round 1

Checked by the Evidence prosecutor: `[test]` rows by a one-line mutation of `factory/dashboard/pack.mjs` (red, then restored, green); `[reading]` rows by reading the file named. No `[screenshot]` criteria. Exhibits of the job sheet for the fixture pack and this pack are in `exhibits/` (`job-sheet-fixture-dark.png`, `job-sheet-fixture-light.png`, `job-sheet-423-dark.png`, `job-sheet-423-light.png`).

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `pack.test.mjs`: #423 AC1 | `body.length ? md` forced true: AC1 and AC2 red | pass |
| AC2 | `pack.test.mjs`: #423 AC2 | `What changes` read as null: AC2 and AC11 red | pass |
| AC3 | `pack.test.mjs`: #423 AC3 | dropped the waiting suffix, the failing list and the count in turn: AC3 and AC11 red each time | pass |
| AC4 | `pack.test.mjs`: #423 AC4 | `Behaviour` swapped in for `What changes` in the open list: AC4 red | pass |
| AC5 | `pack.test.mjs`: #423 AC5 | bold check forced true: AC5 red | pass |
| AC6 | `pack.test.mjs`: #423 AC6 | dropped the `$` anchor of the tag: AC6 red | pass |
| AC7 | `pack.test.mjs`: #423 AC7 and AC46 | reversed the charge order, and removed the ruling-heading skip: AC7, AC46, AC11 red | pass |
| AC8 | `pack.test.mjs`: #423 AC8 | verdict read without a blocking list: AC8 red | pass |
| AC9 | `pack.test.mjs`: #423 AC9 | made the stage optional: AC9, AC10 red | pass |
| AC10 | `pack.test.mjs`: #423 AC10 and server.test AC9 | made the stage optional: AC10 red | pass |
| AC11 | `pack.test.mjs`: #423 AC11 | every mutation above also turns AC11 red | pass |
| AC12 | `pack.test.mjs`: #423 AC12 | dropped `n <= m`, then the tier check, then the bad-YAML catch: AC12 red each time | pass |
| AC13 | `pack.test.mjs`: #423 AC13 | reasoned from the assertion: it calls `packView` on every folder of `docs/factory` (including this pack) and fails on a throw or a missing Overview. Passes. | pass |
| AC14 | `pack.test.mjs`: #423 AC14 | `html: false` set to `true` in markdown-it: AC14 red | pass |
| AC15 | reading: `factory/dashboard/CONTRACT.md:13,24-48; src/lib/Overview.svelte:37,42; src/lib/JobSheet.svelte:193,216` | `summary` and `changes` are marked HTML, stage and `verify` fields text; `{@html}` is on those fields and on tab and card `html` only; no mention of `problem`, `Behaviour` or `onjump` | pass |
| AC16 | reading: `factory/dashboard/pack.mjs, pack.test.mjs` | grep finds no `failingRows`, `state.verify`, `Tier` regex, `AC54`. The `## Behaviour` and `Superseded by` strings remain only in tests that assert they are not read (AC2, AC4, AC6 ask for those) | pass |
| AC17 | `git diff --name-only <merge-base>..HEAD -- docs/factory` | lists only paths under this folder | pass |
| AC18 | `pnpm --dir factory/dashboard test`, `check`, `build` | 79 pass 0 fail; svelte-check 0 errors 0 warnings; `vite build` ends `built` | pass |
| AC19 | reading: `format.md:`### spec.md`` | the seven `##` sections in order, with the Summary, What changes and Must never happen rules | pass |
| AC20 | reading: `format.md:`Acceptance criteria`` | table columns AC, Check, Criterion; four check tags; ids across the spec; text complete | pass |
| AC21 | reading: `format.md:Pack table` | `design.md` row: written by factory-spec, checked by factory-enrich, what it holds | pass |
| AC22 | reading: `format.md:`### context.md`, spec.md paragraph under the sections` | `## Glossary` in `context.md`; the spec links there | pass |
| AC23 | reading: `format.md:`### questions.md`` | Open then Answered, `**Answer:** … (user)`/`(enrich)`, superseded tag at the heading end | pass |
| AC24 | reading: `format.md:`### Rounds`` | every round under `## Round <n>`, newest first, four `###` entries | pass |
| AC25 | reading: `format.md:`### verify.md`` | `proved`, `failing`, lead before the first `##`, rounds with matrix and checklists | pass |
| AC26 | reading: `format.md:`### trial-<n>.md`` | `tier`, `blocking`, `charges` with four rulings, `## Verdict` first, #409 note | pass |
| AC27 | reading: `format.md:`### events.md`` | line format, six stages, `review` as `trial`, `apply`, the done and abandoned rule, skipped without a stage | pass |
| AC28 | reading: `format.md:Writing rules` | one `#` or none, lead for table files, answer first | pass |
| AC29 | reading: `format.md:opening, `Packs before #423`` | only-add rule, no conversion, old forms not read; opening no longer says the dashboard reads old jobs | pass |
| AC30 | reading: `format.md:`How the dashboard folds a pack`` | spec row names the four open sections; questions row says not a fold, answer in full, folded Context. Matches `RULES` in pack.mjs | pass |
| AC31 | reading: `factory-spec.md` | sections, `design.md`, Glossary, points to format.md, description names `design.md`, `[spec]` event | pass |
| AC32 | reading: `factory-enrich.md` | checks 6 (Risk or Expected risk), 7, 8; answers as `**Answer:** … (enrich)` with superseded tag; `[enrich]` event | pass |
| AC33 | reading: `factory-builder.md` | reads `design.md`, `## Round <n>` above earlier rounds with four `###` entries, `[build]` events; the config.local.md line stays under `### Gate` | pass |
| AC34 | reading: `skills/factory/SKILL.md, factory-router.md` | events with stage and the subagent instruction; questions form and superseded tag; `design.md` in step 2; Risk and Expected risk; *Changing a `verify.md` row* with the pre-#423 exception; newest round for the PR body; router line `[<stage>]` | pass |
| AC35 | reading: `skills/trial/SKILL.md, judge.md` | frontmatter and `## Verdict` first, no second `#`, staged event example; judge.md unchanged and already uses guilty, unproven, acquitted, escalated | pass |
| AC36 | reading: `skills/trial/prosecutors/evidence.md` | form of AC25, newest round on top, four tags mapped to proofs, untagged specs as before | pass |
