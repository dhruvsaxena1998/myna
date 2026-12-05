---
tier: low
blocking: [C4]
charges:
  C1: acquitted
  C2: guilty
  C3: unproven
  C4: guilty
---
## Verdict

Tier low. Blocking: C4.

- C4 (correctness, guilty): `docs/wiki/factory/trial.md` on `main` is wrong about the panel, what blocks, when the job stops, and the retrial step number; the change touches no wiki page.

C2 (quality, guilty) and C3 (architecture-debt, unproven) don't block; both have a cheap fix in their ruling.

## Tier

Low. No row of `risk.md` matched. The diff is markdown under `.claude/`, `AGENTS.md`, `CODE_STANDARDS.md`, the pack, and one line in `factory/dashboard/src/lib/api.ts` (the dashboard's module, not the app's `src/lib/`, so *Shared frontend state* doesn't match). No `.svelte`, `src/routes/` or `extension/` file, so ui and ux are off. Roster: architecture, security, evidence. Security hunts only the general list: neither *Agent sandbox* nor *Permissions & signing* matched.

Target: `f52c952..8074957` (merge base with `main` to the branch head).

Precedents whose paths match: P3 (`factory/dashboard/**`), P4 (`**`).

## Testimony

### Author witness (`build.md` Round 1, *Oath*)


1. **Architecture:** no runtime data flow changes. The trial skill (`.claude/skills/trial/SKILL.md`) gains a prosecutor (`prosecutors/standards.md`), which `risk.md` *Roster* adds to the panel. Its brief is built in step 4 from `CODE_STANDARDS.md` rules whose `paths` match the diff. Its charges go to the judge (`judge.md`) and are blocking by step 7. Step 8 writes `## Retro` into the trial record. The foreman (`.claude/skills/factory/SKILL.md`) reads `## Retro` after the merge (step 7.7) and in *Status of one job*, and writes kept rules into `CODE_STANDARDS.md` on `main`. The dashboard reads `state.md` `reviews.standards` through `CHIPS` in `factory/dashboard/src/lib/api.ts` and shows it in `JobRow.svelte`.
2. **Why this approach:** the design and Q1 to Q17 chose the alternatives (rules in the architecture prosecutor's brief, a local override file, a new `waiting` value). I followed `design.md`. My choices were wording only: I put the standards line in `risk.md` as its own sentence below the ui and ux line, and gave `judge.md` a bold *Standards charges* paragraph before *Output*.
3. **Assumptions:** that `design.md`'s step 7.7 numbering fits. Step 7 had six items, so the new one is item 7, and *Status of one job*'s new item pushed *Record* to 4. If another skill refers to "*Status of one job* item 3" by number, that reference is now wrong. I grepped `.claude/` and found no such reference. I also assumed `format.md` on `main` (four commits ahead, with #443's `## Wiki pages` paragraph) merges cleanly with my two additions, since they touch other lines. If it doesn't, the rebase conflicts.
4. **Races & failure:** no code runs, so nothing interleaves. A foreman that stops halfway through step 7.7 leaves some proposals at `pending`; *Status of one job* asks about them later. No stored app data changes, so an older Myna is unaffected.
5. **Proof:** `pnpm test` in `factory/dashboard/` gives `tests 80, pass 80`, as on the branch before the change (AC28). `pnpm check` in `factory/dashboard/` gives `0 ERRORS 0 WARNINGS`. `git diff $(git merge-base main HEAD) -- .claude/skills/factory/format.md | grep -c '^-[^-]'` prints `0` (AC27). Each `[reading]` criterion is the text of its file in the diff.
6. **Blast radius:** every `/trial` run, by hand or in the factory, now has one more prosecutor while `CODE_STANDARDS.md` has rules, and its records end with `## Retro`. Every factory job's step 7 and `/factory status` may now ask the user about proposals. The dashboard shows one more chip on every job row, `off` when `reviews` has no `standards` key. Every agent and session that reads `AGENTS.md` is told to follow `CODE_STANDARDS.md`.
7. **Not tested:** no trial has run with the new prosecutor yet. This job's own trial is the first. Nothing checks how the `std` chip renders beside the others, and no test names `CHIPS`. Against `main` itself, `git diff main -- format.md` shows `-` lines from #443 until the foreman rebases; I checked AC27 against the merge base.


### Fresh witness (from the code alone)

1. **Architecture:** almost all of the change is agent-facing text. New `CODE_STANDARDS.md` (R1-R9, each with severity, paths and why, and an empty `## Retired`). New `prosecutors/standards.md`. `risk.md` *Roster* adds standards to every panel while the file has a rule (the largest panel goes from 7 prosecutors and 9 agents to 8 and 10). `trial/SKILL.md`: step 4 filters rules by `paths` into the brief; the charge schema gains `standards` and a `rule:` line; step 7: a guilty `must` blocks, a `should` never blocks, an unproven `must` blocks at high tier; step 6 sends style patterns to the retro; new step 8 Retro (the record's last `##`); Retrial becomes step 9; in factory mode an escalated standards charge goes to the user. `judge.md` gets *Standards charges*. `factory/SKILL.md`: step 5 sets `waiting: spec-change` for an escalated standards charge; new step 7.7 asks about proposals after the merge; *Status of one job* gets a new item 3. `format.md` documents `## Retro` and `reviews.standards`. `factory-builder.md`, `AGENTS.md` and `precedents.md` point to the file. `api.ts` adds `["std","standards"]` to `CHIPS`. State lives only in markdown.
2. **Why this approach:** lints or tests can't enforce these rules (the lead says a rule moves to a tool once one can); a local override file is out of scope (AC8); a formatter is out of scope; `precedents.md` is capped at 25 and holds unenforced patterns. Doesn't know why `AGENTS.md` was rejected.
3. **Assumptions:** the prosecutor copies `rule:` and severity correctly, and nothing checks that they match the file. The coordinator matches the path globs by hand. The starter rules describe real practice (not checked). The foreman's "next unused id" comes from `origin/main`, but step 7 doesn't say to fetch first, so two jobs could get the same id. Retro is the last `##` because a retrial writes a new `trial-<n>.md`.
4. **Races & failure:** two jobs finishing close together can both keep "R10"; a rejected push or a rebase isn't covered. A foreman that dies in step 7.7 can leave a rule committed while the record says `pending`, and status asks again with no "already in `CODE_STANDARDS.md`" check. An escalated `must` sets `waiting: spec-change`, but nothing stops the merge if the builder skips the rule change. Older records have no `## Retro` and status skips them. Doesn't know whether an older dashboard ignores the `standards` key.
5. **Proof:** `pnpm test` in `factory/dashboard` with the same count as `main` (not run). `git diff` on `format.md` shows only additions. Reading `CODE_STANDARDS.md` against AC4-AC7. A real proof would be a trial on a diff that breaks a `must` rule (not run).
6. **Blast radius:** every later `/trial` and `/factory` run. The dashboard (one more chip, and the Retro shown folded). Anything that refers to the trial's step numbers: the old step 8 is now step 9, and this wasn't grepped. The builder reads one more file. A kept rule pushes a docs commit to `main` after a merge.
7. **Not tested:** dashboard tests, `pnpm check` and the gate (not run by the witness); no dry run of the standards prosecutor or of escalation; stale "step 8" references; whether R1-R9 match the code; how the dashboard parser handles `reviews.standards` and `## Retro`.

## Leads

- **Q1:** agree. The fresh witness also says the dashboard shows `## Retro` folded: L1 checks whether any code does that.
- **Q2:** agree.
- **Q3:** disagree. The author named only the step-numbering assumption. The fresh witness adds:
  - L2: the rule id for a kept proposal is read from `origin/main` with no fetch;
  - L3: severity and `rule:` are copied by hand, and nothing checks them against the file;
  - L4: R1-R9 may not match the repo's real practice.
- **Q4:** disagree. The author says nothing interleaves. The fresh witness raises:
  - L5: two jobs both keep R10;
  - L6: a crash in step 7.7 makes status ask again about a rule already kept;
  - L7: an escalated `must` rule change isn't enforced before the merge.
- **Q5:** agree.
- **Q6:** disagree. L8: the Retrial moved from step 8 to step 9, and the author grepped only for *Status of one job* item numbers, not for references to the trial's step numbers.
- **Q7:** L9 (author): no test names `CHIPS`, and the `std` chip's rendering is unchecked. L10 (fresh): the dashboard parser's handling of `reviews.standards` and `## Retro`.

## Charges

Phase zero (Evidence, *Verify*): 29/29 proved (`verify.md` Round 1). Weakly proved: AC8 (passes on reading the criterion as "not read or described as a feature"; the pack's own spec, design and questions name the file as out of scope) and AC28 (80/80 dashboard tests on the branch and on the merge base; no test names `CHIPS`). No manual rows.

Phase one: security filed no charges. Architecture filed C1 to C3. Phase two: Evidence filed C4.

### C1: The standards prosecutor joins every panel when CODE_STANDARDS.md has any rule, not when a rule matches the diff, so a docs-only or no-match diff spawns an agent whose brief says "no rule matches"
- prosecutor: architecture
- class: quality
- where: .claude/skills/trial/risk.md:39 (with .claude/skills/trial/SKILL.md step 4, "When no rule matches, its brief says so, and it returns no charges")
- evidence: risk.md says "Add standards to every panel, at every tier, when CODE_STANDARDS.md has at least one rule"; SKILL.md step 4 defines a no-match brief, so one agent per trial runs for nothing. Evidence (phase two): AC11 pins the condition word for word, "joins the panel at every tier when `CODE_STANDARDS.md` has at least one rule under `## Rules`" (spec.md:65).
- experiment: none
- precedent: P4

### C2: The keep-a-rule procedure is written in three places that can drift
- prosecutor: architecture
- class: quality
- where: .claude/skills/trial/SKILL.md step 8 ("Trial run by hand"); .claude/skills/factory/SKILL.md step 7.7 and *Status of one job* item 3
- evidence: each place restates how a rule is kept (next unused id, an ad-hoc docs commit to `main`, the `decision` values). The id rule appears in trial step 8 and factory 7.7 with different wording: factory adds "as they are on origin/main now", trial does not.
- experiment: none

### C3: Concurrent or crashed rule-keeping (L2, L5, L6) is unspecified, and the id source is stated inconsistently
- prosecutor: architecture
- class: architecture-debt
- where: .claude/skills/factory/SKILL.md step 7.7, bullets 1-2 and *Status of one job* item 3
- evidence: none yet. By reading: no step fetches before taking the id or before the push, so two jobs finishing close together can both pick R10; a foreman that dies between the push and the `decision` write is asked again, with no check for a rule already present.
- experiment: none

### C4: `docs/wiki/factory/trial.md` is now wrong about the panel and about which charges block and stop a job
- prosecutor: evidence
- class: correctness
- where: docs/wiki/factory/trial.md (*How it works today*: "Architecture, security and Evidence sit on every panel"; the step 7 line; "The job stops for the owner only on..."; the Requirements link "trial skill, step 8")
- evidence: the diff changes what `/trial` and the factory do and touches no `docs/wiki/` file (`AGENTS.md` *Shipping*). On `main` the page says: architecture, security and Evidence sit on every panel (`risk.md:39` now adds standards); only correctness, compatibility and security charges block (step 7 now blocks on a guilty `must` standards charge); the job stops only on spec-change or high-tier guilty security or compatibility (factory step 5 adds a stop for an escalated `must` standards charge); "a prosecutor never fixes" cites step 8 (now step 9). It also doesn't mention `CODE_STANDARDS.md`, the standards prosecutor, `## Retro` or factory step 7.7. `docs/wiki/factory/stages.md` may need a line on step 7.7.
- experiment: none

### Leads

- L1: no charge. `factory/dashboard/pack.mjs:112` (`trial: { h2: isVerdict, h3: () => false }`) shows `## Retro` as a folded section, linked from the nav.
- L2, L5, L6: C3.
- L3: no charge. A hand-copied `rule:` gets the same trust as every other schema field, and `judge.md` *Standards charges* has the judge read the rule in `CODE_STANDARDS.md`.
- L4: no charge. Evidence grepped each of R1 to R9; no rule contradicts common practice (for example, R3: 101 `String(e)` against 1 `.message`; R4: all 136 commands are snake_case; R9: all 48 `.svelte` files use `lang="ts"`).
- L7: no charge. Factory step 5 makes the next round change the rule text "even when the ruling leaves no blocking charge", and that round's trial checks it.
- L8: no charge. A grep of `.claude`, `docs/adr`, `docs/wiki`, `GLOSSARY.md` and `AGENTS.md` finds no stale trial step reference inside `.claude/`; the stale one in the wiki is part of C4.
- L9: no charge. One tuple in a constant array, which `JobRow.svelte`'s `{#each CHIPS}` renders with a `?? "off"` fallback.
- L10: no charge. `reviews` is `Record<string, Review>` (`api.ts:18`), so an unknown key is harmless.
- Security general hunt: no charge. Model-written retro proposals reach `CODE_STANDARDS.md` only after the user keeps each one in step 7.7. Optional hardening: say that the committed rule is exactly the text the user saw.

## Rebuttal

From the author witness (the builder), evidence only. It changed nothing.

- **C1:** AC11 (spec.md:65) says the standards prosecutor "joins the panel at every tier when `CODE_STANDARDS.md` has at least one rule under `## Rules`"; spec.md:24 and design.md:131 say the same. Spawning only on a match would break AC11.
- **C2:** partial. Trial SKILL.md:108 points to the factory step ("as the factory skill's step 7 does", per design.md:122) and doesn't restate it; *Status of one job* item 3 (factory SKILL.md:35) says only "handle each answer as step 7.7 does". The id wording does differ: trial step 8 lacks "as they are on `origin/main` now", which factory SKILL.md:202 has (design.md:157). That half stands.
- **C3:** no rebuttal. `fetch` appears in factory SKILL.md only at :184 (step 6.1) and :197 (step 7.3), not in step 7.7 (:202), and nothing checks for a rule already kept.
- **C4:** no rebuttal on the facts. The page doesn't exist at the merge base (`git show f52c952:docs/wiki/factory/trial.md` gives "fatal: path ... does not exist"). On `origin/main` it says "Architecture, security and Evidence sit on every panel" (:8), lists only correctness, compatibility and security as blocking (:12), and cites "trial skill, step 8" for "a prosecutor never fixes" (:23). With this diff all three are wrong. The page has to be updated after the rebase.

## Ruling

From the judge, verbatim.

C1: acquitted
- why: the condition matches the spec word for word. AC11 (spec.md:65) pins "joins the panel at every tier when `CODE_STANDARDS.md` has at least one rule under `## Rules`", and risk.md:39 says exactly that. AC12 (spec.md:66) and spec.md:24 already cover the no-match brief, so the case was foreseen and P4 applies.
- next: none

C2: guilty
- why: half of the charge holds. The id rule is worded differently in two places: trial SKILL.md:108 says "the next unused id", while factory SKILL.md:202 adds "as they are on `origin/main` now". The rest is acquitted: *Status of one job* item 3 (factory SKILL.md:35) only points to step 7.7 ("handle each answer as step 7.7 does"), and trial step 8 points to the factory step instead of restating it. This is a `quality` charge, so it doesn't block.
- next: in trial SKILL.md:108, drop the restated id rule and point only at factory step 7.7, or copy the `origin/main` wording across. Cheap, but optional.

C3: unproven
- why: the reading is confirmed. Step 7.7 (factory SKILL.md:202) has no `fetch`; the only fetches are at :184 and :197. Nothing checks for a rule that is already kept. But no one has shown a duplicate id actually landing on `main`. Step 7.3's `git fetch` in the job worktree updates the refs that the main checkout shares, and a push from a stale `main` would be rejected rather than silently writing a second R10. The class is `architecture-debt`, so it never blocks.
- next: one of two. Either run the experiment: two foremen each run step 7.7 on a kept rule, the second starting from a ref fetched before the first pushes, and see whether a duplicate id reaches `origin/main` or the push is rejected. Or skip it and add "`git fetch origin` first" plus a check that the rule text is not already in `## Rules` to 7.7's Kept bullet.

C4: guilty
- why: the diff touches no `docs/wiki/` file (`git diff origin/main...HEAD -- docs/wiki` is empty), and the pack's context.md has no `## Wiki pages` section. On `origin/main`, docs/wiki/factory/trial.md is wrong once this diff lands: line 8 says "Architecture, security and Evidence sit on every panel", but risk.md:39 now adds standards; the blocking-charges line names only correctness, compatibility and security, but a guilty `must` standards charge now blocks; the "job stops for the owner only on" line leaves out the new escalation for a `must` rule; it cites "trial skill, step 8" for "a prosecutor never fixes". Under AGENTS.md *Shipping*, a missing or wrong wiki update is a blocking `correctness` charge, and the author conceded the facts.
- next: rebase on `origin/main`, then update docs/wiki/factory/trial.md: the standards prosecutor on the panel; `must` versus `should` blocking; escalation of an unclear `must` rule; `CODE_STANDARDS.md`; the `## Retro` step; factory step 7.7; and the corrected step number for "a prosecutor never fixes". Add the page to context.md under `## Wiki pages`. Check whether docs/wiki/factory/stages.md needs a line for step 7.7.

Remarks
- The worktree HEAD is dd043dd ("trial round 1 started"), one pack-only commit after the cited 8074957. The code is the same.

Architecture debt: C3 is about step 7.7, which this change adds, so it is in scope and goes to the builder with the ruling's cheap fix. No issue filed.

Precedents: none proposed. The missing wiki update came from a pack written before #443 put the page on `main`, which the factory's `## Wiki pages` rule now covers. No guilty charge applied a precedent; P4 decided C1's acquittal.
