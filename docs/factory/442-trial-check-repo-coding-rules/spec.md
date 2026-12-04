---
id: 442
title: "Trial: check each change against the repo's own coding rules"
issue: https://github.com/dhruvsaxena1998/myna/issues/442
created: 2026-12-04
---

## Summary

The repo gets one file of coding rules, `CODE_STANDARDS.md`, with nine starter rules. A new standards prosecutor charges the lines a change adds or changes that break a rule, and a guilty charge against a `must` rule blocks the merge. A trial ends with a retro that can propose new rules, which the user keeps or drops.
Out: a local rules file, a formatter, the design-token and quote rules (R10, R11), any check of old lines.
Risk tier: low. The change is skill text, agent text, a new root document and one line of the dashboard.
29 criteria: 28 `[reading]`, 1 `[test]`. A disputed `must` rule stops a factory job as `spec-change` (Q16), and an unanswered rule proposal stays `pending` until `/factory status <id>` asks again (Q17).

## Problem

The trial checks how and why a change works: correctness, races, compatibility, security, architecture. It doesn't check a change against how code is written in this repo. The house practices (Svelte 5 runes only, `Result<T, String>` for commands, `String(e)` for IPC errors) live only in the code itself. A builder or a session that doesn't notice them writes code in another style, and no prosecutor charges it. The owner and every agent that writes code here have no single place that says what the rules are.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- `CODE_STANDARDS.md` sits at the repo root, beside `AGENTS.md`. It holds rules R1 to R9, each with a severity (`must` or `should`), the paths it applies to and, where useful, why. Its lead says how the rules are read, checked, added and retired.
- Every trial, at every tier, puts the **standards prosecutor** on the panel when `CODE_STANDARDS.md` has at least one rule. It reads the diff and the rules whose paths match it, runs nothing, and charges only lines the diff adds or changes. Its charges have the class `standards` and name the rule they apply.
- A guilty `standards` charge against a `must` rule blocks the merge. One against a `should` rule is recorded, fixed if cheap, and never blocks.
- When the judge can't tell what a `must` rule means for a charge, it escalates the charge to the user. The user decides, and the same job makes the rule's text clearer.
- Each trial record ends with a `## Retro` section. It holds rule proposals drawn from guilty `quality` charges about style or idiom, or `None.`. A proposal never blocks.
- After a factory job's merge report, the foreman asks the user about each proposal. A kept rule goes into `CODE_STANDARDS.md` on `main` as an ad-hoc docs commit, and the record says `kept` or `dropped`.
- `factory-builder` reads `CODE_STANDARDS.md` before it writes code. `AGENTS.md` tells every agent and session that code follows it.
- The dashboard's review chips show a `std` chip for the standards prosecutor.

## Must never happen

- A `should` rule blocks a merge. Criterion: [AC14](#ruling-and-verdict). Question: [Q4](questions.md).
- A line the diff didn't add or change is charged. Criteria: [AC9](#the-standards-prosecutor), [AC15](#ruling-and-verdict). Question: [Q5](questions.md).
- A rule proposal blocks a merge, or holds a low-tier job back from merging itself. Criteria: [AC19](#the-retro), [AC21](#the-retro). Question: [Q14](questions.md).
- A rule id is used for a second rule. Criteria: [AC6](#the-rules-file), [AC21](#the-retro). Question: [Q6](questions.md).
- A trial's outcome depends on a file that exists only on one machine. Criterion: [AC8](#the-rules-file). Question: [Q2](questions.md).
- The standards prosecutor runs a command, a test or the app. Criterion: [AC9](#the-standards-prosecutor). Question: [Q3](questions.md).
- A field, section or line format of `format.md` is renamed, removed or given a new meaning. Criterion: [AC27](#the-dashboard-and-the-contract).

## Acceptance criteria

28 criteria are `[reading]`: the proof is the text of the named file in the job's diff. AC28 is `[test]`. None needs the user.

### The rules file

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `CODE_STANDARDS.md` exists at the repo root and is committed. Under `## Rules` it holds the nine rules R1 to R9 exactly as written in `design.md`, *`CODE_STANDARDS.md`*, in that order: R1 to R9 of `research/starter-rules.md` with the severities and paths of the research file, R5 narrowed (AC2), and R3's and R8's wording as `design.md` gives it. Each is `### R<n>: <rule>` followed by a `- severity: must` or `- severity: should` line, a `- paths: <globs>` line and an optional `- why:` line. No rule has an `evidence:` line. |
| AC2 | [reading] | R5's text charges only a `.unwrap()` in non-test Rust code on input that can fail. It says that `.lock().unwrap()`, `.read().unwrap()` and `.write().unwrap()`, and an `.unwrap()` with a comment that says why it cannot fail, are not charged. R5's severity is `should`. |
| AC3 | [reading] | `CODE_STANDARDS.md` has no rule about design tokens or literal colours, and no rule about quotes or semicolons. |
| AC4 | [reading] | The file's lead says that a guilty charge against a `must` rule blocks the merge, and that a guilty charge against a `should` rule is recorded, fixed if cheap, and never blocks. |
| AC5 | [reading] | The lead says that when a formatter, linter or test can enforce a rule, that tool takes it over and the rule leaves `## Rules`, and that the file has no cap on the number of rules. |
| AC6 | [reading] | The lead says a rule id is never used again. The file has a `## Retired` section, holding `None.` on day one, where a rule that leaves `## Rules` keeps one line with its id and where it went. |
| AC7 | [reading] | The lead says that only the lines a change adds or changes are checked, and that a new or changed line follows the rule even when the code around it does not. |
| AC8 | [reading] | No file in the diff reads, names or describes a `CODE_STANDARDS.local.md` or any other file read on top of `CODE_STANDARDS.md`. |

### The standards prosecutor

| AC | Check | Criterion |
|---|---|---|
| AC9 | [reading] | `.claude/skills/trial/prosecutors/standards.md` exists. It tells the prosecutor to read the diff and the rules in its brief and run nothing; to check only the rules in its brief; to charge only lines the diff adds or changes; and to charge a new or changed line that breaks a rule even when it matches the code around it. |
| AC10 | [reading] | `standards.md` says every charge it files has `class: standards`, a `where` that points at an added or changed line, and a `rule: R<n> (<severity>)` line naming the rule and its severity. |
| AC11 | [reading] | `.claude/skills/trial/risk.md`, *Roster*, says the standards prosecutor joins the panel at every tier when `CODE_STANDARDS.md` has at least one rule under `## Rules`, and its count of the largest panel includes it. |
| AC12 | [reading] | `.claude/skills/trial/SKILL.md`, step 4, says the standards prosecutor's brief holds the rules of `CODE_STANDARDS.md` whose `paths` match a file the diff changes, and that when no rule matches, the brief says so and the prosecutor returns no charges. |
| AC13 | [reading] | The charge schema in `.claude/skills/trial/SKILL.md` lists `standards` among the prosecutors and among the classes, and has an optional `- rule: R<n> (must \| should)` line. |

### Ruling and verdict

| AC | Check | Criterion |
|---|---|---|
| AC14 | [reading] | `.claude/skills/trial/SKILL.md`, step 7, says: a guilty `standards` charge whose rule is `must` blocks; a `standards` charge whose rule is `should` never blocks, whatever its ruling and tier; at high tier an unproven `standards` charge whose rule is `must` blocks, as any other unproven charge does. |
| AC15 | [reading] | `.claude/skills/trial/judge.md` says that a `standards` charge is guilty when the cited line breaks the rule's text, acquitted when the cited line is not one the diff adds or changes, and escalated when the judge can't tell what a `must` rule means for the charge, writing down the readings that would settle it. |
| AC16 | [reading] | `.claude/skills/trial/SKILL.md`, *Factory mode*, *Ruling*, says an escalated `standards` charge about what a `must` rule means goes to the user at every tier. `.claude/skills/factory/SKILL.md`, step 5, says the foreman stops the job with `waiting: spec-change`, shows the charge to the user, and records the user's decision in `questions.md`; that the next build round changes the rule's text in `CODE_STANDARDS.md` on the job branch to say what the user decided, and fixes the code when the user ruled the charge guilty; and that this round runs even when the user's ruling leaves no blocking charge. |

### The retro

| AC | Check | Criterion |
|---|---|---|
| AC17 | [reading] | `.claude/skills/trial/SKILL.md` has a retro step after the verdict. It drafts a rule proposal only from a guilty `quality` charge about style or idiom, and says that a pattern that is a bug or a race is proposed as a precedent instead. It proposes nothing already in `CODE_STANDARDS.md` or `AGENTS.md`, or enforced by a test, a lint or a formatter. |
| AC18 | [reading] | The retro step writes a `## Retro` section as the record's last `##`. Each proposal is a `### R<n>: <rule>` entry with `- severity:`, `- paths:`, `- why:`, `- from: C<n>` (the charge it came from) and `- decision: pending`. A trial with no proposals writes `None.` under the heading. |
| AC19 | [reading] | The trial skill says a proposal never blocks and is never listed in `blocking`. |
| AC20 | [reading] | `.claude/skills/factory/format.md`, *`trial-<n>.md`*, describes the `## Retro` section and its entries as in AC18, and says `decision` is one of `pending`, `kept`, `kept as R<m>` (a kept rule whose id changed on `main`), `dropped`. |
| AC21 | [reading] | `.claude/skills/factory/SKILL.md`, step 7, says: after the merge report, when any of the job's trial records has proposals, the foreman asks the user to keep or drop each one. For a kept proposal it adds the rule to `CODE_STANDARDS.md` on `main` with the next id never used (counting `## Rules` and `## Retired`), and pushes it straight to `main` as an ad-hoc docs commit. It writes `kept` (with the id used, when it differs from the draft's) or `dropped` in the record's `decision` line, and commits the pack to `main`. Nothing in the step makes the merge wait for the answers. |
| AC22 | [reading] | `.claude/skills/trial/SKILL.md` says that in a trial run by hand, the coordinator lists the proposals with the verdict and asks the user, and a kept rule goes into `CODE_STANDARDS.md` as in AC21. |
| AC29 | [reading] | `.claude/skills/factory/SKILL.md` says a proposal the user doesn't answer in step 7 keeps `decision: pending`. Its *Status of one job* says: for a `done` job whose trial records have a proposal with `decision: pending`, the foreman asks the user to keep or drop each one and handles each answer as step 7 does; a proposal still unanswered stays `pending`. |

### Who follows the rules

| AC | Check | Criterion |
|---|---|---|
| AC23 | [reading] | `.claude/agents/factory-builder.md`, *Read first*, names `CODE_STANDARDS.md`, so that the builder's code follows the rules from round 1. |
| AC24 | [reading] | `AGENTS.md` has one line saying that code follows `CODE_STANDARDS.md`. Its *Writing* list of text for people names `CODE_STANDARDS.md`. |
| AC25 | [reading] | `.claude/skills/trial/precedents.md`, *Not a copy*, names `CODE_STANDARDS.md` with `AGENTS.md`. The trial skill's step 6 says a style or idiom pattern goes to the retro as a rule proposal, not to the precedents. |

### The dashboard and the contract

| AC | Check | Criterion |
|---|---|---|
| AC26 | [reading] | `factory/dashboard/src/lib/api.ts` `CHIPS` has the entry `["std", "standards"]`, so a job in review shows the standards prosecutor's state as a chip. |
| AC27 | [reading] | `git diff main -- .claude/skills/factory/format.md` shows only added lines. The `state.md` example's `reviews` gains a `standards` key. |
| AC28 | [test] | `pnpm test` in `factory/dashboard/` passes, with the same number of tests as on `main`. |

## Out of scope

- A local override file such as `CODE_STANDARDS.local.md` (Q2).
- A formatter, and with it the quotes and semicolons rule R11 and the "no semicolons" choice (Q15). That is a separate job.
- The design-token rule R10: the ui prosecutor already charges a hard-coded colour (Q15).
- Charging old violations in a touched file, or fixing them (Q5).
- A cap on the number of rules (Q10).
- A change to the architecture prosecutor's brief (Q3).
- Any dashboard view of rules or retro proposals beyond the review chip. The `## Retro` section shows as a folded section of the trial's *Full record*, as every other section does.
- Turning the starter rules into lints or tests now. Each rule moves to a tool later, under the promote rule (Q10).

## Risk

Low. No row of `.claude/skills/trial/risk.md` matches. The diff is markdown under `.claude/` and at the repo root, one new prosecutor file, and one entry in `factory/dashboard/src/lib/api.ts`. That file is the dashboard's own module, not the app's `src/lib/`, so *Shared frontend state* doesn't match. No `.svelte`, `src/routes/` or `extension/` file changes, so ui and ux stay off. No stored data, no IPC, no concurrency. The roster is architecture, security and evidence. Security's brief says neither *Agent sandbox* nor *Permissions & signing* matched; the change adds no input path for its general list.
