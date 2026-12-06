---
id: 406
title: "Dashboard: readable timeline and Gantt chart"
issue: https://github.com/dhruvsaxena1998/myna/issues/406
created: 2026-12-06
---

## Summary

The job sheet's Timeline tab becomes one view of where a job's time and money went: headline numbers, a Gantt chart, a per-step table and the raw events as one table per day. It takes in #411, so there is no Analytics tab.
Out: any change to the analytics endpoint, to what the factory records, and to the other tabs.
Risk tier: low. The diff stays in `factory/dashboard/`, one sentence of `format.md` and two wiki pages.
46 criteria: 30 `[test]`, 8 `[screenshot]`, 7 `[reading]`, 1 `[after apply]`. Three non-blocking questions are open (Q12, Q13, Q14), and the criteria are written with their recommended options.

## Problem

The Timeline tab lists a job's events as one flat list, newest first. The owner cannot see how long each stage took, where the job waited for an answer, or where a run stopped.

Since #405 the dashboard server knows each step's run time, agents, tokens and cost (`GET /api/jobs/<id>/analytics`), and nothing shows them. #411 planned an Analytics tab for these numbers. The owner chose one view in place of two tabs ([Q4](questions.md)).

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

The Timeline tab shows four parts, top to bottom ([Q9](questions.md)):

1. **Headline numbers.** Wall time, cost, total tokens, subagents and foreman cost.
2. **The chart.** One lane per kind of work on a time axis: Spec, Enrich, Build, Trial, PR/Merge and Waiting on owner, and Apply when the job has an apply stretch. There is no Foreman lane ([Q2](questions.md)).
   - The stage bars come from the job's steps. A job without steps uses the fallback: the `[stage]` tags of `events.md`, then the actors ([Q1](questions.md)).
   - The Waiting on owner bars and the Apply bars come from `events.md` in both cases.
   - Each stage bar is labelled with its run time, agent count and cost, or `not measured` ([Q3](questions.md)).
   - Hover or keyboard focus on a bar opens the hover panel: the bar's time span, its duration, its events, and its agents with model, tokens and cost. The PR/Merge bar also lists the foreman.
   - While the job is active, the last stage bar ends at the present time and has a `running` mark. The chart refreshes while the sheet is open ([Q5](questions.md)).
   - A stop marker on the axis marks each stopped run, gate failure and `rounds exhausted` line, each kind with its own glyph ([Q8](questions.md)).
   - The lane colours are slots 1 to 7 of the dataviz reference palette, in lane order, in light and dark.
3. **The per-step table.** One row per stage bar: step, run time, agents, tokens with an inline bar, cost. A row opens to one line per agent with model, tokens and cost. The foreman has its own row.
4. **The raw events.** One table per day, newest day first, oldest event first inside a day ([Q7](questions.md)). Each row has the time, the time since the event before it, the actor and the text. A gap of 30 minutes or more is highlighted.

A value with no usage record behind it reads `not measured`. Run times always show ([Q10](questions.md)).

The tab is present whenever `events.md` has content, as today. Usage data plays no part in that ([Q10](questions.md)).

The PR closes #406 and #411 ([Q11](questions.md)). The comment on #411 that points to this job is already posted.

## Must never happen

- A value that was not measured shows as `0`, `$0.00` or an empty cell. Criteria: [AC5](#headline-numbers), [AC9](#chart-lanes-and-bars), [AC32](#the-per-step-table), [AC35](#the-per-step-table). Questions: [Q10](questions.md), and #405 Q10.
- A job with no usage data loses its Timeline tab, its chart or its run times. Criteria: [AC1](#the-tab), [AC3](#the-tab), [AC6](#headline-numbers), [AC13](#chart-lanes-and-bars). Questions: [Q1](questions.md), [Q10](questions.md).
- Event text, an actor, an agent name or a model name reaches the page as HTML. Criterion: [AC27](#the-hover-panel).
- The job adds a dependency to `factory/dashboard/package.json`. Criterion: [AC18](#chart-lanes-and-bars). Question: [Q6](questions.md).

## Acceptance criteria

`timeline()` is the pure function of [`design.md`](design.md#the-model). A `[test]` row on the chart, the table or the raw events is a test of what `timeline()` returns. The formats of durations, costs and tokens are in [`design.md`, *Formats*](design.md#formats).

### The tab

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given a pack whose `events.md` has content, `packView` returns one tab with key `timeline` and label `Timeline`, and no tab with key `analytics`. |
| AC2 | [screenshot] | The Timeline tab of a measured job, in light and in dark: the headline numbers, the chart, the per-step table and the raw events, in that order from the top. |
| AC3 | [screenshot] | The Timeline tab of a job whose `state.md` has neither `sessions` nor `steps`, in light and in dark: the same four parts, with the chart drawn from the fallback, the run times shown, and `not measured` for agents, tokens and cost. |

### Headline numbers

| AC | Check | Criterion |
|---|---|---|
| AC4 | [test] | Given analytics with `wall_ms: 2184000`, `cost_usd: 10.19`, `tokens.total: 1234567`, `subagents: 5` and `foreman.cost_usd: 1.21`, the headline holds, in this order, wall time `36 min`, cost `$10.19`, total tokens `1.23M`, subagents `5` and foreman cost `$1.21`. |
| AC5 | [test] | Given analytics where `cost_usd`, `tokens`, `subagents` or `foreman` is `null`, the headline value of each null field is `not measured`. Given `subagents: 0` on a measured job, the value is `0`. |
| AC6 | [test] | Given a job without steps (`wall_ms: null`, `steps: []`) and events from `09:00` to `11:30` on one day, the headline wall time is `2 h 30 min` and the other four values are `not measured`. |

### Chart: lanes and bars

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | Given analytics with the steps `spec`, `enrich`, `build` round 1, `review` round 1, `build` round 2 and `pr`, the chart has one stage bar per step, in the lanes Spec, Enrich, Build, Trial, Build and PR/Merge. Each bar starts at its step's `start` and ends at `start` plus `run_ms`. |
| AC8 | [test] | The chart's lanes are in the order Spec, Enrich, Build, Trial, PR/Merge, Waiting on owner, Apply. A lane with no bar is absent. No lane is named Foreman, for any input. |
| AC9 | [test] | A stage bar's label is its run time, its agent count and its cost: `16 min · 1 agent · $5.88`, `5 min · 2 agents · $2.29`. When the step's `agents` or `cost_usd` is `null`, the label is the run time and `not measured`: `11 min · not measured`. A Waiting on owner bar and an Apply bar are labelled with their duration only. |
| AC10 | [test] | A Waiting on owner stretch is the time between two consecutive events in each of these cases: the later event's actor is `user`; the later event's text contains `approved by owner` or `approved by the owner`; the earlier event is a `foreman` line whose text contains `waiting on` or `waiting for`. Given `10:00 [pr] foreman: PR opened; waiting on the owner's review` and `12:00 [pr] user: approved`, the Waiting on owner lane has one bar from 10:00 to 12:00. A `foreman` line that reads `status: AC37 waiting to pass` starts no stretch. |
| AC11 | [test] | A Waiting on owner stretch shorter than 2 minutes is not in the Waiting on owner lane. With steps, its events stay with the stage bar of that time. In the fallback, its time and events join the stretch before it. A stretch of exactly 2 minutes is in the lane. |
| AC12 | [test] | Given two consecutive events at different times where the later one is tagged `[apply]` and its actor is not `user`, the chart has an Apply lane with one bar between them. A job with no such pair has no Apply lane. |
| AC13 | [test] | Fallback, tagged lines. Given a job without steps and events tagged `[spec]`, `[enrich]`, `[build]`, `[trial]`, `[build]` and `[pr]`, none by `user`, the time before each event is a stage bar in the lane of that event's tag, `trial` in Trial and `pr` in PR/Merge. Consecutive stretches of one lane are one bar. |
| AC14 | [test] | Fallback, lines in the older form. Given a job without steps and lines with no stage tag, the time before each line goes to the lane of its actor: `router`, `spec` and `research` to Spec, `enrich` to Enrich, `builder` and `gate` to Build, `trial` to Trial. A line by any other actor except `user` joins the stretch before it, and goes to Spec when no stretch is before it ([Q13](questions.md)). A tag wins over the actor when a line has both. |
| AC15 | [test] | Given a job without steps and fewer than two events, `timeline()` returns no chart, and the tab shows `Not enough events to draw a chart.` in the chart's place. The raw events still show. |
| AC16 | [screenshot] | The chart of a measured job with two build rounds, in light and in dark: every lane has its name at the left, every stage bar that has room shows its label, and the axis has its tick labels. |
| AC17 | [reading] | The lane colours are slots 1 to 7 of the reference palette in lane order, with the light and the dark hex values of [`design.md`, *Colours*](design.md#colours), declared once in `factory/dashboard/src/app.css`, with the label ink colour of each lane from the same table. The dark values apply under the `.dark` class. |
| AC18 | [reading] | The chart is SVG written in a Svelte component. `factory/dashboard/package.json` has the same `dependencies` and `devDependencies` as on `main`. |
| AC19 | [test] | The axis ticks are on whole hours. For a chart of 12 hours or less, the step is 1 hour. For a longer chart, the step is the smallest of 2, 3, 6, 12 and 24 hours that gives at most 12 ticks. A tick's label is its time as `HH:MM`, and a tick at `00:00` shows the date as well ([Q14](questions.md)). |

### A job that is still running

| AC | Check | Criterion |
|---|---|---|
| AC20 | [test] | Given an active job and a present time `now`, the last stage bar ends at `now`, its `running` flag is true and its run time is counted to `now`. Given a job that is done or abandoned, no bar has the flag. |
| AC21 | [test] | Given an active job whose last event is a `foreman` line that contains `waiting on` or `waiting for`, the Waiting on owner lane has a bar from that event to `now`. |
| AC22 | [reading] | While the sheet shows the Timeline tab's job, the tab requests the analytics again each time the server reports a file change, and every 30 seconds while the job is active. The timer stops when the sheet closes, when another job opens and when the job is done or abandoned. |
| AC23 | [screenshot] | The chart of an active job: the last stage bar reaches the right edge of the axis and has the word `running` beside it. |

### The hover panel

| AC | Check | Criterion |
|---|---|---|
| AC24 | [test] | Each bar carries what the hover panel shows: its lane name, its time span as `HH:MM to HH:MM`, its duration, its first six events as time, actor and text, the count of the events beyond six, and one line per agent with name, model, tokens and cost. An event belongs to the last stage bar that started at or before the event's minute. |
| AC25 | [test] | The last PR/Merge bar also carries the foreman's line: model, tokens and cost, or `not measured` when `foreman` is `null`. No other bar carries it. |
| AC26 | [screenshot] | The hover panel open on a Build bar of a measured job: the span, the duration, the events and the agents with model, tokens and cost. |
| AC27 | [reading] | Each bar and each stop marker can take keyboard focus, and focus opens the same panel as hover. The panel, the bar labels and the tables show event text, actors, agent names and model names as text, never through `{@html}`. |

### Stop markers

| AC | Check | Criterion |
|---|---|---|
| AC28 | [test] | The chart has one stop marker per event of these kinds, each with its kind, its time and the event's text. Kind `stopped`: a `foreman` line whose text matches `stopped`, then later `timeout`. Kind `gate`: a line by any actor whose text contains `gate fail`. Kind `rounds`: a line by any actor whose text contains `rounds exhausted` or `rounds-exhausted`. Matching ignores case. |
| AC29 | [test] | These lines give no marker: `foreman: spec passed; stopped before build at the user's request`, `builder: gate pass`, `foreman: main passed the gate at d9852c9`. |
| AC30 | [screenshot] | A chart with one marker of each kind: each is a vertical line on the axis with its own glyph and a short word (`stop`, `gate`, `rounds`), so that the kind does not depend on colour alone. |

### The per-step table

| AC | Check | Criterion |
|---|---|---|
| AC31 | [test] | The table has one row per stage bar, in order of start, with the columns step, run time, agents, tokens and cost. The step is the lane name, with the round on Build and Trial rows that have one: `Spec`, `Enrich`, `Build r1`, `Trial r1`, `Build r2`, `PR/Merge`. Waiting on owner and Apply bars have no row. |
| AC32 | [test] | Given a step with `agents: null`, `tokens: null` and `cost_usd: null`, its row shows its run time, and `not measured` for agents, tokens and cost. Every row of a job without steps is such a row. |
| AC33 | [test] | A row's inline bar has the share `tokens.total` divided by the largest `tokens.total` of the rows, the Foreman row included. A row with no measured tokens has no inline bar. |
| AC34 | [test] | A row opens to one line per entry of the step's `agent_rows`, in the order given: name, model, tokens and cost. A `null` name shows as `unnamed`, and a `null` model, tokens or cost as `not measured`. |
| AC35 | [test] | The foreman has its own row, the last one, named `Foreman`, with its model, tokens and cost and no run time or agent count. When `foreman` is `null`, its tokens and cost read `not measured`. |
| AC36 | [screenshot] | The table of a measured job with one row open, in light and in dark. Each row's inline bar has the colour of its lane in the chart. |

### The raw events

| AC | Check | Criterion |
|---|---|---|
| AC37 | [test] | The raw events are grouped by day, the newest day first. Inside a day the oldest event is first. |
| AC38 | [test] | Each row has the time as `HH:MM`, the time since the event before it, the actor and the text. The time since is counted across days, and reads `+12 min` or `+1 h 5 min`. The first event of the job has none. |
| AC39 | [test] | A row whose time since the event before it is 30 minutes or more is flagged as a long gap. A row at 29 minutes is not. |
| AC40 | [test] | Given an `events.md` with stage-tagged lines and lines in the older form, the `timeline` tab's `events` holds the tagged lines only, its `note` reads as today, and its new `older` field holds the older lines as time, actor and text. The raw event tables list the tagged lines only ([Q12](questions.md)). |
| AC41 | [screenshot] | The raw events of a job that ran on two days, in light and in dark: two tables with their dates, and a highlighted gap that a reader can tell from the other rows without colour, by its weight or a mark. |

### Errors

| AC | Check | Criterion |
|---|---|---|
| AC42 | [reading] | When the analytics request fails, the tab keeps the analytics it last received. With none, it draws the chart from the fallback, shows `not measured` for the usage values, and shows the line `Couldn't load usage (<error>).` above the headline numbers. |

### The contract and the close

| AC | Check | Criterion |
|---|---|---|
| AC43 | [reading] | `factory/dashboard/CONTRACT.md` states the `older` field of the `timeline` tab and has a section for the Timeline tab: what it reads from `/view` and from `/analytics`, and that all of it is text. |
| AC44 | [reading] | `.claude/skills/factory/format.md` gains one sentence in *`events.md`*: the Timeline chart of a job without `steps` places the lines without a stage by actor. No other sentence of the file changes. |
| AC45 | [test] | `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` pass, and the test run includes the new timeline tests. |
| AC46 | [after apply] | After the PR merges, issues #406 and #411 are both closed. |

## Out of scope

- The analytics endpoint and `server.mjs`. The tab reads what #405 returns and changes nothing there.
- A Foreman lane ([Q2](questions.md)), and a separate Analytics tab ([Q4](questions.md), [Q9](questions.md)).
- #411's *group* column (Spec, Build, Review, Foreman). Q9 lists the table's columns without it. The lane colour of the inline bar shows the group.
- A note about `shared_with`, the jobs that share a session with this one. Nobody asked for it.
- A fixed wording for the foreman's lines about a stopped run, a failed gate or used-up rounds. The markers match the wording in use today.
- Names for trial agents. They start as `general-purpose`, and their lines show the name the endpoint gives.
- The Overview's *Latest* list and every other tab.
- The older-form lines in the raw event tables, unless the owner answers Q12 with (b).

## Risk

No row of [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md) above Low matches. The diff stays in `factory/dashboard/` (a local dev tool), one sentence of `format.md` and two wiki pages. It touches no stored data of the app, no Tauri command and no `extension/`. The *Shared frontend state* row names the app's `src/lib/`, not the dashboard's.

Tier: **low**. The diff touches `.svelte` files, so the panel adds **ui** and **ux**. Security hunts the general list only: event text and agent names that reach the page (AC27).

The builder takes the recommended options of Q12, Q13 and Q14 unless the owner answers first, so the PR waits for `/factory approve 406` whatever its tier.
