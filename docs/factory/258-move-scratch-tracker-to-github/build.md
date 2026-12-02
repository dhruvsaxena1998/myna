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
