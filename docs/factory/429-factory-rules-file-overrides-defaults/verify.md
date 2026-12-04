# Acceptance matrix, job 429

Checked in worktree `myna.trial-429` (branch `trial-429`, from the job branch). Diff `b99e425..HEAD`. `pnpm --dir factory/dashboard test`: 80 pass, 0 fail (`server.test.mjs` alone: 37).

Bite runs on `factory/dashboard/server.mjs` (each mutation restored, `git diff` empty, 37 green after):
- M1 revert the file to `b99e425`: AC4, AC5, AC7 red.
- M2 `start` calls `readConfig(HERE/../..)` without `root`: AC7 red.
- M3 `config.md` checked before the local config: AC4, AC5, AC7 red.
- M4 `localRoot` defaults to `root`: AC24 red.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `git check-ignore -q .claude/factory/config.local.md` exit 0; `git ls-files .claude/factory/` lists only `.claude/factory/config.md` | ran | pass |
| AC2 | `git diff --quiet main -- scripts/worktree-setup.sh` exit 0; `grep -c config.local scripts/worktree-setup.sh` prints 0 | ran | pass |
| AC3 | `server.test.mjs` "AC3: no config.local.md reads config.md as on main..." | green. Regression guard: also green under M1 (old code gives the same answer), so it does not bite by design | pass |
| AC4 | "AC4: a local key beats config.md's, the others stay" | M1, M3 -> red, restored -> green | pass |
| AC5 | "AC5: tracker, otlp_port and stall_minutes come from the local config" | M1, M3 -> red, restored -> green | pass |
| AC6 | "AC6: an empty local config, or one with only a sentence and a Models table, changes nothing" | green; a guard like AC3, no mutation of mine turns it red (the regex only reads `key:` lines at line start) | pass |
| AC7 | "AC7: start reads the local config from root and config.md from its own checkout" | M1, M2, M3 -> red, restored -> green | pass |
| AC24 | "AC24: readConfig with one argument reads no local config" | M4 -> red, restored -> green | pass |
| AC8 | `git diff b99e425..HEAD -- server.test.mjs`: 61 insertions, 0 deletions; the 74 older tests all pass unchanged | ran and read | pass |
| AC9 | `config.md` `## Local overrides`: "`.claude/factory/config.local.md`, in the main checkout. It is optional, written by hand, and gitignored, so it is never committed."; "a `config.local.md` inside a worktree is not read. For what worktree setup copies, see `AGENTS.md`, *Worktrees*."; "A running dashboard keeps the ports it started on until it is restarted" | read | pass |
| AC10 | `config.md` *How it merges*: "A `key: value` line replaces the whole value of the same key"; "A row of its *Models* or *Gate* table replaces the whole row here with the same first cell ... A replaced check keeps its place in this file's order."; "A key or row it doesn't list stays"; "Only keys and rows are read. Its sentences change nothing"; "A missing or empty file changes nothing." | read | pass |
| AC11 | `config.md` *Models*: the four numbered sources (`--model` flag; local *Models* row *Default*; router's pick; the *Default* here); "A row in the local config pins the stage: the router makes no pick for it and writes the row's *Default* with the reason `pinned by config.local.md`." | read | pass |
| AC12 | `git diff b99e425..HEAD -- .claude/factory/config.md`: the only removed lines are the intro sentence and the *Models* sentence; no key, table row or value line is removed or changed | read | pass |
| AC13 | `SKILL.md` line 11: "the main checkout's `.claude/factory/config.local.md` on top of it when that file exists (rules: `config.md`, *Local overrides*)"; line 13: "Every setting this skill takes from `config.md` (the tracker, the port, the models, `auto_merge`, `max_rounds`, the gate) comes from that merged config. Read the local config again before each gate run you make (steps 6 and 7)". No merge rule restated | read | pass |
| AC14 | Step 1.4: "start `factory-router`, on the merged config's `router` model, with the issue text, `config.md`, the absolute path of the main checkout's `.claude/factory/config.local.md` ... Then apply the user's `--model` flags over them." Step 3 `pass` paragraph: the same wording | read | pass |
| AC15 | Step 4: "Start `factory-builder` with the worktree path, the pack path, the absolute path of the main checkout's `.claude/factory/config.local.md` (whether or not it exists), the round number ..." | read | pass |
| AC16 | *Usage*: "Overriding `otlp_port` in `config.local.md` needs the same port in `OTEL_EXPORTER_OTLP_ENDPOINT`: in `mise.local.toml` in the main checkout, and in each worktree made before the change ... Then restart any open Claude Code session in this repo, and the dashboard" | read | pass |
| AC17 | `factory-router.md`: "Your brief gives you `.claude/factory/config.md`, the absolute path of the main checkout's `.claude/factory/config.local.md`, ..."; "**Pinned stages.** ... For a stage you were asked about that has a row in its *Models* table, make no pick: write that row's *Default* cell (its model, and its effort when the cell names one ...) with the reason `pinned by config.local.md`. ... When the file doesn't exist, no stage is pinned." Other instructions unchanged in the diff | read | pass |
| AC18 | `factory-builder.md`: "`config.md`'s *Gate* with the *Gate* rows of the local config applied, read from the absolute path in your brief (rules: `config.md`, *Local overrides*). When that file doesn't exist, the gate is `config.md`'s as it is." | read | pass |
| AC19 | `AGENTS.md` *Factory*: "One person's overrides of `config.md` for their machine go in `.claude/factory/config.local.md`: local, gitignored, read from the main checkout (rules: `config.md`, *Local overrides*)."; *Worktrees* copy rules: "`.claude/factory/config.local.md` (the factory's local config, read from the main checkout only) ... are not copied". ADR 0004 *Models per stage*: "...the user's `--model` flag beats both. Between the flag and the router sits the local config ..." (see charge note on wording) | read, `git diff` | pass |
| AC20 | `git diff --name-only b99e425..HEAD` outside the pack: exactly the 9 listed files (`.gitignore`, `config.md`, `SKILL.md`, the two agents, `server.mjs`, `server.test.mjs`, `AGENTS.md`, ADR 0004). `grep -rn push_main` over them: no output | ran | pass |
| AC21 | `config.md`: "A *Gate* row whose first cell matches no row here is a new check: it is added after this file's rows, in the local config's order, and runs last. A *Models* row whose first cell matches no row here is not read."; "No row can be dropped."; "The builder writes it in that round's gate results in `build.md`, the PR body carries it with the gate results, and the `needs-triage` issue filed when the check of `main` fails carries it beside the failing output." | read | pass |
| AC22 | `config.md` *Models*: "A pin applies when the router runs (at intake for `spec`, `enrich` and `research`, after enrich passes for `builder`, `prosecutor` and `judge`). A model already in a job's `state.md` stays when the local config changes later." | read | pass |
| AC23 | `factory-builder.md`: "when a check of this round's gate came from a local *Gate* row (replaced or added), one more line in the gate results: `gate rows from config.local.md: <check>, <check>`, naming the checks only, never their commands. Leave it out when no check came from a local row, or when the gate is skipped". `SKILL.md` 6.2: "...and the line `gate rows from config.local.md: <checks>` when `build.md` has it" | read | pass |
| AC25 | `SKILL.md` 7.3: "then run the gate: the merged gate, as in every other gate run. If it fails, create a `needs-triage` issue ... with the failing output and, when a check of that run came from a local *Gate* row (replaced or added, failing or not), the line `gate rows from config.local.md: <checks>` naming those checks only; with no such check, leave the line out." | read | pass |

Proved 25/25. Waiting 0. Fail 0.

## Manual checklists

None.
