# Trial 1: #258, move the .scratch/ tracker into GitHub Issues

Target: `528ace1..f8505b8` on `factory/258-move-scratch-tracker-to-github`. Spec: [spec.md](spec.md). Factory mode.
Leaks are named by row id and class only, never quoted (spec AC22).

## 1. Tier: high

| Row | Matched by |
|---|---|
| High · User data loss | `apply.sh:152`, `fs.unlinkSync(path.join(S, p))`: deletes the owner's local `.scratch/` markdown files, most never committed, in the main checkout and every worktree |
| Low | everything else: docs, `docs/wiki/`, the pack, `.gitignore`, the comment in `.config/wt.toml`, comment-only lines in `src-tauri/src/echo.rs:2` and `src-tauri/src/title.rs:1` |

The spec expected low; it reasoned from the PR diff, not from what `apply.sh` does when run. Roster (high): correctness, compatibility, architecture, security, evidence. No ui or ux: no `.svelte`, `src/routes/` or `extension/` change. Security's brief: neither *Agent sandbox* nor *Permissions & signing* matched; general list plus leaks.

## 2. Testimony

### Author witness (build.md, round 1)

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

### Fresh witness (from the code alone, without build.md)

1. **Architecture.** No app code changes; Rust edits are comments in `src-tauri/src/echo.rs` and `title.rs`. Three parts. Data: the pack holds `migration.md` (Files, GitHub closes, Names, Calls for the owner, To create), `migration/Rxxx.md` (exact public texts), `migration/order.txt`, `migration/sources.sha256`, `apply.sh`, `leak-check.sh`, `gen/` (`gen.mjs` plus TSVs). `docs/wiki/` holds the moved product and local-ai docs (renames from `.scratch/myna/` to `docs/wiki/product/`); `.scratch/myna/handoffs` and the tracked `.DS_Store` are deleted. Docs edits: AGENTS.md, README.md, docs/agents/issue-tracker.md, ADR 0002, trial SKILL.md, factory trackers/scratch.md, .config/wt.toml, .gitignore. Flow after: `apply.sh` (sh wrapper, inline node) reads migration.md and migration/; preflight gh calls (auth, repo = dhruvsaxena1998/myna, issue list, comments via `gh api --paginate`, labels, milestones); with `--apply` saves before.json to the main checkout's `.scratch/factory/258/` (a dry run doesn't); then labels, milestones, creates (order.txt, `{{R…}}` filled), merge comments, closes, write-back into migration.md, local deletions (main checkout and every `git worktree list` entry; a file only if untracked, its action is create-*, merge, wiki or drop, and its sha256 matches; wiki sources only if the target is on origin); last, repoints `.impeccable/config.json` and `.impeccable/surfaces/*.md`. State: GitHub bodies and comments (markers), migration.md, before.json, the local scratch files. Entry points: `apply.sh`, `apply.sh --apply`, `apply.sh --self-test`, `leak-check.sh`.
2. **Why this approach.** Alternatives seen: leave `.scratch/` (two drifting trackers, invisible to agents and the dashboard); GitHub import or creating by hand (not reviewable, not idempotent); editing twin issues (the spec forbids it, so twins only get a comment); pushing public with no gate (instead a leak check plus owner approval). Markers rather than GitHub search because the search index lags. Why Q1-Q12 were decided as they were: don't know from the code.
3. **Assumptions.** `gh` logged in with write rights (else preflight exits 2 before any write). The main checkout's `.scratch/` is at `dirname(git-common-dir)`; if not, the wrong tree is scanned. **The live GitHub state still matches migration.md (built 2026-12-02 16:10 UTC): if a twin body, an issue's status or the open list changes before apply, merge, close and stays-open rows go stale, and apply only skips on markers, so it won't catch that.** Titles and labels don't break gh arguments; the stub doesn't model GitHub rules (title length, label limits, the milestone API). The 8 s pause keeps under the secondary rate limit, ~220 writes in ~30 min; a rate-limit failure exits 2 and a re-run continues. The evidence for the 67 create-closed rows is correct: it becomes public "Done: <evidence>" comments; not re-verified row by row. Leak patterns plus the hand-built Names table catch everything; names and transcripts rely on the Names table and review, not checked row by row. A worktree file that differs from the table-time copy is left and apply exits 1.
4. **Races and failure.** A failed gh call exits 2, deletes nothing, leaves a partial set of issues; a re-run finds markers and continues. Create then crash before close: the close is retried, the closing comment skipped if its marker is posted. Kill before write-back: the map is rebuilt from markers. Crash between writing migration.md and deleting: both intact, re-run safe. **Nothing locks: two concurrent `--apply` runs would double-create (read-then-write on markers); someone editing issues or milestones mid-run isn't guarded.** `wt remove`'s pre-remove hook can resurrect deleted files from a stale worktree; re-running apply clears them with no GitHub write. Older Myna builds: app, database and settings untouched. The one data-loss risk is deleting never-committed scratch files; mitigations are the sha256 check and the wiki-target-on-origin check.
5. **Proof (ran).** `apply.sh --self-test` → `self-test: 25/25 PASS`. `leak-check.sh` → `leak-check: clean (257 files)`. `apply.sh` (dry run) → `would: gh …`, `would delete …`, `would repoint` lines, ending `dry run done: 0 write call(s)`. `gh issue list --state open --limit 500` → 32 open; all but #258 are in the GitHub closes table (close 2 + stays open 29 = 31). Not run: pnpm check, cargo test, clippy (comment-only Rust change); after-apply table counts; `git grep '.scratch/' -- ':!docs/factory'`.
6. **Blast radius.** Readers of `.scratch/myna/` or `.scratch/local-ai/` paths: `.impeccable/` (handled by apply), the echo.rs fixture comments, any skill or script naming `.scratch/` as the tracker. The factory scratch tracker stays, no longer depending on issue-tracker.md. **Other worktrees hold copies apply would delete: 187 files in `myna.trial-beta-26` alone in the dry run.** `.gitignore` now ignores all of `.scratch/`. Intended: ~120 new issues, ~48 comments on twins, new milestones, labels needs-triage and needs-info, all public; deletion of local scratch files; the wiki moves. The pushed pack and `docs/wiki/` are already public.
7. **Not tested.** Apply against real GitHub (stub doesn't model real gh output, validation, rate limits, pagination). Re-verification of the 67 done verdicts. The Names table and transcript-like content (no check beyond patterns; didn't read all 257 files). A real worktree set, other than the self-test's temporary one; the `wt remove` interaction. **Whether `#NNN` links in the migrated text point where the author meant.** Whether the docs rewrites left stale `.scratch/` references.

## 3. Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | **L1** stale table: only the witness names drift between build (16:10 UTC) and apply; apply checks markers, not that each twin, open issue and close target is still as the table assumed. **L2** write count: author ~330 writes, witness ~220; the dry run plans 275 (121 + 70 + 69 + 1 + 14). Rate-limit timing rests on it. **L3** both: the 67 create-closed verdicts aren't re-verified row by row, and they publish "Done: <evidence>" claims. **L4** both: names and real meeting or dictation text rely on a Names table nobody checked row by row. |
| 4 | **L5** only the witness: no lock, so two concurrent `--apply` runs double-create. **L6** the author says other worktrees keep their tracked copies; the witness counts 187 deletions in `myna.trial-beta-26`, another session's worktree. Whose edits can that remove, and is the sha256 guard enough there? |
| 5 | agree (leak-check file counts 255 vs 257: later commits) |
| 6 | **L7** only the witness: stale `.scratch/` references left in repo docs, skills and scripts after the rewrite (no grep run). **L8** `.gitignore` now ignores all of `.scratch/`: branches still tracking `.scratch/myna/` (trial-beta-26) after they merge or rebase. |
| 7 | **L9** (both say untested): real `gh` validation (title length, milestone API, label limits). **L10** (witness): `#NNN` references copied from scratch text: some scratch files cite numbers that aren't this repo's issues (`paste-last` #877, `smart-spacing` #632, `spoken-formatting` #630 #678, `stop-when-call-ends` #835). On GitHub they auto-link to unrelated or future issues. **L11** (author): `trial-beta-26` un-rebased keeps tracked copies until rebased or re-apply. |

## 4. Charges

### Phase zero: Verify (Evidence)

Matrix in [verify.md](verify.md): 34 pass, 1 fail (AC19), 2 waiting (AC36, AC37: after apply). All 69 create-closed and close rows checked (every PR merged, every commit an ancestor of origin/main, every `path::name` present); ~20 create-open rows sampled, the work still absent on main. Leads from Evidence:

- **E1** AC19 fail, R113: its text points at local scratch tickets that apply deletes.
- **E2** C189's evidence (#213, #227) is thin; its own comment names #192, #194, #196, #197 (all closed).
- **E3** AC7: the Ask, Markdown and MCP milestones' parents are twins outside the milestone; Echo bleed has two parent-shaped rows (R038, R040).
- **E4** R084, R129, R038: maps created next to their twin spec issues; R084's title nearly repeats #251.
- **E5** Names table: 172 rows, none `removed`; several "kept: first named in the repo by this job", including GitHub handles.
- **E6** R235 says "nothing built", but an idle-unload setting (`stt_unload_secs`, 300 s) exists.
- **E7** `sh apply.sh --self-test` crashes (`r.out.match is not a function`); `./apply.sh --self-test` works.
- **E8** the dry run plans 187 deletions in the unrelated worktree `myna.trial-beta-26`.
- Mutation: removing apply's "already applied" skip turned the self-test red (22/25). A second mutation hung and was killed: no result.
