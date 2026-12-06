## Open

## Answered

### Q1: Where do the Gantt bars come from?

**Answer:** From `state.md` `steps` for the stage bars. Jobs without `steps` (before #405) fall back to `[stage]` tags, then actors, in `events.md`. (user)

Options were: (a) `steps` with the fallback, (b) `events.md` tags and actors only, as the issue was written before #405, (c) `steps` only, with no chart for older jobs. `steps` gives exact stage starts for every job since #405, and the fallback keeps a chart for older jobs.

### Q2: Which lanes?

**Answer:** Spec, Enrich, Build, Trial, PR/Merge and Waiting on owner, with Apply only when the job has an apply step. No Foreman lane. (user)

`steps` has no waiting stage, so the Waiting on owner lane comes from `user` events and the foreman's waiting lines in `events.md`. A Foreman lane would mostly be noise; the foreman's cost shows on hover of the PR/Merge bar instead.

### Q3: Cost and tokens on the bars?

**Answer:** Yes. Each bar is labelled with its run time, agent count and cost, or "not measured". Hovering a bar lists its events and its agents with model, tokens and cost. (user)

The data comes from `GET /api/jobs/<id>/analytics` (#405). Cost is the better single number: token totals are mostly cache reads.

### Q4: Keep #411 (Analytics tab) separate or fold it in?

**Answer:** Fold #411 into this job as one view, and close #411. (user)

The recommendation was to keep #411 separate with shared colours. The owner chose one view.

### Q5: A job that is still running?

**Answer:** Yes. The last bar grows to now with a "running" mark, and the chart refreshes while the job sheet is open. (user)

### Q6: How is the chart drawn?

**Answer:** Hand-written SVG in Svelte, ported from the #398 prototype. No new dependency. (user)

### Q7: Order of the raw event table?

**Answer:** Newest day first; within a day, oldest event first. (user)

### Q8: Which stop markers?

**Answer:** Mark stopped runs (timeouts), gate failures and `rounds-exhausted`, each with its own glyph. (user)

### Q9: Layout of the combined tab?

**Answer:** One tab, still named Timeline, top to bottom: headline numbers (wall time, cost, total tokens, subagents, foreman cost); the Gantt chart; a per-step table (step, run time, agents, tokens with an inline bar, cost), each row expanding to one line per agent with model, tokens and cost, and the foreman on its own row; then the raw events, one table per day. No separate Analytics tab. (user)

### Q10: Jobs with no usage data?

**Answer:** The Timeline tab always shows. Unmeasured values read "not measured", never zero; run times still show. (user)

#411 had the Analytics tab appear only with measured data. With one tab, the #405 rule applies instead: `null` means not measured, never zero.

### Q11: Closing #411?

**Answer:** The PR closes both #406 and #411, and #411 gets a comment pointing to this job. (user)
