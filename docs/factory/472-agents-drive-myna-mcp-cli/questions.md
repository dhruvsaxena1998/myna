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
