## Open

## Answered

### Q12: Should the board say why a value is missing, instead of showing a state the job isn't in?

**Answer:** Yes. A trial with `## Verdict` first but no `blocking` shows `not recorded`, not `in progress`; a `verify.md` with content but no `proved` shows `Count not recorded`, not `No matrix yet`; skipped older-format event lines are counted and named in the Timeline and *Latest*. AC3, AC8 and AC9 changed to say so. (user)

Trial 1's charges C51 and C52 (ux) were acquitted because the spec pinned the old wording; the user asked for them to be fixed anyway, with C50, in build round 2. Q3 still holds: nothing reads the older format's content.

### Q4: Which stage does an event line carry once the job is done or abandoned?

**Answer:** (a) The stage the job was in before it ended: `pr` for a merged job, the stage it was dropped in for an abandoned one. AC27 stands as written. (user)

#421's Q12 fixed the stage words as `spec`, `enrich`, `build`, `trial`, `pr`, `apply`, and its Q20 said a line carries the job's `state.md` `stage` when it is written. Neither says what a line carries when that stage is `done` or `abandoned`. Such lines exist: `/factory status <id>` appends one for a finished job, and the foreman may record the merge after it sets `done`.

- (a) The stage the job was in before it ended: `pr` for a merged job, and for an abandoned job the stage it was dropped in.
- (b) Add `done` and `abandoned` to the stage words.

Recommendation: (a). It keeps the six words of #398 that #406 will draw as lanes. The spec is written with (a), in AC27.


### Q1: Take #421's acceptance criteria as written?

**Answer:** Yes. The spec takes #421's AC29–31, AC38–40, AC44, AC52, AC53, AC56, AC57, AC62–AC78 (and AC72's add-only sentence), renumbered from AC1 and checked against `main` after #422 and #429, changed only as Q3 requires. (user)

#421's enrich already worked these through with its Q1–Q21.

### Q2: Which format does this job's own pack use?

**Answer:** The new format throughout: spec sections and AC tables, `design.md`, answer-first questions, `## Round <n>` newest first, stage-tagged events, the trial and verify frontmatter. (user)

The owner is the only user and the factory is in testing, so plan for the format to come, not for today's dashboard. Known cost: the dashboard on `main` skips stage-tagged event lines and reads none of the new frontmatter, so this job shows no events on the board until it merges. Every agent of this job is told to write the new format from this pack's `spec.md`, since `format.md` changes only in the build.

### Q3: Keep the dashboard's old-pack fallbacks?

**Answer:** No. The dashboard reads only the new format. Every "old pack:" rule in the taken criteria is dropped (AC29–31, AC38–40, AC44, AC52's unstaged form, AC57's fallback to old rules, AC72's "packs written before it" half), with their tests. Packs from earlier jobs may render badly on the board; they stay readable on GitHub and are not converted. `format.md` keeps the add-only rule from here on. (user)

A malformed new field (AC57) now counts as absent and shows the field's empty state.

### Q5: Is a plain `Answer:` paragraph still read as the answer?

**Answer:** No. Only a paragraph that starts with the bold `**Answer:**` is the answer. AC5 now says so, and AC16 lists the plain form among the old-pack rules to remove. (enrich)

#421's AC39 read both forms, and called the plain one the old form. Q3 drops every old-pack rule of #421's AC38 to AC40, but AC16's list left this one out, so the builder could have kept it. `design.md` now names the trap: today's code finds the answer by its plain text, which matches both forms.

### Q6: Where does a trial card take a charge's title from?

**Answer:** From the `###` and `####` headings of the job's trial records, as today. The id and the ruling come only from frontmatter `charges`. AC7 now states the lookup, and AC8 names the title as the one value read from a heading. (enrich)

AC7 kept "the charge titles they have today" and `design.md` kept today's lookup, while AC8 said no charge is read from a heading other than `## Verdict`. The two read as a conflict.

### Q7: What does the Overview show for a `## Summary` or `## What changes` with no content?

**Answer:** Nothing: the block is absent, as when the section is missing. AC1 and AC2 now say so. (enrich)

The criteria gave the missing section and not the empty one. A title over an empty block tells the owner nothing.

### Q8: Does `parseEvents` rename an event's fields?

**Answer:** No. `time`, `actor` and `what` keep their names, and `stage` is added. AC9 now says so. (enrich)

AC9 spoke of an event's "text", and the field is `what` in `pack.mjs`, `CONTRACT.md` and `api.ts`. #421's AC52, the source, said the fields are the same as today.

### Q9: What is a `proved` value with more proved than criteria?

**Answer:** Absent, like any other malformed value. AC12 now lists `proved: 7/5`. (enrich)

Without it, rule (c) of AC3 would show `-2 waiting`.

### Q10: What does the foreman do to a `verify.md` written before this change?

**Answer:** It changes only the row, and adds no frontmatter or lead. AC34 now says so. (enrich)

`/factory status <id>` sets the `waiting` rows of a finished job, so the foreman still edits the packs of earlier jobs. AC29 and Q3 say those packs are not converted.

### Q11: Which lines still called Q4 open?

**Answer:** Three, all corrected: AC27 in `spec.md`, the *Decisions* list in `context.md` and the *Rules* of `design.md`. The owner answered Q4 with (a) before enrich started. (enrich)
