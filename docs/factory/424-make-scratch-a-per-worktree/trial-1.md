# Trial 1: job 424, round 1

Target: `b7f06b7..HEAD` on `factory/424-make-scratch-a-per-worktree`. Spec: `spec.md` (AC1–AC43). Factory mode.

## 1. Tier

**Low.** No row of `risk.md` matches the changed lines: the factory dashboard server (not the app), the resume hook, `scripts/worktree-setup.sh` and `.config/wt.toml` (not `release.sh`), skills and docs, two wiki files, and the pack's `apply.sh`, which moves and deletes the factory's local files (not Myna user data: no meetings, transcripts or recordings).

Roster: architecture, security, evidence. Security hunts the general list plus `apply.sh` (deletes) and the receiver/watcher path change.

Precedents: **P1** (`docs/factory/**/apply.sh`, `scripts/**`) and **P3** (`factory/dashboard/**`, `scripts/**`) apply as standing charges. P2 doesn't.

Owner approval of `migration.md` (Q11) recorded before the trial. Foreman check: all 87 `delete` rows byte-identical to their `62e9769^` blob; the two `wiki` files grep clean for paths, emails and keys.

## 2. Testimony

### Author witness

The oath in `build.md`, Round 1.

### Fresh witness

1. **Architecture.** Before: the factory's local state lived in `.scratch/factory/` (`<id>/state.md`, `<id>/handoff.md`, `main.md`, `design.md`, `otel/<session>.jsonl`), gitignored, copied into each worktree by `scripts/worktree-setup.sh` and rsynced back by `.config/wt.toml`'s `pre-remove` with hand-written excludes. After: state lives in `factory/state/` in the main checkout, gitignored and never copied. `server.mjs` has a `STATE = "factory/state"` constant used by `readStates`, `jobRecords`, `rewatch`, `/api/jobs` (`main.md`) and the OTLP `receive`. `backlog()` is exported and GitHub-only; the scratch tracker is deleted. The resume hook reads `$main/factory/state/*/state.md` (`main` = first `git worktree list` entry). `worktree-setup.sh` copies `.env.local` and the `[env]` section of main's `mise.local.toml` (awk), pins cmake, runs `pnpm install`; no `.scratch/`, no `.impeccable/`. `wt.toml` loses the rsync; AGENTS.md *Worktrees* holds the copy rules; skills, `format.md`, router and ADR re-pointed. OTel setup docs move to `mise.local.toml` `[env]`. One-time `apply.sh` (node via `sh`) moves `.scratch/factory/*` to `factory/state/` and deletes `migration.md` rows only when the hash still matches `migration.sha256`; `keep` rows stay.
2. **Why this approach.** From the diff alone: one gitignored folder in the main checkout, read by the main checkout's path. Alternatives (more excludes, state under `.git/` or `~`, committing state): don't know why rejected. `apply.sh`: hash-guarded deletes, link-then-unlink to never overwrite, refuses `--apply` while the dashboard is up.
3. **Assumptions.** Main checkout = first `git worktree list` entry / `git-common-dir/..` (bare repo breaks it). Dashboard reachable on the `config.md` port (another port would let `--apply` run while it writes). `mise.local.toml` `[env]` really turns telemetry on (unverified by me). `migration.md` hashes match real files (mismatch → "left"). Same filesystem for hard links. Worktrees cut before this change keep an old `.scratch/` and no `factory/state/`; a job whose state is only in a worktree is invisible. **An old `pre-remove` hook still configured in an existing worktree could copy `.scratch/` back.**
4. **Races & failure.** A factory session writing during `--apply` is not checked (only the dashboard). Concurrent runs blocked by a mkdir lock in `.git/`, never taken over. Crash: lock left, next run refuses until deleted; half link/unlink finished on re-run; `.jsonl` on both sides merged old-first via tmp+rename. Between merge and `--apply`, hook and dashboard see no jobs (blindness, not loss). No Myna app storage touched. **Exit 1 whenever anything is "left", so a successful migration with leftovers looks like a failure.**
5. **Proof.** Ran `apply.sh --self-test`: `25 passed, 0 failed: PASS`. Ran the dry run on the real main checkout: `22 to move, 89 to delete, 0 left` (87 delete + 2 wiki = 89). Node tests: not run by me. Manual checks: `wt switch --create` leaves no `.scratch/`/`factory/state/`, `.env.local` and `[env]` present; dashboard lists jobs from `factory/state/`.
6. **Blast radius.** Dashboard (jobs, analytics, OTLP), resume hook, foreman/handoff flow, router: all re-pointed. One stale mention: `.claude/skills/to-tickets/SKILL.md:62` (local-file tickets under `.scratch/<feature>/issues/`). Trial record path, release skill and AGENTS.md updated. Side effects: scratch tracker removed; `.scratch/` and `.impeccable/` no longer copied; `apply.sh` deletes `.scratch/local-ai`, `.scratch/myna`, `.scratch/research`, `.scratch/factory/design.md` with wiki copies committed.
7. **Not tested.** Node tests, `pnpm check`, clippy (by me). `--apply` on real data. `mise` `[env]` enabling OTel in a fresh launch. A real `wt switch`/`wt remove` end to end. A live dashboard reading `factory/state/` during a job. Bare repo / unusual layout. The 89 deletions vs their wiki copies (trusted the hash list).

## 3. Leads

| Q | Agree? | Lead |
|---|---|---|
| 1 | agree | — |
| 2 | agree (fresh witness can't see the why; the author's reasons are consistent with the code) | — |
| 3 | partly | **L1:** worktrees cut before this change (the #422 worktree today) still carry the old `.config/wt.toml` with the `pre-remove` rsync. If worktrunk runs the removed worktree's hook, `wt remove` of such a worktree after `apply.sh` copies its `.scratch/` back into main, recreating `.scratch/factory/<id>/…` that nothing reads, and possibly the deleted pre-#258 folders. **L2:** author assumption (c): an existing `[tools]` table without cmake gets a second `[tools]` header (invalid TOML). |
| 4 | partly | **L3:** only the dashboard is checked before `--apply`; a running foreman (#422's) is covered only by the owner's confirmation (AC36). **L4:** exit 1 whenever a row is "left" (fresh witness) — is that the spec's contract? **L5:** merge-to-apply window: the merged dashboard/hook see no jobs. |
| 5 | differ on counts | **L6:** dry run counts differ (author 21 to move, fresh 22): check the difference is only files created since (this job's handoff/state). |
| 6 | partly | **L7:** `.claude/skills/to-tickets/SKILL.md:62` still says tickets live under `.scratch/` (AC17 allows it as vendored, unchanged; does it contradict "tmp only"?). |
| 7 | — | **L8:** `wt` end to end ran once by hand, not repeatable. **L9:** the health check against the real dashboard port untested (self-test uses its own server). **L10:** EXDEV across filesystems. **L11:** `mise` `[env]` enabling OTel in a fresh launch (foreman verified A/B before this job, not in this diff's tests). |
