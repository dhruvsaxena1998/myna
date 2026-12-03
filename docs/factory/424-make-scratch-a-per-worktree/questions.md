## Open

## Answered

Context from chat before the job: `.scratch/` was meant to be the repo's `/tmp`, but holds durable state (factory runtime state, OTel records, hand-run trials, research, the pre-#258 tracker folders), which is why worktree setup copies it in and `wt remove` copies it back. Telemetry turned out to need its variables in the environment at launch: `.claude/settings.local.json` `env` didn't export (tested with two `claude -p` runs); `mise.local.toml` `[env]` does, and the main checkout now uses it.

### Q1: Where does the factory's local state live?

Job `state.md`, handoffs, `main.md` and OTel usage records: gitignored, main checkout only.

Answer (user): `factory/state/`, beside `factory/dashboard/`, gitignored. Visible, not a dot folder, so it reads as kept data.

### Q2: What happens to the scratch tracker (`trackers/scratch.md`)?

Answer (user): remove it. GitHub is the only tracker, so nothing durable is ever written to `.scratch/`.

### Q3: Where do hand-run trial records go?

Answer (user): tmp, per worktree: `/trial` by hand keeps writing `.scratch/trials/` in the checkout that runs it. The PR body (tier and verdict) is the lasting record. Factory trials stay committed in the pack.

### Q4: What happens to main's other `.scratch/` content?

The pre-#258 tracker folders (`local-ai/`, `myna/`), `factory/design.md`, `research/` (#393's OTel note, cited by #405's spec).

Answer (user): keep the unique, drop the rest. The builder lists what isn't already in GitHub, `docs/wiki/` or ADR 0004; that moves to `docs/wiki/` (research to `docs/wiki/factory/`); the rest is deleted after the user approves the list. Experiments stay as tmp.

### Q5: What happens to `.impeccable/`?

It holds the design tool's detector ignore rules with reasons (`config.json`) plus cache, logs and review screenshots; hidden from git via `.git/info/exclude`, so it exists only on this machine.

Answer (user): treat all of it as tmp. Worktree setup stops copying it; each checkout starts without it.

### Q6: Do sessions started inside a worktree export usage?

Answer (user): yes. `worktree-setup.sh` copies the main checkout's `mise.local.toml` `[env]` section into the worktree's `mise.local.toml`, so a `claude` started there is measured too.

### Q7: How does existing state move from `.scratch/factory/` to `factory/state/`?

Job #422 runs in another session and writes its `state.md` every few minutes.

Answer (user): a one-time `apply.sh` in the pack, run right after the PR merges, as `waiting: apply`: the user confirms no other job is mid-write, then it moves the files and the dashboard restarts on the new path. No fallback to the old path in the code.

### Q8: What local state of a done or abandoned job is kept?

Answer (user): `state.md` and the OTel records stay (the board's Done column, past jobs' analytics). Handoffs are already deleted at done. Nothing is pruned automatically.

### Q9: What else falls out of these answers?

Answer (foreman, from the code): with nothing durable in `.scratch/`, the `pre-remove` copy-back in `.config/wt.toml` goes away, and with it AGENTS.md's note about re-running #258's `apply.sh` after removing old worktrees. Every reader of `.scratch/factory` moves to `factory/state/`: the dashboard server (`readStates`, the OTel receiver, the watcher, the scratch-tracker backlog), `.claude/hooks/factory-resume.sh`, the factory skill, `format.md`, `trackers/github.md`, `factory-router.md`, the release skill's prune note, and the OTel setup docs (which also switch from `settings.local.json` to `mise.local.toml` `[env]`). The vendored `to-tickets` skill mentions `.scratch/` only for a local tracker and stays as is (AGENTS.md, vendored skills). The worktree copy rules are written once, in AGENTS.md *Worktrees*.

### Q10: What does the precedents *Archive* rule count trials from?

`.claude/skills/trial/precedents.md` archives a precedent that "hasn't matched in the last 20 trials" and says to count trials from the records in `.scratch/trials/`. With Q3 those records are tmp and per worktree, so the count can't rely on them. Options: count only the trial records committed in packs (`docs/factory/*/trial-*.md`); or leave the line and accept that hand-run trials are counted only while their records exist. Until answered the spec leaves the line as it is (step 21).

Answer (user): count only the trial records committed in packs (`docs/factory/*/trial-*.md`).

### Q11: When does the user approve the Q4 list?

Files with a `wiki` row are committed under `docs/wiki/` on the job branch, so they are pushed, and at low tier merged, before a post-merge `waiting: apply` (Q7). Should the job stop for approval of `migration.md` before the PR opens (as #258 did), and then again after the merge only to confirm no job is mid-write and run `apply.sh`? Or is one stop after the merge enough, with the leak check and the trial guarding what gets committed? Until answered the spec takes the first reading (step 17).

Answer (user): the first reading. The job stops for approval of `migration.md` before the PR opens (as #258 did), and again after the merge only to confirm no job is mid-write, then `apply.sh --apply` runs.

### Q12: Does `apply.sh` keep the safety rules of step 16?

Dry run by default, never overwrite, delete only on a matching SHA-256, refuse while the dashboard runs, one run at a time (lock), safe to re-run, `--self-test`.

Answer (user): keep all of them.

### Q13: Do steps 17 and 21 still treat Q10 and Q11 as open?

Answer: no. Step 17 now has the two stops of Q11 (the `migration.md` approval before the PR opens, the no-job-mid-write confirmation after the merge) and AC36 checks their order in `events.md`. Step 21 changes the *Archive* line to count committed pack trials (Q10), AC40 checks it, and AC17 no longer allows `.scratch` in `precedents.md`. `context.md` says the same. (enrich)

### Q14: What does worktree setup do with `[env]` when cmake isn't installed in mise?

Today the script writes `mise.local.toml` only with a cmake pin, and pins only when the file is missing. With step 9 the file can exist without a pin, and a later run would say "already pinned".

Answer: the `[env]` section is still copied, and the script pins cmake whenever the file has no `cmake` line (step 9, AC39). From the script's own "safe to re-run" rule. (enrich)

### Q15: What does `apply.sh` do with `.DS_Store` and `node_modules/`?

Step 12 leaves both out of `migration.md`, but step 16 made any file with no row an error, and `.scratch/myna/` holds a `.DS_Store`, so every run would have exited non-zero.

Answer: a `.DS_Store` goes with a folder that holds nothing else; `node_modules/` is never touched; neither is named or changes the exit code (step 16, AC43, AC37). (enrich)

### Q16: What happens when `apply.sh --apply` is killed partway?

Answer: from Q12 ("safe to re-run") and job #258's Q24: a lock left by a killed run is not taken over, the user deletes it; the next run finishes the rest and loses no file; a `.jsonl` merge is not applied twice (step 16, AC41, AC42). (enrich)

### Q17: In what order do the merge steps, the worktree removal and the move happen?

Answer: `SKILL.md` steps 7.1 to 7.4 run as written before the second stop, so this job's worktree is removed before `apply.sh` runs and an old `pre-remove` copy-back can't put files back under `.scratch/factory/` after the move. A failed pull or a non-zero `apply.sh` leaves the job at `waiting: apply`. The handoff is deleted at its new path. AC37 reads stages before this job's `done` is written. (step 18; enrich)

### Q18: Is AC5's climbing path the right one?

Answer: no. The server serves `factory/dashboard/dist/`, so the path to the state folder is `/../../state/otel/…`, not `/../state/otel/…`. AC5 changed. (enrich)

### Q19: Should the job be split?

Answer: no. The four groups (state folder, worktree rules, migration table, `apply.sh`) depend on each other: `apply.sh` moves the state the first group reads and deletes by the third group's table, and the worktree rules and the usage setup rewrite the same `AGENTS.md` paragraph and the same script. Risk stays low, as job #258's did for the same kind of script. (enrich)
