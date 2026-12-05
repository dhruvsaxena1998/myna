---
tier: low
blocking: []
charges:
  C1: guilty
  C2: unproven
---
## Verdict

Low tier. No blocking charges. C1 (quality) is guilty and C2 (quality) unproven; neither blocks at low tier. Both are cheap, so they go to a short build round 2.

## Tier

Low. No row of `risk.md` matches: the diff changes the factory's skill, agent definitions, format and tracker files, `AGENTS.md`, ADR 0004, three wiki pages, and the dashboard's pack parser (`factory/dashboard/pack.mjs`) and its tests. No Rust, Svelte, stored data, command or extension code.

Panel: architecture, security, evidence (roster, low), and standards (`CODE_STANDARDS.md` has rules; none of their `paths` match this diff). Precedents whose paths match: P3 (`factory/dashboard/**`), P4 (`**`).

## Testimony

Author: the oath in `build.md` Round 1.

Fresh witness (sonnet), from the diff, the issue and the spec only; it ran nothing:

1. Architecture: a prompt and doc change plus one renderer change. `format.md` defines the `**Blocking:**` line, `**Taken for the build:**`, `### Defaults taken` and `blocking_questions`. `factory-spec` and `factory-enrich` write and check labels; enrich has the `cycle <n> of <max_rounds>` brief and the last-cycle `Cut scope: …?` question; `factory-builder` takes each non-blocking entry's recommended option. `SKILL.md` holds the flow: recounts, the cap and its two ways on, the PR body's `Defaults taken`, the approve wait at any tier. `pack.mjs`: `bold()` takes a label; an open entry whose first paragraph is `**Blocking:** yes` gets a red `blocking` chip.
2. Why: labels are plain text in existing files, so the format only adds; the owner doesn't confirm each label; the cap never builds.
3. Assumptions: agents label correctly (a mislabelled scope question gets a default, seen only in the PR; the approve wait is the backstop); the foreman counts correctly from markdown, so a miscount could start a build with a blocking question open; each non-blocking entry names one recommended option; the chip needs exactly `**Blocking:** yes`.
4. Races and failure: none in code. A crash after a cut is approved but before its issue link is written has no resume rule, and a retry could create a duplicate issue (the tracker row has no marker). When the owner moves a question to blocking after its default was taken, the stale `Taken for the build` line and the route back to build aren't specified.
5. Proof: ran nothing; expects the dashboard tests (AC45-AC48) to pass and the reading rows to be greps.
6. Blast radius: every later factory job; low-risk jobs with defaults no longer merge themselves; the `bold()` change also touches the `**Answer:**` chip detection.
7. Not tested: whether agents follow the new text; partial failure of a cut; moving a question to blocking after its default was taken; the wiki and `CONTRACT.md` wording.

## Leads

| Oath question | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | L3: the foreman counts blocking questions by reading markdown; a miscount starts a build with a blocking question open (fresh). L4: a scope question mislabelled non-blocking is built with a default (fresh). The author names only the unbolded-label case, which counts as blocking. |
| 4 Races and failure | L1: a crash between approving a cut and writing its issue link has no resume rule, and a retry can file a duplicate `needs-triage` issue (fresh; author says none). L2: moving a question to blocking after its default was taken leaves a stale `**Taken for the build:**` line and no stated route back to build (fresh). |
| 5 Proof | agree |
| 6 Blast radius | L5: the `bold()` change also drives the `**Answer:**` chip; a regression there would hide answers (fresh). |
| 7 Not tested | L6: no test runs the agent and skill text (both); nobody looked at the chip in a browser (author). |

## Charges

Phase zero: Evidence (sonnet) proved 53/53 in `verify.md`; each `[test]` row bitten (AC46's no-label case only partly). Phase one: architecture, security and standards (sonnet). Security and standards filed no charges. No experiments requested, so no phase two.

### C1: Approving a cut has no resume rule, so a retry can file a second `needs-triage` issue
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md ("The owner approves the cut" bullet, step 3); .claude/skills/factory/trackers/github.md (*Cut scope* row)
- evidence: the foreman creates the issue first and records `**Answer:** Approved. <link>` afterwards. A session that dies between the two leaves the entry open, and the next run creates the issue again. The body already starts `Cut from #<n>`, but nothing tells the foreman to search for it first.
- experiment: none
- spec-change: no

### C2: Moving a question to blocking after its default was taken leaves a stale `Taken for the build` line and no route back to build
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md ("Moved to blocking" bullet); .claude/skills/factory/format.md (*The blocking label*)
- evidence: the bullet only rewrites the label and recounts; the `**Taken for the build:**` line stays. The recounts stop the job, but nothing says how a blocking entry already built on is handled. Foreman check: no AC pins the line staying after a move (AC35 and AC47 only define and render it).
- experiment: none
- spec-change: no

Leads: L1 → C1; L2 → C2. L3 no charge: the foreman recounts at four points and an unlabelled entry counts as blocking, the design `design.md` sets. L4 no charge: the owner chose not to confirm labels, with the PR's `Defaults taken` list and the approve wait as the backstop (P4). L5 no charge: `bold()` still returns a truthy index on a match and `#423 AC5` covers the `**Answer:**` path; security confirmed markdown-it runs with `html: false` and the chip is fixed text. L6 no charge: agent text has no unit test; AC45-AC48 test the chip's HTML. P3, P4: no charge.

## Rebuttal

No rebuttal for C1 or C2: the builder has not seen them, and the fresh witness named both as gaps itself.

## Ruling

By the judge agent (opus), verbatim.

C1: guilty
- why: SKILL.md:178 creates the `needs-triage` issue first and only then records `**Answer:** Approved. <link>`. Neither that line nor github.md:15 (*Cut scope*) says to look for an existing `Cut from #<n>` issue before creating one. So if a session dies between the two steps, the entry is still open and nothing is committed. On `/factory <id>` the cap path runs again and files a second issue.
- next: in the *Cut scope* row or the SKILL.md:178 bullet, before `gh issue create`, search for an open issue whose body starts `Cut from #<n>` in the same milestone. If one exists, record its link and create nothing. It's a quality charge, so fix it if cheap.

C2: unproven
- why: the cited lines hold. SKILL.md:80 only rewrites the label and recounts, and format.md:125 leaves the `**Taken for the build:**` line in place. But the line is still a true record of what was built. The recounts at SKILL.md:189 and :216 stop the builder and the PR while the count is above 0. No evidence shows a concrete wrong outcome.
- next: experiment. Take a job past build, for example at `waiting: approve`, with a `Taken for the build` entry. The owner moves it to blocking, then answers with a different option. Trace SKILL.md to check that the foreman updates spec.md and starts a build round on the new answer. SKILL.md:183 covers answers only before the first build round. If no route exists, add one line for answering a moved entry after build, and say whether the `Taken for the build` line stays or goes.

Blocking: none. Both charges are class quality, which never blocks.

Coordinator note: no architecture debt to file; no precedent proposed.
