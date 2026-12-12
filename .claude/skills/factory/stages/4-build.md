# 4. Build

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

Before you start the builder in any round, count the questions again from `questions.md` (*Every step*, *State*). With `open_questions` above 0, start no builder, set `waiting: questions` and ask as *Every step*, *Questions*, *Asking* says.

Start `factory-builder` with the worktree path, the pack path, the absolute path of the main checkout's `.claude/factory/config.local.md` (whether or not it exists), the round number and, from round 2 on, the blocking findings and spec-change rulings from the last review, verbatim. It commits on the branch and writes its round to `build.md`, gate results included. It makes the frozen tests of `tests.md` pass and never changes them.

Then act on its receipt:

- `status: pass`: step 5. Its first check is the freeze.
- `status: blocked` with `needs: user decision (build.md Round <n>)` that says a frozen test is wrong: set `waiting: spec-change` and show the owner the test, the criterion and the builder's reason. When the owner rules the test wrong, start `factory-test-writer` with the ruling, sign off and freeze again (step 3c), then run this round again. When the owner rules the test right, run the round again with the ruling in the brief.
- `status: fail`: the gate failed after the builder's own attempts, so that round counts as failed. Go to step 4 again with the gate output in its `build.md` round as the blocking charge.
- `status: blocked` with `needs: user decision (build.md Round <n>)`: a charge's fix would change the spec. Set `waiting: spec-change` and show the user that round's reason.
- `status: blocked` with `needs: permission: …`: see *Permissions*.

Done when: `build.md` has this round with a passing gate (or "gate skipped: no code changed"), and the branch is pushed.
