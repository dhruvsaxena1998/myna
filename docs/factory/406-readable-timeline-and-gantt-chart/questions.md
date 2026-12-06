## Open

### Q12: Do event lines in the older form show in the raw event table?

**Blocking:** no — it changes only how packs from before #423 look, and a later change is one filter.

**Taken for the build:** (a) No. The table lists the stage-tagged lines and keeps the note.

Q1 lets the chart place lines without a `[stage]` tag by actor, for a job without `steps`. Today the dashboard skips those lines everywhere and says how many it skipped (`format.md`, *`events.md`*; #423 Q3).

- (a) No. The table lists the stage-tagged lines and keeps the note `<k> event lines in an older format aren't shown`. Only the chart of a job without `steps` reads the older lines.
- (b) Yes. The table lists the older lines too, and the note goes away.

Recommendation: (a). The Overview's *Latest* and the rule of #423 Q3 stay as they are, and the change to the pack view is one added field.

### Q13: In the fallback, where does a line go whose actor has no lane?

**Blocking:** no — it changes only the chart of jobs from before #405, and a later change is a few lines of one function.

**Taken for the build:** (a) The line joins the stretch before it; the first lines of a job go to Spec.

Q2 removed the Foreman lane. In the prototype, a `foreman` line with no stage tag went to that lane.

- (a) The line joins the stretch before it. The first lines of a job go to Spec. A job from before #423 then has a PR/Merge lane only when a line carries `[pr]`.
- (b) As (a), and a line whose text names a PR (`opened PR`, `merged`) goes to PR/Merge.

Recommendation: (a). It reads no free text, so a reworded line cannot move a bar.

### Q14: Which ticks does the time axis have on a job longer than 12 hours?

**Blocking:** no — a small detail of the chart, and a later change is one constant.

**Taken for the build:** (a) Hourly ticks up to 12 hours, then the smallest step of 2, 3, 6, 12 or 24 hours that gives at most 12 ticks; a tick at midnight shows the date.

The issue asks for hourly ticks. A job that waits a night for the owner has 20 or more hours, and hourly labels then overlap.

- (a) Hourly ticks up to 12 hours. Over that, the smallest step of 2, 3, 6, 12 or 24 hours that gives at most 12 ticks. A tick at midnight shows the date.
- (b) Hourly ticks always.

Recommendation: (a). The labels stay readable on a job of any length.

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

### Q15: Do the wait and stop-marker patterns fit the event lines in use?

**Answer:** Yes, with one change: a wait now also ends at a line that reads `approved by the owner`, the wording the foreman uses since #437. The other patterns stay as `design.md` has them. (enrich)

Checked against every `events.md` under `docs/factory/`. `/waiting (on|for)\b/i` on `foreman` lines catches every real wait (`waiting for /factory approve 258`, `waiting on Q16, Q17`, `waiting on the owner's review`) and skips `status: AC36, AC37, AC38 waiting to pass`. Wait lines by `trial` or `builder` are left out, and the foreman line that follows them covers the wait. `/stopped\b.*\btimeout/i` catches both `apply stopped on a network timeout` lines and skips `spec passed; stopped before build`. `/\bgate fail/i` catches `gate fail:` and `gate failed:` and skips `gate passed` and `gate skipped`. `/rounds[ -]exhausted/i` catches both trial lines. The prototype's `approved by owner` matched only the oldest line; the lines from #437 on read `approved by the owner`, so the pattern is now `/approved by (the )?owner/i` and AC10 names both.

### Q16: How often does the tab refresh the analytics of an active job?

**Answer:** Every 30 seconds, as `design.md` says, and on every file change the server reports. (enrich)

Q5 asks for a refresh while the sheet is open and sets no number. The file-change signal already covers a new event or step. The timer is there so the running bar grows to the present time and new usage records show. Event times have minute precision, so 30 s keeps the running bar within one minute of the truth, and it is one request to a local server. A later change is one constant.

### Q17: Lane colours, and the colour of a label inside a bar

**Answer:** The lane colours stay as `design.md` has them: slots 1 to 7 of the reference palette in lane order, checked against the palette's table. A label inside a bar is now `#111111`, except on the light Waiting on owner and Apply fills, where it is white. (enrich)

The design had white text on every bar. White on the light yellow (Trial) is 2.05:1, and on the light orange, aqua and magenta it is under 3:1, so bar labels would be hard to read. With the ink of the new column in `design.md`, *Colours*, every label is at 4.5:1 or more in both themes. The palette's order is validated for neighbours, and each lane carries its name, so colour is never the only cue. AC17 now names the ink colours too.

### Q18: Gaps in the design: an unknown step stage, the running bar's run time, the Foreman row, the marker panel

**Answer:** Filled in `design.md`: a step whose stage has no lane gets no bar and no row; the running bar's run time is counted to `now` in its label and row, as AC20 says; the Foreman row has empty run and agent cells, and its tokens count toward the largest total for the inline bars (AC33 now says so); a stop marker's panel shows its word, its time and the event's text, as AC27 needs. (enrich)

`format.md` only adds stage words, so a future one must not break the chart. The server's `run_ms` for the last step is measured at request time, while the bar ends at the browser's `now`, so the label counts from the bar. Run time and agent count do not apply to the foreman, which is not the same as not measured. AC27 gives markers focus and the panel, and the design listed only what a bar's panel shows.

### Q19: Fix the guilty quality charges of trial 1 before the PR?

**Answer:** Yes. Build round 2 fixes C1, C3 and C4, then a short retrial, then the PR. (user)

Trial 1 had no blocking charges; C1 (marker hit line blocks bar hover), C3 (no open/closed mark on step rows) and C4 (faint marker focus) were guilty, class quality. The other options were to open the PR as is, or to pause for #453 first.
