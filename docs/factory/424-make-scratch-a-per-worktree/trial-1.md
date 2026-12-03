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
