# `spec-review.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

From #521 on. One `## Cycle <n>` per spec review cycle, the newest first. From #539 on, the heading ends with the mode: `(full)`, `(focused)` or `(focused, then full)`. Each cycle has these `###` entries, in this order:

- `### Goal, in my words`, when step 1 ran: the reviewer's restatement from `spec.md`, `design.md` and `context.md` alone (`.claude/skills/factory-understand/SKILL.md`), then each difference from `questions.md` `Q1`.
- In cycle 1, each gap ends with its lens in brackets: `[break]`, `[code]`, `[states]` or `[format]`. The lens files `spec-review-<lens>.md` exist only while cycle 1 runs.
- `### Gaps`: one line per gap, `<the check, or the way it breaks>: <what is missing>. <fixed in Q<n> | asked in Q<n>>`, or `No gaps.`
- `### Notes for the builder`, when there are any: one line each, a better way to code a step. Not gaps.
