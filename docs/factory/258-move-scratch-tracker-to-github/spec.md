---
id: 258
title: Move the .scratch/ issue tracker into GitHub Issues
issue: https://github.com/dhruvsaxena1998/myna/issues/258
created: 2026-12-02
---

## Problem

Myna's work is tracked in two places: about 280 markdown files under `.scratch/` on one machine (most never pushed) and 145 GitHub issues in 16 milestones. Around a dozen feature folders exist in both, with texts that have drifted apart, and many items in both are finished but still look open. Agents and the factory dashboard read GitHub, so the local half is invisible to them, and the product docs and research notes that live beside the tickets are lost to anyone without this machine.

## Behaviour

This job changes no app code (`.claude/skills/factory/SKILL.md`, *Jobs that change no code*). Its build produces artefacts for the owner to approve. Publishing and deleting happen only after that approval.

Words used below:

- **Scratch file**: any file under the main checkout's `.scratch/`, except `.scratch/factory/`, `.scratch/trials/`, any `node_modules/` and any `.DS_Store`. Those are outside the job and are never listed, moved or deleted by `apply.sh` (the one tracked `.DS_Store` is removed by the PR).
- **Public text**: anything this job sends to GitHub or commits: issue titles, bodies and comments, milestone titles and descriptions, every file under `docs/wiki/`, and the pack itself (`migration.md`, `migration/`, `build.md`, `verify.md`, trial records).
- **Twin**: a GitHub issue that already tracks the same work as a scratch file.
- **Ticket**: a markdown file under a folder's `issues/`, or one named `issue.md` or `*-issue.md` (the shape `unslop-ui/settings-v2/` uses).
- **Row id**: `R001`, `R002`… one per row of the *Files* table. A *GitHub closes* row's id is `C<issue number>`.

### What the builder produces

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

### Actions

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

### Rules for the mapping

- **Milestones (Q5).** A folder with tickets gets its own milestone, or joins its twin's milestone when its tickets have twins. A folder whose only tracker text is a single `map.md` or `spec.md` becomes one issue in the story milestone it belongs to (the milestones titled `NN · Name`), or in a new milestone `Ideas` when none fits. Existing milestones keep their titles.
- **Parent issue (Q6).** A folder's `spec.md` or `map.md` becomes the body of the milestone's parent issue. Each ticket issue's body starts `Part of #<parent>`. When a folder has both a spec and a map, the builder proposes which is the parent and what happens to the other, and lists the row under *Calls for the owner*. A folder with tickets but no spec and no map (today: `architecture`, `meeting-playback`, `qol`, `speaker-editing`) gets its milestone with no parent issue, and its tickets carry no `Part of` line; the builder invents no parent text.
- **Labels.** A ticket's `Status:` line gives its triage label when it is one of the five roles in `docs/agents/triage-labels.md`; any other value (`open`, `claimed`, `draft`, `resolved`) gives none, as on the existing wayfinder issues, and the notes column records it; a `Type:` line gives `wayfinder:<type>`; a map gives `wayfinder:map`. A closed issue carries no triage label. Labels missing on GitHub (`needs-triage`, `needs-info`) are created by apply.
- **Committed folders (Q8).** `.scratch/myna/` and `.scratch/local-ai/` move to `docs/wiki/` with `git mv`, tickets and prototype included: they become wiki pages, not GitHub issues. The four files in `.scratch/myna/handoffs/` are `drop` (Q6 names handoffs, and these are the only handoff notes there are; Q12); they stay in git history, and the rows are listed under *Calls for the owner*.
- **Research notes (Q9).** Every research note (`research/` folders, `research.md` files, `.scratch/research/`, `.scratch/hex-ideas.md`) is `wiki`.
- **Wiki layout.** `docs/wiki/product/` holds what was `.scratch/myna/`, `docs/wiki/local-ai/` what was `.scratch/local-ai/` (its local `research/` included), `docs/wiki/research/<folder>/` the other research notes. `docs/wiki/README.md` is the index: one line per page or folder, and a line saying that status lives in GitHub milestones and issues.
- **Walks, outlines, handoffs (Q6).** These are: `walk*.md` and `outline*.md` files, and the files in `.scratch/myna/handoffs/`. A ticket or research note whose subject is a handoff (`local-ai/…/34-t3-chat-compaction-handoff.md`) is not one.
- **Other markdown.** A markdown file that is none of ticket, spec, map, research note, walk, outline or handoff (today: `inventory.md`, `judge-brief.md` and `retrial-brief.md` in `meeting-settings-ux`) gets the builder's proposal of `wiki`, `drop` or `keep`, listed under *Calls for the owner*.
- **Default for everything else.** A scratch file that is not markdown is `keep`. Deleting a never-committed file can't be undone, so the table proposes nothing stronger; the owner can change any row at approval.

### Done-ness (Q3)

A file's `Status:` line is a hint, never the proof. For each ticket, and for each open GitHub issue, the builder checks the code on `main`, merged PRs and git history, and records one of:

- a merged PR (`#N`),
- a commit on `main` (short hash),
- a code location on `main` (`path` plus the function, type or test name).

For a ticket whose deliverable is an answer rather than code (`Type:` research, grilling or prototype), the proof is its `## Answer` section, which is part of the issue body; the evidence column says `answer in body`. (Listed under *Calls for the owner*.)

Where the verdict differs from the `Status:` line, the notes column says so. A `create-open` row and a `stays open` row each state what is left to do.

### Public text and the leak check (Q2)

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

### What waits for approval (Q11)

No GitHub write (creating, closing, commenting on or editing an issue; creating a label or milestone) happens before the owner approves the migration table, and no PR is opened before then. The job branch is committed and pushed after every step like any factory job, with the pack, `migration.md`, `migration/` and `docs/wiki/`. The repo is public, so a push can be read by anyone: the builder runs `leak-check.sh` before each commit that adds public text and commits only when it exits 0 (Q2). The leak check also gates apply and the merge. Trial records, `verify.md` and `build.md` name a leak by row id and class, never by quoting it.

### Order of events

1. Build: the tables, the public texts, `docs/wiki/`, the docs changes, the two scripts. Gate skipped; `build.md` records the leak check's output and the script's self-test.
2. Trial: mapping mistakes and leaks.
3. `waiting: apply`, before any PR or GitHub write, whatever the tier: the owner reads `migration.md` and approves, with or without changes. Changes go back to the builder; the leak check and the trial run again on the changed rows, and the job returns to `waiting: apply`. The approval is one `user:` line in `events.md`.
4. After approval: `leak-check.sh` runs once more and must exit 0. `apply.sh --apply` runs from the job's worktree, acts on the main checkout's `.scratch/` (found with `git rev-parse --git-common-dir`) and writes the issue numbers into the worktree's `migration.md`; that is committed and pushed. Only then does the PR open; it merges by its tier.
5. `apply.sh` deletes the migrated scratch files as its last step, only when every GitHub call before it succeeded and the write-back is on disk. Files git tracks leave the main checkout when it pulls the merged PR.

### `apply.sh`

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

### Repo docs after the change

- `docs/agents/issue-tracker.md` describes GitHub Issues: a feature is a milestone, its spec or map is the parent issue, a ticket is an issue, status is a label, comments are comments, and each wayfinding operation (map, child ticket, blocking, frontier, claim, resolve) has its `gh` form.
- `AGENTS.md` (*Issue tracker*, *Worktrees*, *Domain docs* gains one line pointing at `docs/wiki/`), `README.md`, `docs/adr/0002`, `.claude/skills/trial/SKILL.md`, `.config/wt.toml` and the comments in `src-tauri/src/echo.rs` and `src-tauri/src/title.rs` stop naming `.scratch/` as the tracker or as the home of a moved file. A repointed reference names a `docs/wiki/` path, an existing issue number, or a milestone by title: things that exist when the PR merges.
- `.claude/skills/factory/trackers/scratch.md` stays (the scratch tracker remains a factory setting, ADR 0004) and no longer depends on `docs/agents/issue-tracker.md` for its conventions.
- `.gitignore` ignores all of `.scratch/`, with no exceptions.
- References that stay as they are: `.scratch/factory/`, `.scratch/trials/`, the scratch tracker setting, the dashboard code, and paths to `keep` files (the echo fixture commands in `echo.rs`).

## Acceptance criteria

Checked against the artefacts before apply, unless marked *(after apply)*; those rows are `waiting` in `verify.md` until apply has run.

**Migration table**

- **AC1** Given the main checkout's scratch files, when their paths are compared with the *Files* table, then every file is covered by exactly one row (its own, or the nearest folder row above it), and no row names a path that doesn't exist.
- **AC2** Every *Files* row has one of the six actions, and the columns that action needs: `create-*` a title, milestone, labels and text link; `merge` an issue number and a text link or `nothing newer`; `wiki` a `docs/wiki/` path; `drop` a reason; `keep` a reason.
- **AC3** Folder rows exist only with action `wiki` or `keep`. Every markdown file with any other action has its own row.
- **AC4** No `create-*` row has a twin: for each one, no GitHub issue (open or closed) has the same title ignoring case, and the folders known to have twins (addon-protocol, dictation-session, meeting-session, setting-reader, shortcuts, sarvam-stt, stats-dashboard, unslop-ui, meetings-mcp, markdown-to-folder, ask-meeting, deepgram-stt, stop-when-call-ends, auto-update) map their twinned files to `merge` rows naming the twin.
- **AC5** Every `merge` text holds only content absent from the twin's current body and comments, or the row says `nothing newer`. No row and no call changes an existing issue's title or body.
- **AC6** Every `create-*` row's milestone follows Q5: a folder with tickets has one milestone for all its rows (its own, or its twins'); a single-`map.md` folder is one issue in a story milestone or in `Ideas`. Every milestone named either exists on GitHub or is in the *To create* table.
- **AC7** Every milestone the job creates for a folder that has a `spec.md` or `map.md` has exactly one parent issue row whose text is that file, and every ticket row in that milestone has a text starting `Part of {{<parent row id>}}`. A milestone for a folder with neither has no parent row and no `Part of` line.
- **AC8** Every label a row names exists on GitHub or is in the *To create* table. No `create-closed` row carries a triage label.
- **AC9** Every `walk*.md` and `outline*.md` file and every file in `.scratch/myna/handoffs/` is a `drop` row. Every research note is a `wiki` row. Every other markdown file that is not a ticket, spec or map is in *Calls for the owner*.
- **AC10** `.scratch/factory/`, `.scratch/trials/`, `node_modules/` and `.DS_Store` paths appear in no row.

**Done-ness**

- **AC11** Every `create-closed` row and every `close` row has evidence of one of the allowed kinds, and it resolves: the PR shows `MERGED` in `gh pr view`, the commit is an ancestor of `origin/main`, the path and name exist on `origin/main`, or the text has an `## Answer` section for `answer in body`.
- **AC12** `migration.md` records when it was built, and the *GitHub closes* table has exactly one row for every issue that is open now and was created before that time (`gh issue list --state open --limit 500`), except #258. Each is `close` with evidence, or `stays open` with what is left.
- **AC13** Every `create-open` row states what is left to do. Every row whose verdict differs from the file's `Status:` line says so in its notes.
- **AC14** No evidence cell consists of a `Status:` line or the word "resolved" alone.

**Public text and leaks**

- **AC15** For every row with a text file, the text equals the scratch file's content apart from the changes the row's notes record (leak removals by class and count, rewritten references, removed images) and the marker line. Checked by diffing a sample of at least 20 rows across at least 8 folders, plus every row that records a removal.
- **AC16** `leak-check.sh` exits 0 over every public text, and its output is in `build.md`.
- **AC17** `leak-check.sh` bites: given a text seeded with one example of each of classes 1 to 5, it exits non-zero and reports each class. Its output never prints a matched secret value.
- **AC18** Every person or company name found in a public text has a *Names* row saying where it is already public, or `removed`; no name marked `removed` appears in any public text.
- **AC19** No file under `migration/` or `docs/wiki/` contains the string `.scratch/` pointing at a file whose action is not `keep`, and none contains an unresolved reference other than `{{R…}}` placeholders, each naming a `create-*` row that apply creates before the row holding it.
- **AC20** Every text is at most 65,536 characters and ends with its `<!-- scratch-migration: <row id> -->` marker; no two texts share a marker. No scratch markdown file exceeds the limit today, so no text is cut.
- **AC21** Until `events.md` holds the owner's approval line, the job has made no GitHub write and opened no PR, whatever the tier: `gh pr list --head <branch> --state all` is empty, and no issue or comment on GitHub carries a `scratch-migration` marker.
- **AC22** `build.md`, `verify.md` and the trial records contain no quoted leak: `leak-check.sh` passes over the whole pack folder, run again after the last trial record is written, before apply and before the merge.

**Wiki and docs**

- **AC23** `git ls-files .scratch` prints nothing, and `.gitignore` ignores `.scratch/` with no exception lines.
- **AC24** Every file that was tracked under `.scratch/myna/` or `.scratch/local-ai/` is under `docs/wiki/` (`git log --follow` on the new path lists a commit older than this branch) or is a `drop` row, except the tracked `.DS_Store`, which is removed. Every `wiki` row's target path exists.
- **AC25** `docs/wiki/README.md` links every top-level page and folder of `docs/wiki/`, and says where status lives. Every relative markdown link in `docs/wiki/` and in the changed docs resolves to a file in the tree.
- **AC26** `docs/agents/issue-tracker.md` names GitHub Issues as the tracker and gives a `gh` form for: publish, fetch, and each of the six wayfinding operations. It contains no `.scratch/` path.
- **AC27** `grep -rn '\.scratch'` over tracked files outside `docs/factory/` returns only: `.scratch/factory`, `.scratch/trials`, the scratch tracker setting (`trackers/scratch.md`, `format.md`, `config.md`, ADR 0004, `factory/dashboard/`), the privacy rule in `trackers/github.md`, the worktree copy lines (`scripts/worktree-setup.sh`, `.config/wt.toml`, `AGENTS.md` *Worktrees*, the release skill), `.gitignore`, and paths to `keep` files.
- **AC28** Every changed line under `src-tauri/` is a comment line (`//`, `//!` or `///`), shown by `git diff`.
- **AC29** `README.md` no longer links `.scratch/`; its *Planned* line and its folder list point at `docs/wiki/`.

**Apply script**

- **AC30** Run with no flag against a stub `gh` that records calls, `apply.sh` makes no writing call and deletes no file, and prints one line per planned call and deletion.
- **AC31** Run with `--apply` against the stub on a temporary copy, it makes exactly one create per `create-*` row, one comment per `merge` row with text, one close per *GitHub closes* `close` row and per `create-closed` row; a second run makes zero creates, comments and closes.
- **AC32** Given a stub that fails on the nth call (tried at least on a create, on a comment and between a closing comment and its close), the run exits non-zero and every scratch file still exists; a following run with a working stub completes with no duplicate create or comment.
- **AC33** After a successful stub run, `migration.md` has an issue number in every `create-*` row and no `{{R…}}` placeholder is left in it; every text sent had its placeholders replaced by `#<number>`.
- **AC34** After a successful stub run, every untracked file with a deleting action is gone from the temporary main checkout and from a second temporary worktree copy; a file git tracks there is still present; a file whose content was changed after `migration/sources.sha256` was written is still present, is named in the output, and the exit code is non-zero; every `keep` file, `factory/` and `trials/` are byte-for-byte unchanged; no empty folder is left.
- **AC35** The calls the stub recorded use only: label create, milestone create, issue create, issue comment, issue close, and read-only calls. None deletes an issue, and none edits one except `issue edit --milestone` on #250, #251 and #252, once each (Q21), and the first writing call comes after the repo check and the `before.json` snapshot.
- **AC36** *(after apply)* For every row, the GitHub issue exists with the row's state, milestone, labels and marker; the count of issues created equals the count of `create-*` rows; every `merge` twin's title and body equal those in `.scratch/factory/258/before.json`.
- **AC37** *(after apply)* The main checkout's `.scratch/` holds only `factory/`, `trials/`, `keep` rows and files git still tracks on its branch; a dry run of the hook's copy from the job's worktree (`rsync -a --update --dry-run --itemize-changes --exclude node_modules <worktree>/.scratch/ <main>/.scratch/`) lists no path with a deleting action; `.impeccable/config.json` and `.impeccable/surfaces/*.md` no longer name `.scratch/myna/`.

- **AC38** (Q20) `grep -rn '^\**Status' docs/wiki` returns nothing; each page that had a `Status:` line links its GitHub milestone or issue in its place, and the stories index has no "All stories are draft" or "Next up" lines.
- **AC39** (Q21) R038, R084 and R129 are `create-closed` child rows starting `Part of` their parent, and the dry run lists exactly three `issue edit --milestone` calls (#250, #251, #252), each after `before.json`.
- **AC40** (trial 1) apply takes a lock before its first write and releases it on every exit; re-checks each close row's live title and each merge twin's title and body against the table before the first write, exiting 2 on any mismatch; and no migration text carries a bare `#NNN` that names another repo's issue.

## Out of scope

- The GitHub wiki feature. The wiki is the `docs/wiki/` directory (Q10).
- "Moved to" pointers in scratch files (Q4).
- Editing the title or body of any existing GitHub issue, reopening closed issues, or changing existing milestone titles (Q7).
- Closing or deleting milestones, and GitHub Projects.
- Removing the scratch tracker option from the factory (`trackers/scratch.md`, the dashboard's scratch backlog). ADR 0004 keeps it as a setting.
- Moving `.scratch/factory/` or `.scratch/trials/`.
- Deleting or moving prototype, screenshot, fixture, probe and script files; they are `keep` unless the owner changes a row at approval.
- Rewriting or tidying the content of files moved to `docs/wiki/` beyond leak removal and fixing links the move breaks, and replacing `Status:` lines with milestone or issue links (Q20).
- Any change to app behaviour. The only edits under `src-tauri/` are comments.

## Expected risk

**Low** by the rows of `.claude/skills/trial/risk.md`: the diff is docs, comments, `.gitignore`, a worktree hook and two scripts in the pack. No *High* or *Medium* row matches. *User data loss* covers Myna's stored meetings and recordings, which this diff doesn't touch; the scratch deletion is done by `apply.sh` on the owner's machine, not by the app. *Agent sandbox* names the app's Seatbelt profile; `.scratch/local-ai/live/27/profile.sb` is a research harness's, and it is renamed with no changed line.

The tier doesn't govern the irreversible steps. Creating about 150 public issues, posting comments, closing issues and deleting never-committed files all wait for the owner as `waiting: apply`, whatever the tier (`SKILL.md`, *Jobs that change no code*), and a low tier must not let the PR open or merge itself before that approval (AC21). Roster at low: architecture, security, evidence. The trial's work here is mapping correctness (wrong twin, wrong milestone, a close without proof, an open item that is done) and leaks in the public texts.
