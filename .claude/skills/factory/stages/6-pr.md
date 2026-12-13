# 6. PR

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

Count the questions again first (*Every step*, *State*). With `open_questions` above 0, open no PR, set `waiting: questions` and ask as *Every step*, *Questions*, *Asking* says.

1. `git -C <worktree> fetch origin && git -C <worktree> rebase origin/main`. On conflict, start `factory-builder` to resolve it. Run the gate again either way. If its receipt has `next: review again: <files>`, go back to step 5.
   - When a check of this gate run fails, open no PR. Go to step 4 (Build) with the failing check's name and its output as the blocking charge (*A failing gate at step 6.1 or 7.1*).
2. Write the PR body with [factory-write](../../factory-write/SKILL.md) and its `pr.md`. It must contain, first, the table of `tests.md` with a *Result* column for the build: `passed`, `failing` or `not a test` for each row, from the gate run of step 6.1, so a row's *Red because* never reads as a failure today. Put the table in a collapsible `<details>` block whose `<summary>` gives the counts (`59 [test] criteria: 59 passed, 0 failing`). Then the manual checks of the newest `review-<n>.md` (a pack from before #524: the acceptance matrix of `verify.md`'s newest round, its first `## Round <n>`); then the review's tier and verdict; each gate check with pass or fail, its duration and the last ~20 lines of its output, and the line `gate rows from config.local.md: <checks>` naming the checks of your own gate run in step 6.1 that came from a local *Gate* row (replaced or added), checks only, absent when none did; take it from that run, not from `build.md`, since the local config can change after the last build round; the line `config.local.md overrides: <keys>` naming each of `auto_merge`, `merge` and `max_rounds` that came from the local config, keys only, never values, absent when none did; the test counts before and after; a link to the pack; and `Closes #<id>` (GitHub tracker).
3. `gh pr create --base main --head <branch>`. Record `pr` in `state.md`. When the job reaches this step with a PR already open (it went back to build from step 6.1 or 7.1), update that PR's body with `gh pr edit <pr> --body-file <file>` and create no second PR.
4. If the tier is in `auto_merge`, go to step 7. Otherwise set `waiting: approve` and tell the user the PR is ready for their review.

Done when: the PR is open, and either merging or waiting for the user.
