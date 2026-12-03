# Factory config

Everything about this project that the factory needs and can't read from `AGENTS.md`. Read by `/factory` (`.claude/skills/factory/SKILL.md`) and the dashboard.

## Tracker

```yaml
tracker: github   # github | scratch; instructions in .claude/skills/factory/trackers/<tracker>.md
```

## Dashboard

```yaml
port: 4317
otlp_port: 4318   # the OTLP receiver for usage records (factory SKILL.md, Usage); 127.0.0.1 only
```

## Models

Defaults per stage. The router (`factory-router`) may pick another model from the stage's *Allowed* column, with a one-line reason. A `--model stage=model` flag from the user beats both. Effort is set only where the table names it.

| Stage | Default | Allowed |
|---|---|---|
| spec | opus | opus, fable |
| enrich | opus | opus, fable |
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

A job that changes no code (docs, data, issues only) skips the gate and records "gate skipped: no code changed" in `build.md`.

## Merge

```yaml
auto_merge: [low]       # tiers the foreman merges itself; others wait for /factory approve
merge: squash
max_rounds: 3           # build rounds, and enrich cycles
stall_minutes: 30
```
