---
id: 423
title: "Pack format: answer-first files, written and read"
issue: https://github.com/dhruvsaxena1998/myna/issues/423
created: 2026-12-04
---

## Summary

New jobs write packs in one new format, and the dashboard reads every field of that format and nothing older.
`format.md` defines the format. The four factory agents, the foreman's skill and the trial skill follow it.
Out: converting earlier packs, old-pack fallbacks in the dashboard, trial folders (#409), the Timeline's layout (#406).
Risk tier: low, with ui and ux on the panel.
36 criteria: 15 by `[test]`, 21 by `[reading]`.

## Problem

A pack does not put its answer first. A trial's verdict is at the end of its record, a question's answer comes after its discussion, a superseded answer reads as current, and the round that counts is the last one in the file. The dashboard guesses each file's result from prose, and the guesses are wrong on some packs (#421 `questions.md` Q18). The owner reads the board to decide whether to approve a merge, so a wrong guess is a wrong signal.

## What changes

The words used here are in [`context.md` › Glossary](context.md#glossary). How the builder does the work is in [`design.md`](design.md).

1. `format.md` defines the new format: the `spec.md` sections, acceptance criteria as tables with check tags, `design.md`, a *Glossary* in `context.md`, answer-first questions with a superseded tag, every round under `## Round <n>` with the newest first, status frontmatter and a result-first opening in `verify.md` and `trial-<n>.md`, and event lines that carry their stage.
2. Every writer of a pack follows `format.md`: `factory-spec`, `factory-enrich`, `factory-builder`, `factory-router`, the foreman and the trial skill with its Evidence brief.
3. The Overview of a job shows the spec's own *Summary* and *What changes*. The Evidence count and its line come from `verify.md` frontmatter. A trial card and the *Latest trial* cell come from `trial-<n>.md` frontmatter and its `## Verdict`.
4. The Questions tab reads `**Answer:**` and the superseded tag in the heading. The job row, *Latest* and the Timeline read stage-tagged event lines.
5. The dashboard reads only the new format. A field that is absent or malformed shows that field's empty state. The packs of earlier jobs are not converted. Some of their tabs show less on the board than before, and they stay readable on GitHub.
6. A fixture pack in the new format is committed beside the dashboard, and tests check each value the dashboard reads from it.

## Must never happen

1. A field has one name or shape in `format.md` and another in a writer or in the dashboard. Checks: AC11, AC19 to AC36. Behind it: [Q1](questions.md#q1-take-421s-acceptance-criteria-as-written).
2. The dashboard shows a result that the pack does not state. A trial with no `blocking` list never shows `clear` or `no blocking charges`. Checks: AC7, AC8. Behind it: [Q3](questions.md#q3-keep-the-dashboards-old-pack-fallbacks).
3. A missing or malformed field, or a pack of an earlier job, stops the job sheet or the job list from loading. Checks: AC12, AC13. Behind it: [Q3](questions.md#q3-keep-the-dashboards-old-pack-fallbacks).
4. Pack text reaches the page as markup. Checks: AC14, AC15.
5. The job changes a pack of an earlier job. Check: AC17. Behind it: [Q3](questions.md#q3-keep-the-dashboards-old-pack-fallbacks).

## Acceptance criteria

`[test]` is checked by `pnpm --dir factory/dashboard test`. `[reading]` is checked by reading the named file. Logic behind a `[test]` criterion lives in `factory/dashboard/pack.mjs` or another module that command can import. "Absent" for a frontmatter field means the field is missing or malformed (AC12).

### Overview and Spec tab

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | The Overview's summary block. When `spec.md` has a `## Summary` section, the block is titled *Summary* and holds that section's content as written. When it has none, or the section has no content, the block is absent. `## Problem` is not shown in its place. |
| AC2 | [test] | *What changes* on the Overview. When `spec.md` has a `## What changes` section, the block holds that section's content as written. When it has none, or the section has no content, the block is absent. `## Behaviour` is not read. |
| AC3 | [test] | *Where it stands* › Evidence. The proved count is `verify.md` frontmatter `proved`, a value of the form `<n>/<m>` with two whole numbers. When it is absent the count shows `—`. The Evidence tab carries the same count, and no count when it is absent. The line under the count is the first that applies: (a) frontmatter `failing` is a non-empty list: its ids joined with ` · `, then ` · <k> waiting` when a count exists and `k = m − n − (number of failing ids)` is above 0; (b) `n` equals `m`: `Every criterion proved`; (c) a count exists: `<m − n> waiting`; (d) no count and `verify.md` missing or empty: `No matrix yet`; (e) no count and `verify.md` has content: `Count not recorded` (Q12). The pack view reads neither `state.md` `verify` nor the tables of `verify.md` for these values. |
| AC4 | [test] | Spec tab. The `##` sections titled `Summary`, `Problem`, `What changes` and `Must never happen` start open. Every other `##` section starts folded, so `Acceptance criteria`, `Out of scope` and `Risk` start folded. Every `###` entry starts open. |

### Questions

| AC | Check | Criterion |
|---|---|---|
| AC5 | [test] | Questions tab. An entry's answer is its first paragraph that starts with `**Answer:**`. The entry shows its title, then the answer in full as the answer block the tab has today (the label `Answer:` once, in bold), then a folded *Context* that holds the rest of the entry and does not repeat the answer. The `(user)` or `(enrich)` that ends the answer paragraph is removed from the answer and shown as a `user` or `enrich` chip in the heading. An entry with no such paragraph shows its whole body and no chip. A paragraph that starts with a plain `Answer:`, without the bold, is not an answer ([Q5](questions.md#q5-is-a-plain-answer-paragraph-still-read-as-the-answer)). |
| AC6 | [test] | Superseded questions. A heading that ends with `[superseded by Q<n>]` shows an amber chip `superseded · Q<n>`, and the title is shown without the bracketed part. A heading without that ending shows no chip. A paragraph that starts with `Superseded by Q<n>`, or `superseded by Q<n>` inside a sentence, is not a tag and gives no chip. |

### Trials

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | A trial's status comes from `trial-<n>.md` alone. The tier is frontmatter `tier`. The blocking count is the length of frontmatter `blocking`. The charges are the entries of frontmatter `charges`, each an id and a ruling, in the order written. A charge's title is looked up as today: the text after `<id>:` in the first `###` or `####` heading for that id across the job's trial records, lowest trial first, skipping a heading whose text after the id starts with a ruling word; with no such heading the title is empty. The verdict line is the first paragraph of `## Verdict` when that is the file's first `##` section. The trial card and the Overview's *Latest trial* cell show these values with the layout, chips and charge titles they have today. |
| AC8 | [test] | A trial's empty states. `tier` absent: the card has no tier chip. `blocking` absent and no `## Verdict` as the first `##`: the trial has no verdict yet, so the card shows the amber `in progress` chip and no verdict line, and *Latest trial* shows `in progress` and `No verdict yet`. `blocking` absent but `## Verdict` is the first `##`: the card shows a neutral `not recorded` chip and the verdict line, and *Latest trial* shows `—` and `Verdict not recorded` (Q12). The verdict's prose never sets a blocking count. `charges` absent: the card lists no charge and no charges line. `## Verdict` missing, or not the first `##`: there is no verdict line, and with a `blocking` list present *Latest trial* shows its chip with an empty line under it. No tier, verdict, charge id, ruling or blocking count is read from the record's prose or from a heading other than `## Verdict`. Only a charge's title comes from a heading (AC7). |

### Events

| AC | Check | Criterion |
|---|---|---|
| AC9 | [test] | `parseEvents` accepts `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>` and gives each event its time, stage, actor and text. Time, actor and text keep the field names they have today (`time`, `actor`, `what`), and the stage is the new field `stage`. The stage is the word inside the brackets (letters, digits and `-`), kept as written, whatever the word. The text never includes the bracketed stage. Every other line is skipped, a line without a stage included. The view counts the skipped lines that would match `YYYY-MM-DD HH:MM <actor>: <text>` (the older form): when there are any, the Timeline tab shows `<k> event lines in an older format aren't shown` above its list, and *Latest* shows the same line instead of being hidden (Q12). One test covers a staged line, an unstaged line and a junk line in one file, and the count. |
| AC10 | [test] | A job whose `events.md` uses the stage-tagged form shows its last event on its row, its last five events in *Latest* and all of them in the Timeline tab. Each event the Timeline tab receives carries its stage. The Timeline tab keeps today's layout. |

### Fixture, bad input and earlier packs

| AC | Check | Criterion |
|---|---|---|
| AC11 | [test] | A fixture pack written wholly in the new format (every file that AC19 to AC27 define) is committed under `factory/dashboard/fixtures/`. Tests on it check each value the dashboard reads from a new field: the *Summary* and *What changes* blocks, `proved` and `failing`, `tier`, `blocking`, `charges`, the verdict line, the answer and who gave it, the superseded chip from the heading, the newest-first rounds on Build and Evidence, and the stage of its events. |
| AC12 | [test] | A frontmatter field of the wrong type counts as absent: `blocking: yes`, `charges: [C1]`, `failing: AC7`, `proved: soon`, `proved: 7/5` (more proved than criteria), `tier: 3`, and a `tier` that is not `low`, `medium` or `high`. A frontmatter block that is not valid YAML makes every field of that file absent. In each case the view is still produced, the field shows its empty state (AC3, AC8), and every other field and tab of the pack shows as usual. |
| AC13 | [test] | For every pack folder under `docs/factory/` on this branch, `packView` returns a view without an error, and the view has the Overview tab. No value of an earlier pack is pinned. |
| AC14 | [test] | Pack text never reaches the page as markup. A pack with `<script>` and `<img onerror=…>` in a `## Summary` line, a `## What changes` line, an answer, a question title, a verdict paragraph, an event's text and stage, and the frontmatter values `tier`, `proved`, a `failing` id, a `blocking` id, a `charges` id and a `charges` ruling gives a pack view in which no field that `CONTRACT.md` marks as HTML holds a raw `<script` or `<img`. |
| AC15 | [reading] | `factory/dashboard/CONTRACT.md` states every field this job adds or changes, marks each as HTML or text, and names no field or rule the renderer no longer has. The Svelte side uses `{@html}` only on fields the contract marks as HTML. |
| AC16 | [reading] | `factory/dashboard/pack.mjs` holds no code for these old-pack rules, and the dashboard's test files hold no test of them: a trial's tier, verdict, charges or blocking count from prose or ruling headings; failing rows from the tables of `verify.md`; `state.md` `verify` in the pack view; the first paragraphs of `## Problem` as an Overview block; `## Behaviour` or `## Behavior` as *What changes* or as an open Spec section; a `Superseded by` paragraph; a plain `Answer:` paragraph as the answer; an event line without a stage. The test `AC54: the six packs render, with the approved pins` is replaced by the test of AC13. |
| AC17 | [reading] | The diff changes no file under `docs/factory/` outside `docs/factory/423-pack-format-answer-first-files/`: `git diff --name-only $(git merge-base main HEAD)..HEAD -- docs/factory` lists only paths under that folder. |
| AC18 | [test] | `pnpm --dir factory/dashboard test`, `pnpm --dir factory/dashboard check` and `pnpm --dir factory/dashboard build` pass. |

### The pack format in `format.md`

| AC | Check | Criterion |
|---|---|---|
| AC19 | [reading] | `.claude/skills/factory/format.md` defines `spec.md` as its frontmatter (unchanged) and these `##` sections in this order: `Summary` (at most five lines: what changes, what stays out, the risk tier, how many criteria and how they are checked); `Problem`; `What changes` (what someone can observe once the job is done, with a link to `design.md` for how); `Must never happen` (the guarantees the trial checks first, each linked to its criteria and the questions behind it); `Acceptance criteria`; `Out of scope`; `Risk` (the rows of `risk.md` the change touches and the tier). |
| AC20 | [reading] | `format.md` defines *Acceptance criteria* as one table per group, each group under a `###` heading, with the columns `AC`, `Check` and `Criterion` in that order. *Check* is one of `[test]`, `[reading]`, `[screenshot]`, `[after apply]`. Ids are `AC1`, `AC2`… across the whole spec. The criterion text is complete; nothing is shortened. |
| AC21 | [reading] | `format.md` lists `design.md`, written by factory-spec and checked by factory-enrich: how the builder carries out the spec, that is its outputs, rules, order of steps and scripts. |
| AC22 | [reading] | `format.md` says `context.md` has a `## Glossary` section holding the words the job uses, and that `spec.md` links there instead of defining words inline. |
| AC23 | [reading] | `format.md` defines `questions.md` as `## Open` then `## Answered`, each entry `### Q<n>: <title>`. An answered entry's first paragraph is `**Answer:** <answer> (user)` or `**Answer:** <answer> (enrich)`, and the reasoning and options come after it. An entry that a later answer replaces gets ` [superseded by Q<n>]` at the end of its heading. |
| AC24 | [reading] | `format.md` says `build.md` and `verify.md` hold every round under `## Round <n>`, round 1 included, the newest round first in the file, and that a build round has the `###` entries `What changed`, `Oath`, `Gate` and `Left running`. |
| AC25 | [reading] | `format.md` defines `verify.md`. Frontmatter `proved: <n>/<m>`: the acceptance criteria proved as of the newest round over the spec's criteria, the same value as `state.md` `verify`, never a count of table rows, since a retrial's matrix may group or split criteria. Frontmatter `failing`: the list of ids of the criteria whose result is fail as of the newest round, `[]` when none. Then, before the first `##`, the line `<n>/<m> proved` followed by the failing rows. Then the rounds, each with its acceptance matrix and, below it, its manual checklists. |
| AC26 | [reading] | `format.md` defines `trial-<n>.md`. Frontmatter `tier`, one of `low`, `medium`, `high`; `blocking`, the list of ids of the blocking charges, `[]` when none; `charges`, a map with one entry per charge ruled, the charge id to its ruling, the ruling one of `guilty`, `unproven`, `acquitted`, `escalated`. The first `##` section is `Verdict`, whose first paragraph gives the tier and the blocking charge ids or `No blocking charges`, followed by one line per blocking charge. Testimony, charges, rebuttals and rulings come after it. It also says these three fields keep their names and shapes when #409 moves them to `trial-<n>/rulings.md`. |
| AC27 | [reading] | `format.md` defines the event line as `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>`, with `<stage>` one of `spec`, `enrich`, `build`, `trial`, `pr`, `apply`. The stage is the job's `state.md` `stage` when the line is written, with `review` written as `trial`, and `apply` for the lines of an approved apply step. A line written once the job is `done` or `abandoned` carries the stage the job was in before it ended ([Q4](questions.md#q4-which-stage-does-an-event-line-carry-once-the-job-is-done-or-abandoned)). It says the dashboard skips a line without a stage. |
| AC28 | [reading] | `format.md` states these writing rules: a file has one `#` heading or none, and a file written in pieces uses `##` for each piece; a file that is mostly a table opens with a lead above the table, giving the counts and the items that need the owner; every file puts its answer first. |
| AC29 | [reading] | `format.md` says that from this format on a field, a section or a line format is only ever added: none is renamed, removed or given a new meaning. It says the packs of jobs before #423 keep the format they were written in, are not converted, and that the dashboard does not read their old forms. Its opening no longer says the dashboard reads old jobs. |
| AC30 | [reading] | `format.md`, *How the dashboard folds a pack*, matches the renderer: the `spec.md` row names `Summary`, `Problem`, `What changes` and `Must never happen` as the sections that start open; the `questions.md` row says an entry is not a fold, shows its answer in full and keeps the rest in a folded *Context*. |

### The writers follow it

| AC | Check | Criterion |
|---|---|---|
| AC31 | [reading] | `.claude/agents/factory-spec.md` tells the agent to write `spec.md` with the sections of AC19 and the tables of AC20, `design.md` (AC21) and `context.md` with its Glossary (AC22), and points to `format.md` for the exact format instead of restating it. Its description names `design.md`. Its own event line carries the stage (`[spec]`). |
| AC32 | [reading] | `.claude/agents/factory-enrich.md` checks the new sections (its risk check names *Risk*, or *Expected risk* in a spec written before this change), checks `design.md`, and records its own answers and open questions in the form of AC23. Its own event line carries the stage (`[enrich]`). |
| AC33 | [reading] | `.claude/agents/factory-builder.md` has the builder read `design.md`, write each round as `## Round <n>` above the earlier rounds with the `###` entries of AC24, and write stage-tagged event lines. The `gate rows from config.local.md` line of #429 stays, under `Gate`. |
| AC34 | [reading] | `.claude/skills/factory/SKILL.md` has the foreman do these: write event lines in the form of AC27, its own examples included, and tell each subagent to; record interview questions and later decisions in the form of AC23, adding the superseded tag when an answer replaces an earlier one; name `design.md` beside `spec.md` and `context.md` as what `factory-spec` writes (step 2); read the spec's *Risk* section for the high-risk check of step 3 (*Expected risk* for a job whose spec was written before this change); rewrite the `proved` and `failing` frontmatter and the lead of `verify.md` whenever it changes a row's result (*Status of one job*, the manual rows of step 5), and in a `verify.md` written before this change, one with no `proved` frontmatter, change only the row and add no frontmatter or lead (AC29); take the newest round's matrix for the PR body (step 6). `.claude/agents/factory-router.md`'s event line carries the stage too. |
| AC35 | [reading] | `.claude/skills/trial/SKILL.md`, factory mode: the record `trial-<n>.md` gets the frontmatter of AC26 and its `## Verdict` as the first section once the verdict is known, uses `##` for each piece with no second `#`, and its event example is in the form of AC27. The values of `charges` are the ruling words of `.claude/skills/trial/judge.md`; that file changes only if it must to keep them the same words. |
| AC36 | [reading] | `.claude/skills/trial/prosecutors/evidence.md`, *Verify*: `verify.md` is written in the form of AC25, each round under `## Round <n>` above the earlier ones, with the frontmatter and the lead rewritten for the newest round. The spec's *Check* tag names the proof to look for: `[test]` a test that bites, `[screenshot]` an exhibit, `[reading]` the file and lines read, `[after apply]` a `waiting` row until apply has run. A spec without tags is verified as today. |

## Out of scope

- Converting any pack already in `docs/factory/` (Q3). Those packs keep their format.
- Any fallback for an old pack in the dashboard (Q3). What the board shows for a file that is not in the new format is not pinned, beyond what AC6, AC8, AC9 and AC13 say.
- Trial rounds as folders, `rulings.md` and the charges script: #409. This job only keeps the three field names stable for it (AC26).
- The Timeline tab's layout. The per-day table and the graphical timeline belong to #406. The stage is parsed and carried (AC9, AC10), not drawn.
- Search across the job (#407) and an Analytics tab (#411).
- Any summary the dashboard writes itself. The Overview shows only what the pack says (#421 `questions.md` Q7).
- The job list, the sheet's frame, the fold behaviour and the reading styles that #422 built, except where a criterion above names a change.
- App code, `README.md` and the app's gate checks. The builder runs the dashboard's three commands (AC18) and says in `build.md` that the app checks are skipped and why (#421 `questions.md` Q9).
- By-hand `/trial` records under `.scratch/trials/`. Their layout is unchanged, except that `verify.md` follows the one *Verify* brief (AC36).

## Risk

No row of `.claude/skills/trial/risk.md` above Low matches. The diff stays in `factory/dashboard/`, a local dev tool, and in the markdown of the factory and trial skills and the factory agents. It touches no stored app data, no Tauri IPC, no app store and no `extension/`. The *Shared frontend state* row names the app's `src/lib/`, not the dashboard's.

Tier: **low**. The diff touches `.svelte` files (`Overview.svelte`, and `JobSheet.svelte` if the Timeline's event shape needs it), so the panel adds **ui** and **ux**. Security hunts the general list only, chiefly pack text reaching `{@html}` (AC14, AC15).

Two things the trial should know:

- The dashboard stops reading old packs on purpose (Q3). After the merge, the board shows no events, no trial result and no Overview blocks for the packs of earlier jobs. That is the accepted cost, not a compatibility charge. `AGENTS.md` *Compatibility* covers data Myna stores, and a pack is not that.
- Job #384 is in the spec stage with a pack in the old format. Its writers switch format when this merges, and its spec has *Expected risk* if it was written before (AC32, AC34).
