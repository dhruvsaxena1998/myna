# 1. Intake

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

1. Resolve the issue (tracker *Read* or *Create*). The job id is the issue id. If it's `wontfix`, stop and say so. If it has any label starting with `wayfinder:` (`wayfinder:map` or a decision ticket: `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`), stop whatever its other labels or state, and tell the user it's a wayfinder map or decision ticket to resolve with `/factory-plan`. On either stop, write nothing to the tracker (no label, no comment).
2. Create the worktree: `wt switch --create factory/<id>-<slug> --base main --no-cd -y`, then read its path from `wt list --format=json`. Never the Agent tool's `isolation: worktree`. Then run `scripts/warm-build.sh <worktree>`: it compiles the Rust tests in the background while the spec stages run, so the test writer's first run doesn't start from a cold build. Don't wait for it.
3. Write `state.md` (stage `spec`) and the pack skeleton (`spec.md` frontmatter, empty `questions.md`). Tracker *Start*.
4. **Models:** write `state.md` `models` from the merged config's *Models* table, one entry per stage with its *Default* (and its effort when the cell names one) and the reason `config.md` or `pinned by config.local.md`. Then apply the user's `--model` flags over them, with the reason `--model flag`.
5. **Claim and prices:** run `pnpm factory:claim <id>`, then `pnpm factory:prices <id>`. The claim starts the job log; the prices script pins the day's prices as `prices` in `state.md` (`format.md`, *Runtime state*). When either exits 1, go on (`SKILL.md`, *Every step*, *Claim*).

Done when: the worktree exists, `state.md` says `spec`, the issue is marked started, the models are recorded, and the claim and the prices script have run.
