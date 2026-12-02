# T3 Code's providers, and ACP as Myna's one transport

Researched 2026-11-06. Re-checks notes 14, 17, 25, 30, 34, 36, issues 15 and 27, and ADRs 0002 and 0003.

Sources:
- T3 Code `pingdotgg/t3code` (MIT, default branch `main`), shallow-cloned at [6f54322e](https://github.com/pingdotgg/t3code/commit/6f54322e4a57e38c01fabf4e5da0d51fe3a24270) (2026-11-05). Paths below are at that commit. I read the code and ran nothing.
- ACP spec repo at 734309d (2026-11-04), the registry at a44e8fc (2026-11-05), `claude-agent-acp` main (2026-11-05), opencode `dev` at 866fb26, Cursor's docs, and crates.io. All fetched 2026-11-06.

No agent was run, so every behavior here comes from reading code and docs.

## Summary

- **T3 Code does not use ACP for any of Myna's five agents.** Each one goes through that vendor's richest native surface:
  - Claude: the Agent SDK, plus `claude -p` for text jobs.
  - Codex: `codex app-server`, plus `codex exec` for text jobs.
  - OpenCode: `opencode serve` over HTTP.
  - Cursor: `@cursor/sdk`.
  - Pi: `pi --mode rpc`.

  ACP covers the long tail: Grok, Kiro, fx, Antigravity, and any agent in the ACP Registry, such as Copilot, Devin, Droid and Gemini. T3 tried moving Claude and Codex to ACP (PR #1733) and closed it. It tried OpenCode 2 over ACP (PR #12284) and closed that too. It moved Cursor *off* ACP onto the SDK (PR #1355 added ACP; the V2 work and #13781 moved it to the SDK).
- **T3's shared abstraction is a driver plus an adapter**, not a protocol. Each driver returns a snapshot (status, auth, models), an orchestration adapter (sessions and turns), and a text-generation service. One generic ACP adapter (about 15k LOC) makes each extra ACP agent cost 1.3k to 4k LOC. A native adapter costs 6k to 25k LOC.
- **ACP as Myna's single transport works on the wire for all five**, through native or adapter routes. It does not make "every tool off except Myna's MCP server" any easier:
  - The spec says permission requests are advisory.
  - No agent sends every tool call through `session/request_permission`.
  - Isolation still comes from each agent's own knobs: `_meta` for Claude, config and env for Codex and OpenCode, a wrapper for Pi, and undocumented for Cursor.
  - ACP adds an adapter process (Node, `npx`) for three of the five: Claude, Codex and Pi.
  - Over ACP, no agent offers an ephemeral, no-disk-history session.
- **Recommendation:** keep per-agent headless spawn as the default (ADR 0002/0003 stand, with the corrections below), and design Myna's Rust `AgentAdapter` trait so ACP is one implementation of it. Use ACP for Cursor, the agent with no working headless recipe, and for any future long-tail agent.

## Part 1: T3 Code providers

Registration: `apps/server/src/provider/builtInDrivers.ts` lists `BUILT_IN_DRIVERS`: Codex, Claude, Cursor, Grok, fx, OpenCode, Antigravity, Kiro, Pi, Muse, AcpRegistry. Adding a provider means writing a `ProviderDriver` and appending it to this array. Usage readers are listed separately in `BUILT_IN_USAGE_DRIVERS`.

| Provider | Transport | Exact launch (file) | Text-gen job | Approx LOC |
|---|---|---|---|---|
| Claude | Vendor SDK `@anthropic-ai/claude-agent-sdk` ^0.3.316 `query()`, with `pathToClaudeCodeExecutable` set to the user's `claude` (setting defaults to `"claude"`, `packages/contracts/src/settings.ts:755`) | `ClaudeAdapterV2.ts:1834-1881` | `claude -p --output-format json --json-schema … --model … --settings … --tools "" --disable-slash-commands [--no-session-persistence] [--strict-mcp-config unless managed-mcp.json] --permission-mode dontAsk`, prompt on stdin (`textGeneration/ClaudeTextGeneration.ts:215-243`) | ~14k (adapter 12,404) |
| Codex | Long-lived `codex app-server` JSON-RPC (own client `packages/effect-codex-app-server`) | `codexLaunchArgs.ts:12-15` | `codex exec [plugins/apps off] [--config mcp_servers={…enabled=false}] --ephemeral --skip-git-repo-check -s read-only --model … --output-schema … --output-last-message … [--image …] -` (`CodexTextGeneration.ts:299-321`) | ~10k (adapter 8,060) |
| OpenCode | Spawns `opencode serve --hostname= --port=` (with `OPENCODE_CONFIG_CONTENT`), HTTP via `@opencode/client` 2.0.28 (v2) or `@opencode-ai/sdk` (v1) | `packages/provider-opencode/src/server/OpenCodeRuntime.ts:513-541` | Session with permission rule `{action:"*",resource:"*",effect:"ask"}`, and every `permission.asked` is replied `reject` (`v2/textGeneration.ts:22-23, 79-87`) | 12,953 |
| Cursor | Vendor SDK `@cursor/sdk` 1.2.0, in-process local agent (`Agent.create/resume`) | `packages/provider-cursor/src/server/CursorAgentSdk.ts:408-409` | SDK `Agent.create` (`textGeneration.ts:133`) | 7,159 |
| Pi | `pi --mode rpc` (Pi's own JSONL RPC) | `packages/provider-pi/src/server/mcpInjection.ts:240-279` | `pi --mode rpc --no-session [user args] --offline --no-extensions --no-tools` (`textGeneration.ts:44-54`) | 6,227 |
| Grok Build | ACP: `grok [--permission-mode auto\|default] agent stdio`, or `grok agent --always-approve stdio` | `provider-grok/src/server/acpSupport.ts:52-68` | ACP | 3,817 |
| Kiro | ACP: `kiro-cli acp --agent-engine=v3 --auth-method=cli` | `provider-kiro/src/server/acpSupport.ts:23, 83-84` | none | 1,482 |
| fx | ACP: `fx acp` | `provider-fx/src/server/acpSupport.ts:228-230` | none | 1,338 |
| Antigravity (Google) | ACP, Google's agent installed by T3 with its own Google sign-in | `orchestration-v2/Adapters/AntigravityAdapterV2.ts` + `provider/acp/Antigravity*.ts` | ACP (`AntigravityTextGeneration.ts`) | ~11k |
| Muse Code (Meta) | Vendor SDK `@muse-code/sdk` 1.4.6 (`spawnMspConnection`, Muse's own protocol) | `provider-muse/src/server/sdk.ts` | SDK | 4,361 |
| ACP Registry (any) | ACP, from `https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json`, binary/npx/uvx pinned versions, or a local command | `provider-acp-registry/src/server/AcpRegistrySupport.ts:51, 429-457` | none. "Registry instances are not used for T3's app-owned text generation" (`docs/user/providers-acp.md`) | 5,456 + flavors |

Agents reached only through the Registry flavor, with special-case code: Claude (`claude-acp`, `claudeAcp.ts`), GitHub Copilot (`copilotAcp.ts`), Devin (`devinAcp.ts`), Factory Droid (`droidAcp.ts`), Mistral Vibe and glm-acp-agent (`provider-acp-registry/src/server/adapter.ts:195-255`). Gemini CLI has no built-in driver; it is reachable only as a Registry agent. Amp: not found anywhere in the code.

### Shared abstraction (`packages/provider-core/src/server/`)

- `driver.ts:105-116`. `ProviderDriver<Config>` holds `{ driverKind, metadata, configSchema, defaultConfig, create(input) → ProviderInstance, usage? }`.
- `driver.ts:35-78`. `ProviderInstance` holds:
  - `snapshot` (status, auth, models)
  - `snapshotForCwd?`, `refreshModels?`
  - `orchestrationAdapter`
  - `textGeneration`
  - `auth?`, `consumeResetCredit?`
  - `acpSessionManagement?`
- `ProviderAdapter.ts:700-713`. `ProviderAdapterV2` holds `getCapabilities`, `planSelectionTransition`, and `openSession → SessionRuntime`.
- `ProviderAdapter.ts:607-697`. `SessionRuntime` holds:
  - `events`
  - `ensureThread`, `resumeThread`
  - `injectHistory?`
  - `startTurn`, `compactThread?`, `steerTurn`
  - `interruptTurn`
  - `respondToRuntimeRequest` (approvals)
  - `readThreadSnapshot`, `rollbackThread`, `forkThread`
  - `getModelContextWindow?`
  - `mcpApps?`, plus optional subagent and background-task hooks
- `textGeneration.ts:110-134`. `ProviderTextGeneration` covers transcription post-processing, commit message, PR content, branch name, thread title and review guide. For Myna this is the relevant interface: one-shot structured text, not a chat session.
- Shared code: model catalog and custom models (`ModelCatalog.ts`, `snapshotProbe.ts`), handoff budget, MCP session (`mcpSession.ts`, an HTTP MCP server with a bearer token per thread), usage limits, process groups, and the text-generation prompts and policy. Each provider keeps its own transport, event mapping, auth probe and permission mapping.
- The generic ACP layer is `packages/effect-acp` (client and generated schema, v1 plus the v2 preview, `client.ts:684` sends `protocolVersion: 2`) and `packages/provider-acp` (15,173 LOC: session runtime, adapter, client policy, MCP-over-ACP bridge). An ACP flavor supplies spawn args, auth method, permission mapping and quirks. Kiro's whole provider is 1,482 LOC.

### Tools, permissions, MCP, models, usage, images, resume, auth

- **Permissions.**
  - Claude maps T3 modes to SDK `permissionMode` plus a `canUseTool` callback (`ClaudeAdapterV2.ts:2800-2900`).
  - Codex maps them to `approvalPolicy` and `sandboxPolicy` per turn (`CodexAdapterV2.ts:718-780`).
  - OpenCode uses the server's `permission.asked` and `reply`.
  - Pi has no permission prompts of its own. T3 injects a Pi extension that hooks `tool_call` and calls `ctx.ui.confirm`, which surfaces over RPC (`mcpExtensionSource.ts:331-348`). Read-only tools are always allowed there.
  - Cursor: "The public SDK does not currently expose … interactive approval callbacks". Only the sandbox can be switched on or off (`docs/user/cursor.md`).
  - ACP: T3's client policy **auto-allows** tool kinds `read`, `search` and `think` ("Reads never ask", `provider-acp/src/server/clientPolicy.ts:82-98`). Other kinds become ask, allow or deny by mode. The docs say "File reads and searches never wait for approval" and "Registry agents read files, edit, and run commands themselves, under their own sandbox and approval rules" (`docs/user/providers-acp.md`).
- **MCP.** T3 hands its own MCP server to every agent, through different routes:
  - Claude: SDK `mcpServers`, HTTP.
  - Codex: config.
  - Pi: an extension bridge, because "mcp.json overrides native registrations" (`mcpExtensionSource.ts:362-364`).
  - Cursor: the SDK, "alongside ambient Cursor MCP/plugins from disk".
  - ACP: a stdio relay `acp-mcp-bridge`, MCP-over-ACP (`type:"acp"`), or HTTP opt-in. The adapter notes: "codex-acp 1.2.0 and pi-acp drop injected HTTP servers" (`provider-acp/src/server/adapter.ts:844`). "Copilot CLI 1.0.105 rejects stdio MCP servers from the client" (`provider-acp-registry/src/server/adapter.ts:250`).
  - In chat threads T3 never isolates the user's own MCP servers. It does so only in text jobs.
- **Models.**
  - Claude: bundled manifest plus SDK `initializationResult().models` (`ClaudeProvider.ts:388-448, 634`).
  - Codex: `model/list`.
  - OpenCode: `/api/model`.
  - Pi: `get_available_models`.
  - Cursor: SDK catalog (`CursorSdkCatalog.ts`).
  - ACP: session config options.
- **Usage.**
  - Claude: SDK result usage (`ClaudeTurnTokenUsage.ts`) and rate limits through `q.usage_EXPERIMENTAL_…` (`ClaudeProvider.ts:418-422`).
  - Codex: token events (`CodexTurnTokenUsage.ts`).
  - ACP: `usage_update` drives the context meter. "glm-acp-agent is the one agent whose per-turn usage a live probe has verified" (`provider-acp-registry/src/server/adapter.ts:226`).
- **Images.** Attachments go to every native adapter. Text jobs pass `--image` to Codex.
- **Resume.** Each adapter resumes the native session (see note 34).
- **Auth detection.**
  - Claude: SDK init `account.subscriptionType` (`ClaudeProvider.ts:432-446`).
  - Codex: `account/read`.
  - Pi: `pi auth check --provider X --json --no-refresh` (`provider-pi/src/server/status.ts:271`).
  - Cursor: T3 runs its own browser login that mints an API key named "T3 Code - <name>", stored in the keyring (`provider-cursor/src/server/auth.ts:194-198`). The docs say "Your Cursor editor and CLI login are separate."
  - Registry agents: the ACP `authenticate` method, or a terminal login.

### ACP in T3: history

- PR #1355, merged 2026-03-24: "Add ACP support with Cursor provider".
- PR #1733, closed 2026-04-04, not merged: "Migrate Codex and Claude runtimes to ACP adapters".
- PR #12284, closed 2026-09-19: "drive local OpenCode 2 over ACP". T3 kept HTTP.
- PR #13781 (closed 2026-10-02) said "Cursor on main still runs through the cursor-agent CLI over ACP. The V2 branch (#2829) moved Cursor to the official Cursor Agent SDK". In the current V2 code Cursor is on the SDK. `docs/user/cursor.md` says "It does not use Cursor's ACP transport for V2 execution."
- PR #2729, closed: replace the Claude SDK with a direct `stream-json` CLI driver. Not merged.
- About 25 merged ACP PRs from October and November 2026 polish the generic ACP layer.
- T3 "prefers the current ACP v2 preview protocol", and the Claude Registry agent runs with `CLAUDE_AGENT_ACP_EXPERIMENTAL_V2=1` (`providers-acp.md`; `provider-acp-registry/src/server/adapter.ts:201-209`).

## Part 2: ACP for Myna's five

Spec facts, from repo `agentclientprotocol/agent-client-protocol`:
- **Security.** `docs/protocol/v1/security.mdx:12`: "Permission requests are advisory: the Agent performs its own operations and is responsible for honoring the user's decision." Line 73: "an Agent can act without asking." Line 15: OS sandboxing is out of scope.
- **`session/new` MCP servers.**
  - stdio is MUST. http is SHOULD, and sse is deprecated.
  - The spec is silent on whether the agent also loads its own MCP config.
- **Models.**
  - `session/set_model` was removed on 2026-06-01 (`docs/rfds/updates.mdx`).
  - Models are now a config option with `category:"model"`. There is no separate list method.
- **Usage.**
  - `usage_update {used, size, cost?{amount,currency}}` is stable.
  - Per-turn `PromptResponse.usage` (input, output and thought tokens) is in the UNSTABLE schema only.
- **Images.** An image block needs `promptCapabilities.image`.
- **Sessions.** Load, resume, list, close and delete are stable. There is no ephemeral or no-persist option in the spec.
- **Versions.** v1 is stable (schema 1.15.1, 2026-11-02). v2 has been a draft since 2026-07-20.

| | Claude Code | Codex | OpenCode | Cursor | Pi |
|---|---|---|---|---|---|
| Route | Adapter `@agentclientprotocol/claude-agent-acp` 0.101.0 (2026-11-05), authors Anthropic/Zed/JetBrains, wraps the Agent SDK | Adapter `@agentclientprotocol/codex-acp` 2.5.0 (2026-10-29), TS, bundles `@openai/codex` ^0.166 and runs app-server. `zed-industries/codex-acp` is archived | Native `opencode acp` (anomalyco/opencode 2.2.5) | Native `agent acp` (registry `cursor-agent acp` 2026.11.05) | Adapter `pi-acp` 0.0.34 (2026-09-24, individual maintainer), spawns `pi --mode rpc --no-themes`. No native ACP in Pi |
| Runs user's binary | No by default: `CLAUDE_CODE_EXECUTABLE`, then the bundled CLI, then the SDK's platform package (`src/claude-cli.ts:20-31`). `_meta` cannot override it, because the adapter sets `pathToClaudeCodeExecutable` after spreading user options (`acp-agent.ts` ~12262) | No by default. `CODEX_PATH` overrides | Yes | Yes | Yes (needs `pi` on PATH, `PI_ACP_PI_COMMAND`) |
| Auth reuse | The CLI's own login (terminal method `auth login --claudeai/--console`). Same Anthropic terms issue as note 14 | ChatGPT login / API key | `opencode auth login` | `cursor_login`. Pre-auth with `agent login`, `CURSOR_API_KEY` or `CURSOR_AUTH_TOKEN` | Pi's own `auth.json` |
| Deny every tool via `request_permission` | No. Auto-approved tools never reach `canUseTool`, and the initial mode comes from the user's `permissions.defaultMode` (`acp-agent.ts` ~12076-12085). **But** `_meta.claudeCode.options` accepts `tools: []`, `settingSources: []`, `strictMcpConfig: true`, `persistSession: false` (allowlist ~1728-1775, merge ~12208-12272), the same knobs as the CLI flags | No. Policy is Codex's own; `on-request` runs sandboxed commands unasked | Only if config sets `ask`/`deny`. Default is "allow". The ACP bridge asks only when OpenCode raises `permission.asked` | Undocumented which tools ask. The docs example answers `allow-once` | No. Uses `request_permission` only for extension UI dialogs. Pi "does not ask for approval" |
| `session/new` mcpServers honored / user MCP also loaded | Yes / yes unless `settingSources:[]` + `strictMcpConfig` | Yes / **yes**, `config.toml` servers load and clashing names are skipped (`CodexAcpClient.ts:1185-1205`). Isolation needs Codex config | Yes (stdio, http) / yes, added on top of user config | Not documented / yes (`.cursor/mcp.json`, project and user). Team servers unsupported | **No**, "accept and store" only / yes (Pi ≥0.99 native MCP) |
| Models over ACP | Config option `model` | Config option `model` | Config option `model` | Not documented | Config option |
| Usage | `usage_update` + cost | used/size only | used/size + USD cost | Not documented | used/size only |
| Images in | Yes | Yes | Yes | Not documented (only `cursor/generate_image` output) | Yes |
| Disk history | `~/.claude/projects` unless `persistSession:false` | User threads persisted (ephemeral only for its own title helpers) | OpenCode DB | Not documented (`session/load` exists) | `~/.pi/agent` sessions; the adapter cannot pass `--no-session` |
| Extra model calls | `promptSuggestions: true` by default (one predicted follow-up per turn, turn off via `_meta`) | Title and prompt-suggestion helper threads | Title generation (seen in issue 27) | ? | ? |

Other findings:
- **Latency.** I found no published comparison of ACP and headless spawn. The registry CI probe logged Claude adapter `sdk-initialize` at 1,960 ms in one sample (note 14 saw 506 ms in another). ACP's only documented advantage is a warm, long-lived process. It adds a Node adapter hop for Claude, Codex and Pi.
- **Rust.** `agent-client-protocol` is at **5.0.0** (2026-11-02), a breaking release with v1 plus v2 behind `unstable_protocol_v2`. It pins `agent-client-protocol-schema =1.15.1`. It supports the client role and is active (3.2.0 through 5.0.0 shipped in October and November). Repo: https://github.com/agentclientprotocol/rust-sdk.

## Corrections to earlier research

1. **17-prior-art-t3code-zed.md, Pi section, and therefore ADR 0002's "Pi with `--no-builtin-tools`".** Note 17 said "The MCP bridge launches Pi with `--no-builtin-tools`, `--no-extensions`, `--no-skills`." That is wrong. Those strings are entries in `PI_ARGUMENTS_WITHOUT_VALUES`, an allowlist for parsing user launch args. I confirmed this at note 17's own commit b823dcf, `mcpInjection.ts:59-79`. T3's real tool-off launch is `pi --mode rpc --no-session … --offline --no-extensions --no-tools` (`mcpInjection.ts:265-279`, `textGeneration.ts:44-54`). Myna's live recipe (issue 27) already uses different flags, so only ADR 0002's wording is stale.
2. **17, T3 summary and table.** The table had no Cursor column, and the FAQ line "Everything else uses official ACP bindings" was quoted without the context that matters. T3 runs Cursor on `@cursor/sdk` 1.2.0, not ACP (`docs/user/cursor.md`). It runs Grok, Kiro, fx and Antigravity on ACP. The README now lists fx, and the driver list adds Kiro and Muse (`builtInDrivers.ts`).
3. **17 and ADR 0002 rationale.** T3 is cited as the reason to "copy T3, not ACP", and that framing misses the history. T3 itself tried ACP for Claude and Codex (#1733) and for OpenCode 2 (#12284), and dropped both, keeping native transports for richer features. This supports ADR 0002, but the stated reason ("permission requests in ACP are advisory") is not ACP-specific. Headless print modes are equally non-interactive, and for Claude the ACP adapter takes the same `tools`, `settingSources` and `strictMcpConfig` knobs via `_meta`.
4. **14-acp-research.md, versions.** Claude adapter 0.99.1 is now 0.101.0. The Rust crate 3.6.0 is now 5.0.0 (breaking, 2026-11-02). `session/set_model` was removed from the spec on 2026-06-01, so its absence in the probe is expected, not a gap. Use config options.
5. **14, Claude adapter.** Note 14 said "`CLAUDE_CODE_EXECUTABLE` points it elsewhere" and implied `_meta` options are enough. The binary can only be set by env. `_meta.pathToClaudeCodeExecutable` is overwritten by the adapter. The initial permission mode comes from the user's `permissions.defaultMode`, and `promptSuggestions` is on by default, which is an extra generation per turn (`acp-agent.ts`).
6. **14, usage.** Note 14 said `usage_update` "MAY" be sent, with "a standard per-turn token shape … still a draft". `usage_update` is now **stable**, and per-turn `PromptResponse.usage` is still unstable. Codex's adapter sends no `cost` (note 14 had "not checked"). T3 has verified per-turn usage live for only one registry agent.
7. **14, Pi.** Note 14 said "MCP servers in ACP params are 'not wired through to pi'". That is still true of the adapter. But Pi itself has native MCP since 0.99, so a Pi session over ACP **does** load the user's `mcp.json`, and Myna cannot add its server through ACP.
8. **14, Codex.** The adapter's ACP `mcpServers` are honored, but the user's `config.toml` MCP servers also load (`CodexAcpClient.ts:1185-1205`). Note 14 did not cover this. The `zed-industries/codex-acp` repo is archived, and the adapter is TypeScript under the `agentclientprotocol` org.
9. **30-t3-model-discovery.md, Claude.** "No CLI call, no SDK call … found no use of `initializationResult`" is outdated. At 6f54322, `ClaudeProvider.ts:388-448` runs an SDK probe query and reads `init.models`, `init.account` and `init.commands`. The models are merged with the manifest (`:634`).
10. **36-cursor-cli.md, recommendation 1.** The note said "ACP gives … permission requests the host answers, so it is a better surface than print mode for denying every tool." That is unproven. Cursor's ACP page does not say which tools ask, the spec calls permission advisory, it is undocumented whether `session/new` mcpServers is honored, and user `.cursor/mcp.json` loads. ACP is still Cursor's most structured surface, but only a live test can establish deny-all.
11. **36-cursor-cli.md, prior art.** The note omits that T3's Cursor login is T3's own. A browser login mints an API key named "T3 Code - …" (`provider-cursor/src/server/auth.ts:194-198`), and the docs say "Your Cursor editor and CLI login are separate." T3 does not reuse the user's CLI sign-in for Cursor.
12. **ADR 0002 consequence "OpenCode 2.1.4 has no `serve`".** This is version-specific, not a fact about OpenCode 2. T3 spawns `opencode serve` for OpenCode 2.0.18+ (`OpenCodeRuntime.ts:513`; `docs/user/providers-opencode.md`), and issue 27 ran 2.2.5. Recheck `serve` on 2.2.5 before relying on either statement.
13. **15-acp-provider.md / ADR 0002 scope.** The issue and ADR list four Agents. Cursor is now a fifth candidate (note 36), and Gemini, Copilot and Kiro are reachable over ACP. That is where ACP actually pays off.

Checked and still correct:
- Note 17: the Claude text-job flags (T3 now also adds `--no-session-persistence` and `--settings`).
- Note 17: the Codex `exec` flags.
- Note 17: Codex `app-server`.
- Note 17: the Claude binary defaults to `claude`.
- Note 14: the spec "advisory" quote.
- Note 14: the pi-acp spawn args.
- Note 25: the OpenCode deny-all, now matched by T3's `*:*:ask` plus auto-reject.
- Issue 27: the live recipes.

## Recommendation

**Do not make ACP the single transport.** Use a protocol-neutral adapter trait. Each agent picks the transport that gives the strongest *enforceable* isolation, and ACP is one shared implementation used where it wins.

Why:
- Tool-off is the core safety requirement, and ACP cannot carry it. Every agent needs its own isolation recipe whether it runs over ACP or not.
- Over ACP, Myna also loses:
  - Pi: `--no-session` and `--tools`, which the adapter cannot pass, and Myna's MCP server.
  - Codex: `--ignore-user-config` and `--ephemeral`.
  - Claude: running the user's own binary by default.
  - OpenCode: nothing gained.
- Myna's runs are one-shot text tasks, so ACP's warm-session advantage hardly applies.
- T3, with far more engineering behind it, reached the same split: native for the big five, ACP for the long tail.

Per agent:

| Agent | Transport | Why |
|---|---|---|
| Claude Code | Headless `claude -p` (issue 27 recipe) | Runs the unmodified user binary, `--no-session-persistence`, and `system/init` lets Myna verify what loaded. The ACP adapter could match it via `_meta` plus `CLAUDE_CODE_EXECUTABLE` but adds Node and an SDK hop |
| Codex | Headless `codex exec` (issue 27 recipe) | `--ignore-user-config`, `--ephemeral`, features off. codex-acp loads the user's MCP config and persists threads |
| OpenCode | Headless `run --standalone` (issue 27). `opencode acp` is an acceptable alternative, since config isolation is identical | Neither route is ephemeral; delete the session either way |
| Pi | Headless `pi -p --mode json --no-session …` (issue 27), or `pi --mode rpc` | pi-acp can't pass `--no-session`/`--tools` or MCP servers |
| Cursor | **ACP `agent acp`**, behind a live test; print mode as fallback (note 36) | No documented tools-off in print mode. ACP at least gives a permission choke point plus `session/new` |
| Future (Gemini, Copilot, Kiro, …) | ACP | The cheap path. One generic ACP adapter plus a small per-agent profile |

Adapter interface (Rust sketch, modeled on T3's `ProviderDriver` + `ProviderTextGeneration` and trimmed to Myna's one-shot tasks):

```rust
trait AgentAdapter {
    fn id(&self) -> AgentId;
    async fn detect(&self) -> Detection;          // binary, version, min-version gate, signed-in? (+ fix command)
    async fn list_models(&self) -> Vec<ModelInfo>; // cached; free-text fallback
    async fn run(&self, req: AgentRun) -> Result<AgentOutput>; // one-shot: prompt, images, model, mcp: Option<MynaMcp>, sandbox dir, timeout
}
struct AgentOutput { text: String, usage: Option<Usage>, loaded_tools: Vec<String>, events: Vec<ToolEvent> }
```

- Shared, written once: the Seatbelt launch (ADR 0003), temp-dir and env scrubbing, the "refuse if any non-`myna` tool loaded or succeeded" check over `loaded_tools`/`events`, timeouts, output schema parsing, and session cleanup hooks.
- Per agent, a *profile* rather than a class: binary names, a version floor, launch args or ACP `_meta`/env, Seatbelt extra paths, an event parser, and auth and model probes.
- Transport is an enum inside the profile: `Headless { args, parser }` or `Acp { cmd, meta, env, deny_all: true }`.
- The ACP transport is one implementation over the `agent-client-protocol` 5.x crate (v1 only). It does four things:
  - It advertises no `fs` or `terminal`.
  - It sends `mcpServers` with Myna's stdio relay.
  - It answers every `request_permission` with `reject_once`, except calls to `mcp__myna__*`.
  - It still runs the post-run tool audit, because permission is advisory.

## Unknowns needing a live test

1. Cursor `agent acp` under Seatbelt:
   - Is `session/new` mcpServers honored?
   - Which tools reach `request_permission`, and do reads skip it?
   - Does `ask` mode plus deny-all hold?
   - Do `usage_update` and image input exist?
   - Where are sessions written?
   - Does `CURSOR_CONFIG_DIR` isolate the user's `mcp.json`?
2. Claude adapter `_meta` (`tools:[]`, `settingSources:[]`, `strictMcpConfig`, `persistSession:false`, `promptSuggestions:false`) with `CLAUDE_CODE_EXECUTABLE` pointing at the user's `claude`:
   - Does it hold?
   - Does the user's `defaultMode: bypassPermissions` change anything?
   - Only worth testing if Claude-over-ACP is ever wanted.
3. Whether `opencode serve` exists on OpenCode 2.2.5, which T3 assumes and ADR 0002 denies for 2.1.4.
4. codex-acp: can `CODEX_CONFIG` or the env drop the user's `config.toml` MCP servers and make threads ephemeral?
5. Real cold-start and first-token latency for ACP adapter routes versus headless, on this Mac.
6. Token refresh under Seatbelt for any ACP route; the extra adapter process has its own cache and temp writes.
