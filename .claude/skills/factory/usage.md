# Usage

Part of the [factory skill](SKILL.md).

The dashboard server also receives Claude Code's OpenTelemetry records and serves each job's usage (time, tokens, cost, agents per step) at `/api/jobs/<id>/analytics`. To turn it on, add this section to `mise.local.toml` in the main checkout, once per machine, then restart any open Claude Code session in this repo:

```toml
[env]
CLAUDE_CODE_ENABLE_TELEMETRY = "1"
OTEL_LOGS_EXPORTER = "otlp"
OTEL_EXPORTER_OTLP_PROTOCOL = "http/json"
OTEL_EXPORTER_OTLP_ENDPOINT = "http://127.0.0.1:4318"
OTEL_LOG_TOOL_DETAILS = "1"
```

Claude Code reads these variables from its environment when it starts, and mise puts them there for a `claude` started in the checkout. An `env` block in `.claude/settings.local.json` doesn't: tested with two `claude -p` runs (`docs/factory/424-make-scratch-a-per-worktree/questions.md`). A session started in a worktree is measured too: see `AGENTS.md`, *Worktrees*, for what worktree setup copies.

- The endpoint says `127.0.0.1`, not `localhost`: the receiver (`otlp_port` in `config.md`) listens on IPv4 only.
- Overriding `otlp_port` in `config.local.md` needs the same port in `OTEL_EXPORTER_OTLP_ENDPOINT`: in `mise.local.toml` in the main checkout, and in each worktree made before the change (it holds its own copy of the `[env]` section). Then restart any open Claude Code session in this repo, and the dashboard (*Every step* starts it again).
- `mise.local.toml` is gitignored, so the section is never committed.
- The records are kept raw, as received, in `factory/state/otel/<session>.jsonl` in the main checkout. They stay on this machine and are never committed. `OTEL_LOG_TOOL_DETAILS=1` is needed for agent names, and it also stores tool inputs (commands, file paths), so treat the files as private.
- A record is received only while the dashboard runs (`pnpm factory:dash`; *Every step* starts it). Records sent while it is down are lost.
- `agent_id` and `parent_agent_id`, which place an agent in its step, need Claude Code 2.1.310 or later.
- A job is measured from its `state.md` `sessions` and `steps` (*Every step*). A job without them reports `measured: false`.
