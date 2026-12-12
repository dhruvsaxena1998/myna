# 1. Intake

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

1. Resolve the issue (tracker *Read* or *Create*). The job id is the issue id. If it's `wontfix`, stop and say so. If it has any label starting with `wayfinder:` (`wayfinder:map` or a decision ticket: `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`), stop whatever its other labels or state, and tell the user it's a wayfinder map or decision ticket to resolve with `/factory-plan`. On either stop, write nothing to the tracker (no label, no comment).
2. Create the worktree: `wt switch --create factory/<id>-<slug> --base main --no-cd -y`, then read its path from `wt list --format=json`. Never the Agent tool's `isolation: worktree`.
3. Write `state.md` (stage `spec`, `sessions`, and the first `steps` entry, `spec`: *Every step*) and the pack skeleton (`spec.md` frontmatter, empty `questions.md`, `events.md`). Tracker *Start*.
4. **Models:** write `state.md` `models` from the merged config's *Models* table, one entry per stage with its *Default* (and its effort when the cell names one) and the reason `config.md` or `pinned by config.local.md`. Then apply the user's `--model` flags over them, with the reason `--model flag`.

Done when: the worktree exists, `state.md` says `spec`, the issue is marked started, and the models are recorded.
