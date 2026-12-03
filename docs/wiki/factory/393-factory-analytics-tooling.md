# 393: Which tool measures time, tokens, cost and agents per step?

Researched 2026-12-03 on Claude Code 2.1.335. Ticket #393, map #392.

## Recommendation

Build a small reader in the dashboard server (`factory/dashboard/server.mjs`). It reads the foreman's own session transcript and every file under that session's `subagents/` folder. Those files hold the token counts of the foreman, every subagent and every nested subagent, and they work offline with no setup. For attribution, the foreman records its session id and a start time for each step in `state.md`. Price the tokens from a pinned copy of LiteLLM's price file. Check the total against Claude Code's own `cost-state` record for the session. Keep OpenTelemetry as an optional later add-on for exact per-request cost. ccusage and Langfuse do not attribute usage to a step.

## Comparison

| Criterion                      | 1. OpenTelemetry export                                                                                       | 2. Session transcripts (JSONL)                                                                                   | 3. ccusage                                                                           | 4. Langfuse                                                                                                      | 5. Own reader (on 2)                                          |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| Foreman captured               | Yes (`query_source` main)                                                                                     | Yes (`<session>.jsonl`)                                                                                          | Yes                                                                                  | Yes, per turn (Stop hook reads the transcript)                                                                   | Yes                                                           |
| All subagents, nested too      | Yes: `agent_id`, `parent_agent_id` on every event (v2.1.310+)                                                 | Yes: `subagents/agent-<id>.jsonl` plus `.meta.json` with `agentType`, `parentAgentId`, `spawnDepth`, `toolUseId` | Summed into the parent session. No split per agent                                   | Not documented                                                                                                   | Yes, per agent and nested                                     |
| Side calls (title, classifier) | Yes, every API request                                                                                        | No. Measured gap: small Haiku calls, about $0.01 to $0.07 per session here                                       | No                                                                                   | No                                                                                                               | No, but `cost-state` gives the session total to compare       |
| Attribution to job and step    | Needs a job tag. `OTEL_RESOURCE_ATTRIBUTES` is fixed per process, so per step needs timestamps anyway         | By session id plus step time windows, and by subagent `agentType`                                                | Per session or day only                                                              | Per turn trace only                                                                                              | Yes (see below)                                               |
| Offline and local              | Only if we run a receiver. Data goes only to the endpoint we set. No receiver, no data                        | Yes. Files already exist                                                                                         | Yes with `--offline`. Without it, it fetches prices and sends one usage ping per day | Self-host needs Postgres, ClickHouse, Redis, blob storage, web and worker (Docker Compose). Cloud sends data out | Yes                                                           |
| Works on past jobs (e.g. #258) | No. Only from the moment it is enabled                                                                        | Yes, for 30 days (`cleanupPeriodDays` default)                                                                   | Yes                                                                                  | No                                                                                                               | Yes                                                           |
| Dashboard effort               | Medium: OTLP/HTTP JSON receiver in `server.mjs`, env vars in settings, data lost while the server is down     | Low: Node reads JSONL that the server can already reach                                                          | Low to run, but its output can't answer per step                                     | High: separate stack and UI                                                                                      | Low to medium: about 100 to 150 lines plus a price table      |
| Cost source                    | Claude Code's own estimate per request (`cost_usd`). Current with the installed build. Docs: "approximations" | No cost per message. `cost-state` record has `totalCostUSD` and `costUSD` per model, per session only            | LiteLLM price snapshot, updated by a scheduled PR in ccusage                         | Hook does not compute cost                                                                                       | Pinned LiteLLM file, or a table from Anthropic's pricing page |
| Format stability               | Documented and versioned                                                                                      | Internal, undocumented except the `subagents/` path                                                              | Follows the format for us                                                            | Follows the format                                                                                               | We follow the format. Needs a test on a fixture               |

## What the transcripts hold (checked on this machine)

Field names only. No content was copied.

- **Assistant lines:** `message.id`, `requestId`, `message.model`, `timestamp`, `sessionId`, `agentId`, `isSidechain`, `cwd`, `gitBranch`, `attributionAgent`, `attributionSkill`.
- **`message.usage`:** `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`, `cache_creation.ephemeral_5m_input_tokens`, `cache_creation.ephemeral_1h_input_tokens`, `output_tokens_details.thinking_tokens`, `server_tool_use.web_search_requests`, `server_tool_use.web_fetch_requests`, `service_tier`, `speed`, `iterations`.
- **Duplicates:** Claude Code writes one line per content block, and each copy carries the same usage. Count each `(message.id, requestId)` once. Here 3,741 lines were 1,859 unique requests.
- **`usage.iterations`:** a list of `message` and `advisor_message` items, each with its own token counts and, for advisor items, its own `model`. The top-level usage leaves out the advisor's tokens. Sum the iterations when present. In one session this added about 1.0 M input and 45 k output tokens (Fable, the advisor model). ccusage sums them too.
- **Subagents:** one flat folder per parent session, `~/.claude/projects/<project>/<sessionId>/subagents/`. Each agent has `agent-<agentId>.jsonl` and `agent-<agentId>.meta.json`. Meta keys: `agentType`, `description`, `toolUseId`, `spawnDepth`, `parentAgentId` (nested only), `model`, `finished`. Nested agents live in the same folder as the top session's other agents.
- **`cost-state` record** (in the main session file, written about once or twice per session): `totalCostUSD`, `totalDuration`, `totalAPIDuration`, `totalToolDuration`, `startTime`, and `modelUsage.<model>` with `inputTokens`, `outputTokens`, `cacheReadInputTokens`, `cacheCreationInputTokens`, `costUSD`. It includes subagents and side calls. It covers the whole session, not a step.
- **`api-request` lines:** `querySource` (`repl_main_thread`, `agent:custom:factory-builder`, `agent:builtin:general-purpose`, ...), `agentId`, `timestamp`. No usage.
- **cwd:** subagent lines carry the main checkout as `cwd`, even for the builder. The worktree path does not identify a job.

Check on one session with 3 subagents: transcripts (deduped, iterations summed) gave 1,002,097 input and 281,607 output tokens. `cost-state` gave 1,051,682 input and 285,379 output. The rest is Haiku side calls. ccusage priced the session at $38.41. Claude Code's `cost-state` said $39.31 (2% higher).

## Attribution to job and step

1. **Job to session.** `CLAUDE_CODE_SESSION_ID` is set in every Bash subprocess, and inside a subagent it is the parent (foreman) session id. Checked here. At intake and on each resume, the foreman appends it to `state.md`, for example `sessions: [<id>, ...]`. One job can span several sessions. A new field, so old jobs still load.
2. **Step windows.** The foreman writes one start time per step to `state.md`, for example `steps: [{step: spec, start: <ISO time with seconds>}, ...]`. `events.md` has only minute resolution, so it is a fallback for old jobs. A window ends where the next step starts.
3. **Foreman tokens.** Main-session assistant lines whose `timestamp` falls in a step window go to that step. This closes the gap from job #258.
4. **Subagent tokens.** Every line of `subagents/agent-*.jsonl` goes to the step whose window holds the agent's first timestamp. `agentType` (`factory-spec`, `factory-enrich`, `factory-builder`, `factory-router`, trial agents) confirms the step. Nested agents follow `parentAgentId` to their root.
5. **Agent count per step.** 1 (foreman) plus the number of `meta.json` files whose agent starts in the window, nested included. `spawnDepth` gives the depth.
6. **Wall time.** Step: window end minus start. Agent: last timestamp minus first timestamp in its file.
7. **Cost.** For each request: tokens per kind times the model's rate (input, output, cache read, 5 m and 1 h cache write). Add advisor iterations at the advisor's model rate. Show it as an estimate. Show the session's `cost-state` `totalCostUSD` next to it as Claude Code's own figure.
8. **Snapshot.** At job done, write the totals to `.scratch/factory/<id>/usage.json` (or the pack), so the numbers outlive the 30-day transcript sweep.

## Open risks

- **Undocumented format.** Only the `subagents/agent-{agentId}.jsonl` and `.meta.json` paths are documented. `usage.iterations`, `cost-state`, and duplicate lines can change in any Claude Code release. Mitigation: a fixture test in `server.test.mjs`, and the `cost-state` cross-check that flags drift.
- **Side calls not in transcripts.** Small Haiku calls (titles, classifiers) appear only in `cost-state` and OTel. A few cents per session here.
- **Retention.** Transcripts go after 30 days by default. Snapshot at job end.
- **One session, two jobs.** If the foreman runs two jobs at once in one session, windows overlap. Then attribution must use the subagent's prompt or the `toolUseId` of its Agent call, which needs reading content. Simplest rule: one job per foreman session at a time.
- **Prices.** LiteLLM is a community file, not Anthropic's. It listed `claude-fable-5-2`, `claude-opus-5-5`, `claude-sonnet-5-5`, `claude-haiku-5-5` on 2026-12-03. Pin a copy and refresh it with a script. Anthropic's pricing page is the primary source to check it against. For subscription plans the dollar figure is not billing.
- **OTel later.** If exact per-request cost is needed, the dashboard server can accept OTLP HTTP/JSON logs (`OTEL_LOGS_EXPORTER=otlp`, `OTEL_EXPORTER_OTLP_PROTOCOL=http/json`, logs endpoint on the dashboard). Note: custom agent names show as `custom` unless `OTEL_LOG_TOOL_DETAILS=1`, which also logs tool inputs. And the default OTLP gRPC port 4317 is the dashboard's port.
- **ccusage run.** I ran ccusage 20.1.2 via `npx -y` (cached in `~/.npm/_npx`, no global install). The `--version` and `--help` calls ran without `--offline`, so they may have sent ccusage's daily usage ping (version, OS, command name, random install id; no log data).

## Sources

- Claude Code monitoring (OpenTelemetry): https://code.claude.com/docs/en/monitoring-usage
- Claude Code hooks (input fields, `CLAUDE_PROJECT_DIR`): https://code.claude.com/docs/en/hooks
- `CLAUDE_CODE_SESSION_ID`: https://code.claude.com/docs/en/env-vars
- Subagent transcript paths (`subagents/agent-{agentId}.jsonl`, `.meta.json`): https://code.claude.com/docs/en/sub-agents
- `cleanupPeriodDays` (default 30): https://code.claude.com/docs/en/settings-reference
- `/usage` covers the main conversation only: https://code.claude.com/docs/en/costs
- ccusage guide: https://ccusage.com/guide/
- ccusage source and README (LiteLLM pricing, offline mode, telemetry ping): https://github.com/ccusage/ccusage
- LiteLLM price file: https://github.com/BerriAI/litellm/blob/main/model_prices_and_context_window.json
- Anthropic pricing: https://platform.claude.com/docs/en/about-claude/pricing
- Langfuse Claude Code integration: https://langfuse.com/integrations/developer-tools/claude-code
- Langfuse self-hosting: https://langfuse.com/self-hosting
- Langfuse discussion on Claude Code OTel being logs, not traces: https://github.com/orgs/langfuse/discussions/9242
- Local check: transcripts under `~/.claude/projects/-Users-...-myna/` on Claude Code 2.1.335 (field names only).
