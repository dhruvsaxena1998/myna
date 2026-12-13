---
id: 547
title: "Slice 2: the ledger"
issue: https://github.com/dhruvsaxena1998/myna/issues/547
created: 2026-12-13
---
## Summary

`pnpm factory:ledger <id>` computes the job's [ledger](context.md#glossary), `ledger.md` in its pack, from the [step commits](context.md#glossary) of the job branch, the [job log](context.md#glossary) and the pack. The foreman runs it in step 7, after the gate of 7.1 passes, and commits it to the PR branch right before the merge. Each step commit gets a `Factory-Stage` trailer. A report across jobs, ledgers for past or abandoned jobs and any UI stay out. Low risk, 24 criteria: 19 by test, 5 by reading. Q18 is open and blocking: its answer decides how [machine time](context.md#glossary) reads when the log has gaps (AC4, AC7, AC8, AC9).

## Problem

Slice 1 (#545) writes each job's raw events to its job log, but nothing turns them into numbers about the job. The owner can't tell how long a job took per [stage](context.md#glossary), how long it waited on them, what it cost, or whether a change to the factory made jobs faster, cheaper or lighter on the owner ([Q1](questions.md)). The step commits have free subjects, so a script can't read the stage from them either ([Q8](questions.md)).

## What changes

- At each merge, the job's pack gains `ledger.md`. It holds numbers only: minutes per stage, spec review cycles, build rounds, blocking findings per round, questions by who answered them, open and superseded, the size of the change, tokens and cost, [owner wait](context.md#glossary) by reason, and machine time ([Q1](questions.md), [Q2](questions.md)).
- Each stage row has its minutes from the step commits and, beside them, the owner wait in that stage from the job log ([Q8](questions.md), [Q10](questions.md)).
- Tokens and cost are shown in total, per stage, per model and per [subagent type](context.md#glossary), at the job's [pinned prices](context.md#glossary) ([Q16](questions.md), [Q6](questions.md)).
- Owner wait counts only a [gap](context.md#glossary) that ends with a message the owner typed or with a claim. Its reason is the `waiting` value at the `stop` that started it, or `none` ([Q9](questions.md), [Q3](questions.md), [Q4](questions.md)).
- A number that missing events make incomplete is the sum of what was recorded, marked [partial](context.md#glossary) ([Q13](questions.md)). With Q18's recommended answer, time the log can't place shows as `unknown`.
- `ledger.md` has YAML frontmatter with every number and `v: 1`, then tables made from the same numbers. Later versions only add keys ([Q11](questions.md)).
- Every step commit the foreman makes has a `Factory-Stage: <stage>` trailer ([Q8](questions.md)).
- When the script exits 1, the job still merges, and the foreman shows the owner the printed line once ([Q12](questions.md)). The job log stays after the merge ([Q14](questions.md)).
- `format.md`, a new `formats/ledger.md`, the factory skill, the three factory wiki pages, `GLOSSARY.md` and a new ADR describe the ledger and the trailer.

How: [design.md](design.md).

## Must never happen

- **Text from a message, a reply, a tool, a commit or a pack file is stored or shown in the ledger or the script's output.** The ledger holds numbers, stage names, waiting reasons, model names and subagent types only ([Q2](questions.md), #546 *Shared decisions*). Class: security. Failure model ([Q2](questions.md), [Q12](questions.md), `format.md` *Job log*): no input of any shape puts text in `ledger.md`, on stdout or on stderr; a line of the log that doesn't parse is skipped; a run that fails prints one fixed line, which the foreman shows the owner. Failure states:
  - text in commit subjects, commit bodies and author names of the job branch: [AC17](#the-ledger-file-and-the-script);
  - text in the pack: question titles and answers, review findings, spec review gaps, `build.md`: [AC17](#the-ledger-file-and-the-script);
  - file paths in the diff, which the size counts only: [AC17](#the-ledger-file-and-the-script);
  - a log line with a key the ledger doesn't know that holds text, and a model name, subagent type, `stage` or `waiting` value that is not a name: [AC17](#the-ledger-file-and-the-script);
  - a log line that is not valid JSON, a `prices` value that is not valid JSON, a git command that fails, and a crash, whose error message would echo the input: [AC16](#the-ledger-file-and-the-script), [AC17](#the-ledger-file-and-the-script), [AC19](#the-ledger-file-and-the-script).
- **The ledger run changes or deletes the job log, `state.md` or a pack file other than `ledger.md`.** The log is kept so a fixed script can compute a ledger again ([Q14](questions.md)), and `state.md` holds the pinned prices. Class: data loss. Failure model ([Q12](questions.md), [Q14](questions.md)): the script only reads the log, `state.md`, git and the pack; it writes only `ledger.md`; a run that fails writes nothing, exits 1 and leaves an earlier `ledger.md` as it was, and the foreman then merges without a ledger. Failure states:
  - the log unreadable, `state.md` missing, the pack folder read-only, a folder where `ledger.md` goes: [AC18](#the-ledger-file-and-the-script);
  - a crash between writing the new `ledger.md` and putting it in place: [AC19](#the-ledger-file-and-the-script);
  - two runs at once: [AC18](#the-ledger-file-and-the-script);
  - a second run, after a merge that failed or a return to build: [AC15](#the-ledger-file-and-the-script);
  - a run that fails while the branch holds a `ledger.md` from an earlier run, whose old numbers would merge as the job's: [AC22](#the-rules-and-the-docs).
- **A number shows as complete while events behind it are missing.** It is a lower bound, marked partial, never a guess ([Q13](questions.md), [Q5](questions.md)). Class: correctness. Failure states:
  - no job log, a log that starts after the job started, a line that doesn't parse: [AC8](#owner-wait-and-machine-time);
  - a subagent run with a start and no stop, a subagent stop with no start, a gap that ends with a `stop` or with the end of the log: [AC7](#owner-wait-and-machine-time);
  - a branch whose oldest commit has no trailer, a step commit with no trailer, a trailer that names no stage: [AC2](#stage-minutes);
  - `prices: none`, no `prices` line, a `prices` value that is not valid JSON, a model with tokens and no price, tokens with no `above` for a tier the prices list: [AC12](#tokens-and-cost);
  - a `review-<n>.md` with no `blocking:` list: [AC13](#pack-counts-and-size).
- **Owner wait counts time while the foreman's turn runs or a subagent of the job runs.** ([Q4](questions.md), [Q9](questions.md)) Class: correctness. Failure states:
  - a background subagent that stops after the foreman's turn ended, two subagent runs that overlap, a subagent that starts again: [AC5](#owner-wait-and-machine-time);
  - a gap that ends with a subagent's report, a finished background command, a message from another session, or a scheduled task's prompt: [AC4](#owner-wait-and-machine-time), [AC6](#owner-wait-and-machine-time);
  - any order of turns, subagent runs and messages: [AC9](#owner-wait-and-machine-time).
- **The numbers per stage, per model or per subagent type don't add up to the totals, or the cost uses other prices than the job's pinned ones.** (#547 *Acceptance criteria*, [Q6](questions.md), [Q16](questions.md)) Class: correctness. Failure states:
  - tokens in several stages, models and subagent types: [AC10](#tokens-and-cost);
  - calls above one or two price tiers: [AC11](#tokens-and-cost);
  - a `factory/state/prices.md` that changed after the job pinned its prices: [AC11](#tokens-and-cost);
  - rounding of minutes and dollars: [AC10](#tokens-and-cost), [AC11](#tokens-and-cost).
- **The ledger holds up a merge.** ([Q12](questions.md)) Class: correctness. Failure states:
  - the script exits 1: [AC22](#the-rules-and-the-docs);
  - the script runs long on a large log: [AC20](#the-ledger-file-and-the-script).

## Acceptance criteria

The tests run `scripts/factory-ledger.mjs` in a temporary git repository with a linked worktree for the job, a bare repository as `origin`, commits whose author dates the test sets, a job log and a `state.md` the test writes, and the run time fixed by `FACTORY_LEDGER_NOW`. Times in the criteria are on one day.

### Stage minutes

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given a job branch, cut from `origin/main`, with step commits whose `Factory-Stage` trailers and author dates are `spec` at 10:00, `spec` at 10:30, `enrich` at 11:00, `build` at 12:00, `review` at 12:40, `build` at 13:00 and `pr` at 13:30, two builder commits with no trailer that change a file outside the pack at 12:10 and 12:20, and a ledger run at 14:00: the ledger's stage minutes are `spec` 60, `enrich` 60, `build` 70, `review` 20, `pr` 30, and `proof` and `tests` 0. A stage runs from each trailer commit to the next trailer commit by author date, and from the last one to the ledger run. The builder commits neither end a stage nor mark the minutes partial, and `partial` does not list `stage_minutes`. Proved by: tests/factory-ledger.node-test.mjs, "AC1: stage minutes come from the step commits' trailers and author dates". |
| AC2 | [test] | Each of these marks `stage_minutes` partial: the branch's oldest commit has no trailer, and the time from it to the first trailer commit goes in no stage; a commit that changes only files in the job's pack and has no trailer; a trailer whose value is not one of `spec`, `enrich`, `proof`, `tests`, `build`, `review` and `pr`. Such a commit ends no stage. A branch with no trailer commit has 0 minutes in every stage, marked partial. Proved by: tests/factory-ledger.node-test.mjs, "AC2: step commits without a trailer make the stage minutes partial". |
| AC3 | [test] | Given the branch of AC1, after `origin/main` gains two commits and the branch is rebased onto it with `git rebase origin/main`, the ledger's stage minutes are the same as before the rebase. Proved by: tests/factory-ledger.node-test.mjs, "AC3: a rebase onto a newer main leaves the stage minutes as they were". |

### Owner wait and machine time

| AC | Check | Criterion |
|---|---|---|
| AC4 | [test] | Given a log with a `stop` at stage `spec` with `waiting: "questions"` at 10:00 and a `prompt` with `owner: true` at 10:20; a `stop` at stage `pr` with `waiting: null` at 11:00 and a `claim` from another session at 11:30; and a `stop` at stage `build` with `waiting: null` at 12:00 and a `prompt` with `owner: false` at 12:05: owner wait is 50 minutes, 20 with reason `questions` in stage `spec` and 30 with reason `none` in stage `pr`. The 5 minutes before the `owner: false` prompt are machine time. Owner wait by reason, owner wait by stage and the owner wait total are the same sum. With no gap that adds nothing, `unknown` is 0 and machine time is the whole job minus owner wait. The whole job runs from the author date of the branch's oldest commit to the ledger run. Proved by: tests/factory-ledger.node-test.mjs, "AC4: a gap is owner wait when the owner's message or a claim ends it". |
| AC5 | [test] | Given a `stop` at 10:00 while a subagent run that started at 09:50 is open, its `agent-stop` at 10:30, and a `prompt` the owner typed at 11:00: owner wait is 30 minutes. With a second run of another subagent from 10:10 to 10:45, owner wait is 15 minutes. Given a `stop` at 12:00, an `agent-start` at 12:10 of a subagent that ran before, its `agent-stop` at 12:40, and a `prompt` the owner typed at 13:00: the 10 minutes before the `agent-start` are machine time, and owner wait from that gap is 20 minutes. Proved by: tests/factory-ledger.node-test.mjs, "AC5: owner wait counts only while no subagent run of the job is open". |
| AC6 | [test] | A `prompt` is a message the owner typed when a `stop` line's `origins` maps its `prompt` hash to `human`, and is not when it maps it to any other value: `peer`, `task_notification`, `scheduled`, `sdk` or `other`. A `prompt` whose hash no `stop` line maps uses its `owner` value. A gap that ends with a `prompt` that has `owner: true` and the origin `scheduled` is machine time. Proved by: tests/factory-ledger.node-test.mjs, "AC6: the origin a stop gives decides whether the owner typed a message". |
| AC7 | [test] | Each of these gaps adds nothing to owner wait or machine time, adds its minutes to `unknown`, and marks `owner_wait` and `machine_minutes` partial: a gap that ends with a `stop` with no `prompt` or `claim` before it; a gap that ends with an `agent-stop` of a subagent that has no open run; a gap that the end of the log ends. A subagent run with an `agent-start` and no `agent-stop` before the next `agent-start` of the same subagent counts as open up to that next start, or up to the end of the log when there is none; while only such runs are open after the foreman's turn ended, the time goes to `unknown` and marks both numbers partial. Owner wait, machine time and `unknown` add up to the whole job. Proved by: tests/factory-ledger.node-test.mjs, "AC7: a gap with missing events adds nothing and marks the numbers partial". |
| AC8 | [test] | With no job log, owner wait, machine time, tokens and cost are 0, `unknown` is the whole job, and `partial` lists `owner_wait`, `machine_minutes`, `tokens` and `cost`; stage minutes and pack counts are still computed. With a log whose first line comes after the job started, the time from the start to that line goes to `unknown`, and the same four keys are partial. A line that is not valid JSON, or whose `v`, `time`, `event` or `stage` is missing or not a known value, is skipped and marks the same four keys partial. Lines are read in the order of their `time`, and lines with the same `time` in file order. Proved by: tests/factory-ledger.node-test.mjs, "AC8: a missing, late or damaged log gives partial numbers". |
| AC9 | [test] | Property test: for random logs of turns, subagent runs that overlap and start again, messages from the owner and from others, and claims, with random lines dropped, owner wait never includes a moment between a `prompt` or `claim` and the next `stop`, or a moment of a subagent run between its `agent-start` and its `agent-stop`; owner wait, machine time and `unknown` add up to the whole job; owner wait by reason and by stage each add up to the owner wait total; and a log with dropped lines never has more owner wait than the same log with no line dropped. Proved by: tests/factory-ledger.node-test.mjs, "AC9: across random logs, owner wait never overlaps a turn or a subagent run". |

### Tokens and cost

| AC | Check | Criterion |
|---|---|---|
| AC10 | [test] | Given `stop` and `agent-stop` lines at stages `spec`, `build` and `review`, with tokens of two models and three subagent types: for each of `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, the tokens per stage, per model and per subagent type each add up exactly to the total. A line's tokens go to the `stage` of that line, and to the subagent type `foreman` for a `stop` line and to the line's `agent_type` for an `agent-stop` line. The cost per stage, per model and per subagent type each add up to the total cost within 0.0001 dollars per row. Proved by: tests/factory-ledger.node-test.mjs, "AC10: tokens and cost per stage, model and subagent type add up to the totals". |
| AC11 | [test] | Given a pinned `prices` with a model whose base `input` is 1, with tiers above 100000 at 2 and above 200000 at 4, and a line with that model's `input` 1,000,000, of which its `above` `100000` has 600,000 and its `above` `200000` has 200,000: the input cost is 0.4 × 1 + 0.4 × 2 + 0.2 × 4 = 2.0 dollars. The other four priced fields follow the same rule, and `calls` has no price. Given a `factory/state/prices.md` with other prices than the job's `state.md` `prices`, the cost uses the `state.md` prices. The ledger's `prices` key is the pinned table's `fetched` date. Proved by: tests/factory-ledger.node-test.mjs, "AC11: cost uses the job's pinned prices and each price tier". |
| AC12 | [test] | Each of these marks `cost` partial and adds nothing for the tokens it can't price: `prices: none`, no `prices` line, a `prices` value that is not valid JSON, and a model with tokens and no price in the pinned table. The ledger's `prices` key is then `none` for the first three. A model whose priced fields are all 0, such as `unknown` with only `calls`, adds 0 and marks nothing. Tokens of a model that has tiers in the pinned table, on a line with no `above` for a tier, are priced at the base prices and mark `cost` partial. Proved by: tests/factory-ledger.node-test.mjs, "AC12: missing prices give a partial cost". |

### Pack counts and size

| AC | Check | Criterion |
|---|---|---|
| AC13 | [test] | Given a pack with 3 `## Cycle <n>` headings in `spec-review.md`, 2 `## Round <n>` headings in `build.md`, `review-1.md` with `blocking: [F2, F5]` and `review-2.md` with `blocking: []`, and a `questions.md` with 9 entries, 5 answered `(user)`, 1 `(enrich)` and 2 `(from #546)`, 1 under `## Open`, and 2 headings ending in `[superseded by Q<n>]`: the ledger has 3 spec review cycles, 2 build rounds, blocking findings 2 in round 1 and 0 in round 2, and questions 9 in total, 5 by the owner, 1 by the spec review, 2 from the parent issue, 1 open and 2 superseded. A pack file that is missing counts 0. A `review-<n>.md` with no `blocking:` list in its frontmatter has no count for its round and marks `blocking_findings` partial. Proved by: tests/factory-ledger.node-test.mjs, "AC13: the pack counts come from the pack's headings and frontmatter". |
| AC14 | [test] | Given a branch that changes 3 files outside the pack, one of them binary, with 40 lines added and 7 removed in the text files, and that also changes files in the job's pack and adds `ledger.md`: the ledger's size is 3 files, 40 lines added, 7 removed. The diff is against the merge base of `origin/main` and the branch, so commits on `origin/main` after the cut don't count. Proved by: tests/factory-ledger.node-test.mjs, "AC14: the size counts the diff against main without the job's pack". |

### The ledger file and the script

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | `pnpm factory:ledger <id>` run from the job's worktree writes `docs/factory/<id>-<slug>/ledger.md` there, prints one line `ledger: wrote <path relative to the worktree>`, and exits 0. Its frontmatter parses as YAML, starts with `v: 1`, and has every key `formats/ledger.md` lists; its `partial` key lists the partial numbers, `[]` when none. Below it, the tables show the same numbers, with `(partial)` after each partial one. Two runs with the same inputs and the same `FACTORY_LEDGER_NOW` write the same bytes, and a run with new inputs replaces an earlier `ledger.md` whole. A missing log, missing pack files and a missing `prices` line are not failures. Proved by: tests/factory-ledger.node-test.mjs, "AC15: the ledger is one file of frontmatter and tables, and a second run replaces it". |
| AC16 | [test] | A run with an id that is not all digits, with no `state.md` for the job in the main checkout, with no folder `docs/factory/<id>-*` or more than one in the worktree, outside a git repository, or with no `origin/main`, writes no file, prints one line saying why, and exits 1. Proved by: tests/factory-ledger.node-test.mjs, "AC16: a run that can't find its job writes nothing and exits 1". |
| AC17 | [test] | Fault matrix: a unique canary string is put in commit subjects, commit bodies, author names and the path of a changed file; in every pack file's text, `questions.md` titles and answers, `review-<n>.md` findings and `spec-review.md` gaps; in a log line's key the ledger doesn't know, in model names, `agent_type`, `stage` and `waiting` values that are not names (with spaces or slashes, or over 64 characters), and in a `prompt` hash. Each runs with each of these faults: none, a log line that is not valid JSON, a `prices` value that is not valid JSON, `state.md` missing, the pack folder missing, a git command that fails. After every run, `ledger.md`, stdout and stderr hold no canary. A model name that is not a name is counted as `unknown`, a subagent type as `other`, and a `waiting` value not listed in `format.md` *Runtime state* as `none`. Proved by: tests/factory-ledger.node-test.mjs, "AC17: no canary text reaches the ledger or the output in any fault". |
| AC18 | [test] | Fault matrix: each run has one fault: the log unreadable, `state.md` missing, the pack folder read-only, a folder where `ledger.md` goes, a git command that fails, or a second run started at the same moment. After every run, the job log, `state.md` and every pack file other than `ledger.md` are unchanged byte for byte; `ledger.md` is the earlier file unchanged or one whole new file; and no temporary file is left in the pack. A run that writes no ledger exits 1 with one line. Proved by: tests/factory-ledger.node-test.mjs, "AC18: no fault changes the log, the job's state or another pack file". |
| AC19 | [reading] | The script opens the job log, `state.md` and the pack files for reading only, runs only git commands that read, and writes only `ledger.md`, through a temporary file in the pack folder named with its process id and a rename. Its top-level error handler prints a fixed line naming the step that failed, never an input value or an error message that holds one. |
| AC20 | [test] | With a log of 20,000 lines and a branch of 200 commits, the script exits within 5 s. Proved by: tests/factory-ledger.node-test.mjs, "AC20: a large log and a long branch finish within 5 s". |

### The rules and the docs

| AC | Check | Criterion |
|---|---|---|
| AC21 | [reading] | The factory skill's *Commit and push* rule gives every step commit the trailer `Factory-Stage: <stage>` with the `stage` that `state.md` holds right after the step, as `git commit -m "<subject>" --trailer "Factory-Stage: <stage>"`, and says that a step commit with no trailer makes the ledger's stage minutes partial. |
| AC22 | [reading] | `stages/7-merge.md` has a step between 7.1 and 7.2, run only after the gate of 7.1 passes: run `pnpm factory:ledger <id>` in the worktree; on exit 0, commit `ledger.md` with `Factory-Stage: pr`, push, then go to 7.2; on exit 1, show the owner the printed line once, in the next message, and go on to 7.2, but when the branch holds a `ledger.md` from an earlier run, first remove it with `git rm`, commit with `Factory-Stage: pr` and push, so the merge carries no ledger. A job that comes back to step 7 runs the step again. *Abandoning* runs no ledger. |
| AC23 | [reading] | `format.md`'s *Pack* table has a `ledger.md` row, written by `pnpm factory:ledger` and committed by the foreman, linking to `formats/ledger.md`. `formats/ledger.md` gives `v: 1`, each frontmatter key with its unit and meaning, the `partial` key and the keys it can list, the tables below the frontmatter, and the rule that later versions only add keys. `package.json` has `"factory:ledger": "node scripts/factory-ledger.mjs"`. |
| AC24 | [reading] | `docs/wiki/factory/overview.md`, `pack.md` and `stages.md` carry the changes `context.md` lists under `## Wiki pages`. `GLOSSARY.md`'s `## Factory` group has ledger, step commit, machine time and partial, each with an `_Avoid_` line, and the step commit's entry keeps it apart from **Step**. The ADR that `context.md` lists under `## New ADR` is in `docs/adr/`. |

## Out of scope

- A report or comparison across jobs, and any UI ([Q1](questions.md)).
- Ledgers for jobs that ended before slice 1 merged, and for abandoned jobs ([Q1](questions.md), [Q7](questions.md), [Q12](questions.md)).
- A run when the PR opens, and a failed run that stops the merge ([Q12](questions.md) options b and c).
- Deleting the job log or the rest of `factory/state/<id>/` after the merge ([Q14](questions.md)).
- A working-minutes column per stage: [Q10](questions.md)'s answer shows the stage minutes and the owner wait beside them.
- Splitting the size into code and docs, and counting the pack ([Q15](questions.md) options b and c).
- Trailers on builder, test-writer and diagnosis commits: only step commits carry one ([Q8](questions.md)).
- Counts of subagent runs, and tokens per single run.
- Fast mode and the US-only price multiplier, which the log doesn't record (#545 *Out of scope*).

## Risk

The diff adds a Node script under `scripts/`, its test under `tests/`, one `package.json` script and a new `formats/ledger.md`, and changes the factory skill, `format.md`, the wiki pages and `GLOSSARY.md`, with a new ADR. It touches no file under `src/`, `src-tauri/` or `extension/`. No row of `.claude/skills/factory-review/risk.md` above *Low* matches: *Stored data* names the app's storage and saved types, and `ledger.md` is a pack file; *User data loss* names a user's notes, recordings and markdown files, and the script writes only `ledger.md` in the pack (AC18, AC19). Tier: **low**.

## Assumptions

- A1: `git rebase origin/main` at step 6.1 or 7.1 keeps each step commit's author date and its `Factory-Stage` trailer. probe needed: a temporary repository with commits made with `GIT_AUTHOR_DATE` and a trailer, `origin/main` moved two commits, `git rebase origin/main`, then a compare of `git log --format='%ad %(trailers:key=Factory-Stage,valueonly)'` before and after. AC3 tests the same in the gate.
- A2: The order of the log lines by `time` is the real order of a `stop`, the next `prompt` and a `claim`, though hooks append on their own. A line's `time` is taken at its append (.claude/hooks/factory-log.mjs:152, scripts/factory-claim.mjs:24), after a `Stop` hook's transcript read. probe needed: a script that prints, for each `factory/state/*/log.jsonl` in the main checkout, only the count of lines whose `time` is lower than the line before, and the count of `prompt` lines whose `time` is lower than that of the last `stop` of the same session before them in the file.
- A3: A `tokens` entry's `above` counts are a subset of its totals, and the counts above a higher tier are a subset of those above a lower one, so the cost takes base prices on the total minus the lowest tier's `above`, and each tier's prices on its `above` minus the next tier's. settled: .claude/hooks/factory-log.mjs:287 (every call adds to the model's totals) and .claude/hooks/factory-log.mjs:292 (a call adds to each tier whose threshold its prompt size is above).
- A4: A commit pushed to the PR branch right before `gh pr merge --squash` is part of the merge, and no required check holds the merge. probe needed: `gh api repos/<owner>/<repo>/branches/main/protection` and `gh api repos/<owner>/<repo>/rulesets` (on 2026-12-13: "Branch not protected" and `[]`), then, on a throwaway PR, a push followed at once by `gh pr merge --squash`, and a check that the merged commit's tree holds the pushed file.
- A5: The model names in the log are keys of the job's pinned `prices`. settled: docs/factory/545-factory-record-each-jobs-numbers/proof.md:227 (#545 A17 holds; the `<synthetic>` lines it notes become `unknown` with 0 tokens, which AC12 covers).
- A6: Builder, test-writer and diagnosis commits carry no trailer, so only step commits split the stage minutes. settled: .claude/agents/factory-builder.md:49, .claude/agents/factory-test-writer.md:35 and .claude/skills/factory/stages/diagnosis.md:10 name no trailer.
- A7: Each builder, test-writer and diagnosis commit changes a file outside the job's pack, and only the foreman's step commits change nothing but pack files, so a pack-only commit with no trailer is a step commit that lacks one (AC2). probe needed: for the job branches still in the local `git log --all` (#518, #545), list each commit's subject and whether every path it changes is under `docs/factory/`, and check that each pack-only commit has a step commit's subject. Seen: 68a056a8 "factory 545: build round 1, gate passed" changes only `build.md`.
- A8: Each tier price in a pinned table is at least the base price of the same field, so tokens priced at base prices when `above` is missing give a lower bound (AC12). probe needed: a script that checks, for each `prices` line in `factory/state/*/state.md` and for `factory/state/prices.md`, that each `above` price is at least the base price, and prints only the count of fields that are not.
- A9: The "intake" of Q9 is the author date of the job branch's oldest commit, intake's step commit, since the foreman commits after each step. settled: .claude/skills/factory/SKILL.md:37.
- A10: [Q10](questions.md)'s "the owner wait inside that stage from the log" means the `stage` of the `stop` that started the gap, and [Q1](questions.md)'s tokens per stage "from slice 1's job log" mean the `stage` of the line that carries them. A gap can't span two stages, because only the foreman writes `state.md` and its turn has ended. settled: docs/factory/547-slice-2-the-ledger/questions.md:42 and docs/factory/545-factory-record-each-jobs-numbers/spec.md:163 (#545 A15: only the foreman writes `state.md`).
