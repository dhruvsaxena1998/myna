# `review-<n>.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

One per build round. Frontmatter, once the verdict is known:

```yaml
tier: medium              # low | medium | high, from .claude/skills/factory-review/risk.md
blocking: [F2]            # ids of the blocking findings; [] when none
findings:                 # one entry per finding: id to ruling
  F1: follow-up
  F2: blocking
  F3: dropped
```

- A ruling is `blocking`, `spec-change`, `follow-up` or `dropped` (factory skill, step 5).

Then these `##` sections, in this order:

1. `## Verdict`: the tier, then the blocking finding ids or `No blocking findings`, then one line per blocking finding, and the link of the follow-up issue.
2. `## Frozen tests`: the output of `scripts/frozen-tests.mjs`, or why it was skipped.
3. `## Spec`, `## Standards`, `## Correctness`: each reviewer's report, its findings as `### F<n>: <claim>` with the lines `- axis:`, `- where:`, `- failure:`, `- impact:`, `- source:`, and `- ruling:`. Ids are `F1`, `F2`… across the job, numbered after the highest id of the earlier rounds.
4. `## Manual checks`: one line per `[screenshot]` criterion, with the owner's sign-off or failure, or `None.`
