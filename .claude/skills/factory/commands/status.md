# Status of one job

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

Read the job's `state.md`, pack and handoff. Then reconcile, so the files say what is true now:

1. **`verify.md` rows marked `waiting`:** when the event a row waits for has happened (the merge, `apply.sh`, the `done` write), run that row's check now and set it to `pass` or `fail`, with how you checked it. A row whose event has not happened stays `waiting`. Recount `state.md` `verify`, and update the file as *Changing a `verify.md` row* says.
2. **`state.md` against the world:** compare `stage`, `waiting`, `pr` and `worktree` with the PR (`gh pr view`), the worktree (`wt list`) and `events.md`. Correct a field that is only a record, such as `verify`. A field that would move the job forward, such as `stage`, stays as it is: report the mismatch and the command that resumes the job (`/factory <id>`).
3. **Wiki pages against the pack:** only for a job at stage `done` or `pr`. At any other stage, and for an `abandoned` job, skip this item and report `wiki: not checked (stage <stage>)`: before `pr`, the builder and the trial own the pages.
   - The job's pages are the entries of `context.md`'s `## Wiki pages`. For a pack without that section, they are the wiki pages that link the pack folder (`grep -rl "<id>-<slug>" docs/wiki`), and when none does, the page that `factory-spec` would pick (`.claude/agents/factory-spec.md`, the `context.md` bullet).
   - On each page, check against the pack (`spec.md` *What changes*, the answered entries of `questions.md`, the newest rounds of `build.md` and `verify.md`): the page says what its `## Wiki pages` entry says the job changes on it; it states each thing the job shipped and each decision of the job that belongs to the page's subject; and each of those statements links the pack. Fix a page that lacks one of these or says something different, in the format of `docs/wiki/README.md`, *Page format*.
   - Add no statement, decision or pack link to an index (a `README.md`), or to a page whose entry says the job changed only its structure.
   - Leave a statement alone when it links the pack of a job that merged after this one: the later job changed it.
4. **Record:** append one `events.md` line naming each change (`2026-12-04 10:42 [pr] foreman: status: AC37 waiting to pass`), and one line for each wiki page changed (`2026-12-04 10:42 [pr] foreman: status: wiki docs/wiki/factory/trial.md fixed`). Commit and push the pack, and the wiki fixes in the same commit: on the job branch while the job is active, or straight to `main` once the job is `done` or `abandoned`, because the pack is already on `main` then.

Done when: every `waiting` row whose event has happened holds `pass` or `fail`, each of the job's wiki pages agrees with the pack or the report says why the wiki was not checked and the job's line and a list of the changes (or "no changes") are shown.

# Changing a `verify.md` row

Whenever you change a row's result (here, and for the manual rows of step 5), rewrite the newest round's `proved` and `failing` frontmatter and the lead above the first `##` to match (`format.md`, *`verify.md`*). A `verify.md` written before #423 has no `proved` frontmatter: there, change only the row, and add no frontmatter and no lead.
