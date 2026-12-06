# Context

- [Issue #472](https://github.com/dhruvsaxena1998/myna/issues/472): the job. It names the three parts: MCP polish, a CLI and a skill.
- [`questions.md`](questions.md): the authority. Q3 keeps agents read-only. Q4 limits the MCP polish to one-click setup and links. Q5 makes the MCP tools and the CLI one set of abilities. Q6 gives the link in `~/.local/bin` and the skill's fallback. Q7 puts the CLI under the same switch. Q8 gives text by default and `--json`. Q9 names the two agents. Q10 makes setup run the agent's own command. Q11 to Q15 and Q27 to Q29 are open and non-blocking: the spec is written on their recommended options. Q16 to Q26 are fixes from the check of the pack. Q30, a split into three jobs, is open and blocking.
- [`research/agent-skills-and-mcp-setup.md`](research/agent-skills-and-mcp-setup.md): the facts about the agents. Claude Code reads `~/.claude/skills`, Codex reads `~/.agents/skills`, and that folder holds other tools' skills too. `claude mcp add` needs `--scope user`. Codex needs `name` and `description` in the frontmatter. Neither agent documents `mcp add` on a name that exists, so setup removes first. A folder such as `~/.claude` does not prove the CLI is installed.
- [Issue #250](https://github.com/dhruvsaxena1998/myna/issues/250): the spec of `myna mcp`. Its decisions still hold: the app's binary is the server, strictly read-only, the switch checked on every call, left-out lines never leave, four tools with `readOnlyHint`, one query layer. It left the CLI and one-click setup for later.
- [ADR 0002](../../adr/0002-agents-as-ai-provider.md): Myna detects an agent's binary and never asks for or stores its credentials. The setup keeps to this: it runs the agent's own command and holds nothing.
- [ADR 0003](../../adr/0003-agents-under-seatbelt.md): every Agent run is sandboxed. The `mcp add` commands are no Agent run (no model, no transcript goes in), and they must write the agent's config, so they run outside the sandbox. The trial's *Agent sandbox* row still matches.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys and stored types only gain fields. The job needs none: the switch is the existing key `meeting_agents_read`, and setup's state is read from the files. *Tests*: Rust tests run with a time limit. *Shipping*: `README.md` and the wiki page change in the same commit.
- [`src-tauri/src/mcp.rs`](../../../src-tauri/src/mcp.rs): `tools()` (line 46) holds the four tools and their descriptions, `Server::answer` (line 87) opens the database read-only, checks the switch and dispatches by name, `data_dir` (line 20) finds the data folder, `HOW` (line 15) is the server's instructions. Its tests (line 151) show how to test with a temporary data folder.
- [`src-tauri/src/agent_read.rs`](../../../src-tauri/src/agent_read.rs): the readers `list`, `transcript`, `summary` and `Index::search`, the switch check `allowed`, the key `ON`, the limit `CAP`, and `hms` and `parse_hms` for times. `heading` (line 73) writes the meeting line that gains the link. Lines the user left out are dropped with `!l.hidden`.
- [`src-tauri/src/chat.rs`](../../../src-tauri/src/chat.rs), lines 127 to 239: Chat calls `lookup`, `transcript` and `summary` of `agent_read.rs`. Its text must not change.
- [`src-tauri/src/main.rs`](../../../src-tauri/src/main.rs): the `mcp` argument, checked before `myna_lib::run()`. The CLI joins it here.
- [`src-tauri/src/agent.rs`](../../../src-tauri/src/agent.rs): `locate` (line 150) finds `claude` and `codex` through a login shell and a list of known folders, and `spawn` (line 184) runs a command with a time limit. The setup reuses both.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): `agents_read_get` and `agents_read_set` (line 1487) are the switch's commands, `meeting_open` (line 1208) opens the main window on a meeting through the `meeting-open` event, `open_main` (line 1610), and the `.run` closure with `RunEvent::Reopen` (line 1837), where an opened link arrives as `RunEvent::Opened` (Q16).
- [`src-tauri/Info.plist`](../../../src-tauri/Info.plist): holds the two usage descriptions today. It gains the URL scheme.
- [`src/lib/AgentsRead.svelte`](../../../src/lib/AgentsRead.svelte): the section "Your coding agents" with the switch and the "How to connect" button. Shown by `MeetingNotes.svelte` (line 104).
- [`src/lib/Meeting.svelte`](../../../src/lib/Meeting.svelte): `jump` (line 212) opens the transcript at the first line at or after a time, for a `[hh:mm:ss]` in the Summary and in Chat's answers. A link with a time does the same. It puts the focus on the first line of the row that holds that line, not on the line itself.
- [`src/routes/main/+page.svelte`](../../../src/routes/main/+page.svelte), line 118: the main window listens for `meeting-open` and calls `openMeeting`.
- [`tests/meeting.spec.ts`](../../../tests/meeting.spec.ts), line 545: the UI test of the section today. It asserts that the setup steps are not rows in Settings, so it changes with the job.
- [`docs/connect-your-agent.md`](../../connect-your-agent.md): the guide the "How to connect" button opens.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows *Agent sandbox*, *Permissions & signing* and *Concurrency* match, so the tier is high.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md), *Gate*: the checks of a build round.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the feature page.
- [`GLOSSARY.md`](../../../GLOSSARY.md): *Agent*, *Summary* and *Transcript tools* are used as defined there. Note that an *Agent* there is a CLI that Myna runs for its own work. In this job the agent is the user's, and it calls Myna. The job adds no term.

## Wiki pages

The issue has no milestone. The MCP server for the user's agents (milestone "Meetings for your agents (MCP)") is recorded on the feature page below, so the job's changes go there.

- `docs/wiki/product/stories/10-ai-providers.md`: under *How it works today*, the `myna` command with the same four abilities as the MCP tools and `--json`, the "Add to Claude Code" and "Add to Codex" buttons, the install of the command and the skill, and the `myna://` links that open a meeting at a line; under *Requirements*, the CLI refuses while the switch is off, the two ways in come from one list, and setup never edits an agent's config file; under *Decisions*, Q3 (read-only), Q5 (one set of abilities), Q6 (the link in `~/.local/bin`) and Q10 (the agent's own command)

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Agent | A coding-agent CLI the user runs themselves, here Claude Code or Codex, that asks Myna about meetings. In [`GLOSSARY.md`](../../../GLOSSARY.md) the same CLIs are *Agents* when Myna runs them as an AI provider. This job never runs one for model work. |
| Ability | One thing an agent can ask Myna for: list meetings, search meetings, get a transcript, get a summary. |
| Abilities list | The one list in the code that names each ability's MCP tool, CLI command, description and arguments. |
| MCP server | `myna mcp`: the app's binary started by an agent, answering over stdio with no window (#250). |
| Tool | An ability as the MCP server offers it: `list_meetings`, `search_meetings`, `get_transcript`, `get_summary`. |
| CLI | The same binary run with a command in a terminal: `myna list`, `myna search`, `myna transcript`, `myna summary`, `myna help`. |
| Way in | The MCP server or the CLI. |
| The switch | "Let your coding agents read your meetings" in Settings › Meeting notes › Your coding agents: the setting `meeting_agents_read`, off until the user turns it on. |
| Left-out line | A transcript line the user's notes do not keep: said while muted, or the call heard back through the speakers, and not included by the user. Marked `hidden` by `meeting::lines`. |
| Data folder | Where Myna keeps `myna.sqlite`: `~/Library/Application Support/Myna`, or `Myna Dev` for a dev build. |
| App's binary | The file `Myna.app/Contents/MacOS/myna` of the running app, from `std::env::current_exe()`. |
| Link | A `myna://meeting/<id>` URL, with `?t=hh:mm:ss` for a moment. Opening it shows that meeting in Myna. |
| Meeting line | The line that names a meeting in an answer: `#id · title · start · length · app · speakers`. |
| Skill | An Agent Skill: a folder with a `SKILL.md` that an agent loads when its description fits the task. Myna's is named `myna` and teaches the CLI. |
| Skills folder | Where an agent looks for the user's skills: `~/.claude/skills` for Claude Code, `~/.agents/skills` for Codex. |
| Setup | What the Settings buttons do: add the MCP server to an agent, or install the command and the skill. |
| Installed (an agent) | Its binary, `claude` or `codex`, is found as a file on this Mac. |
| Guide | `docs/connect-your-agent.md`, opened by "How to connect". |
| Fixture | A data folder a test makes in a temporary place. |
| Summary | As in [`GLOSSARY.md`](../../../GLOSSARY.md). Here: the version the user has on show. |
