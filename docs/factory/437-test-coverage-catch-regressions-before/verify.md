---
proved: 64/64
failing: []
---

64/64 proved

Every criterion passes after build round 4, trials 2 to 4 and the apply step.

## Round 2

Rows that changed since Round 1, proved by the Evidence agent in trials 2 to 4 on the round 4 code (`4c9d909`). Every other row stands as in Round 1.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC17 | `tests/gate.node-test.mjs` "trial-1 C2"; temp repo | `git mv src/app.ts docs/app.ts` pushed to `main` with a failing gate: the gate ran, `push refused`. Removing `--no-renames` turns the test red. | pass |
| AC20 | `tests/worktree-setup.node-test.mjs` "437 AC20 …"; temp repos, sandboxed HOME | Untracked hook in the common `hooks` folder runs `main`'s `pre-push`; a branch changing `pre-push` and adding `post-checkout` runs neither. Local and worktree `.githooks` removed; global `.githooks` or any other value: exit 1 naming scope and value, no hook, value left set (Q19). | pass |
| AC21 | `git ls-files -s .githooks/pre-push`; `package.json` `prepare` | reading: `100755`; `prepare` runs `scripts/install-hook.sh`; nothing sets `core.hooksPath`. | pass |
| AC22 | `README.md` development section; `AGENTS.md` *Worktrees* | reading: `pnpm gate`, the installed hook runs the gate on a code push to `main`; setup installs the push hook. | pass |
| AC49 | `gh issue list --milestone "Test coverage"`; `tickets.md` | All 9 approved entries are open issues #445-#453 in *Test coverage*, with the entry's title and body; `tickets.md` records each number under **Filed:**. | pass |
| AC50 | `tickets.md`, `gh issue list` | The owner approved every entry, so no unapproved entry exists; no other issue was created. | pass |
| AC51 | `events.md` | `[apply] user: approved all 9 entries in tickets.md`, then `[apply] foreman: filed #445-#453 …`. | pass |
| AC62 | `tests/gate.node-test.mjs` "AC62: a missing config, no Gate table, or an unreadable row …" | `node --test --test-name-pattern=AC62`: 1 pass. Missed in Round 1's matrix, checked by the foreman before the PR. | pass |
| AC63 | `.claude/skills/release/SKILL.md` step 4 | reading: "This push changes code, so the `pre-push` hook runs the gate on it … Run it in the background watched by Monitor"; no `--no-verify` in the skill. Missed in Round 1's matrix, checked by the foreman before the PR. | pass |
| AC64 | `tests/commands.node-test.mjs` AC64 and the AC33 real-tree assert | Renaming `folder_rename`'s `name` in `lib.rs` fails `pnpm test:unit` naming `Meetings.svelte`; renaming `fix_add`'s `key` names `Fixes.svelte` and `Correct.svelte`. | pass |

## Round 1

Run in the trial worktree `myna.trial-437` on `811f9fa`. "Bite" means: the named lines were mutated, the test went red, then the lines were restored and the test went green. The Rust bites were 7 rounds of `cargo test --lib`. Each of the 27 new tests went red on at least one mutation of its own function, and every function the tables mark `tested` was mutated once. Done-checks on the restored tree: `cargo test` 474 passed (10 ignored, 7 s), clippy exit 0 with no warning in a changed line (the one in `lib.rs`, `let_and_return` at 1180, is `main`'s line 1100), `pnpm check` 0 errors, `pnpm test:unit` 49/49, `pnpm test:extension` 30/30, `pnpm test:ui` 407 passed.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `.claude/skills/factory/SKILL.md` step 6.1, sub-bullet | reading: a failing gate run opens no PR and goes to step 4 with the check's name and output as the blocking charge | pass |
| AC2 | `SKILL.md` step 7.1, sub-bullet | reading: no `gh pr merge`, the PR stays open, go to step 4 with the check as the charge | pass |
| AC3 | `SKILL.md` *A failing gate at step 6.1 or 7.1* | reading: counts toward `max_rounds`; `waiting: rounds-exhausted` with the failing check as the open charge | pass |
| AC4 | `SKILL.md` step 6.3 | reading: a PR already open gets `gh pr edit --body-file`, and no second PR | pass |
| AC5 | `SKILL.md` *A failing gate…* | reading: `<time> [pr] foreman: gate fail: <check>` | pass |
| AC6 | `SKILL.md` same paragraph and *Jobs that change no code* | reading: "skips the gate here too" and "(at steps 6.1 and 7.1 too)" | pass |
| AC7 | `AGENTS.md` *Tests*, new bullet 1 | reading: `pnpm gate`, the rows of `config.md` *Gate*, "all of them"; no shorter list | pass |
| AC8 | `AGENTS.md` *Tests*, new bullet 2 | reading: background with Monitor; "Never push to `main` with `--no-verify`" | pass |
| AC9 | `tests/gate.node-test.mjs` "AC9: …" | bite: `exit 1` after "gate failed" removed → red, restored → green | pass |
| AC10 | "AC10: …" | bite: pass line printed as `<name>: ok` → red, restored → green | pass |
| AC11 | "AC11: …" | bite: the deadline kills only the pid, not its group (`-$p` → `$p`) → red (the background `sleep` lives on), restored → green | pass |
| AC12 | "AC12: …" | bite: the record write disabled → red, restored → green | pass |
| AC13 | "AC13: …" | bite: the `git status --porcelain` check made `false` → red, restored → green | pass |
| AC14 | "AC14: …" | bite: the gate's failure in the hook ignored (`\|\| true`) → red, restored → green | pass |
| AC15 | "AC15: …" | bite: the hook runs `true` instead of the gate → red, restored → green | pass |
| AC16 | "AC16: …" | bite: the record match disabled → red, restored → green | pass |
| AC17 | "AC17: …"; trial experiment | bite: the docs/`.md` filter removed → red, restored → green. But a push that runs `git mv src/app.ts docs/app.ts` on a failing gate went through with no gate run; the remote's `main` lost `src/app.ts` (C2) | fail |
| AC18 | "AC18: …" | bite: the `refs/heads/main` filter removed → red, restored → green | pass |
| AC19 | "AC19: …" | bite: the HEAD-and-clean condition made `true` → red, restored → green | pass |
| AC20 | `tests/worktree-setup.node-test.mjs` "437 AC20: …" | bite: `core.hooksPath` renamed in `worktree-setup.sh` → red, restored → green | pass |
| AC21 | `git ls-files -s .githooks/pre-push`; `package.json` `prepare` | reading: `100755`; `git config core.hooksPath .githooks` | pass |
| AC22 | `README.md` development section; `AGENTS.md` *Worktrees* | reading: `pnpm gate`, and the hook runs the gate on a code push to `main`; worktree setup sets the hooks path | pass |
| AC23 | `tests/commands.node-test.mjs` "437 AC23: …" | bite: the "is not a command" finding for fakes removed → red, restored → green | pass |
| AC24 | "437 AC24: …" | bite: the handler's read arguments not checked → red, restored → green | pass |
| AC25 | "437 AC25: …" | bite: the default-answer finding disabled → red, restored → green | pass |
| AC26 | "437 AC26: …" | bites: the invoke "not a command" finding removed → red; the choice reads only its first name → red; restored → green | pass |
| AC27 | "437 AC27: …" | bite: the passed keys not checked → red, restored → green | pass |
| AC28 | "437 AC28: …" | bites: the required-argument check off → red; every argument counted as required, `Option` too → red; restored → green | pass |
| AC29 | "437 AC29: …" | bites: an unlisted variable name passes → red; the listed names not checked → red; restored → green | pass |
| AC30 | "437 AC30: …" | bite: the `generate_handler!` check off → red, restored → green | pass |
| AC31 | "437 AC31: …" | bite: `FILLED` matches nothing → red, restored → green | pass |
| AC32 | "437 AC32: …" | bite: `plugin:` names checked → red, restored → green | pass |
| AC33 | "437 AC33: …" | passes on the real tree; bites: `fn meeting_rename(` renamed → red; its `title` argument renamed → red; restored → green | pass |
| AC34 | `build.md` *Mismatches the command check found on `main`* | reading: none; the one form change is in `tests/models.spec.ts` (a test fake) | pass |
| AC35 | `mise.toml` | reading: `"aqua:taiki-e/cargo-llvm-cov" = "0.9.2"`; `grep -rn "cargo install\|cargo-llvm-cov" scripts package.json` finds no installer | pass |
| AC36 | `build.md` *Coverage output*; trial rerun | reading: every `.rs` file and `TOTAL`; the trial's own `pnpm coverage:rust` run below | pass |
| AC37 | `build.md`; trial rerun | reading: 406 passed + 1 skipped = 407, the same as `pnpm test:ui`'s 407; per-file table. Trial rerun: exit 0 | pass |
| AC38 | `build.md`; trial rerun | reading and rerun: `pnpm coverage:unit` prints `meetings.ts 91.11`, the one `src/lib` file the unit tests import | pass |
| AC39 | `build.md`; trial rerun | `env -u MYNA_COVERAGE pnpm build` exit 0, `grep -rl __coverage__ build/` prints nothing (exit 1). Weak proof: `MYNA_COVERAGE=1 pnpm build` also prints nothing, because the plugin doesn't instrument `vite build`. AC40 is the real proof | pass |
| AC40 | `tests/coverage.spec.ts` | bite: `vite.config.js` always adds istanbul → red (`Received: "object"`), restored → green | pass |
| AC41 | trial rerun | after `pnpm coverage:unit`, `coverage:ui` and `coverage:rust` in the trial worktree, `git status --porcelain` printed nothing | pass |
| AC42 | `docs/wiki/testing/coverage.md`, `docs/wiki/README.md` | reading: the date 2026-12-04, commit `051310e`, the three commands; linked under *Testing* | pass |
| AC43 | `coverage.md` | reading: the Rust table per file, the UI by folder, the unit numbers; they match `build.md`. Note: the UI column "Lines not run" lists nyc's uncovered lines, branches included, so files at 100% list lines (C5) | pass |
| AC44 | `coverage.md` *The command layer before and after #441* | reading: before and after for all four files | pass |
| AC45 | `coverage.md` *Least covered modules that matter most* | reading: High rows first, then Medium, each ascending, each names its row. Note: it leaves out the four command-layer files and `apple.rs`, `voz.rs`, `who.rs` (model loading, 36–59%) (C5) | pass |
| AC46 | `coverage.md` *What the numbers leave out* | reading: `#[ignore]` model tests, hardware and permissions, the extension, the dashboard | pass |
| AC47 | `config.md` *Gate*, `scripts/gate.sh`, `package.json` | reading: no coverage row and no threshold; `coverage:ui` exits with Playwright's status, `coverage:rust` has no `--fail-under` | pass |
| AC48 | `tickets.md` | reading: 7 entries, each with a title, a body that starts `Part of #437` and its report line | pass |
| AC49 | after apply | | waiting |
| AC50 | after apply | | waiting |
| AC51 | after apply | | waiting |
| AC52 | `README.md` | reading: the three coverage scripts, `mise install`, a link to the report | pass |
| AC53 | `build.md` *The command layer* | reading: four tables. A scan of every `fn` in `lib.rs` found none missing from the table; the bodies sampled as `pass-through` have no branch of their own | pass |
| AC54 | the 27 new tests | all pass in `cargo test` (474). Bites, one mutation per function marked `tested`, 7 rounds: every one of the 27 went red at least once; restored → 474 green | pass |
| AC55 | `build.md` *Lines not run in the four files* | reading: each range is in a `pass-through` or `needs window or hardware` function, except `notify.rs` 63–64, a test closure that must not run (explained there) | pass |
| AC56 | trial diff | `diff` of the `#[tauri::command]` `fn` lines, `main` against the branch, for `lib.rs` and `pill.rs` (the only files with commands): empty | pass |
| AC57 | trial diff | `diff` of the `generate_handler![…]` block: empty | pass |
| AC58 | `permissions::tests::state_serialises_as_the_ui_reads_it` | bite: `rename_all = "lowercase"` removed from `Mic` → red, restored → green | pass |
| AC59 | the new test modules | reading: no `apple::`, `ask_*`, `open_pane`, `setup`/`send` or audio call; the `mcp.rs` tests use `tempfile` folders through `Reader.dir`; `lib.rs` tests use `tempfile` databases | pass |
| AC60 | the new test modules; `cargo test` | reading: no test holds the database `Mutex`. `cargo test` took 7 s of test time (2.5 min with a cold build), inside the 10 min deadline | pass |
| AC61 | `git diff f52c952 -- src-tauri/src/storage.rs` | empty; the Rust diff adds no serde attribute or setting key (only `use serde_json::json` in tests) | pass |
