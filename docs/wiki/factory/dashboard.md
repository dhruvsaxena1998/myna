# Factory dashboard

`pnpm factory:dash` serves the factory's board on `localhost:4317`. This page says what the board shows and what it may write.

## How it works today

- The foreman starts the dashboard at the start of each command when it isn't up. `/factory ask` starts nothing. ([factory skill, *Every step*](../../../.claude/skills/factory/SKILL.md))
- The page is a job list in three sections: *Needs you*, *In progress* and *Done*. ([#422 spec](../../factory/422-dashboard-job-list-and-a/spec.md))
- A job is in *Needs you* while its `waiting` is set and it is neither done nor abandoned. The row says what the owner must do and which command does it. ([format.md, *Columns*](../../../.claude/skills/factory/format.md), [#422 spec](../../factory/422-dashboard-job-list-and-a/spec.md))
- The dashboard marks a job stalled after 30 minutes without a heartbeat. ([config.md, *Merge*](../../../.claude/factory/config.md), [ADR 0004](../../adr/0004-software-factory.md))
- A click on a row opens the job sheet on its Overview. The other tabs show the pack's files, each folded as `format.md` says. ([#422 spec](../../factory/422-dashboard-job-list-and-a/spec.md), [format.md, *How the dashboard folds a pack*](../../../.claude/skills/factory/format.md))
- The pack view reads only the format of `format.md`. A pack from before #423 shows the empty states of the fields it lacks. ([dashboard contract](../../../factory/dashboard/CONTRACT.md), [#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- The Questions tab shows a red `blocking` chip on an open question labelled `**Blocking:** yes`. An open question labelled `no`, or with no label, has no chip. ([#455 spec](../../factory/455-enrich-only-blocking-questions-stop/spec.md), [dashboard contract](../../../factory/dashboard/CONTRACT.md))
- The Timeline tab shows where a job's time and money went, top to bottom: five headline numbers (wall time, cost, tokens, subagents, foreman cost), a Gantt chart, a per-step table and the raw events, one table per day. ([#406 spec](../../factory/406-readable-timeline-and-gantt-chart/spec.md), [#406 Q9](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- The Trials tab is named Reviews when the pack has `review-<n>.md` files, and the overview's stand reads *Latest review*. ([#524](https://github.com/dhruvsaxena1998/myna/issues/524))
- The chart has one lane per kind of work: Spec, Enrich, Proof (from [#522](https://github.com/dhruvsaxena1998/myna/issues/522)), Tests (from [#523](https://github.com/dhruvsaxena1998/myna/issues/523)), Build, Trial, PR/Merge, Waiting on owner, and Apply when the job has an apply stretch. Its stage bars come from `state.md` `steps`. A job without `steps` falls back to the stage tags of `events.md`, then the actors. ([#406 Q1, Q2](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- Each stage bar is labelled with its run time, agent count and cost. Hover or keyboard focus opens its events and agents. A stop marker on the axis marks a stopped run, a gate failure or used-up rounds. ([#406 Q3, Q8](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- While a job runs, its last bar grows to the present time with a `running` mark, and the tab asks for the usage again every 30 seconds and on every file change. ([#406 Q5, Q16](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- The raw events show newest day first, oldest event first inside a day. A gap of 30 minutes or more is marked. ([#406 Q7](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- An open sheet updates when a pack file changes, and keeps the owner's tab and folds. ([#401 Q8](../../factory/401-dashboard-pack-view-tabs/questions.md))
- A red banner shows while `factory/state/main.md` says `main` is broken. ([format.md](../../../.claude/skills/factory/format.md))

### Requirements

- The dashboard writes no job file. It is read-only except for two things: it starts a job from the backlog in Terminal.app, and it stores usage records. ([ADR 0004](../../adr/0004-software-factory.md), [#405 Q15](../../factory/405-record-each-jobs-usage-through/questions.md))
- Pack text is rendered with raw HTML off. ([dashboard contract](../../../factory/dashboard/CONTRACT.md), [#401 spec](../../factory/401-dashboard-pack-view-tabs/spec.md))
- A usage value with no record behind it reads `not measured`, never `0`. The Timeline tab and its run times show for every job, measured or not. ([#406 Q10](../../factory/406-readable-timeline-and-gantt-chart/questions.md), [#405 Q10](../../factory/405-record-each-jobs-usage-through/questions.md))
- The Timeline tab shows event text, actors, agent names and model names as text, never as HTML. ([dashboard contract](../../../factory/dashboard/CONTRACT.md), [#406 spec](../../factory/406-readable-timeline-and-gantt-chart/spec.md))

### Decisions

- **Agents move cards by writing files.** Why: the board never sends commands to a running job. ([ADR 0004](../../adr/0004-software-factory.md))
- **A job list and a job sheet that folds, in place of the kanban board.** Why: the board and the full-length tabs showed too much text, and the owner skipped it. ([#422 spec](../../factory/422-dashboard-job-list-and-a/spec.md))
- **The dashboard reads only the new pack format.** Why: the owner dropped the old-pack fallbacks and their tests. Why not convert the old packs: they stay readable on GitHub. ([#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- **The board says why a value is missing.** Why: an empty field must not look like a state the job isn't in. ([#423 Q12](../../factory/423-pack-format-answer-first-files/questions.md))
- **A live update keeps the tab and folds.** Why: `events.md` changes at every milestone, and a reset would fold the sheet while the owner reads it. ([#401 Q8](../../factory/401-dashboard-pack-view-tabs/questions.md))
- **The `blocking` chip shows only the label the file holds.** Why: the open questions of packs from before #455 have no label and would all turn red. Why not a chip on every unlabelled open question, as the foreman counts them: the owner asked for the chip on blocking questions only. ([#455 Q6, Q12](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **The dashboard server receives the usage records.** Why: the owner chose the dashboard server as the receiver. ([#405 Q15](../../factory/405-record-each-jobs-usage-through/questions.md), [usage](usage.md))
- **One Timeline tab for time and usage, with no Analytics tab.** Why: the owner wanted one view of where the time and the money went. Why not #411's separate Analytics tab with shared colours, as recommended: the owner chose one view and closed #411. ([#406 Q4, Q9](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- **Stage bars from `steps`, with a fallback to `events.md`.** Why: `steps` gives the exact start of each stage for every job since #405, and the fallback keeps a chart for older jobs. Why not `events.md` alone, as the issue was written before #405, or `steps` alone with no chart for older jobs. ([#406 Q1](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- **No Foreman lane.** Why: it would be mostly noise. The foreman's cost shows on the PR/Merge bar's hover and in its own table row instead. ([#406 Q2](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
- **Hand-written SVG in Svelte, with no chart library.** Why: the owner asked for no new dependency, and the chart ports the #398 prototype. ([#406 Q6](../../factory/406-readable-timeline-and-gantt-chart/questions.md))
