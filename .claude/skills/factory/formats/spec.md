# `spec.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

Frontmatter:

```yaml
id: 142
title: Dark mode for the pill
issue: https://github.com/<owner>/<repo>/issues/142
created: 2026-12-02
```

Then these `##` sections, in this order:

1. `## Summary`: at most five lines. What changes, what stays out, the risk tier, how many criteria and how they are checked.
2. `## Problem`: what is wrong or missing today, and for whom.
3. `## What changes`: what someone can observe once the job is done, with a link to `design.md` for how.
4. `## Must never happen`: the guarantees the trial checks first. Each one links to its criteria and to the questions behind it.
5. `## Acceptance criteria`: the tables below.
6. `## Out of scope`: what the job does not do, including what was asked about and deferred.
7. `## Risk`: the rows of `.claude/skills/factory-review/risk.md` the change touches, and the tier.
8. `## Assumptions` (from #521 on): each thing the job relies on that the pack doesn't prove. One list item each: `- A<n>: <the assumption>. settled: <file:line>` when the code proves it, or `- A<n>: <the assumption>. probe needed: <what a probe would run>`. `None.` when there are none.

The words the spec uses are defined in `context.md`'s `## Glossary`, and the spec links there instead of defining words inline.

**Acceptance criteria.** One table per group of criteria, each group under a `###` heading, with the columns `AC`, `Check` and `Criterion` in that order:

```markdown
### The pill

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | In dark mode the pill's background is `--pill-dark`. |
| AC2 | [screenshot] | The pill in dark mode, idle and recording. |
```

- *Check* is one of `[test]`, `[reading]`, `[screenshot]`, `[after apply]`: the proof Evidence looks for (`.claude/skills/trial/prosecutors/evidence.md`, *Verify*).
- Ids are `AC1`, `AC2`… across the whole spec, not per group.
- The criterion text is complete. Nothing is shortened to fit the table.
- From #521 on, a `[test]` criterion ends with `Proved by: <test file>, <test name>.`
- From #521 on, each *Must never happen* item lists its failure states, each with the criterion that covers it.

# `context.md`

The decisions, ADRs, terms and code the job relies on, then a `## Glossary` section: a table of the words the job uses and their meanings.

From #443 on, `context.md` has a `## Wiki pages` section above `## Glossary`: the wiki pages the job updates. One list item per page, in one of these two forms:

```markdown
- `docs/wiki/factory/trial.md`: the wiki check and which charges it files
- new page: `docs/wiki/factory/release.md`: how a release is cut
```

- The section has at least one entry.
- The builder updates these pages, the review's spec reviewer checks them (factory skill, step 5; before #524 the trial did, `.claude/skills/trial/prosecutors/evidence.md`, *Wiki*), and `/factory status <id>` checks them again later.
- A pack from before #443 has no `## Wiki pages`.
