# Agent Client Protocol for subscriptions

> Superseded in part by `37-t3code-providers-and-acp.md` (2026-11-06): see its "Corrections to earlier research" before building from this note.

Ticket: [`docs/wiki/local-ai/issues/14-acp-research.md`](../issues/14-acp-research.md). Researched 2026-10-31.

Sources are the ACP docs and schema repo, each adapter's source at its default branch, vendor docs, and vendor terms pages. Where a claim comes from reading source and not from a doc, the text says so. Nothing here was run against a live agent, so every behavior below is read, not observed.

## Summary

ACP works for all five agents. Claude Code, Codex and Pi need an adapter. Gemini CLI and OpenCode speak ACP natively. The protocol cannot make a client deny every tool call, because permission requests are advisory and agents run their own tools. Safety has to come from per-agent launch settings, and those differ a lot. On subscription terms, Anthropic's text rules out the Agent SDK path, Google's text calls third-party use of Gemini CLI OAuth a violation, and OpenAI has a documented route for local open-source apps. Pi and OpenCode inherit the terms of whichever provider the user signs in to.

## Summary table

| | Claude Code | Codex | Gemini CLI | OpenCode | Pi |
|---|---|---|---|---|---|
| ACP route | Adapter `@agentclientprotocol/claude-agent-acp` 0.99.1 | Adapter `@agentclientprotocol/codex-acp` 2.5.0 | Native, `gemini --acp` | Native, `opencode acp` | Adapter `pi-acp` 0.0.34 (MIT) |
| Launch | `npx` package | `npx` package | `npx @google/gemini-cli@0.66.0 --acp` | Binary, arg `acp` | `npx pi-acp`, which spawns `pi --mode rpc --no-themes` |
| Uses the user's installed CLI | Bundles the SDK's own binary. `CLAUDE_CODE_EXECUTABLE` points it elsewhere | Bundles `@openai/codex`. `CODEX_PATH` points it elsewhere | Is the CLI | Is the CLI | Needs `pi` on PATH. `PI_ACP_PI_COMMAND` overrides it |
| Model choice | Session config option, plus `CLAUDE_MODEL_CONFIG` env | Model and reasoning effort config options | `unstable_setSessionModel` | Config options from its catalog | Not found in the adapter README. Pi itself takes `--model` |
| Image input | Yes | Yes | Yes | Yes | Yes |
| Usage in ACP | `usage_update` with `used` and `size` | Token count events. Cost not checked | Token usage on the prompt response and `usage_update` | Token usage per turn, `usage_update` with USD `cost` | Context `usage_update` only |
| Stops tool use at the protocol level | No | No | No | No | No, and it never asks |
| Best hardening found | `tools: []`, `disallowedTools: ["*"]`, `dontAsk`, `settingSources: []` | `read-only` mode, no network | Plan mode, still auto-allows reads and web search | `permission` deny rules in inline config | `--no-tools` through a wrapper command |
| Subscription terms | Rules against the SDK path | Documented route for local open-source apps | Rules against third-party use | Depends on provider | Depends on provider |

Sources for the table are in the per-agent sections below.

## The protocol

**Transport and framing.** ACP v1 uses stdio only. The client launches the agent as a subprocess, and messages are newline-delimited JSON-RPC on stdin and stdout. https://agentclientprotocol.com/protocol/v1/transports.md

**Version.** All five agents negotiated `protocolVersion: 1` in the registry's probe. https://github.com/agentclientprotocol/registry/blob/main/.protocol-matrix/latest.json Protocol v2 exists as a draft, and the Claude adapter says "The draft can still change". https://github.com/agentclientprotocol/claude-agent-acp/blob/main/README.md Use v1.

**Rust crate.** The official crate is `agent-client-protocol`, Apache-2.0, version 3.6.0 published 2026-10-28, minimum Rust 1.88. https://crates.io/crates/agent-client-protocol A docs.rs search result showed 0.11.1, which is stale. `agent-client-protocol-tokio` is at 0.11.1. https://crates.io/crates/agent-client-protocol-tokio The SDK README says `Client.v1()` starts a stable-v1 connection. https://github.com/agentclientprotocol/rust-sdk/blob/main/README.md

**Flow for a text task.** The client sends `initialize`, authenticates if the agent requires it, calls `session/new` with `cwd` and `mcpServers`, then `session/prompt`. The agent streams `session/update` notifications, and the turn ends with a stop reason (`end_turn`, `max_tokens`, `max_turn_requests`, `refusal`, `cancelled`). https://agentclientprotocol.com/protocol/v1/overview.md and https://agentclientprotocol.com/protocol/v1/prompt-turn.md

**Image input.** The agent advertises `promptCapabilities.image`. Agents must support only `text` and `resource_link` blocks as a baseline. https://agentclientprotocol.com/protocol/v1/initialization.md

**Model choice.** Agents can offer session config options, and the `model` category is "Model selector". https://agentclientprotocol.com/protocol/v1/session-config-options.md Not every agent uses that route. The registry probe found `session/set_model` missing on Claude, OpenCode and Pi, and not tested for Codex and Gemini. https://github.com/agentclientprotocol/registry/blob/main/.protocol-matrix/latest.json

**Usage and cost.** The agent "MAY" send `usage_update` with required `used` and `size` token counts and an optional `cost` with `amount` and `currency`. https://agentclientprotocol.com/protocol/v1/prompt-turn.md A standard per-turn token shape is still a draft RFD. https://agentclientprotocol.com/rfds/end-turn-token-usage.md

**Context window.** `usage_update.size` is the only protocol field for it. Claude's adapter keeps a per-model window size and sends it as `size`. https://github.com/agentclientprotocol/claude-agent-acp/blob/main/src/acp-agent.ts I found no fixed window per agent, because it depends on the model.

**Startup and first-token latency.** No vendor publishes a number. One data point exists. The ACP registry's CI probe logged the Claude adapter's `session/new` phases, with `sdk-initialize` at 506 ms and 530 ms total, on a CI runner with the package already installed. https://github.com/agentclientprotocol/registry/blob/main/.protocol-matrix/latest.json That excludes `npx` download time and the first model token. Treat latency as unmeasured.

## Safety

The question is whether a hostile transcript can make an agent act. The protocol alone does not guarantee it.

### What the protocol gives the client

- **No filesystem or terminal for the client to expose.** "Clients and Agents MUST treat all capabilities omitted in the `initialize` request as UNSUPPORTED." Send `clientCapabilities` with no `fs` and no `terminal`. https://agentclientprotocol.com/protocol/v1/initialization.md Gemini's source checks `clientCapabilities?.fs` before it proxies file access. https://github.com/google-gemini/gemini-cli/blob/main/packages/cli/src/acp/acpSessionManager.ts
- **Refusing a permission request.** The client answers `session/request_permission` with outcome `selected` and an option whose kind is `reject_once`, or with `cancelled`. https://agentclientprotocol.com/protocol/v1/tool-calls.md Clients "MAY automatically allow or reject permission requests according to the user settings", and agents "SHOULD NOT treat an outcome they don't recognize as approval." (same page)
- **Working directory.** `cwd` "MUST be an absolute path" and "MUST be used for the session regardless of where the Agent subprocess was spawned". https://agentclientprotocol.com/protocol/v1/session-setup.md Create an empty temporary directory per session.
- **No MCP servers.** `mcpServers` is optional ("MAY include"), and `"mcpServers": []` appears in the spec examples. (same page)

### What the protocol does not give the client

- "Permission requests are advisory: the Agent performs its own operations and is responsible for honoring the user's decision." https://agentclientprotocol.com/protocol/v1/security.md
- The residual-risk section says "an Agent can act without asking." (same page)
- The root set "confines shell commands only when a sandbox enforces it." https://agentclientprotocol.com/protocol/v1/session-setup.md
- The page lists "detecting prompt injection" and "operating-system sandboxing" as out of scope. https://agentclientprotocol.com/protocol/v1/security.md
- An empty `mcpServers` list does not stop an agent from loading MCP servers from its own configuration, as the per-agent sections show.

### Per-agent safety findings

**Claude Code (adapter).** The adapter runs the SDK with `settingSources: ["user", "project", "local"]` by default, then spreads the caller's `_meta.claudeCode.options` over its defaults. `tools` passes through, and `disallowedTools` and `mcpServers` merge with the adapter's own. The adapter always sets `canUseTool` and `permissionMode`. https://github.com/agentclientprotocol/claude-agent-acp/blob/main/src/acp-agent.ts (read from source, lines near 12083 to 12120) The SDK documents the useful values. `disallowed_tools=["*"]` removes "Every tool definition from the request". https://code.claude.com/docs/en/agent-sdk/permissions.md `settingSources: []` skips user, project and local settings. `strictMcpConfig` uses only the servers passed in and ignores user settings and claude.ai connectors. `persistSession: false` disables saving to disk. https://code.claude.com/docs/en/agent-sdk/typescript.md `dontAsk` mode "Auto-denies every call that would otherwise prompt", but "File reads in your working directories ... still run". https://code.claude.com/docs/en/permissions.md So the strongest setup passes `tools: []`, `disallowedTools: ["*"]`, `settingSources: []`, `strictMcpConfig: true` and `persistSession: false` in `_meta.claudeCode.options` on `session/new`. I did not test that the adapter honors all of these.

**Codex (adapter).** The adapter's modes are `read-only`, `workspace-write`, `agent` and `agent-full-access`. Read-only is a read-only sandbox with no network and approval `on-request`. `INITIAL_AGENT_MODE` and `CODEX_CONFIG` (JSON merged into the session config) set it at launch. https://github.com/agentclientprotocol/codex-acp/blob/main/src/AgentMode.ts and https://github.com/agentclientprotocol/codex-acp/blob/main/README.md OpenAI's docs say that with `on-request`, "commands allowed by the sandbox can run without approval, read accessible files". https://developers.openai.com/codex/agent-approvals-security.md So Codex can still read files and run sandboxed commands on its own. I found no setting that disables its tools. Web search "defaults to using a web search cache". (same page)

**Gemini CLI (native).** Modes are Default, Auto Edit, YOLO and, when enabled, Plan ("Read-only mode"). https://github.com/google-gemini/gemini-cli/blob/main/packages/cli/src/acp/acpUtils.ts The default policy file allows `glob`, `grep_search`, `list_directory`, `read_file` and `google_web_search` with no prompt. https://github.com/google-gemini/gemini-cli/blob/main/packages/core/src/policy/policies/read-only.toml So a hostile transcript can make Gemini read local files and issue web searches without any permission request. On `session/new`, the CLI loads settings for the `cwd` and merges the client's MCP servers on top of `currentSettings.merged.mcpServers`, so user-level MCP servers stay. https://github.com/google-gemini/gemini-cli/blob/main/packages/cli/src/acp/acpSessionManager.ts (read from source) I found no ACP-level way to turn those off.

**OpenCode (native).** Permissions default to permissive. "Most permissions default to 'allow'", and "read is 'allow'". https://opencode.ai/docs/permissions/ A permission set to `ask` produces `session/request_permission` with options `allow_once`, `allow_always` and `reject_once`. https://github.com/anomalyco/opencode/blob/main/packages/cli/src/acp/permission.ts Config can come from `OPENCODE_CONFIG_CONTENT`, which sits above project and global config and below managed config. https://opencode.ai/docs/config/ So the launcher can pass `{"permission": {"*": "deny"}}`. The docs show `"*": "ask"` as a valid catch-all, and say `deny` blocks the action. I did not confirm that a `deny` rule also removes MCP tools from a user's global config. OpenCode's ACP code reads only elicitation, compaction and child-session capabilities, so it never uses client `fs` or `terminal`. https://github.com/anomalyco/opencode/blob/main/packages/cli/src/acp/capabilities.ts

**Pi (adapter).** The adapter says "No ACP filesystem delegation (`fs/*`) and no ACP terminal delegation (`terminal/*`). pi reads/writes and executes locally." and that MCP servers in ACP params are "not wired through to pi". https://github.com/svkozak/pi-acp/blob/main/README.md I found no `request_permission` call anywhere in its source, so Pi never asks. Pi's default tools are `read`, `bash`, `edit` and `write`. `--no-tools` "Starts with all built-in, extension, custom, and MCP tools disabled." https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/cli.md The adapter hard-codes its spawn arguments (`--mode rpc --no-themes`), but reads `PI_ACP_PI_COMMAND` for the executable. https://github.com/svkozak/pi-acp/blob/main/src/pi-rpc/process.ts (read from source) A wrapper script given as that command could add `--no-tools`. Pi also has its own RPC mode that Myna could speak directly, which skips the adapter. https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/rpc.md

## Subscription terms

The aim is to quote what the text says and mark where it is silent. These are not legal conclusions.

### Anthropic (Claude Code)

The Claude adapter wraps the Claude Agent SDK and offers a "Claude Subscription" login. https://github.com/agentclientprotocol/claude-agent-acp/blob/main/src/acp-agent.ts

Anthropic's Claude Code legal page says:

> "OAuth authentication is intended exclusively for purchasers of Claude Free, Pro, Max, Ultra, Team, and Enterprise subscription plans and is designed to support ordinary use of Claude Code and other native Anthropic applications."

> "Developers building products or services that interact with Claude's capabilities, including those using the Agent SDK, should use API key authentication through Claude Console or a supported cloud provider. Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users."

> "Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription, including where a platform hosts Claude Code as described under 'Can customers offer Claude Code in their products?' above."

https://code.claude.com/docs/en/legal-and-compliance.md

The Agent SDK overview adds: "Unless previously approved, Anthropic does not allow third party developers to offer claude.ai login or rate limits for their products, including agents built on the Claude Agent SDK." https://code.claude.com/docs/en/agent-sdk/overview.md

Reading these together, a Myna feature that launches the SDK-based adapter and bills the user's plan matches the sentences Anthropic says it does not permit. The page is silent on whether an app may spawn the user's own `claude` binary as a subprocess for a text task. It allows a user to sign in to the unmodified binary, but the "Can customers offer Claude Code in their products?" section says such products need the Commercial Terms. The Consumer Terms page was not read. Anthropic gives a contact for "permitted authentication methods for your use case". (legal page above)

### OpenAI (Codex)

Codex supports ChatGPT sign-in and API-key sign-in, and "your login details are cached and reused", shared by the CLI and extension. https://developers.openai.com/codex/auth.md I found no sentence in the Codex docs that allows or forbids a third-party app launching `codex` with that cached login.

OpenAI does document a separate route. "Sign in with ChatGPT" has an optional "ChatGPT plan usage" capability: "your open-source app can request permission to use the user's ChatGPT plan for eligible Responses API requests." For "a paid or remotely hosted app", the docs say to complete an interest form. https://developers.openai.com/siwc/token-sharing-open-source.md The page also documents launching `codex app-server` with a plan-usage OAuth token, which needs a registered client ID. https://developers.openai.com/siwc/token-sharing-open-source/codex-app-server.md It is labeled "Preview" in the docs, and I did not check whether Myna would qualify as open source or locally hosted. That route does not go through `codex-acp`. OpenAI's Terms of Use pages returned 403 or empty JavaScript shells, so they were not read.

### Google (Gemini CLI)

> "Directly accessing the services powering Gemini CLI (for example, the Gemini Code Assist service) using third-party software, tools, or services (for example, using OpenClaw with Gemini CLI OAuth) is a violation of applicable terms and policies. Such actions may be grounds for suspension or termination of your account."

https://github.com/google-gemini/gemini-cli/blob/main/docs/resources/tos-privacy.md

The text targets "directly accessing the services", with Gemini CLI as the credential source. It is silent on whether driving the real `gemini --acp` process counts. Google's stated supported methods are a Google login, a Gemini API key and a Vertex AI key. (same page)

### OpenCode

OpenCode is a router over providers, so the terms are the chosen provider's. Its own docs say "There are plugins that allow you to use your Claude Pro/Max models with OpenCode. Anthropic explicitly prohibits this", and list ChatGPT Plus, GitHub Copilot and GitLab Duo as subscriptions that work "with zero setup". https://opencode.ai/docs/providers/ That is OpenCode's statement. I did not find OpenAI's or GitHub's own wording confirming it.

### Pi

Pi ships under MIT and has no terms of its own that I found. It signs in to providers through `/login` with OAuth or an API key. https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/providers.md Whatever provider the user picks sets the terms, so the Anthropic and Google text above applies if they pick those.

## What this means for the decision

- ACP is technically sufficient. One protocol, stdio, a maintained Rust crate (3.6.0, v1 client), and registry-listed launch commands for all five agents. Myna needs `npx` and Node on the user's machine for four of the five, so first-run needs a prerequisite check.
- Do not describe ACP as a way to deny tool calls. Permission requests are advisory, and Gemini, Codex, OpenCode (by default) and Pi all run some tools without asking. Safety is a per-agent launch recipe, and Myna has to test each one.
- Ranking by what a hostile transcript can do under the best recipe found. Claude is tightest, with tools removed and settings skipped. OpenCode comes next if a deny-all config holds. Codex is bounded by a read-only sandbox, so it can still read files. Gemini is weakest, because reads and web search run unprompted and user MCP servers stay. Pi is open unless the launcher goes through a wrapper with `--no-tools`.
- Treat agent output as untrusted text, since the spec says so, and render it as plain text. The "sends text off this Mac" pill applies to every one of these, as each agent sends the prompt to its vendor.
- The subscription premise is not equal across vendors. Anthropic's text points against the adapter path. Google's text points against third-party use of its OAuth. OpenAI has a documented plan-usage route for local open-source apps, but it uses `codex app-server`, not ACP. If "no API cost via the user's plan" is a headline promise, only the Codex route has written support, and it carries the open-source condition. Get a written answer from Anthropic and Google before shipping their paths.
- If Claude stays in, point `CLAUDE_CODE_EXECUTABLE` at the user's installed `claude`, so the unmodified binary runs. That is a risk reduction, not a clearance.
- Plan for a different integration shape per agent. Claude needs `_meta` options, Codex needs env config, OpenCode needs an env config, Pi needs a wrapper, and Gemini has nothing to restrict reads. A thin ACP client plus a per-agent profile table is the likely design.
- Latency needs a spike. Keep one warm process per agent and measure `npx` cold start, `session/new` and first token against the installed CLIs on a Mac.
- The existing glossary defines an AI provider as always an Endpoint in Phase 1. An ACP agent is a new provider kind that does not fit the Endpoint definition, so the glossary and ADR 0001 would need a change if this goes ahead.

## Not verified

- No agent was run. All behavior is read from docs and source at the default branch on 2026-10-31, and may differ from the version a user has installed.
- Whether the Claude adapter honors `tools: []`, `settingSources: []` and `strictMcpConfig` end to end, and whether it reuses the credentials of an already signed-in `claude`.
- Whether an OpenCode `permission` deny-all also covers MCP tools from a user's global config.
- Whether Gemini has any setting to exclude user MCP servers or to stop the auto-allowed read tools over ACP.
- How `pi-acp` exposes model selection, and whether Codex and Claude report `cost` in `usage_update`.
- Context window sizes per model, and any first-token latency.
- OpenAI's Terms of Use and Anthropic's Consumer Terms text.
