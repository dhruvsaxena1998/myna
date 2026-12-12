# 5. Review

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

Run the [factory-review](../../factory-review/SKILL.md) skill with the worktree, the pack and the round. It checks the frozen tests, sets the tier (the job's `risk` for the merge, step 6), runs the spec, standards and correctness reviewers on the changed lines and rules each finding. Then:

- **Record.** Write its report as the pack's `review-<round>.md` (`format.md`, *`review-<n>.md`*) and append `<time> [trial] review: <b> blocking, <f> follow-up, <d> dropped` to `events.md`.
- **`spec-change` findings:** set `waiting: spec-change`, show each to the owner and record the ruling in `questions.md`. A ruling that changes a criterion runs step 3c for its tests before the next round.
- **`[screenshot]` criteria:** set `waiting: verify`, show the owner each check, and record each sign-off or failure in the record's `## Manual checks`. A failed check is a blocking finding. An `[after apply]` criterion waits for the apply step.
- **No blocking finding:** step 6.
- **Blocking findings below `max_rounds`:** step 4, with the blocking findings verbatim. The builder writes a failing test for each correctness finding before it fixes it; a finding it can't reproduce is reported so, and the next review drops it.
- **Blocking findings at `max_rounds`:** set `waiting: rounds-exhausted` with the open findings, and ask the owner how to go on: one more round, a *Diagnosis* of the findings, or stop the job.

Done when: `review-<round>.md` has its verdict, every finding is ruled, the follow-ups are filed, and the owner has ruled on every spec change and manual check.
