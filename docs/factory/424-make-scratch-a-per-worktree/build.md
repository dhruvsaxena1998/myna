# Build

## Round 1

### What changed

- `factory/dashboard/server.mjs`: one `STATE = "factory/state"` constant replaces every `.scratch/factory` read and write (`readStates`, the analytics read of `otel/`, `rewatch` and the folder it creates, the `main.md` read, the OTLP receiver); `backlog(root)` loses the scratch-tracker branch and always runs `gh`, and is exported for its test.
- `factory/dashboard/server.test.mjs`: fixtures move to `factory/state/`; new tests for AC1 and AC2 (`/api/jobs` reads only the new path), AC6 (empty root), AC7 (`tracker: scratch` and `tracker: github` make the same `gh` call, fake `gh` on PATH); AC3 and AC5 checks rewritten (no `.scratch/` written; raw requests for the climbing paths, because `fetch` resolves `../`).
- `.claude/hooks/factory-resume.sh` and `tests/factory-resume.node-test.mjs`: the hook reads `factory/state/*/state.md`; fixtures moved; new AC8 test (new path listed with its handoff, a job only under `.scratch/factory/` prints nothing, `main.md` never listed).
- `.gitignore`: `factory/state/`.
- `scripts/worktree-setup.sh`: copies only `.env.local`; pins cmake whenever the file has no `cmake` line (appending, so an existing `[env]` stays); copies the main checkout's `[env]` section once; trusts `mise.local.toml` whenever it exists. Comment points to `AGENTS.md` *Worktrees*.
- `tests/worktree-setup.node-test.mjs` (new): AC11, AC12, AC13, AC14, AC39 on a temp repo and linked worktree with a fake `mise`.
- `.config/wt.toml`: `pre-remove` gone.
- Docs: `AGENTS.md` *Worktrees* (the copy rules, written once; the `pre-remove` and #258 `apply.sh` sentences gone) and *Review*; ADR 0004; factory `SKILL.md` (paths, *Handoff* "Local only", *Usage* now the `mise.local.toml` `[env]` block and why, step 7.5); `format.md` (Ids sentence and table, now with `main.md`, `issue:` comment, four headings, the "worktree setup and removal skip them" aside replaced); `trackers/github.md`; `trackers/scratch.md` deleted; `config.md` tracker comment; `factory-router.md`; release skill prune comment; trial `SKILL.md` record is tmp; `precedents.md` *Archive* counts pack trials.
- `docs/wiki/factory/design.md`, `docs/wiki/factory/393-factory-analytics-tooling.md` (new, the two `wiki` rows, byte-identical to their sources) and their lines in `docs/wiki/README.md`.
- Pack: `migration.md` (87 delete, 2 wiki, 5 keep), `migration.sha256` (89 hashes), `apply.sh` (dry run, `--apply`, `--self-test`).

Not changed: `README.md` (no app change; its one line on worktrees already points to `AGENTS.md`), `GLOSSARY.md` (no app term), no new ADR (ADR 0004 is amended as step 21 says).

Interpretation, for the trial: AC17's list of allowed `.scratch` lines doesn't name the test lines that prove AC3, AC6, AC7 and AC11 (`.scratch` must not be written, read or copied: `server.test.mjs` 305, 309, 739 to 745, 760; `tests/worktree-setup.node-test.mjs` 34, 70, 76, 81). They are of the same kind as AC16's allowed lines (they assert the old path is not used) and none says `.scratch/` is copied or lasts.

### Oath (author witness)

1. **Architecture.** Before: the dashboard server (`start`, `loadJobs`, `analytics`, the OTLP `receive`), the `SessionStart` hook and the foreman (through `SKILL.md`/`format.md`) all read and wrote `<main>/.scratch/factory/`; `worktree-setup.sh` copied `.scratch/` and `.impeccable/` into each worktree and `wt.toml`'s `pre-remove` rsynced `.scratch/` back. After: the same readers and writers use `<main>/factory/state/` (gitignored), the server via `mainRoot()` as before; the hook via `git worktree list`'s first entry as before. Worktree setup copies `.env.local` and the `[env]` section of `<main>/mise.local.toml`; nothing is copied back. The one-time move is `apply.sh`, run by hand on the main checkout after merge: plan from disk, per-file `link`+`unlink` moves into `factory/state/`, `.jsonl` merges via a temp file and rename, then hash-checked deletions from `migration.md`/`migration.sha256`, then empty folders pruned. Its lock is a directory in `<main>/.git/`.
2. **Why this approach.** A path constant instead of a configurable folder: one folder, no option asked for. `link`+`unlink` instead of `rename`: `rename` overwrites silently; `link` fails when the destination exists, so "never overwrite" holds without a check-then-act gap, and a crash between the two leaves the same inode at both paths, which the re-run recognises and finishes. Per-file moves instead of renaming whole job folders: the same no-overwrite rule for every file, and AC33's partial conflict leaves the rest moved. Lock in `.git/` instead of under `.scratch/factory/424/` (which the script itself moves) or `factory/state/` (which would make a bare checkout's run create a folder). A fake `mise` in the setup test instead of the real one: the test must not depend on what is installed; the real `mise` and real `wt` were checked by hand (below).
3. **Assumptions.** (a) `.scratch/` and `factory/state/` are on the same filesystem (both under the main checkout): `link` across filesystems fails with EXDEV and `apply.sh` would stop with an error, moving nothing more. (b) The main checkout's `mise.local.toml` `[env]` section is plain `KEY = "value"` lines; a nested `[env.x]` table would not be copied (the awk takes only the `[env]` table). (c) A worktree's `mise.local.toml` was written by the setup script: an existing `[tools]` table without cmake would get a second `[tools]` header, which TOML rejects. (d) Files under `.scratch/local-ai/` and `.scratch/myna/` are the pre-#258 copies: checked, all 87 are byte-identical to `62e9769^`. (e) Nothing writes `.scratch/factory/` while `--apply` runs: the dashboard check and the owner's no-job-mid-write confirmation cover it; a foreman session still on the old `SKILL.md` that writes after the move recreates `.scratch/factory/<id>/state.md`, which nothing reads (step 19 tells the user to end it).
4. **Races and failure.** Two `--apply` at once: `mkdir` of the lock is atomic, the second exits 2 and changes nothing (self-test). Killed partway (SIGKILL): the lock stays and is never taken over; after the owner deletes it, a re-run finishes: half-moved job folders are recognised by their folder existing in `factory/state/`, a half-done link by its inode, a half-done `.jsonl` merge by the destination already starting with the old lines (self-test AC41, plus the link case). SIGINT/SIGTERM release the lock. A dashboard started mid-run would write only to `factory/state/` (new code) or `.scratch/factory/` (old code, which the move then leaves behind and names nothing for). Older Myna builds: untouched; no app data changes. An old dashboard or hook after the move shows no jobs (out of scope, Q7).
5. **Proof.** `pnpm test:unit` (23 pass), `pnpm --dir factory/dashboard test` (46 pass), `docs/factory/424-make-scratch-a-per-worktree/apply.sh --self-test` (25 checks, `PASS`), mutants of `apply.sh` (lock removed, overwrite allowed, health check removed, jsonl merged twice, link-finish removed: each fails at least one check; a mutant found a real bug, see below). `apply.sh` with no flag on the real main checkout (read-only): `dry run: 21 to move, 89 to delete, 0 left`, exit 0. By hand with real `wt` 0.83 and real `mise` in a throwaway repo under `/tmp`: `wt switch --create b424 -y` gave a worktree with `.env.local` equal, no `.scratch/`, `.impeccable/` or `factory/state/`, `mise.local.toml` with the cmake pin and the five `[env]` keys, and `mise env` listing `CLAUDE_CODE_ENABLE_TELEMETRY` (AC11, AC12); after writing `.scratch/x` there, `wt remove b424 -y --reap --foreground` left no `.scratch/x` in main (AC15). Greps: AC16, AC17 (see interpretation above), AC19 and AC20 return what the spec allows; `git check-ignore -q` on `factory/state/1/state.md` and `.scratch/x` both exit 0 (AC9). Leak check below.
6. **Blast radius.** Every reader of factory state: the dashboard (board, analytics, receiver, watcher), the resume hook, and every foreman that reads `SKILL.md`/`format.md` after merge. Jobs in flight (#422 now) keep writing `.scratch/factory/` until `apply.sh` moves them, and must be resumed in a new session afterwards (step 19). `worktree-setup.sh` runs in every new worktree, including the trial's Evidence worktrees. `/api/backlog` keeps its shape. Intended side effects: `factory/state/` created by the server on start; `.scratch/` no longer appears in new worktrees.
7. **Not tested.** `apply.sh --apply` on the real main checkout (waits for the owner, steps 17 and 18); AC36 to AC38 (after merge and apply). The `wt` checks ran once by hand, not as a repeatable test (they need real `wt` and approvals; run with a temp `XDG_CONFIG_HOME` so the owner's approvals file was not touched). The health check against the real dashboard on 4317 (the self-test uses its own server; the dry run doesn't check). EXDEV across filesystems. The app build, Rust tests and clippy: skipped, see the gate.

Bug found while testing: in `apply.sh`, `main()` was called before `let held` was declared, so `lock()` would throw (temporal dead zone) on any path that reaches it without an `await` first. Today's code always awaits the health check first, so it never fired; the call now sits at the end of the file.

### Gate

Skipped, with reason: **app builds**, **Rust tests**, **clippy**. The diff touches no file under `src-tauri/` or `src/`, and this worktree has no `src-tauri/target/` (a cold build is 15+ minutes for code this job doesn't change). Added by hand: the dashboard tests (`pnpm --dir factory/dashboard test`, not in the gate table; context.md) and `apply.sh --self-test`.

| Check | Result | Time | Tests before -> after |
|---|---|---|---|
| frontend types (`pnpm check`) | pass | 5 s | 0 errors, 0 warnings |
| unit tests (`pnpm test:unit`) | pass | 4 s | 17 -> 23 |
| extension tests (`pnpm test:extension`) | pass | 0 s | 30 -> 30 |
| dashboard tests (`pnpm --dir factory/dashboard test`) | pass | 1 s | 43 -> 46 |
| `apply.sh --self-test` | pass | 3 s | new: 25 checks |
| UI tests (`pnpm test:ui`; the diff touches `tests/`) | pass | 90 s | 406 -> 406 |

<details><summary>pnpm check</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796314876786 START "."
1796314876787 COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>pnpm test:unit</summary>

```
✔ the cleaned line shows as it is, with each changed run marked with what was heard (1.363375ms)
✔ an unchanged line has nothing marked, and words only taken out don't show (0.354083ms)
✔ a word cleanup added is marked with nothing heard (0.213875ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.469792ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.094625ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.7195ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.139958ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (975.698833ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (313.649666ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (600.258708ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (808.395542ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (827.490792ms)
ℹ tests 23
ℹ suites 0
ℹ pass 23
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 3665.300166
```

</details>

<details><summary>pnpm test:extension</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.124ms)
✔ the constants are the fixture's (0.782083ms)
✔ every message matches the fixture (0.194042ms)
✔ what the add-on doesn't understand is ignored (0.054791ms)
✔ frames match the fixture (0.083708ms)
✔ the bundled file is valid (0.948375ms)
✔ a good remote file is taken, and a numeric version is allowed (0.159041ms)
✔ anything off is refused (0.529375ms)
✔ a selector the page can't compile is refused when the caller can check (0.048834ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.123084ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.085375ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.700709ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 206.272458
```

</details>

<details><summary>pnpm --dir factory/dashboard test</summary>

```
factory dashboard: http://localhost:62076
✔ board: Host must be 127.0.0.1 or localhost at its port (4.755375ms)
factory dashboard: http://localhost:62079
✔ receiver: Host must be 127.0.0.1 or localhost at its port (2.226708ms)
factory dashboard: http://localhost:62082
✔ receiver: a 500 holds no part of the root path (1.559833ms)
factory dashboard: http://localhost:62085
factory dashboard: http://localhost:62088
✔ state folder: /api/jobs reads factory/state/, not .scratch/factory/ (4.499042ms)
factory dashboard: http://localhost:62090
✔ state folder: starting on an empty root creates factory/state/ and no .scratch/ (0.808084ms)
✔ backlog: always reads GitHub through gh, whatever the tracker says (395.656667ms)
ℹ tests 46
ℹ suites 0
ℹ pass 46
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 828.869417
```

</details>

<details><summary>apply.sh --self-test</summary>

```
ok   AC43 a folder holding only rowed files and a .DS_Store is removed
ok   lock released after a run
ok   AC35 a second --apply prints nothing to do and exits 0
ok   AC35 --apply on a checkout with no .scratch/ exits 0 with nothing to do
ok   AC32 both left and named, exit non-zero
ok   AC32 the other moves and deletions are done
ok   AC33 both state.md files as they were, path named, exit non-zero
ok   AC33 s1.jsonl holds the old lines then its own, the old file is gone
ok   AC34 dashboard up: nothing changed, non-zero, says to stop the dashboard
ok   AC34 concurrent run: refused, non-zero, nothing changed by it
ok   AC34 the first run still completes and releases the lock
ok   AC41 killed after the moves: the lock is left
ok   AC42 stale lock: nothing changed, non-zero, prints the lock path and how to clear it
ok   AC41 the re-run exits 0
ok   AC41 every source file is at its destination with the same hash, or deleted by its row
ok   AC41 a destination that already starts with the old lines is left byte-identical and the old file removed
ok   a half-done link is finished, not reported as a conflict
ok   AC43 node_modules/ kept with the same files, exit 0, not named
ok   a row whose file is already gone is skipped without an error
self-test: 25 passed, 0 failed: PASS
```

</details>

<details><summary>pnpm test:ui</summary>

```
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 9:52:35 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  398 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (284ms)
  ✓  399 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (327ms)
  ✓  400 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (289ms)
  ✓  394 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  401 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  402 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (289ms)
  ✓  403 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (274ms)
  ✓  404 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (371ms)
  ✓  405 tests/pill.spec.ts:226:1 › a new dictation clears the question (269ms)
  ✓  406 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (500ms)
  406 passed (1.5m)
```

</details>

### Leak check (AC27)

`docs/factory/258-move-scratch-tracker-to-github/leak-check.sh docs/wiki/factory/design.md docs/wiki/factory/393-factory-analytics-tooling.md docs/factory/424-make-scratch-a-per-worktree`:

```
leak-check: clean (9 files)
leak exit 0
```

### Processes left running

None. The gate's runner script, the UI tests' `vite dev` on port 1430 and both watches ended with the gate.

### Waiting

`migration.md` and `migration.sha256` wait for the owner's approval before the PR opens (spec step 17, Q11). Nothing in the main checkout was moved or deleted; `apply.sh` ran there only as a dry run.

## Round 2

Charges fixed: C4 (blocking) and C1 (quality), as trial-1 ruled. Nothing else reworked.

### What changed

- `scripts/worktree-setup.sh`: when `mise.local.toml` already has a `[tools]` header but no `cmake` line, the pin goes on the line right after that header (`awk` into `mise.local.toml.tmp`, then `mv`); a file without `[tools]` still gets `[tools]` + pin appended, as before (C4).
- `tests/worktree-setup.node-test.mjs`: new test "trial-1 C4": a worktree file `[env] X = "1"` then `[tools] node = "lts"`, setup run twice, gives one `[tools]` holding the cmake pin and `node`, and `[env]` unchanged (C4).
- `.claude/skills/trial/SKILL.md` (Record), `.claude/skills/factory/format.md` (state folder) and `.claude/skills/factory/SKILL.md` (*Usage*): the "never copied" / "copies the section" wording is now a pointer to `AGENTS.md` *Worktrees* (C1).

### Oath (author witness)

1. **Architecture.** Only `worktree-setup.sh`'s cmake step changed. Before: no `^cmake *=` line meant `printf '[tools]\ncmake = …'` appended to `mise.local.toml`, so a hand-made `[tools]` got a second header. After: the same check, then a `^\[tools\]` grep picks between inserting the pin after the first `[tools]` line (awk) and appending a new table. The `[env]` step, the trust step and `pnpm install` are untouched. Entry point is still `wt switch --create`'s `pre-start` hook; state is the worktree's `mise.local.toml`.
2. **Why this approach.** `awk` + temp file + `mv` instead of `sed -i`: BSD and GNU `sed -i` differ, and awk is already used one step below. Inserting right after the header instead of at the end of the table: the table's end is the next `[` line, harder to find for no gain; TOML key order inside a table doesn't matter. A real TOML tool (`mise config set`, `toml-cli`) was not used: `mise config set tools.cmake` would work but also rewrites formatting and needs a newer mise than may be installed; not checked, so not relied on.
3. **Assumptions.** (a) A `[tools]` line in the file is a top-level table header at column 0; an indented `  [tools]` would not match and a second table would be appended (same as round 1's behaviour). (b) No `[tools.cmake]` or inline `tools = {…}` form: those are legal TOML but nobody writes them in this repo; the script would add a second definition. (c) The worktree folder is writable for `mise.local.toml.tmp`; if `awk` fails, `&&` stops before `mv` and `set -e` ends the script with the original file intact.
4. **Races and failure.** Two setup runs on the same worktree at once: not a real case (`wt` runs `pre-start` once). A crash between `awk` and `mv` leaves `mise.local.toml.tmp` beside an unchanged `mise.local.toml`; a re-run overwrites the tmp file and finishes. No app data is touched, so older Myna builds are unaffected.
5. **Proof.** `node --test tests/worktree-setup.node-test.mjs`: the new C4 test failed before the fix (`2 !== 1` `[tools]` headers, file showed `[tools]\nnode = "lts"\n[tools]\ncmake = "3.31.1"`) and passes after; AC11, AC12, AC13, AC14, AC39 still pass. By hand with real mise in a temp folder: the awk output `[env]\nX = "1"\n\n[tools]\ncmake = "3.31.1"\nnode = "lts"` is trusted and `mise config ls` lists it with `cmake, node`; `mise env` prints `X=…` (parse OK). `grep -rn "copied" AGENTS.md .claude/skills/{trial/SKILL.md,factory/format.md,factory/SKILL.md}` matches only AGENTS.md's own rules. The gate below.
6. **Blast radius.** Every new worktree's setup (`wt switch --create`, including trial Evidence worktrees). The three skill files are read by the trial and the foreman; only wording changed, no path or step.
7. **Not tested.** The C4 path through real `wt` (the unit test uses a fake `mise`; the hand check used real mise on the awk output, not the whole script). Indented or dotted `[tools]` forms (assumption b). App build, Rust tests and clippy: skipped as in round 1, no `src-tauri/` or `src/` change.

### Gate

Skipped, with reason: **app builds**, **Rust tests**, **clippy**: the diff touches no file under `src-tauri/` or `src/` (as round 1). Added by hand, as round 1: dashboard tests and `apply.sh --self-test`. UI tests run because the branch's diff touches `tests/`.

| Check | Result | Time | Tests before -> after |
|---|---|---|---|
| frontend types (`pnpm check`) | pass | 3 s | 0 errors, 0 warnings |
| unit tests (`pnpm test:unit`) | pass | 3 s | 23 -> 24 |
| extension tests (`pnpm test:extension`) | pass | 1 s | 30 -> 30 |
| dashboard tests (`pnpm --dir factory/dashboard test`) | pass | 1 s | 46 -> 46 |
| `apply.sh --self-test` | pass | 3 s | 25 -> 25 checks |
| UI tests (`pnpm test:ui`) | pass | 84 s | 406 -> 406 |

<details><summary>pnpm check</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796315931052 START "."
1796315931053 COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>pnpm test:unit</summary>

```
✔ an unchanged line has nothing marked, and words only taken out don't show (0.155708ms)
✔ a word cleanup added is marked with nothing heard (0.09025ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.484042ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.147125ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.703166ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.15625ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (296.384333ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (273.08675ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (529.518542ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (713.941542ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (380.696375ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (376.88925ms)
ℹ tests 24
ℹ suites 0
ℹ pass 24
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2706.707834
```

</details>

<details><summary>pnpm test:extension</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.152083ms)
✔ the constants are the fixture's (0.905084ms)
✔ every message matches the fixture (0.223083ms)
✔ what the add-on doesn't understand is ignored (0.063334ms)
✔ frames match the fixture (0.093167ms)
✔ the bundled file is valid (1.378667ms)
✔ a good remote file is taken, and a numeric version is allowed (0.159708ms)
✔ anything off is refused (0.569708ms)
✔ a selector the page can't compile is refused when the caller can check (0.056375ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.192041ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.113166ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.186666ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 245.253166
```

</details>

<details><summary>pnpm --dir factory/dashboard test</summary>

```
factory dashboard: http://localhost:51482
✔ board: Host must be 127.0.0.1 or localhost at its port (4.684791ms)
factory dashboard: http://localhost:51485
✔ receiver: Host must be 127.0.0.1 or localhost at its port (2.440709ms)
factory dashboard: http://localhost:51488
✔ receiver: a 500 holds no part of the root path (1.81125ms)
factory dashboard: http://localhost:51491
factory dashboard: http://localhost:51494
✔ state folder: /api/jobs reads factory/state/, not .scratch/factory/ (4.156958ms)
factory dashboard: http://localhost:51496
✔ state folder: starting on an empty root creates factory/state/ and no .scratch/ (0.88525ms)
✔ backlog: always reads GitHub through gh, whatever the tracker says (324.833708ms)
ℹ tests 46
ℹ suites 0
ℹ pass 46
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 826.103416
```

</details>

<details><summary>apply.sh --self-test</summary>

```
ok   AC43 a folder holding only rowed files and a .DS_Store is removed
ok   lock released after a run
ok   AC35 a second --apply prints nothing to do and exits 0
ok   AC35 --apply on a checkout with no .scratch/ exits 0 with nothing to do
ok   AC32 both left and named, exit non-zero
ok   AC32 the other moves and deletions are done
ok   AC33 both state.md files as they were, path named, exit non-zero
ok   AC33 s1.jsonl holds the old lines then its own, the old file is gone
ok   AC34 dashboard up: nothing changed, non-zero, says to stop the dashboard
ok   AC34 concurrent run: refused, non-zero, nothing changed by it
ok   AC34 the first run still completes and releases the lock
ok   AC41 killed after the moves: the lock is left
ok   AC42 stale lock: nothing changed, non-zero, prints the lock path and how to clear it
ok   AC41 the re-run exits 0
ok   AC41 every source file is at its destination with the same hash, or deleted by its row
ok   AC41 a destination that already starts with the old lines is left byte-identical and the old file removed
ok   a half-done link is finished, not reported as a conflict
ok   AC43 node_modules/ kept with the same files, exit 0, not named
ok   a row whose file is already gone is skipped without an error
self-test: 25 passed, 0 failed: PASS
```

</details>

<details><summary>pnpm test:ui</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 10:10:02 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  398 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (286ms)
  ✓  399 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  400 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (289ms)
  ✓  396 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  401 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  402 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (308ms)
  ✓  403 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (265ms)
  ✓  404 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (386ms)
  ✓  405 tests/pill.spec.ts:226:1 › a new dictation clears the question (268ms)
  ✓  406 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (457ms)

  406 passed (1.4m)
```

</details>

### Processes left running

None. The gate's runner script, the UI tests' `vite dev` on port 1430 and the watch ended with the gate (`ps` checked).

### Waiting

As round 1: `apply.sh --apply` on the main checkout waits for the owner after merge (spec steps 17 and 18). Not run.
