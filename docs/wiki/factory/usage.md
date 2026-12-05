# Factory usage records

The factory records each job's time, tokens, cost and agents through Claude Code's OpenTelemetry export. This page says what is recorded, where it is kept and what the dashboard returns. Which tool was chosen, and why, is in [393-factory-analytics-tooling.md](393-factory-analytics-tooling.md).

## How it works today

- The dashboard server receives Claude Code's OpenTelemetry log records on `otlp_port`, 4318 by default, on `127.0.0.1` only. ([config.md, *Dashboard*](../../../.claude/factory/config.md), [#405 Q1](../../factory/405-record-each-jobs-usage-through/questions.md))
- The owner turns it on once per machine with an `[env]` section in `mise.local.toml` in the main checkout. ([factory skill, *Usage*](../../../.claude/skills/factory/SKILL.md), [#424 Q6](../../factory/424-make-scratch-a-per-worktree/questions.md))
- Worktree setup copies that `[env]` section, so a session started in a worktree is recorded too. ([AGENTS.md, *Worktrees*](../../../AGENTS.md), [#424 Q6](../../factory/424-make-scratch-a-per-worktree/questions.md))
- The records are kept raw, one file per session, in `factory/state/otel/` in the main checkout. They are never committed. ([format.md, *Usage records*](../../../.claude/skills/factory/format.md), [#405 Q2](../../factory/405-record-each-jobs-usage-through/questions.md))
- Storing these records is one of the two things the otherwise read-only dashboard writes. ([ADR 0004](../../adr/0004-software-factory.md), [dashboard](dashboard.md))
- A record is received only while the dashboard runs. ([factory skill, *Usage*](../../../.claude/skills/factory/SKILL.md))
- `GET /api/jobs/<id>/analytics` returns the job's time, tokens, cost and agents, one entry per stage visit, and one row for the foreman. ([#405 spec](../../factory/405-record-each-jobs-usage-through/spec.md), [#405 Q4](../../factory/405-record-each-jobs-usage-through/questions.md))
- Each stage visit also carries the foreman's own share: its requests made inside that visit's time span. The visit's `tokens` and `cost_usd` stay the subagents' only. ([#411](https://github.com/dhruvsaxena1998/myna/issues/411))
- The analytics also return `by_minute`: every request's tokens and cost summed per minute, so each bar of the Timeline chart can show what was spent during it. ([#411](https://github.com/dhruvsaxena1998/myna/issues/411))
- The job sheet's Timeline tab shows the headline numbers above the chart and the step rows under it, only for a job with usage records: headline numbers, one row per stage visit with its agents, and a Foreman row split by stage visit. ([#411](https://github.com/dhruvsaxena1998/myna/issues/411), [dashboard](dashboard.md))
- A job is measured from its `state.md` `sessions` and `steps`. A job without them reports `measured: false`. ([factory skill, *Usage*](../../../.claude/skills/factory/SKILL.md))
- A value with no record behind it is `null`, never `0`. ([#405 Q10](../../factory/405-record-each-jobs-usage-through/questions.md))

### Requirements

- The analytics API returns only numbers, ids, agent names and model names, never a stored record or a tool input. ([format.md, *Usage records*](../../../.claude/skills/factory/format.md), [#405 spec](../../factory/405-record-each-jobs-usage-through/spec.md))
- The records stay on the machine. ([factory skill, *Usage*](../../../.claude/skills/factory/SKILL.md), [#405 Q2](../../factory/405-record-each-jobs-usage-through/questions.md))
- When the OTLP port is taken, the dashboard still serves the board and says that usage is not recorded. ([#405 Q11](../../factory/405-record-each-jobs-usage-through/questions.md))

### Decisions

- **Usage comes from Claude Code's OpenTelemetry export.** Why: [393-factory-analytics-tooling.md](393-factory-analytics-tooling.md) compares the tools. ([#405 spec](../../factory/405-record-each-jobs-usage-through/spec.md))
- **The receiver keeps the raw records.** Why: the way records are counted can change later and read old data again. ([#405 Q2](../../factory/405-record-each-jobs-usage-through/questions.md))
- **The settings go in `mise.local.toml`.** Why: Claude Code reads them from its environment, and mise puts them there. Why not an `env` block in `.claude/settings.local.json`: two test runs showed Claude Code doesn't read it for these settings. ([factory skill, *Usage*](../../../.claude/skills/factory/SKILL.md), [#424 questions](../../factory/424-make-scratch-a-per-worktree/questions.md))
- **One row per stage visit, and one row for the foreman.** Why: build and review repeat, and each round costs separately. ([#405 Q4](../../factory/405-record-each-jobs-usage-through/questions.md))
- **A record counts for a job only inside the job's sessions and time span.** Why: one foreman session can run several jobs in a row. ([#405 Q5](../../factory/405-record-each-jobs-usage-through/questions.md))
- **A busy OTLP port doesn't stop the dashboard.** Why: the board is worth more than the numbers. ([#405 Q11](../../factory/405-record-each-jobs-usage-through/questions.md))
