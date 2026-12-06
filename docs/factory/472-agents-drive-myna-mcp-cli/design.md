# Design

One list in Rust names Myna's four abilities. The MCP server, the CLI, `myna help` and the skill's text are all written from that list, and one function runs an ability by its name. So the two ways in cannot differ, and a test compares each side with the list ([Q5](questions.md)).

Around the list the job adds three things: `myna://` links in the answers and a handler for them in the app, a setup module that runs the agents' own commands and writes the link and the skill, and the Settings rows that call it.

The job adds no dependency, no migration and no settings key. The open questions [Q11 to Q15 and Q27 to Q29](questions.md) are non-blocking: build their recommended options, which the spec already states, and record them under `### Defaults taken` in `build.md`. Q30, the split, is blocking: the build starts once the owner has answered it.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/src/ability.rs` | New. The abilities list, the function that runs one, the CLI (argument reading, help, text and JSON printing), and the data folder and the read-only open, moved here from `mcp.rs`. | AC1 to AC17, AC48, AC52 |
| `src-tauri/src/mcp.rs` | `tools()` is built from the list; `answer` calls the one function; `HOW` gains the link sentence. Its tests stay, changed only where a line now ends with a link. | AC1 to AC5, AC21, AC46 |
| `src-tauri/src/agent_read.rs` | Each reader gives the data of its answer, and the text is written from that data. The link form and the function that reads a link. Chat's calls keep their text with no link. | AC13, AC14, AC16, AC18 to AC22, AC28 |
| `src-tauri/src/main.rs` | Reads the arguments with the function of AC12: the app, the MCP server, the CLI, or the "no command" error. | AC12, AC46 |
| `src-tauri/src/agent_setup.rs` | New. Which agents are installed, the two `mcp` commands per agent, the link in `~/.local/bin`, the skill's text and where it goes, and the status Settings shows. | AC29 to AC33, AC36, AC38 to AC43, AC45 |
| `src-tauri/src/agent.rs` | The search for an agent's binary becomes callable from `agent_setup.rs`. Nothing else in the file changes. | AC33 |
| `src-tauri/src/lib.rs` | Three commands (`agent_setup_status`, `agent_setup_mcp`, `agent_setup_cli`), one command that hands the main window a waiting link, and the `RunEvent::Opened` arm that handles a `myna://` link. | AC25, AC26, AC34, AC35, AC44, AC53 |
| `src-tauri/Info.plist` | `CFBundleURLTypes` with the scheme `myna`. | AC26, AC27 |
| `src/lib/AgentsRead.svelte` | The rows for the two "Add to" buttons and the install button, with their states. | AC34, AC35, AC37, AC44, AC53 |
| `src/routes/main/+page.svelte`, `src/lib/Meeting.svelte` | The main window opens a link: the meeting, and the transcript at a time, with the logic of today's `jump`. | AC23 to AC25 |
| `tests/meeting.spec.ts` | UI tests of the Settings rows and of opening a link. The test at line 545 ("the setup steps are a link to the guide, not rows in Settings") changes to the new rows. | AC23 to AC25, AC34, AC35, AC44, AC53 |
| `docs/connect-your-agent.md`, `README.md`, `docs/wiki/product/stories/10-ai-providers.md` | As AC49 to AC51 say. | AC49 to AC51 |

Not changed: `storage.rs`, `chat.rs` (apart from a call's arguments if a reader's signature changes), the Seatbelt profile and the Agent runs in `agent.rs`, `Entitlements.plist`, `capabilities/`, `GLOSSARY.md`, the ADRs.

The file names `ability.rs` and `agent_setup.rs` and the command names are suggestions. Keep the split: the list and the CLI in one module with no Tauri, the setup in another.

## Rules for the builder

### The abilities list

- One `const` or function returns the list. Each entry holds: the tool name, the command name, the description, and the arguments (name, kind, description, required).

  | Tool | Command | Arguments (kind) |
  |---|---|---|
  | `list_meetings` | `list` | `since` (text), `until` (text), `app` (text), `limit` (integer) |
  | `search_meetings` | `search` | `query` (text, required), `limit` (integer) |
  | `get_transcript` | `transcript` | `id` (integer, required), `from` (text), `to` (text), `original` (flag) |
  | `get_summary` | `summary` | `id` (integer, required) |

- The descriptions are today's, from `tools()` in `mcp.rs`. Do not reword them.
- One function runs an ability: it takes the tool name and the arguments as a JSON object, checks the switch (`agent_read::allowed`), and returns the answer or the error sentence. It is today's `Server::answer` with its `match`, moved. This `match` is the only place that names an ability outside the list. A test calls every name of the list through it and fails on `Myna has no tool called …`.
- The MCP server builds each `Tool` from an entry. The CLI turns its arguments into the same JSON object and calls the same function. Neither has a `match` on ability names (AC4).
- The answer holds the text and the data. The text is written from the data, so the JSON and the text cannot disagree. The MCP server sends the text. The CLI prints the text, or the data with `--json`.

### The CLI

- Reading the arguments is a pure function from the argument list to one of: the app, the MCP server, a CLI run, the error of AC12. `main.rs` only acts on its result. Test the function, not the process.
- A command's required argument is positional: `myna transcript 2`, `myna search two words` (all the words after `search` that are not options join with one space into `query`). Every other argument is `--<name> <value>`, and a flag is bare. `--json` is accepted anywhere after the command. An option the command does not have, an option with no value, and a value that is not a whole number for an integer argument (`id`, `limit`) are each an error sentence that names the option or the value, exit code 1 (AC52). The CLI checks these itself, before it runs the ability: the MCP side keeps what it does today with such a value.
- A CLI run is a function that takes the data folder, the arguments and two writers (stdout, stderr) and returns the exit code. The tests call it with a temporary data folder, as `mcp.rs`'s tests do today. Never set `MYNA_DIR` in a test.
- Exit codes: 0 for an answer, 1 for an error sentence, 2 for the "no command" error.
- The limits stay as the MCP server has them: `limit` is 20 by default and 100 at most, a transcript answer holds at most `agent_read::CAP` characters. The "More from" sentence keeps its words in both ways in, because the text must be equal (AC3).
- The CLI must not start Tauri or the async runtime. It opens the database as `mcp.rs` does today: read-only, 5 s busy timeout.

### Links

- One function writes a link from a meeting id and an optional time, and one reads a link back (AC22). Both live beside the readers. The time in a link is `hh:mm:ss`, as `agent_read::hms` writes it.
- Reading a link is strict: the scheme `myna`, the host `meeting`, one path part that is a whole number, and an optional `t`. Anything else gives nothing. A `t` that is no time drops the time and keeps the meeting. This is input from outside the app: never pass any part of the link to a shell, a path or HTML.
- Chat calls `agent_read::transcript`, `summary` and `lookup` (`chat.rs`, lines 127 to 239). Its text must stay byte for byte as it is (AC28): add the links where the abilities' answers are written, or behind an argument Chat passes as off.
- The link form is a name that stays (`AGENTS.md`, *Compatibility*): once shipped, links sit in the user's notes and chats, so later builds keep reading `myna://meeting/<id>` and `?t=`.
- In the app, handle `tauri::RunEvent::Opened { urls }` in the `.run` closure of `lib.rs` (line 1837), beside `Reopen`. This is how the build gets a link ([Q16](questions.md)): tauri 2.12.5 has the event on macOS, and tao 0.37.2 sends it from `application:openURLs:`. The job adds no deep-link plugin. For each `myna://` URL that reads as a link: call `open_main`, then send the main window the meeting id and the time in ms.
- **A link that starts the app arrives before the main window listens.** Keep the last link in the app's state. The main window asks for it once when it is ready, and the app clears it when it hands it over (AC25). Send the event as well, for a window that is already listening.
- In the main window, opening a link is `openMeeting(id)` and then, with a time, the same steps as `jump` in `Meeting.svelte` (line 212): the transcript panel, the row that holds the first line at or after the time (the last row when the time is past the end), scroll and focus on that row's first line. With no rows, nothing more happens. Share the code with `jump` instead of copying it.
- A link to a meeting that is gone needs no code of its own: `openMeeting` already shows the Meetings list with `That meeting isn't there anymore.` (AC24).
- A link during onboarding does what a click on Myna in the Dock does there: `open_main`, with no special case.
- `pnpm tauri dev` is not a bundle, so macOS sends it no links. Check AC27 on `pnpm tauri build --debug` with the bundle. Open the link with `open -a <path to the built Myna.app> "myna://…"`: an installed Myna registers the same scheme, and a plain `open` may hand the link to that one. A debug build reads the `Myna Dev` data folder.

### Setup

- Every function of the setup takes the home folder, the path of the app's binary and a runner for commands as arguments. The app passes the real ones (`HOME`, `std::env::current_exe()`, a runner on `Command::new`). The tests pass a temporary folder and a fake runner. No test starts `claude` or `codex`, and none writes under the real home.
- **Finding an agent:** use the search `agent.rs` already has in `locate` (the login shell's `command -v`, then `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin`, `~/.npm-global/bin`, `~/.bun/bin`). Make the search itself callable and leave the version check and the minimum versions out: setup needs only the path. A folder such as `~/.claude` proves nothing ([research](research/agent-skills-and-mcp-setup.md)). The search takes the list of folders and the login shell's answer as arguments (the shell goes through the runner), so a test of AC33 looks only inside its temporary home and never in `/opt/homebrew/bin` or `/usr/local/bin` of the machine it runs on.
- **The commands**, with fixed arguments and no shell:

  ```
  <claude> mcp remove myna --scope user
  <claude> mcp add --transport stdio --scope user myna -- <exe> mcp
  <codex> mcp remove myna
  <codex> mcp add myna -- <exe> mcp
  ```

  The exit code of `remove` is ignored. Each command gets 30 s; when either runs out, setup stops there with the error of AC32. When `remove` worked and `add` failed, the agent has no `myna` entry until the user presses the button again: the error stays in the status line and the button stays enabled (AC35). These commands run outside Seatbelt: they are no Agent run, they start no model, and they must write the agent's own config.
- **The link:** make `~/.local/bin` when it is missing. Look at `~/.local/bin/myna` with `symlink_metadata`: nothing there or a symlink, make the new symlink under a temporary name in the same folder (after removing a link of that name left by a run that was cut short) and rename it over; anything else, return the sentence of AC39 and stop before the skill.
- **The skill:** real files, not symlinks into the app, because a link into the app dangles when the app moves. For each installed agent, make `<skills folder>/myna/` and write `SKILL.md` in it. Write nothing else, and delete nothing. The folders: `~/.claude/skills` for Claude Code, `~/.agents/skills` for Codex.
- **The skill's text** is written by a function from the abilities list and the app's path. Write it for an agent, with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md). It holds:
  - the frontmatter: `name: myna`, and a `description` that says what the skill is for and when to use it (the user asks about their meetings, calls, what someone said or decided);
  - that the meetings are read-only, that "Me" is the user, and that times are `hh:mm:ss` from the meeting's start;
  - one line per command, from the list, and `myna help` for the arguments;
  - `--json` for a script;
  - the fallback: when the shell does not find `myna`, run the app's full path, written in quotes because the path may hold a space;
  - never run `myna` with no command: that starts the app. `myna help` shows the commands;
  - the switch: when the answer is the "turned off" sentence, ask the user to turn it on in Myna › Settings › Meeting notes;
  - the links: give the user the `myna://` link of a meeting, and `myna://meeting/<id>?t=hh:mm:ss` for a moment.
- **The status** for Settings is worked out on each call and stored nowhere: for each agent, installed or not; for the command, whether `~/.local/bin/myna` is a symlink to the running binary. Finding the agents can take seconds (a login shell), so the command runs off the UI thread and the section shows its switch at once.

### Settings

- Keep the section's two rows as they are (the switch, "How to connect"). Add between them:
  - **Connect over MCP**: one button per installed agent, "Add to Claude Code" and "Add to Codex". After success the row says `Added to <agent>.`
  - **Install the `myna` command**: the button "Install", or `Installed` and "Install again". After success the row says what was done.
- Until the status has arrived, and when it fails, neither new row shows. "Connect over MCP" shows only when at least one agent is installed (AC53).
- The rows show whatever the switch says, as "How to connect" does today. No click turns the switch on.
- A button is disabled while its command runs. An error goes to the section's status line (`role="status"`), as today.
- Follow the house components and classes the section already uses (`row`, `name`, `desc`, `end`, `btn`).

## Order of steps

1. The abilities list and the one function, with `mcp.rs` moved onto them. The existing tests of `mcp.rs` and `agent_read.rs` pass unchanged.
2. The readers give data, and the text is written from it. The same tests still pass unchanged.
3. The CLI and `main.rs`, with the tests of AC1 to AC17 and AC52.
4. The links in the answers, the function that reads a link, and Chat's test (AC18 to AC22, AC28). Update the earlier tests' expected lines here.
5. The app's side of the links (AC23 to AC27).
6. The setup module and its commands (AC29 to AC33, AC36, AC38 to AC43, AC45).
7. The Settings rows and their UI tests (AC34, AC35, AC37, AC44, AC53).
8. The guide, `README.md` and the wiki page.
9. The gate (`.claude/factory/config.md`, *Gate*), every check, with the time limits of `AGENTS.md`, *Tests*.

## Scripts

None. The job needs no script.
