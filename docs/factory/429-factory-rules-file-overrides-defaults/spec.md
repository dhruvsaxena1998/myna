---
id: 429
title: Factory rules file that overrides the factory's defaults
issue: https://github.com/dhruvsaxena1998/myna/issues/429
created: 2026-12-04
---
# Factory rules file that overrides the factory's defaults

## Problem

The factory's settings live in `.claude/factory/config.md`, which is committed and shared by everyone who works on the repo. A person who wants the factory to behave differently on their own machine (no automatic merge even at low risk, another model for a stage, a different gate command) has to edit that file, and the edit changes the factory for the whole team or sits as an uncommitted change. There is no place for one person's settings.

The issue asked for a file of free-text rules that beats the skill and `config.md`. The interview narrowed that (`questions.md` Q1-Q3, Q5): the file is local, only the factory reads it, and it overrides what `config.md` holds, in `config.md`'s own format. It doesn't override the skill's other rules.

## Behaviour

The words used here: the **local config** is the file `.claude/factory/config.local.md` in the main checkout. The **merged config** is `config.md` with the local config applied by the rules in step 3. A **reader** is one of the four things that read `config.md` today: the foreman (`.claude/skills/factory/SKILL.md`), `factory-router`, `factory-builder` and the dashboard server.

### The local config

1. **The file.** A person creates `.claude/factory/config.local.md` in their main checkout by hand. Git ignores it, so it is never committed (Q1, Q6). Nothing creates it for them, and the factory works as today without it.
2. **Its format.** The same sections and format as `config.md`, holding only what the person changes (Q5, Q6). For example:

   ````markdown
   ## Models

   | Stage | Default | Allowed |
   |---|---|---|
   | builder | sonnet (effort high) | sonnet |

   ## Gate

   | Check | Command | Deadline |
   |---|---|---|
   | Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml -- --test-threads=4` | 20 min |

   ## Merge

   ```yaml
   auto_merge: []
   ```
   ````

3. **How it merges** (Q7).
   - **Key by key.** A `key: value` line in the local config replaces the whole value of the same key in `config.md`. The keys are the ones `config.md` has: `tracker`, `port`, `otlp_port`, `auto_merge`, `merge`, `max_rounds`, `stall_minutes`. So `auto_merge: []` means the foreman merges no tier itself.
   - **Row by row.** A row in the local config's *Models* or *Gate* table replaces the `config.md` row with the same first cell (the stage, or the check's name), all cells of it. A replaced check keeps its place in `config.md`'s order.
   - **Everything else stays.** A key or row the local config doesn't list is as `config.md` has it.
   - **Only keys and rows are read.** Sentences in the local config change nothing. The sentences of `config.md` (the gate's order and deadlines rule, "a job that changes no code skips the gate") still apply.
   - **No file, no change.** With no local config, or an empty one, the merged config is `config.md`.
   - **A row `config.md` doesn't have** (Q12). A local *Gate* row whose first cell matches no `config.md` row is a new check: it is added after `config.md`'s rows, in the local config's order, and runs last. A local *Models* row whose first cell matches no `config.md` row is not read.
   - **No row can be dropped** (Q12). The local config has no way to remove a check or a stage. A check can be replaced, command and deadline, by a row of the same name.
4. **Where the rules are written.** `config.md` gains a section, `## Local overrides`, that holds steps 1-3, step 5 and the two lines of step 12 (in `build.md`, and in the issue filed when `main` breaks). It is the one place the merge rules are written. `SKILL.md`, the router's and the builder's definitions point to it and don't repeat them. For what worktree setup copies, the section points to `AGENTS.md` *Worktrees*, which says its copy rules are "written only here" (Q17).
5. **One copy, in the main checkout** (Q11). Every reader reads the main checkout's local config, also when it runs for a job in a worktree. `scripts/worktree-setup.sh` doesn't copy the file into a worktree, and a `config.local.md` inside a worktree is not read. Each reader reads the file when it runs: the foreman at the start of each command and before each gate run, the router and the builder each time they start, the dashboard server when it starts. So an edit applies from the next read, with one exception in step 8. A dashboard that is already running keeps the ports it started on, so a person who changes `port` or `otlp_port` stops it first; the foreman's next command then starts it on the new port (Q20).

### Models

6. **The order** (Q4, Q8). For each stage, the first of these that names a model wins:
   1. the user's `--model <stage>=<model>` flag;
   2. the stage's row in the local config's *Models* table: its *Default* cell;
   3. the router's pick from the *Allowed* column;
   4. the *Default* in `config.md`.
7. **A local row pins the stage.** The foreman gives `factory-router` the path of the main checkout's local config, beside `config.md`. For a stage that has a row in the local config, the router makes no pick: it writes the row's *Default* cell into `state.md` `models`, with the reason `pinned by config.local.md`. A cell written as `sonnet (effort high)` gives the effort too, as in `config.md`. The pinned model doesn't have to be in `config.md`'s *Allowed* column, because the local row replaces the whole row (Q3). For every other stage the router picks as today. When the file at that path doesn't exist, no stage is pinned (Q19). The foreman then applies `--model` flags over the result, as today.
8. **When a pin applies.** A pin applies when the router runs: at intake for `spec`, `enrich` and `research`, after enrich passes for `builder`, `prosecutor` and `judge`. A model already written to `state.md` stays when the local config changes later: a running job doesn't switch (Q13). The edit applies to the stages the router has not yet handled, and to later jobs.
9. **The router's own model.** A local `router` row sets the model the foreman starts `factory-router` on.

### The gate and the other settings

10. **The foreman** takes every setting it reads from `config.md` today from the merged config: the tracker, the dashboard's port for its health check, `auto_merge` at the end of step 6, `max_rounds`, and the gate it runs itself in steps 6 and 7.
11. **The builder.** The foreman's brief to `factory-builder` gains the absolute path of the main checkout's local config (Q11). The builder reads `config.md` from its worktree as today, applies the local config's *Gate* rows, and runs that gate. When the file at that path doesn't exist, the gate is `config.md`'s (Q19).
12. **Saying that a local row changed the gate** (Q14). When a check of the round's gate came from a local row (replaced or added), the builder adds one line to the gate results of that round in `build.md`: `gate rows from config.local.md: <check>, <check>`. It names the checks only, not their commands. With no such check, or when the gate is skipped because the job changed no code, the line is absent. The foreman's PR body (step 6.2) carries the same line for the gate run whose results it shows, the foreman's own run in step 6.1, not the line in `build.md`: a local config edited after the last build round can change which checks came from a local row (trial 2, C3). When the gate run in step 7.1 has a different set of such checks, the foreman adds that run's line to the PR as a comment before merging; when the set has gone back to empty, the comment reads `gate rows from config.local.md: none`, which takes back the PR body's line (trial 3, C5).

    **Saying that a local key changed merging** (trial 2, C1). When `auto_merge`, `merge` or `max_rounds` came from the local config, the PR body says so in one line: `config.local.md overrides: <key>, <key>`. It names the keys only, not their values. With no such key the line is absent. The line records the local keys as they were when the PR body was written (step 6.2); it is not refreshed if the local config changes while the PR waits (trial 3, C4).

    **The check of `main`** (Q21). The gate the foreman runs on `main` after a merge (step 7.3) is the merged gate, as its other gate runs are. When that run fails and a check of it came from a local row (replaced or added, whether or not it is the check that failed), the `needs-triage` issue the foreman files carries the same line, `gate rows from config.local.md: <check>, <check>`, beside the failing output. With no such check the issue has no such line. `main.md` keeps its three fields.
13. **The dashboard server.** `readConfig` in `factory/dashboard/server.mjs` reads the four keys it reads today (`port`, `otlp_port`, `tracker`, `stall_minutes`). For each key it takes the local config's value when the local config has that key, else `config.md`'s, else the built-in default it has today. `start` reads `config.md` from its own checkout as today, and the local config from the main checkout (`root`). A `port` or `otlpPort` option passed to `start` still beats both files. `readConfig` takes a second argument: the checkout root whose `.claude/factory/config.local.md` it reads, as the first argument is the checkout root whose `.claude/factory/config.md` it reads. Called with one argument it reads no local config. A second root that has no `config.local.md` is not an error. The test on `main` that asserts the repo's own ports (`readConfig(repo)`, `server.test.mjs` line 136) so still passes in a checkout whose person has a local `port` (Q16).
14. **A changed `otlp_port`.** `SKILL.md` *Usage* says that a person who overrides `otlp_port` also changes the port in `OTEL_EXPORTER_OTLP_ENDPOINT` in their `mise.local.toml`, and restarts any open Claude Code session in the repo, as *Usage* already asks when the section is first added. A worktree made before the change holds its own copy of the old endpoint (`AGENTS.md`, *Worktrees*: the `[env]` section is copied once), so *Usage* says to change it there too (Q23).

### Docs

15. `AGENTS.md`: *Factory* names the local config in one line (local, gitignored, overrides `config.md` for one machine, rules in `config.md`). The copy rules in *Worktrees* list `.claude/factory/config.local.md` among the files that are not copied, read from the main checkout only.
16. ADR 0004's *Models per stage* line names the local config and the order of step 6. The ADR's other lines that give a setting's value (a PR merges itself at low risk, 3 rounds, stalled after 30 minutes) stay as they are: they describe `config.md`'s values, which were settings before this job, and Q3 lets the local config change what `config.md` holds (Q24).
17. `README.md` doesn't change. It describes the app and has no factory section.

## Acceptance criteria

AC1 and AC2 are checked with git and `grep`. No check of this job writes a `.claude/factory/config.local.md` into the real main checkout: the factory running the job would read it (Q15). AC3-AC8 and AC24 are tests in `factory/dashboard/server.test.mjs`, run with `pnpm --dir factory/dashboard test`; each builds its folders in a temp directory. That command is not in `config.md`'s gate, so the builder runs it as well as the gate and records it in `build.md`. AC9-AC18, AC21-AC23 and AC25 are checked by reading the changed files on the job branch. AC19 and AC20 are checked with `git diff` and `grep`.

### The file is local

- **AC1** On the job branch, `git check-ignore -q .claude/factory/config.local.md` exits 0, and `git ls-files .claude/factory/` lists only `.claude/factory/config.md`.
- **AC2** `git diff --quiet main -- scripts/worktree-setup.sh` exits 0, and `grep -c 'config.local' scripts/worktree-setup.sh` prints 0. The script copies only the files it names, so with AC1 no worktree gets the file.

### The dashboard server (`factory/dashboard/server.mjs`)

- **AC3** In AC3-AC6 and AC24, `folder` is a temp checkout root, and its `config.md` and `config.local.md` are the files in its `.claude/factory/`. Given a folder whose `config.md` is `port: 5000` and that has no `config.local.md`: `readConfig(folder)` and `readConfig(folder, folder)` each return `port` 5000, `otlpPort` 4318, `tracker` `github` and `stallMinutes` 30, the same as on `main`.
- **AC4** Given `config.md` with `port: 5000` and `otlp_port: 5001`, and a `config.local.md` holding `port: 6000   # mine` inside a `yaml` fence: `readConfig(folder, folder)` returns `port` 6000 and `otlpPort` 5001.
- **AC5** Given `config.md` with `tracker: github` and `stall_minutes: 30`, and a `config.local.md` with `tracker: other`, `otlp_port: 7001` and `stall_minutes: 5`: `readConfig(folder, folder)` returns `tracker` `other`, `otlpPort` 7001 and `stallMinutes` 5.
- **AC6** Given the `config.md` of AC3 and a `config.local.md` that is empty, or that holds only a sentence and a *Models* table: `readConfig(folder, folder)` returns what AC3 does.
- **AC7** Given a temp `root` that has no `config.md`, holds `.claude/factory/config.local.md` with `stall_minutes: 1`, and holds one job in `factory/state/` with `stage: build`, `waiting: null` and a `heartbeat` 5 minutes old: after `start({ root, port: 0, otlpPort: 0 })`, `GET /api/jobs` returns that job with `stalled` true. With the local config removed and the server started again, the same request returns it with `stalled` false. This shows `start` reads the local config from `root` and `config.md` from its own checkout.
- **AC24** Given the folder of AC4: `readConfig(folder)`, with one argument, returns `port` 5000.
- **AC8** Every test that is in `server.test.mjs` on `main` still passes, unchanged.

### The merge rules (`.claude/factory/config.md`)

- **AC9** `config.md` has a section headed `## Local overrides`. It gives the path `.claude/factory/config.local.md`, and says the file is gitignored, optional, written by hand, and read from the main checkout only. It points to `AGENTS.md` *Worktrees* for what worktree setup copies, and says a running dashboard keeps its ports until it is restarted.
- **AC10** The *Local overrides* section states the merge rules of Behaviour 3: a key replaces the whole value of the same key; a *Models* or *Gate* row replaces the whole `config.md` row with the same first cell; a replaced check keeps its place in `config.md`'s order; what the local config doesn't list stays; only keys and rows are read; a missing or empty file changes nothing.
- **AC11** `config.md`'s *Models* section gives the order of Behaviour 6 with its four sources, and says a row in the local config pins the stage so the router makes no pick for it.
- **AC12** Every key, table row and value that `config.md` has on `main` is the same on the job branch.

### The foreman (`.claude/skills/factory/SKILL.md`)

- **AC13** The *Read first, every time* line names the main checkout's `.claude/factory/config.local.md`, read on top of `config.md` when it exists, and points to `config.md`'s *Local overrides* for the rules. `SKILL.md` says once that every setting the skill takes from `config.md` (it names `auto_merge`, `max_rounds`, the port and the gate) comes from the merged config. `SKILL.md` says the foreman reads the local config again before each gate run it makes (steps 6 and 7). `SKILL.md` doesn't restate the merge rules.
- **AC14** Step 1.4 (*Route*) and the routing paragraph of step 3 each list the local config's path among what the foreman gives `factory-router`, and still say the `--model` flags are applied over the router's result afterwards. `SKILL.md` says the foreman starts `factory-router` on the merged config's `router` model.
- **AC15** Step 4 lists the absolute path of the main checkout's local config among what the foreman gives `factory-builder`.
- **AC16** *Usage* says that overriding `otlp_port` in the local config needs the same port in `OTEL_EXPORTER_OTLP_ENDPOINT` in `mise.local.toml`, in the main checkout and in each worktree made before the change, and a restart of open Claude Code sessions.

### The router and the builder (`.claude/agents/`)

- **AC17** `factory-router.md` says its brief gives the local config's path, and that for a stage with a row in the local config's *Models* table it writes that row's *Default* model (and effort, when the cell names one) with the reason `pinned by config.local.md`, and makes no pick of its own. It says a missing file pins no stage. For a stage without a local row its instructions are the same as on `main`.
- **AC18** `factory-builder.md` says the gate is `config.md`'s *Gate* with the *Gate* rows of the local config applied, read from the absolute path in its brief, says a missing file leaves `config.md`'s gate as it is, and points to *Local overrides* for the rule.

### Rows `config.md` doesn't have, and the gate's record

- **AC21** `config.md`'s *Local overrides* section says that a local *Gate* row whose first cell matches no `config.md` row is added after `config.md`'s rows and runs last, that a local *Models* row whose first cell matches no `config.md` row is not read, and that the local config can't drop a row. It also says that `build.md`, the PR body and the issue filed when the check of `main` fails name the checks that came from a local row (Behaviour 12).
- **AC22** `config.md`'s *Models* section, or *Local overrides*, says a pin applies when the router runs, and that a model already in a job's `state.md` stays when the local config changes later.
- **AC23** `factory-builder.md` tells the builder to add the line `gate rows from config.local.md: <checks>` to the round's gate results in `build.md` when a check came from a local row, replaced or added, naming the checks only, and to leave the line out otherwise. `SKILL.md` step 6.2 lists that line among what the PR body contains, taken from the foreman's own gate run in step 6.1 rather than from `build.md`, and step 7.1 says a run with a different set of such checks adds its line to the PR as a comment before merging, `gate rows from config.local.md: none` when the set went back to empty (trial 2, C3; trial 3, C5).
- **AC26** `SKILL.md` step 6.2 lists, among what the PR body contains, the line `config.local.md overrides: <keys>` naming each of `auto_merge`, `merge` and `max_rounds` that came from the local config, keys only, and says the line is absent when none did. `config.md`'s *Local overrides* says the same (trial 2, C1).
- **AC25** `SKILL.md` step 7.3 says the gate it runs on `main` is the merged gate, and that the `needs-triage` issue it files carries the line `gate rows from config.local.md: <checks>` when a check of that run came from a local row, and no such line otherwise (Q21).

### Docs, and nothing else

- **AC19** `AGENTS.md` *Factory* names the local config in one line, and the copy rules in *Worktrees* list `.claude/factory/config.local.md` as not copied. ADR 0004's *Models per stage* line names the local config between the `--model` flag and the router.
- **AC20** The job's diff against `main` changes only `.gitignore`, `.claude/factory/config.md`, `.claude/skills/factory/SKILL.md`, `.claude/agents/factory-router.md`, `.claude/agents/factory-builder.md`, `factory/dashboard/server.mjs`, `factory/dashboard/server.test.mjs`, `AGENTS.md`, `docs/adr/0004-software-factory.md` and this pack. `grep -rn push_main` over those files, this pack left out, finds nothing.

## Out of scope

- A `push_main` setting, or any rule about pushing to `main` (Q9). The only push to `main` the factory makes is a finished job's pack from `/factory status <id>`. A follow-up issue can add it.
- Free-text rules, and overriding anything the skill says that `config.md` doesn't hold (Q3, Q5). `CLAUDE.md` and `CLAUDE.local.md` are not read for factory rules (Q2).
- A committed, shared override file (Q1).
- Copying the local config into worktrees, or reading a worktree's copy (Q11).
- Dropping a gate check or a stage, and adding a *Models* row for a stage `config.md` doesn't have (Q12).
- Changing a running job's recorded models when the local config changes (Q13).
- Recording the commands of local gate rows, the values of local keys, or local model rows, in `build.md`, the PR or the issue filed when `main` breaks. Only the names of the checks (Q14, Q21) and of the merge keys (trial 2, C1) are recorded.
- Refreshing the `config.local.md overrides:` line after step 6.2. It records the keys as of the PR body (trial 3, C4).
- A separate gate for the check of `main` that ignores local rows, and any new field in `main.md` (Q21).
- Checking the local config for mistakes. A value a reader can't use behaves as the same value in `config.md` does today, and a key `config.md` doesn't have is not read.
- A template or example file, a command that creates the local config, and showing the local config or its effect on the dashboard.
- `factory-spec`, `factory-enrich`, `/trial`, the tracker files, `format.md` and the `SessionStart` hook: none reads `config.md`, and none changes.
- App code: nothing under `src/`, `src-tauri/` or `extension/` changes.

## Expected risk

No row of `.claude/skills/trial/risk.md` matches, so the expected tier is low. The diff changes one function of the factory's local dashboard server and its test, one `.gitignore` line, and markdown that agents read (`config.md`, `SKILL.md`, two agent definitions, `AGENTS.md`, ADR 0004). The dashboard is not the app: no `#[tauri::command]`, no stored app data, nothing a build looks up. The local config is a new file, so no older build or older job reads it, and `config.md`'s own keys and rows don't change (AC12).

One thing for the security prosecutor's general list, though no row names it: the local config's *Gate* rows hold commands that the foreman and the builder run. The file is gitignored and read from the main checkout only (Behaviour 5), so a branch, a PR or a builder working in a worktree can't supply one; only the person at the machine can. `build.md`, the PR body and the issue filed when the check of `main` fails name the checks that came from it (Behaviour 12), so a reviewer can tell the gate differed from `config.md`'s. A local row can still make a check weaker on that person's machine, for their own builds and their check of `main`; the user accepted that (Q21), and the trial and the PR's named checks are what catch it.
