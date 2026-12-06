---
id: 472
title: "Agents drive Myna: MCP, CLI and a skill"
issue: https://github.com/dhruvsaxena1998/myna/issues/472
created: 2026-12-07
---

## Summary

A coding agent gets three polished ways to read the user's meetings: the MCP server set up with one click, a `myna` command with a skill that teaches it, and `myna://` links in every answer that open the meeting in Myna. The MCP tools and the CLI commands come from one list, so they have the same abilities and the same text.
Out: any write by an agent, new tools, changes to Chat, an uninstall button, other agents than Claude Code and Codex.
Risk tier: high. The diff starts other programs (`claude mcp add`, `codex mcp add`) and registers a URL scheme in `Info.plist`.
53 criteria: 41 `[test]`, 10 `[reading]`, 2 `[screenshot]`.
Nine questions are open ([questions.md](questions.md)). One is blocking: Q30, a split into three jobs. The spec is written on the recommended options of the other eight (Q11 to Q15, Q27 to Q29).

## Problem

About two in three Myna users already work in a coding agent ([Q1](questions.md)). Such an agent can search every meeting at once and combine meetings with other tools, which Chat cannot. Today that path is rough in three places:

- **Setup is by hand.** Settings has one "How to connect" button that opens a guide on GitHub. The user copies a command for Claude Code, or edits `~/.codex/config.toml` for Codex.
- **MCP is the only way in.** A person in a terminal, a script, or an agent with no MCP support cannot ask Myna anything. #250 left the CLI for later.
- **An answer is a dead end.** The agent says "Priya asked this at 00:41:12", and the user must open Myna, find the meeting and scroll to the line.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- **One list of abilities.** Myna has four abilities: list meetings, search meetings, get a transcript, get a summary. Each is an MCP tool and a CLI command with the same arguments and the same text ([Q5](questions.md), [Q8](questions.md)). An ability added later is added to the list, and both sides get it.
- **The `myna` command.** `myna list`, `myna search <words>`, `myna transcript <id>` and `myna summary <id>` print what the MCP tools return ([Q11](questions.md)). `--json` prints the same data as one JSON object ([Q8](questions.md), [Q12](questions.md)). `myna help` lists the commands. The CLI works with Myna closed, reads only, and refuses while the Settings switch is off, with the same sentence as the MCP server ([Q7](questions.md)).
- **`myna` with no argument opens the app, and `myna mcp` starts the MCP server**, both as today.
- **Links back into Myna.** Each meeting in an answer carries `myna://meeting/<id>`, and each search hit in a transcript carries `myna://meeting/<id>?t=hh:mm:ss`. Opening a link brings Myna to the front on that meeting, with the transcript at that line ([Q4](questions.md), [Q13](questions.md)). It starts Myna when it is closed.
- **One-click MCP setup.** In **Settings › Meeting notes › Your coding agents**, "Add to Claude Code" and "Add to Codex" each run that agent's own `mcp add` command, for every project of the user ([Q10](questions.md)). A button shows only when its agent is installed. "How to connect" stays for everyone else ([Q14](questions.md)).
- **One-click CLI install.** A button in the same section links `~/.local/bin/myna` to the app's binary and writes the Myna skill into the skills folder of each installed agent: `~/.claude/skills/myna/` for Claude Code, `~/.agents/skills/myna/` for Codex ([Q6](questions.md), [Q9](questions.md)). The skill tells the agent to use the app's full path when `myna` is not found.
- **Setup can be run again.** It replaces what Myna made before and leaves everything else alone ([Q15](questions.md)). Setup never turns the switch on: reading stays off until the user turns it on.
- The guide `docs/connect-your-agent.md`, `README.md` and the wiki page say all of this.

## Must never happen

- **An agent changes Myna's data.** The CLI and the MCP server open the database read-only, and a `myna://` link only shows a page ([Q3](questions.md)). Criteria: AC5, AC17, AC26.
- **A left-out line leaves Myna.** No text answer, JSON answer or search hit holds a line the user left out of their notes. Criterion: AC16.
- **The CLI answers while the switch is off.** Otherwise an agent gets around the switch by using the CLI ([Q7](questions.md)). Criterion: AC9.
- **One side has an ability the other lacks.** ([Q5](questions.md)) Criteria: AC1 to AC4.
- **Myna edits an agent's config file, or writes outside its two names.** Setup runs the agent's own command. It writes only the symlink `~/.local/bin/myna` and the file `myna/SKILL.md` in a skills folder, and it never replaces a `~/.local/bin/myna` that is a regular file or a folder ([Q10](questions.md), [Q15](questions.md), [Q21](questions.md)). Criteria: AC36, AC39, AC41.
- **Chat changes.** The text Chat's model gets holds no `myna://` link ([Q2](questions.md)). Criterion: AC28.
- **An agent that is already set up stops working, or the app stops opening.** `myna mcp` and a start with no argument behave as before. Criteria: AC12, AC46.
- **Stored data changes.** The job adds no migration, no settings key and no saved type (`AGENTS.md`, *Compatibility*). Criterion: AC47.

## Acceptance criteria

The fixture named in several rows is a data folder made by the tests, with the switch on unless the row says otherwise. A test never reads the real data folder or the real home folder.

### One list of abilities

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | The names of the MCP tools that `tools/list` returns are the tool names of the abilities list, in its order: `list_meetings`, `search_meetings`, `get_transcript`, `get_summary`. The commands that `myna help` prints are the command names of the same list, in the same order: `list`, `search`, `transcript`, `summary`. A test compares each side with the list, so it fails when an ability is on one side only. |
| AC2 | [test] | For each ability, the properties of its MCP tool's input schema and the arguments its CLI command accepts have the same names, and the same ones are required. |
| AC3 | [test] | Given a fixture with a finished meeting that has lines and a summary, for each of the four abilities the text the CLI prints on stdout equals the text of the MCP tool's answer for the same arguments, apart from one line end the CLI adds at the end. |
| AC4 | [reading] | `mcp.rs` and the CLI's code hold no ability of their own. Each takes the names, descriptions and arguments from the abilities list, and each gets its answer from the one function that runs an ability by its name. |
| AC5 | [test] | Every MCP tool has `readOnlyHint: true`, and the required arguments are as before: none for `list_meetings`, `query` for `search_meetings`, `id` for `get_transcript` and `get_summary`. |

### The CLI

| AC | Check | Criterion |
|---|---|---|
| AC6 | [test] | Given a fixture with three meetings, `myna list --limit 2` prints two meeting lines on stdout, prints nothing on stderr and exits with code 0. |
| AC7 | [test] | Given a fixture where one line holds "reservations" and another holds "schema", `myna search reservations schema` prints a hit for each of the two lines, and its stdout equals the text of `search_meetings` with the query `reservations schema`, apart from the line end of AC3: the words after `search` are one query. |
| AC8 | [test] | `myna transcript 1 --from 00:00:01 --to 00:01:00 --original` prints the lines of meeting 1 that start in that range, with the text as heard before cleanup. |
| AC9 | [test] | Given a fixture with the switch off, each of the four commands exits with code 1 and prints `Reading meetings is turned off in Myna › Settings › Meeting notes.` on stderr, and stdout is empty. With `--json`, stdout holds only the error object of AC15. In both cases no meeting title and no transcript line is printed. |
| AC10 | [test] | An error prints one sentence on stderr, leaves stdout empty and exits with code 1. No data folder: `Myna's data isn't on this Mac at <path>.` `myna transcript 99` with no meeting 99: `There's no meeting #99.` `myna transcript 1 --from soon`: `"soon" isn't a time like 00:41:12.` `myna summary` with no id: `Which meeting? Give its id.` |
| AC11 | [test] | `myna help` and `myna --help` print every command of the abilities list with its arguments and its description, and `--json`, on stdout, and exit with code 0. Neither needs a data folder, and neither checks the switch. |
| AC12 | [test] | The function that reads the arguments gives: no argument, the app; a first argument that starts with `-` and is not `--help`, the app; `mcp`, the MCP server; `help` or `--help`, the help of AC11; a command of the list, the CLI. A first word that is none of these, such as `lst`, prints `myna has no command "lst". Run: myna help` on stderr and exits with code 2, and the app does not start. |
| AC13 | [test] | `myna list --json` prints one JSON object on stdout: `meetings`, a list with one entry per meeting line of the text answer, in the same order. Each entry has `id`, `title`, `started`, `duration_ms`, `app`, `speakers`, `state` and `link`, with `null` for a value the meeting does not have. `started` is local time as `YYYY-MM-DD HH:MM`. `state` is `done`, `failed`, or `writing` for every other state, the three cases the meeting line tells apart. When the text answer is `No meetings found.`, `meetings` is an empty list. |
| AC14 | [test] | `--json` on the other three commands prints one JSON object each. `search`: `hits`, each with `meeting`, `title`, `date`, `where` (`line`, `summary` or `title`), `speaker`, `time`, `snippet` and `link`. `transcript`: `meeting`, `lines` (each with `speaker`, `time`, `text`) and `more_from`, which is the time to carry on from when the answer was cut at the 40,000 characters, else `null`. `summary`: `meeting`, `template`, `created` and `text`, the last three `null` when the meeting has no summary. `time` and `more_from` are `hh:mm:ss`, and `date` and `created` are local time as the text shows them. When nothing is found, `hits` is an empty list; when nothing was said in the range, `lines` is an empty list. |
| AC15 | [test] | With `--json`, an error prints `{"error": "<the sentence>"}` on stdout, where the sentence is the one the text form prints, and exits with code 1. |
| AC16 | [test] | Given a fixture where meeting 1 has a line said while muted that the user did not include, with the word "password" only in that line: `myna transcript 1`, `myna transcript 1 --original` and `myna search password`, each with and without `--json`, print nothing of that line. |
| AC17 | [reading] | The CLI opens the database with `SQLITE_OPEN_READ_ONLY`, as the MCP server does. It starts no window and no Tauri runtime, and it writes no file. |
| AC52 | [test] | A wrong argument prints one sentence on stderr, leaves stdout empty and exits with code 1, and no ability runs. `myna list --colour`: the sentence names `--colour`. `myna transcript 1 --from` (an option with no value): the sentence names `--from`. `myna list --limit many` and `myna transcript first` (not a whole number): the sentence names `many`, and `first`. `myna search` with no words: `Search for some words.` |

### Links back into Myna

| AC | Check | Criterion |
|---|---|---|
| AC18 | [test] | Each meeting line ends with ` · myna://meeting/<id>` for its meeting: every line of the `list` answer, and the first line of the `transcript` and `summary` answers. |
| AC19 | [test] | In the `search` answer, each hit has a third line that holds two spaces and its link. A hit in a transcript line said at 00:41:12 in meeting 1 has `myna://meeting/1?t=00:41:12`. A hit in the summary or the title has `myna://meeting/1`. |
| AC20 | [test] | After its first line, the `transcript` answer holds no `myna://`. |
| AC21 | [test] | The MCP server's instructions and the skill's text both say that `myna://meeting/<id>?t=hh:mm:ss` links to a moment of a meeting. |
| AC22 | [test] | The function that reads a link gives: `myna://meeting/2?t=00:41:12`, meeting 2 at 2,472,000 ms; `myna://meeting/2`, meeting 2 with no time; `myna://meeting/2?t=soon`, meeting 2 with no time; `myna://meeting/x`, `myna://other/2`, `myna://meeting/2/delete` and `https://example.com/meeting/2`, nothing. |
| AC23 | [test] | Given the main window with meeting 2 in its list, when it receives the link for meeting 2 at 00:41:12, then the page of meeting 2 shows, the transcript panel is open, and the focus is where a click on `[00:41:12]` in the Summary puts it today: on the first line of the transcript row that holds the first line starting at or after 00:41:12. A time after the last line puts the focus in the last row. With no time, or when the meeting has no transcript rows, the page of meeting 2 shows as the pill's "Open" shows it. |
| AC24 | [test] | Given the main window, when it receives the link for meeting 9 and there is no meeting 9, then the Meetings list shows with the sentence the main window already has for a meeting that is gone: `That meeting isn't there anymore.` |
| AC25 | [test] | Given a link that arrived before the main window was ready (Myna was started by the link), when the main window is ready, then it opens that link once. A later reload of the window does not open it again. |
| AC26 | [reading] | `src-tauri/Info.plist` registers the URL scheme `myna` and no other scheme. The code that handles an opened link reads it with the function of AC22, opens the main window and tells it the meeting and the time. It calls nothing that writes to the database or to a file. |
| AC27 | [screenshot] | In a bundled build with Myna not running and a finished meeting in its data folder: after `open -a <the built Myna.app> "myna://meeting/<id>?t=<a time inside the meeting>"`, that build of Myna is running and its main window shows that meeting with the transcript panel open at that time. |
| AC28 | [test] | The text that `chat.rs` gives Chat's model (the search result, the transcript range and the summary header) holds no `myna://`. |

### One-click MCP setup

The tests of this group and the next use a temporary home folder and a fake in place of starting a program: the fake records each command and returns a result the test set.

| AC | Check | Criterion |
|---|---|---|
| AC29 | [test] | "Add to Claude Code" with Claude Code at `<claude>` and the app's binary at `<exe>` runs exactly two commands, in this order: `<claude> mcp remove myna --scope user`, then `<claude> mcp add --transport stdio --scope user myna -- <exe> mcp`. |
| AC30 | [test] | "Add to Codex" with Codex at `<codex>` runs exactly two commands, in this order: `<codex> mcp remove myna`, then `<codex> mcp add myna -- <exe> mcp`. |
| AC31 | [test] | When `mcp remove` exits with an error (there was no entry yet) and `mcp add` exits with code 0, the setup reports success. |
| AC32 | [test] | When `mcp add` exits with an error, the setup returns an error that names the agent and holds the last non-empty line the command printed on stderr. When either command has not ended after 30 s, it is stopped, the error says that the agent did not answer, and a `mcp add` that has not started yet is not run. |
| AC33 | [test] | An agent counts as installed only when its binary (`claude`, `codex`) is found as a file. Given a home folder with `~/.claude/` and `~/.codex/` and no binary, neither agent is installed. |
| AC34 | [test] | In Settings › Meeting notes › Your coding agents: with both agents installed, the buttons "Add to Claude Code" and "Add to Codex" show. With only Codex installed, only "Add to Codex" shows. With neither, no such button shows. "How to connect" shows in all three cases and opens the guide. |
| AC53 | [test] | In the same section, the switch and "How to connect" show before Myna has finished looking for the agents. Until then, and when the look-up fails, the rows "Connect over MCP" and "Install the `myna` command" do not show; a failure shows in the section's status line. Once it has finished, the install row shows, and "Connect over MCP" shows only when at least one agent is installed. |
| AC35 | [test] | In the same section: after a click on "Add to Claude Code" that succeeds, the row says `Added to Claude Code.` After one that fails, the section's status line shows the error and the button can be pressed again. |
| AC36 | [reading] | No code of the job opens, reads or writes `~/.claude.json`, `~/.codex/config.toml` or any other config file of an agent. The only way the job changes an agent's MCP servers is the two commands of AC29 and AC30. |
| AC37 | [screenshot] | The section "Your coding agents", in the light and the dark theme, in two states: both agents installed with the `myna` command installed, and neither agent installed with the command not installed. |

### The `myna` command and the skill

| AC | Check | Criterion |
|---|---|---|
| AC38 | [test] | Given a home folder with no `.local/`, the install creates `~/.local/bin/` and makes `~/.local/bin/myna` a symlink to the app's binary. |
| AC39 | [test] | Given `~/.local/bin/myna` is a symlink to any path, the install replaces it with a symlink to the app's binary. Given it is a regular file or a folder, the install returns `~/.local/bin/myna is already there and isn't Myna's link. Move it, then try again.`, the file's bytes or the folder's contents are unchanged, and no skill is written. |
| AC40 | [test] | With Claude Code installed, the install writes `~/.claude/skills/myna/SKILL.md`. With Codex installed, it writes `~/.agents/skills/myna/SKILL.md`. For an agent that is not installed, its skills folder is not created and not written. |
| AC41 | [test] | Given `~/.agents/skills/rex/SKILL.md` and `~/.agents/skills/myna/notes.txt` exist, after the install both are there with the same bytes. |
| AC42 | [test] | The `SKILL.md` the install writes starts with `---` on its first line. Its frontmatter has `name: myna` and a `description` of 1 to 1,024 characters with no `<` and no `>`. Its text names every command of the abilities list, says to run `myna help`, holds the full path of the app's binary, in quotes, as the command to use when `myna` is not found, and says never to run `myna` with no command, because that starts the app. |
| AC43 | [test] | With neither agent installed, the install makes the link, writes no skill, and its result says that no skill was installed because neither Claude Code nor Codex is on this Mac. |
| AC44 | [test] | In Settings: when `~/.local/bin/myna` is a symlink to the running app's binary, the row says `Installed` and its button reads "Install again". When the link is missing or points elsewhere, the button reads "Install". After a click that succeeds, the row names what was done: the link, and each agent that got the skill. |
| AC45 | [test] | Given `~/.local` is a regular file, so the folder cannot be made, the install returns an error that names `~/.local/bin`, and writes no skill. |

### What stays as it is

| AC | Check | Criterion |
|---|---|---|
| AC46 | [reading] | `main.rs` starts the MCP server for the first argument `mcp` and nothing of the app, as before. The server's name (`myna`), its four tool names and their argument names are unchanged, so an agent set up before the job keeps working. |
| AC47 | [reading] | The diff adds no migration and no settings key, and no type that is saved gains or loses a field. The `migrations_only_add` test is not edited and passes. Whether the command or an agent is set up is worked out from the files each time, and stored nowhere. |
| AC48 | [reading] | The CLI finds the data folder with the same function as the MCP server: `MYNA_DIR` when set, else `Myna Dev` in a debug build and `Myna` otherwise. |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC49 | [reading] | `docs/connect-your-agent.md` describes the two buttons, the `myna` command with its four commands and `--json`, the skill and where it is installed, the `myna://` links, and running setup again after the app moved. It says to move Myna into Applications before setup, and that a `myna` entry added by hand for one project in Claude Code is not changed by the button. Its line for Claude Code has `--scope user`, its Codex section gives `codex mcp add myna -- <path> mcp`, and its table of abilities gives the tool name and the command name of each. |
| AC50 | [reading] | `README.md` says, under *What works today*, that coding agents can read meetings over MCP or with the `myna` command, with one-click setup in Settings. |
| AC51 | [reading] | `docs/wiki/product/stories/10-ai-providers.md` has the entries that [`context.md`, *Wiki pages*](context.md#wiki-pages) names, in the page format, each with a link to its source. |

## Out of scope

- **Writes by an agent** (rename, tag, regenerate a summary) and any tool that changes Myna ([Q3](questions.md)).
- **More tools** (speakers, action items, folders, screenshots) and tighter answers: later jobs ([Q4](questions.md)).
- **Chat.** It stays as built. Its remaining plan is #252 ([Q2](questions.md)).
- **Agents other than Claude Code and Codex**, for the buttons and for the skill ([Q9](questions.md)). They use the guide.
- **A Claude Code plugin.** The skill is a plain Agent Skill file ([Q5](questions.md)).
- **A link into `/usr/local/bin`**, or anything that needs an admin password ([Q6](questions.md)).
- **Editing an agent's config file** ([Q10](questions.md)).
- **An uninstall button**, and showing whether an agent already has the `myna` MCP server ([Q15](questions.md)).
- **Keeping setup fresh without the user.** When the app moves, the link, the skill's fallback path and the agents' MCP entries hold the old path until the user runs setup again. Myna does not rewrite them on launch.
- **Structured content from the MCP tools.** They return text, as today ([Q12](questions.md)).
- **A link on every transcript line** ([Q13](questions.md)).
- **Entries from a setup by hand.** The old guide's `claude mcp add myna` made an entry for one project. The button adds one for every project and cannot reach the other: Claude Code keeps it per project folder ([Q26](questions.md)).
- **An older Myna behind the link.** A user who goes back to a build from before this job keeps the link and the skill, but that build has no CLI: `myna list` starts the app there. Updating fixes it ([Q26](questions.md)).
- **One running Myna.** `myna` with no command starts the app's binary as today, also when Myna is already running. The skill tells an agent not to run it ([Q28](questions.md)).
- **A check of where the app is.** Setup writes the path the app runs from, also when that is a disk image ([Q29](questions.md)).
- **Adding `~/.local/bin` to the user's PATH.** The skill's fallback path covers a shell that lacks it ([Q6](questions.md)).

## Risk

Tier: **high**. Rows of [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md) the change will likely touch:

- **Agent sandbox (high):** the setup starts `claude` and `codex` with `Command::new`, outside Seatbelt, and it reuses the search for an agent's binary in `agent.rs`.
- **Permissions & signing (high):** `src-tauri/Info.plist` gains the `myna` URL scheme.
- **Concurrency (high):** the waiting link is app state behind a lock, the setup commands run off the UI thread, the runner waits on a child process with a time limit as `spawn` in `agent.rs` does, and the lock around the MCP server's reader moves with `Server::answer`.
- **IPC (medium):** new `#[tauri::command]`s for the setup and its status, and a new event that carries a link to the main window.
- The diff touches `.svelte` files, so the panel adds **ui** and **ux**.

Not touched: *Stored data* (AC47), *Names a build looks up* (the data folder path is read, not changed), *User data loss* (no meeting, transcript or recording is written, moved or deleted).
