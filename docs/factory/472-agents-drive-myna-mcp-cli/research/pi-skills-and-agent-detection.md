# Pi's skills folder, other agents, and detecting installed agents

Checked 2026-12-07. Pi: `@mariozechner/pi-coding-agent` 0.73.1 (npm `latest`), docs and source read on `main` of `badlogic/pi-mono`. Claude Code docs read as served that day (no version stated). OpenCode and Hermes docs read as served that day (no version stated).

## Short answer

- Pi's user skills folder is `~/.pi/agent/skills`, not `~/.pi/skills`. Pi also reads `~/.agents/skills`. So writing `~/.agents/skills/myna/` already covers Pi, and a write to `~/.pi/skills` would never be read.
- OpenCode reads `~/.agents/skills`. Hermes does not by default; the user must add it to `skills.external_dirs`.
- To detect Claude Code or Pi, check for the config folder (`~/.claude`, `~/.pi/agent`). Pi's folder is created on first launch. Whether `~/.claude` can exist for someone who never ran Claude Code is not documented.

## 1. Pi

- User skills: `~/.pi/agent/skills`. The source builds the user skills path as `join(globalBaseDir, "skills")`, with the comment "User skills from ~/.pi/agent/". The agent directory is `~/.pi/agent`, moved by the `PI_CODING_AGENT_DIR` environment variable or `--agent-dir`. Source: [`config.ts`](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/config.ts), [`package-manager.ts`](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/core/package-manager.ts) (around lines 2693 to 2801).
- Also read: `~/.agents/skills` (user) and `.agents/skills` (project, searched from the working directory up to the repo root). Source: the same `package-manager.ts` (`userAgentsSkillsDir = join(getHomeDir(), ".agents", "skills")`) and [`docs/skills.md`](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/skills.md), which says Pi reads `~/.agents/skills/`.
- Discovery is recursive: "Directories containing `SKILL.md` are discovered recursively" (`docs/skills.md`).
- Duplicates: if two skills share a name, Pi keeps the first found and warns (`docs/skills.md`). Writing `myna` to both `~/.agents/skills` and `~/.pi/agent/skills` would trigger that warning.
- Frontmatter: `name`, `description`, `license`, `compatibility`, `metadata`, `allowed-tools` (parsed, ignored), `disable-model-invocation`. No field is marked required, but "declared skills without descriptions are not loaded", so `description` is required in practice. `name`: lowercase letters, digits and hyphens, no leading, trailing or consecutive hyphens, at most 64 characters; description at most 1024. Pi does not require `name` to match the folder, but other agents may, so match it. Source: `docs/skills.md`.
- Extra paths can be set in Pi's `settings.json` under `skills` ([`docs/settings.md`](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/settings.md)).

## 2. OpenCode and Hermes

- OpenCode reads, globally: `~/.config/opencode/skills`, `~/.claude/skills` and `~/.agents/skills`. Project: `.opencode/skills`, `.claude/skills`, `.agents/skills`. Source: [opencode.ai/docs/skills](https://opencode.ai/docs/skills/). It reads `~/.claude/skills` too, so a Claude write also reaches OpenCode.
- Hermes: primary folder `~/.hermes/skills/`. `~/.agents/skills` is not a default location. It is read only if the user adds it under `skills.external_dirs` in `~/.hermes/config.yaml`; missing paths are skipped silently. Project-local `.hermes/skills/` and `.agents/skills/` load only after `hermes skills trust`. Source: [Hermes skills guide](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills). To reach Hermes, `myna skill setup` would have to write `~/.hermes/skills/myna/`.

## 3. Detecting Claude Code and Pi

- Claude Code: `~/.claude` holds its user settings, skills and data; `CLAUDE_CONFIG_DIR` moves it. `~/.claude.json` is created when a session or a subcommand like `claude auth status` starts, but not for `--version` or `--help`. Source: [Explore the .claude directory](https://code.claude.com/docs/en/claude-directory). The docs do not say when `~/.claude` itself first appears, so "exists only after first use" is not confirmed from a primary source.
- Pi: `~/.pi/agent` is the agent dir (`PI_CODING_AGENT_DIR` moves it). On the owner's machine, `~/.pi/agent` holds `auth.json`, `models-store.json`, `settings.json`, `sessions/` and `bin/`, all dated the day Pi was first used. That is an observation, not a documented guarantee. Pi's docs do not state when it creates the folder.
- Binary on PATH: simple, but misses installs that are not on the PATH a GUI app sees. Myna is a Tauri app, and a macOS GUI process gets a short PATH, not the login shell's. On the owner's machine `claude` is in `~/.local/bin` and `pi` is a mise shim in `~/.local/share/mise/shims`; a GUI PATH may lack both. (The CLI run from a terminal would see them.)
- Recommendation: use the config folder as the signal (`~/.claude`, `~/.pi/agent`, honouring `CLAUDE_CONFIG_DIR` and `PI_CODING_AGENT_DIR`), not the PATH. It does not depend on how the binary was installed. The cost is a folder that outlives an uninstall, which is harmless here: a skill written there is simply unused.

## Not found

- Whether `~/.claude` or `~/.pi` exists for someone who installed but never ran the agent. No primary source states it.
- Version numbers for the OpenCode, Hermes and Claude Code docs pages.
- Whether Hermes' `~/.hermes/skills` accepts the same `SKILL.md` frontmatter as Pi (not checked).
