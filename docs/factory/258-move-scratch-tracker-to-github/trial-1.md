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

### Phase one: architecture

### C-arch-1: The wiki keeps stale `Status:` lines that say the opposite of GitHub, and the stories index contradicts its own pages
- prosecutor: architecture
- class: quality
- where: docs/wiki/product/stories/README.md:3 and :7-8; docs/wiki/product/stories/*.md:3 (Status lines); docs/wiki/product/spec.md:3; docs/wiki/local-ai/issues/*.md:4; docs/wiki/README.md:5
- evidence: The stories index says "All stories are **draft**". The story pages disagree: 04 is `done`, 11 is "core and suggestion built (2026-12-01)", 02 is "built on `feat/onboarding`... awaiting a clean-Mac test", and 01, 03, 05, 07, 14, 16 and 18 are `ready`. The index "Next up" block carries a frozen 2026-11-18 priority. The 19 `Status:` lines in `local-ai/issues/` all say `resolved`. `docs/wiki/README.md` tells the reader "GitHub wins" and does not say which lines are stale. Q10 says the wiki's purpose is that an agent can read "its status". A reader who trusts these lines gets wrong answers. AGENTS.md:17 and README.md:22 send agents to the wiki without saying status is elsewhere. The warning sits only in the wiki README. This is the drift the migration set out to remove, now spread across 18 stories, the spec and 19 pages.
- experiment: none (grep shows it)
- spec-change: yes, if the fix is to strip the lines or replace them with a milestone link. Otherwise the fix is a single rule: the wiki carries no `Status:`, and each story page links its milestone or issue.

### C-arch-2: The Echo bleed "Next up" line in the stories index has a nested, duplicated link-rewrite
- prosecutor: architecture
- class: quality
- where: docs/wiki/product/stories/README.md:8
- evidence: The text reads: `Echo handling (the issue “Echo handling: …” (milestone Echo bleed) (the issue “Echo handling: …” (milestone Echo bleed)), tickets 01 to 03)`. The rewrite (a reference rewritten to a title) was applied twice. It names no issue number, so it doesn't link. Other rewritten references in the wiki are probably the same, because `gen.mjs` does this mechanically. The Names and leak checks don't look for it.
- experiment: grep the wiki for `(the issue “` and `(milestone ` to count how many rewrites are unlinked or doubled.

### C-arch-3: Milestone and parent structure breaks AC7 and Q5 for the twin-parented features (E3, E4)
- prosecutor: architecture
- class: quality
- where: docs/factory/258-move-scratch-tracker-to-github/migration.md:50,52,96,141,475-486 (R038, R040, R084, R129)
- evidence: For Markdown (R084) and MCP (R129), the real parents are the twins #251 and #250, which carry no milestone. The new milestone therefore holds a map issue and tickets, and the parent sits outside it. R084's title ("Save each meeting as Markdown in a folder") nearly repeats #251. The Markdown and MCP map issues are labelled `wayfinder:map` and sit next to the twin spec issues, so a reader sees two "parents" per feature. Echo bleed has R040 (spec, `ready-for-agent`) and R038 (map, `wayfinder:map`). Its Notes line says the spec is the parent, but both are created as peers. The tickets' `Part of` line points at one of them, and a `wayfinder:map` that is not the parent contradicts `docs/agents/issue-tracker.md` ("its spec or map is the milestone's parent issue"). Apply cannot edit a twin (AC35), so the structure is baked in. The owner should decide before approving: either accept the twin outside its milestone and write that down in the issue-tracker conventions, or let apply add one milestone-assign call for the twins.
- experiment: none
- spec-change: yes, since a fix means either a new apply write (edit a twin's milestone) or an amended AC7.

### C-arch-4: The migration artefact is large and mixes review material with generator internals
- prosecutor: architecture
- class: architecture-debt
- where: docs/factory/258-move-scratch-tracker-to-github/gen/ (gen.mjs 443 lines, 7 TSVs, merge/); migration.md (540 lines, plus 124 files under migration/)
- evidence: `gen/` is not in the spec. It is also the only place the "removed" names exist (as hashes) and where the done-ness verdicts are recorded (`done-A…D.tsv`), so these are evidence the owner never sees in `migration.md`. The author witness says the first line of `migration.md` changes on every `gen.mjs` run and that the closes table is rebuilt from live GitHub, so the file the owner approves is not reproducible from the repo alone. Approval load: 540 lines across 6 tables plus 124 text files, most of them public bodies. A table row per file is what Q2 asks for, so the size is not itself a fault. The fault is that `gen/` and the pack stay in `main` forever (ADR 0004 says the pack merges), so about 250 KB of one-off tooling ships in the repo. Deeper fix: after apply and a verified check, delete `gen/`, `apply.sh` and `leak-check.sh` from the tree (git history keeps them), leaving only `migration.md` as the record. File it as an issue.
- experiment: none

### C-arch-5: The docs describe one tracker, with two places left behind
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/trackers/scratch.md:1-17; docs/agents/issue-tracker.md; AGENTS.md:3-5; docs/wiki/product/stories/04-dictation.md:92
- evidence: AGENTS.md, `docs/agents/*`, ADR 0002 and the ADR 0004 line are consistent: GitHub Issues is the tracker, and `.scratch/` is a setting plus runtime state. GLOSSARY.md has no tracker terms, so there is nothing to fix there. Two gaps remain. (a) `trackers/scratch.md` still documents `.scratch/<feature>/issues/NN-*.md`, which is the very tracker being retired. It stays as a selectable option, so the factory skill keeps a gitignored tracker that nothing in the docs now gives a reason for. It is fine as a setting, but `AGENTS.md` should not need to explain it, and nothing says that setting is not the default. (b) `04-dictation.md:92` points at `.scratch/rules-cleanup/fixtures/…`, a path that apply deletes or moves. It is the only dead local path in the wiki. Also, the wiki's `local-ai/issues/` folder name collides with "issue" meaning a GitHub Issue (an answered question stored as a page). A rename to `local-ai/questions/` would remove the collision, but it is not worth blocking on.
- experiment: none

Leads closed by architecture: L1, L2, L3, L4, E5, L5, L6, L8, L11, E7, E8, L9, L10, E1, E2, E6 (owned by other prosecutors, or untestable without GitHub writes); L7 → C-arch-5; E3, E4 → C-arch-3. Not checked: every rewritten reference in all 124 texts (C-arch-2 is one confirmed instance); `.impeccable/` repointing.

### Phase one: compatibility

### C-compat-1: pre-remove rsync (and `wt step prune`) resurrects deleted scratch files in main, including from an un-rebased worktree
- prosecutor: compatibility
- class: compatibility
- where: .config/wt.toml:4 (`rsync -a --update --exclude node_modules .scratch/ '{{primary_worktree_path}}/.scratch/'`); interacts with docs/factory/258-move-scratch-tracker-to-github/apply.sh deletion loop (~l.138-157)
- evidence: none yet (read only). The hook copies EVERYTHING under the worktree's `.scratch/` into main, with `--update` (copies if the source is newer or the destination is missing). After apply deletes main's scratch markdown, any worktree that still holds copies (apply leaves edited files, and `myna.trial-beta-26` tracks 88 files in `.scratch/` and has 187 planned deletions) puts them back when it is removed or pruned. `AGENTS.md` makes `wt step prune` a routine step before every release. Result: deleted tracker files reappear in main's `.scratch/`, untracked and invisible to git. The author witness says the same for stale worktrees, but nothing in the diff touches the hook's behaviour (only its comment). Also, the "wiki" sources are deleted from main only if the target is on origin. A resurrected `.scratch/myna/*` in main would then shadow nothing but would be stale duplicates of `docs/wiki/product/`.
- experiment: In a temp clone, make a worktree, copy a file that apply deleted from main into the worktree's `.scratch/<feature>/issues/`, run the exact pre-remove rsync (substituting the path), and show the file reappears in main. Then run `./apply.sh` (dry run) afterwards and confirm it reports it as deletable again, i.e. that a re-run is the only cleanup. Decide: either add `--exclude` for the migrated folders or document "re-run apply.sh after pruning old worktrees".
- spec-change: no

### C-compat-2: `myna.trial-beta-26` (and any branch tracking `.scratch/myna/`) conflicts or silently diverges after main's renames
- prosecutor: compatibility
- class: compatibility
- where: .gitignore:1 (`.scratch/`); renames `.scratch/myna/**` and `.scratch/local-ai/**` to `docs/wiki/**`; deleted `.scratch/myna/handoffs` and tracked `.DS_Store`
- evidence: `git -C ../myna.trial-beta-26 ls-files .scratch` shows 88 tracked files; its merge-base with main is 1cb8bb02 (0.0.2-beta.26), so it carries the old tracked `.scratch/myna/` tree. Read-only inspection: no uncommitted changes there, none of its own commits touch `.scratch`. Consequences when it merges or rebases onto main: (a) rename detection follows `.scratch/myna/x.md` to `docs/wiki/product/x.md`, so any edit made on the branch to those files merges into the moved path (OK), but an edit to a handoff or the `.DS_Store` is a modify/delete conflict; (b) the new `.gitignore` ignores `.scratch/` entirely, but already-tracked files stay tracked, so the branch keeps showing them until it is rebased; (c) once rebased, git removes the tracked `.scratch/myna/` files from the working tree, which leaves the checkout's `.scratch/` copies gone, while main's apply already deleted untracked twins. A release cut from that worktree (`release.sh` runs from main, so this is lower risk) is unaffected. No app data is involved.
- experiment: In a scratch clone, `git checkout 1cb8bb02 -b t`, make a local edit to one `.scratch/myna/stories/*.md` and one handoff, then `git merge <the PR branch>`; report conflicts and whether the story edit lands in `docs/wiki/product/stories/`. Also run `git status --short` after the merge to confirm no tracked `.scratch` files are left over.
- spec-change: no

### C-compat-3: `.impeccable/` is repointed only in the main checkout; every other worktree keeps the old `.scratch/myna/prototype/` paths
- prosecutor: compatibility
- class: compatibility
- where: docs/factory/258-move-scratch-tracker-to-github/apply.sh:159-166 (`const imp = path.join(MAIN, '.impeccable')`); scripts/worktree-setup.sh:14 (`cp -n`, never overwrites)
- evidence: `.impeccable/config.json` in the main checkout has `ignoreValues.files` entries `.scratch/myna/prototype/index.html` and `.scratch/myna/prototype/mini-pill-variants.html`. Apply rewrites only `MAIN/.impeccable`. Existing worktrees hold their own copied `.impeccable/` (gitignored, copied once by `worktree-setup.sh` with `cp -n`), which keep the old paths; the prototype HTML no longer lives there after the rename, so impeccable's detector would flag `nested-cards` and `pulsing-dot` again in those worktrees (a noisy false positive, not a failure). New worktrees copy the repointed main copy (fine). Also: the repoint only runs if apply reaches the end (exit 2 earlier skips it), and apply's self-test only checks `config.json`, not `surfaces/*.md`.
- experiment: `grep -rn 'scratch/myna' ../myna.*/.impeccable` over every `git worktree list` entry to count stale copies; then in one such worktree run the impeccable detector on `docs/wiki/product/prototype/index.html` and show it reports `nested-cards`. Fix option: have apply repoint each `git worktree list` entry's `.impeccable/` too (same loop it already uses for deletions).
- spec-change: no

### C-compat-4: stale deleted-path references remain in code comments and a wiki story
- prosecutor: compatibility
- class: quality
- where: src-tauri/src/echo.rs:397-398 (the edited comment lines still name `.scratch/echo-bleed/probe/fixture.sh` and `MYNA_ECHO_FIXTURE=.scratch/echo-bleed/fixtures/4`); docs/wiki/product/stories/04-dictation.md:92 (`.scratch/rules-cleanup/fixtures/{parakeet,whisper,apple}/`); .claude/skills/factory/trackers/scratch.md (describes `.scratch/<feature>/issues/` as the tracker, still valid as a setting)
- evidence: `git grep -nE '\.scratch' -- . ':!docs/factory/258*' ...`. The `echo-bleed/fixtures/`, `echo-bleed/probe/` and `rules-cleanup/fixtures/` rows are `keep` in migration.md (R034, R039, R184), so those paths DO still exist on the owner's disk and the references are not broken for this machine. But `.scratch/` is gitignored and local, so on any other clone or fresh worktree (worktree-setup copies it from main, so fine there) the `#[ignore]` echo test cannot find its fixtures: that predates this change. No path that apply deletes is still named by a skill, script, hook or the dashboard (`factory/dashboard/server.mjs` reads `.scratch/factory`, `.scratch/factory/main.md` and, only for the scratch tracker, `.scratch/*/issues/*.md`; `.claude/factory/config.md` already says `tracker: github`). Only residual risk: if the owner flips the tracker back to `scratch`, the dashboard backlog will be empty after apply, which is the stated intent.
- experiment: after apply, from the main checkout run `git grep -nE '\.scratch/(myna|local-ai|[a-z-]+/(issues|spec\.md|map\.md))' -- . ':!docs/factory'` and expect empty; run `pnpm factory:dash` with `tracker: scratch` and confirm it shows an empty backlog rather than throwing.
- spec-change: no

Leads closed by compatibility: L6 → C-compat-1, C-compat-2 (sha256 and tracked-file guards protect committed copies and leave edited ones, exit 1); L7 → C-compat-4 (no other name of a deleted path in .claude, scripts, ADRs, docs/agents, README, GLOSSARY, AGENTS.md, src-tauri); L8, L11 → C-compat-2, C-compat-1. No charge: `scripts/worktree-setup.sh` (copies only untracked ignored files with `cp -n`); factory and trial skills and the dashboard (`.scratch/factory/` and `.scratch/trials/` stay ignored and spared by apply); links into `docs/wiki/` from README, ADR 0002, AGENTS.md, issue-tracker.md (all resolve); app stored data (only two doc-comment lines under src-tauri; `migrations_only_add` untouched). L1-L5, L9, L10: other prosecutors. Not run: any experiment; worktrees other than `myna.trial-beta-26`.

### Phase one: security

No charges: nothing reaches the bar of trust boundary, principal and outcome.

Leads closed, no charge:
- **L4, E5 (names, private companies, customers).** Whole Names table read; n-gram sweep over every migration/R*.md and docs/wiki/ file (capitalised bigrams, then rare capitalised words), the context of every hit read. Every person name is an invented sample. No private company or customer name. The owner's first name appears only in already-public places. One Names row's class is mislabelled (an invented speaker name filed as a company): a labelling slip, not a leak.
- **Third-party GitHub and Hugging Face handles** (~15 rows): public model and repo authors cited in research; already a call for the owner.
- **Text from real meetings or dictations:** none found in the new files; the sample meeting and dictation lines are scripted fixtures. 2 of 13 screenshots viewed, nothing private; 11 not viewed.
- **Interview title and participant in the three twin specs:** those rows are `merge` with nothing newer; no migration text or wiki file carries it. Whether it is already public on #250 and #251 was not checked.
- **URLs, hosts, IPs, local paths:** every host a public vendor or docs site; no IPv4 beyond loopback; one sandbox hostname from research is not the owner's or employer's; no `/Users` or `/home` paths; the employer domain appears nowhere.
- **`.env.local` and `.secrets/`:** fixed-string comparison printing file names and counts only: 0 hits in docs/, README.md, AGENTS.md, .claude/, .config/, the branch diff and its commit messages.
- **Changed files outside the pack and wiki:** the added lines are free of paths, emails, tokens and hostnames (checked by hand: leak-check.sh doesn't scan them).
- **Handoffs deleted from git:** already in public history; deleting adds no exposure.
- **migration/sources.sha256:** paths and hashes, feature names only.
- **Issue-body side effects:** no @mention, no cross-repo reference, no closing keyword before #N, no HTML or remote images.
- **apply.sh injection:** `gh` runs through spawnSync with an argument array, no shell; bodies through --body-file; the repo is hardcoded and checked before any write.
- **leak-check.sh blind spots** (none hides a real hit today; hardening for the owner): name matching misses possessive and hyphenated forms; a published hash of a short name can be dictionary-attacked (nothing is hashed now); it scans only the pack and docs/wiki/, not the other changed files, commit messages or the PR body; the `git@github.com` allowance isn't anchored; secrets match only as exact values, so a partial or split secret, or one with a prefix it has no pattern for, passes.

Read in full: leak-check.sh, apply.sh (the self-test block skimmed), the Names and Calls for the owner tables, verify.md, the added lines outside the pack. The other ~124 migration texts and ~118 wiki files were covered by whole-corpus sweeps with context reads of every hit, not line by line. spec.md, questions.md, context.md, build.md and events.md: not swept. Risk: a name or real meeting fragment that no sweep matches would not show here.

### Phase one: correctness

### C-corr-1: two concurrent `--apply` runs both create every issue and comment (L5)
- prosecutor: correctness
- class: correctness
- where: apply.sh:64-76 (read the markers), :90-98 (create), :103-104 (merge comment), :114 (close comment); no lock anywhere
- evidence: none yet. By reading: the only idempotency is "marker already in an issue body or comment", read once at preflight. Run A and run B both start before either creates, so both see no markers and both run `gh issue create` for all 121 rows. The 8 s pause makes the overlap window about 37 min. `before.json` is also written by whichever run gets there first. The `.scratch/factory/258` state dir sits next to the run, so a mkdir lock fits there.
- experiment: with the stub gh from `selfTest()` (a temp pack and an `APPLY_STATE_DIR`), start two `--apply` runs at the same time with `APPLY_PAUSE_MS=50`. Count the `issue create` calls per row id in the stub state. Expect two for some rows. Then re-run the same pair after adding a lock (for example `mkdir "$STATE_DIR/lock"`) and expect the second run to refuse.
- spec-change: no

### C-corr-2: apply acts on issue numbers copied from the table and never checks the live issue, so a stale table closes the wrong issue or deletes the only copy (L1)
- prosecutor: correctness
- class: correctness
- where: apply.sh:108-116 (the `closes` loop uses `r.Issue` and ignores `r.Title`), :101-105 (merge target number), :133-157 (deletion for `merge` rows whose Text is "nothing newer")
- evidence: none yet. By reading: `issues` (line 64) has each number's title and state, but nothing compares it to the table's Title column (C189 and C240 carry one) or to the twin the merge row was matched to. About 47 `merge` rows have no comment. Their only copy of the content is the twin's body on GitHub, as it was at 16:10 UTC. Apply deletes the local file with no check that the twin still exists or still matches. If the owner or another session edits, transfers or deletes #171-#174 (and the other twins) between build and apply, the local file goes and nothing holds its text. The two "close" targets (#189, #240) are closed on the table's say-so alone. Both are open and correct today.
- experiment: with the stub, seed `state.issues` so that #189 has a different title (and, separately, a twin has a different body). Run `--apply`. Expected today: the close and the deletion go through. After a guard (title equality for close rows, body match for `merge` rows, or a re-verify pass before deleting) it should stop with exit 2 before any write.
- spec-change: no (it adds a check; AC31's call counts stay the same)

### C-corr-3: Hex Labs upstream issue numbers will autolink to this repo's issues (L10)
- prosecutor: correctness
- class: correctness
- where: migration/R139.md:11 (#877), migration/R203.md:11 (#632), migration/R208.md:11 (#630, #678), migration/R220.md:11 (#633), migration/R221.md:11 (#1032). Row ids only; these are public issue bodies.
- evidence: `gh issue view 877|632|835` returns "could not resolve" today (the repo's highest number is 258; about 379 after apply). The refs are Hex's numbers ("Hex Labs 'Smart spacing' (#632)"), not Myna's. In a GitHub issue body a bare `#NNN` renders as a link, or as a link to an unrelated issue once the repo reaches that number. The same checks found no other bad numbers. #41-#44 and #70-#82 resolve to the intended Myna issues, and the PR refs #126-#128, #140, #142 and #253-#255 resolve to the intended PRs. `docs/wiki/research/hex/05-call-detection.md:53` also has `issue #835`, but a wiki file is a rendered blob and does not autolink.
- experiment: `grep -o '#[0-9]\+' migration/R*.md`, then `gh issue view` each number, and list the numbers that either don't resolve or whose context says "Hex". Expect those six refs. The fix is to write them as "Hex Labs issue 630" or as a URL, in the rows' Text (R139, R203, R208, R220, R221).
- spec-change: no

### C-corr-4: `sh apply.sh --self-test` (bare file name) crashes, so the self-test depends on how the script is invoked (E7)
- prosecutor: correctness
- class: quality
- where: apply.sh:3 (`SELF="$0"`) and the `run` helper in `selfTest()` (`spawnSync(process.env.SELF, …)`)
- evidence: Evidence's E7 (`r.out.match is not a function`). `$0` is passed on relative, and `spawnSync` with a bare name looks it up on PATH, so it fails with ENOENT and `stdout` is null. The real `--apply` path is not affected: it uses `SELF_DIR`, which is resolved to an absolute path, and `git -C`.
- experiment: from the pack folder run `sh apply.sh --self-test`, then `cd /tmp && sh <abs>/apply.sh --self-test`, then `./apply.sh --self-test`. After the fix (`SELF="$SELF_DIR/$(basename "$0")"`) all three should print 25/25 PASS.
- spec-change: no

### C-corr-5: the wiki-target guard only checks that the path exists on a possibly stale `origin/*` ref, and "left" does not change the exit code (L6, E8)
- prosecutor: correctness
- class: correctness
- where: apply.sh:136 (`inOrigin`, `git cat-file -e ref:path`), :151 (left, no `failed = true`), :168-170
- evidence: none yet. By reading: the check never fetches, and `origin/<branch>` (the factory branch) and `origin/main` are whatever was last fetched. It tests existence only, not that the content on origin is the content that `gen.mjs` wrote. A scratch source for a `wiki` row is deleted when an older revision of the target is on origin. Because the source is the unscrubbed original and gen re-derives the target from it, a later gen needs the source back; it comes back only from the build host's own copy. When the guard refuses, the file is printed as "left (wiki target not on origin yet)" and the run still exits 0 and prints "done", so a re-run is easy to forget. The risk is small: the target is committed on the local branch, and the sha256 guard covers the source.
- experiment: in a temp repo, commit a wiki target on `origin/main` with different content than the local one and delete its `.scratch` source with the stub. Check what happens (the source is deleted, because the check only asks whether the path exists). Then make the target absent from origin, run `--apply`, and check that the summary and the exit code say something was left.
- spec-change: no

### C-corr-6: `bodyFile` temp files are never removed
- prosecutor: correctness
- class: quality
- where: apply.sh:58 (writer), :93 and :104 (callers)
- evidence: each create and merge comment writes `apply258-<pid>-<hex>.md` into `os.tmpdir()` (about 122 files) with the public text and never unlinks it. Nothing deletes them on failure either.
- experiment: stub run with `TMPDIR=<empty dir>`; count `apply258-*.md` left after `--apply` (expect about 122) and after the fix (expect 0).
- spec-change: no

Leads closed by correctness, no charge: L2 (275 writes × 8 s ≈ 37 min, under the hourly create limit; a rate-limit failure exits 2 and a re-run continues); L3 (all 69 verified by Evidence; every create-closed row has non-empty evidence); L4, L7, L8, E1, E5, E6 (other areas); L6 (a copy in another worktree is deleted only if untracked there and byte-identical; the 988 unhashed live files are all `keep` rows; wiki-origin part → C-corr-5); L9 (all 16 milestones open, 14 new ones created first, titles under 256 characters, none starts with `-`, `needs-triage` created first; apply stops if no issue number can be read); L10 → C-corr-3 (58 `{{R…}}` refs all point at earlier `create-*` rows; order.txt complete, no duplicates; every text carries its own marker once); L11 (tracked set checked per checkout); E2 (#189 rightly closed: all nine sub-issues #190-#198 closed; only the cited evidence is weak, cosmetic); E3, E4 (mapping choices; R182 is not a twin of #58); E7 → C-corr-4; E8 → C-corr-5. Also checked, no charge: argument handling (anything but a literal first `--apply` is a dry run); the table parser and write-back; every `gh` failure exits 2 before write-back and deletion; writes only after the repo check and before.json; retries after a crash at each step; running from another directory.

### Phase two: Evidence's experiments

All run in `mktemp -d` throwaways (stub gh, a temp main repo, copies of apply.sh, a temp clone for the merge). No real `.scratch/` touched, no GitHub writes (only `gh issue view`).

- C-arch-1: **confirmed.** The stories index line 3 says "All stories are **draft**"; the pages say `done` (04), `ready` (01, 03, 05, 07, 14, 16, 18), "built…" (02), "core and suggestion built" (11). `status:.*resolved` matches 35 files in `docs/wiki/local-ai/issues/` (not 19). `docs/wiki/product/spec.md` still says "Status: draft".
- C-arch-2: **confirmed.** `grep -rn '(the issue “' docs/wiki` → 39 hits in 13 files, none with a `#<number>`, so none links. Exactly 1 doubled (the Echo line). 41 `(milestone ` hits.
- C-arch-3, C-arch-4, C-arch-5: no experiment applies (design and structure).
- C-compat-1: **confirmed.** After apply deleted a file from temp main, the exact hook command (`rsync -a --update --exclude node_modules .scratch/ <temp main>/.scratch/`) put the worktree copy back; a second dry run reported `would delete: main: .scratch/addon-protocol/issues/01-…md` again. A resurrected edited copy shows "edited since the table was built, left in place", exit 1. A re-run is the only cleanup unless the hook gets `--exclude` lines.
- C-compat-2: **confirmed.** Temp clone at 1cb8bb02, edited one story and one handoff, merged the PR head (a2d04a39): the story edit landed in `docs/wiki/product/stories/04-dictation.md`; the handoff gave `CONFLICT (modify/delete): .scratch/myna/handoffs/03-models-ticket-3.md` (`UD`). The only tracked `.scratch` file left after the merge is that conflicted one.
- C-compat-3: **partly confirmed.** `grep -rn 'scratch/myna' <wt>/.impeccable` → 5 lines each in main, the job worktree and `myna.trial-beta-26`; apply.sh:159-166 repoints only main. The detector run is untested: `impeccable` isn't installed.
- C-compat-4: **partly confirmed.** The tracked-file grep is empty today and stays so after apply. Residual references (`src-tauri/src/echo.rs:397-398`, `04-dictation.md:92`) name `keep` rows, so they exist locally. `server.mjs:93`'s `readdirSync`, run alone: throws ENOENT with no `.scratch` at all (fresh clone, `tracker: scratch`: predates this change); returns an empty backlog when only `.scratch/factory` exists (the owner's machine after apply).
- C-corr-1: **confirmed.** Two concurrent `--apply` runs (`APPLY_PAUSE_MS=50`) made 242 `issue create` calls: all 121 titles twice. With a `mkdir $STATE_DIR/lock` guard in a copy, run 2 exited 2 ("another apply is running") and there were 121 creates. That copy never releases the lock: a real fix must remove it on exit, or a re-run after a crash is blocked.
- C-corr-2: **confirmed.** With #189 retitled to an unrelated title, apply still ran `issue close 189`. With twin #172 removed from the stub's issue list and R001's hash seeded, apply deleted the scratch file, exit 0.
- C-corr-3: **confirmed.** `grep -o '#[0-9]\+' migration/R*.md` then `gh issue view`: 6 refs don't resolve (#630, #632, #633, #678, #877, #1032), in R139, R203, R208, R220, R221, each with "Hex" in context. Every other ref resolves to the intended Myna issue or PR.
- C-corr-4: **confirmed.** `sh apply.sh --self-test` from the pack folder crashes (Node stack trace); `./apply.sh --self-test` and `sh <abs>/apply.sh --self-test` from `/tmp` both print `self-test: 25/25 PASS`. The proposed fix not tried.
- C-corr-5: **confirmed.** Target on `origin/main` with different content: the source is deleted (exit 0, "deleted 1 file(s)"). Target absent from origin: prints `left (wiki target not on origin yet): …`, then "done: 275 write call(s)", exit 0.
- C-corr-6: **confirmed.** `TMPDIR` empty → `--apply` left 122 `apply258-*.md`; a 1-line unlink patch → 0 (not covering the gh-failure exit). About 6000 older `apply258-*.md` from earlier self-test runs were already in the shared `$TMPDIR`.

New charges: none. Processes left by Evidence: none (a `pnpm factory:dash`, the foreman's dashboard, is running).

## 5. Rebuttal (author witness: the builder, evidence only)

- C-arch-1: Partial rebuttal, from the spec. Its *Out of scope* list excludes this kind of rewriting. `spec.md:198`: "Rewriting or tidying the content of files moved to `docs/wiki/` beyond leak removal and fixing links the move breaks." The `Status:` lines are page content the move didn't break, and `gen.mjs` copies pages unchanged apart from links and leaks. The staleness is already flagged in one place: `docs/wiki/README.md:5` says "A page here may still carry the `Status:` line it had when it moved; GitHub wins." On the other parts (README.md and AGENTS.md don't carry that warning, and Q10 wants agents to read status from the wiki): no rebuttal.
- C-arch-2: No rebuttal on the doubled rewrite in `docs/wiki/product/stories/README.md`: it is a generator bug. On the claim that "none links": that part is by rule, not an omission. `questions.md:59` (Q16): "a forward or circular reference is written as the target's title". `spec.md:114`: apply "never edits an issue", so it can't put numbers back into issue bodies later. Nothing in the spec has apply write numbers into wiki pages either. So a wiki reference to an issue that doesn't exist yet can only be its title until a later docs change.
- C-arch-3: Partial rebuttal. The structure is spec-bound and already listed for the owner to decide. `spec.md:54`: when a folder has both a spec and a map, "the builder proposes which is the parent and what happens to the other, and lists the row under *Calls for the owner*". `migration.md:475`, `:480`, `:486` (R038, R084, R129) are those calls. `migration.md:469`, `:479`, `:485` record that twins #252, #251 and #250 can't join the milestones. `spec.md:114` and AC35 (`spec.md:185`) forbid editing an issue, so assigning a twin to a milestone would be a new kind of write. `build.md:102` gives the trial the AC7 reading. On the wording in `docs/agents/issue-tracker.md` and on R084's near-duplicate title: no rebuttal.
- C-arch-4: No rebuttal, with one fact. The first line changing on every run comes from the spec: `spec.md:26` says migration.md's "first line records when it was built (date and time)", and AC12 (`spec.md:153`) ties the closes table to issues that are "open now". So the closes table is rebuilt from live GitHub by design. That `gen/` is outside the spec, and that it stays on main: no rebuttal.
- C-arch-5: (a) Rebutted by the spec. `spec.md:129`: "`.claude/skills/factory/trackers/scratch.md` stays (the scratch tracker remains a factory setting, ADR 0004)". `spec.md:131` lists "the scratch tracker setting" among the references that stay as they are. (b) Rebutted. `04-dictation.md:92` points at `.scratch/rules-cleanup/fixtures/`, which is a `keep` row (R184), so apply neither deletes nor moves it. Evidence confirmed it exists (C-compat-4, phase two). AC27 (`spec.md:174`) allows "paths to `keep` files". On the `local-ai/issues/` folder name: no rebuttal.
- C-compat-1: Partial rebuttal. The spec already accepts this and names the cleanup. `spec.md:121`: "removing it un-rebased copies them back. Running `apply.sh --apply` again removes them and makes no GitHub write." Q17 (`questions.md`) says the same. Evidence showed this cleanup works: the re-run dry run lists the file as deletable again. On the edited-copy case and the missing `--exclude`: no rebuttal.
- C-compat-2: Partial rebuttal. The behaviour is the one `spec.md:121` describes ("keeps its tracked `.scratch/myna/` and `.scratch/local-ai/` until its branch is rebased"). The story edit landing in `docs/wiki/product/stories/04-dictation.md` matches the spec. On the handoff modify/delete conflict: no rebuttal, because the spec makes it a `drop` with `git rm` (Q12) and doesn't cover a branch that edits a handoff.
- C-compat-3: Partial rebuttal. `spec.md:122` scopes the repoint to "the local, gitignored `.impeccable/config.json` and `.impeccable/surfaces/*.md`". AC37 (`spec.md:187`) checks only the main checkout. So repointing other worktrees' copies is beyond the spec. On the self-test checking only `config.json` and not `surfaces/*.md`: no rebuttal.
- C-compat-4: Rebutted. `src-tauri/src/echo.rs:397-398` and `docs/wiki/product/stories/04-dictation.md:92` name `keep` rows (R034, R039, R184), as the charge itself says. `spec.md:131` lists "paths to `keep` files (the echo fixture commands in `echo.rs`)" as references that stay as they are, and AC27 (`spec.md:174`) allows them. `git diff origin/main -- src-tauri/src/echo.rs` shows only line 2 changed, not 397-398. The dashboard throwing with no `.scratch` at all happens before this change, as Evidence found.
- C-corr-1: no rebuttal
- C-corr-2: No rebuttal. Evidence's stub run shows the close and the deletion go through with no check.
- C-corr-3: No rebuttal. R139, R203, R208, R220 and R221 carry Hex's issue numbers as bare `#NNN`.
- C-corr-4: No rebuttal. `SELF="$0"` is relative, and `spawnSync` looks a bare name up on PATH.
- C-corr-5: Partial rebuttal on the staleness point only. `spec.md:120` defines the guard as existence ("only when its `docs/wiki/` target is in `origin/<branch>` or `origin/main`"), and `apply.sh` checks exactly that. On "left" not changing the exit code: no rebuttal.
- C-corr-6: no rebuttal

## 6. Ruling (judge agent, opus; verbatim)

| Charge | Ruling | Class | Blocking | Escalate |
|---|---|---|---|---|
| C-arch-1 | guilty | quality | no | owner |
| C-arch-2 | guilty (doubled rewrite); unlinked titles acquitted (Q16) | quality | no | no |
| C-arch-3 | guilty | quality | no | owner |
| C-arch-4 | guilty (gen/ outside spec, stays on main); non-reproducibility acquitted | architecture-debt | no | no |
| C-arch-5 | acquitted | quality | no | no |
| C-compat-1 | acquitted | compatibility | no | no |
| C-compat-2 | acquitted | compatibility | no | no |
| C-compat-3 | guilty | quality (reclassified from compatibility) | no | no |
| C-compat-4 | acquitted | quality | no | no |
| C-corr-1 | guilty | correctness | **yes** | no |
| C-corr-2 | guilty | correctness | **yes** | no |
| C-corr-3 | guilty | correctness | **yes** | no |
| C-corr-4 | guilty | quality | no | no |
| C-corr-5 | guilty (exit code); existence-only check acquitted | quality (reclassified from correctness) | no | no |
| C-corr-6 | guilty | quality | no | no |

**C-arch-1** reason: Evidence confirmed it. `docs/wiki/product/stories/README.md:3` says "All stories are **draft**", but the story pages say `done`, `ready` and "built". 35 files in `local-ai/issues/` say `resolved`, and `docs/wiki/product/spec.md` says "Status: draft". The rebuttal is right that `spec.md:198` puts content rewriting out of scope, and that `docs/wiki/README.md:5` carries the "GitHub wins" caveat. But Q10 says the wiki exists so that agents can read the product's status, and a spec rule that keeps known-false status lines in place is a spec defect, not an acquittal. The fix changes scope (`spec.md:198`), so it goes to the owner. Fix: strip the wiki's `Status:` lines (or replace each with its milestone or issue link) and drop the "All stories are draft" and frozen "Next up" lines. This needs an owner-approved scope change to spec.md:198.

**C-arch-2** reason: Evidence found exactly one doubled rewrite, in `docs/wiki/product/stories/README.md:8`, and the author concedes it is a gen.mjs bug. The other half of the charge, that the 39 title references don't link, is acquitted: Q16 (`questions.md:59`) requires forward references to be written as titles. Fix: make gen.mjs skip text it has already rewritten, and regenerate that line so it says "(the issue "Echo handling: …" (milestone Echo bleed), tickets 01 to 03)" once.

**C-arch-3** reason: The rebuttal is right that `spec.md:54` sends spec-plus-map folders to the owner, and `migration.md` lists them at R038, R084 and R129, along with R016, R078 and R122 for twins that can't join a milestone. Two points go unrebutted: `docs/agents/issue-tracker.md:10` ("Its spec or map is the milestone's parent issue") is contradicted by twin parents outside their milestone, and a `wayfinder:map` issue that is not the parent sits beside the real parent. Either fix (an issue-edit write that AC35 forbids, or an amended AC7 or conventions doc) is a spec change, so it goes to the owner. Fix: the owner picks one. Either accept a twin parent outside its milestone and write that down in `issue-tracker.md`, or allow apply one milestone-assign call per twin by amending AC35.

**C-arch-4** reason: The author concedes that `gen/` (gen.mjs, the TSVs, `merge/`) is not in the spec and stays on main with the pack. The non-reproducibility part is acquitted: `spec.md:26` and AC12 (`spec.md:153`) require the build timestamp and a live closes table. Architecture debt never blocks. Fix: file an issue to delete `gen/`, `apply.sh` and `leak-check.sh` from the tree once apply has run and been verified, leaving `migration.md` as the record.

**C-arch-5** reason: (a) `spec.md:129`, `:131` and `:195` keep `trackers/scratch.md` as a factory setting on purpose. (b) `04-dictation.md:92` names `.scratch/rules-cleanup/fixtures/`, which is a `keep` row (R184), and AC27 (`spec.md:174`) allows paths to `keep` files. Evidence confirmed the path exists. The `local-ai/issues/` folder-name collision is an opinion with no evidence of harm.

**C-compat-1** reason: Evidence did reproduce the copy-back. But apply already deletes untracked copies in every worktree (apply.sh:139-157, `spec.md:117`). That leaves two ways back: tracked files in an un-rebased worktree, and copies edited after the table was built. The spec covers the first: `spec.md:121` and Q17 say running apply again clears them, and Evidence's second dry run listed the file as deletable again, so that cleanup works. An edited copy that is left behind and reported with exit 1 is the sha256 guard doing what AC34 asks. The proposed `--exclude` would not help: Q17 notes that worktrunk reads the hook from the worktree being removed, so older worktrees never see a changed hook. No data is lost; the files only come back.

**C-compat-2** reason: The prosecutor's own read-only check found no uncommitted changes in `myna.trial-beta-26` and no commits of its own touching `.scratch`, so the real branch gets no conflict. Evidence's modify/delete conflict only appears after it added a handoff edit by hand, and that is ordinary git behaviour for a file the spec drops (Q12, `spec.md:56`). The story edit followed the rename into `docs/wiki/product/stories/04-dictation.md`, which matches `spec.md:121`.

**C-compat-3** reason: Evidence confirmed it. `apply.sh:159` repoints only `MAIN/.impeccable`, and the job worktree and `myna.trial-beta-26` each still hold 5 `scratch/myna` lines. I reclassified it because no stored user data, app build or lookup name is involved. It is a lint ignore-list in transient, gitignored dev worktrees, and the claimed detector false positive was never run because impeccable isn't installed. `spec.md:122` doesn't forbid repointing the other worktrees, so the fix needs no spec change. The self-test checking only `config.json` and not `surfaces/*.md` is unrebutted. Fix: run the `.impeccable` repoint over every `checkouts` entry (the loop apply already uses for deletions), and add a `surfaces/*.md` case to the self-test.

**C-compat-4** reason: Every named path is a `keep` row (R034, R039, R184), so apply doesn't delete it. `spec.md:131` and AC27 allow such references, and the rebuttal shows `git diff` leaves `echo.rs:397-398` unchanged. The dashboard's ENOENT on a fresh clone happened before this change, as Evidence found.

**C-corr-1** reason: Evidence ran two concurrent `--apply` runs against the stub and recorded 242 `issue create` calls, every one of the 121 titles twice. The only idempotency check is the marker scan, read once at preflight (apply.sh:64-76). Apply can never delete an issue (AC35), so on a public repo the duplicates would be permanent. A `mkdir` lock made the second run refuse, but Evidence notes its lock was never released. Fix: take a `mkdir "$STATE_DIR/lock"` lock before the first write, refuse with exit 2 if it is already held, and release it on every exit path (normal, failure and signal).

**C-corr-2** reason: Evidence confirmed both failures. With #189 retitled to something unrelated, apply still closed #189 (apply.sh:107-116 uses only `r.Issue`). With twin #172 gone, apply still deleted R001's never-committed scratch file and exited 0 (apply.sh:133-157). That is permanent loss of the owner's only copy. The preflight `issues` list (apply.sh:64) already holds what a check needs, so the guard adds no write and AC31 holds. Fix: before the first write, check that each close row's live title matches the table, and that each `merge` row's twin exists with the title and body it had when the table was built. On any mismatch, exit 2 before writing.

**C-corr-3** reason: Evidence confirmed six bare refs (#630, #632, #633, #678, #877, #1032) in R139, R203, R208, R220 and R221, each with "Hex" in the surrounding text. None resolve today, and once Myna's own issues reach those numbers they will link to unrelated Myna issues. Apply never edits an issue body (`spec.md:114`), so the mistake can't be fixed after publishing. Every other ref resolves correctly. Fix: in those five rows' text, write the refs as "Hex Labs issue 632" or as the full upstream URL.

**C-corr-4** reason: Evidence reproduced the crash from the pack folder, while `./apply.sh` and an absolute path both pass 25/25. `apply.sh:3` passes the relative `SELF="$0"` on. The real `--apply` path is unaffected because it uses `SELF_DIR`. Fix: set `SELF="$SELF_DIR/$(basename "$0")"` on apply.sh:3.

**C-corr-5** reason: When the target is absent from origin, Evidence saw "left (wiki target not on origin yet)" followed by "done" and exit 0, so the exit code tells the caller everything finished while files stay behind (apply.sh:151 never sets `failed`). Nothing is lost: the file is left in place, a re-run is idempotent, and AC37 would catch it after apply, hence quality. The existence-only check is what `spec.md:120` defines. The worse outcome, deleting a source when origin holds an older revision of the target, needs the branch abandoned after the push, and no harm was shown. Fix: set `failed = true` when a wiki source is left, and list those files in the summary.

**C-corr-6** reason: Evidence found 122 `apply258-*.md` files left in an empty `TMPDIR` after one `--apply`, plus about 6000 older ones from earlier self-test runs. apply.sh:58 writes them and nothing unlinks them. The text is meant to be public, so this is clutter, not a leak. Fix: unlink each body file after its `gh` call, in a try/finally.

Judge's remarks: (1) C-compat-1: the owner should run `apply.sh --apply` again after removing or pruning any worktree cut before the merge; only `spec.md:121` says so, not AGENTS.md or migration.md. (2) Q17's acceptance of this is marked "(enrich)", not the owner's own answer; the owner may want to confirm it. (3) About 6000 stale `apply258-*.md` files in the shared `$TMPDIR` can be deleted.

Proposed precedents (owner approves, precedents.md):

```
### P1: A one-shot script that writes to an external system acts on state captured earlier, with no lock and no re-check before it writes or deletes
- detect: a create, close or comment loop keyed on numbers from a table or from a preflight list, with no lock file and no check of live title or body; or a local delete justified by remote content that is never re-read
- paths: docs/factory/**/apply.sh, scripts/** | hits: 1 | last: 2026-12-02
```
```
### P2: Text published to GitHub carries a bare `#NNN` that means another repo's issue
- detect: `#[0-9]+` in an issue or comment body near an upstream project's name, instead of `owner/repo#N` or a URL
- paths: docs/factory/**/migration/**, **/*.md sent with gh | hits: 1 | last: 2026-12-02
```

Architecture debt C-arch-4: to be filed as a GitHub issue. Held until the migration is approved, since Q11 allows no GitHub issue writes before then.

## 7. Verdict

Tier high. **Blocking:** C-corr-1, C-corr-2, C-corr-3 (guilty correctness). **Escalated to the owner (spec-change):** C-arch-1, C-arch-3. **Cheap quality fixes for round 2:** C-arch-2, C-compat-3, C-corr-4, C-corr-5, C-corr-6. **Manual checks:** AC36, AC37 wait for apply. **Debt:** C-arch-4. **Precedents proposed:** P1, P2.
