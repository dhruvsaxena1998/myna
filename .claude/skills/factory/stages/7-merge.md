# 7. Merge

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

On `approve`, or straight from step 6 for an auto-merge tier:

1. Run the gate once more in the worktree (`main` may have moved: rebase first if it did). If the checks of this run that came from a local *Gate* row differ from those the PR body names (step 6.2), add this run's line `gate rows from config.local.md: <checks>` (or `gate rows from config.local.md: none`) to the PR as a comment (`gh pr comment <pr>`) before merging.
   - When a check of this gate run fails, do not run `gh pr merge`. Leave the PR open and go to step 4 (Build) with the failing check's name and its output as the blocking charge (*A failing gate at step 6.1 or 7.1*).

2. Merge with `gh pr merge <pr> --squash --delete-branch`, and check it merged with `gh pr view <pr> --json state`.
3. **Check `main`:** jobs merged one after another can break `main` together even when each passed alone. In the job's worktree (its build cache is warm): `git fetch origin && git checkout --detach origin/main`, then run the gate: the merged gate, as in every other gate run. No file differs from `origin/main`, so it runs every check. If it fails, create a `needs-triage` issue (tracker *Create*) naming this PR and the PRs merged since this branch was cut, with the failing output and, when a check of that run came from a local *Gate* row (replaced or added, failing or not), the line `gate rows from config.local.md: <checks>` naming those checks only; with no such check, leave the line out. Then write `factory/state/main.md` in the main checkout with `broken: true`, the issue link and the time. If it passes and `main.md` says broken, set `broken: false`.
4. From the main checkout: `wt remove factory/<id>-<slug> -y --reap --foreground`.
5. `state.md` stage `done` and `waiting: null`.
6. **Suggest the next job:** end your report with `/factory <next>`, where `<next>` is the lowest-numbered open issue in this job's milestone (tracker *Backlog*) labelled `ready-for-agent`, not `in-factory`, not the milestone's parent issue (its spec or map), and with every issue under its *Blocked by* closed. Pick an issue labelled `priority: low` only when no other issue qualifies. Name its title beside it. If the milestone has none, say so and suggest the oldest such issue from the whole backlog, or nothing if there is none.
**A failing gate at step 6.1 or 7.1.** The build round this starts counts toward `max_rounds`. When the rounds are used up, set `waiting: rounds-exhausted` with the failing check as the open charge. Otherwise the job goes through step 5 (review) and step 6 again, so a medium or high job waits for `/factory approve` again. A job that changes no code skips the gate here too, as at every gate run (*Jobs that change no code*).

**A changed answer.** From the start of the first build round until the merge, when the owner changes an answer in `questions.md`: record it (*Every step*, *Questions*), and update `spec.md` when the answer changes a criterion. When the change touches a criterion, start `factory-test-writer` with the change first, then sign off and freeze again (step 3c). Then go to step 4 with a blocking charge that has `spec-change: yes` and names the question, the old answer and the new one. Set no `waiting: spec-change` for it: the owner has ruled. The build round this starts counts toward `max_rounds`; when the rounds are used up, set `waiting: rounds-exhausted` with the change as the open charge. Otherwise the job goes through step 5 and step 6 again.

Done when: the PR shows `MERGED`, `main` passed the gate (or the breakage is filed), the worktree is gone, the job is `done`, and the next job is suggested.
