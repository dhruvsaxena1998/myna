# Trial 1: job 405, round 1

Target: `$(git merge-base main HEAD)..HEAD` on `factory/405-record-each-jobs-usage-through`. Spec: `spec.md` (AC1–AC39). Factory mode.

## 1. Tier

**Low.** No row of `risk.md` matches the changed lines: `factory/dashboard/server.mjs` and its tests (the factory's local dashboard, not the app: no `#[tauri::command]`, storage, sandbox or extension), a recorded fixture under `factory/dashboard/fixtures/otel/`, factory skill and format docs, `.claude/factory/config.md`, ADR 0004, and an exclude added to `scripts/worktree-setup.sh` and `.config/wt.toml` (not `scripts/release.sh`).

Roster: architecture, security, evidence. No ui/ux (no `src/routes/`, `.svelte` or `extension/`). Security hunts the general list only; its brief adds the receiver (HTTP input on localhost) and the committed fixture (leaks, Q13).

Precedents: P1 (paths `scripts/**`) matches `scripts/worktree-setup.sh`; it goes to every prosecutor as a standing charge to check. P2 doesn't match.

Foreman pre-check of the fixture (before the trial, since the branch is already pushed): every identity attribute (`user.email`, `user.id`, `user.account_id`, `user.account_uuid`, `organization.id`, plan, seat type, request ids, prompt, response, tool input and parameters, plugin, marketplace and MCP server names) holds `redacted` or `user@example.com`; no home path or email found by grep. Left in: OS version, CPU arch, terminal type, Claude Code version.

## 2. Testimony

### Author witness

The oath in `build.md`, Round 1.
