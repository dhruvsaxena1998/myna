# Agent skills and MCP setup in Claude Code and Codex CLI

Checked on 2026-12-07. Versions: Claude Code 2.1.337 (installed on this machine), Codex CLI 0.174.0 (latest GitHub release, 4 Dec 2026; not installed here, so no Codex command was run).

Every fact below comes from the vendor's own docs or source. A fact marked "not found" has no primary source that states it.

## Summary

- Both agents read a skill folder from the user's home. The folders differ: Claude Code reads `~/.claude/skills/`, Codex reads `~/.agents/skills/`. Claude Code does not read `~/.agents/skills/`. One install cannot serve both.
- Both agents follow a symlinked skill folder.
- Both have `<agent> mcp add <name> -- <command> [args...]`. Claude Code needs `--scope user` for a user-level server. Codex has no scope flag and always writes its global config.
- Neither vendor documents an install path for the binary on macOS beyond the installer defaults below.

## 1. Claude Code

### Skills folder

- User-level path: `~/.claude/skills/<skill-name>/SKILL.md`. It applies to all projects on the machine. Source: [Claude Code skills](https://code.claude.com/docs/en/skills).
- Frontmatter: no field is required. The page says "All fields are optional. Only `description` is recommended." `name` defaults to the directory name. Frontmatter must start on the first line of the file with `---`. An unknown field is ignored without an error.
- The Agent Skills standard asks for more: `name` and `description` both required, `name` 1 to 64 characters of lowercase letters, digits and single hyphens, equal to the directory name, and `description` 1 to 1024 characters. Source: [Agent Skills specification](https://agentskills.io/specification). A skill that meets this standard loads in both agents.
- Claude Code shows `<` and `>` in a description as `&lt;` and `&gt;`. Use `[branch]`, not `<branch>`.
- Claude Code caps each skill's listing text (description plus `when_to_use`) at 1,536 characters by default.
- Malformed YAML does not stop the skill from loading. It loads with empty metadata, so Claude cannot match it by description.
- `claude plugin validate ~/.claude/skills` finds `SKILL.md` files whose frontmatter does not parse (Claude Code 2.1.233 or later).

### `claude mcp add`

Source: [Claude Code MCP](https://code.claude.com/docs/en/mcp).

```bash
claude mcp add [options] <name> -- <command> [args...]
claude mcp add --transport stdio --scope user myna -- /abs/path/myna mcp
```

- `--scope` takes `local` (default, stored in `~/.claude.json` for the current project), `project` (`.mcp.json`) or `user` (all projects, stored in `~/.claude.json`). Short form `-s`.
- `--` separates Claude's options from the server command. The page says everything after `--` "is passed to the server untouched". Without it, Claude Code parses the server's flags as its own.
- Put all options before the server name. Do not put `--env` directly before the name: the CLI reads the name as another `KEY=value` pair. Put `--transport stdio` between them.
- `claude mcp list`, `claude mcp get <name>` and `claude mcp remove <name>` exist. A scoped entry removes with `claude mcp remove <name> --scope <scope>`.
- `claude mcp list` checks health: `Connected`, `Needs authentication` or `Failed to connect`.
- Not found in the first 100,000 characters of the page: what `claude mcp add` does when the name already exists. Test it with 2.1.337 before relying on it. Safe plan: run `claude mcp remove myna --scope user`, then add.

### Detecting that Claude Code is installed

Source: [Advanced setup](https://code.claude.com/docs/en/setup).

- The binary is `claude`.
- Native installer (recommended, `curl -fsSL https://claude.ai/install.sh | bash`): `~/.local/bin/claude`, a symlink into `~/.local/share/claude/versions/<version>`. On this machine the link points to `.../versions/2.1.337`. The installer updates it in place.
- Homebrew: `brew install --cask claude-code` (stable) or `claude-code@latest`. The docs do not give the resulting path. Homebrew's default bin folders are `/opt/homebrew/bin` (Apple Silicon) and `/usr/local/bin` (Intel). This is general Homebrew behaviour, not a Claude Code doc.
- npm: `npm install -g @anthropic-ai/claude-code@latest`. The path depends on the user's npm prefix. The docs do not name one.
- The Desktop app is a separate download. The docs do not say it puts a `claude` binary on disk.
- A user can replace `~/.local/bin/claude` with their own launcher script. The updater leaves it alone. A check that the path exists and is executable still works. A check that it is a symlink does not.
- `claude --version` prints a line such as `2.1.337 (Claude Code)`. `claude doctor` prints read-only install diagnostics.
- `~/.claude/` also exists when only the Desktop app, the VS Code extension or the JetBrains plugin is installed. So a `~/.claude` folder does not prove the CLI is installed. Check for the binary.
- A GUI app starts with a minimal PATH, so test the absolute candidates above. Not found in any doc: a statement that lists every place the binary can be. Treat the list as a best-effort search, and add a login-shell lookup (`zsh -lc 'command -v claude'`) as a fallback. That fallback is an engineering suggestion, not a vendor statement.

## 2. Codex CLI

### Skills

Source: [Build skills](https://learn.chatgpt.com/docs/build-skills) (`developers.openai.com/codex/skills` redirects there with a 308).

- Codex supports Agent Skills. The page says skills "build on the open agent skills standard".
- Locations Codex scans:
  - `$CWD/.agents/skills`, `$CWD/../.agents/skills` inside a Git repo, and `$REPO_ROOT/.agents/skills`
  - User: `$HOME/.agents/skills`
  - Admin: `/etc/codex/skills`
  - System: bundled with Codex (`skill-creator`, `skill-installer`)
- The page does not mention `~/.codex/skills`. Do not write there.
- Frontmatter: "The `SKILL.md` file must include `name` and `description`."
- Skills with the same `name` are not merged. Both can appear. Use a distinct name, for example `myna`.
- Symlinks: "Codex supports symlinked skill folders and follows the symlink target when scanning these locations."
- A skill may include a `scripts/` folder. The page advises "Prefer instructions over scripts unless you need deterministic behavior or external tooling."

### `codex mcp add`

Sources: [Codex MCP](https://learn.chatgpt.com/docs/extend/mcp?surface=cli) (`developers.openai.com/codex/mcp` redirects there) and the CLI source, [`codex-rs/cli/src/mcp_cmd.rs`](https://github.com/openai/codex/blob/main/codex-rs/cli/src/mcp_cmd.rs) on `main`, read 2026-12-07.

```bash
codex mcp add <server-name> [--env VAR=VALUE]... -- <command> [args...]
codex mcp add myna -- /abs/path/myna mcp
```

- It exists. The docs example is `codex mcp add context7 --env MY_ENV_VAR=MY_ENV_VALUE -- npx -y @upstash/context7-mcp`.
- Source: the `command` field is a `Vec<String>` with `trailing_var_arg = true`, first element the binary, the rest its args. `--env` is stdio only.
- Source: there is no scope flag. `run_add` always writes the global config and prints "Added global MCP server '{name}'."
- Source: a server name may hold letters, digits and `-`, `_`, `:`, `@`, `/`, `.`.
- The global config is `~/.codex/config.toml`. A server there looks like `[mcp_servers.myna]` with `command` and `args`. The docs also allow a project `.codex/config.toml` for trusted projects.
- `codex mcp list` is in the docs and takes `--json`. `codex mcp get <name>` (takes `--json`) and `codex mcp remove <name>` are in the source but not in the docs page. Removing a missing name is not an error.
- Not found: what `codex mcp add` does when the name already exists. The source file read does not show it. Test it. Safe plan: run `codex mcp remove myna`, then add.

### Detecting that Codex is installed

Source: [README](https://github.com/openai/codex/blob/main/README.md).

- The binary is `codex`.
- Install routes: `npm install -g @openai/codex`, `brew install --cask codex`, and `curl -fsSL https://chatgpt.com/codex/install.sh | sh`. Manual download from GitHub Releases ships `codex-aarch64-apple-darwin.tar.gz` or `codex-x86_64-apple-darwin.tar.gz`. The user renames the extracted binary to `codex` and places it anywhere.
- Not found: the install script's target folder, and the Homebrew or npm path. Neither doc names one. Homebrew and npm paths follow the same general rules as for Claude Code above.
- `~/.codex/` exists after Codex has run. It does not prove the CLI is installed (Codex also ships as an app and IDE extension, and the docs do not say they share the folder). Check for the binary.
- `codex --version` was not run here, because Codex is not installed on this machine.

## 3. A shared skills folder

- Codex reads `$HOME/.agents/skills`. Claude Code does not. Its skills page lists only the enterprise, personal (`~/.claude/skills`), project, nested, additional-directory, plugin and claude.ai locations, and has no mention of `~/.agents`. The page text past character 100,000 was also read for troubleshooting only. It says nothing about `~/.agents`.
- So no single real folder serves both. Two ways to keep one copy of the files:
  - Write the skill once to a Myna-owned folder and symlink it into `~/.claude/skills/myna` and `~/.agents/skills/myna`. Both agents follow symlinks (sources above). Claude Code loads the skill once even when several locations point at the same target.
  - Write a real folder to each place.
- `~/.agents/skills` already exists on this machine and holds a skill (`rex`) from another tool. So other tools also write there. Never replace or delete the folder. Add only the `myna` entry.
- Skill names do not collide across the two folders because each agent reads only its own.

## 4. What can make a symlinked skill or an absolute-path call fail

- Symlinks: both vendors document support for a symlinked skill folder. Claude Code's wording covers the enterprise, personal and project locations: "a `<skill-name>` entry ... can be a symlink to a directory elsewhere on disk". Plugin skills "handle symlinks differently", which does not apply to a skill in `~/.claude/skills`.
- A symlink to a folder inside the app bundle or app data breaks when the app moves, updates or is deleted. The link then dangles and the skill vanishes or fails to load. This follows from how symlinks work, not from a vendor doc. Prefer copying the files into the agent's folder, or a symlink to a stable per-user folder that Myna rewrites on each launch.
- Not found: any vendor statement on a dangling symlink, or a tested symlink to a file (as opposed to a folder). Both vendors document a symlinked folder. Link the folder, not `SKILL.md`.
- Absolute path of the `myna` binary in the skill body: neither vendor forbids it. Claude Code's own recommendation for a bundled script is the variable `${CLAUDE_SKILL_DIR}`, and the `allowed-tools` rule `Bash("${CLAUDE_SKILL_DIR}/scripts/render.sh" *)` matches the exact command the body tells Claude to run, so it runs without a prompt. For a command outside the skill folder, no source says an absolute path is blocked. The user's permission rules still apply, so the first call may ask for approval. The `allowed-tools` field is marked experimental in the standard, and support varies by agent.
- The `myna` path changes if the user moves the app. A skill that hard-codes the path then fails with "no such file". A skill that calls `myna` by name relies on the user's PATH, which a GUI-launched agent may not have. The MCP command has the same limit, because `claude mcp add` and `codex mcp add` store the path text as given. This is an engineering consequence, not a vendor statement. Re-run setup when the app path changes.
- Code-signing and quarantine on the `myna` binary are outside both vendors' docs. Not researched.

## Gaps

- Claude Code `mcp add` behaviour on an existing name: not found in the part of the page read (first 100,000 of 191,057 characters).
- Codex `mcp add` behaviour on an existing name: not found.
- Install paths for the Codex binary (script, Homebrew, npm) and for the Claude Code Homebrew and npm builds: not documented. Only `~/.local/bin/claude` for the Claude Code native installer is.
- `codex mcp` commands were not run, since Codex is not installed on this machine. The syntax comes from docs and source, not a run.
- Whether Codex reloads skills without a restart, and whether Claude Code does for a new folder added after launch: not checked.
