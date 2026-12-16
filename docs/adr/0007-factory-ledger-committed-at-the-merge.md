---
status: deprecated
---

# A factory job's numbers are a ledger committed with its pack at the merge

Deprecated on 2026-12-16: the owner removed the job log, the claim, the prices, the ledger and the `Factory-Stage` trailers, because no one read the numbers. The factory keeps no numbers about a job now.

Slice 1 (#545) logs each job's events, but nothing turned them into numbers. Now step 7 runs `pnpm factory:ledger <id>` after the gate and commits `ledger.md` to the pack right before the merge. The ledger reads the stage minutes from a `Factory-Stage` trailer on each step commit, and owner wait, machine time, tokens and cost from the job log. Each number that rests on missing events is a lower bound marked partial. The ledger records the head commit it was computed from, so an earlier run's ledger that merges after a failed run is stale when the branch moved past it. Its keys are only added (#547 Q8, Q11, Q12, Q13, Q48, Q50).

## Considered options

- **A ledger when the PR opens:** the job is not over then, and a later round would need a second ledger.
- **A `ledger.json`:** the owner reads the pack on GitHub, and the frontmatter gives a script the same numbers.
- **Stage times from the log:** a log can start late or lose lines, and git keeps the step commits.
- **Removing an earlier ledger when a run fails:** a removal is one more commit that can fail before the merge, while the `head` already shows a stale ledger.

## Consequences

- A failed run never stops the merge and changes nothing in the pack or on the branch. The foreman tells the owner once which ledger the merge carries.
- A lost line the log can't show, such as a `prompt` lost just before a `claim`, changes a number with no partial mark. This narrows ADR 0006's consequence that the ledger marks every lost event partial (#547 Q20, Q41).
