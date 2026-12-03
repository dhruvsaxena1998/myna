---
id: 421
title: "Dashboard: job list and a job sheet that shows what matters first"
issue: https://github.com/dhruvsaxena1998/myna/issues/421
created: 2026-12-03
---

## Problem

The factory dashboard shows too much text at once: a kanban board of cards, and a job sheet whose tabs render every pack file at full length. The owner faces ten pages of spec, questions, build rounds and trial records, and skips reading them. The pack files don't help: a trial's verdict is at the end of its record, answers come after their discussion, superseded answers read as current, and the round that counts is the last one in the file, so the dashboard has to guess the answer of each file from prose. The pack view renderer also lives inside `server.mjs`, and its HTML contract with `JobSheet.svelte` is written down nowhere (#414).

## Behaviour

Words: **owner** is the person reading the dashboard. **Old pack** means any pack file that lacks a section, frontmatter field or line format defined below; the rule is per field, never per pack. Every display rule reads the new field when it is present and falls back to today's text when it is absent. The acceptance criteria are the exact contract; this section is the walk-through.

### The job list replaces the board

1. The page is a list with three sections: *Needs you* (red heading, hidden when empty), *In progress*, *Done* (folded on first visit). Each heading shows a count and folds its section; folds are remembered.
2. Each job is one row: `#id`, title, a second line (what the job needs from the owner, in red, or its last event), a 5-step stage bar with the stage name, the risk chip, the `verify` count and the age.
3. A density switch in the header (Compact, Comfortable, Relaxed) changes how much each row shows, and is remembered.
4. *Done* shows its 10 most recent jobs and a *Show all <n>* row. The filter searches every job.
5. The stalled marker, the per-prosecutor review chips (rows in the review stage) and drag to start (drop a Backlog issue on *In progress*) stay. The activity footer goes.
6. Clicking a row opens the job sheet on its Overview.

### What a job needs from the owner

One table drives the row's second line and the Overview banner:

| `waiting` | Phrase | Command |
|---|---|---|
| `questions` | Answer open questions | `/factory <id>` |
| `approve` | Approve the merge | `/factory approve <id>` |
| `verify` | Check something by hand | `/factory <id>` |
| `spec-change` | Approve a spec change | `/factory <id>` |
| `high-risk-start` | Confirm a high-risk start | `/factory <id>` |
| `permission` | Grant a permission | `/factory <id>` |
| `rounds-exhausted` | Out of build rounds: decide | `/factory <id>` |
| `apply` | Run the approved apply step | `/factory <id>` |
| any other value | the value as written | `/factory <id>` |

### The job sheet

1. The sheet opens over the list from the right, wider than today, and its content fills its width. The owner drags its left edge to resize it; the width is remembered; a double-click on the edge resets it.
2. Tabs: Overview, Spec, Questions, Evidence, Trials, Build, a divider, then Context, Design, Research, Prototype, any other file, Timeline, Exhibits.
3. **Overview** answers "what is it and is it done": a banner while the job waits on the owner (the phrase, the command, a Copy button; for `questions`, the open ones), the spec's own summary and what changes, the latest events, where the job stands (evidence, latest trial, questions) and read-more cards with reading times. Two columns when the sheet is wide.
4. Every other tab folds history and detail, per file: the spec keeps its summary, problem and changes open; answered questions fold but show their answer; build and evidence show the newest round first and open; each trial is a card with its tier, blocking count, verdict and charges, with the full record folded.
5. Reading: larger body text, quieter headings, a sticky table of contents with *Open all* and *Fold all*, coloured chips for pass, fail, guilty, acquitted and waiting, and no duplicate `#` title.

### The pack format new jobs write

New jobs write packs whose answer comes first and whose status is in frontmatter, so the dashboard reads it instead of guessing: `spec.md` with *Summary*, *Problem*, *What changes*, *Must never happen*, *Acceptance criteria* (tables with check tags), *Out of scope*, *Risk*; a new `design.md`; `context.md` with a *Glossary*; questions answer-first with a superseded tag; `## Round <n>` for every round, newest first; `verify.md` and `trial-<n>.md` with status frontmatter and their result first; event lines that carry their stage. `format.md` is the single place that defines this; the factory's agents, the foreman's skill and the trial skill follow it. Packs already in `docs/factory/` are not rewritten and keep rendering.

### The renderer

The pack view renderer moves out of `server.mjs` into its own module beside it. Everything read out of a pack file (sections, frontmatter fields, fallbacks, folds, the Overview's pack-derived blocks) is computed there, so `pnpm --dir factory/dashboard test` covers it. Its HTML and JSON contract with the Svelte side is written down in one place that both sides point to.

## Acceptance criteria

The tag after each id says how the criterion is checked: `[test]` by `pnpm --dir factory/dashboard test`, `[screenshot]` in the running dashboard (dark and light), `[reading]` by reading the named file. Logic behind a `[test]` criterion lives where that command can import it. What the dashboard remembers in the browser (section folds, density, sheet width) is read defensively: a remembered value that is missing, unreadable or not one the dashboard writes counts as none, the default applies, and the page still loads.

Job list

- **AC1** `[test]` Each job is in at most one section. *Needs you*: `waiting` is not null and `stage` is neither `done` nor `abandoned`. *In progress*: `waiting` is null and `stage` is one of `spec`, `enrich`, `build`, `review`, `pr`. *Done*: `stage` is `done`. A job with `stage: abandoned` or an unknown stage is in no section.
- **AC2** `[screenshot]` The page shows the sections in the order *Needs you*, *In progress*, *Done*, each heading with the number of its jobs that match the filter, and jobs inside a section ordered by `stage_since`, newest first. There are no board columns and no activity footer.
- **AC3** `[screenshot]` The *Needs you* heading is red. With no job in it (with or without a filter) the section is not rendered. *In progress* or *Done* with no job shows one row reading `Nothing here`.
- **AC4** `[screenshot]` On a first visit *Done* is folded and the other sections are open. Clicking a section heading folds or unfolds it, and after a page reload each section is as the owner left it.
- **AC5** `[screenshot]` With an empty filter and more than 10 done jobs, the unfolded *Done* section shows the 10 with the newest `stage_since`, then a row `Show all <n>` where `<n>` is the number of done jobs; activating it shows all of them. With 10 or fewer there is no such row.
- **AC6** `[test]` The filter matches a job when `<id> <title>` (the slug when there is no title) contains the typed text, ignoring case, as today. With a non-empty filter *Done* holds every matching done job and no `Show all` row. A filter never changes a section's fold.
- **AC7** `[screenshot]` The header holds, in order: `Factory`; the counts `<n> need you`, `<n> in progress`, `<n> done` (all jobs, ignoring the filter); the filter field; the density switch; the Backlog button; the theme toggle. The notification bell stays as today: between the Backlog button and the theme toggle, shown only while notifications are not granted. The "main is broken" banner, the lost-server line and the start toast behave as today.
- **AC8** `[screenshot]` In Comfortable density a row shows: `#<id>`; the title (the slug when there is none); a second line; the stage bar and label; the risk chip when `risk` is set (medium amber, high red, low neutral); the `verify` value when set; the age since `stage_since` in today's `m`/`h`/`d` form. Clicking the row, or pressing Enter on it, opens the job sheet on the Overview tab.
- **AC9** `[test]` The second line of a row: for a job with `waiting` set, the phrase from the table in *What a job needs from the owner* (an unknown value shows as written), then ` · <text>` of the last event when there is one; otherwise `<actor>: <text>` of the last event; with no event, nothing. The phrase is red.
- **AC10** `[test]` The stage bar has five steps: spec, enrich, build, review, pr. Steps before the job's stage are filled, the job's stage is marked current, and all five are filled when `stage` is `done`. The label is the stage name, `merged` when done, and `build · r<round>` when the stage is `build` and `round` is set.
- **AC11** `[screenshot]` Compact density shows one line per row: the phrase for a waiting job sits beside the title in red; the last event, and everything Relaxed adds, are hidden.
- **AC12** `[screenshot]` Relaxed density has more spacing than Comfortable, wraps the last event instead of cutting it, and adds a line of chips, each only when its value exists: `PR #<number>` (the last path segment of `pr`), `round <n>`, `<n> open questions` (red), `spec: <model>`, `builder: <model>`.
- **AC13** `[screenshot]` The density switch has three buttons, Compact, Comfortable and Relaxed, with the current one marked. Comfortable is the default, and the choice survives a page reload.
- **AC14** `[screenshot]` A row whose job has `stalled: true` shows a marker with the text or tooltip `stalled`, in every density. A done job never shows it.
- **AC15** `[screenshot]` A row whose job has `stage: review` and a `reviews` map shows the seven prosecutor chips of today's card (`sec`, `ui`, `ux`, `corr`, `compat`, `arch`, `evid`, each styled by `off`, `running`, `pass` or `fail`, with the tooltip `<prosecutor>: <state>`), in Comfortable and Relaxed. Rows in any other stage show none.
- **AC16** `[screenshot]` Dragging an issue from the Backlog and dropping it on the *In progress* section (its heading or its rows) starts the job exactly as the issue's *Start* button does. A drop anywhere else starts nothing. It is checked with `POST /api/start` stubbed, so no Terminal opens. The Backlog's description names *In progress* as the drop target, not the Spec column.
- **AC17** `[screenshot]` Rows carry no copy button for `/factory <id>`.

Job sheet: frame and tabs

- **AC18** `[screenshot]` With no remembered width the sheet is `min(1440px, 92% of the window width)` wide. At any time it is at least 520px and at most the window width minus 48px; in a window narrower than 568px the 520px minimum wins.
- **AC19** `[screenshot]` Dragging the sheet's left edge changes its width as the pointer moves, within the limits of AC18. After release, a page reload and reopening a job show the same width (limited again to the current window). Double-clicking the edge returns the sheet to the AC18 default and forgets the remembered width. The edge is exposed as a vertical separator named `Resize`.
- **AC20** `[screenshot]` The sheet header shows `#<id>`, the stage bar and label of AC10, a `<risk> risk` chip when `risk` is set, a `PR #<number>` link when `pr` is an `http(s)` URL, an `issue` link when `spec.md` frontmatter `issue` is an `http(s)` URL, the title, and a close button. Escape and a click outside the sheet close it, as today.
- **AC21** `[test]` Tabs, in this order: Overview; Spec; Questions; Evidence (`verify.md`); Trials (every `trial-<n>.md`); Build; Context; Design; Research (every `research/*.md`, one tab, as today); Prototype; every other top-level `.md` file by name, labelled with its file name without `.md` and its first letter in upper case; Timeline (`events.md`); Exhibits (PNGs under `exhibits/`, as today). Overview is always present. Every other tab is present only when its file has content, by today's rule (not empty, not whitespace only, not frontmatter only).
- **AC22** `[test]` Tab counts: Questions carries the number of `###` entries under `## Open`, marked red, and no count when it is 0; Evidence carries the proved count of AC31, and no count when that is `—`; Trials the number of trial files with content; Build `r<n>` where `<n>` is the highest `## Round <n>` in `build.md`, and no count when it has none.
- **AC23** `[screenshot]` A divider separates Build from the tabs after it, and shows only when tabs exist on both sides of it.
- **AC24** `[screenshot]` Opening a job shows the Overview tab, whichever tab was shown for the previous job.
- **AC25** `[screenshot]` A job whose pack folder is missing or has no file with content shows, on Overview, `Nothing in this pack yet. The spec appears here once it's written.` While the pack view loads, when the first load fails and when a live refresh fails, the sheet behaves as today (a loading line; the error text; the last copy kept with an error line above it).
- **AC26** `[screenshot]` A live update (a pack file changes while the sheet is open) keeps the current tab, every fold the owner opened or closed, and the scroll position.

Overview

- **AC27** `[screenshot]` While the job is in *Needs you* (AC1), Overview starts with a banner: the phrase for its `waiting` value in bold, a second line, the command from the same table with `<id>` filled in, and a Copy button that puts the command on the clipboard and then reads `Copied`. The second line for `questions` is the heading text of every `###` under `## Open` in `questions.md` (such as `Q3: Empty search`), joined with ` · `; for any other value, or when `## Open` has no entry, it is `The job is paused until you act.` A job not in *Needs you* shows no banner.
- **AC28** `[screenshot]` Overview is two columns when the sheet's content area is wider than 880px and one column otherwise. The banner spans both. Left column: the summary block, *What changes*, *Latest*. Right column: *Where it stands*, *Read more*.
- **AC29** `[test]` The summary block: when `spec.md` has a `## Summary` section, the block is titled *Summary* and holds that section's content as written. Old pack: the block is titled *The problem* and holds the first two paragraphs of `## Problem`. With neither section the block is absent.
- **AC30** `[test]` *What changes*: when `spec.md` has a `## What changes` section, its content as written. Old pack: the `###` headings under `## Behaviour` (or `## Behavior`) as a list, each a link that opens the Spec tab, unfolds whatever is around that heading and scrolls to it; when that section has no `###` heading, the text of its first six top-level list items, each cut to 120 characters, without links. With none of these the block is absent.
- **AC31** `[test]` *Where it stands* › Evidence. The proved count is `verify.md` frontmatter `proved` (`<n>/<m>`); old pack: `state.md` `verify`; neither: `—`. The line under it is the first that applies: (a) frontmatter `failing` is a non-empty list: its ids joined with ` · `, then ` · <k> waiting` when `m − n − (number of failing ids)` is above 0; (b) no `failing` field, and the last table in `verify.md` has at least one row whose last cell does not contain `pass` (ignoring case): those rows, each as `<first cell>: <last cell>`, the first three, joined with ` · `; (c) `n` equals `m`: `Every criterion proved`; (d) a count exists: `<m − n> waiting`; (e) no count: `No matrix yet`.
- **AC32** `[test]` *Where it stands* › Latest trial, from the trial file with the highest number, read by the rules of AC43 to AC45: a red `<n> blocking` chip, or a green `clear` chip when the blocking count is 0, and under it the verdict line cut to 180 characters. While that trial has no verdict yet (AC45): an amber `in progress` chip and `No verdict yet`. With no trial file: `—` and `Not reviewed yet`.
- **AC33** `[test]` *Where it stands* › Questions: a red `<n> open` chip, or `all answered` when no `###` is under `## Open`; under it `<total> asked`, the number of `### Q` entries in the file. With no `questions.md` content: `—` and `None asked`.
- **AC34** `[screenshot]` Each *Where it stands* cell opens its tab (Evidence, Trials, Questions) when that tab exists.
- **AC35** `[test]` *Latest* lists the last five events, newest first, each with its date and time as `MM-DD HH:MM`, its actor and its text, then a `Full timeline` link that opens the Timeline tab. With no event the block is absent.
- **AC36** `[test]` *Read more* has one card per tab that exists, in this order, with these descriptions: Spec `Problem, behaviour and every acceptance criterion`; Questions `What was asked and how it was answered`; Evidence `How each criterion was proved`; Trials `Charges, rebuttals and rulings`; Build `What changed each round and the gate`; Context `ADRs, words and code it relies on`. Each ends with ` · <n> min`, where `<n>` is the tab's files' whitespace-separated word count divided by 230, rounded, at least 1. A card opens its tab.

Fold rules and reading

- **AC37** `[test]` Shared fold behaviour, wherever a rule below folds something. A `##` section's heading row shows `<n> items` (`1 item`) when the section has `###` entries, open or folded; with none, it shows the first 70 characters of the section's text while folded and nothing while open. A `##` section with no content at all shows its heading and `None` and does not fold. A folded `###` entry shows the first 160 characters of its first paragraph, hidden once it is open (Questions: AC39).
- **AC38** `[test]` Spec tab: the `##` sections titled `Summary`, `Problem`, `What changes`, `Behaviour` (or `Behavior`) and `Must never happen` start open; every other `##` section starts folded; every `###` entry starts open. So an old spec shows *Problem* and *Behaviour* open and *Acceptance criteria*, *Out of scope* and *Expected risk* folded; a new one folds *Acceptance criteria*, *Out of scope* and *Risk*.
- **AC39** `[test]` Questions tab: `## Open` and `## Answered` start open. A `###` under `## Open` starts open; any other `###` starts folded and shows, while folded, `Answer:` and the first 220 characters of its answer. The answer is the first paragraph whose text starts with `Answer:` (the new format's `**Answer:** …` and the old `Answer: …` both match). The chip naming who answered (`user` or `enrich`, from the `(user)` or `(enrich)` that ends the answer paragraph) stays as today.
- **AC40** `[test]` Superseded questions: a heading that ends with `[superseded by Q<n>]` shows an amber chip `superseded · Q<n>`, and the title is shown without the bracketed part. Old pack: an entry with a paragraph that starts with `Superseded by Q<n>` (ignoring case) shows the same chip, with the first `Q<n>` named. Neither: no chip; `superseded by Q<n>` in the middle of a sentence is not a tag.
- **AC41** `[test]` Build tab: text before the first `##` shows first, as written. Then every `## Round <n>` section (a heading that starts with `Round <n>`, so `## Round 2 (retrial …)` counts) ordered by `<n>`, highest first, whatever their order in the file; then the other `##` sections in file order. Only the first section of that sequence starts open. Inside a round, a `###` whose title starts with `What changed` starts open and every other `###` starts folded.
- **AC42** `[test]` Evidence tab: the same ordering and the same "only the first section starts open" as AC41, and every `###` starts folded. Text before the first `##` (the new format's lead, or #258's unheaded round-1 matrix) shows first, as written.
- **AC43** `[test]` Trials tab: one card per trial file, highest number first, with no table of contents. A card shows `Trial <n>`; a `<tier> tier` chip (the tier in lower case) when the tier is known; a red `<k> blocking` chip, or a green `no blocking charges` chip when the count is 0, or an amber `in progress` chip and no verdict line while the trial has no verdict yet (AC45); a `latest` chip on the first card; the verdict line. The first card then lists its charges as rows of id, title and a ruling chip (`guilty` red; `acquitted`, `dismissed`, `withdrawn` green; any other ruling amber); a later card shows one line, `<k> charges: <ids of the guilty ones, comma-separated> guilty`, or `<k> charges: none guilty`; a trial with no charge shows neither. Then a folded `Full record` with its reading time (AC36's formula, without the minimum), inside which every `##` section whose heading contains `verdict` (ignoring case) comes first and starts open, and every other `##` and every `###` starts folded.
- **AC44** `[test]` A trial's status, new format: tier is frontmatter `tier`; the blocking count is the length of frontmatter `blocking`; the charges are the entries of frontmatter `charges` (id and ruling), in the order written; the verdict line is the first paragraph of `## Verdict` when that is the file's first `##`. Frontmatter wins over the record's prose when both are present.
- **AC45** `[test]` A trial's status, old pack (each field on its own, when its frontmatter field is absent). An `<id>` here and in AC46 is a run of letters, digits and `-` with no space. Tier: the first `Tier` followed by `low`, `medium` or `high` in the record, ignoring case, with nothing between them but an optional `:`, spaces and `*`. Verdict line: all the text under the last `#` or `##` heading containing `verdict` (ignoring case), up to the next `#` or `##`. Charges: every `###` heading of the form `<id>: <ruling>` whose ruling starts with `guilty`, `acquitted`, `unproven`, `escalated`, `dismissed` or `withdrawn` (ignoring case), one per id; when an id has several, the last one in the file wins. Blocking count: 0 when the verdict line contains `no blocking`; otherwise, when the verdict line contains `Blocking:`, the number of distinct charge ids between it and the next `.` or `;`, where a charge id is an `<id>` that has a `###` or `####` heading `<id>: …` in one of the job's trial files (so `AC14` in `Blocking: X3 (guilty correctness, AC14)` is not counted); otherwise the number of guilty charges. A trial has no verdict yet when it has neither a frontmatter `blocking` list nor a `#` or `##` heading containing `verdict`: its blocking count is unknown, not 0 (AC32, AC43).
- **AC46** `[test]` A charge's title is taken from the first `###` or `####` heading `<id>: <title>`, searching the job's trial files from the lowest number up, whose title does not start with a ruling word of AC45, with a leading `(…):` removed. A charge with no such heading shows an empty title.
- **AC47** `[test]` Every other file tab (Context, Design, Research, Prototype, unknown files) starts with every `##` and `###` open. Research keeps today's layout: one section per file, named after the file.
- **AC48** `[screenshot]` A tab whose file has more than two `##` headings shows a sticky table of contents listing them in displayed order, with `Open all` and `Fold all` buttons under it; choosing an entry unfolds whatever is around it and scrolls to it. With two or fewer there is no table of contents and no buttons, and the content takes the full width.
- **AC49** `[test]` A `#` heading that is the first thing in a file after its frontmatter is not shown. Any other `#` heading is shown as a small upper-case label, not as a title.
- **AC50** `[test]` Chips: check tags (`[test]`, `[reading]`, `[screenshot]`, `[after apply]`) become chips outside code, as today. In table cells and in `###` and `####` headings, the whole words `pass`, `passed`, `fail`, `failed`, `guilty`, `acquitted` and `waiting` (ignoring case, outside code) become chips: green for pass and acquitted, red for fail and guilty, amber for waiting.
- **AC51** `[screenshot]` Reading: a tab's content fills the sheet's width with no narrower text column; body text is 15px with 1.72 line height; `##` headings are 17px with a rule above; inline code is smaller than body text; tables are compact (13px). The Spec, Questions, Trials and Build tabs and the Overview match `exhibits/sheet-*.png` in layout, in dark and light.

Events and the Timeline

- **AC52** `[test]` `parseEvents` accepts `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>` and `YYYY-MM-DD HH:MM <actor>: <text>`. The first gives the stage (the word inside the brackets, letters, digits and `-`), the second gives `stage: null`; time, actor and text are the same fields as today, and the text never includes the bracketed stage. Any other line is skipped. One test covers both forms in one file.
- **AC53** `[test]` A job whose `events.md` uses the stage-tagged form shows its last event on its row, its last five in *Latest* and all of them in the Timeline tab. The Timeline tab keeps today's layout.

Old packs, new packs and bad input

- **AC54** `[test]` The pack view of each pack in `docs/factory/` on this branch's base (#258, #401, #402, #403, #404, #405) is produced without an error, has a tab for every file with content, and has a non-empty *The problem* block. Pinned against the approved screenshots: #405's latest trial has a blocking count of 0 and the charges `C20` and `C30`, both `guilty`, with their titles; #405's `trial-1.md` has a blocking count of 2; #401's `trial-2.md` has a blocking count of 1; #403's `Q1` carries `superseded · Q7` and its `Q13` carries no chip; #258's Build tab orders its rounds 4, 3, 2, 1 with only Round 4 open.
- **AC55** `[reading]` The diff changes no file under `docs/factory/` outside `docs/factory/421-dashboard-job-list-and-a/`: `git diff --name-only $(git merge-base main HEAD)..HEAD -- docs/factory` lists only paths under that folder.
- **AC56** `[test]` A fixture pack written wholly in the new format (every file of AC62 to AC70) is committed under `factory/dashboard/fixtures/`, and tests on it check each value the dashboard reads from a new field: the *Summary* and *What changes* blocks, `proved` and `failing`, `tier`, `blocking`, `charges`, the verdict line, the answer preview, the superseded chip from the heading, the newest-first rounds and the stage of its events.
- **AC57** `[test]` A frontmatter field of the wrong type (`blocking: yes`, `charges: [C1]`, `failing: AC7`, `proved: soon`, `tier: 3`, a `tier` that is not `low`, `medium` or `high`) and a frontmatter block that is not valid YAML both count as absent: the view is still produced and the field's old-pack rule applies.
- **AC58** `[test]` Pack text never reaches the page as markup. A pack with `<script>` and `<img onerror=…>` in a question title, an answer, a `## Summary` line, a verdict paragraph, a charge title, an event's text and a frontmatter value gives a pack view in which no field the contract (AC60) marks as HTML holds a raw `<script` or `<img`. The contract marks every pack-derived field as either HTML (rendered by markdown-it with raw HTML off, or escaped by the renderer) or plain text; the Svelte side uses `{@html}` only on the HTML fields and shows the text fields as text.

The renderer module (#414)

- **AC59** `[test]` The pack view renderer is a module of its own in `factory/dashboard/`, beside `server.mjs`. `server.mjs` imports it, no longer imports `markdown-it` and holds no pack-rendering code; the tests import the pack view from the new module.
- **AC60** `[reading]` One place states the contract between the renderer and the Svelte side: how a fold is marked, how a tab's content is scoped, the id scheme for headings and folds, the chip markup, and the shape of the `/api/jobs/<id>/view` response (tabs, Overview values). The renderer module and every Svelte file that depends on that markup or shape name that place; no other file restates it.
- **AC61** `[test]` `pnpm --dir factory/dashboard test`, `pnpm --dir factory/dashboard check` and `pnpm --dir factory/dashboard build` pass.

The pack format in `format.md`

- **AC62** `[reading]` `.claude/skills/factory/format.md` defines `spec.md` as its frontmatter (unchanged) and these `##` sections in this order: `Summary` (at most five lines: what changes, what stays out, the risk tier, how many criteria and how they are checked); `Problem`; `What changes` (what someone can observe once the job is done, with a link to `design.md` for how); `Must never happen` (the guarantees the trial checks first, each linked to its criteria and the questions behind it); `Acceptance criteria`; `Out of scope`; `Risk` (the rows of `risk.md` the change touches and the tier).
- **AC63** `[reading]` `format.md` defines *Acceptance criteria* as one table per group, each group under a `###` heading, with the columns `| AC | Check | Criterion |`. *Check* is one of `[test]`, `[reading]`, `[screenshot]`, `[after apply]`. Ids are `AC1`, `AC2`… across the whole spec. The criterion text is complete; nothing is shortened.
- **AC64** `[reading]` `format.md` lists `design.md` (written by factory-spec, checked by factory-enrich): how the builder carries out the spec, that is its outputs, rules, order of steps and scripts.
- **AC65** `[reading]` `format.md` says `context.md` has a `## Glossary` section holding the words the job uses, and that `spec.md` links there instead of defining words inline.
- **AC66** `[reading]` `format.md` defines `questions.md` as `## Open` then `## Answered`, each entry `### Q<n>: <title>`; an answered entry's first paragraph is `**Answer:** <answer> (user)` or `**Answer:** <answer> (enrich)`, and the reasoning and options come after it; an entry a later answer replaces gets ` [superseded by Q<n>]` at the end of its heading.
- **AC67** `[reading]` `format.md` says `build.md` and `verify.md` hold every round under `## Round <n>`, round 1 included, the newest round first in the file; and that a build round has the `###` entries `What changed`, `Oath`, `Gate` and `Left running`.
- **AC68** `[reading]` `format.md` defines `verify.md`: frontmatter `proved: <n>/<m>` (acceptance criteria proved as of the newest round / the spec's criteria, the same value as `state.md` `verify`; never a count of table rows, since a retrial's matrix may group or split criteria) and `failing: [<ids of the criteria whose result is fail as of the newest round>]` (`[]` when none); then, before the first `##`, the line `<n>/<m> proved` followed by the failing rows; then the rounds, each with its acceptance matrix and, below it, its manual checklists.
- **AC69** `[reading]` `format.md` defines `trial-<n>.md`: frontmatter `tier: low | medium | high`, `blocking: [<ids of the blocking charges>]` (`[]` when none) and `charges: { <id>: <ruling> }` with one entry per charge ruled and the ruling one of `guilty`, `unproven`, `acquitted`, `escalated`; the first `##` section is `Verdict`, whose first paragraph gives the tier and the blocking charge ids or `No blocking charges`, followed by one line per blocking charge; testimony, charges, rebuttals and rulings come after it. It also says these three fields keep their names and shapes when #409 moves them to `trial-<n>/rulings.md`.
- **AC70** `[reading]` `format.md` defines the event line as `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>`, with `<stage>` one of `spec`, `enrich`, `build`, `trial`, `pr`, `apply`: the job's `state.md` `stage` when the line is written, with `review` written as `trial`, and `apply` for the lines of an approved apply step (Q12). It says lines without a stage (older packs) are still read.
- **AC71** `[reading]` `format.md` states these writing rules: a file has one `#` heading or none, and a file written in pieces uses `##` for each piece; a file that is mostly a table opens with a lead above the table, giving the counts and the items that need the owner; every file puts its answer first.
- **AC72** `[reading]` `format.md` records the fold rule of AC38 to AC47 in place of "`##` is always shown, only `###` folds", says a new field is only ever added (the dashboard reads packs written before it, by the old-pack rules), and its *Columns* section speaks of the *Needs you* section of the list, with AC1's rule.

The writers follow it

- **AC73** `[reading]` `.claude/agents/factory-spec.md` tells the agent to write `spec.md` with AC62's sections and AC63's tables, `design.md` (AC64) and `context.md` with its Glossary (AC65), and points to `format.md` for the exact format instead of restating it. Its own event line carries the stage (`[spec]`).
- **AC74** `[reading]` `.claude/agents/factory-enrich.md` checks the new sections (its risk check names *Risk*, or *Expected risk* in a spec written before this change), checks `design.md`, and records its own answers and open questions in AC66's form. Its own event line carries the stage (`[enrich]`).
- **AC75** `[reading]` `.claude/agents/factory-builder.md` has the builder read `design.md`, write each round as `## Round <n>` above the earlier rounds with AC67's `###` entries, and write stage-tagged event lines.
- **AC76** `[reading]` `.claude/skills/factory/SKILL.md` has the foreman write event lines in AC70's form and tell each subagent to, record interview questions in AC66's form (adding the superseded tag when an answer replaces an earlier one), name `design.md` beside `spec.md` and `context.md` as what `factory-spec` writes (step 2), and read the spec's *Risk* section where it reads *Expected risk* today (*Expected risk* still, for a job whose spec was written before this change). `.claude/agents/factory-router.md`'s event line carries the stage too.
- **AC77** `[reading]` `.claude/skills/trial/SKILL.md`, factory mode: the record `trial-<n>.md` gets AC69's frontmatter and its `## Verdict` as the first section once the verdict is known, uses `##` for each piece with no second `#`, and its event example is in AC70's form. The values of `charges` are the ruling words of `.claude/skills/trial/judge.md`; that file changes only if it must to keep them the same words.
- **AC78** `[reading]` `.claude/skills/trial/prosecutors/evidence.md`, *Verify*: `verify.md` is written in AC68's form, each round under `## Round <n>` above the earlier ones with the frontmatter and lead rewritten for the newest round; and the spec's *Check* tag names the proof to look for (`[test]` a test that bites, `[screenshot]` an exhibit, `[reading]` the file and lines read, `[after apply]` a `waiting` row until apply has run). A spec without tags is verified as today.

## Out of scope

- Rewriting any pack already in `docs/factory/` (Q11), this job's own pack included: it stays in the format it was started in.
- Trial rounds as folders, `rulings.md`, the charges script and showing a round folder in the pack view: #409. This job only keeps the three field names stable for it (AC69) (Q8).
- The Timeline tab's layout: the per-day table and the graphical timeline belong to #406. Stage tags are parsed and carried (AC52), not drawn.
- Search across the job (#407) and an Analytics tab (#411).
- Any summary the dashboard writes itself: the Overview shows only what the pack says (Q7).
- Keyboard resizing of the sheet, and any other list or sheet feature the prototype doesn't show.
- App code, `README.md` (it has no dashboard section) and the app's gate checks: the builder runs the dashboard's three commands (AC61) and says in `build.md` that the app checks are skipped and why (Q9).
- By-hand `/trial` records under `.scratch/trials/`: their layout is unchanged, except that `verify.md` follows the one *Verify* brief.

## Expected risk

No row of `.claude/skills/trial/risk.md` above Low matches. The diff stays in `factory/dashboard/` (a local dev tool) and in the factory's and the trial skill's markdown: no stored app data, no Tauri IPC, no app store, no `extension/`. The *Shared frontend state* row names the app's `src/lib/`, not the dashboard's. What the dashboard remembers (density, folds, sheet width) is in the browser's own storage, not in anything Myna stores.

Tier: **low**. The diff touches `.svelte` files, so the panel adds **ui** and **ux**. Security hunts the general list only, chiefly pack text reaching `{@html}` and the Overview (AC58) and the `issue` link (AC20). The pack format is a contract old packs must survive: `format.md`'s add-only rule stands in for *Compatibility* here, and AC54, AC55 and AC57 are its checks.
