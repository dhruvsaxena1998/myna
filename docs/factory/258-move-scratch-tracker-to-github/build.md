# Build: #258

## Round 1

**Gate skipped: no code changed.** The only lines changed under `src-tauri/` are two `//!` comments (`git diff origin/main -- src-tauri` has no non-comment line).

### What changed

- `migration.md`: the five tables (Files 235 rows, GitHub closes 31 rows, Names, Calls for the owner, To create). Counts: create-open 54, create-closed 67, merge 48 (1 with a comment text, 47 `nothing newer`), wiki 36, drop 18, keep 12 (folder rows); GitHub closes: close 2 (#189, #240), stays open 29.
- `migration/R*.md`: 122 public texts (121 issue bodies, 1 merge comment on #250); `migration/sources.sha256`: 304 hashes of the scratch files with a deleting action; `migration/order.txt`: apply's create order (parents first).
- `gen/`: the builder's generator (`gen.mjs`) and its inputs: done-ness verdicts (`done-A..D.tsv`), twin pairing (`merge.tsv`, `merge/`), wiki paths (`wikimap.tsv`), names found (`names.tsv`). Re-running `node gen/gen.mjs` rebuilds `migration.md`, `migration/` and the wiki link fixes from the main checkout's `.scratch/`.
- `docs/wiki/`: `product/` (was `.scratch/myna/`, `git mv`), `local-ai/` (was `.scratch/local-ai/`, `git mv`, plus its local `research/` copied), `research/` (the other research notes and `meeting-settings-ux/inventory.md`, copied), `README.md` (index). Links the move broke were rewritten; one leak was removed (row R066, class 2, ×1).
- Tracked removals: the four `.scratch/myna/handoffs/` files (`drop`) and `.scratch/myna/.DS_Store` (`git rm`). `git ls-files .scratch` is empty.
- `.gitignore`: `.scratch/`, no exceptions.
- `docs/agents/issue-tracker.md`: rewritten for GitHub Issues with the `gh` form of each operation. `.claude/skills/factory/trackers/scratch.md`: states its own conventions.
- `AGENTS.md` (*Issue tracker*, *Domain docs*, *Worktrees*), `README.md`, `docs/adr/0002`, `.claude/skills/trial/SKILL.md`, `.config/wt.toml`, `src-tauri/src/echo.rs`, `src-tauri/src/title.rs`: repointed.
- `leak-check.sh`, `apply.sh`: the two entry points, each with a self-test.

### Oath (author witness)

1. **Architecture.** Nothing in the app changes. Data flow of the job: `gen/gen.mjs` reads the main checkout's `.scratch/` (live), the TSVs in `gen/` and read-only `gh` lists → writes `migration.md`, `migration/`, and rewrites `docs/wiki/*.md` from their `.scratch/` source (idempotent). `leak-check.sh` (node behind a `sh` wrapper) scans the pack and `docs/wiki/`, reading `.env.local` and `.secrets/` from the main checkout (found with `git rev-parse --git-common-dir`). `apply.sh` parses `migration.md` (Files, GitHub closes, To create tables) and `migration/order.txt`; with `--apply` it snapshots issues to `.scratch/factory/258/before.json`, creates labels, milestones, issues (parents first), merge comments, closing comments and closes; writes numbers back into `migration.md`; deletes untracked scratch files with a deleting action in every checkout `git worktree list` shows; repoints `.impeccable/`. State of "what's applied" lives on GitHub only, in the `<!-- scratch-migration: … -->` markers.
2. **Why this approach.** Markers listed in full (not search) make apply re-runnable without a local state file that could drift. `migration.md` is both the review artefact and apply's input, so what the owner approves is what runs. Node rather than bash for both scripts: markdown tables, JSON from `gh` and hashing are fragile in bash; node is already the repo's script language (`factory/dashboard/server.mjs`). The polyglot `#!/bin/sh` + `node -e` wrapper keeps the `.sh` entry points the spec names; a plain `.sh` file run by node fails because the repo's `package.json` makes node treat unknown extensions as ESM. Removed names are stored as hashes so the Names table can't publish them.
3. **Assumptions.** (a) Done-ness was researched by four helper agents and spot-checked by the generator: every evidence item resolves (merged PR via `gh pr list --state merged`, commit is an ancestor of `origin/main`, path exists and contains the symbol on `origin/main`); if a verdict is wrong, an issue is created closed that should be open, or the reverse. (b) The name scan was done by helpers reading with greps and capitalised-word scans; three of four said they did not read every line, so a lone person name in prose could be missed. (c) GitHub's secondary rate limit: apply pauses 8 s after each write (about 450 an hour, ~330 writes in total); if GitHub throttles harder, a call fails and apply stops, deleting nothing; re-run continues. (d) `gh issue create` prints the issue URL on stdout; if not, apply stops before the next row. (e) The worktree `myna.trial-beta-26` is un-rebased; its tracked `.scratch/myna/` and `.scratch/local-ai/` stay until it's rebased or removed and apply is re-run (Q17).
4. **Races and failure.** A scratch file edited between build and apply has a different SHA-256 and is left, reported, and the run ends non-zero. A crash mid-apply leaves GitHub with some markers; a re-run skips every marked row, and a closing comment already posted isn't posted twice. Deletion runs only after every GitHub call and the write-back succeeded (any failed `gh` call exits 2 before it). A `wiki` source is deleted only when its target is on `origin/<branch>` or `origin/main`. Older Myna builds: unaffected, no stored data changes.
5. **Proof.**
   - `./leak-check.sh` → `leak-check: clean (255 files)`, exit 0.
   - `./leak-check.sh --self-test` → every class 1–5 reported, no matched value printed, `PASS`.
   - `./apply.sh --self-test` → `self-test: 25/25 PASS` (AC30–AC35 against a stub `gh` and temporary checkouts).
   - `./apply.sh` (dry run, real `gh`, read-only) → 121 `would: gh issue create`, 70 `would: gh issue comment`, 69 `would: gh issue close`, 1 label and 14 milestones to create, 217 files to delete in main, `0 write call(s)`, exit 0.
   - `node gen/gen.mjs` → no `PROBLEMS` (every reference resolved, every closing evidence resolves, every wiki target exists).
   - Relative links in `docs/wiki/` and the changed docs: 0 broken (a link checker over every `[..](..)`).
   - `git ls-files .scratch` → empty; `git diff origin/main -- src-tauri` → comment lines only.
6. **Blast radius.** The docs agents read (`AGENTS.md`, `issue-tracker.md`, trial skill) now point at GitHub Issues; any skill that wrote `.scratch/<feature>/issues/` files will now use `gh`. `.gitignore` hides all of `.scratch/`, so the factory and trial folders are unchanged and the scratch-tracker factory setting still works. The worktree hooks still copy `.scratch/` (factory state and trials). Intended side effects after approval: ~121 new public issues, 14 milestones, 1 label, 70 comments, 69 closes, and deletion of never-committed scratch files.
7. **Not tested.** `apply.sh --apply` against real GitHub (forbidden before approval). Real GitHub rate limits. Whether every person name was found (see 3b). The judgment calls in *Calls for the owner*. AC36 and AC37 (after apply). The name scan's "already public" column checks issue bodies and tracked files; comments were checked only by some helpers.

### Gate

gate skipped: no code changed. Test counts before and after: not run (no code changed).

**leak-check.sh** (pass, under 1 s)

<details><summary>output</summary>

```
leak-check: clean (255 files)
```

`--self-test`:

```
seeded.md:1: class 1 (local absolute path)
seeded.md:1: class 2 (email address)
seeded.md:2: class 2 (email address)
seeded.md:3: class 3 (key or token prefix)
seeded.md:4: class 4 (value from .env.local or .secrets/)
seeded.md:5: class 4 (value from .env.local or .secrets/)
seeded.md:6: class 5 (name marked removed)
self-test: seeded hits 7, classes reported 1,2,3,4,5, clean-file hits 0, matched values printed 0: PASS
```

Line 1 reports class 2 too because the home folder's name is itself an address.

</details>

**apply.sh --self-test** (pass, 42 s)

<details><summary>output</summary>

```
PASS AC30 dry run makes no writing call
PASS AC30 dry run deletes nothing
PASS AC30 dry run prints one line per planned create, comment, close
PASS AC30 dry run prints planned deletions
PASS AC31 one create per create-* row
PASS AC31 one comment per merge text, close comment per close
PASS AC31 one close per create-closed and close row
PASS AC33 no {{R…}} left in migration.md
PASS AC33 every create row has an issue number
PASS AC33 no placeholder in any sent text
PASS AC34 untracked deleting files gone in main and worktree
PASS AC34 tracked file still present
PASS AC34 edited file left, named, exit non-zero
PASS AC34 keep, factory/, trials/ unchanged
PASS AC34 no empty folder left
PASS AC35 only allowed calls
PASS AC35 first write after repo check and before.json
PASS impeccable repointed
PASS AC31 second run: zero creates, comments, closes
PASS AC32 fail at create:3: non-zero exit, every scratch file kept
PASS AC32 fail at create:3: re-run completes, no duplicate create or comment
PASS AC32 fail at comment:1: non-zero exit, every scratch file kept
PASS AC32 fail at comment:1: re-run completes, no duplicate create or comment
PASS AC32 fail at close:1: non-zero exit, every scratch file kept
PASS AC32 fail at close:1: re-run completes, no duplicate create or comment
self-test: 25/25 PASS
```

</details>

### Notes for the trial

- Twin parents (#250, #251, #252) have no milestone and apply can't add them (it never edits an issue), so the new milestones for those folders hold the tickets and the map, each starting `Part of #<twin>`. AC7's "parent issue row" is the twin's `merge` row there.
- The helper that paired twins drafted a comment for `stop-when-call-ends/map.md` on #214; the builder overrode it to `nothing newer` (in *Calls for the owner*).
- `migration.md`'s first line changes on every `gen.mjs` run; the GitHub closes table is rebuilt from the live open list each time.

## Round 2

**Gate skipped: no code changed.** Nothing under `src-tauri/` or `src/` changed this round. Fixes the three blocking charges of trial 1, applies the owner's rulings Q20 to Q22, and fixes the five quality charges and AC19.

### What changed, per charge and ruling

- **C-corr-1** (`apply.sh`): `--apply` takes `<state dir>/lock` before its first `gh` read, by renaming a temporary folder that holds its pid. A second run finds the lock held by a live pid and exits 2 before any call. The lock is released on every exit: an `exit` handler covers normal ends, failures and `process.exit`. SIGINT, SIGTERM and SIGHUP handlers exit with 130, 143 and 129. Each write is followed by an awaited pause, so a signal is handled between calls. A lock whose pid is dead (SIGKILL, power loss) is reported as stale and taken over.
- **C-corr-2** (`apply.sh`, `gen.mjs`): `gen.mjs` writes `migration/twins.sha256`, the SHA-256 of each merge twin's `title\nbody` as read at build time (48 twins). Before any write, apply checks each close row's live title against the table, and each twin's live title and body against that hash. Any mismatch, or a missing issue, exits 2 and lists the rows.
- **C-corr-3 / P2** (`gen.mjs`): on a line that names Hex, a `#N` that isn't one of this repo's issue or PR numbers becomes `https://github.com/anomalyco/hex/issues/N`. That fixes R139 (877), R203 (632), R208 (630, 678), R220 (633) and R221 (1032). A new check fails the build (`PROBLEMS`) on any bare `#N` in a `migration/` text that doesn't resolve here or sits on a line naming Hex. Run on round 1's five texts, it flags all six refs.
- **Q20** (`gen.mjs`, `docs/wiki/README.md`): every wiki `Status:` line becomes `Tracked in GitHub:` plus links:
  - stories with a milestone (01, 03, 04, 05, 07, 10, 14, 16, 18) link the milestone and the story issue;
  - the 35 local-ai tickets link the milestone "10 · AI providers and models";
  - the rest (stories 02, 06, 08, 09, 11, 12, 13, 15, 17 and the phase 1 spec) link the milestones list.
  The stories index loses "All stories are draft" and the "Next up" section. The wiki index line now starts "GitHub holds the status". These choices are in *Calls for the owner*.
- **Q21** (`gen.mjs`, `apply.sh`, `docs/agents/issue-tracker.md`): R038, R084 and R129 are `create-closed` children (`Part of {{R040}}`, `#251` and `#250`), with no `wayfinder:map` label. Their evidence is the PR that built the feature (#231, #254, #253). Apply sets the milestone of an existing issue that a create row is `Part of`, when it differs from that row's milestone. That gives one `issue edit --milestone` each on #250, #251 and #252, after `before.json`; #70 already has its milestone and is skipped. The tracker doc says a spec beats a map and that the parent sits in its milestone.
- **Q22** (`AGENTS.md`, *Worktrees*): one line telling you to re-run `apply.sh --apply` after removing or pruning a worktree cut before the migration.
- **C-arch-2** (`gen.mjs`): a link whose text is a `.scratch/` path is replaced once, by the inline form. Probe run with "Next up" kept: `2. Echo handling (the issue "Echo handling: keep the call out of "Me"" (milestone Echo bleed), tickets 01 to 03)`.
- **C-compat-3** (`apply.sh`): `.impeccable/config.json` and `surfaces/*.md` are repointed in every checkout `git worktree list` shows. The self-test seeds both files in main and in the worktree.
- **C-corr-4** (`apply.sh`): line 3 sets `SELF="$SELF_DIR/$(basename "$0")"`.
- **C-corr-5** (`apply.sh`): a wiki source left because its target isn't on origin goes into a `wiki target not on origin yet, left in place:` list in the summary, and the exit is 1.
- **C-corr-6** (`apply.sh`): each body file is removed in `try/finally`, and any still open is removed by the `exit` handler, which also covers the `process.exit` paths that skip `finally`. The 7 leftover `apply258-*` self-test folders in `$TMPDIR` (from killed runs) were deleted. No `apply258-*.md` files were left there.
- **AC19 / R113** (`gen.mjs`): a folder whose markdown files all become issues is named by its milestone. R113 now says "Tickets: the issues in the milestone "Meeting notes settings overview"". A recheck over `migration/` and `docs/wiki/` finds 0 `.scratch/` refs to a non-`keep` row.
- **C189** (`gen/done-D.tsv`): the evidence is now `#227 (closed #194, #197); f71f291 (closed #192); 0287cb2 (closed #196)`, the PR and commits that closed the four children #189's own comment names. `evidenceOk` ignores a trailing note in parentheses.

Counts: create-open 51 (was 54), create-closed 70 (was 67), merge 48, wiki 36, drop 18, keep 12; GitHub closes: close 2, stays open 29. Real dry run (read-only `gh`): 1 label, 14 milestones, 3 `issue edit --milestone` (#250, #251, #252), 121 creates, 73 comments, 72 closes (corrected in round 3: the 70 and 69 first written here came from a dry run before Q21 added three create-closed rows), 0 write calls, exit 0. It would delete 217 files in main, 217 in this job's worktree and 187 in `myna.trial-beta-26`.

### Oath (author witness)

1. **Architecture.** Still no app change. `gen/gen.mjs` (builder tool) reads the main checkout's `.scratch/`, the TSVs and read-only `gh` lists (issues with body, all PR numbers, milestones with numbers). It writes `migration.md`, `migration/*.md`, `migration/sources.sha256`, the new `migration/twins.sha256` and `order.txt`, and rewrites `docs/wiki/*.md` from source, with `Status:` lines turned into links. `apply.sh --apply` runs in this order:
   1. lock (`<main>/.scratch/factory/258/lock`);
   2. auth and repo check, then the issue list (now with milestone);
   3. the re-check of close titles, twin hashes and parent milestones (exit 2 on a mismatch);
   4. `before.json`, then comments, labels and milestones;
   5. twin parents' milestone edits;
   6. creates, merge comments, closes, write-back;
   7. deletions in every checkout, `.impeccable` in every checkout;
   8. the summary.
   State: GitHub markers as before, plus the lock folder while a run is live.
2. **Why this approach.**
   - Lock: a rename-into-place folder with a pid, not `flock`, which macOS lacks as a command. Node has no `flock` either.
   - Signals: handled by awaiting the pause between writes. The alternatives were a shell trap in the wrapper, which doesn't know the lock path, or making every call async. A pid check covers SIGKILL, which nothing can trap.
   - Twin hashes instead of copying twin bodies into the pack: the bodies would put already-public text through the leak check and double the pack's size.
   - Hex refs as full URLs: that is the judge's second option, and GitHub renders them as `anomalyco/hex#N`.
   - Q20 links use milestone numbers for existing milestones, which are stable URLs.
3. **Assumptions.**
   - `gh issue list --json body` returns the same body to `gen.mjs` and to apply. If it ever normalises differently, every twin mismatches and apply exits 2 before writing, which is safe but blocks.
   - Story `NN` maps to the milestone titled `NN · …` and the issue titled `Story NN:`. If a story was tracked elsewhere, its page points at the milestones list instead.
   - Local-ai tickets belong to milestone 10. That is a judgment, listed in Calls.
   - Hex's `#N` refs are issues. If one is a PR, GitHub redirects `/issues/N` to `/pull/N`.
   - Only Hex is named as an upstream. Another project's `#N` above this repo's highest number would still be caught by the P2 check; a lower one on a line not naming Hex would not.
4. **Races and failure.**
   - Two `--apply` runs: the second exits 2 before any call (self-test).
   - SIGTERM mid-run: exit 143, lock released, nothing deleted (self-test). SIGKILL: the lock stays with a dead pid; the next run takes it over and finishes with no duplicate (self-test).
   - Two runs that both find the same stale lock could race. This is commented as a shortcut: one owner, one-shot script.
   - A signal during the deletion phase, which is synchronous, is handled after deletions end.
   - Q22 re-run: a later edit to a twin's body makes the re-run exit 2 before deleting anything. The message names the row, and the owner must regenerate `twins.sha256`.
   - Older Myna builds: unaffected.
5. **Proof.**
   - `sh apply.sh --self-test` from the pack folder (relative `$0`) → `self-test: 41/41 PASS` (was 25; 16 new checks, 18 failing before the fix).
   - `./apply.sh` → exit 0, `0 write call(s)`, `grep -c '^would: gh issue edit'` → 3.
   - `./leak-check.sh` → `leak-check: clean (259 files)`. `--self-test` → PASS.
   - `node gen/gen.mjs` → no `PROBLEMS`. A second run changes only the `Built:` line.
   - `grep -rn '^\**Status' docs/wiki` → nothing (AC38).
   - The P2 check run on round 1's R139/R203/R208/R220/R221 → 6 flagged.
6. **Blast radius.**
   - `apply.sh` now makes 3 `issue edit --milestone` calls, the only edits to existing issues (AC35 as amended). `gen.mjs` output changed in the 5 Hex texts, R113, the 3 map rows, C189, Calls, and 55 wiki pages' status lines.
   - `AGENTS.md` gains one line. `issue-tracker.md` gains one sentence.
   - Anyone running `apply.sh` must now have `migration/twins.sha256` in the pack. `gen.mjs` writes it.
7. **Not tested.**
   - `--apply` against real GitHub (forbidden before approval).
   - The exact rendering of `Tracked in GitHub:` links, and the Hex URLs on GitHub. Checked by reading, not in a browser.
   - Whether local-ai belongs to milestone 10 (owner's call).
   - Signal handling when the signal arrives during a long synchronous `gh` call: handled after the call returns, not tested separately.

### Gate

gate skipped: no code changed. Test counts before and after: not run (no app code changed). Script self-test: 25 → 41 checks, all pass.

**leak-check.sh** (pass, under 1 s)

<details><summary>output</summary>

```
leak-check: clean (259 files)
```

`--self-test`:

```
seeded.md:5: class 4 (value from .env.local or .secrets/)
seeded.md:6: class 5 (name marked removed)
self-test: seeded hits 7, classes reported 1,2,3,4,5, clean-file hits 0, matched values printed 0: PASS
```

</details>

**apply.sh --self-test** (pass, 77 s, run as `sh apply.sh --self-test` from the pack folder)

<details><summary>output</summary>

```
PASS C-corr-4 SELF is an absolute path
PASS AC39 dry run lists exactly three issue edit --milestone, on #250 #251 #252
PASS AC35 only allowed calls
PASS AC35 first write after repo check and before.json
PASS AC39 issue edit --milestone on #250 #251 #252 once each, after before.json, into its children's milestone
PASS C-compat-3 .impeccable config.json and surfaces/*.md repointed in every checkout
PASS C-corr-6 no body file left in TMPDIR
PASS C-corr-1 lock released after a run
PASS AC31 second run: zero creates, comments, closes, edits
PASS AC32 fail at edit:1: non-zero exit, every scratch file kept, lock released, no body file left
PASS AC32 fail at edit:1: re-run completes, no duplicate create or comment
PASS C-corr-2 a close row's title changed: exit 2, no write, every file kept
PASS C-corr-2 a merge twin's title changed: exit 2, no write, every file kept
PASS C-corr-2 a merge twin's body changed: exit 2, no write, every file kept
PASS C-corr-2 a merge twin is gone: exit 2, no write, every file kept
PASS C-corr-1 a concurrent run is refused with exit 2 before any gh call
PASS C-corr-1 SIGTERM stops the run and releases the lock
PASS C-corr-1 a crash (SIGKILL) leaves a stale lock
PASS C-corr-1 re-run after a crash takes the stale lock, completes, no duplicate, lock released
PASS C-corr-5 wiki source left: exit 1, listed in the summary
self-test: 41/41 PASS
```

The other 21 lines (AC30 to AC34, the other AC32 cases) pass as in round 1.

</details>

**apply.sh dry run** (pass, read-only `gh`, about 10 s): exit 0, `dry run done: 0 write call(s)`. Planned: label create 1, milestone create 14, issue edit 3, issue create 121, issue comment 73, issue close 72 (corrected in round 3). Would delete 621 files across three checkouts.

## Round 3

**Gate skipped: no code changed.** Only `apply.sh` changed this round. It fixes the two blocking charges of trial 2, C-corr2-1 and C-corr2-2 (C-corr-1 closes with C-corr2-1), and corrects Round 2's counts above.

### What changed

- **C-corr2-1** (`apply.sh` `lock()`): a stale lock is taken over by renaming it to `lock.stale.<pid>`, then removed.
  - Only one run's rename succeeds. The loser gets ENOENT and retries the normal rename into place.
  - If the renamed folder's pid isn't the dead one, a live lock replaced the stale one in between. The run puts it back and retries.
  - The refusal now ends "If no apply is running, delete `<lock>` and re-run."
  - The `shortcut:` comment is gone.
  - `APPLY_TEST_LOCK_DELAY_MS` (self-test only) widens the gap between the pid check and the takeover.
- **C-corr2-2** (`apply.sh` preflight): `comments` and the marker scan are read before the re-check. Then:
  - A close row whose issue is CLOSED or carries its close marker is not re-checked.
  - A merge twin whose merge-marker comment exists is not re-checked.
  - A `nothing newer` twin is not re-checked once any create marker exists. Those rows never get a comment, so a create marker is the only proof that an earlier run passed the full check before its first write. Without this, 47 of the 48 twins could still block a Q22 re-run. This goes one step beyond the judge's wording, to meet its stated aim: Q22's "re-running clears it with no GitHub write".
  - A parent with a `Part of` child already created gets no `issue edit --milestone`. The edit runs before the creates, so a created child proves it was done.
  - A first apply (no markers) is checked in full as in round 2.
- `build.md` Round 2: 73 comments and 72 closes (were 70 and 69).

### Oath (author witness)

1. **Architecture.**
   - Only `apply.sh` changed. `lock()` runs first in `--apply`: it renames `lock.<pid>` into `<main>/.scratch/factory/258/lock`. When the lock is held by a dead pid, it renames that lock to `lock.stale.<pid>`, checks the pid inside, removes it and retries.
   - Preflight order is now: auth, repo, the issue list, all comments and the markers, then the re-check (scoped to unapplied rows), then `before.json`, labels and milestones.
   - State: GitHub markers, plus the lock folder while a run is live.
2. **Why this approach.**
   - `rename` of a directory is atomic on one filesystem, and the judge named it. `mkdir` with an `O_EXCL`-style pid file would still need a separate takeover step.
   - Keying "already applied" on GitHub markers keeps one source of truth, the same one the creates use. `before.json` is local and could be missing or stale.
3. **Assumptions.**
   - `rename(2)` of a directory onto an existing non-empty directory fails on APFS, which the self-test shows. If it didn't, two runs could both rename into place.
   - Any create marker means an earlier run passed the whole re-check. That is true because no write happens before the check passes. If a marker was ever made by hand, the `nothing newer` twins would go unchecked.
   - A dead pid isn't reused by an unrelated process between the check and the takeover. If it is, the run refuses with the new "delete the lock" hint instead of taking over.
4. **Races and failure.**
   - Two runs, one stale lock: one wins the rename and the other finds a live lock and exits 2 (self-test, 30 rounds, half with the second takeover delayed). On round 2's code the delayed rounds let both runs past the lock 15/15 times.
   - With three or more runs, the "put it back" rename could briefly leave no lock. Not tested.
   - SIGKILL during the takeover leaves `lock.stale.<pid>` behind. It is harmless, ignored and never deleted by apply.
   - A Q22 re-run after a later twin edit, a retitled closed issue or a hand-moved #250 now makes 0 writes, exits 0 and deletes (self-test).
5. **Proof.**
   - `./apply.sh --self-test` → `self-test: 44/44 PASS`.
   - The same 4 new checks with round 2's lock and re-check → `40/44 FAIL`: the 4 new ones, plus round 2's concurrent-run check, which now also expects the hint.
   - `./apply.sh` dry run → exit 0, `0 write call(s)`; 1 label, 14 milestones, 3 `issue edit`, 121 creates, 73 comments, 72 closes.
   - `./leak-check.sh` → `leak-check: clean (260 files)`.
6. **Blast radius.** Only `apply.sh` changed. A re-run now skips rows an earlier run handled, and its writes on a re-run can only be the not-yet-done creates, comments and closes. Nothing else reads `apply.sh`.
7. **Not tested.**
   - Real GitHub (forbidden before approval).
   - Three or more simultaneous runs.
   - A stale lock on a filesystem other than APFS.

### Gate

gate skipped: no code changed. Test counts before and after: not run (no app code changed). Script self-test: 41 → 44 checks, all pass.

**apply.sh --self-test** (pass)

<details><summary>output (the checks this round added or changed)</summary>

```
PASS C-corr-1 a concurrent run is refused with exit 2 before any gh call
PASS C-corr-1 SIGTERM stops the run and releases the lock
PASS C-corr-1 a crash (SIGKILL) leaves a stale lock
PASS C-corr-1 re-run after a crash takes the stale lock, completes, no duplicate, lock released
PASS C-corr2-1 stale lock, two runs at once, 30 times: exactly one past the lock every time, half of them with the second run's takeover delayed (30/30)
PASS C-corr2-2 re-run after apply, #250 moved by hand: no write, no issue edit, it stays moved
PASS C-corr2-2 re-run after apply, with twin bodies edited and a closed issue retitled: exit 0, 0 writes, files deleted
self-test: 44/44 PASS
```

Round 2's four C-corr-2 first-run seeds (close title changed; twin title changed, body changed, gone) still pass: exit 2, no write, every file kept.

Against round 2's `lock()` and re-check (red):

```
FAIL C-corr-1 a concurrent run is refused with exit 2 before any gh call
FAIL C-corr2-1 stale lock, two runs at once, 30 times: exactly one past the lock every time, half of them with the second run's takeover delayed (15/30)
FAIL C-corr2-2 re-run after apply, #250 moved by hand: no write, no issue edit, it stays moved
FAIL C-corr2-2 re-run after apply, with twin bodies edited and a closed issue retitled: exit 0, 0 writes, files deleted
self-test: 40/44 FAIL
```

</details>

**leak-check.sh** (pass, under 1 s): `leak-check: clean (260 files)`.

**apply.sh dry run** (pass, read-only `gh`): exit 0, `dry run done: 0 write call(s)`. Planned: label create 1, milestone create 14, issue edit 3, issue create 121, issue comment 73, issue close 72.

## Round 4

An extra round approved by the owner (Q26). **Gate skipped: no code changed.** Only `apply.sh` changed. It makes the two fixes ruled in trial 3, nothing else.

### What changed

- **C-r3-1 / Q24** (`apply.sh` `lock()`): there is no automatic takeover any more. When the lock can't be taken, apply exits 2 before any call. The message ends "If no apply is running, delete `<lock>` and re-run." This holds whether the lock's pid is alive, dead or unreadable. The round-3 takeover, its put-back and the `APPLY_TEST_LOCK_DELAY_MS` hook are removed; nothing else used the hook. Round 3's description of the takeover in this file is superseded. `AGENTS.md` already tells the owner to re-run apply, so it gets no new line, and no other doc described the takeover.
- **C-r3-2 / Q25** (`apply.sh`): `const ranBefore = creates.every(r => num[r.Row]);`. A `nothing newer` twin's check is skipped only after a complete apply. A crashed first run is checked in full on its re-run.

### Oath (author witness, short)

1. **Architecture.** `lock()` renames `lock.<pid>` into place or exits 2. The re-check skips a `nothing newer` twin only when every create row has its marker on GitHub.
2. **Why this approach.** The owner chose a manual delete (Q24) over a takeover mutex. A crash costs one `rm -r` of the lock folder, and no race is left in apply's lock code.
3. **Assumptions.** A dead pid in the lock really is a crash. If the owner deletes the lock while an apply is running, two runs can overlap. The message says "if no apply is running" for that reason.
4. **Races and failure.**
   - Two runs started together: one gets past the lock, the other exits 2 (30/30).
   - A dead-pid lock stops every run until it is deleted.
   - A crashed first run with some creates, followed by a deleted `nothing newer` twin: the re-run exits 2 before any write.
5. **Proof.** The commands below. The 3 new checks failed before the code change (`44/47 FAIL`).
6. **Blast radius.** `apply.sh` only.
7. **Not tested.** Real GitHub (forbidden before approval).

### Gate

gate skipped: no code changed. Test counts before and after: not run (no app code changed). Script self-test: 44 → 47 checks, all pass.

**apply.sh --self-test** (pass)

<details><summary>output (checks added or changed this round)</summary>

```
PASS C-r3-1 re-run after a crash: exit 2 with the delete hint, no gh call, lock kept (Q24: no automatic takeover)
PASS C-r3-1 after the lock is deleted: completes, every create made once, no duplicate, lock released
PASS C-corr2-1 two runs at once, 30 times: exactly one past the lock every time (30/30), lock released
PASS C-r3-1 dead-pid lock, two runs at once: neither gets past it, both say how to clear it
PASS C-corr2-2 re-run after apply, #250 moved by hand: no write, no issue edit, it stays moved
PASS C-corr2-2 re-run after apply, with twin bodies edited and a closed issue retitled: exit 0, 0 writes, files deleted
PASS C-r3-2 crashed first run (2 creates), then a nothing-newer twin deleted: re-run exits 2 before any write, every file kept
self-test: 47/47 PASS
```

Before the code change (red):

```
FAIL C-r3-1 re-run after a crash: exit 2 with the delete hint, no gh call, lock kept (Q24: no automatic takeover)
FAIL C-r3-1 dead-pid lock, two runs at once: neither gets past it, both say how to clear it
FAIL C-r3-2 crashed first run (2 creates), then a nothing-newer twin deleted: re-run exits 2 before any write, every file kept
self-test: 44/47 FAIL
```

</details>

**leak-check.sh** (pass): `leak-check: clean (261 files)`.

**apply.sh dry run** (pass, read-only `gh`): exit 0, `dry run done: 0 write call(s)`. Planned: label create 1, milestone create 14, issue edit 3, issue create 121, issue comment 73, issue close 72.
