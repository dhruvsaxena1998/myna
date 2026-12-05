---
tier: low
blocking: [C2]
charges:
  C1: guilty
  C2: guilty
  A1: acquitted
---

## Verdict

Tier low. Blocking: C2.

- C2 (correctness, guilty): the `Why not` at `docs/wiki/product/stories/04-dictation.md:54` says a listen-only tap needs Input Monitoring, and its only link (commit e55013d) does not say so.

C1 (quality, guilty) does not block, but AC10 fails on it and the fix is cheap: three lines repeat a whole sentence of their source. A1 was acquitted as outside the spec's scope and filed as [#465](https://github.com/dhruvsaxena1998/myna/issues/465).

## Tier

Low. No row of `risk.md` matches: the diff changes only `docs/wiki/README.md`, the 18 pages in `docs/wiki/product/stories/` and the pack. Roster: architecture, security, evidence, and standards (`CODE_STANDARDS.md` has rules). No rule's `paths` matches a changed file (R1 to R9 cover `src/**` and `src-tauri/**`), so standards files no charges. Security hunts only the general list: neither *Agent sandbox* nor *Permissions & signing* matched. Precedent P4 (`paths: **`) applies; P2 is checked for bare `#NNN` meaning another repo.

## Testimony

**Author witness:** the oath in `build.md`, *Round 1*.

**Fresh witness** (from the diff, issue and spec; did not read `build.md`):

1. **Architecture:** docs only. `docs/wiki/README.md` *Page format*: the source rule now reads "a PR, an ADR, an issue or a commit". Each of the 18 pages swaps the not-filled marker for linked list items, `### Requirements` and `### Decisions`; *Plan (history)* and the lead are untouched except the `Tracked in GitHub:` line. Read by `/factory ask` and the trial's wiki check. No code, entry points or state.
2. **Why this approach:** the alternatives recorded in `questions.md` (issue/milestone links only, keeping the marker on unshipped pages, child jobs, every fix as a line, writing without checking code), turned down because most app work shipped as plain commits and a leftover marker would be false. Q8 and Q9 open, non-blocking.
3. **Assumptions:** the linked commit or PR is what shipped the behaviour (checked on a sample only); code on `main` still behaves as each line says (confirmed `Ctrl+Alt+KeyM` at `src-tauri/src/meeting.rs:20`, the process tap in `Tap.swift`, the 30 s stop countdown test at `src-tauri/src/calls.rs:375`, and no screenshot capture code, matching page 08); "no milestone" for 02, 08, 15 not rechecked on GitHub; a true statement linking an older commit would pass the format checks.
4. **Races & failure:** not applicable to docs; no stored data. The crash-keeps-audio and write-up-at-next-launch lines were not checked against code.
5. **Proof:** *Plan (history)* compare against `f358d0c`, `ok` on all 18; no `Not filled yet` left; all 134 distinct linked commits are ancestors of `origin/main`; every linked PR and issue exists; every milestone number and title matches the API; page 05 links milestones 9, 22 and 23 plus three more; 02, 06, 08 and 15 hold `None yet.` where expected; README diff is one line.
6. **Blast radius:** `/factory ask` and the wiki check now read filled pages; tracking lines link milestones; the README accepts commits.
7. **Not tested:** about 4 pages read in full and 6 code spot checks; the other 14 pages' lines unverified, and so is the match between each link's content and its claim; relative links and anchors (AC23); the style rules (one line per item, no copied sentences); decisions' why and why-not against their sources; the `design.md` scripts.

## Leads

| Oath | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | L1: both name the weak spot that a linked source may not support its line; the author adds generous related milestones (*Quality of life*, *Meeting notes settings overview*). |
| 4 | L2: the fresh witness flags crash-keeps-audio and write-up-at-next-launch as unchecked against code. |
| 5 | agree (both ran the `design.md` format checks or their equivalent; all clean). |
| 6 | agree |
| 7 | L3: pages 03, 04, 07, 09 to 14 and 16 to 18 were not read line by line by either witness. L4: the decisions the author marks weakest: page 09 (renames lost on writing up again, extended from PR #230), page 16 ("speaker names are sent") and page 18 ("technical labels") with a why from the plan only, page 04's why-not restating a local-ai note, page 15's "orange". L5: copied text and one-line-per-item style unchecked. |

## Charges

Phase one: architecture filed A1; security filed no charges; standards had no rule to apply. Phase zero (Evidence) filed C1 and C2. Phase two did not run: no prosecutor asked for an experiment.

Leads: L1 (milestones) checked by architecture, no charge (page 06's link is backed by page 07). L2 (crash keeps audio) checked by Evidence against code, no charge. L3 covered by Evidence's per-page checks, no wrong line found. L4 produced C2; the other weak decisions held against their sources. L5 produced C1.

### C1: Five list items repeat their source's wording almost word for word (AC10)
- prosecutor: evidence
- class: quality
- where: docs/wiki/product/stories/10-ai-providers.md:39; 04-dictation.md:40; 04-dictation.md:59; 15-branding.md:22; 10-ai-providers.md:42
- evidence: 7-word runs of each new line matched against its linked sources. 10:39 "it can't run the macOS CLI or reach the sign-in, so Myna would have to install each CLI and keep long-lived tokens" against ADR 0003 "can't run the user's macOS CLI or reach the Keychain sign-in, so Myna would have to install each CLI and store long-lived tokens". 04:40 "A missed filler word is acceptable, a deleted meant word is not." against issue 372 "a missed filler is acceptable, a deleted meant word is not." 04:59 "an older build reads the first key and loses only the second" against commit 8107236 "an older build reads the first key and loses only the extra one". 15:22 "a coloured icon can't be a template" against PR 226 "A coloured icon can't be a template". 10:42 "an FTS5 table kept current by triggers" against PR 253, the same words.
- experiment: none

### C2: A `Why not` that none of the item's links records (AC17)
- prosecutor: evidence
- class: correctness
- where: docs/wiki/product/stories/04-dictation.md:54
- evidence: The line says "Why not a listen-only tap: it needs Input Monitoring, one more permission." Its only link is commit e55013d, which says only "The tap is not listen-only, so its permission is Accessibility, which voice typing already asks for." Input Monitoring appears only in the code comment at `src-tauri/src/fnkey.rs:3`, which the item does not link. The statement is true, but the link does not support it.
- experiment: none

### A1: Root README.md says meeting notes are "planned and not built" while the filled pages record them as shipped
- prosecutor: architecture
- class: architecture-debt
- where: README.md:5, README.md:23-31 (against docs/wiki/product/stories/05-meeting-capture.md:12, 06, 09, 11, 16 and 17)
- evidence: README.md:5 says "Meeting notes are planned and not built." Its "## Planned" section lists meeting recording, speakers and transcripts, folders, summary and cleanup, and chat as "Not built yet". The filled pages list each of these under "How it works today", with commit and PR links (05:12, PR #151). The pages and the root README disagree about what ships.
- experiment: none
- precedent: P4 in part: spec.md and AC23 put the root `README.md` out of this job's scope.

## Rebuttal

- **C1:** no rebuttal. The builder's oath (`build.md`, *Round 1*, item 7) does not address copied wording.
- **C2:** no rebuttal with evidence. The builder's oath names page 04's why-not on shortcuts as resting on a local-ai note, but the item links neither that note nor `fnkey.rs`.
- **A1:** no rebuttal needed on scope: `spec.md` *Out of scope* and AC23 keep the diff to the 18 pages, `docs/wiki/README.md` and the pack. The README text was checked by the coordinator: `README.md:5` reads "Voice typing works today. Meeting notes are planned and not built." (last changed in b995274), and page 05's lines say meeting notes work when switched on in Settings.

## Ruling

Judge's rulings, verbatim:

C1: guilty (class quality): Three lines repeat a whole sentence of their source with only one or two words changed, which breaks AC10's rule that no item repeats a sentence of its source:
- 10-ai-providers.md:39 copies ADR 0003:5.
- 04-dictation.md:40 copies issue 372.
- 04-dictation.md:59 copies commit 8107236.

The other two cited lines, 15-branding.md:22 and 10-ai-providers.md:42, share only short phrases with their sources. Next: reword the three sentence-length lines in the page's own words; the two short phrases are optional.

C2: guilty (class correctness): 04-dictation.md:54 says a listen-only tap needs Input Monitoring. Its only link, commit e55013d, never mentions Input Monitoring. Only `src-tauri/src/fnkey.rs:3` says it, and the item doesn't link that file, so the line breaks AC17. Next: link `src-tauri/src/fnkey.rs`, or another source that records this, from the item, or drop the why-not.

A1: acquitted (class architecture-debt): The mismatch is real. `README.md:5` still says "Meeting notes are planned and not built" while page 05 records them as shipped. But AC23 limits this diff to the 18 pages, `docs/wiki/README.md` and the pack. Fixing the README here would go against that scope criterion, so P4 acquits it as matching the spec. Next: none in this job.

Remarks: The README contradicts the shipped meeting-notes pages and needs a follow-up ticket outside this job. I did not open PR #226 or PR #253 to check the two short-phrase matches in C1. For those I relied on the charge's quotes.

**Architecture debt filed:** [#465](https://github.com/dhruvsaxena1998/myna/issues/465), Root README says meeting notes are not built (A1), `needs-triage`, milestone *Architecture follow-ups*.

**Precedents:** none applied by a guilty charge, none proposed. P4 acquitted A1.

## Retro

None. C1 is the only guilty `quality` charge, and the rule it applies is already written: `docs/wiki/README.md`, *Page format*, says a page doesn't copy or reword its source's text.
