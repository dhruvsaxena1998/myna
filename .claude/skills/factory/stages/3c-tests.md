# 3c. Tests first

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

The tests that judge the build are written, checked and frozen before the build starts. Set `stage: tests` (*Every step*).

Start `factory-test-writer` with the worktree path and the pack path. It writes a failing test for each `[test]` criterion, adds the stubs they need to compile, writes `tests.md`, commits and pushes.

- **`pass`**: the sign-off, below.
- **`fail`** (a criterion can't be tested as written): that is a spec gap. Write it as an open question with your recommended change to the criterion, set `stage: enrich` and ask it (*Every step*, *Questions*, *Asking*). Once answered, run the spec review from the next cycle number, then the proof and this step again (3 → 3b → 3c).
- **`blocked`**: see *Permissions*.

**Sign-off.** Take the tier from `spec.md` *Risk* (*Expected risk* before #423).

- **Medium or high:** set `waiting: tests`. Show `tests.md`'s lead and table, and ask the owner to sign it off, or to name the rows whose test doesn't check what the criterion says. At high risk, the same message asks the owner to confirm the high-risk start: one answer settles both, and no `waiting: high-risk-start` is set.
- **Low:** start a fresh `general-purpose` agent on the `test-writer` model with `spec.md`, `tests.md` and the test files. It never saw the test writer's work. It reads each row and says, for each `[test]` criterion, whether the test checks what the criterion says (the state, the action and the outcome), and returns the rows that don't, or none.

Rows named → start `factory-test-writer` again with those rows and the reason, then sign off again. No rows → freeze.

**Freeze.** Set `tests.md` frontmatter `frozen: <git -C <worktree> rev-parse HEAD>` and `signed: owner | reviewer`, commit and push the pack, and append `<time> [tests] foreman: tests frozen at <short sha>` to `events.md`.

Done when: `tests.md` has `frozen` and `signed`, and every `[test]` criterion has a red or `already true` test.
