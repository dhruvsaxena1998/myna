## Open

## Answered

### Q1: Take #421's acceptance criteria as written?

**Answer:** Yes. The spec takes #421's AC29–31, AC38–40, AC44, AC52, AC53, AC56, AC57, AC62–AC78 (and AC72's add-only sentence), renumbered from AC1 and checked against `main` after #422 and #429, changed only as Q3 requires. (user)

#421's enrich already worked these through with its Q1–Q21.

### Q2: Which format does this job's own pack use?

**Answer:** The new format throughout: spec sections and AC tables, `design.md`, answer-first questions, `## Round <n>` newest first, stage-tagged events, the trial and verify frontmatter. (user)

The owner is the only user and the factory is in testing, so plan for the format to come, not for today's dashboard. Known cost: the dashboard on `main` skips stage-tagged event lines and reads none of the new frontmatter, so this job shows no events on the board until it merges. Every agent of this job is told to write the new format from this pack's `spec.md`, since `format.md` changes only in the build.

### Q3: Keep the dashboard's old-pack fallbacks?

**Answer:** No. The dashboard reads only the new format. Every "old pack:" rule in the taken criteria is dropped (AC29–31, AC38–40, AC44, AC52's unstaged form, AC57's fallback to old rules, AC72's "packs written before it" half), with their tests. Packs from earlier jobs may render badly on the board; they stay readable on GitHub and are not converted. `format.md` keeps the add-only rule from here on. (user)

A malformed new field (AC57) now counts as absent and shows the field's empty state.
