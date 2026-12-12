# Factory config

Everything about this project that the factory needs and can't read from `AGENTS.md`. Read by `/factory` (`.claude/skills/factory/SKILL.md`) and the dashboard, with one person's local config on top (*Local overrides*).

## Tracker

```yaml
tracker: github   # github; instructions in .claude/skills/factory/trackers/<tracker>.md
```

## Dashboard

```yaml
port: 4317
otlp_port: 4318   # the OTLP receiver for usage records (factory SKILL.md, Usage); 127.0.0.1 only
```

## Models

Defaults per stage. The router (`factory-router`) may pick another model from the stage's *Allowed* column, with a one-line reason. Effort is set only where the table names it. For each stage, the first of these that names a model wins:

1. the user's `--model <stage>=<model>` flag;
2. the stage's row in the local config's *Models* table (*Local overrides*): its *Default* cell;
3. the router's pick from the *Allowed* column;
4. the *Default* here.

A row in the local config pins the stage: the router makes no pick for it and writes the row's *Default* with the reason `pinned by config.local.md`. A pin applies when the router runs (at intake for `spec`, `enrich` and `research`, after enrich passes for `prover`, `test-writer`, `builder`, `prosecutor` and `judge`). A model already in a job's `state.md` stays when the local config changes later. A local `router` row sets the model the router itself runs on.

| Stage | Default | Allowed |
|---|---|---|
| spec | opus | opus, fable |
| enrich | opus | opus, fable |
| prover | opus | opus, sonnet |
| test-writer | opus | opus, sonnet |
| research | sonnet | sonnet, opus |
| builder | opus | opus, sonnet (effort high) |
| prosecutor | sonnet | sonnet, opus |
| judge | opus | opus |
| router | haiku | haiku |

The interview runs in the user's own session, on whatever model it uses.

## Gate

The local gate: every check a build round must pass. Run from the job's worktree, in this order, stopping at the first failure. Each runs with a time limit (`AGENTS.md`, *Tests*): in the background, watched by Monitor with the deadline given.

| Check | Command | Deadline |
|---|---|---|
| app builds | `pnpm tauri build --debug --no-bundle` | 15 min |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | 10 min |
| clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets` (no warnings beyond those on `main`) | 10 min |
| frontend types | `pnpm check` | 5 min |
| unit tests | `pnpm test:unit` | 5 min |
| extension tests | `pnpm test:extension` | 5 min |
| UI tests | `pnpm test:ui` (only when the diff touches `src/` or `tests/`) | 10 min |

`scripts/gate.sh` (`pnpm gate`) reads this table: it runs the first backtick span of *Command* and reads "N min" from *Deadline*, so the command must come first in its cell.

A job that changes no code (docs, data, issues only) skips the gate and records "gate skipped: no code changed" in `build.md`.

## Merge

```yaml
auto_merge: [low]       # tiers the foreman merges itself; others wait for /factory approve
merge: squash
max_rounds: 3           # build rounds; the spec review (enrich) has no cap
stall_minutes: 30
```

## Local overrides

One person can change these settings on their own machine without changing them for the team.

- **The file:** `.claude/factory/config.local.md`, in the main checkout. It is optional, written by hand, and gitignored, so it is never committed. Nothing creates it, and without it the factory works from this file alone. Every reader (the foreman, `factory-router`, `factory-builder`, the dashboard server) reads the main checkout's copy, also for a job in a worktree; a `config.local.md` inside a worktree is not read. For what worktree setup copies, see `AGENTS.md`, *Worktrees*.
- **Its format:** the sections and format of this file, holding only what changes. For example, a `## Models` table with the row `| builder | sonnet (effort high) | sonnet |`, a `## Gate` table with a `Rust tests` row, and `auto_merge: []` in a `yaml` fence.
- **How it merges:**
  - A `key: value` line replaces the whole value of the same key here (`tracker`, `port`, `otlp_port`, `auto_merge`, `merge`, `max_rounds`, `stall_minutes`). So `auto_merge: []` means the foreman merges no tier itself.
  - A row of its *Models* or *Gate* table replaces the whole row here with the same first cell (the stage, or the check's name). A replaced check keeps its place in this file's order.
  - A key or row it doesn't list stays as this file has it.
  - Only keys and rows are read. Its sentences change nothing, and this file's sentences (the gate's order and deadlines, the skipped gate for a job that changes no code) still apply.
  - A missing or empty file changes nothing.
  - A *Gate* row whose first cell matches no row here is a new check: it is added after this file's rows, in the local config's order, and runs last. A *Models* row whose first cell matches no row here is not read.
  - No row can be dropped. A check can only be replaced, command and deadline, by a row of the same name.
- **When it is read:** each reader reads the file when it runs: the foreman at the start of each command and before each gate run, the router and the builder each time they start, the dashboard server when it starts. An edit applies from the next read; a model already in a job's `state.md` stays (*Models*). A running dashboard keeps the ports it started on until it is restarted, so stop it after changing `port` or `otlp_port`; the foreman's next command starts it on the new port.
- **Saying that a local row changed the gate:** when a check of a gate run came from a local *Gate* row (replaced or added), the run's record names those checks, never their commands, in one line: `gate rows from config.local.md: <check>, <check>`. The builder writes it in that round's gate results in `build.md`; the PR body carries the line of the foreman's own gate run before the PR (not `build.md`'s), a later run before merging with a different set adds its line to the PR as a comment, and the `needs-triage` issue filed when the check of `main` fails carries it beside the failing output. With no such check, the line is left out.
- **Saying that a local key changed merging:** when `auto_merge`, `merge` or `max_rounds` came from the local config, the PR body says so in one line, `config.local.md overrides: <key>, <key>`, naming the keys, never their values. With no such key, the line is left out.
