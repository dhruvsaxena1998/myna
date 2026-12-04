---
tier: low
blocking: []
charges: { C1: acquitted, C2: guilty, C3: guilty, C4: guilty, C50: guilty, C51: acquitted, C52: acquitted }
---
# Trial 1: job #423, the answer-first pack format

## Verdict

Tier low. No blocking charges. 36/36 criteria proved. Quality: C4 and C50 guilty, fixed in round 2 at the user's request. Architecture debt filed: C2 (#433), C3 (#434). Precedent P4 added; P3 hit.

## Tier

**Low.** The diff touches `factory/dashboard/` (a local dev tool), the factory and trial skills and the factory agents. No row of `risk.md` above *Low* matches: no stored app data, IPC, `extension/` or app `src/lib/`. It touches `.svelte` files (`Overview.svelte`, `JobSheet.svelte`), so **ui** and **ux** join.

Panel: architecture, security (general list only), evidence, ui, ux. Precedent **P3** (localhost listener trusts any `Host` header, or raw error text in a response) matches `factory/dashboard/**`.

## Author testimony

The builder's oath in `build.md`, Round 1.

## Fresh witness

1. **Architecture:** `packView(pack)` reads the pack alone in the new format. `packFront`, `ids` and `proved` (pack.mjs:22-37) coerce frontmatter to a safe type or null. `trialStatus` reads tier, blocking and charges from frontmatter, and the verdict from `## Verdict` when it is the first `##`. `sectionHtml` renders `## Summary` and `## What changes`. `question()` finds `**Answer:**` and the heading's superseded suffix. `parseEvents` requires `[stage]`. Entry points: `/api/jobs/<id>/view` (server.mjs:302), the job list's last event (server.mjs:77), the Timeline (pack.mjs:266). `Overview.svelte` shows summary and changes through `{@html}`; the jump machinery and the `.changes` CSS are gone.
2. **Why:** Q3 drops the fallbacks, because a wrong guess is a wrong signal. Computing a summary was ruled out (#421 Q7), and so was converting old packs (AC17).
3. **Assumptions:** the writers follow format.md exactly. Missing fields degrade quietly: no `[stage]` drops the line, no `blocking` shows "in progress", no `proved` shows "—". The superseded suffix is anchored at the heading's end. `(user)`/`(enrich)` must end the answer paragraph. YAML may coerce ids like `1e3` or `true`. The stage word isn't checked against the six stages. #384's old-format pack shows nothing until it switches.
4. **Races & failure:** read per request. Bad frontmatter becomes `{}`. The other callers of `frontmatter()` were not audited. `m - n - failing` can be wrong if failing ids outnumber `m - n`. No Myna data.
5. **Proof:** `pnpm --dir factory/dashboard test`: 79 pass, 0 fail. `check` and `build` not run. AC17: no pack outside 423's folder is touched. AC13's replacement test was not checked.
6. **Blast radius:** `packView` (server only); `parseEvents` (job list and Timeline). Old jobs show no last event and an empty Timeline. The stall and last-activity logic and `list.test.mjs` were not checked. `{@html}` for summary and changes depends on markdown-it with HTML off (AC14); the test was not reviewed.
7. **Not tested:** `check` and `build`; the Svelte UI (no screenshot); the `.lead md` list styling; real writer compliance; whether `README.md` needs an update.

## Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | **L1:** missing or misspelled fields degrade quietly (no `[stage]` drops a line, any stage word is accepted). **L2:** strict anchoring of `(user)`/`(enrich)` and `[superseded by Q<n>]`. **L3:** YAML coercion or ordering of `charges` ids. |
| 4 | **L4:** the `waiting` count `m − n − failing` can be wrong. **L5:** callers of the throwing `frontmatter()` not audited (the author says it is kept for `state.md` and `main.md` on purpose). |
| 5 | agree (the author ran `check` and `build`; the witness didn't) |
| 6 | **L6:** the job list's stall and last-activity logic for jobs with old events. **L7:** `{@html}` for summary and changes (AC14). |
| 7 | **L8:** no browser check of the Overview blocks or the `.lead md` list styling (both witnesses). **L9:** `README.md` not checked. **L10:** AC13 and AC16's replacement tests not checked. |

## Acceptance matrix

`verify.md`: 36/36 proved. Every `[test]` criterion's test fails when the line behind it is mutated. Dashboard test (79 pass), check (0 errors) and build pass. Exhibits: `exhibits/job-sheet-{fixture,423}-{dark,light}.png` (Overview tab).

## Charges

Security: no charges (all `{@html}` goes through markdown-it with `html: false`; `javascript:` links blocked; P3: no new Host or error handling). ui: no charges (L8 clear in all four exhibits).

### C1: The `stage` field is parsed, typed and documented, but nothing reads it
- prosecutor: architecture
- class: quality
- where: factory/dashboard/pack.mjs:49-50, src/lib/api.ts:4, CONTRACT.md:27
- evidence: JobSheet.svelte:230 renders time, actor, what; list.ts `secondLine` uses actor and what; `overview.latest` drops it. The stage word is not checked against the six stages.
- experiment: none
- spec-change: yes (AC9 requires `stage` in the parsed event)

### C2: Nothing checks that a writer produced the new pack format, so a slip degrades silently
- prosecutor: architecture
- class: architecture-debt
- where: .claude/agents/factory-enrich.md:19, .claude/skills/trial/SKILL.md:101, prosecutors/evidence.md:37, factory/dashboard/pack.mjs:49
- evidence: a missing `[stage]` drops an event, a missing `blocking` shows "in progress" forever, a missing `proved` shows "—"; nothing checks trial, verify, questions or events files after they're written. This trial record was itself off-format while in progress.
- experiment: none

### C3: The dashboard server returns raw `err.message` in a response body
- prosecutor: architecture
- class: architecture-debt
- where: factory/dashboard/server.mjs:94 (not touched by the diff)
- evidence: `startJob` resolves `{ opened, command, error: err?.message }`; an `execFile` error carries the `osascript` command line with the main checkout's absolute path. Lines 248 and 342 already avoid this.
- experiment: none
- precedent: P3

### C4: Two definitions of "the verdict heading" in `pack.mjs`
- prosecutor: architecture
- class: quality
- where: factory/dashboard/pack.mjs:103 (`/verdict/i`, fold rule) and :180 (`title === "Verdict"`, `trialStatus`)
- evidence: `## Verdict (round 2)` opens as a fold, but `trialStatus` returns `verdict: null`.
- experiment: render a trial whose first `##` is `## Verdict (round 2)`; report the Overview's latest-trial line.

### C50: Relative links in the Overview's "What changes" lead out of the dashboard
- prosecutor: ux
- class: quality
- where: src/lib/Overview.svelte (`{@html overview.changes}`); pack.mjs:8; fixtures/pack/spec.md (`[context.md › Glossary](context.md#glossary)`)
- evidence: exhibit job-sheet-423-light.png shows the link; no code rewrites pack-relative hrefs; the old `onjump` handler was removed.
- experiment: click the link in the Overview and in the Spec tab; report the URL and whether the sheet stays.

### C51: A missing or malformed field reads as a state the job is not in
- prosecutor: ux
- class: quality
- where: factory/dashboard/pack.mjs, the `stands` array
- evidence: no valid `proved:` shows "No matrix yet" while the matrix is on screen; no `blocking:` shows a finished trial as amber "in progress · No verdict yet".
- experiment: a trial with a verdict section but no frontmatter, and a verify.md with a table but no `proved:`; report the exact cells.

### C52: Old jobs go quiet in the list and Timeline with no hint why
- prosecutor: ux
- class: quality
- where: pack.mjs `parseEvents`; server.mjs:297; Overview.svelte (Latest hidden when empty)
- evidence: every unstaged line is dropped; the row's last event, Latest and the Timeline vanish with no explanation. A stage-less line from a current job is dropped silently too.
- experiment: a job whose events.md has only unstaged lines; screenshot the list row, Overview and Timeline.

Leads: L1 → C2, C1. L2, L3: no charge filed (no prosecutor found a failing case). L4: no charge, `failing` is a subset of the unproved and the display is guarded. L5: no charge, the throwing `frontmatter()` is only used for `state.md` and `main.md`. L6 → C52 (the stall logic uses `heartbeat`, not events). L7: no charge (security). L8: no charge (ui). L9: no charge, README has no dashboard section. L10: no charge, AC13 walks `docs/factory` and pins no old value.

## Experiments

Evidence, phase two: `packView`/`trialStatus` in node and the worktree's dashboard on a spare port with Playwright.

- **C4: proved.** Frontmatter `tier: low`, `blocking: []`, first `##` `## Verdict (round 2)`: `trialStatus` gives `verdict: null`; the Overview's latest-trial cell is `clear` with an empty line, while the Trials tab folds that section open.
- **C50: proved.** `<a href="context.md#glossary">`: a click in the Overview, and in the Spec tab, goes to `http://localhost:<port>/context.md#glossary` in the same tab; the job sheet closes.
- **C51: proved.** (a) A trial with `## Verdict` first and no frontmatter: Latest trial `in progress` (amber), `No verdict yet`. (b) `verify.md` with a passing table and no `proved:`: Evidence `—`, `No matrix yet`, while the Evidence tab shows the table.
- **C52: proved in part.** A job with only unstaged events: its list row has no last-event text, the Overview's Latest section is hidden, the Timeline tab exists but is empty with no hint. (The charge said the Timeline was absent; it is empty.)
- **C1: proved.** No reader of an event's `stage` in `factory/dashboard/src`; only the type in `api.ts:4`.

## Rebuttal

The author witness is `build.md`. It offers no evidence against these charges; its oath names the unchecked `{@html}` blocks (C50's area) as not tested. No rebuttal.

## Rulings

- **C1: acquitted (quality).** The spec asks for exactly this: AC9 requires `stage` on each parsed event, AC10 and *Out of scope* say it is parsed and carried, not drawn (#406).
- **C2: guilty (architecture-debt).** C51 and C52's experiments confirm a writer's slip degrades silently and nothing checks a pack file after it's written. Filed as #433.
- **C3: guilty (architecture-debt, P3).** `server.mjs:94` puts `err?.message` in `startJob`'s result and `:325` sends it to the client. Pre-existing; not in this diff. Filed as #434.
- **C4: guilty (quality).** `pack.mjs:100` folds open any `##` matching `/verdict/i`; `trialStatus` accepts only the exact title. Next: one predicate (`title === "Verdict"`) for both.
- **C50: guilty (quality).** A pack-relative link in the Overview or Spec tab navigates away and closes the sheet; AC19 puts such a link in every new spec's *What changes*. Next: in JobSheet, send `<file>.md#frag` links to that file's tab and anchor; open other links with `target="_blank"`. No AC changes.
- **C51: acquitted (quality).** AC8 and AC3(d) set both cells word for word; Q3 accepted the cost.
- **C52: acquitted (quality).** AC9 skips every unstaged line; Q3 and *Risk* accept old packs showing no events. The Timeline is empty, not missing, still within the spec.

## User rulings

- C4 and C50: fix now, in build round 2.
- Precedent P4 (below) approved.
- C51 and C52: acquitted, but the user asked for them to be fixed anyway; AC3, AC8 and AC9 changed (questions.md Q12). Fixed in build round 2 with C4 and C50.
