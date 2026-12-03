## Round 1

Runs: `pnpm test:unit` 23/23, `pnpm --dir factory/dashboard test` 46/46 (base 43), `apply.sh --self-test` 25/25, `leak-check.sh` clean (11 files). Test counts: server.test.mjs 43 to 46, factory-resume 10 to 11, worktree-setup 5 new. A dry run of `apply.sh` against the real main checkout (read-only): 22 to move, 89 to delete, 0 left, nothing changed.

Mutations (each restored; tree clean afterwards): `STATE` back to `.scratch/factory`; receiver, `main.md`, analytics read and `mkdir` each back to the old path; a `scratch` branch in `backlog`; `factory-resume.sh` back to `.scratch/factory`; worktree-setup with `[env]` copy off, idempotence guard off, cmake guard back to "file missing", `.scratch` copied; `apply.sh` with the health check off, the lock off, the hash checks off (both), the no-clobber guard off. Every one went red.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `server.test.mjs` "state folder: /api/jobs reads factory/state/..." | `STATE` to old path: red; restored: green | pass |
| AC2 | same test (`main.broken`) | only the `main.md` read mutated: red | pass |
| AC3 | "receiver: stores each record..." and "...unsafe session ids go to _unknown.jsonl" | receiver path to old: 4 red | pass |
| AC4 | "analytics on the fixture..." | analytics read to old path: 8 red | pass |
| AC5 | "HTTP: post the fixture to the receiver..." (six paths plus both receiver routes, raw requests) | passes; neutering `safeJoin` turns only `safeJoin refuses escapes` red, not this test (`new URL` already collapses `../`, `/file` is guarded by `safeJoin`) | pass (weak bite) |
| AC6 | "state folder: starting on an empty root..." | `mkdir` to old path: run red/hung | pass |
| AC7 | "backlog: always reads GitHub through gh..." | scratch branch added: red | pass |
| AC8 | `factory-resume.node-test.mjs` "#424 AC8..." plus the older cases | hook to old path: 9 of 11 red | pass |
| AC9 | `git check-ignore -q factory/state/1/state.md` and `.scratch/x` | both exit 0 | pass |
| AC10 | unit 23 pass, dashboard 46 pass; dashboard 43 on base, factory-resume 10 to 11 | run | pass |
| AC11 | `worktree-setup.node-test.mjs` AC11 | `.scratch` copy added: red | pass |
| AC12 | same file, AC12 (`mise env` listing is checked through the test's fake mise, not a real `wt` run) | `[env]` copy off: red | pass |
| AC13 | same file, AC13 | `[env]` copy off and guard changes: red | pass |
| AC14 | same file, AC14 | idempotence guard off: red | pass |
| AC15 | `.config/wt.toml` holds only `pre-start`; `grep pre-remove` finds nothing | static check; a real `wt remove` was not run (it would make a worktree in the main checkout) | pass (static) |
| AC16 | `git grep '\.scratch/factory'` outside docs/factory, docs/wiki | 5 lines, all in the two test files, all asserting the old path is not read | pass |
| AC17 | `git grep '\.scratch'` | only the listed files; also `server.test.mjs` and `worktree-setup.node-test.mjs` lines that assert "no `.scratch/`" or build fixtures (not in the spec's list, harmless) | pass |
| AC18 | `AGENTS.md` lines 20 to 30 | read; no `pre-remove` or #258 `apply.sh` sentence; `git grep` finds no other copy list | pass |
| AC19 | `trackers/` holds `github.md` only; grep for `scratch tracker\|github \| scratch` empty | run | pass |
| AC20 | `SKILL.md` Usage line 88 and the block; only `settings.local` mention says it does not work | read and grep | pass |
| AC21 | `format.md` diff read: table, headings, `issue:` comment | read | pass |
| AC22 | ADR 0004 diff read | read | pass |
| AC23 | `AGENTS.md:47` and `trial/SKILL.md:18` both say tmp, checkout that ran it, PR body is lasting | read | pass |
| AC24 | `migration.md`: 87 delete, 2 wiki, 5 keep (the five named folders); every file under `.scratch/` outside `factory/`, `node_modules/`, `.DS_Store` is covered (`comm` of file list against rows: nothing left over) | run against the real main checkout, read-only | pass |
| AC25 | all 87 delete rows are byte-identical to `62e9769^:.scratch/<path>` (`cmp`); 83 name an existing `docs/wiki/...` twin; rows in 6 subfolders (`local-ai/issues`, `local-ai/live`, `myna/prototype`, `myna/stories`, `myna/handoffs`, root files) | run; the 4 `myna/handoffs/` rows name the #258 decision and a git blob, not a tracked file in the tree | pass (note) |
| AC26 | `docs/wiki/factory/design.md` and `393-factory-analytics-tooling.md` exist, are linked from `docs/wiki/README.md`, and `diff` against their sources is empty (no removals) | run | pass |
| AC27 | `leak-check.sh` over the two wiki files and the pack: exit 0, "clean (11 files)"; also in `build.md` | run | pass |
| AC28 | `migration.md` has no `@`, `/Users/` or key patterns; `migration.sha256` has hashes and paths only; `shasum -a 256 -c` against the real files: 0 not OK | run | pass |
| AC29 | `--self-test` "AC29" (2 checks) | `apply.sh` dry-run mutation not needed: dry run on the real checkout changed nothing (main status and `.scratch/factory/` listing identical before and after) | pass |
| AC30 | `--self-test` "AC30" (2) | state-move code exercised by AC33 and AC41 mutations | pass |
| AC31 | `--self-test` "AC31" (2) | hash-check mutation crashes the self-test (red) | pass |
| AC32 | `--self-test` "AC32" (2) | both hash checks off: red (crash on a deleted file) | pass |
| AC33 | `--self-test` "AC33" (2) | no-clobber guard off: "AC33 both state.md files as they were" red | pass |
| AC34 | `--self-test` "AC34" (3) | health check off: 2 red; lock off: 3 red | pass |
| AC35 | `--self-test` "AC35" (2); `--self-test` leaves main untouched | main `status --short` and `.scratch/factory/` unchanged | pass |
| AC36 | `events.md` has the `user:` approval of `migration.md` (21:55); the PR line, merge line, second `user:` line and the apply line come later | checked after merge and apply (status, 2026-12-03): all five lines present in order; the merge line's time is corrected by a later line | pass |
| AC37 | `GET /api/jobs` against the dry run's job list, `.scratch/factory/` gone, leftovers named | checked after `apply.sh --apply` (status, 2026-12-03): `.scratch/factory/` is gone, `factory/state/` holds the job folders, `/api/jobs` lists them; apply reported 0 left | pass |
| AC38 | `factory/state/424/state.md` says `stage: done` | checked after apply and the foreman's write (status, 2026-12-03): says `stage: done` | pass |
| AC39 | `worktree-setup.node-test.mjs` AC39 | cmake guard back to "file missing": red | pass |
| AC40 | `precedents.md` Archive line counts from `docs/factory/*/trial-*.md`; `grep -c scratch` is 0 | read and grep | pass |
| AC41 | `--self-test` "AC41" (3) | lock-handling mutation: red | pass |
| AC42 | `--self-test` "AC42" | lock off: red | pass |
| AC43 | `--self-test` "AC43" (2) | run | pass |
