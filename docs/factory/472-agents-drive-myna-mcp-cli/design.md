# Design

One list in Rust names Myna's four abilities. The MCP server, the CLI, `myna help` and the skill's text are all written from that list, and one function runs an ability by its name. So the two ways in cannot differ, and a test compares each side with the list ([Q5](questions.md)).

Beside the list the job adds one setup action, `myna skill setup`, which writes the skill's file into the skills folders ([Q32](questions.md)). It is not in the list.

The job adds no dependency, no migration, no settings key, no Tauri command and no UI. Two questions are open, and neither is blocking:

- [Q35](questions.md) (the edges of `myna skill setup`): build its recommended option, which the spec already states, and record it under `### Defaults taken` in `build.md`.
- [Q37](questions.md) (raise the tier to medium): the build is the same on either option.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/src/ability.rs` | New. The abilities list, the function that runs one, the read-only open of the database, and the CLI (argument reading, help, text and JSON printing). | AC1 to AC19, AC33 |
| `src-tauri/src/skill.rs` | New. `myna skill setup`: the skill's text, the folders it goes to, and the writing. | AC20 to AC30 |
| `src-tauri/src/mcp.rs` | `tools()` is built from the list. `Server::answer` keeps its lock and calls the one function. `data_dir` becomes callable from the CLI. Its tests stay as they are. | AC1 to AC6, AC31, AC34 |
| `src-tauri/src/agent_read.rs` | Each reader gives the data of its answer, and the text is written from that data. Its tests stay as they are. | AC14, AC15, AC17, AC34 |
| `src-tauri/src/main.rs` | Reads the arguments with the function of AC13: the app, the MCP server, the CLI, the skill command, or the "no command" error. | AC13, AC31 |
| `src-tauri/src/lib.rs` | The `mod` lines for the new modules. Nothing else. | AC35 |
| `README.md`, `docs/wiki/product/stories/10-ai-providers.md` | As AC36 and AC37 say. | AC36, AC37 |

Not changed: `storage.rs`, `chat.rs` (apart from a call's arguments if a reader's signature changes), `agent.rs`, every `.svelte` file, `Info.plist`, `Entitlements.plist`, `capabilities/`, `tests/` (the UI tests), `docs/connect-your-agent.md`, `GLOSSARY.md`, the ADRs.

The file names `ability.rs` and `skill.rs` are suggestions. Keep the split: the list and the read-only CLI in one module, the code that writes files in another, and no Tauri in either.

## Rules for the builder

### Two rules that keep the tier

The spec's *Risk* gives low on these two. Break one only when the build cannot be done otherwise, and say so in `build.md`.

- **The lock stays.** `struct Server(Arc<Mutex<Reader>>)`, the line `self.0.lock().unwrap()` in `Server::answer` and the `spawn_blocking` call in `call_tool` stay in `mcp.rs`, unchanged. `Server::answer` still takes the lock and opens the database on first use. Only what follows (the switch check, the argument reading and the `match`) moves into the one function, which takes the connection and the index as arguments. The CLI has one thread and needs no lock: do not add one.
- **The data folder stays.** `data_dir` and `dir_from` stay in `mcp.rs` with their bodies unchanged. Make `data_dir` visible to the CLI (`pub(crate)`) and call it.

### The abilities list

- One `const` or function returns the list. Each entry holds: the tool name, the command name, the description, and the arguments (name, kind, description, required).

  | Tool | Command | Arguments (kind) |
  |---|---|---|
  | `list_meetings` | `list` | `since` (text), `until` (text), `app` (text), `limit` (integer) |
  | `search_meetings` | `search` | `query` (text, required), `limit` (integer) |
  | `get_transcript` | `transcript` | `id` (integer, required), `from` (text), `to` (text), `original` (flag) |
  | `get_summary` | `summary` | `id` (integer, required) |

- The descriptions are today's, from `tools()` in `mcp.rs`. Do not reword them. `HOW`, the server's instructions, stays as it is too (AC31).
- One function runs an ability: it takes the connection, the index, the tool name and the arguments as a JSON object, checks the switch (`agent_read::allowed`), and returns the answer or the error sentence. It is the second half of today's `Server::answer`, with its `match`, moved. This `match` is the only place that names an ability outside the list. A test calls every name of the list through it and fails on `Myna has no tool called …`.
- The MCP server builds each `Tool` from an entry. The CLI turns its arguments into the same JSON object and calls the same function. Neither has a `match` on ability names (AC4).
- The answer holds the text and the data. The text is written from the data, so the JSON and the text cannot disagree. The MCP server sends the text. The CLI prints the text, or the data with `--json`.
- The text of every answer stays byte for byte as it is today, for the MCP tools and for Chat, which calls `agent_read::transcript`, `summary` and `lookup` (`chat.rs`, lines 127 to 239). The existing tests prove it: do not edit a text they expect (AC34).
- The JSON has no `link` field. #474 adds it, which the *Compatibility* rules allow: fields are only added.

### The CLI

- Reading the arguments is a pure function from the argument list to one of: the app, the MCP server, a CLI run, the skill command, the error of AC13. `main.rs` only acts on its result. Test the function, not the process.
- A command's required argument is positional: `myna transcript 2`, `myna search two words` (all the words after `search` that are not options join with one space into `query`). Every other argument is `--<name> <value>`, and a flag is bare. `--json` is accepted anywhere after the command. An option the command does not have, an option with no value, and a value that is not a whole number for an integer argument (`id`, `limit`) are each an error sentence that names the option or the value, exit code 1 (AC19). The CLI checks these itself, before it runs the ability: the MCP side keeps what it does today with such a value.
- A CLI run is a function that takes the data folder, the arguments and two writers (stdout, stderr) and returns the exit code. The tests call it with a temporary data folder, as `mcp.rs`'s tests do today. Never set `MYNA_DIR` in a test.
- Exit codes: 0 for an answer, 1 for an error sentence, 2 for the "no command" error.
- The limits stay as the MCP server has them: `limit` is 20 by default and 100 at most, a transcript answer holds at most `agent_read::CAP` characters. The "More from" sentence keeps its words in both ways in, because the text must be equal (AC3).
- The CLI must not start Tauri or the async runtime. It opens the database as `mcp.rs` does today: read-only, 5 s busy timeout. Share that open as one function, called by `Server::answer` under its lock and by the CLI.
- `help` prints the ability commands from the list, in its order, then `--json`, then `skill setup` on a line of its own. The parity test of AC1 reads only the ability commands.

### `myna skill setup`

- It is a setup action, not an ability: no entry in the list, no MCP tool, no switch check, no database (AC5, AC27, AC30). The parity test does not count it.
- The command is a function that takes the home folder, the value of `CLAUDE_CONFIG_DIR` (or none), the path of the app's binary and two writers, and returns the exit code. `main.rs` passes the real ones: `HOME`, the environment variable, and `std::env::current_exe()` made canonical, because #475 will run the binary through a symlink. The tests pass a temporary folder and a made-up path. No test writes under the real home, and none sets an environment variable.
- **Where it writes** ([Q33](questions.md), [Q34](questions.md), [research](research/pi-skills-and-agent-detection.md)):

  | Folder | When |
  |---|---|
  | `~/.agents/skills/myna/` | Always. Codex, OpenCode and Pi read `~/.agents/skills`. |
  | `<Claude Code's folder>/skills/myna/` | When Claude Code's folder exists. The folder is `CLAUDE_CONFIG_DIR` when that is set, else `~/.claude`. |

  When `CLAUDE_CONFIG_DIR` is set and its folder does not exist, Claude Code is not found, and `~/.claude` is not tried (AC21). An agent is "found" when its config folder exists. Do not look for a binary and do not start one: a skill written for an agent that was since removed is unused and harmless.
- **Pi and Hermes get no folder of their own** ([Q33](questions.md), [Q34](questions.md)). Pi reads `~/.agents/skills`, and warns when two skills share a name. Write nothing under `~/.pi` or `~/.hermes`, also when those folders exist (AC22).
- **No home folder.** When `HOME` is not set or is empty, `main.rs` prints one sentence on stderr, writes nothing and exits with code 1. It never passes an empty path to the function, which would write `.agents/skills` under the folder the command was run in (AC20, AC30).
- **The writing.** For each folder: make `<skills folder>/myna/` with `create_dir_all`, then write `SKILL.md` in it, a real file and not a symlink. Write nothing else, and delete or rename nothing (AC23, AC30). A file that is already there is replaced (AC24).
- **A folder that fails** (AC28): print one sentence on stderr with the file's path and the system's reason, go on to the next folder, and return exit code 1 at the end. With every folder written, return 0.
- **The output** (AC26): one line per file written, with its full path. When Claude Code's folder is missing, one line that says Claude Code was not found on this Mac and its skill was not written. The words are the builder's.
- **`myna skill` and anything but `setup` after it** (AC29): `Run: myna skill setup` on stderr, exit code 2, no file written. The command takes no option, so `--json` after it is this error too.
- **The skill's text** is written by a function from the abilities list and the app's path. Write it for an agent, with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md). It holds:
  - the frontmatter, starting on the first line: `name: myna`, and a `description` that says what the skill is for and when to use it (the user asks about their meetings, calls, what someone said or decided). Codex needs both fields, and Pi does not load a skill with no description ([research](research/agent-skills-and-mcp-setup.md));
  - that the meetings are read-only, that "Me" is the user, and that times are `hh:mm:ss` from the meeting's start;
  - one line per command, from the list, and `myna help` for the arguments;
  - `--json` for a script;
  - the fallback: when the shell does not find `myna`, run the app's full path, written in quotes because the path may hold a space. Until #475 this is the usual case;
  - never run `myna` with no command: that starts the app. `myna help` shows the commands;
  - the switch: when the answer is the "turned off" sentence, ask the user to turn it on in Myna › Settings › Meeting notes.

  It says nothing about `myna://` links: #474 adds that.

### Docs

- `README.md`, *What works today*: one entry, as AC36 says. The command is not on the PATH until #475, so the entry gives the app's full path. When the entry names the agents the skill reaches, they are Claude Code, Codex, OpenCode and Pi, not Hermes ([Q33](questions.md), [Q34](questions.md)). *Planned* does not change.
- The wiki page gets the entries of [`context.md`, *Wiki pages*](context.md#wiki-pages), in the page format of `docs/wiki/README.md`.
- `docs/connect-your-agent.md` does not change: its CLI section is #475's.

## Order of steps

1. The abilities list and the one function, with `mcp.rs` moved onto them under the two rules above. The existing tests of `mcp.rs` and `agent_read.rs` pass unchanged.
2. The readers give data, and the text is written from it. The same tests, and Chat's, still pass unchanged.
3. The CLI and `main.rs`, with the tests of AC1 to AC19.
4. `myna skill setup`, with the tests of AC20 to AC29.
5. `README.md` and the wiki page.
6. The gate (`.claude/factory/config.md`, *Gate*), every check, with the time limits of `AGENTS.md`, *Tests*.

## Scripts

None. The job needs no script.
