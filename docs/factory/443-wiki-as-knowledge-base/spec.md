---
id: 443
title: "Wiki as the app's knowledge base, kept current by the factory, and /factory ask"
issue: https://github.com/dhruvsaxena1998/myna/issues/443
created: 2026-12-04
---

## Summary

`docs/wiki/` becomes the knowledge base of the app and of the factory. This job ships the page format, six factory area pages, the 18 story pages converted in structure, the rule that every change updates its wiki page, the trial check that blocks when it did not, `/factory ask <query>`, and a wiki check in `/factory status <id>`.
Out: filling the 18 feature pages from shipped work (the next job, Q10), any app code, any dashboard change, a blocking README check.
Risk tier: low. The diff is markdown: wiki pages, skill and agent text, `AGENTS.md`, one ADR line.
47 criteria, all `[reading]`. None needs the user.

## Problem

Each factory job writes a pack in `docs/factory/<id>-<slug>/` that records what was asked, decided and turned down. No page puts the packs together. The story pages in `docs/wiki/product/stories/` show the plan from the start of the project, and no job has changed them since. The factory has 13 shipped packs and one design page from its first day. To learn how a feature or the factory works today, or why, the owner or an agent must search many packs and PRs. No rule makes a change update the wiki, so a page that is written goes stale with the next change.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- `docs/wiki/README.md` defines one page format for a feature page and an area page. A page says how its subject works today, lists its requirements and its decisions with why and why not, and links to the packs, PRs, ADRs and `GLOSSARY.md` for the details.
- `docs/wiki/factory/` has six area pages, written from the shipped packs and ADR 0004: `overview.md`, `stages.md`, `trial.md`, `dashboard.md`, `usage.md` and `pack.md`. `design.md` stays as it is, as history.
- Each of the 18 story pages keeps its path. Its first section is `## How it works today`, which holds only the not-filled marker until the backfill job fills it. Its old content sits under `## Plan (history)`.
- A factory job's `context.md` has a `## Wiki pages` list of the pages the job updates. `factory-spec` writes it, `factory-enrich` checks it, and `factory-builder` updates those pages with the code.
- `/trial` checks the wiki: Evidence charges a wiki update that is missing or wrong, with class `correctness`, so a guilty charge blocks at every tier.
- `AGENTS.md`, *Shipping*, has the wiki rule for all work, next to the README rule.
- `/factory ask <query>` answers a "what", "why" or "why not" question from the wiki, follows the page's links into packs, ADRs and the glossary, and lists its sources. It changes nothing. When it finds a gap it names the gap and suggests `/factory status <id>`.
- `/factory status <id>` also checks that job's wiki pages against its pack and fixes them. For a `done` job it commits the fix to `main` with the pack.

## Must never happen

- `/factory ask` writes a file, makes a commit, creates an issue, a worktree or a job, or starts the dashboard or any other process that keeps running. Criteria: [AC32](#factory-ask), [AC33](#factory-ask). Question: [Q11](questions.md).
- `/factory ask` states something that none of its listed sources says. Criteria: [AC31](#factory-ask), [AC36](#factory-ask). Question: [Q4](questions.md).
- A story page loses its path, or a line of its old plan. Criteria: [AC6](#the-feature-pages), [AC8](#the-feature-pages), [AC9](#the-feature-pages). Question: [Q7](questions.md).
- A wiki update that is missing or wrong passes a trial without a blocking charge. Criteria: [AC22](#the-trial-check), [AC23](#the-trial-check), [AC24](#the-trial-check). Question: [Q9](questions.md).
- This job fills a feature page from shipped work, or creates the backfill issue. Criteria: [AC7](#the-feature-pages), [AC47](#the-other-documents). Question: [Q10](questions.md).
- This job changes a trial file that job #442 changes. Criterion: [AC26](#the-trial-check). Question: [Q9](questions.md).
- `/factory status <id>` replaces what a later job wrote on a page, or plain `/factory status` checks the wiki of every job. Criteria: [AC40](#factory-status-id), [AC43](#factory-status-id). Question: [Q14](questions.md).
- A field, section or line format of `format.md` is renamed, removed or given a new meaning. Criterion: [AC18](#the-spec-names-the-pages).

## Acceptance criteria

All 47 criteria are `[reading]`: the proof is the text of the named file at the head of the job branch, or the output of the named command. "The diff" is `git diff $(git merge-base origin/main HEAD)..HEAD`.

### The page format

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `docs/wiki/README.md` has a `## Page format` section. It names two kinds of page, the feature page and the area page. It says that the first `##` of both is `## How it works today`, which holds, in this order: list items that each state one thing that works today, `### Requirements`, and `### Decisions`. It says that a feature page ends with `## Plan (history)` and that an area page has no such section. It says that the format holds for feature pages and area pages only: an index (a `README.md`) and the notes that pages link to (`local-ai/`, `research/`, `product/spec.md`, `factory/design.md`, `factory/393-factory-analytics-tooling.md`) are not held to it. |
| AC2 | [reading] | *Page format* says that a decision is one list item of this form: the decision in bold, then `Why:` and one sentence, then `Why not <option>:` and one sentence for each option that was turned down, then the links to its sources. |
| AC3 | [reading] | *Page format* says that every list item under `## How it works today`, `### Requirements` and `### Decisions` ends with at least one link to its source (a pack file, a PR, an ADR or an issue); that a page states each thing in one line and does not copy or reword the text of its source; and that a word `GLOSSARY.md` defines is linked there and not defined on the page. |
| AC4 | [reading] | *Page format* says that a `### Requirements` or `### Decisions` with no entry holds `None yet.`, and gives the not-filled marker as exactly this line: `Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.` It says that a job which updates a page that still has the marker adds its entries below the marker and leaves the marker in place. |
| AC5 | [reading] | The opening of `docs/wiki/README.md` says that the wiki is the knowledge base of the app and of the dev tooling, and that a page links to packs, PRs, ADRs and `GLOSSARY.md`. Its *Product* list calls the pages in `product/stories/` feature pages. Its *Factory* list links each of the six area pages with one line on what the page covers, names `factory/design.md` as history, and keeps the line for `factory/393-factory-analytics-tooling.md`. |

### The feature pages

| AC | Check | Criterion |
|---|---|---|
| AC6 | [reading] | Each of the 18 files `docs/wiki/product/stories/01-*.md` to `18-*.md` on `main` exists at the same path at the head. In each, the lines before the first `##` are the same as on `main`, the first `##` is `## How it works today`, the last `##` is `## Plan (history)`, and the file has no other `##` heading. |
| AC7 | [reading] | In each of the 18 files, the `## How it works today` section holds the not-filled marker of AC4 and nothing else: no list item, no `###` heading. |
| AC8 | [reading] | In each of the 18 files, the text under `## Plan (history)` is the text that followed the first `##` heading on `main`, that heading included, in the same order, with one `#` added to each heading and no other change. The command in `design.md`, *Check the conversion*, prints `ok` for all 18 files. |
| AC9 | [reading] | Every relative markdown link in the repo that pointed to a file or a heading anchor in `docs/wiki/product/stories/` on `main` points to a file or heading that exists at the head. |
| AC10 | [reading] | `docs/wiki/product/stories/README.md` says that each page is a feature page in the format of `docs/wiki/README.md`, *Page format*, and that a job's builder updates the page (it no longer says "Edit any file, then ask for one story to be built"). Its table has a row for story 18 that links `18-settings-v2.md`. |

### The factory area pages

| AC | Check | Criterion |
|---|---|---|
| AC11 | [reading] | `docs/wiki/factory/` holds `overview.md`, `stages.md`, `trial.md`, `dashboard.md`, `usage.md` and `pack.md`. Each follows *Page format* for an area page: one `#` title, a lead of one or two lines, `## How it works today` with at least one list item, `### Requirements`, `### Decisions`, and no `## Plan (history)`. |
| AC12 | [reading] | Each area page covers its topics as `design.md`, *The six area pages*, lists them: `overview.md` the purpose, the commands (`ask` and `status <id>` included), the tracker, the config and the local config, the models per stage, the vendored skills; `stages.md` intake to merge, receipts, the handoff, the push notification, the round limits, jobs that change no code, network calls in job scripts; `trial.md` the tiers and the roster, Verify and the acceptance matrix, which charges block, factory mode, the wiki check; `dashboard.md` the board, the job list, the job sheet and pack view, what the board may write; `usage.md` the OpenTelemetry records and what the analytics endpoint returns; `pack.md` the pack files, the answer-first format and its add-only rule, the `## Wiki pages` list, `state.md`, the factory state folder, `events.md`. |
| AC13 | [reading] | Every folder in `docs/factory/` at the head is linked from at least one of the six area pages, the folder of this job and of any job merged before it included. Each of the six pages links `docs/adr/0004-software-factory.md`. `usage.md` links `393-factory-analytics-tooling.md`. `overview.md` links `design.md` as history. |
| AC14 | [reading] | On the six area pages, every list item under `## How it works today`, `### Requirements` and `### Decisions` ends with at least one link, and every relative link points to a file that exists at the head. |
| AC15 | [reading] | No statement on the six area pages contradicts `.claude/skills/factory/SKILL.md`, `.claude/skills/factory/format.md`, `.claude/factory/config.md` or the files in `.claude/skills/trial/` as they are at the head. |
| AC16 | [reading] | The diff does not change `docs/wiki/factory/design.md` or `docs/wiki/factory/393-factory-analytics-tooling.md`. |

### The spec names the pages

| AC | Check | Criterion |
|---|---|---|
| AC17 | [reading] | `.claude/skills/factory/format.md`, *`context.md`*, says that a `context.md` written from #443 on has a `## Wiki pages` section above `## Glossary`; that each entry is a list item of the form `` - `<path>`: <what the job changes on the page> `` or `` - new page: `<path>`: <what the page holds> ``; that the section has at least one entry; and that a pack from before #443 has no such section. |
| AC18 | [reading] | `git diff --numstat $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md` prints one line, and its second number, the count of deleted lines, is `0`. |
| AC19 | [reading] | `.claude/agents/factory-spec.md` tells the agent to write `## Wiki pages` in `context.md`, and how to pick the pages: for an app job, the feature page of the issue's milestone, found in `docs/wiki/product/stories/README.md`; for a job that changes the factory or other dev tooling, the area pages in `docs/wiki/factory/` whose topics the job changes; `new page: <path>` under `docs/wiki/` when no page fits. |
| AC20 | [reading] | `.claude/agents/factory-enrich.md`, check 8, says that `context.md` has a `## Wiki pages` section with at least one entry, that the path of each entry without `new page:` exists, and that the path of each `new page:` entry is under `docs/wiki/` and does not exist yet. |
| AC21 | [reading] | `.claude/agents/factory-builder.md`, *Docs in the same commit*, says that the builder updates every page in `context.md`'s `## Wiki pages` in the format of `docs/wiki/README.md`, *Page format*, in the commit that changes what the page describes; that it creates each `new page:` and adds it to the index in `docs/wiki/README.md`; and that a later round which changes what a page describes updates the page again. |

### The trial check

| AC | Check | Criterion |
|---|---|---|
| AC22 | [reading] | `.claude/skills/trial/prosecutors/evidence.md`, *Your own checks*, has a check named *Wiki*. For a trial whose record folder holds a `context.md` with `## Wiki pages`, it tells Evidence to file a charge for each of these: a listed page that the diff does not change; a `new page:` that does not exist or that `docs/wiki/README.md` does not link; a listed page that does not say what its entry says the job changes on it; a statement on a listed page that the spec or the code in the diff contradicts; a relative link on a listed page whose target does not exist; a listed feature page or area page that does not follow *Page format* (an index or a note is not held to it, AC1). |
| AC23 | [reading] | The *Wiki* check says what Evidence does with no `## Wiki pages` list (a trial by hand, or a pack from before #443): it finds the pages for what the diff changes through the index in `docs/wiki/README.md`; it files a charge when the diff changes what a feature or the dev tooling does, or a decision a page records, and no page in the diff says so; and when the diff changes nothing that a page states or should state, it files no charge and reports the line `wiki: no page affected` with its reason. |
| AC24 | [reading] | The *Wiki* check says that every charge it files has `class: correctness` and a `where` that names the wiki page (or the `context.md` entry when the page does not exist), and that its evidence is the command output or the page lines that show the problem. `.claude/skills/trial/SKILL.md`, step 7, makes a guilty `correctness` charge blocking at every tier, and the diff does not change that sentence. |
| AC25 | [reading] | `.claude/skills/trial/prosecutors/architecture.md`, *Shipping rules*, says that the wiki rule of `AGENTS.md`, *Shipping*, is Evidence's to check and that the architecture prosecutor does not charge it. Its `README.md` example stays. |
| AC26 | [reading] | In `.claude/skills/trial/`, the diff changes only `prosecutors/evidence.md` and `prosecutors/architecture.md`. It does not change `SKILL.md`, `risk.md`, `judge.md`, `precedents.md` or `oath.md`, and adds no prosecutor file. |

### The rule for all work

| AC | Check | Criterion |
|---|---|---|
| AC27 | [reading] | `AGENTS.md`, *Shipping*, has a wiki rule directly after the `README.md` rule. It says that a change to what a feature or the dev tooling does, or to a decision a wiki page records, updates that page in the same commit; that the page is found through `docs/wiki/README.md` and written in its *Page format*; that a change with no page that fits gets a new page, added to the index; and that a factory job's pages are the ones its `context.md` names. |
| AC28 | [reading] | `AGENTS.md`, *Domain docs*, calls `docs/wiki/` the knowledge base of the app and the dev tooling. `AGENTS.md`, *Factory*, has one line for `/factory ask <query>` that says it answers from the wiki and changes nothing. |

### `/factory ask`

| AC | Check | Criterion |
|---|---|---|
| AC29 | [reading] | In `.claude/skills/factory/SKILL.md`, the *Commands* table has a row for `/factory ask <query>`, and the frontmatter `argument-hint` includes `ask <query>`. |
| AC30 | [reading] | The skill's *Ask* section gives the order of reading: `docs/wiki/README.md` first, then the wiki pages that fit the query, then the links of those pages into packs, ADRs and `GLOSSARY.md`. It says the answer comes from these files only. |
| AC31 | [reading] | *Ask* says that the answer ends with a `Sources:` list, one line per file read that the answer uses, each a path from the repo root with the section, question id or criterion id when the file has one (`docs/factory/429-…/questions.md Q7`), and that every statement in the answer comes from a listed source. |
| AC32 | [reading] | *Ask* says that the command only reads: it writes no file (no `state.md`, no `events.md` line, no pack file, no wiki page), makes no commit, creates no issue and no worktree, and does not start the dashboard. The skill's *Every step*, *Dashboard* rule says it does not apply to `ask`. |
| AC33 | [reading] | The skill says that an argument that starts with the word `ask` is this command and never a free-text request: *Intake* is not run for it. |
| AC34 | [reading] | *Ask* says what to do when a pack that a page links holds the answer and the page does not state it: answer from the pack, name the page and the pack, and suggest `/factory status <id>` with the id of that pack. |
| AC35 | [reading] | *Ask* says what to do when a page and a pack it links say different things: give both statements with their sources, say which file is newer by its last commit date, and suggest `/factory status <id>` with the id of that pack. It does not pick one without saying so. |
| AC36 | [reading] | *Ask* says what to do when no file it may read holds the answer: say that the wiki does not record it, list the files it read, and state nothing as fact. When the page for the subject holds the not-filled marker, it says the page is not filled yet and may answer from the page's *Plan (history)* only when it says that this is the plan and not what works today. |
| AC37 | [reading] | *Ask* says that `/factory ask` with no query prints the command's usage line and reads nothing. |

### `/factory status <id>`

| AC | Check | Criterion |
|---|---|---|
| AC38 | [reading] | *Status of one job* in `.claude/skills/factory/SKILL.md` has a reconcile item for the wiki. It says which pages are the job's: the entries of `context.md`'s `## Wiki pages`; for a pack without that section, the wiki pages that link the pack folder, and when none does, the page picked as `factory-spec` picks it (AC19). |
| AC39 | [reading] | The item says what the foreman checks on each page against the pack (`spec.md` *What changes*, the answered entries of `questions.md`, the newest rounds of `build.md` and `verify.md`): the page says what its `## Wiki pages` entry says the job changes on it; it states each thing the job shipped and each decision of the job that belongs to the page's subject; and each of those statements links the pack. It says the foreman fixes a page that lacks one of these or says something different, in the format of *Page format*. It says that the foreman adds no statement, decision or pack link to an index (a `README.md`), or to a page whose entry says the job changed only its structure. |
| AC40 | [reading] | The item says that the foreman leaves a statement alone when the statement links the pack of a job that merged after this one. |
| AC41 | [reading] | The item says where the fix goes by stage: for a `done` job, in the same commit as the pack, pushed straight to `main`; for a job at stage `pr`, on the job branch; for a job at any other stage, and for an `abandoned` job, the wiki is not checked and the report says `wiki: not checked (stage <stage>)`. |
| AC42 | [reading] | The *Record* item's `events.md` line names each page changed (`status: wiki docs/wiki/factory/trial.md fixed`). The section's *Done when* adds that each of the job's wiki pages agrees with the pack or the report says why it was not checked. |
| AC43 | [reading] | The `/factory status` row of the *Commands* table (no id) is the same as on `main`, and no text in the skill makes it read a wiki page. |
| AC44 | [reading] | The wiki item sits directly above the *Record* item, which stays the last numbered item of the list, whatever other items job #442 has added by then. |

### The other documents

| AC | Check | Criterion |
|---|---|---|
| AC45 | [reading] | `docs/adr/0004-software-factory.md`, *Consequences*, has one added bullet: the wiki in `docs/wiki/` is the knowledge base, each job updates the pages its spec names, the trial blocks when it did not, and `/factory ask` answers from it. No other line of the ADR changes. |
| AC46 | [reading] | In `README.md`, the line that describes `docs/wiki/` in the folder list calls it the knowledge base (feature pages, factory pages, research notes). No other line of `README.md` changes. |
| AC47 | [reading] | The diff changes no file under `src/`, `src-tauri/`, `extension/`, `factory/dashboard/`, `scripts/` or `tests/`. The pack holds no `apply.sh`, and `build.md` records no `gh issue create`. |

## Out of scope

- Filling the 18 feature pages from the packs, the git history and the merged PRs (Q3, Q10). It is the next job, docs only. This job does not create its issue: creating an issue publishes, so the job would need an apply step, an approval stop and a network script for one issue, and `/factory <request>` already creates the issue at intake. The request text to start it with is in [`design.md`, *The backfill job*](design.md#the-backfill-job). Until that job merges, each feature page holds the not-filled marker, and `/factory ask` says the page is not filled (AC36).
- Making a missing `README.md` update a blocking charge. Q9 compares the wiki charge with it, but today the architecture prosecutor charges a missing `README.md` update as `quality`, which does not block. This job leaves that as it is.
- A new prosecutor, a new charge class, or any change to the trial's `SKILL.md`, `risk.md` or `judge.md`. Job #442 changes those files.
- Any dashboard change. `## Wiki pages` shows in the pack view as every other `##` of `context.md` does.
- A sweep of every job's wiki pages in plain `/factory status` (Q14).
- Letting `/factory ask` edit the wiki (Q11), or answer from the app's code.
- Converting `docs/wiki/local-ai/`, `docs/wiki/research/` and `docs/wiki/product/spec.md`. They stay as notes that pages link to.
- Adding `## Wiki pages` to packs written before #443.
- New terms in `GLOSSARY.md`. It holds product terms only.

## Risk

Low. No row of `.claude/skills/trial/risk.md` matches. The diff is markdown under `docs/`, `.claude/skills/`, `.claude/agents/` and at the repo root. No `.svelte`, `src/routes/` or `extension/` file changes, so ui and ux stay off. No stored data, no IPC, no concurrency. The roster is architecture, security and evidence. Security's brief says neither *Agent sandbox* nor *Permissions & signing* matched. Low is in `auto_merge` (`.claude/factory/config.md`, *Merge*), so the foreman merges the PR itself once the trial has no blocking charge.

Two things the tier does not show, for the reviewer: the job gives `/factory status <id>` one more kind of file it commits straight to `main` (wiki pages of a `done` job, Q14), and it makes every later trial able to block on a wiki page.
