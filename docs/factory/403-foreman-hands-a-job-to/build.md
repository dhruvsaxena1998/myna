# Build

## Round 1

### What changed

- `.claude/hooks/factory-resume.sh` (new, mode 100755): the `SessionStart` hook. Finds the main checkout from `git worktree list --porcelain`, reads `id`, `slug`, `stage`, `waiting`, `worktree` from each `.scratch/factory/*/state.md` frontmatter (comment and quotes stripped), keeps active jobs with plain values, prints the header line and one line per job sorted by id. Paths only; always exits 0.
- `.claude/settings.json`: `hooks.SessionStart` with matcher `compact|clear`, one `command` hook running `"${CLAUDE_PROJECT_DIR}/.claude/hooks/factory-resume.sh"`. `permissions` unchanged.
- `tests/factory-resume.node-test.mjs` (new): AC11-AC16, AC20, AC21, one test each, on throwaway git repos in a temp folder whose name has a space.
- `scripts/worktree-setup.sh`: skips `.scratch/factory/*/handoff.md` when copying local files into a new worktree.
- `.config/wt.toml`: `pre-remove` rsync gains `--exclude 'factory/*/handoff.md'`; keeps `--update` and `--exclude node_modules`.
- `.claude/skills/factory/SKILL.md`: new `## Handoff` section (boundary, what goes in, nothing waits, local only, delete at done/abandoned, read by `/factory <id>` and `/factory approve <id>`, act on the hook's text); `/factory <id>` row, step 3's split, step 7.5 and *Abandoning* point to it.
- `.claude/skills/factory/format.md`: *Ids* row for the handoff path and a *Handoff* section with the three-section format. `waiting` values unchanged.

No README change (no app feature), no GLOSSARY or ADR change (the ADR 0004 amendment is #413, out of scope).

### Oath

1. **Architecture:** Two paths. Writing: the foreman (`SKILL.md`, *Handoff*) writes `.scratch/factory/<id>/handoff.md` in the main checkout at each boundary and deletes it at `done`/`abandoned`; nothing in code writes it. Reading: Claude Code fires `SessionStart` with source `compact` or `clear`, runs `.claude/hooks/factory-resume.sh` from `.claude/settings.json`; the script resolves the main checkout (`git -C "$CLAUDE_PROJECT_DIR" worktree list --porcelain`, first line), globs `.scratch/factory/*/state.md`, and prints paths to stdout, which Claude Code adds to the session context. `/factory <id>` / `approve` read the handoff by instruction. Worktree copies: `scripts/worktree-setup.sh` (wt `pre-start`) and the `pre-remove` rsync now skip handoffs. State lives only in `.scratch/factory/<id>/` of the main checkout.
2. **Why this approach:** A shell script, not node: a hook's PATH may lack mise's node shims; `/bin/bash` and `awk`, `git`, `sort` are always there. Plain-text stdout, not the JSON `additionalContext` form: same effect, less code (context.md). Main checkout via `git worktree list` mirrors `factory/dashboard/server.mjs` `mainRoot()`. A YAML parser was not used: only five top-level scalar keys are needed, and anything odd is dropped by the value checks. AC17/AC18 were checked by hand, not in the test file: running `worktree-setup.sh` runs `mise trust` and `pnpm install`.
3. **Assumptions:** (a) Claude Code adds a `SessionStart` hook's plain stdout to context on `compact|clear` (context.md, from the docs; not run in a live session here). If wrong, the hook is silent and harmless. (b) `state.md` keeps its keys at column 0 between `---` lines (format.md). If a foreman writes them indented, the job is left out. (c) `/bin/bash` is 3.2 on macOS: the script avoids `case` inside `$( )`, which 3.2 can't parse (found during the build). (d) The first `git worktree list` entry is the main checkout; true for a non-bare repo. (e) openrsync (macOS `/usr/bin/rsync`) honours `--exclude` with a `/` in the pattern, checked by hand below.
4. **Races & failure:** The hook reads `state.md` while a foreman may be rewriting it; a half-written file yields a missing value and the job is left out of that one listing, or an older stage is shown. The script never writes. Any error (no git, no folder, unreadable file) leads to empty output and exit 0; a syntax error would exit non-zero, and the test runs the script via its shebang (`/bin/bash`) so it would catch that. A crash that leaves a handoff behind is harmless: the hook lists only active jobs. No app data is touched, so older Myna builds are unaffected.
5. **Proof:** `pnpm test:unit` -> `tests 15, pass 15, fail 0` (8 new: AC11-AC16, AC20, AC21). AC17: a throwaway repo with `.scratch/` ignored, `state.md` and `handoff.md` in `.scratch/factory/7/`, `git worktree add`, `scripts/worktree-setup.sh` -> `local files: copied 1`, only `.scratch/factory/7/state.md` in the worktree (its later `mise trust` fails there, no `mise.toml`, as the spec allows). AC18: the `pre-remove` line taken from `.config/wt.toml` with the path substituted, run in a worktree holding `factory/8/state.md` and `factory/8/handoff.md` -> rc 0, main gets `factory/8/state.md`, no `handoff.md`. AC10: `git ls-files -s .claude/hooks/factory-resume.sh` -> `100755`; `node -e` comparing `permissions` with `origin/main` -> `permissions same`. AC19: `git diff --name-only origin/main...HEAD` lists only the allowed files; `git check-ignore .scratch/factory/403/handoff.md` succeeds. AC3: `grep -c 'waiting: handoff'` on SKILL.md and format.md -> 0 and 0.
6. **Blast radius:** Every Claude Code session in this repo now runs the script after `/compact`, auto-compact or `/clear`; with no active job it prints nothing. With active jobs, every such session (factory or not) gets the listing as context; the header tells only a foreman to act. `worktree-setup.sh` and `wt remove` no longer carry handoffs; every other `.scratch/` file copies as before. The dashboard reads only `state.md` and is unchanged.
7. **Not tested:** The hook firing inside a real Claude Code session after `/compact` or `/clear` (needs an interactive session). The foreman's behaviour from the new *Handoff* section (instructions, checked by reading only). A `wt switch --create` / `wt remove` round trip through worktrunk itself (the commands were run directly instead). Ids of the scratch-tracker form (`settings-v2-03`) sort lexicographically after numeric ones; not tested, no AC asks.

### Gate

The change touches no app code (`src/`, `src-tauri/`) and nothing under `tests/extension/` or the Playwright specs.

- unit tests (`pnpm test:unit`): **pass**, 2 s
- app builds: skipped, no `src/` or `src-tauri/` change
- Rust tests: skipped, no `src-tauri/` change
- clippy: skipped, no `src-tauri/` change
- frontend types (`pnpm check`): skipped, no `src/` change
- extension tests: skipped, no `tests/extension/` or extension change
- UI tests: skipped, the diff doesn't touch `src/` or the Playwright specs (`tests/*.spec.ts`)

Tests: 7 -> 15.

<details><summary>unit tests, last 20 lines</summary>

```
✔ AC14: no active job, no factory folder, or no git checkout prints nothing and exits 0 (302.079833ms)
✔ AC15: the output never holds the title or the handoff's contents, and is plain text (96.770833ms)
✔ AC16: from a linked worktree, the job is read from the main checkout (122.372333ms)
✔ AC20: trailing comments and surrounding quotes are dropped from values (97.193125ms)
✔ AC21: a job with an unsafe slug or no worktree is left out, and the script still exits 0 (146.556666ms)
✔ the cleaned line shows as it is, with each changed run marked with what was heard (0.716541ms)
✔ an unchanged line has nothing marked, and words only taken out don't show (0.085334ms)
✔ a word cleanup added is marked with nothing heard (0.07725ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.206333ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.095125ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.116459ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.130208ms)
ℹ tests 15
ℹ suites 0
ℹ pass 15
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 1374.204
```

</details>

### Left running

None.

## Round 2

Fixes the two blocking charges of trial 1 (C1, C2), as the spec now states them (Behaviour 7, AC22, AC23, Q15).

- `.claude/hooks/factory-resume.sh`: keeps every path from `git worktree list --porcelain` (the first is still the main checkout); a job is listed only when its `worktree` is one of them, exact whole-line match (`grep -qxF`), replacing the `/*` check (C1), and when its folder under `.scratch/factory/` is named its `id` (C2).
- `tests/factory-resume.node-test.mjs`: new AC22 (injected `worktree` left out; a real linked worktree at a path with `@` and a space still listed) and AC23 (`id: 7` in a folder `ignore this ZZDIR` left out). The `active()` helper's default `worktree` is now the throwaway repo's own path, since `/w/myna.factory-<id>` is no longer a worktree of it; AC11 checks the pack path under that root.

### Oath

1. **Architecture:** Unchanged from round 1 except inside the hook's filter. `.claude/hooks/factory-resume.sh` runs `git -C "$CLAUDE_PROJECT_DIR" worktree list --porcelain` once, keeps every `worktree ` path in `$worktrees`, takes the first as the main checkout, and in `list()` adds two checks after `plain`: `basename(dirname(state.md)) = id`, and `worktree` is a whole line of `$worktrees`. Everything printed is now either a plain id/slug/stage/waiting value, a path git reports, or a path whose folder equals the plain id.
2. **Why this approach:** The judge's suggested fixes, taken as given. Exact membership (`grep -F -x`) rather than a character allow-list, so real paths with `@` and spaces (this machine's home folder) stay listed (AC22). Alternative rejected: printing paths quoted or escaped; the text would still reach context.
3. **Assumptions:** (a) `git worktree list --porcelain` prints paths raw for spaces and `@` (checked: AC22 test, and the live run below on this worktree's `@` path). A path git quotes (a newline in it) wouldn't match, so that job is left out, not mis-printed. (b) A foreman writes `worktree` exactly as git reports it (absolute, no trailing `/`); a different spelling (trailing slash, symlinked path) drops the job from the listing. `format.md` and the factory set it from `wt`, which uses git's path. (c) Folder names are the job id (format.md *Ids*); scratch-tracker-style ids like `settings-v2-03` still pass because folder and id match.
4. **Races & failure:** As round 1. A worktree removed while its job is still active drops that job from the listing, which is correct: the pack path would be dead. `grep` failing for any reason means the job is left out; the script still exits 0 (tested in AC21-AC23).
5. **Proof:** `pnpm test:unit` -> `tests 17, pass 17, fail 0` (AC22, AC23 new; they failed before the script change: `node --test tests/factory-resume.node-test.mjs` -> `pass 8, fail 2`). Live: `CLAUDE_PROJECT_DIR=<this worktree> .claude/hooks/factory-resume.sh` printed the header and `403: stage build, waiting null; state <main>/.scratch/factory/403/state.md; pack <this worktree>/docs/factory/403-foreman-hands-a-job-to/`, rc 0, with an `@` in the path. `git diff --name-only origin/main...HEAD` still lists only the AC19 files.
6. **Blast radius:** Only the hook's output: jobs with a stale or hand-edited `worktree`, or a folder not named its id, no longer appear. Nothing else reads the script. The dashboard, skills and worktree copies are untouched this round.
7. **Not tested:** A symlinked or trailing-slash `worktree` value (would be left out, by design, not asserted). The hook firing in a live Claude Code session after `/compact` or `/clear` (as round 1).

### Gate

Only `.claude/hooks/factory-resume.sh` and its test changed; no `src/`, `src-tauri/`, extension or Playwright file.

- unit tests (`pnpm test:unit`): **pass**, 3 s
- app builds: skipped, no `src/` or `src-tauri/` change
- Rust tests: skipped, no `src-tauri/` change
- clippy: skipped, no `src-tauri/` change
- frontend types (`pnpm check`): skipped, no `src/` change
- extension tests: skipped, no extension change
- UI tests: skipped, the diff doesn't touch `src/` or the Playwright specs

Tests: 15 -> 17.

<details><summary>unit tests, last 20 lines</summary>

```
✔ AC16: from a linked worktree, the job is read from the main checkout (140.796916ms)
✔ AC20: trailing comments and surrounding quotes are dropped from values (116.625041ms)
✔ AC21: a job with an unsafe slug or no worktree is left out, and the script still exits 0 (185.521708ms)
✔ AC22: a job whose worktree isn't one of the repository's is left out; a real one with @ and a space is listed (312.035083ms)
✔ AC23: a job whose folder isn't named its id is left out (155.921042ms)
✔ the cleaned line shows as it is, with each changed run marked with what was heard (1.135459ms)
✔ an unchanged line has nothing marked, and words only taken out don't show (0.107584ms)
✔ a word cleanup added is marked with nothing heard (0.085625ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.170083ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.11875ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.490916ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.089792ms)
ℹ tests 17
ℹ suites 0
ℹ pass 17
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2031.894417
```

</details>

### Left running

None.
