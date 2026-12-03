---
id: 424
title: Make .scratch a per-worktree tmp folder and give factory state its own home
issue: https://github.com/dhruvsaxena1998/myna/issues/424
created: 2026-12-03
---
# Make .scratch a per-worktree tmp folder and give factory state its own home

## Problem

`.scratch/` was meant to be the repo's tmp folder, but it holds state that must last: the factory's job state, handoffs, `main.md` and usage records, plus research notes and the tracker folders from before #258. Because of that, worktree setup copies `.scratch/` into every worktree and `wt remove` copies it back, with excludes added by hand in two scripts, and stale copies of job state sit in every worktree. The factory skill also documents a usage setup (`env` in `.claude/settings.local.json`) that doesn't turn telemetry on, and a session started inside a worktree exports nothing.

## Behaviour

Words used here:

- **Main checkout**: the first worktree `git worktree list` prints; where the user's local files live.
- **Factory state folder**: `<main checkout>/factory/state/`. Gitignored, never committed, never copied into a worktree (Q1).
- **tmp**: content nobody relies on. It belongs to the checkout it is in, is never copied to another checkout, and is lost when its worktree is removed.

### The factory state folder

1. The factory's local state lives in the factory state folder, laid out as it was under `.scratch/factory/` (Q1):

   | File | Was |
   |---|---|
   | `factory/state/<id>/state.md` | `.scratch/factory/<id>/state.md` |
   | `factory/state/<id>/handoff.md` | `.scratch/factory/<id>/handoff.md` |
   | `factory/state/main.md` | `.scratch/factory/main.md` |
   | `factory/state/otel/<session>.jsonl` | `.scratch/factory/otel/<session>.jsonl` |

   No file's contents or fields change. `.gitignore` gains `factory/state/`.
2. Every reader and writer uses the new path and only the new path. There is no fallback to `.scratch/factory/` (Q7). They are: the dashboard server (`readStates`, the `main.md` read, the watcher, the OTLP receiver, analytics), `.claude/hooks/factory-resume.sh`, and the foreman and router through `SKILL.md`, `format.md` and `factory-router.md` (Q9).
3. A done or abandoned job keeps its `state.md`, and the usage records stay. Nothing in the folder is pruned automatically. A handoff is deleted at `done` or `abandoned`, as today (Q8).

### `.scratch/` and `.impeccable/` are tmp

4. `scripts/worktree-setup.sh` copies neither `.scratch/` nor `.impeccable/` into a new worktree (Q5). Each checkout starts without them and makes its own when something writes there.
5. `.config/wt.toml` has no `pre-remove` hook: removing a worktree copies nothing back (Q9).
6. `/trial` run by hand keeps writing its record to `.scratch/trials/` in the checkout that runs it. That record is tmp; the PR body's tier and verdict are the lasting record. A factory job's trials stay committed in its pack (Q3).
7. GitHub is the only tracker (Q2). `.claude/skills/factory/trackers/scratch.md` is deleted, and so is the dashboard's scratch backlog branch (`backlog` in `server.mjs` always reads GitHub). `config.md` keeps `tracker: github`; `/api/backlog` keeps its response shape.

### Worktree setup

8. `scripts/worktree-setup.sh` still copies `.env.local`, trusts `mise.toml`, pins cmake from the installed version and runs `pnpm install`.
9. New (Q6): after the cmake pin, it copies the `[env]` section of the main checkout's `mise.local.toml` (the `[env]` line and every line up to the next line that starts with `[`, or the end of the file) to the end of the worktree's `mise.local.toml`, then trusts that file. A `claude` started in the worktree then exports usage like one started in the main checkout.
   - The main checkout has no `mise.local.toml`, or it has no `[env]` section: nothing is copied and the script carries on.
   - The worktree's `mise.local.toml` already has an `[env]` section: it is left as it is. Re-running the script never adds a second one.
   - A worktree made before this change, whose `mise.local.toml` holds only the cmake pin, gains the section when the script is run again there.
   - cmake isn't installed in mise, so the script wrote no pin (as today): the `[env]` section is still copied, which creates the file. Because the file can now exist without a pin, the script pins cmake whenever the file has no `cmake` line, not only when the file is missing; a run after `mise install cmake` adds the pin and keeps the `[env]` section (Q14).
10. The copy rules are written once, in `AGENTS.md` *Worktrees* (Q9): `.env.local` is copied; the `mise.local.toml` `[env]` section is copied; the cmake pin and `node_modules` are made fresh; `.scratch/`, `.impeccable/`, `factory/state/` and `.secrets/` are not copied; `.scratch/` and `.impeccable/` are tmp. Comments in `worktree-setup.sh` and `wt.toml`, and every skill file, say only what that file does or point to *Worktrees*.

### Usage setup

11. `SKILL.md` *Usage* documents this block for the main checkout's `mise.local.toml`, once per machine, in place of the `settings.local.json` block:

    ```toml
    [env]
    CLAUDE_CODE_ENABLE_TELEMETRY = "1"
    OTEL_LOGS_EXPORTER = "otlp"
    OTEL_EXPORTER_OTLP_PROTOCOL = "http/json"
    OTEL_EXPORTER_OTLP_ENDPOINT = "http://127.0.0.1:4318"
    OTEL_LOG_TOOL_DETAILS = "1"
    ```

    It says why: Claude Code reads these from its environment when it starts, and an `env` block in `.claude/settings.local.json` doesn't put them there (tested, `questions.md` context). It says that worktree setup copies the section, and that `mise.local.toml` is gitignored. The section's other points (the `127.0.0.1` endpoint, records are private and local, received only while the dashboard runs, the Claude Code version) stay, with the new path.

### Main's existing `.scratch/` content (Q4)

12. The builder writes `migration.md` in the pack: a table of everything under the main checkout's `.scratch/` except the factory state that step 16 moves, any `node_modules/` and any `.DS_Store`. It reads the main checkout in place and changes nothing there. Each row has a path relative to `.scratch/`, an action, and a note:

    | Action | Used for | Row | Note holds |
    |---|---|---|---|
    | `wiki` | content that is not already in GitHub, `docs/wiki/` or ADR 0004 | one per file | the destination under `docs/wiki/` (research goes to `docs/wiki/factory/`) |
    | `delete` | content that already lives in one of those | one per file | where it lives: the tracked file, the ADR, or the issue |
    | `keep` | experiments (`echo-bleed/`, `unslop-ui/`, `rules-cleanup/`, `meeting-settings-ux/`) and `trials/` | one per top-level folder | `tmp` |

    The folders to judge file by file are `local-ai/`, `myna/`, `research/` and the file `factory/design.md`, plus anything else in `.scratch/factory/` that step 16 doesn't move.
13. `migration.md` names files by path. It never quotes a handoff, a usage record or any other local file.
14. For each `wiki` row the builder commits the file at its destination and adds it to the index in `docs/wiki/README.md`. Text that would leak (the classes of `docs/factory/258-move-scratch-tracker-to-github/leak-check.sh`: local absolute paths, email addresses, keys and tokens, values from `.env.local` and `.secrets/`) is removed first, and the row's note records each removal by class and count, never by quoting it. `leak-check.sh <the new wiki files> <this pack>` must exit 0; its output goes in `build.md`.
15. The builder also records, in the pack, the SHA-256 of every file with a `wiki` or `delete` row, taken when it read the file (`migration.sha256`, `shasum -a 256` format, paths relative to `.scratch/`).

### The one-time move: `apply.sh` (Q7)

16. The builder writes `apply.sh` in the pack. It acts on the main checkout (found with `git rev-parse --git-common-dir`) wherever it is run from.
    - No flag: a dry run. It prints every move and every deletion it would make and changes nothing.
    - `--apply` moves, in this order: each folder `.scratch/factory/<id>/` that holds a `state.md`, whole (job 258's folder also holds `apply.log`, `before.json` and `report.md`), to `factory/state/<id>/`; `.scratch/factory/main.md` to `factory/state/main.md`; each file in `.scratch/factory/otel/` to `factory/state/otel/`. Then it deletes each file with a `wiki` or `delete` row in `migration.md`, removes folders left empty, and removes `.scratch/factory/` when it is empty.
    - It never overwrites. When a destination already exists, the source stays where it is, the script names it and exits non-zero after finishing the rest. One exception: a `.jsonl` usage file present on both sides ends up as one file in `factory/state/otel/`, the old file's lines first.
    - It deletes a file only when it has a row and its SHA-256 still equals the one in `migration.sha256`. A file under `local-ai/`, `myna/` or `research/` with no row, or one changed since, is left, named, and makes the exit non-zero. `keep` folders are never touched.
    - The two things step 12 leaves out of the table are not "files with no row" (Q15): a `.DS_Store` is removed together with a folder that holds nothing else; a `node_modules/` folder is never touched. Neither is named as left, and neither changes the exit code.
    - A row whose file is already gone is skipped without an error.
    - `--apply` refuses to start, changing nothing, while the dashboard answers on `localhost:<port>/api/health` (`port` from `config.md`): a dashboard still running the old code would write under `.scratch/factory/` again.
    - One `--apply` at a time: it takes a lock and releases it on every exit (precedent P1). A lock left by a killed run is never taken over: `--apply` changes nothing, exits non-zero and tells the user to delete the lock and run again (job #258's Q24; Q16).
    - A second `--apply` after a complete one finds nothing to do and exits 0. So does `--apply` on a checkout with no `.scratch/`.
    - An `--apply` that was killed partway is finished by running it again (once the lock is deleted): every file ends up either at its destination or deleted by its row, and none is lost. A merged `.jsonl` is written to a temporary file and renamed into place before the old file is removed; when the destination already starts with the old file's lines, the old file is only removed, so no line is stored twice (Q16).
    - `--self-test` runs the cases above against temporary folders and touches nothing real.
17. Nothing in the main checkout is moved or deleted before the user approves, as `waiting: apply`, whatever the tier (`SKILL.md`, *Jobs that change no code*). The job stops twice, and each approval is a `user:` line in `events.md` (Q11):
    - **Before the PR opens**, after the trial: the user approves the `migration.md` table (as job #258 did). No PR is opened before that line, at any tier. If `migration.md` or `migration.sha256` changes after it, the approval is asked again.
    - **After the PR merges:** the user confirms that no other job is mid-write (Q7). Only then does `apply.sh --apply` run.
18. After the merge, `SKILL.md` steps 7.1 to 7.4 run as written (the check of `main`, then removing this job's worktree), with this session still writing state under `.scratch/factory/`. The worktree goes before the move so that a copy-back by an old `pre-remove` hook (step 20) lands before `apply.sh` runs, not after. Then the job stops for the second approval, and after it, in this order: the main checkout pulls `main` (if the pull fails, the foreman stops and tells the user; nothing is moved); the foreman stops the dashboard; `apply.sh --apply` runs from the main checkout; the foreman starts the dashboard (`pnpm factory:dash`), which now reads `factory/state/`; the foreman writes this job's `done` state to `factory/state/424/state.md` and deletes `factory/state/424/handoff.md`. If `apply.sh` exits non-zero, the foreman shows the user what it named and the job stays at `waiting: apply`.
19. A job that was in flight in another session during the move carries on with `/factory <id>` in a new session, which reads the merged `SKILL.md` and the moved `state.md` and handoff. The old session still has the old paths loaded, so the foreman's report after the move tells the user to end it.
20. A worktree cut before the merge still has the old `wt.toml` and a `.scratch/` copy until its branch is rebased. Removing it un-rebased may copy that `.scratch/` back to the main checkout. That content is tmp: nothing reads it, and it can be deleted.

### Docs after the change

21. These change to match the steps above, and nothing else in them changes:
    - `AGENTS.md`: *Worktrees* (step 10; the `pre-remove` sentence and the note about re-running #258's `apply.sh` go), *Review* (step 6).
    - `docs/adr/0004-software-factory.md`: GitHub Issues is the tracker; runtime state and usage records are in `factory/state/` in the main checkout.
    - `.claude/skills/factory/SKILL.md`: every `.scratch/factory` path; *Handoff* "Local only" (it lives in the factory state folder); *Usage* (step 11); step 7.5 loses "Tracker *Close* for the scratch tracker".
    - `.claude/skills/factory/format.md`: the *Ids* table and sentence (no scratch tracker id), the `issue:` comment, and the four headings and paths of step 1.
    - `.claude/skills/factory/trackers/github.md`: the public-text rule names local files (`.scratch/` and `factory/state/`).
    - `.claude/factory/config.md`: the `tracker` comment names `github` only.
    - `.claude/agents/factory-router.md`: the `state.md` path.
    - `.claude/skills/release/SKILL.md`: the prune comment loses "`.scratch` edits are copied back first".
    - `.claude/skills/trial/SKILL.md`: the record is tmp (step 6).
    - `.claude/skills/trial/precedents.md`, *Archive*: trials are counted from the records committed in packs (`docs/factory/*/trial-*.md`), not from `.scratch/trials/`, which no longer lasts. Hand-run trials are not counted (Q10).
22. `factory/dashboard/server.test.mjs` and `tests/factory-resume.node-test.mjs` move their fixtures to `factory/state/` and keep every check they make today, including that stored usage records are served by no route.

## Acceptance criteria

Rows marked *(after apply)* are `waiting` in `verify.md` until `apply.sh --apply` has run on the main checkout.

**Factory state folder**

- **AC1** Given a temporary root with a job's pack and `factory/state/7/state.md`, `GET /api/jobs` lists job 7. Given the same `state.md` only at `.scratch/factory/7/state.md`, it lists no job.
- **AC2** Given `factory/state/main.md` with `broken: true`, `GET /api/jobs` returns `main.broken` true. Given that file only at `.scratch/factory/main.md`, `main` has no `broken`.
- **AC3** Given a running server on a temporary root, `POST /v1/logs` with a record of session `s1` creates `factory/state/otel/s1.jsonl`; a record whose session id is missing or `../x` goes to `factory/state/otel/_unknown.jsonl`; no `.scratch/` folder exists in the root afterwards and nothing is written in `factory/state/` outside `otel/`.
- **AC4** Given the recorded fixture stored under `factory/state/otel/`, `GET /api/jobs/7/analytics` returns the tokens, cost and subagent count the test asserts today.
- **AC5** Given a stored usage file holding a marker string, no reply contains the marker for: `/api/jobs`, `/api/jobs/7/view`, `/api/jobs/7/analytics`, `/factory/state/otel/<session>.jsonl`, `/../../state/otel/<session>.jsonl` (the path from the served `dist/` folder to the state folder), and `/api/jobs/7/file?name=<a path that climbs from the pack to that file>`.
- **AC6** Starting the server on a temporary root that has neither folder creates `factory/state/` and creates no `.scratch/`.
- **AC7** `server.mjs` has no branch on a `scratch` tracker: with `tracker: scratch` in a temporary `config.md`, `backlog` calls `gh` exactly as with `tracker: github`. `GET /api/backlog` still returns `tracker` and `issues`.
- **AC8** `factory-resume.sh`, given an active job at `factory/state/<id>/state.md` in the main checkout, prints its line with that `state.md` path and, when `factory/state/<id>/handoff.md` exists, that path. Given the same files only under `.scratch/factory/`, or no `factory/state/` folder, it prints nothing. It exits 0 in all three cases, and `factory/state/main.md` is never listed as a job.
- **AC9** `git check-ignore -q factory/state/1/state.md` and `git check-ignore -q .scratch/x` both exit 0.
- **AC10** `pnpm test:unit` and `pnpm --dir factory/dashboard test` pass, and the number of tests in each is not lower than on `main`.

**Worktrees**

- **AC11** Given a main checkout that has `.env.local`, `.scratch/`, `.impeccable/` and `factory/state/`, a worktree made with `wt switch --create <branch> -y` has `.env.local` with the same content, and has none of `.scratch/`, `.impeccable/`, `factory/state/`.
- **AC12** In that worktree, `mise.local.toml` has a `[tools]` cmake pin and one `[env]` section whose keys and values equal those of the main checkout's `[env]` section, and `mise env` run there lists `CLAUDE_CODE_ENABLE_TELEMETRY`.
- **AC13** Given a main checkout with no `mise.local.toml`, or one with no `[env]` section, the script exits 0 and the worktree's `mise.local.toml` holds only the cmake pin.
- **AC14** Running `scripts/worktree-setup.sh` a second time in a worktree leaves `mise.local.toml` byte-identical. Run in a worktree whose `mise.local.toml` holds only the cmake pin, it adds the `[env]` section once and keeps the pin.
- **AC15** `.config/wt.toml` has no `pre-remove` key. Given a worktree made from this branch with a file `.scratch/x`, after `wt remove <branch> -y --reap --foreground` the main checkout has no `.scratch/x`.

**Docs**

- **AC16** `git grep -n '\.scratch/factory' -- ':!docs/factory' ':!docs/wiki'` returns only lines in the two test files that assert the old path is not read or written.
- **AC17** `git grep -n '\.scratch' -- ':!docs/factory' ':!docs/wiki'` returns, besides AC16's lines, only: `.gitignore`; `AGENTS.md` *Worktrees* and *Review*; `.claude/skills/trial/SKILL.md`; `.claude/skills/factory/trackers/github.md`; `.claude/skills/to-tickets/SKILL.md` (vendored, unchanged); `src-tauri/src/echo.rs` (unchanged). None of the changed lines says `.scratch/` is copied or holds anything that lasts.
- **AC18** `AGENTS.md` *Worktrees* names each item of step 10 with what happens to it, has no sentence about a `pre-remove` copy-back and none about re-running #258's `apply.sh`. No other tracked file outside `docs/factory/` and `docs/wiki/` lists what worktree setup copies.
- **AC19** `.claude/skills/factory/trackers/scratch.md` doesn't exist, and `git grep -n -i 'scratch tracker\|github | scratch' -- .claude docs/adr AGENTS.md` returns nothing.
- **AC20** `SKILL.md` *Usage* holds step 11's `[env]` block for the main checkout's `mise.local.toml` and the reason. `git grep -n 'settings.local' -- .claude/skills/factory` returns no line telling the reader to put the variables there.
- **AC21** `format.md` names `factory/state/<id>/state.md`, `factory/state/<id>/handoff.md`, `factory/state/otel/<session>.jsonl` and `factory/state/main.md` in its table and headings, and its `state.md` block has the same fields as on `main`.
- **AC22** ADR 0004 names `factory/state/` in the main checkout for runtime state and for usage records, and GitHub Issues as the tracker with no `.scratch/` setting.
- **AC23** `AGENTS.md` *Review* and `.claude/skills/trial/SKILL.md` both say a hand-run trial's record is in `.scratch/trials/` of the checkout that ran it and is tmp, and that the PR body is the lasting record.

**Migration table**

- **AC24** Every file under the main checkout's `.scratch/`, outside the paths step 16 moves, `node_modules/` and `.DS_Store`, is covered by exactly one row of `migration.md`: its own `wiki` or `delete` row, or its top-level folder's `keep` row. The `keep` rows are exactly `echo-bleed/`, `unslop-ui/`, `rules-cleanup/`, `meeting-settings-ux/` and `trials/`.
- **AC25** Every `delete` row names a tracked file, an ADR or an issue, and the content is there. Checked for every row outside `local-ai/` and `myna/`, and for at least 10 rows inside them across at least 4 subfolders.
- **AC26** Every `wiki` row's destination exists on the branch under `docs/wiki/` (a research note under `docs/wiki/factory/`), is linked from `docs/wiki/README.md`, and equals its source apart from the removals its note records.
- **AC27** `docs/factory/258-move-scratch-tracker-to-github/leak-check.sh` run over the new `docs/wiki/` files and this pack exits 0, and its output is in `build.md`.
- **AC28** `migration.md` and `migration.sha256` hold paths, actions, notes and hashes only: no line quoted from a handoff, a usage record or any other file under `.scratch/`.

**`apply.sh`** (AC29 to AC35 and AC41 to AC43 are proved by `--self-test` on temporary folders; its output is in `build.md`)

- **AC29** With no flag, it prints one line per move and per deletion, and every file under the old and new folders is unchanged afterwards (same paths, same hashes).
- **AC30** After `--apply`: every file that was under `.scratch/factory/<id>/` (for each folder holding a `state.md`), `.scratch/factory/main.md` and every file under `.scratch/factory/otel/` is at the matching path under `factory/state/` with the same hash, and `.scratch/factory/` is gone when nothing unlisted was in it.
- **AC31** After `--apply`: every file with a `wiki` or `delete` row and an unchanged hash is gone; every `keep` folder has the same files and hashes as before.
- **AC32** Given a file with no row under a folder being deleted, and a listed file edited since `migration.sha256` was written, `--apply` leaves both, names both, completes the other moves and deletions, and exits non-zero.
- **AC33** Given `factory/state/9/state.md` already existing and `.scratch/factory/9/state.md` too, `--apply` leaves both as they were, names the path and exits non-zero. Given `s1.jsonl` on both sides, afterwards `factory/state/otel/s1.jsonl` holds the old file's lines followed by the lines it held before, and the old file is gone.
- **AC34** Given something answering `200` on `localhost:<port>/api/health`, `--apply` changes nothing and exits non-zero with a message telling the user to stop the dashboard. Given a second `--apply` started while one runs, the second changes nothing and exits non-zero.
- **AC35** A second `--apply` after a complete one prints that there is nothing to do and exits 0. `--self-test` exits 0 and leaves the main checkout's `.scratch/` and `factory/state/` untouched.
- **AC36** `events.md` has, in this order: a `user:` line approving `migration.md`; the line recording that the PR opened; the PR's merge line; a second `user:` line confirming no other job is mid-write; the line recording that `apply.sh --apply` ran.
- **AC37** *(after apply)* `GET /api/jobs` on the restarted dashboard returns the same job ids as the dry run's list of `state.md` files taken just before, each with the `stage` its `state.md` held then (read before step 18 writes this job's `done`); the main checkout has no `.scratch/factory/`, and `.scratch/local-ai/`, `.scratch/myna/` and `.scratch/research/` hold only what `apply.sh` named as left, plus any `node_modules/`.
- **AC38** *(after apply)* `factory/state/424/state.md` in the main checkout says `stage: done`.

**Added by enrich**

- **AC39** Given a `mise` that lists no installed cmake and a main checkout whose `mise.local.toml` has an `[env]` section, `scripts/worktree-setup.sh` exits 0 and the worktree's `mise.local.toml` holds that `[env]` section and no cmake pin. Run again once cmake is listed, the file holds the same `[env]` section and one cmake pin.
- **AC40** `.claude/skills/trial/precedents.md` *Archive* says trials are counted from `docs/factory/*/trial-*.md`, and the file has no `.scratch`.
- **AC41** Given an `--apply` killed after the state moves and before the deletions, a second `--apply` (after the lock is deleted) exits 0, and afterwards every source file is at its destination with the same hash or was deleted by its row. Given `factory/state/otel/s1.jsonl` that already starts with the lines of `.scratch/factory/otel/s1.jsonl`, `--apply` leaves the destination byte-identical and removes the old file.
- **AC42** Given a lock left by a run that is no longer running, `--apply` changes nothing, exits non-zero and prints the lock's path with the instruction to delete it and run again.
- **AC43** Given a folder whose files all have rows plus a `.DS_Store`, `--apply` removes the folder. Given a folder that also holds `node_modules/`, `--apply` leaves `node_modules/` with the same files, and in both cases the exit code is the one it would be without them.

## Out of scope

- A fallback that reads `.scratch/factory/` when `factory/state/` is missing (Q7). A dashboard or hook from before this change, run after the move, shows no jobs.
- Pruning or archiving anything in the factory state folder (Q8).
- Committing hand-run trial records, or moving the ones in the main checkout's `.scratch/trials/` (Q3). They stay where they are, as tmp.
- Moving or deleting the experiments (`echo-bleed/`, `unslop-ui/`, `rules-cleanup/`, `meeting-settings-ux/`) (Q4). `src-tauri/src/echo.rs`'s comment still names `.scratch/echo-bleed/`; that ignored test takes its fixture path from `MYNA_ECHO_FIXTURE`, and the fixture now exists only where the user keeps it.
- Keeping `.impeccable/config.json`'s ignore rules across checkouts (Q5).
- The vendored `to-tickets` skill's mention of a local `.scratch/` tracker (Q9; `AGENTS.md`, vendored skills).
- Editing committed packs of earlier jobs or `docs/wiki/` pages that mention `.scratch/`: they record what was true then.
- The dashboard's start-job id pattern (`ISSUE_ID`), the `tracker` key in `config.md` and the `trackers/` folder layout: they stay.
- Cleaning `.scratch/` or `.impeccable/` copies out of worktrees that already exist.
- Any change to the Myna app, its data or its settings.

## Expected risk

**Low** by the rows of `.claude/skills/trial/risk.md`: the diff is docs, skill files, `.gitignore`, a worktree hook config, `scripts/worktree-setup.sh`, the dashboard server and its tests, a `SessionStart` hook and its test, and two files plus a script in the pack. No *High* or *Medium* row matches. *User data loss* covers Myna's stored meetings, transcripts and recordings, which this diff doesn't touch; the moves and deletions are done by `apply.sh` on the user's machine, to never-committed factory files. *Permissions & signing* names `scripts/release.sh`, not `worktree-setup.sh`. *Names a build looks up* is about the app; the factory's own path contract (`format.md`: "change a field's meaning only by adding a new one") is broken on purpose for the folder path, with no fallback, by the user's answer to Q7, and no `state.md` field changes.

The tier doesn't govern the irreversible steps. Moving the factory's state and deleting never-committed files wait for the user as `waiting: apply`, whatever the tier (steps 17 and 18), and a low tier must not let the PR open before the `migration.md` approval or let `apply.sh` run on its own (AC36). Roster at low: architecture, security, evidence. No `.svelte` file, `src/routes/` or `extension/` is touched, so no ui or ux prosecutor. The trial's work here is a reader still on the old path, a worktree rule stated in two places, `apply.sh` losing or overwriting a file (precedent P1), and leaks in the files moved to `docs/wiki/`.
