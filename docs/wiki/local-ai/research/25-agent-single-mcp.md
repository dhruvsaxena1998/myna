# Giving each Agent exactly one MCP server

Ticket: [`docs/wiki/local-ai/issues/25-agent-single-mcp.md`](../issues/25-agent-single-mcp.md). Researched 2026-10-31. Builds on `17-prior-art-t3code-zed.md`, `19-agent-image-input.md` and ADR 0002.

Sources are each project's docs and source, cloned or fetched the same day. I read `--help` on the installed CLIs and ran nothing else. No prompt, no login, no MCP server was started, so every behavior below is read from text and code, not observed. Code links point at these commits.

- Claude Code docs at code.claude.com. Installed `2.1.314`.
- OpenAI Codex, [67f0994](https://github.com/openai/codex/commit/67f0994b532b8740f14b5b738af7b7b2a915b1d6). Installed `codex-cli 0.164.0`.
- OpenCode, [bf544cd](https://github.com/anomalyco/opencode/commit/bf544cd419c5f17535c0d5af929f7ecd41188320), package version 2.2.5. Installed `v2.1.4`.
- Pi, [44d9fb5](https://github.com/earendil-works/pi/commit/44d9fb5f6e553c425def5dcd7a61e904dd6d7794), package version 1.4.0. Installed `0.85.0`.
- T3 Code, [79f1fad](https://github.com/pingdotgg/t3code/commit/79f1fadfc6020b820d541ca4691d2feebb15dd1b).
- oMLX, [96361a5](https://github.com/jundot/omlx/commit/96361a5883fcf50f9eb7f22a9f2cecfe76bb62fb).

## Summary

All four Agents can load one MCP server that Myna supplies at launch, and each has a documented way to hide its own built-in tools. None has a single flag that does both and also drops the user's own MCP servers. Each needs its own recipe, and three of the four have a gap I could not close from text.

Claude Code is the closest. `--mcp-config` with `--strict-mcp-config` and `--tools ""` covers the server and the built-ins. The open question is whether `--strict-mcp-config` also keeps out MCP servers from installed plugins and the claude.ai connectors that Claude Code fetches itself. The docs do not say. Its `system/init` event lists tools, MCP servers and plugins, so Myna can check at run time.

Codex has no "all tools off" switch. Myna turns off shell, image viewing, web search, plugins and apps by config, and `--ignore-user-config` drops the user's MCP servers. `apply_patch` has no off switch that I found, so `-s read-only` is the only guard on it. One trap matters here. In `codex exec` the approval policy is never, and the source denies any MCP tool whose annotations do not include `readOnlyHint: true`.

OpenCode merges every config layer, so Myna cannot replace the user's MCP list with inline config. It can hide every tool with a permission rule that denies everything but `myna_*`, and it can move the global config directory so the user's servers never load.

Pi 1.x has built-in MCP and a `--tools` allowlist that filters MCP tools once an entry starts with `mcp__`. The installed Pi 0.85.0 has no MCP at all. T3 solves that with its own extension, not MCP config.

T3 Code does pass its own MCP server to Claude, Codex, Cursor, Grok and Pi, but over HTTP with a bearer token, and with the user's other servers left on. Its tool-off text jobs are the opposite setup and show the flags that isolate. It never combines the two.

## Per-agent findings

| Agent | Add Myna's server | Built-in tools off | User MCP servers and plugins off | Confirmed by me | Unverified |
|---|---|---|---|---|---|
| Claude Code | `--mcp-config <json or file>` | `--tools ""` | `--strict-mcp-config` for configs. Plugins and claude.ai connectors not covered by the docs | Flags exist in `--help`. Docs text read | Plugin and connector leak. Run-time behavior |
| Codex | `-c mcp_servers.myna.command=...` and `.args=...` | `-c features.shell_tool=false`, `features.view_image=false`, `web_search="disabled"`. `apply_patch` has no switch | `--ignore-user-config`, `-c features.plugins=false`, `-c features.apps=false` | Flag and config keys in source | `apply_patch` exposure. Managed config. Behavior |
| OpenCode | `OPENCODE_CONFIG_CONTENT` with `mcp.myna` | `permission: {"*":"deny","myna_*":"allow"}` hides every other tool | Not by inline config, which merges. Move `XDG_CONFIG_HOME`, set `OPENCODE_DISABLE_PROJECT_CONFIG` | Source paths read | Whether a running background service honors these. Managed config. `serve` absent in 2.1.4 |
| Pi 1.x | `pi.registerMcpServer` from an extension, or `mcp.json` | `--tools 'mcp__myna__*'` | `-ne` disables built-in MCP too. No flag for "only this server" | Docs and source read | No native MCP in 0.85.0. Exact release of `-ne -e builtin:mcp` |

### Claude Code

**Flags.** `claude -p --mcp-config '<json>' --strict-mcp-config --tools "" --allowedTools 'mcp__myna__*' --permission-mode dontAsk --disable-slash-commands`.

- `--mcp-config` loads servers from JSON files or strings. With `-p` it waits for pending servers up to `MCP_TIMEOUT`, 30 seconds by default. https://code.claude.com/docs/en/cli-reference.md
- `--strict-mcp-config` means "Only use MCP servers from `--mcp-config`, ignoring all other MCP configurations". The same text appears in the installed `claude --help`. The docs also say it skips project `.mcp.json` servers and their approval prompt since v2.1.246. https://code.claude.com/docs/en/mcp.md
- `--tools ""` disables every built-in tool. The docs state that "The flag doesn't affect MCP tools", so it can sit beside `--mcp-config` without removing Myna's server. https://code.claude.com/docs/en/cli-reference.md
- Allow rules accept a glob after a literal `mcp__<server>__` prefix, so `mcp__myna__*` names exactly one server. https://code.claude.com/docs/en/permissions.md
- `dontAsk` denies every call that would prompt, but runs tools listed in allow rules. Without the allow rule the MCP calls would be denied. https://code.claude.com/docs/en/permissions.md
- Do not use `--disallowedTools "mcp__*"`. The docs say that pattern removes every MCP tool, Myna's included. https://code.claude.com/docs/en/cli-reference.md

**What leaks, per the docs.**

- Without `--bare`, `claude -p` "discovers and loads" hooks, plugins, MCP servers and CLAUDE.md as an interactive session does. https://code.claude.com/docs/en/headless.md
- `--bare` is not usable. It never reads OAuth or the keychain, so it needs `ANTHROPIC_API_KEY`, and Myna's point is the user's plan sign-in. https://code.claude.com/docs/en/headless.md
- Plugins can bundle MCP servers that start when the plugin is enabled. https://code.claude.com/docs/en/mcp.md Nothing I read says `--strict-mcp-config` skips them.
- Claude Code fetches claude.ai connectors itself in terminal sessions. They are controlled by `disableClaudeAiConnectors` in settings or the env var `ENABLE_CLAUDEAI_MCP_SERVERS=false`. https://code.claude.com/docs/en/mcp.md Nothing I read says `--strict-mcp-config` skips them either.
- `--safe-mode` disables plugins, MCP servers and other customizations while keeping auth. The help text does not say whether it also drops servers passed with `--mcp-config`. https://code.claude.com/docs/en/cli-reference.md
- `--restricted` removes command-running tools and ignores user, project and local settings files, but its text says to add `--strict-mcp-config` to skip MCP servers too. It needs v2.1.248 or later. https://code.claude.com/docs/en/cli-reference.md

**Cheap extra isolation to try.** Set `ENABLE_CLAUDEAI_MCP_SERVERS=false` in the child environment, and pass `--settings '{"disableClaudeAiConnectors":true}'`. For plugins, `--setting-sources` takes a list of `user,project,local` and the help does not say whether an empty value is accepted, so I could not confirm it turns off user-scope `enabledPlugins`. https://code.claude.com/docs/en/settings-reference.md

**Run-time check.** With `--output-format stream-json`, the first `system/init` event reports "the model, tools, MCP servers, and loaded plugins". It has `mcp_servers` with name and status, and `mcp_server_errors` for `--mcp-config` entries that were skipped. https://code.claude.com/docs/en/headless.md The Agent SDK docs say the `tools` array lists the `mcp__` tools that connected. https://code.claude.com/docs/en/agent-sdk/mcp.md Myna can refuse the run when init lists any tool or server other than `mcp__myna__*`. That matches the ADR rule to refuse an agent whose tools-off state cannot be confirmed.

**Stdio entry shape.** The `--mcp-config` JSON uses the common `{"mcpServers": {"myna": {"command": "...", "args": [...]}}}` form. Stdio servers have no per-request timer and a 30 minute idle timeout. https://code.claude.com/docs/en/mcp.md

**T3 Code.** Its tool-off text job runs `claude -p --output-format json --json-schema ... --tools "" --disable-slash-commands --strict-mcp-config --permission-mode dontAsk`, plus `--settings` with `disableAllHooks: true`. It skips `--strict-mcp-config` when a `managed-mcp.json` exists, because Claude Code exits on that combination. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/apps/server/src/textGeneration/ClaudeTextGeneration.ts#L195-L226 The docs confirm that exit. https://code.claude.com/docs/en/managed-mcp.md Myna must handle it too. On a machine with a managed MCP file, the strict flag is not an option and the managed set applies instead.

For its main sessions T3 passes the Claude Agent SDK `mcpServers: {"t3-code": {type: "http", url, headers}}` plus an allow rule `mcp__t3-code__*`. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/docs/orchestration-v2/orchestrator-mcp-server.md That is the same allow-rule pattern, with other servers left on.

### Codex

**Flags.** Something like

```
codex exec --ephemeral --skip-git-repo-check --ignore-user-config --ignore-rules -s read-only \
  -c 'features.plugins=false' -c 'features.apps=false' \
  -c 'features.shell_tool=false' -c 'features.view_image=false' -c 'web_search="disabled"' \
  -c 'mcp_servers.myna.command="/path/to/myna-mcp"' -c 'mcp_servers.myna.args=["--stdio"]' \
  -c 'mcp_servers.myna.default_tools_approval_mode="approve"' -c 'mcp_servers.myna.required=true' -
```

- `-c key=value` overrides config, parsed as TOML. `--ignore-user-config` skips `$CODEX_HOME/config.toml` while "auth still uses `CODEX_HOME`". Both are in `codex exec --help`.
- `--ignore-user-config` returns an empty user config layer. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/config/src/loader/mod.rs#L515-L530 The user's `[mcp_servers.*]` and `[plugins.*]` entries live in that file, so they do not load. Project `.codex/config.toml` is "loaded but disabled when untrusted", and Myna's cwd is its own empty directory. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/config/src/loader/mod.rs#L134-L135
- A stdio server takes `command`, `args`, `env`, `env_vars` and `cwd`. `enabled_tools` is an allowlist, `required` makes `codex exec` exit if the server fails to start. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/config/src/mcp_types.rs#L232-L330
- Plugins and apps feed MCP servers, so T3 turns both off with trailing `--config` overrides, noting `--disable` loses to user `-c` flags. T3 also lists the user's servers with `codex mcp list --json` and disables each by name, because `mcp_servers={}` merges and does not replace. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/apps/server/src/textGeneration/CodexTextGeneration.ts#L33-L49 `--ignore-user-config` makes the listing step unnecessary for user-level servers. T3 does not pass it, so I cannot say whether the two together behave.

**Built-in tools.** The tool plan is built in `spec_plan.rs`.

- The shell tools are added only when `Feature::ShellTool` is on. Key `shell_tool`, default on. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/tools/spec_plan.rs#L1245-L1252
- `view_image` is gated by `Feature::ViewImage`, key `view_image`. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/tools/spec_plan.rs#L1441
- Web search is turned off with `web_search = "disabled"`. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/features/src/lib.rs#L895-L897
- `update_plan` is off unless `tools.update_plan.enabled` is true. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/config/mod.rs#L2826-L2832
- `apply_patch` is added whenever the model's metadata has an `apply_patch_tool_type`, with no config switch that I found. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/tools/spec_plan.rs#L1427-L1430 Under `-s read-only` it cannot write, but it stays exposed to the model.
- When any MCP server exists, Codex also adds `list_mcp_resources`, `list_mcp_resource_templates` and `read_mcp_resource`. They reach only configured servers, so with one server they reach only Myna's. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/tools/spec_plan.rs#L1277-L1292

**The approval trap.** `codex exec` sets the approval policy to never. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/exec/src/lib.rs#L597 When an MCP tool needs approval and the policy is never, the call is denied with "MCP tool call requires approval, but approval policy is never". https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/mcp_tool_call.rs#L1691-L1698 In the default `auto` mode a tool needs approval unless it declares `readOnlyHint: true` and not `destructiveHint: true`. A tool with neither hint needs approval, since the code falls back to treating missing hints as destructive and open-world. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/mcp_tool_call.rs#L2596-L2625 Myna's server should set `readOnlyHint: true` on every tool. Setting `default_tools_approval_mode = "approve"` for the server also removes the check.

**Sandbox scope.** `-s` applies to "model-generated shell commands" per `codex exec --help`. An MCP server is a separate process Codex launches, so the sandbox does not confine it. Myna's server is read-only by its own code, not by the sandbox.

### OpenCode

**Config.** `OPENCODE_CONFIG_CONTENT` carries inline JSON, loaded after global and project config and before managed config. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/web/src/content/docs/config.mdx#L42-L51 Something like

```json
{
  "mcp": { "myna": { "type": "local", "command": ["/path/to/myna-mcp", "--stdio"], "enabled": true } },
  "permission": { "*": "deny", "myna_*": "allow" }
}
```

- The local MCP shape is `type: "local"`, `command` as an array, `enabled`, `environment`. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/web/src/content/docs/mcp-servers.mdx The 2.2.5 source still normalizes this older shape into its native `mcp.servers` map. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/config/normalize.ts#L267-L305
- MCP tools are named `<server>_<tool>` with characters outside `a-zA-Z0-9_-` replaced by `_`. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/tool/mcp.ts#L17-L22 So `myna_*` matches only Myna's tools.
- Permission rules use "the last matching rule winning", so the catch-all comes first. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/web/src/content/docs/permissions.mdx#L92 A tool whose last matching rule is a deny on resource `*` is "wholly disabled" and left out of the tool list the model sees. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/tool.ts#L382-L385 This hides built-in tools and any other MCP tool, since the deny covers all names.
- T3's OpenCode text job sets a permission rule `{permission: "*", pattern: "*", action: "deny"}`. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/packages/provider-opencode/src/server/textGeneration.ts I did not find T3 passing its own MCP server to OpenCode.

**What leaks.** Config files "are merged together, not replaced", so inline config cannot remove a server from the user's `~/.config/opencode/opencode.json`. The deny rule hides those servers' tools, but the servers still start. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/web/src/content/docs/config.mdx#L33-L36 To stop them loading, move the global config directory. Global paths come from `XDG_CONFIG_HOME` and data from `XDG_DATA_HOME`, separately. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/util/src/global-roots.ts#L1-L20 Pointing `XDG_CONFIG_HOME` at an empty Myna directory leaves auth in the data directory untouched. I did not confirm that auth lives only under the data path. `OPENCODE_DISABLE_PROJECT_CONFIG` skips project config, and `OPENCODE_DISABLE_CLAUDE_CODE` skips `~/.claude`, which the code says is read only for skills. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/cli/src/server-process.ts#L122-L131 Managed config in `/Library/Application Support/opencode/` and MDM profiles override everything and Myna cannot remove them.

**Process model.** The installed `opencode v2.1.4` has no `serve` subcommand. Its `run` command takes `--standalone` ("Run with a private server instead of the background service") and `--server <url>`. `opencode run --help` shows both. ADR 0002 names `opencode serve`. Config from env only reaches a server Myna starts itself, so Myna must start a private one. If `run` attaches to the user's shared background service, env and inline config set by Myna may be ignored. I could not confirm which server process reads `OPENCODE_CONFIG_CONTENT`.

### Pi

**Version split.** Pi added MCP as a built-in extension in 0.99.0. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/CHANGELOG.md The installed 0.85.0 `--help` has no `--no-mcp` and no MCP commands. On 0.85.0 an MCP server needs an extension that bridges it, as T3 does. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/docs/orchestration-v2/orchestrator-mcp-server.md T3 gave a reason to keep the bridge even on newer Pi, namely that `mcp.json` entries override native registrations and the 60 second MCP timeout cuts long tools.

**Flags on 1.x.**

- `--tools` is an allowlist for built-in, extension and custom tools. It keeps MCP tools "unless an entry starts with `mcp__`", and then it filters MCP tools too, so `pi --tools 'mcp__myna__*'` leaves only Myna's tools. The MCP resource tools count as MCP tools and are filtered the same way. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/cli.md
- `-nt` disables built-in, extension, custom and MCP tools, so it cannot be combined with Myna's server. `--exclude-tools 'mcp__*'` and `--no-mcp` remove MCP. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/cli.md
- Servers come from `~/.pi/agent/mcp.json`, and from `.pi/mcp.json` only after project trust. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/mcp.md
- An extension adds a server for the session with `pi.registerMcpServer(name, config)`. A file server with the same name wins. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/extensions.md
- `-ne` disables "discovered, configured, and built-in extensions", and `pi -ne -e builtin:mcp` "keeps only the built-in MCP support". https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/cli.md

**What leaks.** Built-in MCP reads the user's `mcp.json`, so the user's servers connect even when `--tools` hides their tools. I found no flag that loads one server and ignores the file. Two ways around it follow, neither confirmed. One is to set `PI_CODING_AGENT_DIR` to a Myna directory with its own `mcp.json`, but `auth.json` lives in that directory too, so Myna would have to link or copy credentials, which ADR 0002 says it never stores. The other is to accept that user servers connect and rely on `--tools 'mcp__myna__*'` to keep them from the model. That also leaves `codemode` and `tool_search` off, since they are not in the allowlist, so the model cannot reach hidden tools through them.

**Not found.** T3's launch flags `--no-builtin-tools --no-extensions --no-skills` come from its Pi bridge. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/packages/provider-pi/src/server/mcpInjection.ts I did not read whether T3's plain text path uses them, which `17-prior-art-t3code-zed.md` already flags.

## Local Endpoints and function calling

Myna's own tool loop over a local Endpoint needs OpenAI-style `tools` on `/v1/chat/completions`. All three servers accept it. None of the three guarantees it per model.

| Server | `tools` on chat completions | Streaming tool calls | `tool_choice` | Which models |
|---|---|---|---|---|
| Ollama | Yes | Yes | Not supported | Per model. The model's template must declare tool support. The library lists a "tools" category |
| LM Studio | Yes | Yes, in `delta.tool_calls` chunks | Not documented | Any model, at two levels. "Native" for models with a tool-aware template, shown by a hammer badge. "Default" injects a custom prompt format for others |
| oMLX | Yes, per its README | Yes, markup is suppressed in visible text | Not documented | Needs a chat template that accepts `tools`. Auto-detected output formats for Llama, Qwen, DeepSeek, Gemma, GLM, MiniMax, Mistral, Kimi, Longcat |

- Ollama's OpenAI-compatibility page ticks `Tools` and `tools` for chat completions and `/v1/responses`, and leaves `tool_choice` unticked. https://docs.ollama.com/api/openai-compatibility Its tool-calling page covers the native `/api/chat` with streaming and says to see the library for models with the capability. https://docs.ollama.com/capabilities/tool-calling The `ollama.com/search?c=tools` category lists models at fetch time, and I did not copy the list because it changes. I did not find a documented rule that maps a model family to tool support.
- LM Studio says "all models support at least some degree of tool use", split into Native and Default. Default is an injected prompt, and the page says "Results will vary by model" and the format "is subject to change". https://lmstudio.ai/docs/developer/openai-compat/tools
- oMLX states "Tool calling requires the model's chat template to support the `tools` parameter" and lists auto-detected formats. https://github.com/jundot/omlx/blob/96361a5883fcf50f9eb7f22a9f2cecfe76bb62fb/README.md#L284-L300 It also has its own MCP integration and says keyless inference on a network bind exposes "MCP tools, and web search". Myna talking to oMLX over an Endpoint should check that the server has no MCP tools or web search switched on that reach its requests. I did not find how oMLX decides to add those tools to a request.
- I did not run any model. Which model families actually call tools well is untested here.

## What I did not verify

- No CLI was run past `--help`. I did not observe any Agent list its tools, start an MCP server, or call one.
- Claude Code. Whether `--strict-mcp-config` excludes plugin MCP servers and claude.ai connectors. Whether `--setting-sources ""` is valid. Whether `--safe-mode` keeps `--mcp-config` servers. How Claude Code behaves when the user's org has deployed `managed-mcp.json`, beyond the documented exit with the strict flag.
- Codex. Whether `apply_patch` is exposed on every model and can be hidden by any config. What `--ignore-user-config` does to plugins installed under `CODEX_HOME` outside `config.toml`. Whether managed requirements under `/etc/codex` can add MCP servers. Whether Codex's ChatGPT-connector apps arrive through some path other than `features.apps`.
- OpenCode. Which process reads `OPENCODE_CONFIG_CONTENT` when `run` uses the background service. Whether auth sits only under `XDG_DATA_HOME`. Whether 2.1.4, the installed version, matches 2.2.5 source. Whether the `permission` deny hides MCP tools as well as built-ins in practice.
- Pi. Which release added `-ne -e builtin:mcp`. Whether a bare `-ne` plus an extension bridge is the safest route on 1.x. How `PI_CODING_AGENT_DIR` interacts with auth.
- T3. I found no code that passes T3's MCP server to OpenCode.
- Model tool-calling quality on Ollama, LM Studio and oMLX.

## What this means for the decision

- Giving each Agent exactly one MCP server is feasible, so Chat can fetch transcript passages through tools Myna provides. Each Agent needs its own launch recipe, as ADR 0002 already says for tool-off.
- Check isolation at run time, not just at launch. Claude Code reports tools, MCP servers and plugins in its `system/init` event, and Codex and Pi have `mcp list` commands (`codex mcp list --json`, `pi mcp list`) that Myna can run first. Refuse the Agent when anything beyond `myna` shows up. That is the ADR's existing "refuse if tools-off cannot be confirmed" rule applied to MCP.
- Claude Code is the strongest candidate and the weakest on documentation. Run one real call and read the init event on a machine with a plugin that bundles an MCP server and a claude.ai connector, before shipping. If either appears, add `ENABLE_CLAUDEAI_MCP_SERVERS=false` and `disableClaudeAiConnectors`, and look at `--safe-mode` or `--restricted`.
- For Codex, mark every Myna tool `readOnlyHint: true` and also set `default_tools_approval_mode = "approve"` for the server. Otherwise `codex exec` denies the calls and Chat looks broken for no visible reason.
- Treat `apply_patch` on Codex as a residual risk guarded only by `-s read-only`. The ADR's claim that tools are off cannot be stated as a guarantee for Codex. Say "no shell, no web, no MCP except Myna's, writes blocked by sandbox".
- For OpenCode, have Myna start its own server, with `XDG_CONFIG_HOME` pointed at an empty directory, project config off, and the deny-all rule plus `myna_*` allow. Re-check the `serve` assumption in ADR 0002, since the installed 2.1.4 has no such subcommand.
- For Pi, split by version. Gate native MCP on Pi 0.99.0 or later with `--tools 'mcp__myna__*'`, and for older Pi either bridge through an extension as T3 does or leave Chat tool use off for Pi. Decide whether the user's own `mcp.json` servers connecting in the background is acceptable, since I found no flag to stop it short of changing `PI_CODING_AGENT_DIR`.
- Do not copy T3's HTTP server with bearer token. Myna's server is local stdio and read-only, which every Agent above supports with no network port. T3's choice came from serving many threads from one server, which Myna does not need.
- Local Endpoints: gate Chat tool use on a per-model capability check. Ollama's library "tools" category and LM Studio's native versus default badge are the signals I found. I did not confirm that Ollama's API reports a tools capability per model. oMLX has only the chat template. Fall back to passing the whole transcript, or a retrieved excerpt chosen by Myna, when the model has no tool support. Do not send `tool_choice` to Ollama.
