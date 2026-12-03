# Cursor CLI as a fifth Agent

> Superseded in part by `37-t3code-providers-and-acp.md` (2026-11-06): see its "Corrections to earlier research" before building from this note.

Researched 2026-11-06. Builds on `25-agent-single-mcp.md`, `30-t3-model-discovery.md`, `19-agent-image-input.md`, ADR 0002 and 0003.

Sources are Cursor's docs, fetched the same day, plus T3 Code at [6f54322e](https://github.com/pingdotgg/t3code/commit/6f54322e). The CLI is not installed on this machine (`which cursor-agent agent` finds nothing), so I ran nothing. Every behavior below is read from docs, not observed. Several doc pages are thin; where a page was silent I say so.

## Summary

Cursor is the weakest fit of the five. Headless mode, sign-in detection and a model list all exist. Two things block it from the "tools off, one MCP server" recipe: there is no documented "all tools off" switch, and no documented way to ignore the user's own `mcp.json`. Terms say nothing either way about third-party apps. Usage and cost are absent from the output. Treat it as a "later, behind a live test" candidate, not a drop-in.

## 1. Install and detect

- Install: `curl https://cursor.com/install -fsS | bash` ([overview](https://cursor.com/docs/cli/overview)). Install path is not documented.
- Binary: current docs use `agent` everywhere and never mention `cursor-agent`. The older name was `cursor-agent`, so Myna should probe both. Unconfirmed which one the installer still creates.
- Version: no `--version` documented on the [parameters page](https://cursor.com/docs/cli/reference/parameters). Expect it to work; verify.
- Minimum version for headless: not stated. `-p`, `--output-format`, `--trust`, `--sandbox` and `agent models` are all in the current reference; the changelog page had no CLI entries to date them.

## 2. Sign-in detection

- `agent status` (alias `whoami`) "View authentication status"; the [authentication page](https://cursor.com/docs/cli/reference/authentication) says it reports auth state, account info and endpoint config. Output format is not documented, so no JSON mode is known.
- API key: `CURSOR_API_KEY` env var or `--api-key`. The `system` init event carries `apiKeySource`, so a run reports which one it used.
- The ACP page also mentions `CURSOR_AUTH_TOKEN` / `--auth-token` ([acp](https://cursor.com/docs/cli/acp)); the parameters page does not list `--auth-token`. Conflict, unresolved.
- Credential location: not documented ("securely stored locally"). Keychain item vs file under `~/.cursor` is unknown. `agent status` is the only safe probe.

## 3. Headless

- `-p/--print` runs non-interactively. `--output-format text|json|stream-json`; `--stream-partial-output` adds deltas with stream-json ([headless](https://cursor.com/docs/cli/headless), [output-format](https://cursor.com/docs/cli/reference/output-format)).
- `json`: one object at the end, same shape as the terminal `result` event, no tool events.
- `stream-json` events: `system` init (`apiKeySource`, `cwd`, `session_id`, `model`, `permissionMode`), `user`, `assistant`, `tool_call` (started/completed), `result` (`is_error`, `duration_ms`, `duration_api_ms`, `result`, `session_id`, `request_id`). The page says `tools` and `mcp_servers` may be added to init later. They are not there today, so unlike Claude Code, Myna cannot assert at run time which tools and servers loaded.
- Usage, tokens, cost: none in any format. Only timing. This misses the per-response usage Myna wants (see `04-per-response-usage.md`). Myna would have to estimate or show no usage for this Agent. Price per model is on the [models page](https://cursor.com/docs/models), but usage is a weekly pool shared with the editor ([pricing](https://cursor.com/docs/account/pricing)), so dollar cost is not meaningful anyway.
- `--trust` skips the workspace-trust prompt in headless mode. Without `--force`, print mode only proposes edits.

## 4. Tools off, one MCP server

- No `--tools ""` or `--allowedTools` equivalent documented.
- Permissions: `~/.cursor/cli-config.json` (global) and `<project>/.cursor/cli.json` (project, permissions only). `permissions.deny` takes `Shell(cmd)`, `Read(glob)`, `Write(glob)`, `WebFetch(domain)`, `Mcp(server:tool)` with `*` wildcards; "Deny rules take precedence over allow rules" ([permissions](https://cursor.com/docs/cli/reference/permissions)). A catch-all such as `Shell(*)`, `Write(**)`, `Read(**)` is plausible but not confirmed. Whether `--force` overrides deny is not stated. Denying `Read(**)` may also stop the agent reading image paths (section 6).
- `--mode ask` (read-only Q and A) and `--mode plan` exist; docs do not say which tools ask mode keeps. `ask` is the closest thing to "tools off" but likely still reads the workspace.
- Sandbox: `--sandbox enabled|disabled`; config has `sandbox.mode`, `sandbox.networkAccess`, `sandbox.readBoundary` (`system` default or `workspace`) ([configuration](https://cursor.com/docs/cli/reference/configuration)). Also `agent sandbox run <cmd>`. Allowed values for mode and network are not documented. Settings persist across sessions, so Myna must pass them per run, not rely on state.
- MCP: "MCP in the CLI uses the same configuration as the editor" with project, global, nested precedence and parent-directory discovery ([mcp](https://cursor.com/docs/cli/mcp)). `--approve-mcps` auto-approves all. `agent mcp enable|disable <id>` writes persistent state. No inline `--mcp-config`, no strict flag, no ignore-user-config flag documented. `CURSOR_CONFIG_DIR` redirects the config dir and might isolate user MCP and rules, but is documented only for config. Possible recipe: point `CURSOR_CONFIG_DIR` at a Myna-owned dir with its own `mcp.json`. Unverified, and a project `.cursor/mcp.json` found by walking parent dirs would still leak unless the working dir is an empty temp dir.
- Rules: the CLI also reads `AGENTS.md`, `CLAUDE.md` and `.cursor/rules` from the project root. Use an empty cwd.

Verdict: tools-off is "probably possible via deny rules plus an isolated config dir plus an empty cwd", and none of it is documented. It fails the bar set by Claude Code, Codex and Pi in `25`.

## 5. Model list

- `agent models` and `agent --list-models`: "List available models for this account" ([parameters](https://cursor.com/docs/cli/reference/parameters)). Output format not documented (likely text, no `--json`).
- Price and context window are not in the CLI list as far as docs say. Price is per-model on the web models page (input, cache write, cache read, output per million tokens); context window is mostly absent there. So Myna would need its live pricing source (`22-live-pricing-source.md`) and would have no context window.
- Selection: `--model <model>`.

## 6. Image input

No image flag. [Headless](https://cursor.com/docs/cli/headless): put the path in the prompt and the agent reads it through a tool call, "including images, videos, and other formats". So images need the Read tool on, which conflicts with section 4. Needs a live test with `Read` allowed for only a temp dir.

## 7. State and history

Not documented. Known: `agent ls`, `agent resume`, `--continue`, `--resume <id>` imply a local chat store, and `result` carries a `session_id`, so a run likely creates a resumable chat that shows in `agent ls` for the user. Config lives in `~/.cursor/` (or `CURSOR_CONFIG_DIR`). The chat store path, and whether a no-session option exists, are unknown. Under Seatbelt (ADR 0003) the likely writes are `~/.cursor/**`, a cache dir and temp. Needs a live `sandbox-exec` run (issue 27 method) to enumerate.

## 8. Terms

- The [Terms of Service](https://cursor.com/terms-of-service) have no clause on the CLI or on third-party apps spawning it. "Cursor CLI" is not mentioned.
- Closest clauses: 1.5(viii) you may not "harvest, scrape, or extract data from the Service"; 1.5(iii) you may not "rent, lease, lend, or sell the Service"; 1.5(i) no reverse engineering or attempts to "gain access to the source code"; 1.5(vi) no "probe, scan or attempt to penetrate the Service".
- Usage: CLI use draws from the same weekly pool as the editor and Cloud Agents ([pricing](https://cursor.com/docs/account/pricing)). Nothing forbids the user running the CLI from another local program, but nothing permits it either. Cursor also ships supported programmatic routes: an API key (`CURSOR_API_KEY`), an Agent SDK (changelog, Oct 20 2026) and `@cursor/sdk`. A user-supplied API key is the unambiguous path; spawning the CLI on the user's logged-in session is a grey area, same as for the other four. ADR 0002 already accepts that, so this is not a new kind of blocker, but get a human read before shipping.

## 9. Prior art

- T3 Code: has a Cursor provider, but through `@cursor/sdk` 1.2.0 (`apps/server/package.json`), with a `CursorAdapterV2` and recorded replay fixtures. It does not spawn the CLI in print mode, so it is not a model for Myna's spawn-and-parse design. I did not check its sandboxing or tool policy.
- Zed: lists Cursor as an External Agent over ACP, installed from the ACP Registry ([external agents](https://zed.dev/docs/ai/external-agents)). Cursor's own ACP page says to spawn `agent acp` over stdio, JSON-RPC 2.0, auth method `cursor_login` ([acp](https://cursor.com/docs/cli/acp)). `14-acp-research.md` covers the protocol. ACP gives structured sessions and permission requests the host answers, so it is a better surface than print mode for denying every tool.

## Recommendation

Not as a fifth Agent in the current print-mode shape. Reasons: no documented tools-off, no documented MCP isolation, no usage in output, no context window, no run-time check of loaded tools.

If the user wants it, recipes in order of preference:

1. Drive `agent acp` instead of `-p`. Deny every permission request except Myna's MCP tools, pass only Myna's MCP server in `session/new` `mcpServers`, and see whether usage arrives. Run under Seatbelt, empty temp cwd, `CURSOR_CONFIG_DIR` pointing at a Myna dir.
2. Fallback, print mode: `agent -p --output-format stream-json --trust --mode ask --sandbox enabled --model <m>` with a Myna-owned `CURSOR_CONFIG_DIR` whose `cli-config.json` denies `Shell(*)`, `Write(**)`, `WebFetch(*)` and whose `mcp.json` holds only Myna's server, plus `--approve-mcps`. Do not pass `--force`. Parse the final `result` event.
3. Terms-safe alternative: a `CURSOR_API_KEY` held in Myna's Keychain.

Ship nothing until the live test below passes. Ship with no usage line for this Agent.

## Unknowns (need a live test)

1. Binary name(s) and path the installer creates; `--version` output.
2. `agent status` output format and exit code when logged out; where login creds live (Keychain vs file).
3. Do `Shell(*)`, `Read(**)`, `Write(**)` in `deny` really block everything? Does `--force` or `--mode ask` bypass them?
4. Does `CURSOR_CONFIG_DIR` isolate user `mcp.json`, rules and permissions? Does a project `.cursor/mcp.json` still load?
5. Does `--approve-mcps` work with only Myna's server, and does `Mcp(server:tool)` deny work?
6. Which tools remain in `--mode ask`. Does the `system` init event list tools or servers yet?
7. Output of `agent models`; is there a machine-readable form; any context or price fields.
8. Image read via path with only a temp-dir `Read` allow rule.
9. Directories written under `sandbox-exec`; whether the run shows in `agent ls`; any switch to avoid history.
10. Whether `agent acp` reports token usage and honors `mcpServers` in `session/new`.
11. Whether `--sandbox enabled` nests under Seatbelt (Seatbelt cannot be applied twice).
12. Terms: a human reading on subscription use through a third-party app; no clause found.
