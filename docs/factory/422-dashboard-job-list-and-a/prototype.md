# Prototype: job list and a reading-first job sheet

Copied from #421's pack (branch `factory/421-dashboard-job-list-and-a`), where the prototype was made and approved. #422 builds it on today's packs; where this file and `spec.md` differ, `spec.md` holds.

**Question:** what should the dashboard look like when its job is to get the owner to read a spec and understand the tech, without facing ten pages at once?

**Answer (owner, 2026-12-03):** keep today's sheet with tabs and the markdown view, but replace the board with a list, open each job on an Overview, and fold everything else behind its own tab or section. The owner approved the second prototype after three rounds of changes.

Source: branch [`prototype/421-dashboard-reading`](https://github.com/dhruvsaxena1998/myna/tree/prototype/421-dashboard-reading) (throwaway, never merged). It renders the real packs and `state.md` files; jobs 900 and 901 in the screenshots are made-up samples to fill the *Needs you* and *In progress* sections.

## How we got here

1. **First round: three different layouts, all rejected.** A long-form reader (the whole pack as one document), a summary-first brief (cards for criteria, glossary, files touched), and a split view (spec beside its questions). The owner: none of them; keep what exists, make it a list, polish the reading, and show less at once.
2. **Second round: approved with changes.** List with sections, Overview first, fold rules per file.
3. **Changes asked for:** list densities like Jira's backlog (Compact, Comfortable, Relaxed); the sheet's content fills its width instead of stopping at a text column; the sheet is resizable.

## What was decided

### Job list

- Sections, in order: *Needs you* (red heading), *In progress*, *Done*. *Done* starts folded; folding any section is remembered. *Needs you* is hidden when empty.
- One row per job: `#id`, title, a second line (what it needs from the owner in red, or the last event as `actor: text`), a 5-step stage bar (spec, enrich, build, review, pr) with the stage name (`merged` when done, `build · r2` in build), risk chip, `verify`, age since `stage_since`.
- Densities, remembered: **Compact** one line per row, the ask stays beside the title in red, the last event is hidden; **Comfortable** the two lines above; **Relaxed** more spacing, the last event wraps, and a third line of chips (PR, round, open questions, spec and builder models).
- Header: counts (need you, in progress, done), filter, density switch, Backlog, theme.

### Job sheet

- Opens over the list from the right, wider than today (up to 1440px). Drag its left edge to resize (520px up to the window minus 48px); the width is remembered; double-click the edge to reset.
- Tabs, in this order: **Overview**, Spec, Questions (red count of open ones), Evidence (`verify`), Trials (count), Build (round), then a divider, then Context, Design, Research, Prototype and any other file, then Timeline.
- **Overview**, two columns when the sheet is wide, one when narrow:
  - a banner while the job waits on the owner: one sentence per `waiting` value and the command to run (`/factory approve <id>`, otherwise `/factory <id>`), with a Copy button; for `questions` it lists the open ones (#391);
  - left: *The problem* (spec Problem), *What changes* (spec Behaviour's `###` headings, each linking into the Spec tab), *Latest* (the last 5 events, and a link to the Timeline);
  - right: *Where it stands*: Evidence (`n/m` and the failing rows), Latest trial (blocking count or "clear", and the verdict line), Questions (open count or "all answered"); each opens its tab. Then *Read more*: one card per tab with a one-line description and its reading time.
- **Fold rules per file:**
  - Spec: Problem and Behaviour open; Acceptance criteria, Out of scope and Expected risk folded with an item count.
  - Questions: open questions open. Answered ones folded, with their `Answer:` shown in the folded row and a `superseded · Q7` tag when the text says so. An empty *Open* section shows "None".
  - Build and Evidence: rounds newest first; the newest open, older ones folded. In a build round, *What changed* is open and *Oath* and *Gate* are folded with a one-line preview.
  - Trials: one card per trial, newest first: tier, blocking count (or "no blocking charges"), the verdict line; for the newest trial a table of charges (id, title, ruling). Charge titles are looked up across all the job's trials. The full record is folded.
  - Other files: everything open.
  - A folded section shows a one-line preview of its first paragraph, hidden once it's open.
- **Reading:** content fills the sheet's width; a sticky table of contents of the `##` headings when there are more than two, with Open all and Fold all; body 15px with 1.72 line height; section headings 17px with a rule above; inline code at a smaller size; compact tables; pass, fail, guilty, acquitted and waiting as coloured chips; the file's first `#` title dropped, and any later `#` shown as a small label.

### What the prototype guessed, and #408 makes exact

The Overview pulls its blocks from today's prose: the Problem section, Behaviour's `###` headings, the last *Verdict* heading of a trial, the `Answer:` paragraph of a question, "Superseded by Qn" in its text, and the last table of `verify.md`. The verdict guess got one job wrong (a trial whose guilty charges were not blocking), so the blocking count is taken from the verdict line. #408 adds fields that replace each guess; reading them is #423. #422 ships the guesses, tightened by #421's enrich (its Q17, Q18) into `spec.md` AC40 and AC45.

## Exhibits

`exhibits/<view>-<state>-<theme>.png`, dark and light:

| View | Files |
|---|---|
| List, each density | `list-compact-*`, `list-comfortable-*`, `list-relaxed-*` |
| Overview with the banner (sample job) | `sheet-overview-needs-you-*` |
| Overview, two columns | `sheet-overview-wide-*` |
| Spec, Questions, Trials, Build tabs | `sheet-spec-*`, `sheet-questions-*`, `sheet-trials-*`, `sheet-build-*` |
