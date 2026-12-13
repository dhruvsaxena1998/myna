# Token usage from Claude Code hooks

Read on 2026-12-13. Sources are the official Claude Code docs (the `.md` versions of the pages on code.claude.com) and local transcripts.

## Answer

1. The `SubagentStart` and `SubagentStop` inputs carry no usage, token or cost field. `SubagentStop` carries `agent_transcript_path`, so a script must read that file.
2. The subagent transcript has per-API-call `message.usage` with all four token fields and `message.model`. A call is written several times (once per content block) with identical usage, so a script must count each `message.id` once.
3. The `Stop` input has no usage either. The main transcript has the same per-call `message.usage`. Subagent calls are not in the main transcript, so summing both does not double count. The transcript may lag at hook time.
4. The docs say a background subagent's report triggers `UserPromptSubmit`. They do not say that `SubagentStart` or `SubagentStop` fire for background subagents. This is not proven.
5. OpenTelemetry metrics split by subagent type with the `agent.name` attribute, but need an OTLP, Prometheus or console exporter to receive them. The statusline gives one session cost total and no per-type split.
6. Prices are in the table at the end, from the official pricing page.

## 1. Hook input fields

Common fields for every event: `session_id`, `prompt_id`, `transcript_path`, `cwd`, `scratchpad_dir`, `permission_mode`, `effort`, `hook_event_name`, and for subagent events `agent_id` and `agent_type` (hooks.md, "Common input fields", line 783 region).

- `SubagentStart` adds only `agent_id` and `agent_type` (https://code.claude.com/docs/en/hooks.md#subagentstart, "SubagentStart input").
- `SubagentStop` adds `stop_hook_active`, `agent_id`, `agent_type`, `agent_transcript_path`, `last_assistant_message`, `background_tasks` and `session_crons`. `transcript_path` is the main session's file, `agent_transcript_path` is the subagent's file in a nested `subagents/` folder (same page, "SubagentStop input").
- `agent_type` is the `name` from the agent's frontmatter, so `factory-builder` and so on. `general-purpose` is the built-in name (same page, SubagentStart intro).
- No usage, token or cost field appears in any of these.

Related: the `PostToolUse` input for the `Agent` tool has `tool_response.usage` and `totalTokens`. The docs say these cover the final request only, not the run, and name the OpenTelemetry counters for rollups. For background subagents `tool_response` has no usage fields (hooks.md, "Agent" tool section, line 2078 to 2093).

## 2. Subagent transcript (local check)

Checked with a script that printed key names and numeric fields only. File: `~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`, with `agent-<id>.meta.json` next to it.

- Each assistant line has `message.usage` with `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`, `output_tokens`, and `message.model` (for example `claude-sonnet-5-5`).
- `usage.cache_creation` is an object with `ephemeral_5m_input_tokens` and `ephemeral_1h_input_tokens`. This splits cache writes by TTL, which the prices need.
- Duplicates: one sample file had 15 usage lines for 6 distinct `message.id` values. Lines with the same id had identical usage. Count each id once.
- `.meta.json` keys: `agentType` (for example `general-purpose`), `isBuiltIn`, `launchedOnNamedModel`, `description`, `toolUseId`, `spawnDepth`, `requestShape` (`background`), `requestNonInteractive`, `model` (alias), `pickedEffortModel`. `agentType` maps a file to a stage without reading text.
- The transcript format is not documented as a stable contract. The file layout is local evidence only.

## 3. Main session

- `Stop` input adds `stop_hook_active`, `last_assistant_message`, `background_tasks` and `session_crons`. No usage (hooks.md, "Stop input"). `Stop` does not run after a user interrupt, and API errors fire `StopFailure`.
- The main transcript (`transcript_path`) has per-call `message.usage` in the same shape. Local check of one session: 58 distinct message ids, none with an `agentId`, none shared with the subagent file. So main and subagent files hold disjoint calls and can be summed.
- A script can keep a per-session offset or the set of seen message ids, and sum new ids at each `Stop`. The docs warn that the transcript "is written asynchronously and may lag the in-memory conversation" and "isn't guaranteed to include the final message at Stop time on all versions" (hooks.md, common fields and Stop input). The last call of a turn may be counted at the next `Stop`.
- `UserPromptSubmit` input has `prompt`, the typed text. The hook must read the common fields only and never log `prompt`. It also fires on scheduled tasks, cross-session messages and background subagent reports, so it is not only a human-typed prompt.

## 4. Background subagents

- The docs say `UserPromptSubmit` runs when "a background subagent reports back to the session that started it" (hooks.md, UserPromptSubmit).
- `SubagentStart` runs "when Claude spawns a subagent with the Agent tool" and `SubagentStop` "when a Claude Code subagent has finished responding". Neither page text mentions foreground or background. A custom subagent started from the main conversation is background by default (sub-agents.md, `background` field). The `.meta.json` above shows `requestShape: background` for a general-purpose agent.
- `SubagentStop` input carries `background_tasks` scoped to the parent, which implies it can fire while the parent has tasks in flight.
- Not verified: that `SubagentStop` fires after the parent's turn ended. Proving it needs a test hook that logs only event name and timestamp.
- Fallback that needs no `SubagentStop`: at each `Stop`, list `agent-*.jsonl` and `.meta.json` files of the session and sum any not yet recorded.

## 5. Alternatives without file parsing

OpenTelemetry (https://code.claude.com/docs/en/monitoring-usage.md):
- Counters `claude_code.token.usage` (attribute `type`: `input`, `output`, `cacheRead`, `cacheCreation`) and `claude_code.cost.usage` (USD, "incremented after each API request").
- Shared attributes: `model`, `query_source` (`main`, `subagent`, `auxiliary`, plus two plugin values), `speed`, `effort`, `agent.name`.
- `agent.name` is the subagent type. Built-in names and official-marketplace plugin names appear verbatim. Other user-defined names become `custom` unless `OTEL_LOG_TOOL_DETAILS=1`. So per-stage numbers for `factory-*` agents need that variable.
- `agent_id` is never a metric attribute (unbounded cardinality), so metrics cannot separate two runs of the same type. They give no per-job split either, unless the job id is added through `OTEL_RESOURCE_ATTRIBUTES`. That is not verified here.
- Needs `CLAUDE_CODE_ENABLE_TELEMETRY=1` and `OTEL_METRICS_EXPORTER` set to `otlp`, `prometheus`, `console` or `none`. For `otlp`, an endpoint such as `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317`. The metrics are periodic aggregates, so a local collector must run.
- The `claude_code.subagent_completed` event has `agent_type` and `total_tokens`, but the docs say that covers only the final request.

Statusline JSON (https://code.claude.com/docs/en/statusline.md, field table line 200):
- `cost.total_cost_usd` is the estimated session cost at list price, reset by `/clear`. `context_window.*` is the most recent response only. There is no per-subagent field. The page does not say whether subagent calls are in the total. It only runs while the UI draws it.

## 6. Prices per million tokens (USD)

Source: https://platform.claude.com/docs/en/about-claude/pricing, "Model pricing", read 2026-12-13. Standard prices, no batch, no fast mode, global routing.

| Model | Input | 5m cache write | 1h cache write | Cache read | Output |
| :- | :- | :- | :- | :- | :- |
| Claude Opus 5.5 | 4 | 5 | 8 | 0.20 | 20 |
| Claude Sonnet 5.5 | 2 | 2.50 | 4 | 0.10 | 10 |
| Claude Haiku 5.5, prompt up to 100,000 tokens | 0.10 | 0.125 | 0.20 | 0.01 | 0.50 |
| Claude Haiku 5.5, prompt over 100,000 tokens | 0.50 | 0.625 | 1 | 0.05 | 2.50 |
| Claude Fable 5.2 | 8 | 10 | 16 | 0.20 | 40 |

Notes from the same page:
- Haiku 5.5 price depends on the request's prompt length, counting cache reads and writes. The tier is chosen per request, so cost must be computed per call.
- `inference_geo: "us"` multiplies every price by 1.1. Fast mode for Opus 5.5 and Fable 5.2 doubles input and output (Opus 5.5: 8 and 40; Fable 5.2: 16 and 80).
- Claude Code's own cost figures are estimates and may differ from the bill (statusline.md line 200; monitoring-usage.md line 1657).
