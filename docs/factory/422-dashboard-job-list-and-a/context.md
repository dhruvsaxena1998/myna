# Context: #422

## Decisions

- [Issue #422](https://github.com/dhruvsaxena1998/myna/issues/422): the job, child A of #421's split. It closes #389, #391 and #414.
- [`questions.md`](questions.md): Q1 (#421's interview carries over; the gate is dashboard only) and Q2 (criteria keep #421's numbers).
- #421's pack, the source of this spec: branch `factory/421-dashboard-job-list-and-a`, folder `docs/factory/421-dashboard-job-list-and-a/` (`git show origin/factory/421-dashboard-job-list-and-a:docs/factory/421-dashboard-job-list-and-a/questions.md`). Its answers are the authority behind each criterion: Q3 and Q14 (what the list keeps and drops), Q4 (*Done* shows 10), Q5 (#414 folded in), Q6 (per-file fold rules), Q7 (the Overview only shows pack text), Q9 (gate), Q15 (chips on Evidence and Trials only, AC50), Q16 (the split), Q17 (a trial with no verdict yet), Q18 (the guesses checked on the six packs), Q21 (wording and check fixes).
- [`prototype.md`](prototype.md) and [`exhibits/`](exhibits/): the approved design, copied from #421's pack. The 18 screenshots are what AC51 is checked against.
- Branch `prototype/421-dashboard-reading`, `prototype/shell.html` (`git show origin/prototype/421-dashboard-reading:prototype/shell.html`): the source of the exact rules (`ASK`, `RULES`, `verdict`, `verifyFails`, the resize limits, the 880px breakpoint). A reference for behaviour, not code to copy: it parses in the browser, and this job parses in the renderer module. It reads `localStorage` with a bare `JSON.parse`; the spec asks for a defensive read.
- [Issue #423](https://github.com/dhruvsaxena1998/myna/issues/423): child B, blocked by this job. It adds each new pack field's read to the renderer module this job creates, so the per-field rules here (AC29 to AC31, AC38 to AC40, AC45) should each be one function it can put a new-field read in front of.
- [Issue #389](https://github.com/dhruvsaxena1998/myna/issues/389): wider, resizable sheet (AC18, AC19).
- [Issue #391](https://github.com/dhruvsaxena1998/myna/issues/391): the needs-you banner, one phrase and command per `waiting` value (AC27).
- [Issue #414](https://github.com/dhruvsaxena1998/myna/issues/414): the renderer module and its contract (AC59, AC60).
- [Issue #397](https://github.com/dhruvsaxena1998/myna/issues/397) (closed): how the dashboard shows a pack. Tabs from files, fixed names, check-tag chips and the open-questions count stand; its fold rule is superseded by #421 Q6.
- [ADR 0004](../../adr/0004-software-factory.md): the dashboard is read-only and renders the committed pack; packs of old jobs must stay readable (AC54).
- [`AGENTS.md`](../../../AGENTS.md), *Factory*: skills with a `SOURCE.md` are vendored; the factory skill has none, so `format.md` is edited directly (AC72). *Compatibility* covers what Myna stores; this job stores nothing there.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind *Expected risk*.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): `stall_minutes` (the stalled marker) and the app gate that Q1 replaces for this job.

## How #421's text was cut for this child

The criteria are #421's text (which already holds its enrich fixes, Q17 to Q21) with these changes, and no others:

- AC29, AC30, AC31, AC38, AC39, AC40: only the "old pack" rule is kept. AC31 drops (a) and keeps the letters (b) to (e).
- AC32, AC43, AC45: references to AC44 and to frontmatter `blocking` removed; "no verdict yet" is now "no `#` or `##` heading containing `verdict`".
- AC42: the mention of the new format's lead removed.
- AC50: rewritten to #421 Q15's answer, which came after #421's spec was last edited.
- AC15: "every row in Compact shows none" added, from #421 Q14.
- AC51: the list screenshots named beside the sheet ones, and a line saying a criterion beats a screenshot where a later answer changed the look (#421 Q15, Q21 (6)).
- AC55: the folder is this job's.
- AC58: the `## Summary` input replaced by the two spec inputs this job's Overview reads (`## Problem`, a `###` under `## Behaviour`).
- AC72: the add-only sentence left to #423; the fold rule's range named as the criteria that are fold rules here. `format.md` today holds no "`##` is always shown" sentence to replace (that was #396's decision, never written there), so the rule is added.

## Glossary

`GLOSSARY.md` defines no factory terms. This spec uses `format.md`'s words (pack, job, round, trial, exhibits, stage, `waiting`) and the trial skill's (charge, ruling, verdict, blocking, tier). Its own word, *owner*, is defined at the top of the spec's *Behaviour*.

## Code

- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `KNOWN`, `TAGS`, `chips`, `renderFile` and `packView` are the renderer that moves out, with the `markdown-it` import (AC59). `column` and `loadJobs` put a waiting job in *Needs you* (today even a done one; AC1 changes that) and compute `stalled`. `parseEvents` and `frontmatter` stay as they are. `/api/jobs` returns `lastEvent`, and a `feed` only the footer reads. The usage code below `packView` (`storeLogs`, `analytics`, the OTLP receiver, from #405) is not touched.
- [`factory/dashboard/server.test.mjs`](../../../factory/dashboard/server.test.mjs): the `node --test` suite (`pnpm --dir factory/dashboard test` runs only this file, so a new test file needs the script changed). `fixturePack` builds packs in a temp folder; `PACK_258` tests a real pack. Its `packView` tests pin today's fold rule and tab order, which this job changes on purpose.
- [`factory/dashboard/src/App.svelte`](../../../factory/dashboard/src/App.svelte): the board, header, drop-to-start on the Spec column, footer, notifications and toast.
- [`factory/dashboard/src/lib/JobCard.svelte`](../../../factory/dashboard/src/lib/JobCard.svelte): today's card: the stalled dot, review chips (`CHIPS`), model chips and the copy button. The row replaces it.
- [`factory/dashboard/src/lib/JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte): the sheet. It keeps the owner's folds across live updates (`opened`), reloads on `version`, and relies on `details[data-fold]`, `data-tab` and `pv-…` ids, the unwritten contract of #414.
- [`factory/dashboard/src/lib/Backlog.svelte`](../../../factory/dashboard/src/lib/Backlog.svelte): drag source (`text/factory-issue`) and the text that names the Spec column (AC16).
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): the client's types (`Job`, `Event`, `PackTab`), `COLUMNS`, `CHIPS`, `since`.
- [`factory/dashboard/src/app.css`](../../../factory/dashboard/src/app.css): the `.md` reading styles and `.chip` (AC50, AC51).
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): its *Columns* section says "**Needs you** column whenever `waiting` is not null" today (AC72).
- Packs the rules are tested on (AC54): [`258`](../258-move-scratch-tracker-to-github/) (suffixed round headings, unheaded round 1 in `verify.md`, unknown `migration.md`), [`401`](../401-dashboard-pack-view-tabs/) (`Blocking: X3 (guilty correctness, AC14)` in `trial-2.md`), [`403`](../403-foreman-hands-a-job-to/) (`Superseded by Q7` paragraphs, and Q13's mid-answer "is superseded by"; a second `#` inside a trial), [`405`](../405-record-each-jobs-usage-through/) (a trial whose guilty charges don't block, `### C1: cleared` headings), and [`402`](../402-factory-agents-return-receipts-instead/), [`404`](../404-vendor-the-wayfinder-skills-refuse/).
- A known limit, accepted in #421 Q18: #402's `trial-1.md` writes `Blocking: C1 (…); S2 (…)`; AC45 stops at the `;`, so that card says 1 blocking where the record means 2. Stopping at the `.` instead breaks #258's `trial-2.md`.
