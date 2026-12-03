# Agents as an AI provider: the user's own CLI, headless, tools off

Myna can send Summary, Chat, transcript cleanup and Decision tasks to a coding agent the user already has installed and signed in to (Claude Code, Codex, OpenCode, Pi), so the work runs on their existing plan instead of an API key. Myna spawns each agent's own headless mode with every tool, MCP server and slash command off, in an empty app-owned directory, following T3 Code's text-generation jobs. We rejected ACP: permission requests in ACP are advisory, so a client can't guarantee that a hostile transcript won't make the agent read files or run commands. Each agent's own flags can guarantee it.

**Deferred 2026-11-06:** Agents are out of the first build of story 10 and return later as an Experimental feature, with Cursor as a fifth agent (priority Claude Code, Codex, OpenCode, Cursor, Pi). Research note 37 ([`docs/wiki/local-ai/research/37-t3code-providers-and-acp.md`](../wiki/local-ai/research/37-t3code-providers-and-acp.md)) corrects this ADR: the Pi flags, the reason ACP was rejected, and OpenCode `serve`. Open proposals live in the parent issue of the GitHub milestone *Agents as an AI provider*; settle them there and amend this ADR before building.

Amended by [ADR 0003](0003-agents-under-seatbelt.md): runs are sandboxed with Seatbelt, and Chat gets Myna's MCP server as its only tool source.

## Consequences

- Myna never asks for or stores agent credentials. It detects the binary and its login, and tells the user which command to run.
- If Myna can't confirm that tools are off for an installed agent version, it refuses to use that agent.
- Terms risk: Anthropic's legal page bars third-party apps from routing requests through plan credentials, while allowing users to sign in to the unmodified `claude` binary, and its support page says `claude -p` draws from the plan. We ship Claude anyway, with a notice that the user's plan terms apply, as T3 Code and Conductor do, and did not ask Anthropic for a ruling. If it becomes a problem, Claude Code is disabled as an Agent and Claude stays available through the Anthropic API as an Endpoint with the user's key; the other three Agents are unaffected.
- One adapter per agent, since each has its own headless protocol (`claude -p`, `codex exec`, OpenCode, `pi --mode rpc`). OpenCode 2.1.4 has no `serve` and Pi has native MCP only from 0.99.0, so each adapter sets a minimum version.

**Amended 2026-11-20 (first build):** Agents ship behind Experimental with **Claude Code and Codex** only, both on their headless mode (`claude -p`, `codex exec`); OpenCode, Cursor and Pi come later if this holds up, and no ACP in this build. Each Agent is an `ai::Backend` and a provider kind (`claude-code`, `codex`) in the existing provider table, so every feature routes to it like an Endpoint, dictation cleanup included (15 s limit on an Agent, 3 s on an Endpoint). Minimum versions are the ones checked live: Claude Code 2.1.328, Codex 0.167.1.
