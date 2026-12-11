# Connect your coding agent to your meetings

Myna can let the agents you work in (Claude Code, Codex and others) list, search and read your meetings. It works whether Myna is open or not, and it is read-only: an agent can't change anything.

1. In Myna, open **Settings › General › Your coding agents** and turn on **Let your coding agents read your meetings**. It is off until you do. Turning it off stops every agent at once.
2. Add Myna to your agent: with the `myna` command and its skill, or over MCP. Both give the same four abilities.

What an agent reads goes to that agent's AI provider. Lines left out of your notes (said while muted, or the call heard back through your speakers) are never returned.

## The `myna` command

1. In **Settings › General › Your coding agents**, click **Install command-line tool**. It puts `myna` in `~/.local/bin`, with no admin password.
2. In Terminal, run `myna skill setup`. It writes the Myna skill, which teaches the command to Claude Code, Codex, OpenCode and Pi.

If Terminal says `command not found: myna`, `~/.local/bin` isn't on your PATH. Add it, then open a new Terminal window:

```sh
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
```

Then try `myna list`. Run `myna help` for every command.

## Over MCP

The agent starts Myna's own app file with the word `mcp`.

### Claude Code

Run this in Terminal:

```sh
claude mcp add myna -- /Applications/Myna.app/Contents/MacOS/myna mcp
```

### Codex

Add this to `~/.codex/config.toml`:

```toml
[mcp_servers.myna]
command = "/Applications/Myna.app/Contents/MacOS/myna"
args = ["mcp"]
```

### Other agents

Myna is an MCP server over stdio. Give your agent this command, with the argument `mcp`:

```
/Applications/Myna.app/Contents/MacOS/myna
```

If Myna isn't in your Applications folder, use the path to where it is, ending in `Myna.app/Contents/MacOS/myna`.

## What the agent can do

| Tool | What it gives |
|---|---|
| `list_meetings` | Your meetings, newest first. Can filter by date and by app. |
| `search_meetings` | Full-text search over transcripts, titles and summaries. |
| `get_transcript` | What was said in one meeting, with speakers and times. Long meetings come in parts. |
| `get_summary` | A meeting's summary, the version you have on show. |

Try asking your agent: "What did we decide in yesterday's standup?"
