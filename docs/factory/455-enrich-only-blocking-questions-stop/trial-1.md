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
