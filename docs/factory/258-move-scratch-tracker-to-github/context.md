# Context: #258

## Decisions and rules

- [ADR 0004: software factory](../../adr/0004-software-factory.md): GitHub Issues is the default tracker and `.scratch/` is a setting, so the scratch tracker option stays; runtime state stays in `.scratch/factory/`.
- [ADR 0002: agents as AI provider](../../adr/0002-agents-as-ai-provider.md): line 5 points at a local-ai research note and at the agents-provider map; both move, so the line is repointed.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md), *Jobs that change no code* and *Every step*: the gate is skipped, GitHub writes and the PR wait for the owner (`waiting: apply`), and the branch is pushed after every step as usual (Q11).
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): pack file names, `waiting: apply`, and `verify.md` rows that may be `waiting`.
- [`.claude/skills/factory/trackers/github.md`](../../../.claude/skills/factory/trackers/github.md): the `gh` forms, `Part of #<n>` for children, and the rule that issue bodies are public.
- [`.claude/skills/factory/trackers/scratch.md`](../../../.claude/skills/factory/trackers/scratch.md): borrows its conventions from `docs/agents/issue-tracker.md`; must stand alone once that file describes GitHub.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): `tracker: github` already; a no-code job records "gate skipped: no code changed".
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the tier rows; none above low matches.
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md): lines 16, 18 and 77 name `.scratch/` ticket paths and file architecture debt there; repoint to GitHub issues. `.scratch/trials/` stays.
- [`AGENTS.md`](../../../AGENTS.md): *Issue tracker*, *Worktrees* (what is copied into and back from a worktree), *Review* (`.scratch/trials/` stays), *Domain docs* (gains the wiki pointer).
- [`docs/agents/issue-tracker.md`](../../agents/issue-tracker.md): the file to rewrite; its wayfinding operations are the list AC26 checks.
- [`docs/agents/triage-labels.md`](../../agents/triage-labels.md): the five roles; `needs-triage` and `needs-info` don't exist as GitHub labels yet.

## Glossary

[`GLOSSARY.md`](../../../GLOSSARY.md) holds product terms only and none is redefined here. Use its words unchanged when an issue title or wiki page names a product concept. The job's own words (scratch file, public text, twin, row id) are defined in `spec.md`.

## Code and config

- [`.gitignore`](../../../.gitignore): lines 1-4 make `.scratch/myna/` and `.scratch/local-ai/` tracked and `local-ai/research/` local; that local folder becomes public when it moves to the wiki, so it is leak-checked.
- [`.config/wt.toml`](../../../.config/wt.toml): the `pre-remove` hook rsyncs a worktree's `.scratch/` back to the main checkout, which would restore deleted files; hence deletion in every worktree.
- worktrunk reads project hooks from the worktree it acts on (`wt -C <worktree> hook show`), so a worktree cut before this PR keeps the old hook and its tracked `.scratch/myna/` and `.scratch/local-ai/` until rebased. Worktrees today: the main checkout, this job's, and `trial-beta-26` (88 tracked files under `.scratch/`).
- [`scripts/worktree-setup.sh`](../../../scripts/worktree-setup.sh): copies ignored `.scratch/` files into each new worktree, so every worktree has its own copy of the scratch files.
- [`src-tauri/src/echo.rs`](../../../src-tauri/src/echo.rs): line 2 names the echo-bleed spec (repoint); lines 397-398 name local fixtures and a probe script that an ignored test needs (`keep`).
- [`src-tauri/src/title.rs`](../../../src-tauri/src/title.rs): line 1 names the meeting-title folder (repoint, comment only).
- [`README.md`](../../../README.md): lines 22 and 75 link `.scratch/myna/`.
- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): reads `.scratch/factory` and, for the scratch tracker, `.scratch/*/issues`; unchanged.
- `.impeccable/` (gitignored, local): `config.json` and `surfaces/*.md` name `.scratch/myna/prototype/`; repointed by `apply.sh`, not by the PR.

## GitHub, as of 2026-12-02

- 146 issues (32 open, #258 among them) and 16 milestones, all open: story milestones titled `NN · Name`, four `Refactor: …`, `Stats for nerds`, `UI polish (unslop)`.
- Labels present: `ready-for-agent`, `ready-for-human`, `wontfix`, `in-factory`, `wayfinder:map|grilling|prototype|research|task`. Issue #82 is the existing example of a map as a milestone's parent issue.
- `gh issue list` returns 30 issues unless `--limit` is given.
- Existing wayfinder issues carry no triage label when open and unclaimed (#108) or closed (#109).
- An issue body holds at most 65,536 characters; the largest scratch markdown file is about 42,000.
- GitHub limits content creation per minute and per hour, and its issue search lags behind writes; both shape `apply.sh`.

## Scratch files, as of 2026-12-02

- 51 feature folders. Ticket `Status:` values in use: `resolved` (with and without a PR number), `open`, `needs-triage`, `ready-for-human`, `claimed`.
- All 35 tickets in `.scratch/local-ai/issues/` are `resolved`.
- Folder shapes: tickets with neither spec nor map in `architecture`, `meeting-playback`, `qol`, `speaker-editing`; both a spec and a map in `echo-bleed`, `markdown-to-folder`, `meetings-mcp`; spec only in `deepgram-stt`; tickets named `issue.md` in `unslop-ui/settings-v2/`. Also `Status: draft` (one file) and `ready-for-agent`.
- 278 markdown files and about 1,000 other files (outside `factory/`, `trials/`, `node_modules/`). Tracked: 88, one of them `.scratch/myna/.DS_Store`.
- Non-markdown files sit mostly in `story-18`, `unslop-ui`, `rules-cleanup` (fixtures), `settings-prototype`, `shots`, `myna/prototype`, `meeting-settings-ux` and `echo-bleed` (fixtures, probe).
- `.scratch/factory/design.md`, *First job*: the original sketch of this migration.
