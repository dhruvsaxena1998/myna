# Context

- [Issue #406](https://github.com/dhruvsaxena1998/myna/issues/406): the job. Its criteria were written before #405, so the owner's answers replace three of them: the source of the bars (Q1), the Foreman lane (Q2) and the single kind of stop marker (Q8). Its second comment proposes the usage on the bars, which Q3 confirms.
- [Issue #411](https://github.com/dhruvsaxena1998/myna/issues/411): the Analytics tab, taken into this job (Q4). Its headline numbers and its per-step table come in as Q9 reshaped them. Its rule "the tab appears only with measured data" is replaced by Q10. Its *group* column is not in Q9's list of columns.
- [`questions.md`](questions.md): the authority. Q1 gives the source of the bars and the fallback. Q2 gives the lanes. Q3 gives the bar labels and the hover panel. Q5 gives the running bar and the refresh. Q6 forbids a new dependency. Q7 orders the raw events. Q8 gives the three kinds of stop marker. Q9 gives the layout. Q10 gives `not measured`. Q11 closes #411. Q12 to Q14 are open and non-blocking.
- The prototype, branch `origin/prototype/396-pack-view`, file `factory/dashboard/proto-396/index.html`: the look the owner saw. `segments` is the stretch builder with the 2-minute fold, `PHASE` maps an actor to a lane, `isFail` finds a stopped run, `timelineA` draws the Gantt chart, `analyticsA` draws the per-step table. It is throwaway and is not merged.
- [`factory/dashboard/src/lib/JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte): the job sheet. Its last `{:else}` branch draws the Timeline tab today, as a flat list. Its effect reloads the pack view when `version` changes, which is the server's file-change signal.
- [`factory/dashboard/pack.mjs`](../../../factory/dashboard/pack.mjs): `parseEvents` reads the stage-tagged lines, `olderEvents` counts the lines in the older form, and the `timeline` branch of `packView` builds the tab.
- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `analytics()` answers `GET /api/jobs/<id>/analytics`. Per step it gives `stage`, `round`, `start`, `run_ms`, `agents`, `tokens`, `cost_usd` and `agent_rows`. For the job it gives `measured`, `wall_ms`, `tokens`, `cost_usd`, `subagents` and `foreman`. The last step of a running job ends at the server's present time. The file does not change.
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): the types of the pack view and the `api` object. It has no call for the analytics yet.
- [`factory/dashboard/src/lib/list.ts`](../../../factory/dashboard/src/lib/list.ts) and [`list.test.mjs`](../../../factory/dashboard/list.test.mjs): the model for `timeline.ts` and its test. Node runs the `.ts` file by stripping its types, so the Svelte side and the test share one copy.
- [`factory/dashboard/CONTRACT.md`](../../../factory/dashboard/CONTRACT.md): states what `pack.mjs` gives the Svelte side, and which fields are text. It changes with both sides.
- [`factory/dashboard/src/app.css`](../../../factory/dashboard/src/app.css): the colour variables in `:root` and `.dark`. Dark mode is the class `dark` on `<html>`, not a media query.
- [`factory/dashboard/package.json`](../../../factory/dashboard/package.json): `test` names each test file. The repo's gate does not run it.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): *`events.md`* gives the line format, the stage words and the actors, and says the dashboard skips a line without a stage. *Runtime state* gives `steps`. The file is add-only.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): *Every step* says when the foreman writes an event line. It fixes no wording for a wait, a stopped run or used-up rounds, so the patterns of the design come from the lines in the packs under `docs/factory/`.
- The `dataviz` skill, `references/palette.md`, *Categorical palette*: the eight colour slots and their order. The skill is bundled with Claude Code and is not in the repo, so [`design.md`, *Colours*](design.md#colours) copies the seven values the job uses.
- [#405 spec](../405-record-each-jobs-usage-through/spec.md) and [#405 Q10](../405-record-each-jobs-usage-through/questions.md): the shape of the analytics answer, and the rule that a value with no record is `null`, never 0.
- [#423 Q3](../423-pack-format-answer-first-files/questions.md): the dashboard reads only the new pack format. Q1 of this job makes one exception, for the chart of a job without steps. Q12 asks how far it goes.
- [ADR 0004: software factory](../../adr/0004-software-factory.md): the dashboard is read-only. The tab only reads.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row above Low matches. `.svelte` files add the ui and ux prosecutors.
- [`AGENTS.md`](../../../AGENTS.md): *Compatibility* is about data the app stores and does not apply here. *Shipping* requires the wiki update in the same commit. `README.md` describes the app and does not change.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the two area pages the job updates.
- [`GLOSSARY.md`](../../../GLOSSARY.md): product terms only. It has no factory terms and does not change.

## Wiki pages

- `docs/wiki/factory/dashboard.md`: what the Timeline tab shows (headline numbers, the chart and its lanes, the per-step table, the raw events per day), the requirement that an unmeasured value reads `not measured`, and the decisions of Q1, Q2, Q4 and Q6 with their turned-down options
- `docs/wiki/factory/usage.md`: the Timeline tab is where the dashboard shows what the analytics endpoint returns

## Glossary

[`GLOSSARY.md`](../../../GLOSSARY.md) holds product terms and none of these. *Foreman*, *pack* and *trial* come from ADR 0004 and the factory skill.

| Word | Meaning |
|---|---|
| Owner | The person who answers the factory's questions and approves its merges. The factory skill calls this person the user. |
| Foreman | The session that runs a factory job and talks to the owner. Its usage is counted apart from the agents it starts. |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/`. |
| Job sheet | The panel the dashboard opens for one job, with one tab per pack file or group of files. |
| Timeline tab | The job sheet's tab for `events.md`, key `timeline`. |
| Event | One line of `events.md`: time, stage, actor, text. |
| Stage tag | The `[<stage>]` of an event line: `spec`, `enrich`, `build`, `trial`, `pr` or `apply`. |
| Older form | An event line without a stage tag, `YYYY-MM-DD HH:MM <actor>: <text>`, as packs before #423 have. |
| Step | One visit of a job to a stage: one entry of `state.md` `steps`, and one entry of the analytics answer's `steps`. Build and review have one step per round. |
| Analytics | The answer of `GET /api/jobs/<id>/analytics` (#405). |
| Measured | A value with usage records behind it. An unmeasured value is `null` in the analytics and reads `not measured` on the page. |
| Lane | One horizontal row of the chart, for one kind of work. |
| Bar | One block in a lane, from a start time to an end time. |
| Stage bar | A bar in the Spec, Enrich, Build, Trial or PR/Merge lane. With steps there is one per step. |
| Stretch | The time between two or more consecutive events that falls to one lane. |
| Fallback | How the chart finds its stage bars for a job without steps: from the stage tags of `events.md`, then from the actors. |
| Fold | To join a Waiting on owner stretch shorter than 2 minutes to the stretch before it. |
| Active job | A job whose stage is neither `done` nor `abandoned`. |
| Stop marker | A mark on the chart's axis at the time of an event that reports a stopped run, a gate failure or used-up rounds. |
| Hover panel | The box that opens at a bar or marker under the pointer or the keyboard focus. |
| Headline numbers | The five values at the top of the tab: wall time, cost, total tokens, subagents and foreman cost. |
| Wall time | The time from the job's first step to its end, or to the present while it runs. |
| Per-step table | The table with one row per stage bar and one row for the foreman. |
| Inline bar | The small bar in a row of the per-step table whose width is the row's share of tokens. |
| Raw events | The events as written, one table per day. |
| Long gap | 30 minutes or more between an event and the one before it. |
| Reference palette | The categorical colours of the dataviz skill, eight slots in a fixed order with a light and a dark value each. |
| Tier | The job's risk: low, medium or high, from `.claude/skills/trial/risk.md`. |
