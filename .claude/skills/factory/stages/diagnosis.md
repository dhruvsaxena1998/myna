# Diagnosis

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

The `factory-prove` skill's `bug.md` (`.claude/skills/factory-prove/bug.md`) is how the factory diagnoses: for a bug job (step 2) and at `rounds-exhausted` (step 5). It needs to run code, so you start a `general-purpose` subagent on the `spec` model from `state.md` `models`, in the worktree. Its brief says:

- Read `.claude/skills/factory-prove/SKILL.md` and its `bug.md`, and follow `bug.md` sections 1 to 3 only: a loop that goes red on the bug, the repro minimised, then 3 to 5 ranked falsifiable hypotheses. A subagent can't call the Skill tool, so it follows the file. It changes no product code.
- At `rounds-exhausted`, the loop is a fault-matrix or property test across every failure state of the promise the open findings break.
- Write `research/diagnosis.md` in the pack, newest section first: the loop command and its last output, the minimised repro, the hypotheses with their predictions, and the cause the loop confirmed, if one. A cause that is in the spec (a criterion that contradicts a *Must never happen* item, or a missing one) is named as that.
- Commit the loop test on the job branch, and return a receipt (*Receipts*).

When it returns, write its result to `questions.md` as a blocking question for the owner, with the ranked hypotheses and a recommended fix, and ask it (*Every step*, *Questions*). For a bug job, ask it with the interview questions. A cause in the spec is a spec change: the owner's answer updates `spec.md`, and enrich runs again before the next build round.
