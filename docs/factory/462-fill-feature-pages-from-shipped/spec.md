---
id: 462
title: Fill the 18 feature pages from shipped work
issue: https://github.com/dhruvsaxena1998/myna/issues/462
created: 2026-12-05
---

## Summary

The 18 [feature pages](context.md#glossary) in `docs/wiki/product/stories/` say what works today, the requirements and the decisions, each line linked to the commit, PR, pack, ADR or issue it came from. Every page loses the [not-filled marker](context.md#glossary). `docs/wiki/README.md`, *Page format*, adds a commit to its list of sources.
Out: any code change, any change to a page's *Plan (history)*, any other wiki page.
Risk tier: low. The diff is markdown under `docs/` only.
24 criteria, all `[reading]`. Q8 and Q9 are open and non-blocking.

## Problem

Job #443 gave each feature page the page format and left the not-filled marker under `## How it works today`. To learn what a feature does today, or why it works as it does, the owner or an agent must read the old plan in *Plan (history)* and then search 433 commits, 128 merged PRs and the milestones' issues. The plan is often wrong about today: parts never shipped, and later work changed parts that did. Most app work went straight to `main` as commits (only 27 commits name a PR), and the page format does not accept a commit as a source. `/factory ask` answers from the wiki, so today it can only say that a feature page is not filled.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder does the work is in [`design.md`](design.md).

- Each of the 18 feature pages has, under `## How it works today`, one line per thing a user can see or do today, then `### Requirements`, then `### Decisions` with why and why not. Each line links to its source (Q1, Q7).
- Each "works today" line holds on `main` today: the builder found it in the code, and it links the commit, PR or pack that shipped it (Q2).
- A page whose feature has not shipped says so in one line that links its milestone or issue, and its `### Requirements` and `### Decisions` hold `None yet.` A plan item that never shipped appears only in *Plan (history)* (Q3).
- A decision's why and why not may come from a commit message, a wiki note in `docs/wiki/local-ai/` or `docs/wiki/research/`, or the page's own *Plan (history)*, as well as from packs, PRs, ADRs and issues (Q4).
- The tracking line in each page's lead links the feature's milestone, and its related milestones where they exist, in place of "no milestone yet" (Q5).
- `docs/wiki/README.md`, *Page format*, lists a commit as a source.
- No page holds the not-filled marker. *Plan (history)* is the same, byte for byte, on every page.
- All of it comes in one PR (Q6).

## Must never happen

- A page's *Plan (history)* changes. Criteria: [AC4](#every-page). Question: [Q3](questions.md#q3-what-does-a-page-say-when-its-feature-has-not-shipped-or-only-partly).
- A "works today" line states something that is not true on `main`, or a plan item that never shipped. Criteria: [AC11](#what-works-today), [AC12](#what-works-today), [AC15](#features-that-have-not-shipped). Questions: [Q2](questions.md#q2-does-the-builder-check-each-statement-against-the-code-on-main), [Q3](questions.md#q3-what-does-a-page-say-when-its-feature-has-not-shipped-or-only-partly).
- A statement has no source, or links a commit, PR, issue, milestone or file that does not exist. Criteria: [AC7](#every-page), [AC8](#every-page), [AC21](#tracking-lines), [AC23](#scope). Questions: [Q1](questions.md#q1-what-does-a-statement-link-when-the-work-shipped-only-as-a-commit), [Q5](questions.md#q5-update-the-tracking-line-in-each-pages-lead).
- A decision gives a why or a why not that none of its linked sources records. Criterion: [AC17](#decisions). Question: [Q4](questions.md#q4-where-may-a-decisions-why-and-why-not-come-from).
- A file outside `docs/` changes. Criterion: [AC22](#scope).

## Acceptance criteria

### The page format

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | In `docs/wiki/README.md`, *Page format*, the rule that every list item ends with a link to its source names a commit next to a pack file, a PR, an ADR and an issue. |
| AC2 | [reading] | The diff of `docs/wiki/README.md` changes only the line of that rule. |

### Every page

| AC | Check | Criterion |
|---|---|---|
| AC3 | [reading] | `grep -l 'Not filled yet' docs/wiki/product/stories/[0-9][0-9]-*.md` prints nothing. |
| AC4 | [reading] | For each of the 18 pages, the text from `## Plan (history)` to the end of the file is the same, byte for byte, as on the merge base. The check in [`design.md`, *Checks*](design.md#checks) prints `ok` for all 18 pages. |
| AC5 | [reading] | For each page, the lines before `## How it works today` are the same as on the merge base, except the `Tracked in GitHub:` line. The check in [`design.md`, *Checks*](design.md#checks) shows no other changed line. |
| AC6 | [reading] | Each page has, in this order: `## How it works today`, its list items or the one not-shipped line, `### Requirements`, `### Decisions`, `## Plan (history)`. No other `##` or `###` heading sits between `## How it works today` and `## Plan (history)`. |
| AC7 | [reading] | Every list item under `## How it works today`, `### Requirements` and `### Decisions` ends with at least one link to a pack file, a PR, an ADR, an issue or a commit. The check in [`design.md`, *Checks*](design.md#checks) prints no item. |
| AC8 | [reading] | Every commit a page links is a GitHub commit URL of this repo, and the commit is on `origin/main`. Every PR and issue a page links exists in this repo. The checks in [`design.md`, *Checks*](design.md#checks) print no failure. |
| AC9 | [reading] | Each list item states one thing in one line. A "works today" line names what a user can see or do; a line names code (a file, a function, a table) only when it is a decision about that code (Q7). |
| AC10 | [reading] | No list item repeats a sentence of its source word for word. A word that `GLOSSARY.md` defines is linked there and not defined on the page. |

### What works today

| AC | Check | Criterion |
|---|---|---|
| AC11 | [reading] | For each page, Evidence picks at least two "works today" lines (all of them when the page has fewer) and finds the behaviour in the code on `main`, starting from the code areas that `build.md` names for that page. Each picked line holds. |
| AC12 | [reading] | No "works today" line states a behaviour that a later commit on `main` removed or changed. For each page, `build.md` names the code areas the builder read to confirm its lines. |
| AC13 | [reading] | Each "works today" line links at least one commit, PR or pack that shipped the behaviour, not only a plan, a wiki note or an issue. The not-shipped line of AC14 is not a "works today" line. |

### Features that have not shipped

| AC | Check | Criterion |
|---|---|---|
| AC14 | [reading] | A page whose feature has nothing on `main` holds one plain line (not a list item, as `None yet.` is not one) under `## How it works today` that says nothing has shipped yet and links the feature's milestone, or its issue when it has no milestone (Q10). Its `### Requirements` and `### Decisions` each hold `None yet.` `build.md` names these pages. |
| AC15 | [reading] | No line under `## How it works today`, `### Requirements` or `### Decisions` describes a plan item that is not on `main`. On a page whose feature shipped in part, the lines describe only the shipped part. |

### Decisions

| AC | Check | Criterion |
|---|---|---|
| AC16 | [reading] | Each item under `### Decisions` has the decision in bold, then `Why:` and one sentence, then `Why not <option>:` and one sentence for each option a source records as turned down, then its links. An item with no turned-down option has no `Why not`. |
| AC17 | [reading] | The why and each why not of a decision are recorded in one of the item's links: a pack file, a PR, an ADR, an issue, a commit, a note in `docs/wiki/local-ai/` or `docs/wiki/research/`, or the page's own *Plan (history)* (Q4). |
| AC18 | [reading] | Each decision holds on `main` today. When a later change replaced a decision, the page states the decision that holds now. |
| AC19 | [reading] | A `### Requirements` item is a thing the feature must do or must never do that a linked source states, and that holds on `main`. |

### Tracking lines

| AC | Check | Criterion |
|---|---|---|
| AC20 | [reading] | No page whose feature has a milestone, or a related milestone, still says "no milestone yet". Its `Tracked in GitHub:` line links those milestones. |
| AC21 | [reading] | Every milestone a page links exists in this repo, and the link text is `milestone “<title>”` with the milestone's title, as the links already on the pages read (Q11). The check in [`design.md`, *Checks*](design.md#checks) prints no failure. |
| AC22 | [reading] | The `Tracked in GitHub:` line of `05-meeting-capture.md` links the milestones *05 · Meetings*, *Meeting playback* and *Save meetings as Markdown*. `build.md` lists, for each page, the milestones its tracking line links. |

### Scope

| AC | Check | Criterion |
|---|---|---|
| AC23 | [reading] | `git diff --name-only $(git merge-base origin/main HEAD)..HEAD` lists only the 18 pages `docs/wiki/product/stories/[0-9][0-9]-*.md`, `docs/wiki/README.md` and files in `docs/factory/462-fill-feature-pages-from-shipped/`. Every relative link on the 18 pages resolves to a file that exists, and to a heading in it when the link has an anchor. |
| AC24 | [reading] | The job opens one PR, which holds all 18 pages (Q6). |

## Out of scope

- Any code, test or config change. The gate is not run: the diff is docs only.
- Changing a page's *Plan (history)*: ticking, rewording or reordering it.
- Changing the lead of a page beyond the `Tracked in GitHub:` line: the `**GitHub:**`, `**Spec stories:**` and `**Depends on:**` lines and the "Amended by" quotes stay.
- Every fix and code change as its own line (Q7): the details stay behind the links.
- Other wiki pages, `docs/wiki/product/stories/README.md`, `README.md` and `GLOSSARY.md`. No new glossary term.
- The marker rule in `docs/wiki/README.md`, *Page format*, and the places that read the marker (`/factory ask`, the trial's wiki check). They stay as they are; after this job no page holds the marker.
- Milestones and issues on GitHub: the job reads them and creates or changes none.
- Splitting the work into several jobs or PRs (Q6).

## Risk

Low. No row of `.claude/skills/trial/risk.md` matches: the diff is markdown under `docs/` only, with no stored data, IPC, concurrency, sandbox, signing or user data. No `.svelte`, `src/routes/` or `extension/` file changes, so ui and ux stay off. The roster is architecture, security and evidence, with standards because `CODE_STANDARDS.md` has rules (none of whose paths the diff touches). Security's brief says neither *Agent sandbox* nor *Permissions & signing* matched.

The weight of this trial is on Evidence: AC11 asks it to check "works today" lines against the code on `main`, and the wiki check (`evidence.md`, step 7) reads all 18 pages against the page format.
