# Pack reading: what matters first, the rest one click away

PROTOTYPE notes, throwaway. Prototype: `/tmp/dash-proto2/index.html` (rebuild: `node /tmp/dash-proto2/build.mjs`).

## What the current packs get wrong

Measured on the five packs in `docs/factory/` (3k to 42k words each):

| Problem | Example |
|---|---|
| The answer is at the bottom | Trial 403's verdict is at line 257 of 260, after testimony, charges, evidence and rebuttals |
| The answer comes after the discussion | In `questions.md`, `Answer:` follows the options and the recommendation; Q7 in 403 runs 30 lines before it |
| Superseded answers look current | 403's Q1, Q3, Q4, Q5 read as decisions; "Superseded by Q7" is a line under the answer |
| Oldest round first | `build.md` and `verify.md` add rounds at the end, so the round that counts is the last thing on the page |
| No summary of the spec | Problem is 2-4 sentences, then 50 lines of Behaviour before any criterion |
| Every file repeats its title | frontmatter `title:` plus `# Title`; trials paste sub-documents with their own `#` (`# Rulings, trial 403…`) |
| Words defined inline in Behaviour | "The words used here: a **boundary** is…" sits in the spec, while `context.md` has a Glossary section |
| Size | 258's `migration.md` is 11.7k words, its trial-1 9.6k: nobody reads that, and both are shown at full length |

## Part 1: dashboard (in the prototype)

1. **List, not board.** Sections like Jira's: *Needs you* (red, always first), *In progress*, *Done* (folded by default, the fold is remembered). One row per job: id, title, the thing it needs from you or its last event, a 5-step stage bar, risk, `verify`, age.
2. **Overview is the first tab.** Four blocks only:
   - what it needs from you, with the command and a Copy button (only while `waiting`)
   - *The problem* (spec Problem)
   - *What changes* (Behaviour's `###` headings, each a link into the Spec tab)
   - *Where it stands*: evidence `n/m` with the failing rows, the latest trial's verdict line, open questions. Each box opens its tab.
   Then *Read more* (one card per tab, one line on what's in it and its reading time) and the last 5 events.
3. **Tabs in reading order**: Overview, Spec, Questions, Evidence, Trials, Build | Context, Design, Research, Migration…, Timeline. A count on a tab only when it matters (open questions in red, `23/23`, `r2`).
4. **Fold rules per file, not one rule for all.** Whatever answers "what is it and is it done" is open; history is folded with a one-line preview.
   - Spec: Problem and Behaviour open; Acceptance criteria, Out of scope and Expected risk folded with a count.
   - Questions: Open questions open. Answered ones are folded, but the **answer** shows in the folded row, with a `superseded · Q7` tag.
   - Build and Evidence: newest round first and open; older rounds folded.
   - Trials: one card per trial, newest first: tier, blocking count, verdict line, charges table (id, title, ruling). The full record is one fold away.
5. **Typography**: a 720px text column, 15px/1.72 body, 17px section headings with a rule above them, smaller inline code, compact tables, pass/fail/guilty/acquitted as coloured pills, a duplicate `#` title dropped and a pasted `#` shown as a small label.

The prototype pulls all of this out of today's text with guesses (first paragraph of Problem, the last "Verdict" heading, the `Answer:` paragraph). Part 2 makes each guess an exact lookup.

## Part 2: how the packs are written

Changes to `.claude/skills/factory/format.md`, the factory agents and the trial skill. Ranked by what they buy for the least change.

1. **The answer comes first, in every file.** Each file starts with a short lead under the frontmatter, before any `##`:
   - `spec.md`: `## In short`: 2-3 sentences on what the user gets, then up to 5 bullets of what changes. (The Problem stays.)
   - `trial-<n>.md`: `## Verdict` moves to the top: tier, blocking charges, one line each. Testimony, charges and rebuttals follow.
   - `verify.md`: a first line `23/23 proved` and, if any, the rows that fail, then the matrix.
   - `build.md`: the newest round first (insert, don't append), or a `## Now` line at the top with the round and the gate result.
2. **Questions put the answer first.** `### Q7: title`, then `**Answer:** … (user)` as the first paragraph, then *Why* / the options. A superseded question gets `**Superseded by Q7.**` as its first line, and its old answer moves under it. Cheaper still: a tag in the heading (`### Q1: … [superseded by Q7]`), so the dashboard can show it without reading the body.
3. **Machine-readable status in frontmatter**, so the dashboard doesn't parse prose:
   - `trial-<n>.md`: `tier: low`, `blocking: [C1, C2]`, `charges: { C1: guilty, C3: acquitted }`
   - `verify.md`: `proved: 23/23`, `failing: [AC7]`
   - (`state.md` already holds `verify`; it can stay the source for the list.)
   Add-only, so old packs still load (the dashboard falls back to the prose guesses).
4. **One `#` per file, or none.** The title is in the frontmatter or the tab name. A trial written in pieces uses `##` for each piece (`## Rulings`), never `#`.
5. **Words live in `context.md` › Glossary.** Behaviour uses them; the spec doesn't define them inline. The Overview can then show "words this job uses" on demand.
6. **Size limits the agents can follow.** Spec Behaviour: one `###` per user-visible change, each at most ~8 numbered steps. Acceptance criteria: one line each, grouped by area under `###` (403 already does this). Trial testimony and evidence are records, not reading: fine to be long, as long as the verdict is first.
7. **Big generated tables go in their own file.** 258's `migration.md` is data. Give it a lead (row counts per action, the *Calls for the owner* list) and leave the table below it, folded.

## Not done / open

- Backlog drawer, notifications, live updates: not rebuilt; they'd stay as they are.
- Jobs 900 and 901 are made up to fill the Needs you and In progress sections (900 uses the proto-396 pack).
- Whether *What changes* should come from Behaviour's `###` headings (today) or from a new `## In short` (proposal 1): the second is better, but needs every new spec to have it.
