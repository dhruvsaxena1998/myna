# `review-<n>.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

From #524 on, one per build round. Frontmatter, once the verdict is known, in the shape of `trial-<n>.md`'s, so the dashboard reads both:

```yaml
tier: medium              # low | medium | high, from .claude/skills/factory-review/risk.md
blocking: [F2]            # ids of the blocking findings; [] when none
charges:                  # one entry per finding: id to ruling
  F1: follow-up
  F2: blocking
  F3: dropped
```

- A ruling is `blocking`, `spec-change`, `follow-up` or `dropped` (factory skill, step 5).

Then these `##` sections, in this order:

1. `## Verdict`: the tier, then the blocking finding ids or `No blocking findings`, then one line per blocking finding, and the link of the follow-up issue.
2. `## Frozen tests`: the output of `scripts/frozen-tests.mjs`, or why it was skipped.
3. `## Spec`, `## Standards`, `## Correctness`: each reviewer's report, its findings as `### F<n>: <claim>` with the lines `- axis:`, `- where:`, `- failure:`, `- source:`, and `- ruling:`. Ids are `F1`, `F2`… across the job, numbered after the highest id of the earlier rounds.
4. `## Manual checks`: one line per `[screenshot]` criterion, with the owner's sign-off or failure, or `None.`

# `trial-<n>.md`

Before #524. Frontmatter, once the verdict is known:

```yaml
tier: medium              # low | medium | high
blocking: [C2]            # ids of the blocking charges; [] when none
charges:                  # one entry per charge ruled: id to ruling
  C1: acquitted
  C2: guilty
  C3: unproven
```

- `tier` is one of `low`, `medium`, `high`.
- `blocking` lists the ids of the blocking charges, `[]` when none. The dashboard shows a trial with no `blocking` as in progress, or as `not recorded` when its first `##` is `## Verdict`.
- `charges` maps each charge ruled to its ruling, one of `guilty`, `unproven`, `acquitted`, `escalated` (the words of `.claude/skills/trial/judge.md`).
- When #409 moves trial rounds into `trial-<n>/rulings.md`, these three fields keep their names and shapes there.

The first `##` section is `## Verdict`. Its first paragraph gives the tier and the blocking charge ids, or `No blocking charges`, followed by one line per blocking charge. The testimony, charges, rebuttals and rulings come after it, each piece under its own `##`.

The last `##` section is `## Retro` (trials from #442 on). It holds `None.`, or one `### R<n>: <rule>` entry per rule proposal with the lines `- severity:`, `- paths:`, `- why:`, `- from: C<n>` (the charge it came from) and `- decision:`. `decision` is `pending`, `kept` or `dropped`; a kept rule whose id changed on `main` reads `kept as R<m>`. The dashboard shows it as one more folded section of the record.
