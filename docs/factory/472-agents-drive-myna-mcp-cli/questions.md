## Open

## Answered

### Q1: Who is Myna for?

**Answer:** Both, weighted about 65:35 toward people who already use agents (Claude Code, Codex and others) or can set up MCP. (user)

The options were developers first (freeze Chat, MCP becomes the main way to ask), everyone (finish a smaller Chat, MCP on the side) or both. The foreman recommended both: freezing Chat costs the least and keeps it for people who never install an agent.

### Q2: What happens to Chat?

**Answer:** Chat stays as built and gets only enough polish that it works without errors; that is not this job. Its remaining plan is kept, not closed: #252 is labelled `priority: low`, and `/factory` suggests such issues last. (user)

The foreman had argued against deleting Chat: the users who don't run an agent, keeping questions on the Mac with a local model, and timestamps that open the transcript. The `chat` table can't be dropped anyway (`AGENTS.md`, *Compatibility*).

### Q3: Read only, or can agents act?

**Answer:** Read only. Agents can get any information out of Myna, which today means meetings. (user)

The options were read only, read plus a few safe writes (rename, tag, regenerate the summary, only while the app runs), or full control. Writes would break #250's decision that `myna mcp` is strictly read-only and works with the app closed, and would raise the tier to high.

### Q4: What does "polish the MCP" cover?

**Answer:** One-click setup and links back into Myna. More tools come in later jobs. (user)

The options were one-click setup ("Add to Claude Code / Codex" instead of copying lines), links back into Myna (`myna://` links in tool output that open the meeting at a line), more tools (speakers, action items, folders, screenshots) and tighter answers.

### Q5: MCP and CLI: one set of abilities, two ways in

**Answer:** The user picks either way in: connect over MCP with the one-click setup, or install `myna` as a CLI that comes with a skill teaching the agent to use it. What the MCP tools can do and what the CLI can do stay in sync: the same abilities, the same data. (user)

Asked as "what form should the skill take" (an Agent Skill file, a Claude Code plugin, or both). The answer makes the skill part of the CLI install, and makes MCP and CLI parity a requirement: a tool added to one is added to the other.

### Q8: CLI output format

**Answer:** Text by default, the same text the MCP tools return; `--json` on request. (user)

### Q6: How does `myna` get on the PATH? [superseded by Q32]

**Answer:** (a) A Settings button links `~/.local/bin/myna` to the app's binary and installs the skill with it; the skill falls back to the full app path when `myna` isn't found. (user)

- (a) A Settings button links `~/.local/bin/myna` to the app's binary: no admin password, survives updates.
- (b) Link into `/usr/local/bin`: needs an admin password.
- (c) Not on the PATH: the skill uses the full app path.

Recommendation: (a), and the skill falls back to the full app path when `myna` isn't found.

### Q7: Does the CLI follow the same Settings switch?

**Answer:** (a) Same switch: when "Let your coding agents read your meetings" is off, the CLI refuses too. Taken as recommended. (user)

- (a) Same switch: when "Let your coding agents read your meetings" is off, the CLI refuses too.
- (b) The CLI ignores it.

Recommendation: (a), otherwise an agent gets around the switch by using the CLI.

### Q9: Which agents does the skill install into? [superseded by Q32]

**Answer:** (a) Claude Code and Codex, each only when that agent is installed. Taken as recommended. (user)

- (a) Claude Code (`~/.claude/skills/myna/`) and Codex (its user skills folder), each when that agent is installed.
- (b) Claude Code only.

Recommendation: (a). The exact Codex path gets checked against its docs before the build.

### Q10: What does one-click MCP setup do? [superseded by Q31]

**Answer:** (a) Runs the agent's own command (`claude mcp add`, `codex mcp add`); Myna never edits an agent's config file. Taken as recommended. (user)

- (a) Runs the agent's own command: `claude mcp add myna -- <path> mcp`, and `codex mcp add` for Codex. Myna never edits an agent's config file itself. An agent that isn't installed shows the copy lines as today.
- (b) Myna writes the agent's config files directly.

Recommendation: (a). The agent's own command keeps its config valid.

### Q16: Does `RunEvent::Opened` deliver `myna://` links in this build?

**Answer:** Yes, from the code of the versions in `Cargo.lock`, so `design.md` no longer names `tauri-plugin-deep-link` as a fallback. The live proof is still AC27. (enrich)

- tauri 2.12.5 has `RunEvent::Opened { urls }` on macOS (`src/app.rs`, line 263) and passes the runtime's event on (line 2797).
- tauri-runtime-wry 2.12.3 turns tao's `Event::Opened` into it (`src/lib.rs`, line 4333).
- tao 0.37.2 sends `Event::Opened` from the app delegate's `application:openURLs:` (`app_delegate.rs`, line 136), which is what macOS calls for a scheme in `CFBundleURLTypes`.
- `Info.plist` has no URL scheme today, and `lib.rs` handles only `RunEvent::Reopen`, so both are new in this job.
- The deep-link plugin's macOS side listens for the same event (from its public source; it is not in this checkout's registry, so not read again here). It would add a dependency and nothing else.
- Not run: no bundle was built for this check. A link that starts the app arrives during launch, before the main window's page listens, which the waiting link of AC25 covers.

### Q17: `myna help` had no route in AC12

**Answer:** AC12 now sends `help` and `--help` to the help of AC11. As written, `help` was "a first word that is none of these" and got the "no command" error, against AC11. (enrich)

### Q18: Where does a link with a time put the focus?

**Answer:** Where a click on a time in the Summary puts it today: on the first line of the transcript row that holds the first line at or after the time. AC23 said "the first line that starts at or after", which `jump` does not do. (enrich)

`jump` in `Meeting.svelte` (line 212) works on rows, which `groups` in `meetings.ts` builds from several lines of one speaker, and focuses the row's first line. `design.md` tells the builder to share that code, so the criterion follows it. AC23 also says what the code already does at the edges: a time past the end takes the last row, and a meeting with no rows only opens.

### Q19: Which sentence does a link to a missing meeting show?

**Answer:** `That meeting isn't there anymore.`, the sentence `meeting::page` returns and `openMeeting` already shows above the Meetings list. AC24 uses it. This replaces `There's no meeting #<id>.` in option (a) of Q13 for the main window only; the CLI and the MCP server keep `There's no meeting #<id>.` (enrich)

One state in one window keeps one sentence, and the link needs no code of its own for it.

### Q20: The Risk section left out Concurrency

**Answer:** *Concurrency* is now a row the change touches. The tier stays high. (enrich)

`risk.md` matches the row when a diff adds or moves a `Mutex` `.lock()`, `spawn` or `thread::`. The design keeps the waiting link in app state, runs the setup commands off the UI thread, waits on a child process with a time limit, and moves `Server::answer` with its lock out of `mcp.rs`.

### Q21: "Touches a file that is not its own" promised more than the criteria

**Answer:** The guarantee now says what the criteria prove: setup writes only the symlink `~/.local/bin/myna` and `myna/SKILL.md` in a skills folder, and never replaces a regular file or a folder at the link's place. AC39 now covers a folder too, as option (a) of Q15 says. The reason on Q15's `**Blocking:**` line is corrected the same way. (enrich)

Under option (a) of Q15, setup does replace a symlink named `myna` that points anywhere, and a `myna/SKILL.md` that is already there. Whether that is right is Q15's to answer; the spec no longer claims otherwise.

### Q22: Setup's edge states

**Answer:** Five gaps are closed in `spec.md` and `design.md`, each with the answer the pack or the code already gave. (enrich)

- **A command that hangs.** AC32 said "a command", the design said the result of `remove` is ignored. Now: the exit code of `remove` is ignored, and a time-out of either command stops setup with the error.
- **`remove` worked, `add` failed.** The agent has no `myna` entry until the user presses again. The design says so; AC35 already keeps the button enabled.
- **A run cut short while making the link.** The next run removes the leftover temporary link first.
- **The test of AC33.** The search for an agent takes its folders and the shell's answer as arguments. Otherwise the test finds the `claude` of the machine it runs on in `/opt/homebrew/bin`.
- **A space in the app's path.** The skill writes the fallback path in quotes (AC42).

### Q23: What does the CLI do with a wrong argument?

**Answer:** AC52 is new: an option the command does not have, an option with no value, a value that is not a whole number for `id` or `limit`, and `myna search` with no words each print one sentence on stderr and exit with code 1. (enrich)

The design had the rule for an unknown option only, and no criterion. `Search for some words.` is the sentence `agent_read.rs` already has. The other sentences name the option or the value; their words are the builder's.

### Q24: AC7, and what the JSON holds

**Answer:** AC7 now names its outcome (a hit for each line, equal to the MCP tool's text). AC13 and AC14 now give the formats from option (a) of Q12, the three values of `state` (`done`, `failed`, `writing`), and the empty lists for the empty answers. (enrich)

`state` follows the three cases the meeting line tells apart in `heading` (`agent_read.rs`, line 73), so the database's own state names do not become something a script depends on.

### Q25: Which Myna gets the link in the check of AC27?

**Answer:** The one under test: AC27 and the design now open the link with `open -a <the built Myna.app>`. (enrich)

An installed Myna registers the same scheme, and a plain `open "myna://…"` may hand the link to it and to the user's real meetings.

### Q26: Setups from before this job, and an older Myna after it

**Answer:** Both are limits the job cannot remove, now named under *Out of scope* and, for the first, in the guide (AC49). (enrich)

- The old guide's `claude mcp add myna -- …` made an entry for one project. Claude Code keeps such entries per project folder, so the button cannot find or replace them.
- A build from before this job treats every first argument but `mcp` as a start of the app (`main.rs`, line 6). A user who goes back to one keeps the link and the skill, and `myna list` starts the app there.

### Q11: What are the CLI commands called, and what does a wrong one do?

**Answer:** (a) Short names: `myna list | search | transcript | summary`, MCP argument names as flags, `myna help`; a wrong command prints a hint and exits 2. Taken as recommended. (user)

- (a) Short names: `myna list`, `myna search <words>`, `myna transcript <id>`, `myna summary <id>`. An ability's required argument is positional; every other argument is `--<name> <value>` with the MCP argument's name (`--since`, `--until`, `--app`, `--limit`, `--from`, `--to`), and `--original` is a bare flag. `myna help` and `myna --help` print the commands. A first word that is no command and does not start with `-` prints `myna has no command "<word>". Run: myna help` and exits with code 2, so an agent's typo never opens the app. `myna` with no argument, or with an argument that starts with `-`, opens the app as today.
- (b) The MCP tool names as they are: `myna list_meetings`, `myna get_transcript 2`.
- (c) A noun first, as #250 sketched: `myna meetings list|search|show`.

Recommendation: (a). The names are short to type and each maps to one tool.

### Q12: What does `--json` print?

**Answer:** (a) One JSON object with real fields; an error prints `{"error": …}` and exits 1; MCP stays text only. Taken as recommended. (user)

- (a) One JSON object on stdout with the same data as the text, in fields. `list`: `{"meetings": [{"id", "title", "started", "duration_ms", "app", "speakers", "state", "link"}]}`. `search`: `{"hits": [{"meeting", "title", "date", "where", "speaker", "time", "snippet", "link"}]}`. `transcript`: `{"meeting": {…}, "lines": [{"speaker", "time", "text"}], "more_from"}`. `summary`: `{"meeting": {…}, "template", "created", "text"}`. `started` and `created` are local `YYYY-MM-DD HH:MM`, times are `hh:mm:ss`, and a value that is missing is `null`. An error prints `{"error": "<the sentence>"}` on stdout and exits with code 1. The MCP tools keep returning text only.
- (b) A wrapper around the text: `{"text": "…"}`.
- (c) (a), and the MCP tools return the same object as structured content too.

Recommendation: (a). A script gets fields to read, and the MCP side stays as agents use it today. (c) can follow in the job that adds more tools.

### Q13: What does a `myna://` link look like, and where does the output carry one?

**Answer:** (a) `myna://meeting/<id>` and `?t=hh:mm:ss`, one link per meeting line and per search hit. Taken as recommended; built in the links job, not this one (Q30). (user)

- (a) `myna://meeting/<id>` opens the meeting, and `myna://meeting/<id>?t=hh:mm:ss` opens its transcript at the first line that starts at or after that time, as a time in the Summary does today. The output carries one link per meeting and one per search hit: at the end of each meeting line (`list`, and the first line of `transcript` and `summary`), and on its own line under each search hit, with `?t=` when the hit is a transcript line. Transcript lines carry no link: the server's instructions and the skill say how to make one from a line's time. A link to a meeting that does not exist opens the Meetings list with `There's no meeting #<id>.` A link Myna cannot read opens the main window and nothing else.
- (b) (a), and every transcript line carries its own link.

Recommendation: (a). A link on every line would take about a quarter of the 40,000 characters a transcript answer may hold.

### Q14: What does Settings show for an agent that is not installed?

**Answer:** No agent buttons at all: there is no one-click MCP setup (Q31). "How to connect" opens the guide, as today. (user)

- (a) No button for that agent. The "How to connect" button that opens the guide on GitHub stays for everyone, as today, and the guide holds the lines to copy.
- (b) The lines to copy for that agent, inside Settings, as #250 first planned. Today's Settings does not have them: they moved to the guide.

Recommendation: (a). Q10 says "as today", and today's row is the guide button.

### Q15: What does setup do when something is already there?

**Answer:** (a) for what is left: setup can be run again, replaces only Myna's own `~/.local/bin/myna` link, leaves a file that isn't Myna's alone, and `myna skill setup` writes only `myna/SKILL.md`. The MCP part is gone with Q31. (user)

- (a) Setup can be run again. A `~/.local/bin/myna` that is a symlink is replaced. One that is a regular file or a folder is left alone, and Settings says `~/.local/bin/myna is already there and isn't Myna's link. Move it, then try again.` In each agent's skills folder Myna writes only `myna/SKILL.md` and never deletes anything. For MCP, Myna runs the agent's `mcp remove myna` and then its `mcp add`, because neither agent documents what `mcp add` does with a name that exists. There is no uninstall button in this job.
- (b) As (a), but an existing `myna` MCP entry is left alone and Settings says it is already added.

Recommendation: (a). After the app moved, running setup again repairs the path in all three places.

### Q27: What do the new Settings rows show while Myna looks for the agents, and when it finds none?

**Answer:** Moot: with no one-click MCP (Q31) there is no "Connect over MCP" row. The install row is built in the Settings job (Q30). (user)

Finding the agents asks a login shell and can take seconds. The spec did not say what the section shows in that time, or what the row "Connect over MCP" holds when no agent is installed.

- (a) The switch and "How to connect" show at once. The two new rows show when the look-up has finished: the install row always, "Connect over MCP" only when at least one agent is installed. When the look-up fails, neither new row shows and the error is in the section's status line. This is AC53.
- (b) Both rows show at once, with their buttons disabled until the look-up has finished, and "Connect over MCP" says that no agent was found when there is none.

Recommendation: (a). A row with nothing to press says nothing the guide button does not, and Q14 already hides the button of an agent that is not installed.

### Q28: What does `myna` with no command do when an agent or a person runs it in a terminal?

**Answer:** (a) `myna` with no command opens the app, as today; the skill says to use `myna help`. Taken as recommended. (user)

Once the link is on the PATH, `myna` alone is easy to type, and an agent often runs a tool bare to see its usage. Today that starts the app's binary directly: a second Myna when one is already running (nothing in `lib.rs` keeps to one), and a shell that waits until that app quits. Finder also starts the binary with no argument, so `main.rs` cannot tell the two apart by the arguments.

- (a) As today, as Q11 says. The skill tells the agent never to run `myna` with no command and to use `myna help` (AC42), and *Out of scope* names the limit.
- (b) `myna` with no command from a shell brings the running Myna to the front (as `open -a` does) and returns. This needs a safe way to tell a shell from Finder, and a wrong guess stops the app from opening, which *Must never happen* forbids.

Recommendation: (a). Not checked: whether the app starts correctly when its binary is run through the symlink in `~/.local/bin` with no command. The builder checks this once on the bundle of AC27 and notes the result in `build.md`.

### Q29: Does setup check where the app runs from?

**Answer:** (a) No check; the guide says to move Myna into Applications first. Taken as recommended. (user)

Setup writes the path of the running binary into the agent's MCP entry, the link and the skill. When Myna runs from its disk image (`/Volumes/…`) or from a copy macOS made for an app opened straight from Downloads (`…/AppTranslocation/…`), that path stops existing later, and all three places break without a word.

- (a) No check. This is the limit *Out of scope* already has for an app that moved: running setup again repairs it. The guide says to move Myna into Applications first (AC49).
- (b) Setup refuses with `Move Myna to your Applications folder, then try again.` when the binary's path starts with `/Volumes/` or holds `/AppTranslocation/`.

Recommendation: (a). It is the same limit as a moved app, and (b) can follow if users hit it.

### Q30: Split into: the `myna` command, links back into Myna, setup in Settings?

**Answer:** Approved (a), regrouped after Q31 and Q32: #472 is the `myna` command and `myna skill setup`; links back into Myna and the Settings install button are new issues of their own. (user)

The spec has 53 criteria at the high tier: two new Rust modules, a URL scheme in `Info.plist`, a link handler in the app, new Settings rows, UI tests, the guide, `README.md` and the wiki page. The criteria fall into three groups that are reviewed on their own, and each of the two high-risk rows sits in one group only.

- (a) Three jobs, built in this order, each on `main` once the one before has merged:
  1. **The `myna` command** (this job, #472): AC1 to AC17, AC46 to AC48, AC52, and the parts of AC49 to AC51 about the command. No `Command::new` and no `Info.plist` change.
  2. **Links back into Myna** (new issue): AC18 to AC28, the `link` fields of AC13 and AC14, the link sentence of the MCP server's instructions in AC21, and the parts of AC49 and AC51 about links. Holds the *Permissions & signing* row.
  3. **Setup in Settings** (new issue): AC29 to AC45, AC53, the skill's part of AC21, and the rest of AC49 to AC51. Holds the *Agent sandbox* row. It needs job 1, because the skill teaches the command.
- (b) Two jobs: links back into Myna as in (a), and everything else in this job.
- (c) One job, as written.

Recommendation: (a). Each trial then reads one concern, and a fault in the link handler or in setup does not hold back the command. The cost is three rounds of gate and trial instead of one, and the `link` field arrives in the JSON with job 2.

### Q31: One-click MCP setup?

**Answer:** No one-click MCP setup. Settings keeps "How to connect", which opens the guide with each agent's MCP command, as today. (user)

The owner doubts one-click setup would work well across agents. It also means Myna never starts `claude` or `codex` itself, which was one of the job's two high-risk rows.

### Q32: How is the skill installed? [superseded by Q33]

**Answer:** The CLI has a command, `myna skill setup`, that installs the skill. It always writes `~/.agents/skills/myna/`, which Codex, OpenCode, Hermes and other agents read. When Claude Code is found it also writes `~/.claude/skills/myna/`, and when Pi is found, `~/.pi/skills/myna/`. The Settings button only puts `myna` on the PATH (`~/.local/bin/myna`, as Q6 chose). (user)

Replaces Q9 (Claude Code and Codex only) and the part of Q6 where the Settings button installed the skill too.

### Q36: The criteria were renumbered after the split

**Answer:** `spec.md` now has AC1 to AC37. The AC numbers in Q16 to Q30 are the ones from before the split; this entry maps them. (enrich)

| Before | Now |
|---|---|
| AC1 to AC4 | AC1 to AC4 |
| AC5 to AC17 | AC6 to AC18, each one higher, without the `link` fields |
| AC52 | AC19 |
| AC18 to AC28 | #474 |
| AC29 to AC33, AC35, AC36 | dropped with one-click MCP setup (Q31) |
| AC34, AC37, AC53 | dropped for the MCP row; the install row is #475's |
| AC38, AC39, AC44, AC45 | #475 |
| AC40 to AC43 | rewritten for `myna skill setup` as AC20 to AC30 (AC41 is AC23, AC42 is AC25) |
| AC46, AC47, AC48 | AC31, AC32, AC33 |
| AC49 | #475 (the guide) |
| AC50, AC51 | AC36, AC37 |

New rows: AC5 (`skill setup` is no ability), AC20 to AC22, AC24, AC26 to AC30, AC34 (the old texts stay) and AC35 (no program started, no UI, no `Info.plist`).

The fixes of Q17, Q23 and Q24 are kept in AC13, AC19, AC14 and AC15. Those of Q16, Q18, Q19 and Q25 go with the links to #474. Q20 no longer holds: with the lock left in `mcp.rs`, *Concurrency* does not match (`spec.md`, *Risk*). Q21 and Q22 are about the old setup; what is left of them is AC23 and AC30.

### Q33: Which folder does `myna skill setup` write for Pi?

**Answer:** (a) Write nothing for Pi: `~/.agents/skills/myna/` already reaches it. The skill goes to `~/.agents/skills` always and to Claude Code's folder when found. The major agents (Claude Code, Codex, OpenCode, Pi) are all covered. (user)

Q32 says: when Pi is found, also write `~/.pi/skills/myna/`. The research ([`research/pi-skills-and-agent-detection.md`](research/pi-skills-and-agent-detection.md), from Pi's source and docs) found:

- Pi's own skills folder is `~/.pi/agent/skills`. It does not read `~/.pi/skills`.
- Pi also reads `~/.agents/skills`, which the command always writes.
- When two skills have the same name, Pi keeps the first and prints a warning.

The options:

- (a) Write nothing for Pi. `~/.agents/skills/myna/` already reaches it. This is AC22.
- (b) When `~/.pi/agent` exists, also write `~/.pi/agent/skills/myna/SKILL.md`. Pi then finds `myna` twice and warns on each start.
- (c) As Q32 says, `~/.pi/skills/myna/`. Pi never reads it.

Recommendation: (a). Pi gets the skill, with no second copy and no warning. The spec and the design are written on (a).

### Q34: Does `myna skill setup` write a folder for Hermes?

**Answer:** (a) No folder for Hermes. (user)

Q32 counts Hermes among the agents that read `~/.agents/skills`. The research found that Hermes reads `~/.hermes/skills`, and reads `~/.agents/skills` only when the user adds it to `skills.external_dirs` in `~/.hermes/config.yaml`. Whether Hermes accepts the same frontmatter was not checked.

- (a) No folder for Hermes. `README.md` does not name Hermes among the agents the skill reaches.
- (b) When `~/.hermes` exists, also write `~/.hermes/skills/myna/SKILL.md`.

Recommendation: (a). Q32 names three folders and Hermes' is not one of them, and its frontmatter is unchecked. The spec is written on (a).

### Q38: The pack still called Q33 and Q34 open

**Answer:** `spec.md`, `design.md` and `context.md` now give Q33 and Q34 as answered: the skill goes to `~/.agents/skills/myna/` always and to Claude Code's folder when found, with no folder for Pi or Hermes. Two questions are open, Q35 and Q37, and neither is blocking. (enrich)

- The Summary, *What changes*, *Must never happen*, *Out of scope*, the lead of the skill group, the design's opening and its Pi rule, and `context.md` said Q33 was open and blocking, or Q34 open.
- AC22 now covers Hermes too: with `~/.hermes/` there, nothing is written under it (Q34).
- AC36 and the design's *Docs* rule say that `README.md` does not name Hermes among the agents the skill reaches (Q34, option (a)), and that *Planned* gains no entry.
- The wiki entry in `context.md` names Q33 and Q34 beside Q32 for the folders.
- *Risk* now names Q37, whose recommended option (medium) is not the tier the spec gives (low).

### Q39: `--json` and the errors that leave stdout empty

**Answer:** AC16 now says it holds for every error of AC10, AC11 and AC19: with `--json`, stdout holds only the error object, and the "no command" error of AC13 has no JSON form. (enrich)

AC11 and AC19 said an error leaves stdout empty, and AC16 said an error with `--json` prints on stdout. Q12 settles it: an error with `--json` prints `{"error": …}` on stdout. A first word that is no command is refused before any option is read, so `--json` cannot apply to it.

### Q40: Two edges of where `myna skill setup` writes

**Answer:** Both follow from the design, and are now written down. (enrich)

- **`CLAUDE_CONFIG_DIR` is set and its folder is missing.** Claude Code is not found, and `~/.claude` is not tried: the design already said the folder is `CLAUDE_CONFIG_DIR` when that is set. AC21 and AC26 now say so. It is part of option (a) of Q35, so it changes if the owner answers Q35 otherwise.
- **`HOME` is not set.** `main.rs` prints one sentence, writes nothing and exits with code 1. With an empty home path the command would write `.agents/skills` under the folder it was run in, which *Must never happen* forbids. In `design.md` only: the tests pass the home folder as an argument, so no criterion can reach `main.rs` here.

### Q35: What does `myna skill setup` do at its edges?

**Answer:** (a) The command works with the switch off and never turns it on; one line per file written, exit 0; a folder that fails prints one sentence on stderr, the rest are still written, exit 1; `myna skill` with anything but `setup` prints `Run: myna skill setup`, exit 2; Claude Code's folder is `CLAUDE_CONFIG_DIR` when set, else `~/.claude`. Taken as recommended. (user)

Q32 and Q15 say where the command writes and that it can be run again. They leave these open:

- **The switch.** Does the command work while "Let your coding agents read your meetings" is off?
- **The output.** What it prints, and with which exit code.
- **A folder it cannot write.** Stop, or go on to the next folder?
- **`myna skill` with no `setup`, or with another word.**
- **Finding Claude Code.** `~/.claude` only, or the folder `CLAUDE_CONFIG_DIR` names when it is set?

- (a) All of these:
  - The command works with the switch off and with no data folder: it reads no meeting, and it never turns the switch on (AC27).
  - It prints one line per file written, and one line when Claude Code was not found. Exit code 0 (AC26).
  - A folder that fails prints one sentence on stderr with the path; the other folders are still written; exit code 1 (AC28).
  - `myna skill` followed by anything but exactly `setup` prints `Run: myna skill setup` and exits with code 2, as a wrong command does in Q11. The command has no `--json` (AC29).
  - Claude Code's folder is `CLAUDE_CONFIG_DIR` when set, else `~/.claude`, as the research recommends (AC21).
- (b) As (a), but the command refuses while the switch is off, with the sentence the ability commands print.

Recommendation: (a). The skill is what tells an agent to ask the user to turn the switch on, so installing it should not need the switch.

### Q37: Raise the tier to medium?

**Answer:** (a) Medium: the trial runs its medium panel, and the merge waits for `/factory approve 472`. Taken as recommended. (user)

The spec sets the tier to low, and a low job merges itself. No row of `risk.md` matches, but the CLI is a new way for meeting text to leave Myna, and the spec names that gap itself (*Risk*).

- (a) Medium: the trial adds its medium panel, and the merge waits for `/factory approve 472`.
- (b) Low, as the spec says: the job merges itself once the trial has no blocking charges.

Recommendation: (a). A new exit for meeting text is worth one look from the owner before it ships.

### Q41: How does `myna search` treat words that start with `--`?

**Answer:** (a) A `--` separator: every word after `--` is the query (`myna search -- the --json flag`), and `myna help` documents it. Without `--`, an unknown `--` word stays the error of AC19. Taken as recommended; added as AC38. (user)

Escalated from trial 1, charge C1 (and C7): `myna search skip --force` failed with "no option --force", and `myna search the --json flag` searched for "the flag", while MCP answered both queries, so the two sides disagreed. The options were (a) a `--` separator, (b) in `search` only, an unknown `--` word is part of the query, or (c) keep it and document it. (b) makes `myna search fix --limit` ambiguous; (c) leaves the CLI and MCP answering differently, against Q5.
