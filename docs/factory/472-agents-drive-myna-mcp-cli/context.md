# Context

- [Issue #472](https://github.com/dhruvsaxena1998/myna/issues/472): the job. After the split it holds the `myna` command and `myna skill setup`.
- [Issue #474](https://github.com/dhruvsaxena1998/myna/issues/474) and [issue #475](https://github.com/dhruvsaxena1998/myna/issues/475): what moved out. #474 is the `myna://` links and the `link` fields. #475 is the Settings button that puts `myna` on the PATH, and the guide's CLI section.
- [`questions.md`](questions.md): the authority. Q3 keeps agents read-only. Q5 makes the MCP tools and the CLI one set of abilities. Q7 puts the CLI under the same switch. Q8 and Q12 give text by default and the fields of `--json`. Q11 names the commands and the exit codes. Q15 says setup can be run again and deletes nothing. Q28 keeps `myna` with no command as a start of the app. Q30 is the split, Q31 drops one-click MCP setup, Q32 makes the skill a CLI command. Q33 and Q34 say where it writes: `~/.agents/skills/myna/` always and Claude Code's folder when found, with no folder for Pi or Hermes. Q35 and Q37 are open and not blocking.
- [`research/agent-skills-and-mcp-setup.md`](research/agent-skills-and-mcp-setup.md): Claude Code reads `~/.claude/skills`, Codex reads `~/.agents/skills`, and that folder holds other tools' skills too, so nothing in it is deleted. Codex needs `name` and `description` in the frontmatter, which must start on the first line.
- [`research/pi-skills-and-agent-detection.md`](research/pi-skills-and-agent-detection.md): Pi reads `~/.pi/agent/skills` and `~/.agents/skills`, not `~/.pi/skills`, and warns on two skills of one name. OpenCode reads `~/.agents/skills`, Hermes does not by default. An agent is found by its config folder (`~/.claude`, or `CLAUDE_CONFIG_DIR`), not by its binary.
- [Issue #250](https://github.com/dhruvsaxena1998/myna/issues/250): the spec of `myna mcp`. Its decisions still hold: the app's binary is the server, strictly read-only, the switch checked on every call, left-out lines never leave, four tools with `readOnlyHint`, one query layer. It left the CLI for later.
- [ADR 0002](../../adr/0002-agents-as-ai-provider.md) and [ADR 0003](../../adr/0003-agents-under-seatbelt.md): how Myna runs an agent's binary for its own work. This job runs none (Q31), so neither applies to the diff; they are why `agent.rs` stays untouched.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys and stored types only gain fields. The job needs none: the switch is the existing key `meeting_agents_read`. The JSON of `--json` only gains fields later (#474's `link`). *Tests*: Rust tests run with a time limit. *Shipping*: `README.md` and the wiki page change in the same commit.
- [`src-tauri/src/mcp.rs`](../../../src-tauri/src/mcp.rs): `tools()` (line 46) holds the four tools and their descriptions, `Server::answer` (line 87) takes the lock, opens the database read-only, checks the switch and dispatches by name, `data_dir` (line 20) finds the data folder, `HOW` (line 15) is the server's instructions. Its tests (line 151) show how to test with a temporary data folder.
- [`src-tauri/src/agent_read.rs`](../../../src-tauri/src/agent_read.rs): the readers `list`, `transcript`, `summary` and `Index::search`, the switch check `allowed`, the key `ON`, the limit `CAP`, and `hms` and `parse_hms` for times. `heading` (line 73) writes the meeting line and tells the three states apart. Lines the user left out are dropped with `!l.hidden`.
- [`src-tauri/src/chat.rs`](../../../src-tauri/src/chat.rs), lines 127 to 239: Chat calls `lookup`, `transcript` and `summary` of `agent_read.rs`. Its text must not change.
- [`src-tauri/src/main.rs`](../../../src-tauri/src/main.rs): the `mcp` argument, checked before `myna_lib::run()`. The CLI and the skill command join it here.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no high or medium row matches while the lock and `data_dir` stay in `mcp.rs`, so the tier is low.
- [`docs/factory/437-test-coverage-catch-regressions-before/spec.md`](../437-test-coverage-catch-regressions-before/spec.md), *Risk*: reads `mcp.rs` as outside the *Agent sandbox* row, and names it in the security prosecutor's brief.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md), *Gate*: the checks of a build round.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the feature page.
- [`GLOSSARY.md`](../../../GLOSSARY.md): *Agent*, *Summary* and *Transcript tools* are used as defined there. Note that an *Agent* there is a CLI that Myna runs for its own work. In this job the agent is the user's, and it calls Myna. The job adds no term.

## Wiki pages

The issue has no milestone. The MCP server for the user's agents (milestone "Meetings for your agents (MCP)") is recorded on the feature page below, so the job's changes go there.

- `docs/wiki/product/stories/10-ai-providers.md`: under *How it works today*, the `myna` command with the same four abilities as the MCP tools and `--json`, and `myna skill setup` with the folders it writes; under *Requirements*, the CLI refuses while the switch is off, the two ways in come from one list with a test that fails when they differ, and `myna skill setup` writes only `myna/SKILL.md` and deletes nothing; under *Decisions*, Q5 (one set of abilities, two ways in), Q31 (no one-click MCP setup, so Myna starts no agent's binary) and Q32 with Q33 and Q34 (the skill is installed by a CLI command, into `~/.agents/skills` always and Claude Code's folder when found, with no folder of its own for Pi or Hermes)

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Agent | A coding-agent CLI the user runs themselves, such as Claude Code, Codex, OpenCode or Pi, that asks Myna about meetings. In [`GLOSSARY.md`](../../../GLOSSARY.md) the same CLIs are *Agents* when Myna runs them as an AI provider. This job never runs one. |
| Ability | One thing an agent can ask Myna for: list meetings, search meetings, get a transcript, get a summary. |
| Abilities list | The one list in the code that names each ability's MCP tool, CLI command, description and arguments. |
| MCP server | `myna mcp`: the app's binary started by an agent, answering over stdio with no window (#250). |
| Tool | An ability as the MCP server offers it: `list_meetings`, `search_meetings`, `get_transcript`, `get_summary`. |
| CLI | The same binary run with a command in a terminal: the ability commands, `myna help` and `myna skill setup`. |
| Ability command | An ability as the CLI offers it: `myna list`, `myna search`, `myna transcript`, `myna summary`. |
| Way in | The MCP server or the CLI. |
| The switch | "Let your coding agents read your meetings" in Settings › Meeting notes › Your coding agents: the setting `meeting_agents_read`, off until the user turns it on. |
| Left-out line | A transcript line the user's notes do not keep: said while muted, or the call heard back through the speakers, and not included by the user. Marked `hidden` by `meeting::lines`. |
| Data folder | Where Myna keeps `myna.sqlite`: `~/Library/Application Support/Myna`, or `Myna Dev` for a dev build. |
| App's binary | The file `Myna.app/Contents/MacOS/myna` that is running, from `std::env::current_exe()` with symlinks resolved. |
| Meeting line | The line that names a meeting in an answer: `#id · title · start · length · app · speakers`. |
| Skill | An Agent Skill: a folder with a `SKILL.md` that an agent loads when its description fits the task. Myna's is named `myna` and teaches the CLI. |
| Skills folder | Where an agent looks for the user's skills: `~/.agents/skills` for Codex, OpenCode and Pi, `~/.claude/skills` for Claude Code. |
| Skill setup | `myna skill setup`: the CLI's setup action that writes `myna/SKILL.md` into the skills folders. Not an ability. |
| Found (an agent) | Its config folder exists on this Mac: `~/.claude` for Claude Code, or the folder `CLAUDE_CONFIG_DIR` names. |
| Fixture | A data folder a test makes in a temporary place. |
| Summary | As in [`GLOSSARY.md`](../../../GLOSSARY.md). Here: the version the user has on show. |
