# Design

The job writes markdown only: wiki pages, skill and agent text, `AGENTS.md`, one ADR bullet and one `README.md` line. It writes no script, calls no network, and creates no issue. The gate's Rust and app checks have nothing new to test.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `docs/wiki/README.md` | New opening, `## Page format`, new *Factory* and *Product* index lines. | AC1 to AC5 |
| `docs/wiki/product/stories/01-*.md` to `18-*.md` | Converted in structure. | AC6 to AC9 |
| `docs/wiki/product/stories/README.md` | New opening lines, row 18. | AC10 |
| `docs/wiki/factory/overview.md`, `stages.md`, `trial.md`, `dashboard.md`, `usage.md`, `pack.md` | New area pages. | AC11 to AC15 |
| `.claude/skills/factory/format.md` | Added lines under *`context.md`*. | AC17, AC18 |
| `.claude/agents/factory-spec.md`, `factory-enrich.md`, `factory-builder.md` | The `## Wiki pages` list: written, checked, carried out. | AC19 to AC21 |
| `.claude/skills/trial/prosecutors/evidence.md` | Own check 7, *Wiki*. | AC22 to AC24 |
| `.claude/skills/trial/prosecutors/architecture.md` | One clause in *Shipping rules*. | AC25 |
| `AGENTS.md` | *Shipping*, *Domain docs*, *Factory*. | AC27, AC28 |
| `.claude/skills/factory/SKILL.md` | `argument-hint`, *Commands*, new *Ask*, *Status of one job*, one clause in *Every step*. | AC29 to AC44 |
| `docs/adr/0004-software-factory.md` | One bullet. | AC45 |
| `README.md` | One line. | AC46 |

Not changed: `docs/wiki/factory/design.md` and `393-factory-analytics-tooling.md` (AC16), every other file in `.claude/skills/trial/` (AC26), `GLOSSARY.md`, `factory/dashboard/`, all app code (AC47).

## Rules for the builder

- Write the wiki pages, the `format.md` lines, the ADR bullet and the `README.md` line with [`writing-for-humans`](../../../.claude/skills/writing-for-humans/SKILL.md). Write `AGENTS.md`, the skill, prosecutor and agent text with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md): say what to do, keep each rule in one place and point to it from the others.
- The page format lives only in `docs/wiki/README.md`, *Page format*. Every other file points to it and does not restate it.
- A wiki page states a thing in one line and links to its source. Don't copy sentences from a pack, an ADR or a skill onto a page (Q1).
- Don't fill a feature page. `## How it works today` on the 18 pages holds the marker and nothing else (Q10).
- Don't create an issue, and don't write an `apply.sh`.
- In `format.md`, add lines only. Don't edit the *Pack* table row for `context.md`.

## Job #442 changes the same files

Job #442 (`factory/442-trial-check-repo-coding-rules`) is in build and merges first (Q9). Before the first edit, run `git fetch origin && git rebase origin/main` in the worktree. If #442 is on `main` by then, work on top of it. If it is not, the foreman's rebase in the PR step brings it in, and these rules keep the two diffs apart:

| File | #442 edits | This job edits |
|---|---|---|
| `.claude/skills/trial/SKILL.md`, `risk.md`, `judge.md`, `precedents.md` | yes | never (AC26) |
| `.claude/skills/trial/prosecutors/standards.md` | new | never |
| `.claude/skills/trial/prosecutors/evidence.md`, `architecture.md` | never (its design forbids `architecture.md`) | yes |
| `.claude/skills/factory/SKILL.md` | step 5, step 7, a reconcile item after item 1 of *Status of one job* and that section's *Done when* | frontmatter, *Commands*, new *Ask* section, the *Dashboard* bullet of *Every step*, a reconcile item directly above *Record*, the *Record* item, *Done when* |
| `.claude/skills/factory/format.md` | *`trial-<n>.md`*, the `state.md` example | *`context.md`* |
| `.claude/agents/factory-builder.md` | *Read first* | *Docs in the same commit* |
| `AGENTS.md` | a new *Code standards* section, the *Writing* list | *Domain docs*, *Factory*, *Shipping* |

The one shared region is *Status of one job*: both jobs add a numbered item and extend *Done when*. On a conflict, keep both items. The order is: `verify.md` rows, #442's rule proposals, `state.md` against the world, the wiki item, *Record* last (AC44). Keep both additions to *Done when*.

`trial.md` (the area page) describes the trial as it is at the head. If #442 has merged, the page covers the standards prosecutor and the retro and links pack 442 (AC13, AC15). If it has not, the page leaves them out, and #442's own wiki update is that job's work under the new `AGENTS.md` rule.

## `docs/wiki/README.md`

Keep the `# Myna wiki` title and the *Local AI* and *Research* lists as they are.

**Opening.** Replace the first paragraph. Say: the wiki is the knowledge base of the app and of the dev tooling (the factory). A page says how its subject works today, its requirements and its decisions, and links to the factory packs in `docs/factory/`, the PRs, the ADRs in `docs/adr/` and `GLOSSARY.md` for the details. Every change updates its page in the same commit (`AGENTS.md`, *Shipping*). Keep the paragraph that says GitHub holds the status.

**`## Page format`.** Put it after the opening and before `## Product`. It says:

- Two kinds of page. A feature page is one feature of the app (`product/stories/`). An area page is one area of the dev tooling (`factory/`).
- The skeleton, shown as a code block:

  ```markdown
  # <title>

  <lead: one or two lines on what this is. A feature page keeps its tracking lines here.>

  ## How it works today

  - <one thing that works today, in one line>. ([source](<link>))

  ### Requirements

  - <one thing it must do or must never do, in one line>. ([source](<link>))

  ### Decisions

  - **<the decision>.** Why: <one sentence>. Why not <the option turned down>: <one sentence>. ([source](<link>))

  ## Plan (history)
  ```

- `## How it works today` is the first `##`. `## Plan (history)` is the last `##` of a feature page, and holds the plan the page had before it became a feature page. Nobody updates it. An area page has no `## Plan (history)`.
- Sources. Every list item ends with at least one link to its source: a pack file (`docs/factory/<id>-<slug>/spec.md`, `questions.md`), a PR, an ADR or an issue. The page states the thing in one line. The reasons in full stay in the source: don't copy or reword them. Link a word that `GLOSSARY.md` defines, and don't define it on the page.
- A decision gives one `Why not` for each option that was turned down, and none when there was no other option.
- Empty states. A `### Requirements` or `### Decisions` with no entry holds `None yet.`
- The not-filled marker, exactly: `Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.` A feature page holds it directly under `## How it works today` until the backfill job fills the page. A job that updates such a page adds its entries, and the `###` headings they need, below the marker and leaves the marker in place.
- A new page is added to the index on this page, in the list of its folder.
- The format holds for feature pages and area pages only. An index (a `README.md`) and the notes that pages link to (`local-ai/`, `research/`, `product/spec.md`, `factory/design.md`, `factory/393-factory-analytics-tooling.md`) are not held to it (AC1).

**Index.** In *Product*, call `product/stories/` the feature pages, one per feature, 01 to 18. Replace the *Factory* list with one line per area page (the page, then what it covers), then `factory/design.md` as the design agreed on the first day, kept as history, then the existing line for `393-factory-analytics-tooling.md`.

## The 18 feature pages

For each file `docs/wiki/product/stories/NN-*.md`, NN from 01 to 18:

1. Keep every line before the first `##` as it is: the title, the tracking lines, the summary, the "Amended by" quotes.
2. Insert, before the first `##`:

   ```markdown
   ## How it works today

   Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.

   ## Plan (history)

   ```

3. Add one `#` to every heading from the old first `##` to the end of the file. The story pages have no `###` today, so each old `##` becomes `###`. A heading's anchor comes from its text, so links to the old headings still resolve (AC9).
4. Change nothing else. Don't tick, reword or reorder the old plan.

Do it with one script run or by hand, whichever is shorter. Don't commit the script.

### Check the conversion

Run from the worktree root. It prints `ok` or `DIFF` for each file (AC8):

```sh
for f in docs/wiki/product/stories/[0-9][0-9]-*.md; do
  old=$(git show "origin/main:$f" | awk '/^## /{p=1} p')
  new=$(awk 'p{print} /^## Plan \(history\)$/{p=1}' "$f" | sed '1{/^$/d;}' | sed 's/^#\(##* \)/\1/')
  [ "$old" = "$new" ] && echo "ok $f" || echo "DIFF $f"
done
```

For AC9, list the links into the stories folder and check each target and anchor:

```sh
grep -rnoE '\]\([^)]*stories/[^)]*\)' --include='*.md' . | grep -v node_modules
grep -rnoE '\]\((0[1-9]|1[0-8])-[^)]*\.md[^)]*\)' docs/wiki/product
```

### `stories/README.md`

Replace the two opening lines with: each page is a feature page in the format of [`docs/wiki/README.md`](../../README.md#page-format). A job that changes a feature updates its page. The plan each page started with is under its *Plan (history)*. Keep the table. Add the row for 18: `| 18 | [Settings v2](18-settings-v2.md) | <the page's **Depends on** line> |`.

## The six area pages

Each page follows *Page format* for an area page. Write each from the skill text at the head (what works today) and from the packs and ADR 0004 (the decisions and their reasons). For a decision, read the pack's `questions.md`: the answer is the decision, the reasoning under it gives the why and the option turned down. Link the entry (`questions.md`, with the `Q<n>` in the link text), not the whole pack, where one entry holds the reason.

| Page | Topics | Packs to draw from |
|---|---|---|
| `overview.md` | What the factory is for. The commands, `ask` and `status <id>` included. The tracker. `config.md` and the local config. Models per stage and the router. The vendored skills and the writing rules. Links to the other five pages and to `design.md` as history. | 258, 383, 404, 429, 443, ADR 0004 |
| `stages.md` | Intake, spec and interview, enrich, build, review, PR, merge, the check of `main`. Receipts. The handoff. The push notification. The round limits. Jobs that change no code and the apply step. Network calls in job scripts. | 384, 386, 402, 403, 404, ADR 0004 |
| `trial.md` | The tiers and the roster. Verify and the acceptance matrix. Which charges block. Factory mode. The wiki check. | 443, 442 when merged, ADR 0004 |
| `dashboard.md` | The board. The job list. The job sheet and the pack view. What the board may write. | 401, 422, 423 |
| `usage.md` | The OpenTelemetry records, where they are kept, what `/api/jobs/<id>/analytics` returns, what turns it on. Links `393-factory-analytics-tooling.md`. | 405, 424 |
| `pack.md` | The pack files. The answer-first format and its add-only rule. The `## Wiki pages` list. `state.md` and the factory state folder. `events.md`. | 423, 424, 443 |

Every folder in `docs/factory/` at the head must be linked from at least one page (AC13). After writing, check:

```sh
for d in docs/factory/*/; do n=$(basename "$d"); grep -lq "$n" docs/wiki/factory/{overview,stages,trial,dashboard,usage,pack}.md || echo "NOT LINKED $n"; done
```

A pack from before #423 has `## Behaviour` and a plain `Answer:`. Read it as it is.

Each page links [ADR 0004](../../adr/0004-software-factory.md). Check every relative link resolves (AC14) and read each page once more against the skill files at the head (AC15).

## `format.md`

Under `### context.md`, after its one paragraph, add (lines added only, AC18):

- From #443 on, `context.md` has a `## Wiki pages` section above `## Glossary`: the wiki pages the job updates. One list item per page, in one of two forms:

  ```markdown
  - `docs/wiki/factory/trial.md`: the wiki check and which charges it files
  - new page: `docs/wiki/factory/release.md`: how a release is cut
  ```

- The section has at least one entry. The builder updates these pages, the trial checks them (`.claude/skills/trial/prosecutors/evidence.md`, *Wiki*), and `/factory status <id>` checks them again later.
- A pack from before #443 has no `## Wiki pages`.

Check with `git diff --numstat $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md`: the second number, the deleted lines, must be `0`. Don't check with `grep '^-[^-]'` on the diff: a removed list item shows as `-- …`, which that pattern misses.

## The agents

**`factory-spec.md`.** In the `context.md` bullet of *Write*, add: before `## Glossary`, a `## Wiki pages` section in the form of `format.md` (*`context.md`*), with at least one entry. How to pick: an app job takes the feature page of the issue's milestone (`docs/wiki/product/stories/README.md`); a job that changes the factory or other dev tooling takes the area pages in `docs/wiki/factory/` whose topics it changes; when no page fits, `new page: <path>` under `docs/wiki/`. Each entry says what the job changes on the page.

**`factory-enrich.md`.** Extend check 8: `context.md` has `## Wiki pages` with at least one entry; the path of an entry without `new page:` exists; the path of a `new page:` entry is under `docs/wiki/` and does not exist yet.

**`factory-builder.md`.** Extend the *Docs in the same commit* bullet: the wiki pages in `context.md`'s `## Wiki pages`, in the format of `docs/wiki/README.md` (*Page format*), in the commit that changes what the page describes; create each `new page:` and add it to the index in `docs/wiki/README.md`; in a later round, update a page again when the round changes what it describes.

## The trial check

The check goes to Evidence, for these reasons. Evidence sits on every panel at every tier, so no roster change is needed. It already holds the spec as the contract and files `correctness` charges for a promise without proof, and a guilty `correctness` charge blocks at every tier under step 7 as it is, so no new class and no change to the verdict rule is needed (Q9). In factory mode its record folder is the pack, so it can read `context.md` with no change to its brief. And job #442 does not touch `evidence.md`.

**`prosecutors/evidence.md`.** Add check 7 to *Your own checks*:

> 7. **Wiki:** check the wiki pages the change must update (`AGENTS.md`, *Shipping*). You read and run `git`; nothing else.
>    - **With a list:** when `<record dir>/context.md` has a `## Wiki pages` section, take its entries. File a charge for each of: a listed page the diff doesn't change; a `new page:` that doesn't exist, or that `docs/wiki/README.md` doesn't link; a page that doesn't say what its entry says the job changes on it; a statement on a listed page that the spec or the code in the diff contradicts; a relative link on a listed page whose target doesn't exist; a listed feature page or area page that doesn't follow `docs/wiki/README.md`, *Page format* (an index or a note isn't held to it).
>    - **With no list** (a trial by hand, or a pack from before #443): find the pages for what the diff changes through the index in `docs/wiki/README.md`. File a charge when the diff changes what a feature or the dev tooling does, or a decision a page records, and no page in the diff says so. When the diff changes nothing a page states or should state, file no charge and report `wiki: no page affected`, with the reason in one line.
>    - Each charge: `class: correctness`, `where:` the wiki page (the `context.md` entry when the page doesn't exist), `evidence:` the command output or the page lines that show it.

Add to *Report*: the `wiki: no page affected` line when it applies.

**`prosecutors/architecture.md`.** In *Shipping rules*, add one clause after the `README.md` example: the wiki rule is Evidence's to check, so don't charge it. This stops two prosecutors from charging one missing page under two classes.

Nothing else in `.claude/skills/trial/` changes (AC26).

## `AGENTS.md`

- **Shipping.** Directly after the `README.md` bullet, add one bullet. Lead with "A change to what a feature or the dev tooling does". It says: such a change, or a change to a decision a wiki page records, updates that page in the same commit. Find the page through `docs/wiki/README.md` and write it in its *Page format*. When no page fits, add a new page and index it. A factory job's pages are the ones its `context.md` names under `## Wiki pages`. `/trial` blocks on a wiki update that is missing or wrong.

  The scope comes from what a page holds (Q1, Q7): what works today, the requirements, the decisions. A change that alters none of these, such as a fix that restores what the page already says, or a test, has nothing to write on a page. Q12 says the rule sits next to the README rule, and that rule has the same kind of scope ("a user-visible feature, or a change to one").
- **Domain docs.** Reword the line on `docs/wiki/`: it is the knowledge base of the app and the dev tooling, with feature pages, factory pages and research notes (index and page format: `docs/wiki/README.md`).
- **Factory.** Add one bullet: `/factory ask <query>` answers "what", "why" and "why not" from the wiki and its links, with sources, and changes nothing.

## The factory skill: `.claude/skills/factory/SKILL.md`

1. **Frontmatter.** `argument-hint` becomes `"<request | issue> [--model stage=model] | <id> | approve <id> | status [<id>] | ask <query>"`.
2. **Commands table.** Add a row: `/factory ask <query>`: answer a "what", "why" or "why not" question from the wiki, with sources. Reads only (*Ask*). Change the `/factory status <id>` row to say it reconciles the job's files and its wiki pages. Leave the `/factory status` row as it is (AC43). Under the table, add: an argument whose first word is `ask` is the *Ask* command, never a request. *Intake* doesn't run for it (AC33).
3. **New section `### Ask`**, after *Status of one job* and its sub-sections. It says:
   - With no query, print `/factory ask <query>` and stop (AC37).
   - Read `docs/wiki/README.md`. Read the pages its index names for the query's subject. Follow the links of those pages into packs (`docs/factory/`), ADRs (`docs/adr/`) and `GLOSSARY.md`, as far as the question needs. Answer from these files only (AC30).
   - Answer the question first, then end with `Sources:` and one line per file the answer uses: the path from the repo root, with the section, `Q<n>` or `AC<n>` where the file has one. State only what a listed source says (AC31).
   - Read only. Write no file, make no commit, create no issue, worktree or job, write no `state.md` or `events.md` line, and don't start the dashboard or any other process that keeps running. Commands that only read, such as `git log`, are allowed (AC32, AC35).
   - **A gap.** When a pack that a page links holds the answer and the page doesn't state it: answer from the pack, name the page and the pack, and suggest `/factory status <id>` for that pack's id, which fixes the page (AC34). When a page and a pack it links say different things: give both statements with their sources, say which file is newer (`git log -1 --format=%cs -- <file>`), and suggest `/factory status <id>` (AC35).
   - **Not recorded.** When none of these files holds the answer, say the wiki doesn't record it and list the files read. When the subject's page holds the not-filled marker, say the page isn't filled yet. Its *Plan (history)* may be quoted only as the plan, not as what works today (AC36).
   - Done when: the answer and its `Sources:` list are shown, or the user is told the wiki doesn't record it.
4. **Every step, Dashboard.** Add: `/factory ask` is the exception. It starts nothing.
5. **Status of one job.** Add a reconcile item directly above **Record** (AC44):
   - **Wiki pages against the pack.** Only for a job at stage `done` or `pr`. At any other stage, and for an `abandoned` job, skip it and report `wiki: not checked (stage <stage>)`: before `pr` the builder and the trial own the pages (AC41).
   - The job's pages are the entries of `context.md`'s `## Wiki pages`. A pack without that section: the wiki pages that link the pack folder (`grep -rl "<id>-<slug>" docs/wiki`), and when none does, the page `factory-spec` would pick (AC38).
   - On each page, check against the pack (`spec.md` *What changes*, the answered entries of `questions.md`, the newest rounds of `build.md` and `verify.md`): the page says what its `## Wiki pages` entry says the job changes on it; it states each thing the job shipped and each decision of the job that belongs to the page's subject; and each of those statements links the pack. Fix a page that lacks one of these or says something different, in the format of `docs/wiki/README.md`, *Page format*. Add no statement, decision or pack link to an index (a `README.md`), or to a page whose entry says the job changed only its structure (AC39).
   - Leave a statement alone when it links the pack of a job that merged after this one: the later job changed it (AC40).
6. **Record item.** Extend it: one `events.md` line per page changed (`2026-12-04 10:42 [pr] foreman: status: wiki docs/wiki/factory/trial.md fixed`). The wiki fix goes in the same commit as the pack: on the job branch at stage `pr`, straight to `main` for a `done` job (AC41, AC42).
7. **Done when** of the section. Add: each of the job's wiki pages agrees with the pack, or the report says why the wiki was not checked.

## `docs/adr/0004-software-factory.md`

Add one bullet to *Consequences*, after the bullet on the committed pack: **the wiki is the knowledge base.** `docs/wiki/` says how each feature and the factory work today and links to the packs for the reasons. Each job updates the pages its spec names, the trial blocks when it did not, and `/factory ask` answers from the wiki (#443).

## `README.md`

In the folder list, the `docs/wiki/` line becomes: the knowledge base: feature pages (`docs/wiki/product/stories/`), factory pages, research notes. Change no other line. The line under *Not built yet* that points to the stories stays correct.

## This job's own wiki pages

`context.md` lists them under `## Wiki pages`, in the new form. The trial of this job checks them as AC22 says once the builder's `evidence.md` edit is in the diff.

## The backfill job

This job does not create the issue (spec, *Out of scope*). After this job merges, the owner starts the next job with:

```
/factory Fill the 18 feature pages in docs/wiki/product/stories/ from shipped work. Docs only. For each page, replace the not-filled marker under "How it works today" with what works today, the requirements and the decisions with why and why not, in the page format of docs/wiki/README.md. Sources: the packs in docs/factory/, the git history, the merged PRs and the page's own "Plan (history)". Link each statement to its source and do not copy the source's text. Follows #443.
```

Intake creates the issue from this text (tracker *Create*).

## Order of steps

1. `git fetch origin && git rebase origin/main`. Read `questions.md`, `format.md`, the factory skill, the three agent files, `evidence.md`, `architecture.md`, `AGENTS.md`, `docs/wiki/README.md`.
2. `docs/wiki/README.md`: opening and *Page format* (AC1 to AC4). The index comes in step 5.
3. Convert the 18 feature pages and `stories/README.md`. Run *Check the conversion* (AC6 to AC10).
4. `format.md` (AC17, AC18), then the three agent files (AC19 to AC21).
5. `evidence.md` and `architecture.md` (AC22 to AC26).
6. `AGENTS.md` (AC27, AC28) and the factory skill (AC29 to AC44).
7. The six area pages, written last so they describe the skills as this job leaves them. Then the index in `docs/wiki/README.md` (AC5, AC11 to AC16).
8. The ADR bullet and the `README.md` line (AC45, AC46).
9. Run the checks of this file once more, and `git diff --stat $(git merge-base origin/main HEAD)..HEAD` against AC16, AC26 and AC47.
10. Gate: run it as `config.md` says, or record that it was skipped because no code changed.
