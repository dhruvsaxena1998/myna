---
id: 258
title: Move the .scratch/ issue tracker into GitHub Issues
issue: https://github.com/dhruvsaxena1998/myna/issues/258
created: 2026-12-02
---

## Summary

- Every tracker file under `.scratch/` becomes a GitHub issue, a comment on the issue that already tracks it, or a closed issue with proof. Product docs, decisions and research notes move to `docs/wiki/`.
- No GitHub write, no PR and no deletion happens before the owner approves the migration table.
- No app code changes. Tier low; the irreversible steps wait for approval anyway.
- 40 acceptance criteria: 34 checked by test, 4 by reading, 2 after apply.

## Problem

Myna's work is tracked in two places: about 280 markdown files under `.scratch/` on one machine (most never pushed) and 145 GitHub issues in 16 milestones. Around a dozen feature folders exist in both, with texts that have drifted apart, and many items in both are finished but still look open. Agents and the factory dashboard read GitHub, so the local half is invisible to them, and the product docs and research notes that live beside the tickets are lost to anyone without this machine.

## What changes

This job changes no app code (`.claude/skills/factory/SKILL.md`, *Jobs that change no code*). Its build produces artefacts for the owner to approve. Publishing and deleting happen only after that approval.

- Each scratch ticket, spec, map or idea becomes a new issue (open, or closed with proof), or one comment on its existing twin with only what is newer.
- Open GitHub issues whose work is done are closed with evidence.
- Product docs, decisions and research notes move to `docs/wiki/`, with an index.
- Repo docs point at GitHub Issues and `docs/wiki/`.
- The migrated local files are deleted, as the last step.

How the builder does this is in [design.md](design.md).

## Must never happen

- A GitHub write or a PR before the owner's approval line, whatever the tier (AC21, [Q11](questions.md)).
- An edit to an existing issue's title or body. The only edits allowed are three milestone moves (AC35, [Q7](questions.md), [Q21](questions.md)).
- A leak in any public text (AC16 to AC22, [Q2](questions.md)).
- A deletion before every GitHub call succeeded, of a file edited since it was read, or of a file git tracks (AC32, AC34).
- A duplicate issue or comment on a re-run (AC31, AC32).
- A change to app behaviour (AC28).

## Acceptance criteria

Checked against the artefacts before apply, unless marked *(after apply)*; those rows are `waiting` in `verify.md` until apply has run. The *Check* column says how each is checked: `[test]` by a script or command, `[reading]` by a person or agent reading, `[after apply]` once apply has run.

### Migration table

| AC | Check | Criterion |
|---|---|---|
| AC1 | `[test]` | Given the main checkout's scratch files, when their paths are compared with the *Files* table, then every file is covered by exactly one row (its own, or the nearest folder row above it), and no row names a path that doesn't exist. |
| AC2 | `[test]` | Every *Files* row has one of the six actions, and the columns that action needs: `create-*` a title, milestone, labels and text link; `merge` an issue number and a text link or `nothing newer`; `wiki` a `docs/wiki/` path; `drop` a reason; `keep` a reason. |
| AC3 | `[test]` | Folder rows exist only with action `wiki` or `keep`. Every markdown file with any other action has its own row. |
| AC4 | `[test]` | No `create-*` row has a twin: for each one, no GitHub issue (open or closed) has the same title ignoring case, and the folders known to have twins (addon-protocol, dictation-session, meeting-session, setting-reader, shortcuts, sarvam-stt, stats-dashboard, unslop-ui, meetings-mcp, markdown-to-folder, ask-meeting, deepgram-stt, stop-when-call-ends, auto-update) map their twinned files to `merge` rows naming the twin. |
| AC5 | `[reading]` | Every `merge` text holds only content absent from the twin's current body and comments, or the row says `nothing newer`. No row and no call changes an existing issue's title or body. |
| AC6 | `[test]` | Every `create-*` row's milestone follows Q5: a folder with tickets has one milestone for all its rows (its own, or its twins'); a single-`map.md` folder is one issue in a story milestone or in `Ideas`. Every milestone named either exists on GitHub or is in the *To create* table. |
| AC7 | `[test]` | Every milestone the job creates for a folder that has a `spec.md` or `map.md` has exactly one parent issue row whose text is that file, and every ticket row in that milestone has a text starting `Part of {{<parent row id>}}`. A milestone for a folder with neither has no parent row and no `Part of` line. |
| AC8 | `[test]` | Every label a row names exists on GitHub or is in the *To create* table. No `create-closed` row carries a triage label. |
| AC9 | `[test]` | Every `walk*.md` and `outline*.md` file and every file in `.scratch/myna/handoffs/` is a `drop` row. Every research note is a `wiki` row. Every other markdown file that is not a ticket, spec or map is in *Calls for the owner*. |
| AC10 | `[test]` | `.scratch/factory/`, `.scratch/trials/`, `node_modules/` and `.DS_Store` paths appear in no row. |

### Done-ness

| AC | Check | Criterion |
|---|---|---|
| AC11 | `[test]` | Every `create-closed` row and every `close` row has evidence of one of the allowed kinds, and it resolves: the PR shows `MERGED` in `gh pr view`, the commit is an ancestor of `origin/main`, the path and name exist on `origin/main`, or the text has an `## Answer` section for `answer in body`. |
| AC12 | `[test]` | `migration.md` records when it was built, and the *GitHub closes* table has exactly one row for every issue that is open now and was created before that time (`gh issue list --state open --limit 500`), except #258. Each is `close` with evidence, or `stays open` with what is left. |
| AC13 | `[reading]` | Every `create-open` row states what is left to do. Every row whose verdict differs from the file's `Status:` line says so in its notes. |
| AC14 | `[test]` | No evidence cell consists of a `Status:` line or the word "resolved" alone. |

### Public text and leaks

| AC | Check | Criterion |
|---|---|---|
| AC15 | `[reading]` | For every row with a text file, the text equals the scratch file's content apart from the changes the row's notes record (leak removals by class and count, rewritten references, removed images) and the marker line. Checked by diffing a sample of at least 20 rows across at least 8 folders, plus every row that records a removal. |
| AC16 | `[test]` | `leak-check.sh` exits 0 over every public text, and its output is in `build.md`. |
| AC17 | `[test]` | `leak-check.sh` bites: given a text seeded with one example of each of classes 1 to 5, it exits non-zero and reports each class. Its output never prints a matched secret value. |
| AC18 | `[reading]` | Every person or company name found in a public text has a *Names* row saying where it is already public, or `removed`; no name marked `removed` appears in any public text. |
| AC19 | `[test]` | No file under `migration/` or `docs/wiki/` contains the string `.scratch/` pointing at a file whose action is not `keep`, and none contains an unresolved reference other than `{{R…}}` placeholders, each naming a `create-*` row that apply creates before the row holding it. |
| AC20 | `[test]` | Every text is at most 65,536 characters and ends with its `<!-- scratch-migration: <row id> -->` marker; no two texts share a marker. No scratch markdown file exceeds the limit today, so no text is cut. |
| AC21 | `[test]` | Until `events.md` holds the owner's approval line, the job has made no GitHub write and opened no PR, whatever the tier: `gh pr list --head <branch> --state all` is empty, and no issue or comment on GitHub carries a `scratch-migration` marker. |
| AC22 | `[test]` | `build.md`, `verify.md` and the trial records contain no quoted leak: `leak-check.sh` passes over the whole pack folder, run again after the last trial record is written, before apply and before the merge. |

### Wiki and docs

| AC | Check | Criterion |
|---|---|---|
| AC23 | `[test]` | `git ls-files .scratch` prints nothing, and `.gitignore` ignores `.scratch/` with no exception lines. |
| AC24 | `[test]` | Every file that was tracked under `.scratch/myna/` or `.scratch/local-ai/` is under `docs/wiki/` (`git log --follow` on the new path lists a commit older than this branch) or is a `drop` row, except the tracked `.DS_Store`, which is removed. Every `wiki` row's target path exists. |
| AC25 | `[test]` | `docs/wiki/README.md` links every top-level page and folder of `docs/wiki/`, and says where status lives. Every relative markdown link in `docs/wiki/` and in the changed docs resolves to a file in the tree. |
| AC26 | `[test]` | `docs/agents/issue-tracker.md` names GitHub Issues as the tracker and gives a `gh` form for: publish, fetch, and each of the six wayfinding operations. It contains no `.scratch/` path. |
| AC27 | `[test]` | `grep -rn '\.scratch'` over tracked files outside `docs/factory/` returns only: `.scratch/factory`, `.scratch/trials`, the scratch tracker setting (`trackers/scratch.md`, `format.md`, `config.md`, ADR 0004, `factory/dashboard/`), the privacy rule in `trackers/github.md`, the worktree copy lines (`scripts/worktree-setup.sh`, `.config/wt.toml`, `AGENTS.md` *Worktrees*, the release skill), `.gitignore`, and paths to `keep` files. |
| AC28 | `[test]` | Every changed line under `src-tauri/` is a comment line (`//`, `//!` or `///`), shown by `git diff`. |
| AC29 | `[test]` | `README.md` no longer links `.scratch/`; its *Planned* line and its folder list point at `docs/wiki/`. |
| AC38 | `[test]` | (Q20) `grep -rn '^\**Status' docs/wiki` returns nothing; each page that had a `Status:` line links its GitHub milestone or issue in its place, and the stories index has no "All stories are draft" or "Next up" lines. |

### Apply script

| AC | Check | Criterion |
|---|---|---|
| AC30 | `[test]` | Run with no flag against a stub `gh` that records calls, `apply.sh` makes no writing call and deletes no file, and prints one line per planned call and deletion. |
| AC31 | `[test]` | Run with `--apply` against the stub on a temporary copy, it makes exactly one create per `create-*` row, one comment per `merge` row with text, one close per *GitHub closes* `close` row and per `create-closed` row; a second run makes zero creates, comments and closes. |
| AC32 | `[test]` | Given a stub that fails on the nth call (tried at least on a create, on a comment and between a closing comment and its close), the run exits non-zero and every scratch file still exists; a following run with a working stub completes with no duplicate create or comment. |
| AC33 | `[test]` | After a successful stub run, `migration.md` has an issue number in every `create-*` row and no `{{R…}}` placeholder is left in it; every text sent had its placeholders replaced by `#<number>`. |
| AC34 | `[test]` | After a successful stub run, every untracked file with a deleting action is gone from the temporary main checkout and from a second temporary worktree copy; a file git tracks there is still present; a file whose content was changed after `migration/sources.sha256` was written is still present, is named in the output, and the exit code is non-zero; every `keep` file, `factory/` and `trials/` are byte-for-byte unchanged; no empty folder is left. |
| AC35 | `[test]` | The calls the stub recorded use only: label create, milestone create, issue create, issue comment, issue close, and read-only calls. None deletes an issue, and none edits one except `issue edit --milestone` on #250, #251 and #252, once each (Q21), and the first writing call comes after the repo check and the `before.json` snapshot. |
| AC39 | `[test]` | (Q21) R038, R084 and R129 are `create-closed` child rows starting `Part of` their parent, and the dry run lists exactly three `issue edit --milestone` calls (#250, #251, #252), each after `before.json`. |
| AC40 | `[test]` | (trial 1) apply takes a lock before its first write and releases it on every exit; re-checks each close row's live title and each merge twin's title and body against the table before the first write, exiting 2 on any mismatch; and no migration text carries a bare `#NNN` that names another repo's issue. |

### After apply

| AC | Check | Criterion |
|---|---|---|
| AC36 | `[after apply]` | For every row, the GitHub issue exists with the row's state, milestone, labels and marker; the count of issues created equals the count of `create-*` rows; every `merge` twin's title and body equal those in `.scratch/factory/258/before.json`. |
| AC37 | `[after apply]` | The main checkout's `.scratch/` holds only `factory/`, `trials/`, `keep` rows and files git still tracks on its branch; a dry run of the hook's copy from the job's worktree (`rsync -a --update --dry-run --itemize-changes --exclude node_modules <worktree>/.scratch/ <main>/.scratch/`) lists no path with a deleting action; `.impeccable/config.json` and `.impeccable/surfaces/*.md` no longer name `.scratch/myna/`. |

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

## Risk

**Low** by the rows of `.claude/skills/trial/risk.md`: the diff is docs, comments, `.gitignore`, a worktree hook and two scripts in the pack. No *High* or *Medium* row matches. *User data loss* covers Myna's stored meetings and recordings, which this diff doesn't touch; the scratch deletion is done by `apply.sh` on the owner's machine, not by the app. *Agent sandbox* names the app's Seatbelt profile; `.scratch/local-ai/live/27/profile.sb` is a research harness's, and it is renamed with no changed line.

The tier doesn't govern the irreversible steps. Creating about 150 public issues, posting comments, closing issues and deleting never-committed files all wait for the owner as `waiting: apply`, whatever the tier (`SKILL.md`, *Jobs that change no code*), and a low tier must not let the PR open or merge itself before that approval (AC21). Roster at low: architecture, security, evidence. The trial's work here is mapping correctness (wrong twin, wrong milestone, a close without proof, an open item that is done) and leaks in the public texts.
