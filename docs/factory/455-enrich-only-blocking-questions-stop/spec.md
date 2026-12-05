---
id: 455
title: "Enrich: only blocking questions stop the build"
issue: https://github.com/dhruvsaxena1998/myna/issues/455
created: 2026-12-05
---

## Summary

Each open question gets a blocking label. Enrich passes when no blocking question is open, the builder takes the recommended option of each non-blocking question, and the PR body lists what it took. At the enrich cap the job stops and offers two ways on: answer the questions, or cut the scope.
Out: any change to how answered questions are recorded, to the dashboard's counts of open questions, and to the trial.
Risk tier: low. The diff is agent and skill text, one line of ADR 0004, wiki pages and the dashboard's pack renderer.
53 criteria: 49 `[reading]`, 4 `[test]`. No question is open: the owner answered Q9 and Q10 with the options that AC20, AC40 and AC41 were written with.

## Problem

`factory-enrich` passes only when `questions.md` has no open question. A question about the wording of a label stops the build in the same way as a question about scope. The owner must answer every question before the builder starts, also the ones where the recommended option is good enough and a later change costs little.

After `max_rounds` failed enrich cycles the job stops with `waiting: questions`, and the factory skill does not say how the job goes on from there. The owner has no way to make the job smaller when the questions are about one part of it.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- Every open question in `questions.md` has a line under its heading: `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>`. `factory-spec` and `factory-enrich` write it for the questions they open, and enrich checks every label again.
- Enrich passes when no blocking question is open. Non-blocking questions do not stop the job.
- When the foreman asks the blocking questions, the same message lists the non-blocking questions with their recommended options. The owner can move any of them to blocking. The owner does not confirm the labels one by one.
- `state.md` has a `blocking_questions` count next to `open_questions`, and the `questions` notification names both counts.
- The builder takes the recommended option of each non-blocking question that is still open. The question stays under `## Open` with a line that says what was taken. `build.md` lists the defaults taken in each round, and the PR body lists them.
- The owner can override a default before the merge. The override is a blocking charge with `spec-change: yes`, and the job goes back to build.
- At the enrich cap with a blocking question open, the job stops with `waiting: questions`. The foreman's message offers two ways on: answer the questions, or approve the `Cut scope: …?` question that enrich wrote. Each way gives enrich a fresh set of cycles. The cut part becomes a new `needs-triage` issue.
- The dashboard's Questions tab shows a red `blocking` chip on each open question labelled `**Blocking:** yes`. An open question labelled `no`, or with no label, has no chip.

## Must never happen

- A build starts while a blocking question is open. Criteria: [AC9](#enrichs-result), [AC10](#enrichs-result), [AC14](#the-foremans-counts-and-questions), [AC22](#the-foremans-counts-and-questions), [AC26](#the-cap). Questions: [Q1](questions.md), [Q2](questions.md).
- A build starts because the cap was reached. Criteria: [AC25](#the-cap), [AC26](#the-cap). Question: [Q2](questions.md).
- The builder takes the answer of a non-blocking question and `build.md` does not record it, or the PR body does not list it. Criteria: [AC34](#the-build), [AC37](#the-pr-and-the-override), [AC38](#the-pr-and-the-override). Question: [Q5](questions.md).
- A non-blocking question that the owner did not answer moves to `## Answered`, or gets an `**Answer:**` paragraph. Criterion: [AC35](#the-build). Question: [Q5](questions.md).
- Enrich changes a label that the owner moved to blocking. Criterion: [AC5](#the-blocking-label). Question: [Q3](questions.md).
- A part that a scope cut drops is lost: no issue holds it. Criteria: [AC28](#the-cap), [AC30](#the-cap). Question: [Q8](questions.md).

## Acceptance criteria

### The blocking label

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `.claude/skills/factory/format.md`, *`questions.md`*, says that an open entry has, as the first line under its heading, `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>`, where the reason is one line. |
| AC2 | [reading] | `format.md`, *`questions.md`*, states the labelling rule once. A question is blocking when its answer changes scope, behaviour, stored data or risk, so that a build without the answer could build the wrong thing. A question is non-blocking when it is about wording, defaults or small UI details, the builder can take the recommended option, and a later change is cheap. `factory-spec.md` and `factory-enrich.md` point to this rule and do not restate it. |
| AC3 | [reading] | `.claude/agents/factory-spec.md` tells the spec agent to write the `**Blocking:**` line on each open question it writes, and to name only the blocking ones on its receipt's `needs` line, which is `none` when it wrote no blocking question. |
| AC4 | [reading] | `.claude/agents/factory-enrich.md` tells enrich to write the `**Blocking:**` line on each open question it writes, and to check the label of every entry under `## Open` against the rule, also the entries it did not write. Enrich corrects a wrong label and adds a missing one. |
| AC5 | [reading] | `factory-enrich.md` tells enrich to leave unchanged a `**Blocking:** yes` line that ends with `(user)`. |
| AC6 | [reading] | `factory-enrich.md` says that a non-blocking entry names one recommended option, and that enrich labels an open entry with no recommended option as blocking. |
| AC7 | [reading] | `factory-enrich.md` says that a `Split into: …?` question and a `Cut scope: …?` question are labelled `**Blocking:** yes`. |
| AC8 | [reading] | The diff of `format.md` removes or renames no field, section or line format. `format.md` says that a pack from before #455 has no `**Blocking:**` lines and no `### Defaults taken` entry. |

### Enrich's result

| AC | Check | Criterion |
|---|---|---|
| AC9 | [reading] | `factory-enrich.md`, *Return*, says that `pass` needs every check to hold and no blocking entry under `## Open`. Open entries labelled `**Blocking:** no` do not prevent `pass`. |
| AC10 | [reading] | `factory-enrich.md`, *Return*, says that the status is `fail` when at least one entry under `## Open` is blocking, whoever wrote it. |
| AC11 | [reading] | `factory-enrich.md`, *Return*, gives `counts` as the fixes made, the open questions and the blocking questions, as in `3 fixed, 3 open, 2 blocking`. `needs` names the blocking questions only. With no blocking question, `needs` is `none`. |
| AC12 | [reading] | `factory-enrich.md` gives the `events.md` lines as `enrich: pass (<n> non-blocking open)` and `enrich: fail (<b> blocking, <n> open)`. |

### The foreman's counts and questions

| AC | Check | Criterion |
|---|---|---|
| AC13 | [reading] | `format.md`, *Runtime state*, has `blocking_questions` on the line after `open_questions` in the `state.md` example. |
| AC14 | [reading] | `.claude/skills/factory/SKILL.md` says that after each change to `questions.md` the foreman sets `open_questions` to the number of entries under `## Open`, and `blocking_questions` to the number of those entries that are blocking. An open entry with no `**Blocking:**` line counts as blocking. |
| AC15 | [reading] | `SKILL.md`, *Every step*, *Notify*, gives the `<need>` of `questions` as `<n> open questions, <b> blocking`, from `open_questions` and `blocking_questions`. The example message there uses this form. |
| AC16 | [reading] | `SKILL.md`, step 3, says that when the foreman asks the blocking questions, the same chat message lists every non-blocking question with its recommended option, and says that the owner can move any of them to blocking. |
| AC17 | [reading] | `SKILL.md` says that the foreman does not ask the owner to confirm a label, and does not wait for an answer to a non-blocking question. |
| AC18 | [reading] | `SKILL.md` says that when the owner moves a question to blocking, the foreman rewrites its line to `**Blocking:** yes — <the owner's reason, or "moved by the owner"> (user)` and counts the questions again. |
| AC19 | [reading] | `SKILL.md`, step 2, says that after `factory-spec` returns, the foreman asks as in AC16 when a blocking question is open, and starts enrich without a wait when every open question is non-blocking. |
| AC20 | [reading] | `SKILL.md`, step 3, says that on `pass` with non-blocking questions open, the foreman lists them with their recommended options in its chat message, does not set `waiting: questions`, and goes on. This row follows the owner's answer to [Q10](questions.md). |
| AC21 | [reading] | `SKILL.md`, step 3, *Done when*, reads "no blocking question is open" in place of "no questions are open". |
| AC22 | [reading] | `SKILL.md`, step 4, says that before it starts the builder in any round, the foreman counts the questions again from `questions.md`. With `blocking_questions` above 0 it starts no builder, sets `waiting: questions` and asks as in AC16. |
| AC49 | [reading] | `SKILL.md`, *Receipts*, says that the foreman reads `## Open` of `questions.md` also when a receipt's `needs` is `none`: to count the questions (AC14) and to list the non-blocking ones (AC16, AC20). |

### The cap

| AC | Check | Criterion |
|---|---|---|
| AC23 | [reading] | `SKILL.md`, step 3, says that the foreman's brief to enrich names the cycle as `cycle <n> of <max_rounds>`. |
| AC24 | [reading] | `factory-enrich.md` says that in the last cycle, when a blocking question stays open, enrich also writes one open question titled `Cut scope: …?`. The question names the acceptance criteria and the parts it would drop, and the blocking questions that the cut removes. |
| AC25 | [reading] | `SKILL.md`, step 3, says that when the last cycle returns `fail`, the foreman sets `waiting: questions`, starts no enrich and no builder, and tells the owner the blocking questions and the two ways on: answer them, or approve the `Cut scope: …?` question. |
| AC26 | [reading] | No sentence in `SKILL.md`, `factory-enrich.md` or `factory-builder.md` lets step 4 start while a blocking question is open. `SKILL.md`, step 3, says that the cap never starts a build. |
| AC27 | [reading] | `SKILL.md`, step 3, says that when the owner answers the blocking questions after the cap, the foreman records the answers, records the `Cut scope: …?` question under `## Answered` as declined with `(user)`, and starts enrich again as `cycle 1 of <max_rounds>`. |
| AC28 | [reading] | `SKILL.md`, step 3, says that when the owner approves the `Cut scope: …?` question, the foreman records the approval under `## Answered` with `(user)`, creates one `needs-triage` issue that holds the dropped part (tracker *Cut scope*), writes the issue's link into the entry, and starts enrich again as `cycle 1 of <max_rounds>`. The job keeps its id, branch and pack. |
| AC29 | [reading] | `.claude/skills/factory/trackers/github.md` has a *Cut scope* row: one `gh issue create` with the label `needs-triage`, a body that starts `Cut from #<n>`, and the same milestone. |
| AC30 | [reading] | `factory-enrich.md` says that when a `Cut scope: …?` entry is approved under `## Answered`, enrich removes the named criteria from `spec.md` and what serves them from `design.md`, adds the dropped part to `## Out of scope` with the link of the new issue, and leaves the ids of the other criteria as they are. |
| AC31 | [reading] | `factory-enrich.md` says that enrich moves each open question about a dropped part to `## Answered`, with an `**Answer:**` paragraph that names the `Cut scope` entry and ends with `(enrich)`. |
| AC32 | [reading] | `SKILL.md`, step 3, says that while the owner takes neither way, the job stays at `waiting: questions` and the foreman starts nothing. |
| AC52 | [reading] | `SKILL.md`, step 3, says that when the owner answers only some of the blocking questions after the cap, the foreman records those answers and starts enrich again as `cycle 1 of <max_rounds>`. A blocking question left unanswered stays open, and the job stops again only if it is still open at the next cap. This row follows the owner's answer to [Q18](questions.md). |
| AC53 | [reading] | `factory-enrich.md` says that when no part can be cut in the last cycle, enrich writes no `Cut scope: …?` question and says why in its receipt; `SKILL.md`, step 3, says that the foreman's stop then offers only "answer them" and gives that reason. This row follows the owner's answer to [Q19](questions.md). |

### The build

| AC | Check | Criterion |
|---|---|---|
| AC33 | [reading] | `.claude/agents/factory-builder.md` says that at the start of each round the builder takes, for each entry under `## Open` labelled `**Blocking:** no`, the entry's recommended option as the choice for the build. |
| AC34 | [reading] | `factory-builder.md` and `format.md`, *Rounds*, give a build round the entry `### Defaults taken`, after `### What changed`: one line per default, `Q<n>: <title>: <the option taken>`, or `None.` |
| AC35 | [reading] | `factory-builder.md` says that the builder adds the line `**Taken for the build:** <the option taken>` to the entry, under its `**Blocking:**` line. The entry stays under `## Open`, and the builder writes no `**Answer:**` paragraph in it. `format.md`, *`questions.md`*, describes the line. |
| AC36 | [reading] | `factory-builder.md` says that each later round writes `### Defaults taken` again from the entries open at the start of that round, so a question the owner has answered since is not in it. |

### The PR and the override

| AC | Check | Criterion |
|---|---|---|
| AC37 | [reading] | `SKILL.md`, step 6.2, says that the PR body has a `Defaults taken` list: one line per entry under `## Open`, `Q<n>: <title>: <the option taken>`, then one line that says the owner can override any of them with `/factory <id>` before the merge. The list is absent when no entry is open. |
| AC38 | [reading] | `SKILL.md`, step 6.2, says that when an entry under `## Open` has no line in `### Defaults taken` of `build.md`'s newest round, the foreman opens no PR and goes to step 4 with the missing record as the blocking charge. |
| AC39 | [reading] | `SKILL.md`, step 6, says that with `blocking_questions` above 0 the foreman opens no PR, sets `waiting: questions` and asks as in AC16. |
| AC40 | [reading] | `SKILL.md`, step 6.4, says that a job whose PR body has a `Defaults taken` list is not merged by the foreman itself, whatever its tier: the foreman sets `waiting: approve`. The *Commands* row of `/factory approve <id>` names such a job too. This row follows the owner's answer to [Q9](questions.md). |
| AC41 | [reading] | `AGENTS.md`, *Factory*, says that a low-risk job with defaults taken also waits for `/factory approve <id>`. This row follows the owner's answer to [Q9](questions.md). |
| AC42 | [reading] | `SKILL.md` says that when, after the build has started and before the merge, the owner gives an answer that differs from a default taken, the foreman moves the entry to `## Answered` with `**Answer:** <answer> (user)`, updates `spec.md` when the answer changes a criterion, appends `<time> [<stage>] foreman: default overridden: Q<n>` to `events.md`, and goes to step 4 with a blocking charge that has `spec-change: yes` and names the question, the default taken and the owner's answer. The foreman sets no `waiting: spec-change` for it, because the owner has ruled. |
| AC43 | [reading] | `SKILL.md` says that the build round of AC42 counts toward `max_rounds`, that the job then goes through step 5 and step 6 again, and that an open PR gets its body updated with `gh pr edit` so the `Defaults taken` list matches `questions.md`. |
| AC44 | [reading] | `SKILL.md` says that when the owner's answer is the default taken, the foreman moves the entry to `## Answered` with `(user)`, updates the open PR's body, and starts no build round. `stage` and `waiting` stay as they are, so a job at `waiting: approve` still waits for `/factory approve <id>`. |
| AC50 | [reading] | `SKILL.md` says that when the owner answers a non-blocking question after enrich has passed and before the first build round starts, the foreman moves the entry to `## Answered` with `**Answer:** <answer> (user)`, updates `spec.md` when the answer changes a criterion, and starts the build from the updated pack. It files no charge and starts no enrich cycle for it. |
| AC51 | [reading] | `docs/adr/0004-software-factory.md` has one new consequence that names #455: only a blocking question stops a build, the builder takes the recommended option of the others, a PR with defaults taken waits for the owner at every tier, and the enrich cap never starts a build. No other sentence of the ADR changes. |

### The dashboard

| AC | Check | Criterion |
|---|---|---|
| AC45 | [test] | Given a `questions.md` with an entry under `## Open` whose body starts with `**Blocking:** yes — <reason>`, the Questions tab's html has `<span class="chip chip-red">blocking</span>` inside that entry's `<h3>`, and `factory/dashboard/CONTRACT.md` describes the chip. |
| AC46 | [test] | Given an open entry with `**Blocking:** no — <reason>`, an open entry with no `**Blocking:**` line, and an entry under `## Answered` whose body holds `**Blocking:** yes — <reason>`, none of the three `<h3>` elements has a `blocking` chip. |
| AC47 | [test] | Given an open entry with a `**Blocking:**` line and a `**Taken for the build:**` line, the entry's html shows both lines in full in its body. |
| AC48 | [test] | Given the fixture pack of `factory/dashboard/fixtures/pack/`, unchanged, the Questions tab's html has no `blocking` chip, the tab's count is `1`, and the Overview's *Questions* cell is `1 open` with the line `4 asked`. These are the values from before this job. |

## Out of scope

- The dashboard's counts. The Questions tab's count, the Overview's *Questions* cell and the job row's `open questions` chip still count every open entry, so a job with defaults taken shows open questions after it merges. The dashboard does not read `blocking_questions`.
- A chip on an open entry with no label. The foreman counts such an entry as blocking (AC14). The dashboard shows only the label that the file holds, so the open questions of packs from before #455 get no chip (AC46, AC48).
- A way to move a question from blocking to non-blocking. The owner answers a blocking question, or says that the recommended option is the answer, which is an answer with `(user)`.
- A fixed line for the recommended option. An open entry names it in prose, as today.
- A check in the builder for an open blocking question. The foreman holds that rule (AC22).
- Any change to `/trial`, its prosecutors or `risk.md`.
- Any change to how the foreman handles an approved `Split into: …?` question, apart from its label (AC7).
- The packs of earlier jobs. They are not converted.
- An override after the merge. It is a new issue, as today.

## Risk

Tier: **low**. No row of [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md) matches.

- The diff changes agent and skill text, `AGENTS.md`, one tracker file, one line of ADR 0004 and three wiki pages: the *Low* row (docs).
- `factory/dashboard/pack.mjs`, its test and `CONTRACT.md` are dev tooling. They are not in `src/lib/`, they are no `.svelte` file, and they store nothing, so no *High* or *Medium* row matches and the ui and ux prosecutors are not added.
- Nothing the app stores changes. `state.md` and the pack format gain fields and lines only, and `format.md` is add-only by its own rule (AC8).
