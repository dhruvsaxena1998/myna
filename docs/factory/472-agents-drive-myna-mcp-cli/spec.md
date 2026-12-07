---
id: 472
title: "Agents drive Myna: MCP, CLI and a skill"
issue: https://github.com/dhruvsaxena1998/myna/issues/472
created: 2026-12-07
---

## Summary

A coding agent gets a second way to read the user's meetings: the `myna` command (`list`, `search`, `transcript`, `summary`, `help`, with `--json`), built from the same list as the MCP tools, and `myna skill setup`, which installs a skill that teaches an agent the command.
Out: `myna://` links (#474), the Settings button that puts `myna` on the PATH and the guide's CLI section (#475), one-click MCP setup (dropped, [Q31](questions.md)), any write by an agent, new tools, Chat.
Risk tier: medium, raised by the owner (Q37); low by the table, on two rules the design sets.
38 criteria: 28 `[test]`, 10 `[reading]`.
No question is open: the owner took the recommended options of Q35 and Q37 ([questions.md](questions.md)).

## Problem

About two in three Myna users already work in a coding agent ([Q1](questions.md)). Today the MCP server is the only way such an agent, or anything else, can ask Myna about meetings:

- **No command.** A person in a terminal, a script, or an agent with no MCP support cannot ask Myna anything. #250 left the CLI for later.
- **Nothing teaches an agent.** An agent that could run a command does not know that Myna has one, or when to use it.
- **Two ways in can drift.** Once a CLI exists beside the MCP tools, a tool added to one side can be forgotten on the other ([Q5](questions.md)).

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- **One list of abilities.** Myna has four abilities: list meetings, search meetings, get a transcript, get a summary. Each is an MCP tool and a CLI command with the same arguments and the same text ([Q5](questions.md), [Q8](questions.md)). An ability added later is added to the list, and both sides get it. A test fails when one side has an ability the other lacks.
- **The `myna` command.** `myna list`, `myna search <words>`, `myna transcript <id>` and `myna summary <id>` print what the MCP tools return ([Q11](questions.md)). `--json` prints the same data as one JSON object ([Q8](questions.md), [Q12](questions.md)). `myna help` lists the commands. The CLI works with Myna closed, reads only, and refuses while the Settings switch is off, with the same sentence as the MCP server ([Q7](questions.md)).
- **`myna skill setup`.** It writes the Myna skill to `~/.agents/skills/myna/SKILL.md` every time, and to `~/.claude/skills/myna/SKILL.md` when Claude Code is found ([Q33](questions.md)). It writes only `myna/SKILL.md`, deletes nothing, and can be run again ([Q15](questions.md)). The skill teaches the CLI. Codex, OpenCode and Pi read `~/.agents/skills`, so the command writes no folder of Pi's own ([Q33](questions.md)) and none for Hermes ([Q34](questions.md)).
- **`skill setup` is not an ability.** It is a setup action of the CLI: it reads no meeting, the MCP server has no tool for it, and the rule that both sides have the same abilities does not cover it ([Q32](questions.md)).
- **`myna` with no command opens the app, and `myna mcp` starts the MCP server**, both as today ([Q28](questions.md)).
- **`myna` is not on the PATH yet.** Until #475, the user runs the command by the app's full path: `/Applications/Myna.app/Contents/MacOS/myna skill setup`. The skill gives an agent that path for when the shell does not find `myna`.
- `README.md` and the wiki page say all of this.

## Must never happen

- **An agent changes Myna's data.** The CLI and the MCP server open the database read-only ([Q3](questions.md)). Criteria: AC6, AC18.
- **A left-out line leaves Myna.** No text answer, JSON answer or search hit holds a line the user left out of their notes. Criterion: AC17.
- **The CLI answers while the switch is off.** Otherwise an agent gets around the switch by using the CLI ([Q7](questions.md)). Criterion: AC10.
- **One side has an ability the other lacks.** ([Q5](questions.md)) Criteria: AC1 to AC5.
- **`myna skill setup` writes anything but `myna/SKILL.md` in `~/.agents/skills` or Claude Code's skills folder, or deletes anything.** ([Q15](questions.md), [Q33](questions.md), [Q34](questions.md)) Criteria: AC20 to AC23, AC30.
- **Myna starts an agent's binary.** There is no one-click MCP setup, so the job runs no `claude`, `codex` or `pi` ([Q31](questions.md)). Criteria: AC30, AC35.
- **An agent that is already set up stops working, the app stops opening, or Chat's text changes.** `myna mcp` and a start with no argument behave as before ([Q2](questions.md), [Q28](questions.md)). Criteria: AC13, AC31, AC34.
- **Stored data changes.** The job adds no migration, no settings key and no saved type (`AGENTS.md`, *Compatibility*). Criterion: AC32.

## Acceptance criteria

The fixture named in several rows is a data folder made by the tests, with the switch on unless the row says otherwise. A test never reads the real data folder or the real home folder, and none sets an environment variable.

### One list of abilities

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | The names of the MCP tools that `tools/list` returns are the tool names of the abilities list, in its order: `list_meetings`, `search_meetings`, `get_transcript`, `get_summary`. The ability commands that `myna help` prints are the command names of the same list, in the same order: `list`, `search`, `transcript`, `summary`. A test compares each side with the list, so it fails when an ability is on one side only. |
| AC2 | [test] | For each ability, the properties of its MCP tool's input schema and the arguments its CLI command accepts have the same names, and the same ones are required. |
| AC3 | [test] | Given a fixture with a finished meeting that has lines and a summary, for each of the four abilities the text the CLI prints on stdout equals the text of the MCP tool's answer for the same arguments, apart from one line end the CLI adds at the end. |
| AC4 | [reading] | `mcp.rs` and the CLI's code hold no ability of their own. Each takes the names, descriptions and arguments from the abilities list, and each gets its answer from the one function that runs an ability by its name. |
| AC5 | [test] | The abilities list has exactly four entries. `help`, `skill` and `mcp` are not entries, the MCP server has no tool for any of them, and the one function that runs an ability answers `Myna has no tool called skill.` for the name `skill`. |
| AC6 | [test] | Every MCP tool has `readOnlyHint: true`, and the required arguments are as before: none for `list_meetings`, `query` for `search_meetings`, `id` for `get_transcript` and `get_summary`. |

### The CLI

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | Given a fixture with three meetings, `myna list --limit 2` prints two meeting lines on stdout, prints nothing on stderr and exits with code 0. |
| AC8 | [test] | Given a fixture where one line holds "reservations" and another holds "schema", `myna search reservations schema` prints a hit for each of the two lines, and its stdout equals the text of `search_meetings` with the query `reservations schema`, apart from the line end of AC3: the words after `search` are one query. |
| AC9 | [test] | `myna transcript 1 --from 00:00:01 --to 00:01:00 --original` prints the lines of meeting 1 that start in that range, with the text as heard before cleanup. |
| AC10 | [test] | Given a fixture with the switch off, each of the four ability commands exits with code 1 and prints `Reading meetings is turned off in Myna › Settings › Meeting notes.` on stderr, and stdout is empty. With `--json`, stdout holds only the error object of AC16. In both cases no meeting title and no transcript line is printed. |
| AC11 | [test] | An error prints one sentence on stderr, leaves stdout empty and exits with code 1. No data folder: `Myna's data isn't on this Mac at <path>.` `myna transcript 99` with no meeting 99: `There's no meeting #99.` `myna transcript 1 --from soon`: `"soon" isn't a time like 00:41:12.` `myna summary` with no id: `Which meeting? Give its id.` |
| AC12 | [test] | `myna help` and `myna --help` print, on stdout, every command of the abilities list with its arguments and its description, then `--json`, then `skill setup` with one line on what it does, and exit with code 0. Neither needs a data folder, and neither checks the switch. |
| AC13 | [test] | The function that reads the arguments gives: no argument, the app; a first argument that starts with `-` and is not `--help`, the app; `mcp`, the MCP server; `help` or `--help`, the help of AC12; a command of the list, the CLI; `skill`, the skill command of AC20 to AC29. A first word that is none of these, such as `lst`, prints `myna has no command "lst". Run: myna help` on stderr and exits with code 2, and the app does not start. |
| AC14 | [test] | `myna list --json` prints one JSON object on stdout: `meetings`, a list with one entry per meeting line of the text answer, in the same order. Each entry has `id`, `title`, `started`, `duration_ms`, `app`, `speakers` and `state`, with `null` for a value the meeting does not have. `started` is local time as `YYYY-MM-DD HH:MM`. `state` is `done`, `failed`, or `writing` for every other state, the three cases the meeting line tells apart. When the text answer is `No meetings found.`, `meetings` is an empty list. |
| AC15 | [test] | `--json` on the other three commands prints one JSON object each. `search`: `hits`, each with `meeting`, `title`, `date`, `where` (`line`, `summary` or `title`), `speaker`, `time` and `snippet`. `transcript`: `meeting`, `lines` (each with `speaker`, `time`, `text`) and `more_from`, which is the time to carry on from when the answer was cut at the 40,000 characters, else `null`. `summary`: `meeting`, `template`, `created` and `text`, the last three `null` when the meeting has no summary. `meeting` in `transcript` and `summary` is an entry as in AC14. `time` and `more_from` are `hh:mm:ss`, and `date` and `created` are local time as the text shows them. When nothing is found, `hits` is an empty list; when nothing was said in the range, `lines` is an empty list. |
| AC16 | [test] | With `--json`, an error prints `{"error": "<the sentence>"}` on stdout, where the sentence is the one the text form prints, and exits with code 1. This holds for every error of AC10, AC11 and AC19: where those rows say stdout is empty, with `--json` stdout holds only this object. The "no command" error of AC13 has no JSON form. |
| AC17 | [test] | Given a fixture where meeting 1 has a line said while muted that the user did not include, with the word "password" only in that line: `myna transcript 1`, `myna transcript 1 --original` and `myna search password`, each with and without `--json`, print nothing of that line. |
| AC18 | [reading] | The four ability commands open the database with `SQLITE_OPEN_READ_ONLY`, as the MCP server does, and write no file. No command of the CLI starts a window or a Tauri runtime. |
| AC19 | [test] | A wrong argument prints one sentence on stderr, leaves stdout empty and exits with code 1, and no ability runs. `myna list --colour`: the sentence names `--colour`. `myna transcript 1 --from` (an option with no value): the sentence names `--from`. `myna list --limit many` and `myna transcript first` (not a whole number): the sentence names `many`, and `first`. `myna search` with no words: `Search for some words.` |
| AC38 | [test] | `--` ends the options of an ability command: every word after it is a word of the query or the positional argument, `--json` and `--<name>` words included, and `--json` before it still sets the format. `myna search -- the --json flag` and `myna search -- --force` print the same text as `search_meetings` with the queries `the --json flag` and `--force`, apart from the line end of AC3. `myna help` names the separator. Without `--`, AC19 holds as written ([Q41](questions.md)). |

### `myna skill setup`

The tests of this group call the command's function with a temporary home folder and a made-up path for the app's binary. AC27 to AC29, and the parts of AC21 and AC26 that [Q35](questions.md) names, are written on the recommended option of that open question.

| AC | Check | Criterion |
|---|---|---|
| AC20 | [test] | Given an empty home folder, `myna skill setup` creates `~/.agents/skills/myna/SKILL.md`, creates no other file and no folder outside that path, and exits with code 0. |
| AC21 | [test] | Given a home folder where `~/.claude/` exists, the command also writes `~/.claude/skills/myna/SKILL.md` with the same bytes as the one in `~/.agents`, and makes `~/.claude/skills/` when it is missing. Given no `~/.claude/`, it does not create `~/.claude/`. When the value of `CLAUDE_CONFIG_DIR` is given and that folder exists, the command writes `<that folder>/skills/myna/SKILL.md` in place of the one under `~/.claude`. When the value is given and that folder does not exist, Claude Code is not found: the command writes nothing for it, also when `~/.claude/` exists, and prints the "not found" line of AC26. |
| AC22 | [test] | Given a home folder where `~/.pi/agent/` and `~/.hermes/` exist, the command writes nothing under `~/.pi/` and nothing under `~/.hermes/`. ([Q33](questions.md), [Q34](questions.md)) |
| AC23 | [test] | Given `~/.agents/skills/rex/SKILL.md` and `~/.agents/skills/myna/notes.txt` exist, after the command both are there with the same bytes. |
| AC24 | [test] | Given `~/.agents/skills/myna/SKILL.md` exists with other text, after the command it holds the skill's text. A second run exits with code 0 and leaves the same bytes. |
| AC25 | [test] | The `SKILL.md` the command writes starts with `---` on its first line. Its frontmatter has `name: myna` and a `description` of 1 to 1,024 characters with no `<` and no `>`. Its text names every command of the abilities list, says to run `myna help`, holds the full path of the app's binary, in quotes, as the command to use when `myna` is not found, says never to run `myna` with no command because that starts the app, and says to ask the user to turn the switch on when the answer is the "turned off" sentence of AC10. It holds no `myna://`. |
| AC26 | [test] | On success the command prints one line on stdout per file it wrote, with the file's full path. When Claude Code is not found (AC21), it also prints a line that says Claude Code was not found on this Mac and its skill was not written. Stderr is empty. |
| AC27 | [test] | `myna skill setup` gives the same result with the switch off, and with no data folder at all: it exits with code 0 and writes the skill. It prints no meeting title and no transcript line. |
| AC28 | [test] | Given `~/.agents` is a regular file and `~/.claude/` exists, the command prints one sentence on stderr that names `~/.agents/skills/myna/SKILL.md`, still writes `~/.claude/skills/myna/SKILL.md`, leaves the bytes of the file `~/.agents` unchanged, and exits with code 1. |
| AC29 | [test] | `myna skill` with no next word, and `myna skill` followed by anything but exactly `setup` (such as `myna skill remove` or `myna skill setup --json`), prints `Run: myna skill setup` on stderr, writes no file and exits with code 2. |
| AC30 | [reading] | The code of `myna skill setup` creates folders and writes files named `SKILL.md` in a folder named `myna`, and nothing else. It calls no function that removes or renames a file or a folder, starts no program, and does not open the database. |

### What stays as it is

| AC | Check | Criterion |
|---|---|---|
| AC31 | [reading] | `main.rs` starts the MCP server for the first argument `mcp` and nothing of the app, as before. The server's name (`myna`), its instructions, its four tool names and their argument names and descriptions are unchanged, so an agent set up before the job keeps working. |
| AC32 | [reading] | The diff adds no migration and no settings key, and no type that is saved gains or loses a field. The `migrations_only_add` test is not edited and passes. Whether the skill is installed is stored nowhere. |
| AC33 | [reading] | The CLI finds the data folder with the same function as the MCP server: `MYNA_DIR` when set, else `Myna Dev` in a debug build and `Myna` otherwise. |
| AC34 | [reading] | The tests that `mcp.rs`, `agent_read.rs` and `chat.rs` had before the job pass, and the diff changes none of the texts they expect: the text of the four answers and the text Chat's model gets are as before. |
| AC35 | [reading] | The diff adds no `Command::new`, no `#[tauri::command]` and no event, and changes no `.svelte` file, `src-tauri/Info.plist`, `Entitlements.plist`, file under `capabilities/`, or `docs/connect-your-agent.md`. |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC36 | [reading] | `README.md` says, under *What works today*, that coding agents can read meetings over MCP or with the `myna` command, names the four commands and `--json`, and gives the line that installs the skill, with the app's full path: `/Applications/Myna.app/Contents/MacOS/myna skill setup`. It does not name Hermes among the agents the skill reaches ([Q34](questions.md)). *Planned* gains no entry from this job. |
| AC37 | [reading] | `docs/wiki/product/stories/10-ai-providers.md` has the entries that [`context.md`, *Wiki pages*](context.md#wiki-pages) names, in the page format, each with a link to its source. |

## Out of scope

- **`myna://` links** that open a meeting at a line, and the `link` fields of the JSON: #474 ([Q13](questions.md), [Q30](questions.md)).
- **The Settings "Install command-line tool" button**, which puts `myna` on the PATH at `~/.local/bin/myna`, and the CLI section of the guide `docs/connect-your-agent.md`: #475 ([Q6](questions.md), [Q30](questions.md)). Until then the command is run by the app's full path.
- **One-click MCP setup.** Dropped: Myna runs no `claude mcp add` and no `codex mcp add`, and Settings keeps "How to connect" as it is ([Q31](questions.md), [Q14](questions.md)).
- **Writes by an agent** (rename, tag, regenerate a summary) and any tool that changes Myna ([Q3](questions.md)).
- **More tools** (speakers, action items, folders, screenshots) and tighter answers: later jobs ([Q4](questions.md)).
- **Chat.** It stays as built. Its remaining plan is #252 ([Q2](questions.md)).
- **A Claude Code plugin.** The skill is a plain Agent Skill file ([Q5](questions.md)).
- **Removing the skill.** There is no `myna skill remove`, and setup deletes nothing ([Q15](questions.md)).
- **Keeping the skill fresh without the user.** When the app moves, the skill's full path is the old one until the user runs `myna skill setup` again ([Q29](questions.md)).
- **A user's own edits to `myna/SKILL.md`.** A second run replaces the file ([Q15](questions.md)).
- **A skills folder of Pi's own or of Hermes** (`~/.pi/agent/skills`, `~/.hermes/skills`): Pi reads `~/.agents/skills`, and Hermes gets no folder ([Q33](questions.md), [Q34](questions.md)). Skills folders of other agents, and skills inside one project.
- **Structured content from the MCP tools.** They return text, as today ([Q12](questions.md)).
- **An older Myna.** A build from before this job treats every first argument but `mcp` as a start of the app, so `myna list` starts the app there. Updating fixes it ([Q26](questions.md)).
- **One running Myna.** `myna` with no command starts the app's binary as today, also when Myna is already running. The skill tells an agent not to run it ([Q28](questions.md)).

## Risk

Tier: **medium**, raised by the owner because the CLI is a new way for meeting text to leave Myna ([Q37](questions.md)). By the table alone it is low: no row of the *High* or *Medium* table in [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md) matches, as long as the build keeps two rules of [`design.md`](design.md):

- **Concurrency (high) does not match** while the `Mutex`, its `.lock()` line and the `spawn_blocking` call stay where they are in `mcp.rs`. A build that moves `Server::answer` with its lock into another file matches the row, and the trial then sets the tier to high.
- **Names a build looks up (high) does not match** while `data_dir` and `dir_from` stay in `mcp.rs` with their bodies unchanged. The path is read, not changed (AC33).

Rows that were high before the split and are gone: *Agent sandbox* (no `Command::new`, `agent.rs` untouched: AC35) and *Permissions & signing* (no `Info.plist` change: AC35). `mcp.rs` is the server for the user's own agents, not the MCP relay of an Agent run that the *Agent sandbox* row names (as the spec of job 437 reads it).

Not touched: *Stored data* (AC32), *IPC* (AC35), *Background work*, *Shared frontend state*, *Browser extension*. *User data loss* names the user's meetings, folders, transcripts, markdown files and recordings. `myna skill setup` replaces only a `myna/SKILL.md` that it wrote before (AC24), which is not one of them.

The panel is the medium one. No `.svelte` file changes, so ui and ux do not join.

One thing no row names: the CLI is a new way for meeting text to leave Myna. The security prosecutor's brief should name the switch (AC10) and the left-out lines (AC17). The owner raised the tier to medium for that reason ([Q37](questions.md)).
