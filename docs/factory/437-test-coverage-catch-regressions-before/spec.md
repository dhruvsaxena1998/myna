---
id: 437
title: "Test coverage: catch regressions before merge"
issue: https://github.com/dhruvsaxena1998/myna/issues/437
created: 2026-12-04
---

## Summary

Four tickets in one job and one PR: the gate runs before every merge and every code push to `main` (#438), a test checks the UI tests' fake backend and the app's own calls against the real commands (#439), three scripts measure line coverage and a wiki report names the gaps (#440), and the command layer gets tests (#441).
Out: CI, a coverage threshold, tests that need hardware, any change to a command's name, arguments or return value.
Risk tier: high, because #441 touches `permissions.rs`. The build waits for the owner's confirmation, and the merge for `/factory approve`.
64 criteria: 28 by `[test]`, 33 by `[reading]`, 3 by `[after apply]`.

## Problem

Myna has no CI, and nothing measures which code the tests run. Four gaps follow (#437):

1. Tests run only when someone starts them. The factory skill says to run the gate again before the PR and before the merge, but not what to do when it fails. Work pushed straight to `main` follows a rule in `AGENTS.md` that names three checks of seven.
2. The 391 UI tests fake the Rust backend. When a command's name or arguments change, every UI test still passes and the real app breaks. The trial's Evidence prosecutor checks this by hand, only for the screens a change touches.
3. Nobody knows which code no test runs.
4. The layer between the UI and the Rust code has almost no tests: `lib.rs` has about 1,760 lines and 2 tests, and `permissions.rs`, `mcp.rs` and `notify.rs` have none.

The owner and every agent that changes Myna pay for this: a change can break a feature that worked, and no test run says so.

## What changes

The words used here are in [`context.md` › Glossary](context.md#glossary). How the builder does the work is in [`design.md`](design.md). The tickets are built in the order #438, #439, #440, #441 ([Q6](questions.md#q6-in-which-order-are-the-four-tickets-built)).

1. **The factory stops on a failing gate (#438).** When a check fails in the gate run before the PR (factory step 6.1) or before the merge (step 7.1), the foreman opens no PR and merges nothing. The job goes back to build with the failing check as a blocking charge. That round counts toward `max_rounds`, and when the rounds are used up the job waits for the owner. The job then passes review and the PR step again as the skill already says, so a medium or high job waits for `/factory approve` again.
2. **`pnpm gate` runs the whole gate (#438).** It runs every check of `config.md`'s *Gate* table in order, each with its deadline, and stops at the first failure. `AGENTS.md` tells an agent to run it before a code push to `main`.
3. **A `pre-push` hook enforces it (#438).** A code push to `main` goes through only when the gate passed on the pushed code. The hook runs the gate itself when no pass is recorded, so such a push can take 15 to 30 minutes. A push to another branch, a tag push, and a push to `main` with no code change skip the hook's gate. That covers the factory's branch pushes and its pack pushes. The hook is in the repo. Worktree setup and `pnpm install` install a small untracked hook in the repo's shared hooks folder that runs the hook as committed on the local `main`, so no checked-out branch can change what runs ([Q16](questions.md#q16-how-is-the-push-hook-installed-so-that-no-branch-can-change-what-runs)). The release's version-bump push is a code push like any other, so it runs the gate ([Q8](questions.md#q8-does-the-releases-version-bump-push-to-main-run-the-gate)). The hook has no special case for it, and the release skill says that the push takes that long.
4. **A test checks every command name and argument name (#439).** `pnpm test:unit` fails when a fake, a default answer or an app call names a command that doesn't exist or uses an argument name the command doesn't take, and when a command is not registered. Calls through the app's helpers that pass a command name and arguments on to `invoke` are checked the same way ([Q17](questions.md#q17-does-the-command-check-also-check-the-arguments-of-calls-made-through-a-helper-such-as-actfolder_rename--id-name-)). It runs in the gate on every job, also when only Rust code changed.
5. **Coverage can be measured with one command per layer (#440).** `pnpm coverage:rust`, `pnpm coverage:ui` and `pnpm coverage:unit` print line coverage per file. A normal build, a normal test run and the shipped app are not instrumented. The gate has no coverage threshold.
6. **A report names the gaps (#440).** `docs/wiki/testing/coverage.md` gives coverage per module, the least covered modules that matter most, and what is not measured. The pack's `tickets.md` proposes one ticket per important gap. The foreman files only the ones the owner approves, at `waiting: apply`, before the PR opens.
7. **The command layer has tests (#441).** Each branch of logic in `lib.rs`, `permissions.rs`, `mcp.rs` and `notify.rs` that runs without the app window or hardware has a test. Where a branch sat inside a command body, it moved into a function the test calls. The app sees no change.
8. **One PR closes #437, #438, #439, #440 and #441.**

## Must never happen

1. Code reaches `main` while a check of the gate fails on it: by a factory PR, a factory merge or a direct push. Checks: AC1 to AC3, AC14, AC19, AC62. Behind it: [Q1](questions.md#q1-when-the-gate-fails-right-before-the-pr-or-the-merge-does-it-go-back-to-build), [Q2](questions.md#q2-how-do-we-make-sure-work-outside-the-factory-runs-the-tests-before-a-push-to-main), [Q8](questions.md#q8-does-the-releases-version-bump-push-to-main-run-the-gate).
2. The hook runs the gate on, or refuses, a push that is not a code push to `main`: a factory branch push, a pack push, a tag. Checks: AC17, AC18. Behind it: [Q2](questions.md#q2-how-do-we-make-sure-work-outside-the-factory-runs-the-tests-before-a-push-to-main).
3. A command's name, arguments or return value changes, a command leaves `generate_handler!`, or anything Myna stores changes. Checks: AC56, AC57, AC58, AC61. Behind it: [Q7](questions.md#q7-may-441-change-a-commands-name-arguments-or-return-value), `AGENTS.md` *Compatibility*.
4. Instrumented code runs in a normal build, a normal test run or the shipped app. Checks: AC39, AC40. Behind it: [Q4](questions.md#q4-how-do-we-measure-ui-coverage).
5. An issue is filed that the owner did not approve. Checks: AC50, AC51. Behind it: [Q5](questions.md#q5-who-files-the-follow-up-tickets-from-the-coverage-report).
6. A test asks macOS for a permission, opens System Settings, sends a notification, records audio, or reads the user's real data folder. Check: AC59. Behind it: [Q7](questions.md#q7-may-441-change-a-commands-name-arguments-or-return-value).
7. A coverage number fails the gate. Check: AC47. Behind it: #440.

## Acceptance criteria

`[test]` criteria for #438 and #439 are checked by `pnpm test:unit`, on temporary repos and fixture text. `[test]` criteria for #441 are checked by the gate's Rust tests. `[reading]` is checked by reading the named file, or the command output that `build.md` records. A criterion that names a command gives the exact command to run.

### #438: the gate before every merge and every push

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `.claude/skills/factory/SKILL.md` step 6.1 says: when a check fails in the gate run after the rebase, the foreman opens no PR and goes to step 4 with the failing check's name and output as the blocking charge. |
| AC2 | [reading] | `SKILL.md` step 7.1 says: when a check fails in the gate run before the merge, the foreman does not run `gh pr merge`, leaves the PR open, and goes to step 4 with the failing check's name and output as the blocking charge. |
| AC3 | [reading] | `SKILL.md` says that a build round started by a gate failure at step 6.1 or 7.1 counts toward `max_rounds`, and that when the rounds are used up the foreman sets `waiting: rounds-exhausted` with the failing check as the open charge. |
| AC4 | [reading] | `SKILL.md` step 6 says that a job that reaches the step with a PR already open updates that PR's body and creates no second PR. |
| AC5 | [reading] | `SKILL.md` says the foreman appends the event line `<time> [pr] foreman: gate fail: <check>` when a gate run of step 6.1 or 7.1 fails. |
| AC6 | [reading] | `SKILL.md` still says that a job that changes no code skips the gate, at steps 6.1 and 7.1 too. |
| AC7 | [reading] | `AGENTS.md` *Tests* says: before a code push to `main`, run every check of the gate with `pnpm gate`. It names `config.md` *Gate* as the list of checks and gives no shorter list for a push. |
| AC8 | [reading] | `AGENTS.md` *Tests* says to run `pnpm gate`, and a push that runs the gate, in the background watched by Monitor, and never to push to `main` with `--no-verify`. |
| AC9 | [test] | Given a checkout whose `.claude/factory/config.md` *Gate* table has three rows and whose second command exits non-zero, `scripts/gate.sh` runs the first and second commands in table order, does not run the third, prints the failed check's name, and exits non-zero. |
| AC10 | [test] | Given a *Gate* table whose commands all exit 0, `scripts/gate.sh` exits 0 and prints one line per check with its name, `pass` and its duration. |
| AC11 | [test] | Given a check whose command runs longer than the deadline in its row, `scripts/gate.sh` stops the command and its child processes at the deadline, reports the check as failed, and exits non-zero. |
| AC12 | [test] | After `scripts/gate.sh` passes in a checkout with no uncommitted and no untracked files, the checkout holds a gate record for the tree of `HEAD`. |
| AC13 | [test] | After `scripts/gate.sh` passes in a checkout with an uncommitted change or an untracked file that git does not ignore, no gate record is written, and the script says why. |
| AC14 | [test] | Given a code push to `main` with no gate record for the pushed tree, the pushed commit checked out and a clean tree, and a gate that fails: the hook runs the gate, `git push` exits non-zero, and the remote's `main` stays where it was. |
| AC15 | [test] | Given the same push and a gate that passes, the hook runs the gate and the remote's `main` moves to the pushed commit. |
| AC16 | [test] | Given a code push to `main` whose pushed tree has a gate record, the push goes through and the hook runs no check. |
| AC17 | [test] | Given a push to `main` whose every changed file is under `docs/` or ends in `.md`, the push goes through and the hook runs no check. A push that changes only `docs/factory/` is one case in the test. |
| AC18 | [test] | Given a push with a code change to a ref other than `refs/heads/main`, the push goes through and the hook runs no check. The test covers a `factory/<id>-<slug>` branch and a tag. |
| AC19 | [test] | Given a code push to `main` with no gate record, where the pushed commit is not the one checked out or the tree is not clean, `git push` exits non-zero, the hook runs no check, and its message names `pnpm gate`. |
| AC20 | [test] | After `scripts/worktree-setup.sh` runs in a new worktree, and after it runs in the main checkout, `$(git rev-parse --git-common-dir)/hooks/pre-push` exists, is executable, is not tracked, and runs the `.githooks/pre-push` of the local `main` (`git show main:.githooks/pre-push`), not the checked-out one: a branch that changes `.githooks/pre-push` or adds another file under `.githooks/` changes nothing that runs on a push or a checkout. `git config core.hooksPath` prints nothing, and a `core.hooksPath` of `.githooks` set earlier at the worktree or local scope is removed. When any other `core.hooksPath` is still set, a global or system `.githooks` included, setup leaves it as it is, fails with a message naming its scope and value, and does not say the hook is installed ([Q18](questions.md#q18-what-does-the-hook-installer-do-when-another-corehookspath-would-stop-the-hook-from-running-superseded-by-q19), [Q19](questions.md#q19-what-does-the-hook-installer-do-with-a-corehookspathgithooks-set-in-the-global-or-system-git-config)). When the local `main` has no `.githooks/pre-push`, the hook exits 0. |
| AC21 | [reading] | `.githooks/pre-push` is committed with mode `100755` (`git ls-files -s .githooks/pre-push`). The `prepare` script in `package.json` installs the same untracked hook as AC20, and neither it nor `scripts/worktree-setup.sh` sets `core.hooksPath`. |
| AC22 | [reading] | `README.md`'s development section names `pnpm gate` and says that a code push to `main` runs the gate through the hook. `AGENTS.md` *Worktrees* says that worktree setup installs the push hook. |
| AC62 | [test] | Given a checkout whose `.claude/factory/config.md` is missing, has no *Gate* table, or has a row without a command in backticks or without a deadline in minutes, `scripts/gate.sh` runs no command, writes no gate record, and exits non-zero with a message that names what is missing. |
| AC63 | [reading] | `.claude/skills/release/SKILL.md` step 4 says that the push of the `chore: release <V>` commit runs the gate through the hook, and to run that push in the background watched by Monitor. The step has no `--no-verify`. |

### #439: the fake backend against the real commands

| AC | Check | Criterion |
|---|---|---|
| AC23 | [test] | Given a spec whose `fakeTauri` handlers hold a name that no `#[tauri::command]` in `src-tauri/src` has, the check fails and names the spec file and the handler. |
| AC24 | [test] | Given a handler that reads an argument name its command does not take (`meeting_rename: ({ name }) => …` when the command takes `id` and `title`), the check fails and names the spec file, the handler and the argument. |
| AC25 | [test] | Given a default answer in `tests/tauri.ts` for a name that no command has, the check fails and names it. |
| AC26 | [test] | Given an `invoke` call in `src/` whose command name, a string literal or a choice between string literals, is not a command, the check fails and names the file and the name. |
| AC27 | [test] | Given an `invoke` call in `src/` whose arguments are an object literal with a key the command does not take, the check fails and names the file, the command and the key. |
| AC28 | [test] | Given an `invoke` call in `src/` whose arguments are an object literal without a key for a required argument of the command, the check fails and names the file, the command and the argument. An argument of type `Option<…>` is not required. |
| AC29 | [test] | Given an `invoke` call in `src/` whose command name is not a string literal or a choice between string literals, the check fails unless the check's own list names that file with the command names the call can pass. Each name on that list must be a command. |
| AC30 | [test] | Given a `#[tauri::command]` function that is not in `generate_handler!` in `src-tauri/src/lib.rs`, the check fails and names it. |
| AC31 | [test] | A parameter that Tauri fills in (`tauri::State`, `AppHandle`, `tauri::Window`) is not an argument: a call that leaves it out passes, and a handler or call that names it fails. |
| AC64 | [test] | Given a call in `src/` to one of the app's helpers that pass a command name and an arguments object on to `invoke` (such as `act("folder_rename", { id, name })` in `Meetings.svelte`), the check applies AC26, AC27 and AC28 to that call as to a direct `invoke` call. Renaming `folder_rename`'s `name` argument in `lib.rs` makes the check fail and name the file, the command and the key. |
| AC32 | [test] | A name that starts with `plugin:` is not checked. |
| AC33 | [test] | On the job's branch the check passes on the real `src-tauri/src`, `src/`, `tests/*.spec.ts` and `tests/tauri.ts`, and `pnpm test:unit` runs it. |
| AC34 | [reading] | `build.md` lists each mismatch the check found on `main` with its fix, or says it found none. Each fix is in the test fake or in the calling code, never in a command. |

### #440: measure coverage

| AC | Check | Criterion |
|---|---|---|
| AC35 | [reading] | `mise.toml` pins `cargo-llvm-cov` to an exact version, and no script installs it. |
| AC36 | [reading] | `pnpm coverage:rust` exits 0 and prints the line coverage of every `.rs` file in `src-tauri/src` and a total. `build.md` holds the last lines of its output. |
| AC37 | [reading] | `pnpm coverage:ui` runs every Playwright test in WebKit, the same number of tests as `pnpm test:ui`, and prints the line coverage of each `.svelte` and `.ts` file in `src/` that a test loaded. `build.md` holds the last lines of its output. |
| AC38 | [reading] | `pnpm coverage:unit` runs the tests of `pnpm test:unit` and prints the line coverage of each `src/lib` file they import. `build.md` holds the last lines of its output. |
| AC39 | [reading] | After `pnpm build` with the coverage switch unset, `grep -rl __coverage__ build/` prints nothing. `build.md` holds the command and its output. |
| AC40 | [test] | In a `pnpm test:ui` run with the coverage switch unset, `window.__coverage__` is undefined on a loaded page. |
| AC41 | [reading] | After the three coverage scripts have run, `git status --porcelain` prints nothing that the scripts wrote. |
| AC42 | [reading] | `docs/wiki/testing/coverage.md` exists, `docs/wiki/README.md` links to it, and it states the date and the commit it was measured on and the three commands that measure again. |
| AC43 | [reading] | The report has a table of line coverage for each `.rs` file in `src-tauri/src`, a table for the UI by folder of `src/` with each file under it, and the unit test numbers. Its numbers match the script outputs in `build.md`. |
| AC44 | [reading] | For `lib.rs`, `permissions.rs`, `mcp.rs` and `notify.rs` the report gives the line coverage before #441's tests and after them. |
| AC45 | [reading] | The report lists the least covered modules that matter most: the modules that match a High row of `.claude/skills/trial/risk.md` first, then those that match a Medium row, each group ordered from the lowest line coverage. Each entry names the row it matches. |
| AC46 | [reading] | The report says what the numbers leave out: the `#[ignore]` tests that need downloaded models, the code that needs hardware or macOS permissions, the browser extension and the factory dashboard. |
| AC47 | [reading] | `config.md`'s *Gate* table has no coverage check, and neither `scripts/gate.sh` nor a coverage script exits non-zero because of a coverage number. |
| AC48 | [reading] | The pack's `tickets.md` has one entry per important gap that is left after #441's tests, each with a title, a body that starts `Part of #437`, and the report line it comes from. With no such gap it says `None.` |
| AC49 | [after apply] | Each entry the owner approved is an open issue in the milestone `Test coverage`, with the entry's title and body, and `tickets.md` records its number. |
| AC50 | [after apply] | No issue exists for an entry the owner did not approve. When `tickets.md` proposes none, or the owner approves none, no issue was created and `events.md` says so. |
| AC51 | [after apply] | `events.md` has a `user:` line that names the approved entries, and after it the foreman's line that records the issues filed. |
| AC52 | [reading] | `README.md`'s development section names the three coverage scripts and `mise install`, and links to the report. |

### #441: tests for the command layer

| AC | Check | Criterion |
|---|---|---|
| AC53 | [reading] | `build.md` has one table per file for `lib.rs`, `permissions.rs`, `mcp.rs` and `notify.rs`. It lists every function and command body in the file, and marks each one `tested` with its test's name, `pass-through`, or `needs window or hardware` with the reason. Every one that holds a branch of logic is `tested` or `needs window or hardware`. |
| AC54 | [test] | Each test named in those tables is in the `#[cfg(test)]` module of the file it tests, and passes in the gate's Rust tests. |
| AC55 | [reading] | Every line of the four files that `pnpm coverage:rust` reports as not run is in a function the tables mark `pass-through` or `needs window or hardware`. `build.md` holds the uncovered lines per file. |
| AC56 | [reading] | The signature line of every `#[tauri::command]` function is the same as on `main`: name, parameters and return type. `build.md` holds the diff command of [`design.md`](design.md#441-tests-for-the-command-layer) and its empty output. |
| AC57 | [reading] | The `generate_handler!` list in `src-tauri/src/lib.rs` is the same as on `main`. |
| AC58 | [test] | `permissions::State` with `Mic::Allowed`, `ax: true` and `Audio::Unknown` serialises to `{"mic":"allowed","ax":true,"audio":"unknown"}`. |
| AC59 | [reading] | No test added by the job calls a macOS permission API, `open_pane`, the notification bridge or an audio device, and no test reads `~/Library/Application Support/Myna` or `Myna Dev`. The `mcp.rs` tests point the data folder at a temporary folder. |
| AC60 | [reading] | No test added by the job holds the database `Mutex` while it calls code that takes the same lock, and the gate's Rust tests finish inside their 10 minute deadline. `build.md` holds the duration. |
| AC61 | [reading] | The diff changes no migration or SQL in `storage.rs`, no `setting` key, and no field or serde attribute of a type that a command returns or that Myna saves. |

## Out of scope

- CI. The gate stays local (ADR 0004).
- A coverage threshold in the gate (#440: "No coverage threshold in the gate for now").
- Tests that need the microphone, audio, macOS permissions or the app window. The trial's manual checklists keep them.
- A test of the real app end to end.
- Any change to a command's name, arguments or return value ([Q7](questions.md#q7-may-441-change-a-commands-name-arguments-or-return-value)).
- A check of what a fake returns against what the command returns. #439 asks for names and argument names. The Evidence prosecutor's step *Fakes vs. reality* stays as it is and still covers return shapes.
- Tests for the gaps the report finds outside the four files of #441. They become proposed tickets.
- Coverage of the browser extension and of the factory dashboard, and the dashboard's own tests in the gate.
- `config.local.md` in `pnpm gate` and in the hook. Both run `config.md`'s rows ([Q9](questions.md#q9-accept-the-seven-choices-in-designmd-choices-made-here)). The factory's own gate runs keep the merged config.
- A special case in the hook for the release's version-bump push ([Q8](questions.md#q8-does-the-releases-version-bump-push-to-main-run-the-gate)).
- Option (c) of Q2: ad-hoc changes through a PR.

## Risk

Expected tier: **high**.

| Row of `risk.md` | Tier | Why it matches |
|---|---|---|
| Permissions & signing | High | #441 adds tests to `permissions.rs`, and moves its status mapping into functions a test can call. The row matches any change to that file. |
| Concurrency | High | Matches only if logic moved out of a `lib.rs` command body takes a `.lock()` line with it. The design tells the builder to leave locking in the command body. |
| Agent sandbox | High | Matches only if the diff changes the `Command::new` line of `open_pane` in `permissions.rs`. The design tells the builder to move only the URL text out of that function. |
| IPC | Medium | #441 changes the bodies of `#[tauri::command]` functions. Names, arguments and return values stay (AC56). |

What does not match: *Stored data* and *Names a build looks up* (AC61), *User data loss*, *Browser extension*. *Agent sandbox* names the MCP relay and socket of an Agent run (ADR 0003). `mcp.rs` is the separate `myna mcp` server for the user's own agents and is not that relay, but it reads the user's meetings, so the security prosecutor's brief names it. The hook, `scripts/gate.sh`, the coverage scripts, the skill and the docs are low.

A high tier puts correctness, compatibility, architecture, security and evidence on the panel. ui and ux join only if a fix for #439 changes a `.svelte` file. Before the build starts the foreman sets `waiting: high-risk-start`.
