---
id: 258
---

# Design: #258

How the builder carries out the spec. Read with spec.md.

## Words used below

- **Scratch file**: any file under the main checkout's `.scratch/`, except `.scratch/factory/`, `.scratch/trials/`, any `node_modules/` and any `.DS_Store`. Those are outside the job and are never listed, moved or deleted by `apply.sh` (the one tracked `.DS_Store` is removed by the PR).
- **Public text**: anything this job sends to GitHub or commits: issue titles, bodies and comments, milestone titles and descriptions, every file under `docs/wiki/`, and the pack itself (`migration.md`, `migration/`, `build.md`, `verify.md`, trial records).
- **Twin**: a GitHub issue that already tracks the same work as a scratch file.
- **Ticket**: a markdown file under a folder's `issues/`, or one named `issue.md` or `*-issue.md` (the shape `unslop-ui/settings-v2/` uses).
- **Row id**: `R001`, `R002`… one per row of the *Files* table. A *GitHub closes* row's id is `C<issue number>`.

## What the builder produces

1. **`migration.md`** in the pack, with five tables. Its first line records when it was built (date and time).
   - **Files**: one row per scratch file. Columns: row id, path (relative to `.scratch/`), action, target (issue number, milestone title or `docs/wiki/` path), labels, evidence (for closes), link to the public text, notes. A row may name a folder instead of a file only for the actions `wiki` and `keep`; it then covers every file below it that has no row of its own.
   - **GitHub closes**: one row per GitHub issue that is open when the table is built, except #258: `close` with its evidence, or `stays open` with what is left to do. The list is read with `gh issue list --state open --limit 500` (the default limit is 30, and 32 are open).
   - **Names**: every person or company name that appears in a public text, with where it is already public (an issue number or a tracked file on `main`), or `removed`.
   - **Calls for the owner**: every row where the builder made a judgment the answers in `questions.md` don't settle, in one line each, so the owner can flip it at approval.
   - **To create**: every label and milestone apply will create.
2. **`migration/<row id>.md`**: the exact public text of each row that sends text to GitHub (issue body, or comment). The row links it. Nothing is sent that isn't in one of these files or in the row itself (title, closing comment).
3. **`docs/wiki/`** and the repo docs changes, committed on this branch.
4. **`apply.sh`** and **`leak-check.sh`** in the pack (any scripting language already used in the repo; these names are the entry points).
5. **`migration/sources.sha256`**: the SHA-256 of every scratch file that has a deleting action, taken when the builder read it (`shasum -a 256` format, paths relative to `.scratch/`). Apply uses it to leave alone a file edited since.

## Actions

| Action | Used for | What apply does |
|---|---|---|
| `create-open` | a scratch ticket, spec, map or idea with no twin, whose work is not done | creates the issue |
| `create-closed` | the same, when the work is done | creates the issue, then closes it as completed with the evidence as the closing comment |
| `merge` | a scratch file with a twin | leaves the twin's title and body as they are; posts one comment holding only what is newer in the scratch file (status, comments, decisions). When nothing is newer the row says `nothing newer` and apply makes no call |
| `close` | *GitHub closes* table only: an open GitHub issue whose work is done | closes it as completed with the evidence as the closing comment |
| `wiki` | product docs, decisions and research notes | nothing on GitHub: the PR commits the file under `docs/wiki/` (`git mv` when tracked, a copy when not); apply deletes the untracked source |
| `drop` | finished working notes: walks, outlines, handoffs | deletes the file (a tracked one is removed by the PR with `git rm`, not by apply) |
| `keep` | scratch files that are not tracker text: prototypes, screenshots, fixtures, probes, scripts, data files | nothing; the file stays where it is |

A *Files* row has one of six actions: every action above except `close`. A scratch file with a twin is always `merge`, also when its work is done; the close is then the twin's row in *GitHub closes*.

## Rules for the mapping

- **Milestones (Q5).** A folder with tickets gets its own milestone, or joins its twin's milestone when its tickets have twins. A folder whose only tracker text is a single `map.md` or `spec.md` becomes one issue in the story milestone it belongs to (the milestones titled `NN · Name`), or in a new milestone `Ideas` when none fits. Existing milestones keep their titles.
- **Parent issue (Q6).** A folder's `spec.md` or `map.md` becomes the body of the milestone's parent issue. Each ticket issue's body starts `Part of #<parent>`. When a folder has both a spec and a map, the builder proposes which is the parent and what happens to the other, and lists the row under *Calls for the owner*. A folder with tickets but no spec and no map (today: `architecture`, `meeting-playback`, `qol`, `speaker-editing`) gets its milestone with no parent issue, and its tickets carry no `Part of` line; the builder invents no parent text.
- **Labels.** A ticket's `Status:` line gives its triage label when it is one of the five roles in `docs/agents/triage-labels.md`; any other value (`open`, `claimed`, `draft`, `resolved`) gives none, as on the existing wayfinder issues, and the notes column records it; a `Type:` line gives `wayfinder:<type>`; a map gives `wayfinder:map`. A closed issue carries no triage label. Labels missing on GitHub (`needs-triage`, `needs-info`) are created by apply.
- **Committed folders (Q8).** `.scratch/myna/` and `.scratch/local-ai/` move to `docs/wiki/` with `git mv`, tickets and prototype included: they become wiki pages, not GitHub issues. The four files in `.scratch/myna/handoffs/` are `drop` (Q6 names handoffs, and these are the only handoff notes there are; Q12); they stay in git history, and the rows are listed under *Calls for the owner*.
- **Research notes (Q9).** Every research note (`research/` folders, `research.md` files, `.scratch/research/`, `.scratch/hex-ideas.md`) is `wiki`.
- **Wiki layout.** `docs/wiki/product/` holds what was `.scratch/myna/`, `docs/wiki/local-ai/` what was `.scratch/local-ai/` (its local `research/` included), `docs/wiki/research/<folder>/` the other research notes. `docs/wiki/README.md` is the index: one line per page or folder, and a line saying that status lives in GitHub milestones and issues.
- **Walks, outlines, handoffs (Q6).** These are: `walk*.md` and `outline*.md` files, and the files in `.scratch/myna/handoffs/`. A ticket or research note whose subject is a handoff (`local-ai/…/34-t3-chat-compaction-handoff.md`) is not one.
- **Other markdown.** A markdown file that is none of ticket, spec, map, research note, walk, outline or handoff (today: `inventory.md`, `judge-brief.md` and `retrial-brief.md` in `meeting-settings-ux`) gets the builder's proposal of `wiki`, `drop` or `keep`, listed under *Calls for the owner*.
- **Default for everything else.** A scratch file that is not markdown is `keep`. Deleting a never-committed file can't be undone, so the table proposes nothing stronger; the owner can change any row at approval.

## Done-ness (Q3)

A file's `Status:` line is a hint, never the proof. For each ticket, and for each open GitHub issue, the builder checks the code on `main`, merged PRs and git history, and records one of:

- a merged PR (`#N`),
- a commit on `main` (short hash),
- a code location on `main` (`path` plus the function, type or test name).

For a ticket whose deliverable is an answer rather than code (`Type:` research, grilling or prototype), the proof is its `## Answer` section, which is part of the issue body; the evidence column says `answer in body`. (Listed under *Calls for the owner*.)

Where the verdict differs from the `Status:` line, the notes column says so. A `create-open` row and a `stays open` row each state what is left to do.

## Public text and the leak check (Q2)

An issue body is the scratch file's full text with these changes only:

- leaks removed (classes below), each removal recorded in the row's notes by class and count, never by quoting it;
- references to other scratch files rewritten: to `{{R012}}` when that file becomes an issue (apply replaces it with `#<number>`) and that row is created earlier in apply's order; to the target's title in plain words when it is created later (apply never edits an issue, so it can't fill a forward or circular reference); to a `docs/wiki/` path when it moved there; or reworded when the target is dropped or kept;
- references to local images removed, with a note;
- a marker on the last line, `<!-- scratch-migration: <row id> -->`, which is how apply finds what it already created. A `merge` comment carries its row's marker; a closing comment carries `<!-- scratch-migration: <row id> close -->`.

`leak-check.sh` scans every public text and exits non-zero on any hit:

1. local absolute paths (anything under a home directory, including the home folder's name on its own, which the script takes from `$HOME` at run time and never contains);
2. email addresses;
3. keys and tokens (common provider prefixes, private-key blocks, long high-entropy strings);
4. every value in `.env.local` and every file under `.secrets/`, read from the main checkout at run time and never written to output;
5. any name in the *Names* table marked `removed`.

It scans the whole pack folder (its own two scripts and `migration/sources.sha256` aside) and `docs/wiki/`. A pattern it is told to let through (for example `git@github.com`) is written in the script and listed under *Calls for the owner*.

Two classes need a reader, not a pattern, and the builder handles them by hand: names of people and companies (every one found goes in the *Names* table; vendor and product names that Myna's public docs or issues already use are public), and text copied verbatim from the owner's real meetings or dictations (kept, but each such row is listed under *Calls for the owner*).

## What waits for approval (Q11)

No GitHub write (creating, closing, commenting on or editing an issue; creating a label or milestone) happens before the owner approves the migration table, and no PR is opened before then. The job branch is committed and pushed after every step like any factory job, with the pack, `migration.md`, `migration/` and `docs/wiki/`. The repo is public, so a push can be read by anyone: the builder runs `leak-check.sh` before each commit that adds public text and commits only when it exits 0 (Q2). The leak check also gates apply and the merge. Trial records, `verify.md` and `build.md` name a leak by row id and class, never by quoting it.

## Order of events

1. Build: the tables, the public texts, `docs/wiki/`, the docs changes, the two scripts. Gate skipped; `build.md` records the leak check's output and the script's self-test.
2. Trial: mapping mistakes and leaks.
3. `waiting: apply`, before any PR or GitHub write, whatever the tier: the owner reads `migration.md` and approves, with or without changes. Changes go back to the builder; the leak check and the trial run again on the changed rows, and the job returns to `waiting: apply`. The approval is one `user:` line in `events.md`.
4. After approval: `leak-check.sh` runs once more and must exit 0. `apply.sh --apply` runs from the job's worktree, acts on the main checkout's `.scratch/` (found with `git rev-parse --git-common-dir`) and writes the issue numbers into the worktree's `migration.md`; that is committed and pushed. Only then does the PR open; it merges by its tier.
5. `apply.sh` deletes the migrated scratch files as its last step, only when every GitHub call before it succeeded and the write-back is on disk. Files git tracks leave the main checkout when it pulls the merged PR.

## `apply.sh`

- With no flag it is a dry run: it prints each call it would make and each file it would delete, and changes nothing. `--apply` does the work.
- Order: labels, milestones, parent issues, ticket issues, comments, closes, write-back, local deletions.
- Before writing anything it checks that `gh` is logged in and that the repo is the one in this spec's `issue:` link, and saves every existing issue's number, title, body and state to `.scratch/factory/258/before.json` (local; an existing file is kept, so a re-run doesn't overwrite it).
- Before every create or comment it lists existing issues and comments and looks for the row's marker; a row already applied is skipped. It finds markers by listing in full (`gh issue list --state all --limit` above the issue count, `gh api --paginate` for comments), not by search, because the search index lags. Labels and milestones are looked up by name first. A close checks first: an issue already closed is skipped, and a closing comment already posted is not posted again.
- It only ever creates labels, milestones, issues and comments, and closes issues. It never edits or deletes an existing issue's title or body.
- It pauses between creates to stay under GitHub's content-creation limits. On any failed call it stops with a non-zero exit, deletes nothing, and a re-run continues from where it stopped.
- Write-back: each row's target gets its issue number and every `{{R…}}` placeholder in `migration.md` is replaced.
- Deletions: every file whose row is `create-open`, `create-closed`, `merge`, `wiki` or `drop`, in the main checkout and in every worktree `git worktree list` shows, then the folders left empty. Worktrees matter because removing one copies its `.scratch/` back to the main checkout (`.config/wt.toml`).
  - Only files git doesn't track in that checkout are deleted; tracked ones are left to git (the PR moves or removes them).
  - A file whose SHA-256 differs from `migration/sources.sha256` was edited after the table was built: it is left, reported, and the run ends non-zero after the other deletions. A file already gone is not an error.
  - A `wiki` source is deleted only when its `docs/wiki/` target is in `origin/<branch>` or `origin/main`.
  - A worktree cut before the merge keeps its tracked `.scratch/myna/` and `.scratch/local-ai/` until its branch is rebased; removing it un-rebased copies them back. Running `apply.sh --apply` again removes them and makes no GitHub write.
- It rewrites `.scratch/myna/prototype/` to its `docs/wiki/` path in the local, gitignored `.impeccable/config.json` and `.impeccable/surfaces/*.md` (not `hook.cache.json`).
- It carries a self-test that runs it against a stub `gh` and a temporary copy of a few scratch files.

## Repo docs after the change

- `docs/agents/issue-tracker.md` describes GitHub Issues: a feature is a milestone, its spec or map is the parent issue, a ticket is an issue, status is a label, comments are comments, and each wayfinding operation (map, child ticket, blocking, frontier, claim, resolve) has its `gh` form.
- `AGENTS.md` (*Issue tracker*, *Worktrees*, *Domain docs* gains one line pointing at `docs/wiki/`), `README.md`, `docs/adr/0002`, `.claude/skills/trial/SKILL.md`, `.config/wt.toml` and the comments in `src-tauri/src/echo.rs` and `src-tauri/src/title.rs` stop naming `.scratch/` as the tracker or as the home of a moved file. A repointed reference names a `docs/wiki/` path, an existing issue number, or a milestone by title: things that exist when the PR merges.
- `.claude/skills/factory/trackers/scratch.md` stays (the scratch tracker remains a factory setting, ADR 0004) and no longer depends on `docs/agents/issue-tracker.md` for its conventions.
- `.gitignore` ignores all of `.scratch/`, with no exceptions.
- References that stay as they are: `.scratch/factory/`, `.scratch/trials/`, the scratch tracker setting, the dashboard code, and paths to `keep` files (the echo fixture commands in `echo.rs`).

