# Context: #421

## Decisions

- [Issue #421](https://github.com/dhruvsaxena1998/myna/issues/421): the job; it folds in the four issues below.
- [`questions.md`](questions.md): Q1 to Q14 are the owner's and the foreman's answers and the spec's authority; the entries marked `(enrich)` are fixes made from the code and the existing packs.
- [`prototype.md`](prototype.md) and [`exhibits/`](exhibits/): the approved design. The screenshots are what AC51 is checked against.
- Branch `prototype/421-dashboard-reading`, `prototype/shell.html` (`git show origin/prototype/421-dashboard-reading:prototype/shell.html`): the source of the exact rules (`ASK`, `RULES`, `verdict`, `verifyFails`, the resize limits, the 880px breakpoint). A reference for behaviour, not code to copy: it parses in the browser, and this job parses in the renderer module.
- [Issue #389](https://github.com/dhruvsaxena1998/myna/issues/389): wider, resizable sheet (AC18, AC19).
- [Issue #391](https://github.com/dhruvsaxena1998/myna/issues/391): the needs-you banner, one phrase and command per `waiting` value (AC27).
- [Issue #408](https://github.com/dhruvsaxena1998/myna/issues/408) and its first comment: the pack format and the answer-first additions (AC62 to AC78).
- [Issue #414](https://github.com/dhruvsaxena1998/myna/issues/414): the renderer module and its contract (AC59, AC60).
- [Issue #396](https://github.com/dhruvsaxena1998/myna/issues/396) (closed): the spec sections, `design.md` and the writing rules. Its fold rule is superseded by Q6.
- [Issue #397](https://github.com/dhruvsaxena1998/myna/issues/397) (closed): how the dashboard shows a pack. Tabs from files, fixed names, chips and the open-questions count stand; its fold rule is superseded by Q6; its Timeline table and search are other jobs.
- [Issue #398](https://github.com/dhruvsaxena1998/myna/issues/398) (closed): the stage-tagged event line. Its graphical timeline is #406.
- [Issue #409](https://github.com/dhruvsaxena1998/myna/issues/409) (open, not this job): trial rounds as folders. AC69 keeps `tier`, `blocking` and `charges` stable for it (Q8).
- [ADR 0004](../../adr/0004-software-factory.md): the dashboard is read-only and renders the committed pack; packs of old jobs must stay readable.
- [`AGENTS.md`](../../../AGENTS.md), *Factory* and *Compatibility*: skills with a `SOURCE.md` are vendored (the trial and factory skills have none, so they are edited directly); the add-only habit this job applies to pack fields.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind *Expected risk*.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): `stall_minutes` (the stalled marker) and the gate that Q9 replaces for this job.

## Glossary

`GLOSSARY.md` defines no factory terms. This spec uses `format.md`'s words (pack, job, round, trial, exhibits, stage, `waiting`) and the trial skill's (charge, ruling, verdict, blocking, tier). Its own two words, *owner* and *old pack*, are defined at the top of the spec's *Behaviour*.

## Code

- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `KNOWN`, `renderFile`, `packView` and `chips` are the renderer that moves out (AC59); `parseEvents` drops stage-tagged lines today (AC52); `column` and `loadJobs` put a waiting job in *Needs you* and compute `stalled`; `frontmatter` throws on bad YAML (AC57); `/api/jobs` returns `lastEvent` and a `feed` only the footer reads.
- [`factory/dashboard/server.test.mjs`](../../../factory/dashboard/server.test.mjs): the `node --test` suite. `fixturePack` builds old-format packs in a temp folder; `PACK_258` tests a real pack. Its `packView` tests pin today's fold rule and tab order, which this job changes on purpose.
- [`factory/dashboard/fixtures/`](../../../factory/dashboard/fixtures/): holds the usage fixture; the new-format fixture pack goes beside it (AC56).
- [`factory/dashboard/src/App.svelte`](../../../factory/dashboard/src/App.svelte): the board, header, drop-to-start on the Spec column, footer, notifications and toast.
- [`factory/dashboard/src/lib/JobCard.svelte`](../../../factory/dashboard/src/lib/JobCard.svelte): today's card: the stalled dot, review chips (`CHIPS`), model chips and the copy button. The row replaces it.
- [`factory/dashboard/src/lib/JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte): the sheet. It keeps the owner's folds across live updates (`opened`), reloads on `version`, and relies on `details[data-fold]`, `data-tab` and `pv-…` ids, the unwritten contract of #414.
- [`factory/dashboard/src/lib/Backlog.svelte`](../../../factory/dashboard/src/lib/Backlog.svelte): drag source (`text/factory-issue`) and the text that names the Spec column (AC16).
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): the client's types (`Job`, `Event`, `PackTab`), `COLUMNS`, `CHIPS`, `since`.
- [`factory/dashboard/src/app.css`](../../../factory/dashboard/src/app.css): the `.md` reading styles and `.chip` (AC50, AC51).
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the pack contract to rewrite (AC62 to AC72); its *Columns* section.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): *Every step* › Events, step 2 (the interview writes `questions.md`), step 3 (reads *Expected risk*), step 5 (the trial record) (AC76).
- [`.claude/agents/factory-spec.md`](../../../.claude/agents/factory-spec.md), [`factory-enrich.md`](../../../.claude/agents/factory-enrich.md), [`factory-builder.md`](../../../.claude/agents/factory-builder.md), [`factory-router.md`](../../../.claude/agents/factory-router.md): the pack's writers (AC73 to AC76).
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md): *Record*, step 7 *Verdict* and *Factory mode* (AC77). [`prosecutors/evidence.md`](../../../.claude/skills/trial/prosecutors/evidence.md), *Verify*: the acceptance matrix (AC78). [`judge.md`](../../../.claude/skills/trial/judge.md): the four ruling words that `charges` holds.
- Old packs the fallbacks are tested on (AC54): [`258`](../258-move-scratch-tracker-to-github/) (suffixed round headings, unheaded round 1 in `verify.md`, unknown `migration.md`), [`403`](../403-foreman-hands-a-job-to/) (`Superseded by Q7` in answers, a second `#` inside a trial), [`405`](../405-record-each-jobs-usage-through/) (a trial whose guilty charges don't block, `### C1: cleared` headings), and `401`, `402`, `404`.
