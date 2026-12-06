## Open

### Q11: What are the CLI commands called, and what does a wrong one do?

**Blocking:** no — names only: the skill and `myna help` are written from the same list, so a later rename is one edit.

- (a) Short names: `myna list`, `myna search <words>`, `myna transcript <id>`, `myna summary <id>`. An ability's required argument is positional; every other argument is `--<name> <value>` with the MCP argument's name (`--since`, `--until`, `--app`, `--limit`, `--from`, `--to`), and `--original` is a bare flag. `myna help` and `myna --help` print the commands. A first word that is no command and does not start with `-` prints `myna has no command "<word>". Run: myna help` and exits with code 2, so an agent's typo never opens the app. `myna` with no argument, or with an argument that starts with `-`, opens the app as today.
- (b) The MCP tool names as they are: `myna list_meetings`, `myna get_transcript 2`.
- (c) A noun first, as #250 sketched: `myna meetings list|search|show`.

Recommendation: (a). The names are short to type and each maps to one tool.

### Q12: What does `--json` print?

**Blocking:** no — a field name is a small detail, nothing is stored, and the skill teaches the text form.

- (a) One JSON object on stdout with the same data as the text, in fields. `list`: `{"meetings": [{"id", "title", "started", "duration_ms", "app", "speakers", "state", "link"}]}`. `search`: `{"hits": [{"meeting", "title", "date", "where", "speaker", "time", "snippet", "link"}]}`. `transcript`: `{"meeting": {…}, "lines": [{"speaker", "time", "text"}], "more_from"}`. `summary`: `{"meeting": {…}, "template", "created", "text"}`. `started` and `created` are local `YYYY-MM-DD HH:MM`, times are `hh:mm:ss`, and a value that is missing is `null`. An error prints `{"error": "<the sentence>"}` on stdout and exits with code 1. The MCP tools keep returning text only.
- (b) A wrapper around the text: `{"text": "…"}`.
- (c) (a), and the MCP tools return the same object as structured content too.

Recommendation: (a). A script gets fields to read, and the MCP side stays as agents use it today. (c) can follow in the job that adds more tools.

### Q13: What does a `myna://` link look like, and where does the output carry one?

**Blocking:** no — the form is a detail, and the links are new, so nothing depends on them yet.

- (a) `myna://meeting/<id>` opens the meeting, and `myna://meeting/<id>?t=hh:mm:ss` opens its transcript at the first line that starts at or after that time, as a time in the Summary does today. The output carries one link per meeting and one per search hit: at the end of each meeting line (`list`, and the first line of `transcript` and `summary`), and on its own line under each search hit, with `?t=` when the hit is a transcript line. Transcript lines carry no link: the server's instructions and the skill say how to make one from a line's time. A link to a meeting that does not exist opens the Meetings list with `There's no meeting #<id>.` A link Myna cannot read opens the main window and nothing else.
- (b) (a), and every transcript line carries its own link.

Recommendation: (a). A link on every line would take about a quarter of the 40,000 characters a transcript answer may hold.

### Q14: What does Settings show for an agent that is not installed?

**Blocking:** no — a small UI detail in one component.

- (a) No button for that agent. The "How to connect" button that opens the guide on GitHub stays for everyone, as today, and the guide holds the lines to copy.
- (b) The lines to copy for that agent, inside Settings, as #250 first planned. Today's Settings does not have them: they moved to the guide.

Recommendation: (a). Q10 says "as today", and today's row is the guide button.

### Q15: What does setup do when something is already there?

**Blocking:** no — the recommended option never overwrites a file that is not Myna's, and a later change is small.

- (a) Setup can be run again. A `~/.local/bin/myna` that is a symlink is replaced. One that is a regular file or a folder is left alone, and Settings says `~/.local/bin/myna is already there and isn't Myna's link. Move it, then try again.` In each agent's skills folder Myna writes only `myna/SKILL.md` and never deletes anything. For MCP, Myna runs the agent's `mcp remove myna` and then its `mcp add`, because neither agent documents what `mcp add` does with a name that exists. There is no uninstall button in this job.
- (b) As (a), but an existing `myna` MCP entry is left alone and Settings says it is already added.

Recommendation: (a). After the app moved, running setup again repairs the path in all three places.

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

### Q6: How does `myna` get on the PATH?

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

### Q9: Which agents does the skill install into?

**Answer:** (a) Claude Code and Codex, each only when that agent is installed. Taken as recommended. (user)

- (a) Claude Code (`~/.claude/skills/myna/`) and Codex (its user skills folder), each when that agent is installed.
- (b) Claude Code only.

Recommendation: (a). The exact Codex path gets checked against its docs before the build.

### Q10: What does one-click MCP setup do?

**Answer:** (a) Runs the agent's own command (`claude mcp add`, `codex mcp add`); Myna never edits an agent's config file. Taken as recommended. (user)

- (a) Runs the agent's own command: `claude mcp add myna -- <path> mcp`, and `codex mcp add` for Codex. Myna never edits an agent's config file itself. An agent that isn't installed shows the copy lines as today.
- (b) Myna writes the agent's config files directly.

Recommendation: (a). The agent's own command keeps its config valid.
