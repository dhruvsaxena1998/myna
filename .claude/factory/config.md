# Factory config

Everything about this project that the factory needs and can't read from `AGENTS.md`. Read by `/factory` (`.claude/skills/factory/SKILL.md`), with one person's local config on top (*Local overrides*).

## Tracker

```yaml
tracker: github   # github; instructions in .claude/skills/factory/trackers/<tracker>.md
```

## Models

The model of each stage. For each stage, the first of these that names a model wins:

1. the user's `--model <stage>=<model>` flag;
2. the stage's row in the local config's *Models* table (*Local overrides*): its *Default* cell;
3. the *Default* here.

The foreman writes them into `state.md` `models` at intake (factory skill, step 1). A model already in a job's `state.md` stays when the config changes later. The *Allowed* column lists the models that have worked for the stage; a `--model` flag may name another. Effort is set only where a cell names it.

| Stage | Default | Allowed |
|---|---|---|
| spec | fable | fable, opus |
| enrich | fable | fable, opus |
| prover | opus | opus, sonnet |
| test-writer | sonnet | sonnet, opus |
| research | sonnet | sonnet, opus |
| builder | sonnet (effort high) | sonnet (effort high), opus |
| reviewer | opus | opus, sonnet |

The interview runs in the user's own session, on whatever model it uses.

## Gate

The local gate: the checks a build round must pass. Run from the job's worktree, in this order, stopping at the first failure. Each runs with a time limit (`AGENTS.md`, *Tests*): in the background, watched by Monitor with the deadline given.

| Check | Command | Deadline | Runs when the diff touches |
|---|---|---|---|
| app builds | `pnpm tauri build --debug --no-bundle` | 15 min | `src/*`, `src-tauri/*`, `models/*`, `static/*`, `.cargo/*`, `svelte.config.js`, `vite.config.js`, `tsconfig.json` |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | 10 min | `src-tauri/*`, `models/*`, `.cargo/*`, `tests/extension/*` |
| clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets` (no warnings beyond those on `main`) | 10 min | `src-tauri/*`, `models/*`, `.cargo/*`, `tests/extension/*` |
| frontend types | `pnpm check` | 5 min | `src/*`, `tests/*.ts`, `tsconfig.json`, `svelte.config.js`, `vite.config.js` |
| unit tests | `pnpm test:unit` | 5 min | `scripts/*`, `tests/*.mjs`, `.githooks/*`, `.claude/*`, `src/*`, `src-tauri/*` |
| extension tests | `pnpm test:extension` | 5 min | `extension/*`, `tests/extension/*` |
| UI tests | `pnpm test:ui` | 10 min | `src/*`, `static/*`, `tests/*.ts`, `playwright.config.ts`, `vite.config.js`, `svelte.config.js` |

`scripts/gate.sh` (`pnpm gate`) reads this table: it runs the first backtick span of *Command* and reads "N min" from *Deadline*, so the command must come first in its cell.

The gate runs only the checks that the changed files can affect:

- **Changed files:** the files changed since the base, committed, uncommitted and untracked. The base is `$GATE_BASE`, else where the branch left `origin/main`, else where it left `main`. Files under `docs/` and top-level `.md` files don't count.
- **A check runs** when a changed file matches one of its *Runs when the diff touches* patterns: bash `case` globs, where `*` also matches `/`. A row with no pattern runs on every change.
- **Every check runs** on `pnpm gate --all`, when no base is found, when no file changed (the gate on `main` at step 7.3), when the change touches `scripts/gate.sh`, `.githooks/pre-push` or this file, and when a changed file matches no row.
- **The record:** a pass records the tree, the base and the scope, `all` or `partial`. The push hook accepts a partial pass only when its base is the `main` the push lands on.

A job that changes no code (docs, data, issues only) skips the gate and records "gate skipped: no code changed" in `build.md`.

## Merge

```yaml
auto_merge: [low]       # tiers the foreman merges itself; others wait for /factory approve
merge: squash
max_rounds: 2           # build rounds (a build and a fix)
max_enrich_cycles: 5    # spec review cycles before the owner decides whether to stop it
```

## Prices

The prices a job's cost uses (#545). `pnpm factory:prices <id>` fetches the Anthropic prices from models.dev (`https://models.dev/api.json`) at most once a day into `factory/state/prices.md`, and intake pins that table as the job's `prices` in `state.md`, so a later price change doesn't change a job's cost. The 1-hour cache write is 2 times the input price. A failed fetch keeps the last table, or pins `none`, and intake goes on.

## Local overrides

One person can change these settings on their own machine without changing them for the team.

- **The file:** `.claude/factory/config.local.md`, in the main checkout. It is optional, written by hand, and gitignored, so it is never committed. Nothing creates it, and without it the factory works from this file alone. Every reader (the foreman, `factory-builder`) reads the main checkout's copy, also for a job in a worktree; a `config.local.md` inside a worktree is not read. For what worktree setup copies, see `AGENTS.md`, *Worktrees*.
- **Its format:** the sections and format of this file, holding only what changes. For example, a `## Models` table with the row `| builder | sonnet (effort high) | sonnet |`, a `## Gate` table with a `Rust tests` row, and `auto_merge: []` in a `yaml` fence.
- **How it merges:**
  - A `key: value` line replaces the whole value of the same key here (`tracker`, `auto_merge`, `merge`, `max_rounds`, `max_enrich_cycles`). So `auto_merge: []` means the foreman merges no tier itself.
  - A row of its *Models* or *Gate* table replaces the whole row here with the same first cell (the stage, or the check's name). A replaced check keeps its place in this file's order.
  - A key or row it doesn't list stays as this file has it.
  - Only keys and rows are read. Its sentences change nothing, and this file's sentences (the gate's order and deadlines, the skipped gate for a job that changes no code) still apply.
  - A missing or empty file changes nothing.
  - A *Gate* row whose first cell matches no row here is a new check: it is added after this file's rows, in the local config's order, and runs last. A *Models* row whose first cell matches no row here is not read. A local *Gate* row with no *Runs when the diff touches* cell runs on every change.
  - No row can be dropped. A check can only be replaced, command and deadline, by a row of the same name.
- **When it is read:** each reader reads the file when it runs: the foreman at the start of each command and before each gate run, the builder each time it starts. An edit applies from the next read; a model already in a job's `state.md` stays (*Models*).
- **Saying that a local row changed the gate:** when a check of a gate run came from a local *Gate* row (replaced or added), the run's record names those checks, never their commands, in one line: `gate rows from config.local.md: <check>, <check>`. The builder writes it in that round's gate results in `build.md`; the PR body carries the line of the foreman's own gate run before the PR (not `build.md`'s), a later run before merging with a different set adds its line to the PR as a comment, and the `needs-triage` issue filed when the check of `main` fails carries it beside the failing output. With no such check, the line is left out.
- **Saying that a local key changed merging:** when `auto_merge`, `merge` or `max_rounds` came from the local config, the PR body says so in one line, `config.local.md overrides: <key>, <key>`, naming the keys, never their values. With no such key, the line is left out.
