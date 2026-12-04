## Summary

How the builder carries out [`spec.md`](spec.md). The spec is the contract. This file gives the outputs, the rules, the order of steps, what each ticket needs, the choices made while writing the spec, and the traps found in the code on `main`.

## Outputs

| Output | File | Criteria |
|---|---|---|
| The foreman's rule for a failing gate | `.claude/skills/factory/SKILL.md` steps 6 and 7 | AC1 to AC6 |
| The rule for pushes | `AGENTS.md` *Tests* and *Worktrees*, `README.md` | AC7, AC8, AC22 |
| The release skill's note | `.claude/skills/release/SKILL.md` step 4 | AC63 |
| The gate script | `scripts/gate.sh`, `package.json` script `gate` | AC9 to AC13, AC47, AC62 |
| The hook | `.githooks/pre-push`, `scripts/worktree-setup.sh`, `package.json` `prepare` | AC14 to AC21 |
| Tests for the script and the hook | `tests/gate.node-test.mjs`, `tests/worktree-setup.node-test.mjs` | AC9 to AC20, AC62 |
| The command check | `tests/commands.node-test.mjs` | AC23 to AC34 |
| Coverage tooling | `mise.toml`, `package.json`, `vite.config.js`, `playwright.config.ts`, a coverage helper under `tests/`, `.gitignore` | AC35 to AC41, AC47 |
| The report | `docs/wiki/testing/coverage.md`, `docs/wiki/README.md` | AC42 to AC46, AC52 |
| The proposed tickets | `tickets.md` in this pack | AC48 to AC51 |
| The command layer tests | `src-tauri/src/lib.rs`, `permissions.rs`, `mcp.rs`, `notify.rs` | AC53 to AC61 |
| This job's records | `build.md` in this pack | AC34, AC36 to AC39, AC53, AC55, AC56, AC60 |

## Rules

- **The gate.** This job changes code, so every round runs the whole gate of `config.md`. The diff touches `tests/`, so the UI tests run.
- **No change the app can see.** No command name, parameter or return type changes, and no stored data changes (`questions.md` Q7, `AGENTS.md` *Compatibility*). If a fix seems to need one, stop and return `status: blocked` with `needs: user decision (build.md Round <n>)`.
- **Dev dependencies.** Add `vite-plugin-istanbul` (Q4) and `nyc` (*Choices made here*). Add no other dependency.
- **Tools go through mise** (`AGENTS.md` *Toolchain*). `cargo-llvm-cov` is a `[tools]` entry in `mise.toml` with an exact version. No script runs `cargo install`.
- **Time limits.** The coverage runs are slow builds. Run each in the background watched by Monitor with a deadline, as `AGENTS.md` *Tests* says for Rust tests.
- **The builder files no issue.** It writes `tickets.md`. The foreman files after the owner approves (*For the foreman*).
- **Shell tests use temporary repos.** `tests/worktree-setup.node-test.mjs` shows the pattern: a temp main checkout, a linked worktree, a fake tool on `PATH`. The hook tests add a bare repo as the remote.

## Order of steps

1. **#438.** `SKILL.md`, then `scripts/gate.sh` with its tests, then the hook with its tests, then worktree setup and `prepare`, then `AGENTS.md` and `README.md`.
2. **#439.** The check with its fixture cases first. Then run it on the real tree and fix what it finds.
3. **#440, first measurement.** The tooling and the three scripts. Run them and keep the outputs: they are the "before" numbers of AC44 and the list of uncovered lines #441 works from.
4. **#441.** The tests, file by file, with the tables of AC53.
5. **#440, second measurement.** Run the three scripts again. Write the report from this run, with the "before" numbers of step 3 for the four files. Then write `tickets.md` from the gaps that are left.
6. The gate, `build.md`, push.

## #438: the gate

**`SKILL.md`.** Edit steps 6.1, 6.3 and 7.1 only. Step 6.1 and step 7.1 each say what a failing check does (AC1, AC2), and one sentence shared by both covers the round count, `rounds-exhausted` and the event line (AC3, AC5). Step 6.3 gains the case of a PR that is already open: update its body with `gh pr edit`, create nothing (AC4). The sentence about a job that changes no code stays (AC6). Step 7.3, the check of `main` after the merge, does not change.

**`scripts/gate.sh`**, run as `pnpm gate`.

- It reads the *Gate* table of `.claude/factory/config.md` in the checkout it runs in: the lines between `## Gate` and the next `##` that start with `|`, without the header and the separator. A row's check is cell 1, its command is the first backtick span of cell 2, its deadline is the number of minutes in cell 3.
- When the file is missing, the table has no row, or a row has no backtick span or no number of minutes, it runs nothing, writes no gate record, says what is missing and exits non-zero (AC62). A gate with no check must never count as a pass.
- It runs the commands in table order from the checkout's root and stops at the first non-zero exit. It prints one line per check: name, `pass` or `fail`, duration.
- A note in the command cell is not read. So the script always runs the UI tests, and clippy fails it only on a non-zero exit. The comparison of clippy warnings with `main` stays with whoever reads the output.
- Each command runs under the process-group wrapper that `.claude/agents/factory-builder.md` gives (*Network calls in a script the job writes*), with the row's deadline in seconds. macOS has no `timeout` command.
- **The gate record.** After every check passes, and only when `git status --porcelain` prints nothing, it writes the output of `git rev-parse HEAD^{tree}` to the file `git rev-parse --git-path gate-passed` names. That path is per worktree. With a dirty tree it writes nothing and says that the pass is not recorded because the tree has changes that are not committed.

**`.githooks/pre-push`.** Git gives the hook one line per pushed ref on stdin: `<local ref> <local sha> <remote ref> <remote sha>`. Read every line before running anything, because a gate command can read stdin. For each line:

1. The remote ref is not `refs/heads/main`, or the local sha is all zeros (a delete): skip.
2. List the changed files with `git diff --name-only <remote sha> <local sha>`. Every file is under `docs/` or ends in `.md`: skip. When `git diff` fails (the remote sha is not in the local repo), treat the push as a code push and go on to step 3.
3. `git rev-parse <local sha>^{tree}` equals the gate record: skip.
4. The local sha is `HEAD` and `git status --porcelain` prints nothing: run `scripts/gate.sh`. Exit non-zero when it fails.
5. Otherwise exit non-zero with a message: check out the pushed commit with a clean tree and run `pnpm gate`.

The factory's own pushes never reach step 3. A job branch push has the remote ref `refs/heads/factory/…`. A pack push to `main` (the foreman's `record merge and done` commits, a status reconcile) changes only `docs/factory/`. The merge itself is `gh pr merge`, which runs on GitHub and runs no local hook; step 7.1 is its gate.

**Installing the hook** ([Q16](questions.md#q16-how-is-the-push-hook-installed-so-that-no-branch-can-change-what-runs)). Never set `core.hooksPath`: a relative one runs hook files from the checked-out branch (trial 1, C40). Instead write an untracked `$(git rev-parse --git-common-dir)/hooks/pre-push`, shared by the main checkout and every worktree, that reads the committed hook from the local `main` (`git show main:.githooks/pre-push`) and runs it with the hook's arguments and stdin, exiting 0 when `main` has none. Remove a `core.hooksPath` of `.githooks` when present. Install it in two places:

- `scripts/worktree-setup.sh`, above the line that exits in the main checkout.
- the `prepare` script in `package.json`, which `pnpm install` runs. Keep `svelte-kit sync || echo ''` working when the folder is not a git checkout.

The hook still runs the pushed checkout's `scripts/gate.sh` and tests, which is the point of a gate; what it no longer does is let a branch change the hook itself or add other hooks.

A checkout on a commit older than this job has no `.githooks/` folder. Git then runs no hook, which is how those checkouts behave today.

**Helper calls (AC64).** The app calls some commands through helpers that pass a command name and an arguments object on to `invoke` (`act` in `Meetings.svelte` and `Meeting.svelte`). Keep a list of such helpers in the check, and check their calls like `invoke` calls.

**`AGENTS.md`.** In *Tests*, add the push rule (AC7, AC8). The bullet "Before saying work is done" stays as it is: #438 asks for the whole gate before a push to `main`, not before every report. In *Worktrees*, the copy rules are "written only here": add one line that worktree setup installs the push hook. The bullet "Work with no GitHub ticket" gains a pointer to the push rule.

**The release skill.** In `.claude/skills/release/SKILL.md` step 4, add one sentence under the commit and push command: the push runs the gate through the hook, so run it in the background watched by Monitor (AC63, Q8). The command itself stays, and nothing else in the skill changes. Step 3's `docs: README` push changes only `README.md`, and step 6 pushes a tag, so the hook skips both.

## #439: the command check

One file, `tests/commands.node-test.mjs`, which `pnpm test:unit` already picks up. It has no dependency: it reads source text. Split it into functions that take text and return findings, so the fixture cases of AC23 to AC32 call the same functions as the run on the real tree (AC33).

- **Commands.** For each `#[tauri::command]` in `src-tauri/src/**/*.rs`, the `fn` line that follows gives the name and the parameters. Today every signature is on one line, and none has a `rename` attribute. A parameter whose type is `tauri::State`, `AppHandle`, `tauri::AppHandle`, `tauri::Window` or `tauri::WebviewWindow` is not an argument. A parameter of type `Option<…>` is optional. The argument name the UI uses is the parameter name in camelCase, as Tauri converts it. No command has a parameter with an underscore today, so the conversion is one line.
- **Registered.** The names inside `generate_handler![…]` in `lib.rs`, without the module path (`pill::pill_hit` is `pill_hit`).
- **Fakes.** In each `tests/*.spec.ts`, a handler is `name: (…) =>` or `name: async (…) =>`. The names a handler reads are the names in a destructured first parameter (`({ id, task })`), or the properties read from a plain first parameter (`(a) => … a.id`). A handler need not read every argument.
- **Default answers.** In `tests/tauri.ts`, each `cmd === "<name>"` and each name in the `[…].includes(cmd)` list.
- **App calls.** In `src/**/*.svelte` and `src/**/*.ts`, each `invoke("<name>"`, with or without a type argument, and each `invoke(<condition> ? "<a>" : "<b>"`. When the second argument is an object literal, its keys are checked (AC27, AC28). A shorthand key counts by its name.
- **Calls with a variable name.** Five calls pass a variable today: `src/lib/Meetings.svelte`, `src/lib/Meeting.svelte`, `src/lib/Fixes.svelte`, `src/lib/Correct.svelte` and `callDo` in `src/routes/pill/+page.svelte`. The check holds a list of file to command names for them (AC29). Read each file to find the names its variable can hold.
- **Mismatches on `main`.** Fix the fake or the caller, and list each one in `build.md` (AC34).

## #440: coverage

- **Rust.** `pnpm coverage:rust` runs `cargo llvm-cov --manifest-path src-tauri/Cargo.toml` with a per-file summary on stdout and a machine-readable file under `coverage/rust/`. It runs the tests that `cargo test` runs, so the `#[ignore]` tests stay out. It needs the cmake pin of `mise.local.toml`, as the gate's build does.
- **UI.** The coverage switch is one environment variable, set only by `pnpm coverage:ui`. With it set, `vite.config.js` adds `vite-plugin-istanbul` for `src/`, and a Playwright fixture saves `window.__coverage__` of every page of every test into a folder under `coverage/`. With it unset, the plugin is not in the plugin list and the fixture does nothing. `nyc report` then turns the saved files into per-file line coverage of the source files.
- **Collecting in WebKit.** Playwright's own coverage API is Chromium only (Q4), so the fixture reads `window.__coverage__` itself: on `beforeunload` through a function the test exposes to the page, and once more for each open page when the test ends. One file per test, with a name no other worker uses.
- **Reaching every test.** The fixture is automatic only for tests that use the `test` it extends. Put it in one helper under `tests/` and change each spec's import of `test` to that helper. The change is one line per spec file.
- **Unit tests.** `pnpm coverage:unit` is Node's own test coverage: `node --test --experimental-test-coverage` over `tests/*.node-test.mjs`, limited to `src/`.
- **Ignored output.** `coverage/` and `.nyc_output/` go into `.gitignore` (AC41).
- **The report.** `docs/wiki/testing/coverage.md`, linked from a new *Testing* entry in `docs/wiki/README.md`. Sections: how to measure again, the date and commit, Rust by file, UI by folder, unit tests, the four command layer files before and after, the least covered modules that matter most, what is not measured. Write it with `.claude/skills/writing-for-humans/SKILL.md`.
- **"Matter most."** Use the rows of `.claude/skills/trial/risk.md`: a module that matches a High row ranks above one that matches a Medium row, and the lowest line coverage comes first inside each group (AC45).
- **`tickets.md`.** A lead with the count, then one `## <title>` per important gap that is left after step 5 of *Order of steps*: the body the issue will have, starting `Part of #437`, and the report line it comes from. A gap inside the four files that #441 could not test without hardware is not a ticket: the manual checklists cover it.

## #441: tests for the command layer

Work from the uncovered lines of the first measurement (Q6). For each of the four files, list every function and command body and sort each into `tested`, `pass-through` or `needs window or hardware` (the Glossary defines the three). One that holds a branch of logic is never `pass-through`. That list is the table of AC53.

- **Moving logic.** When a branch sits in a command body beside a call that needs `AppHandle`, a window or the Swift bridge, move the branch into a plain function in the same file that takes values and returns values, and call it from the command. Leave `.lock()` calls, `spawn` and event emits in the command body, so the *Concurrency* row of `risk.md` does not match.
- **`permissions.rs`.** The mapping of a status code to `Mic` or `Audio`, the System Settings URL of `open_pane` (move only the `format!` line into a function, and leave the `Command::new` line as it is, so the *Agent sandbox* row of `risk.md` does not match), the choice `ask_audio` makes, and the JSON of `State` (AC58) can run without macOS. The calls into `AVCaptureDevice`, `AXIsProcessTrusted` and the Swift bridge cannot. `permission_ask` in `lib.rs` picks one of four actions from `kind` and the microphone state: test the choice, not the action.
- **`mcp.rs`.** `tools()`, and `Server::answer` on a temporary data folder: no database file, the Settings switch off, an unknown tool name, a missing `id`, a time that is not `hh:mm:ss`, a `limit` above 100. Build the temporary database with the helpers the `agent_read` tests use.
- **`notify.rs`.** 30 lines, mostly the Swift bridge. What can run: a title or body with a NUL byte sends nothing, and `clicked` runs the stored closure. Both need the bridge call moved behind a function the test does not reach.
- **`lib.rs`.** `short` and `byte_range` already have tests. The rest is 135 commands, the tray menu and `run`. Most commands are pass-through. The branches are in commands such as `permission_ask`, `model_delete` and `meeting_delete`, and in helpers such as `last_dictation` and the menu label code.
- **The signature proof (AC56).** Run this for `lib.rs` and for `pill.rs`, and put the command and its empty output in `build.md`:

  ```sh
  base=$(git merge-base origin/main HEAD)
  diff <(git show $base:src-tauri/src/lib.rs | grep -A1 '#\[tauri::command' | grep 'fn ' | sort) \
       <(grep -A1 '#\[tauri::command' src-tauri/src/lib.rs | grep 'fn ' | sort)
  ```

- **The uncovered lines (AC55).** Take them from the second measurement's machine-readable output, per file, and match each to a row of the AC53 tables.

## Choices made here

The interview did not settle these. Each is the smallest reading of the answers. The owner confirmed all seven as written ([Q9](questions.md#q9-accept-the-seven-choices-in-designmd-choices-made-here)).

1. **What a code change is.** A changed file that is not under `docs/` and does not end in `.md`. Q2 says the hook runs "when a push to `main` changes code", and `config.md` says docs, data and issues are not code.
2. **The gate record.** Without it, the `AGENTS.md` rule and the hook would run the gate twice, 30 to 60 minutes for one push. With it the hook checks that the gate passed on the exact tree being pushed.
3. **`pnpm gate` and the hook read `config.md` only**, not `config.local.md`. `config.md` *Local overrides* names four readers of the local config, all of them the factory's.
4. **`nyc` as a second dev dependency.** `vite-plugin-istanbul` instruments, and something must turn its data into line coverage of the source files through the source maps. Q4 names only the plugin.
5. **Tickets are filed before the PR opens**, so the PR that closes #440 can list them. Q5 says who files and that it waits as `waiting: apply`, not when.
6. **#441 stays inside its four files.** Q6 lets #441 use the report to choose what to test. Gaps in other files become proposed tickets, as #440 asks.
7. **Never `--no-verify` on a push to `main`**, as an `AGENTS.md` rule. Q2 chose the hook because it holds when an agent forgets the rule.

## For the foreman

- **High tier.** Set `waiting: high-risk-start` before the build.
- **The apply step.** After the trial has no blocking charges and before step 6, show the owner `tickets.md`. Set `waiting: apply`. File each approved entry with `gh issue create --title … --body … --milestone "Test coverage" --label needs-triage`, after checking that the milestone has no open issue with the same title. Write each number into `tickets.md`, and record the approval and the filing in `events.md` (AC49 to AC51). When `tickets.md` says `None.`, skip the stop and say so in `events.md`.
- **The PR body** ends with `Closes #437`, `Closes #438`, `Closes #439`, `Closes #440` and `Closes #441`.
- **After the merge**, run `pnpm install` in the main checkout once. It installs the new dev dependencies and sets the hooks path there.

## Traps

- **The Bash tool stops a command after 10 minutes.** `pnpm gate` and a push that runs the gate take longer. Run them in the background with Monitor. The `AGENTS.md` rule must say so (AC8).
- **The hook's own tests must not run the real gate.** Give the temp repo its own `.claude/factory/config.md` with commands such as `true`, `false` and `sleep`.
- **`worktree-setup.sh` exits early in the main checkout.** The hooks path line goes above that exit. `tests/worktree-setup.node-test.mjs` checks that script's output, so keep the existing lines as they are.
- **`vite-plugin-istanbul` and Vite 8 with Svelte 5.** Check that the plugin supports both before building on it. If it does not, stop and return `status: blocked` with `needs: user decision`: Q4 chose this plugin.
- **A full page load resets `window.__coverage__`.** A test that calls `page.goto` twice loses the first page's counts unless they are saved on `beforeunload`.
- **`cargo llvm-cov` builds a second, instrumented copy of the app** in its own target folder, several GB and many minutes on a cold cache. It needs the `llvm-tools-preview` rustup component and adds it on first run.
- **`mise.toml` gains a tool.** A machine that has not run `mise install` since sees mise report the tool as missing. `README.md` names `mise install` (AC52).
- **`data_dir()` in `mcp.rs` reads the `MYNA_DIR` environment variable**, which is one value for the whole test process, and `cargo test` runs tests in parallel. Pass the folder as a parameter to the function under test instead of setting the variable in more than one test.
- **`open_pane` starts `/usr/bin/open`** and `ask_mic` waits for a macOS pop-up. A test that calls either opens System Settings or hangs (AC59).
- **`notify::setup` and `notify::send` call the Swift bridge.** Outside an app bundle the notification centre is not available. Do not call either from a test.
- **A test must never hold the database `Mutex` while it calls code that takes the same lock** (`AGENTS.md` *Tests*). `cargo test` then hangs forever (AC60).
- **`tests/models.spec.ts` line 27 has `model_select: ${select}`**, a handler whose value is a variable. Write it in the form the check reads, or teach the check that form.
- **This job's pushes go to the job branch**, so the hook it installs skips them. The builder never pushes to `main`.
