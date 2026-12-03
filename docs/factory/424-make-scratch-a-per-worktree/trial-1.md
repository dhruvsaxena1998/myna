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

## 4. Charges

Phase zero: `verify.md` Round 1, 40/43 proved, AC36–AC38 waiting for after apply, no manual rows. Weak proofs noted by Evidence: AC5 (a `safeJoin` regression is caught only by its unit test), AC15 (static), AC12 (`mise env` through a fake mise), AC17 (extra `.scratch` lines in test files, all fixtures or negative asserts).

Leads: L1 no charge (`wt hook --help`: project config is read from the worktree the command runs in; `wt remove` runs from main, whose `wt.toml` has no `pre-remove` after the pull). L2 → C4. L3 → C5, C20. L4 no charge (spec requires non-zero exit when anything is left). L5 no charge (spec accepts it, Q7). L6 no charge (dry run is computed from disk; the extra file is this job's handoff, written after the builder's run). L7 → C3, C2. L8 no charge (AC15 proved statically; the builder's hand run is in `build.md`). L9 → C20. L10 no charge (`linkSync` throws, lock released, re-run finishes). L11 no charge (outside this diff's code; the foreman's A/B check is in `questions.md`).

### C1: the worktree copy rule is restated outside AGENTS.md, which says it is "written only here"
- prosecutor: architecture
- class: quality
- where: .claude/skills/trial/SKILL.md:18; .claude/skills/factory/SKILL.md:88; .claude/skills/factory/format.md:18; AGENTS.md *Review* bullet
- evidence: AGENTS.md *Worktrees* says "These are the copy rules, written only here"; the same rules appear in four other places, which go stale when one changes.
- experiment: none

### C2: stale `.scratch/factory/` paths in the two wiki docs this diff adds
- prosecutor: architecture
- class: quality
- where: docs/wiki/factory/design.md:33, :61, :71; docs/wiki/factory/393-factory-analytics-tooling.md:47
- evidence: `grep -n '\.scratch' docs/wiki/factory/*.md` shows `.scratch/factory/<id>/state.md`, `.scratch/factory/main.md`, `.scratch/factory/<id>/usage.json`, copied verbatim from the old files.
- experiment: none

### C3: the vendored to-tickets skill still sends local-file tickets to `.scratch/<feature>/issues/`
- prosecutor: architecture
- class: architecture-debt
- where: .claude/skills/to-tickets/SKILL.md:62
- evidence: contradicts AGENTS.md's "`.scratch/` is tmp"; vendored, so out of scope under AC17. Fix belongs in `to-tickets/SOURCE.md` as a recorded override.
- experiment: none

### C4: `worktree-setup.sh` can append a second `[tools]` table (invalid TOML)
- prosecutor: architecture
- class: quality
- where: scripts/worktree-setup.sh:20-22
- evidence: appends `[tools]\ncmake = …` whenever no `^cmake *=` line exists; a hand-edited file with `[tools]` and no cmake gets a second header. Fresh worktrees unaffected.
- experiment: `[tools]\nnode = "lts"` in a worktree's `mise.local.toml`, run the script, parse the result.

### C5: `apply.sh` `dashboardUp()` fails open and probes `localhost` while the dashboard binds 127.0.0.1
- prosecutor: architecture
- class: quality
- where: docs/factory/424-make-scratch-a-per-worktree/apply.sh:131-136, 145
- evidence: any error/timeout/non-200 returns false and `--apply` proceeds; `localhost` resolving to `::1` first would miss a live dashboard.
- experiment: 127.0.0.1-only health server, `--apply` on a temp fixture: does it refuse? What does `localhost` resolve to first?
- precedent: P1

### C20: `--apply` guards only a dashboard on the pack's configured port; a dashboard elsewhere or a foreman writing state is not detected
- prosecutor: security
- class: quality
- where: docs/factory/424-make-scratch-a-per-worktree/apply.sh:127-133, :148-152, :15-18
- evidence: port from `APPLY_PORT` or this checkout's `config.md`; a dashboard on another port, or a foreman session, writes on. Hash-guarded deletes mean no loss, but state can be orphaned under `.scratch/factory/<id>/`.
- experiment: health server on port A, `--apply` with port B; tmp+rename writer during `APPLY_PAUSE_MS`.
- precedent: P1

Security, no charge: `migration.md` rows are lookup keys over a real `walk()`, so `../` rows reach nothing; `lstat` everywhere, symlinks not followed; hash re-checked right before each unlink; `mise.local.toml` and `factory/state/` gitignored; awk takes only the exact `[env]` table; wiki files and pack grep clean; P3 holds on both listeners (Host check before routing, fixed 500 text, otel file names `[\w-]+`).

### Phase two: experiments (Evidence)

- **C4:** temp main + linked worktree, fake `mise` (cmake 3.31.1), `mise.local.toml` = `[tools]\nnode = "lts"`; ran `scripts/worktree-setup.sh` → file became `[tools]\nnode = "lts"\n[tools]\ncmake = "3.31.1"`; real `mise ls` there: `TOML parse error at line 3, column 2 | [tools]`. **Proven.**
- **C5:** 127.0.0.1-only health server on 48123, `APPLY_PORT=48123`, `--apply` on a temp fixture → refused ("The factory dashboard answers on localhost:48123 ... Nothing was changed"), exit 1, nothing moved. `localhost` resolves `[127.0.0.1, ::1]`, IPv4 first. **Not reproduced** on this machine.
- **C20:** health server on 48123, `APPLY_PORT=48124`, `APPLY_PAUSE_MS=3000` → `--apply` proceeded, exit 0, state moved (dashboard elsewhere not seen: **confirmed**). A tmp+rename write to `.scratch/factory/7/state.md` during the pause (before `plan()`) was carried to `factory/state/7/state.md`; the old path did not reappear. Not tested: a write between `plan()` and the moves, or a writer still on the old path after the run (would recreate `.scratch/factory/7/`, which nothing reads).

## 5. Rebuttal

No live author witness; the fresh witness rebuts.

- **C1:** partial. `factory/SKILL.md:88` points to AGENTS.md *Worktrees*, as spec step 10 allows; `format.md:18` states a fact about the state folder, not a copy list; AC18 (spec.md:148) forbids only other tracked files "listing what worktree setup copies". No rebuttal on `trial/SKILL.md:18` and the AGENTS.md *Review* line.
- **C2:** spec.md:192 puts "`docs/wiki/` pages that mention `.scratch/`: they record what was true then" out of scope; the `wiki` row moves design.md with "removals: none" and AC26 (spec.md:159) requires it equal to its source. No rebuttal on a "historical" banner.
- **C3:** spec.md:191 puts the vendored `to-tickets` mention out of scope (Q9); AC17 (spec.md:147) names it as an allowed remaining line.
- **C4:** no rebuttal (experiment proven; spec step 9 / Q14 don't cover a pre-existing `[tools]` table; a fresh worktree never has one).
- **C5:** experiment not reproduced (refused, exit 1; `localhost` → 127.0.0.1 first). Spec step 17 and AC34 (spec.md:92, :170) mandate probing `localhost:<port>/api/health`.
- **C20:** partial. spec.md:92 fixes the guard as the dashboard on the `config.md` port; spec.md:99 and questions.md:41 (Q7) hand other writers to the user's confirmation under `waiting: apply`. Not rebutted: a dashboard on a non-config port is unguarded (confirmed).

## 6. Ruling

Judge (opus), verbatim:

C1: guilty
- why: AGENTS.md:21 says the copy rules are "written only here", but `.claude/skills/trial/SKILL.md:18` ("never copied to another checkout") and `.claude/skills/factory/format.md:18` ("never copied into a worktree") still restate them. `factory/SKILL.md:88` is mostly a pointer to AGENTS.md, as the rebuttal says, but it also restates the `[env]` copy. These don't break AC18, which forbids only lists. Class stays quality, so it does not block.
- next: in trial/SKILL.md:18, format.md:18 and factory/SKILL.md:88, replace the "copied / never copied" wording with a pointer to AGENTS.md *Worktrees*.

C2: acquitted
- why: spec.md:192 puts `docs/wiki/` pages that mention `.scratch/` out of scope. AC26 (spec.md:159) requires each moved wiki file to equal its source, and design.md's row records "removals: none". Editing design.md:33/:61/:71 or 393-factory-analytics-tooling.md:47 would break AC26.
- next: none

C3: acquitted
- why: `.claude/skills/to-tickets/SKILL.md:62` does say `.scratch/<feature-slug>/issues/`. But spec.md:191 (Q9) puts this vendored mention out of scope, and AC17 (spec.md:147) lists it as an allowed line that stays unchanged.
- next: none. A recorded override in `to-tickets/SOURCE.md` would be a separate ticket.

C4: guilty
- why: The experiment proves it: a `mise.local.toml` holding `[tools]\nnode = "lts"` becomes two `[tools]` tables, and real mise fails with `TOML parse error at line 3`. The cause is `scripts/worktree-setup.sh:20-22`, which appends `[tools]` whenever no `^cmake *=` line exists. `git diff main...HEAD` shows this diff made the regression: the old code only wrote the file when it was missing, and the script's header still says "Safe to re-run". I changed the class from quality to correctness because the script produces a broken config, so this charge blocks.
- next: when a `[tools]` header already exists, insert the `cmake = "<v>"` line under it instead of appending a new header. Add a test (or a self-check) for the hand-edited `[tools]`-without-cmake case.

C5: acquitted
- why: The experiment did not reproduce it. With a health server bound only to 127.0.0.1, `--apply` refused and exited 1, and `localhost` resolves to 127.0.0.1 first. spec.md:92 and AC34 (spec.md:170) require probing `localhost:<port>/api/health`, which is what apply.sh:131-136 does.
- next: none

C20: acquitted
- why: The gap is confirmed: a dashboard on a port other than the one in config.md goes undetected. But apply.sh:18 and :145 do exactly what spec.md:92 defines: the guard checks the `config.md` port. Spec step 17 (spec.md:99) and Q7 (questions.md:41) leave other writers to the user's `waiting: apply` confirmation. The code matches the spec, deletes are hash-guarded, and no loss was shown.
- next: none. A wider guard (scanning ports, detecting a foreman) would change the scope.

Remarks:
- C4 is the only blocking charge, and the fix is a few lines in worktree-setup.sh with a test for the hand-edited case.
- C20's experiment did not test a write between `plan()` and the moves, nor a writer still on the old path after the run. Step 18's ordering (stop the dashboard, then apply) is the only mitigation.
- C1, if fixed, would make AC18 hold everywhere: AGENTS.md *Worktrees* would be the one place for copy rules.

Precedents: none applied by a guilty charge (P1 was cited only by acquitted C5 and C20); none proposed. Architecture debt: none filed (C3 acquitted as out of scope by Q9).

## 7. Verdict

Tier low. **Blocking: C4** (correctness, guilty). Quality, non-blocking: C1 (cheap; handed to the builder with C4). No manual checks. No issues filed, no precedents proposed. Next: build round 2.
