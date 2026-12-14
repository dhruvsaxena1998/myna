---
id: 565
title: "Slice 3: a summary of every job's ledger"
issue: https://github.com/dhruvsaxena1998/myna/issues/565
created: 2026-12-14
---
## Summary

A new command, `pnpm factory:ledgers`, reads the frontmatter of every [ledger](context.md#glossary) in the checkout it runs from. It prints one row per job, the totals and medians, and a table per [stage](context.md#glossary). With `--csv <file>` it also writes the rows as CSV. It writes no other file and makes no network call. Charts, a dashboard, ledgers for past jobs and any change to how ledgers are written stay out ([Q1](questions.md)). Low risk, 12 criteria: 11 by test, 1 by reading.

## Problem

Each job's ledger sits in its own pack, `docs/factory/<id>-<slug>/ledger.md`. To compare jobs, the owner opens the ledgers one by one. So the owner can't see whether a change to the factory makes jobs faster, cheaper or lighter on the owner ([Q1](questions.md)). For example, #547 spent $27 of its $56 in the spec review, and today nothing shows whether other jobs spend their money the same way ([Q7](questions.md)).

## What changes

- `pnpm factory:ledgers` prints a table with one row per ledger, in job id order. Each row shows the job id and slug, the start date, the total time, the [owner wait](context.md#glossary), the [machine time](context.md#glossary), the unknown time, the cost, the spec review cycles, the build rounds, the questions the owner answered, and the lines added and removed. Hours have one decimal and dollars have two ([Q4](questions.md)).
- Under the rows, a `Total` row and a `Median` row ([Q1](questions.md)).
- A number that its ledger marks [partial](context.md#glossary) has a `*` after it. One line under the table says `* partial: a lower bound`. A total or median that used a partial number has the `*` too ([Q5](questions.md), [Q6](questions.md)).
- A second table has one row per stage: the hours, the owner wait and the cost summed across jobs, and each stage's share of the cost ([Q7](questions.md)).
- With `--csv <file>`, the command also writes the rows to that file in raw units: minutes, and dollars with four decimals. Each row adds the minutes and cost per stage, and a `partial` column with the ledger's partial keys ([Q9](questions.md), [Q5](questions.md)).
- A ledger whose frontmatter can't be read is left out, and one line names its pack folder. The other ledgers still print. With no ledger, the command prints one line and exits 0 ([#565](https://github.com/dhruvsaxena1998/myna/issues/565)).
- A ledger that a later format version wrote still reads, because later versions only add keys ([formats/ledger.md](../../../.claude/skills/factory/formats/ledger.md), *Versions*).
- The factory wiki's overview page lists the command.

How: [design.md](design.md).

## Must never happen

- **The command changes a file other than the CSV file it was asked for.** It reads ledgers and writes nothing else ([#565](https://github.com/dhruvsaxena1998/myna/issues/565); [Q1](questions.md): no change to how ledgers are written; [Q8](questions.md)). Class: data loss. Failure model, from the issue and Q8: the command only reads the ledgers in its checkout. The one file it writes is the `--csv` file. A ledger it can't read is left out, and the run goes on. A CSV write that fails prints one line and exits 1, and leaves nothing at the CSV path ([Q12](questions.md), open, non-blocking). Failure states:
  - a run with no `--csv`: [AC10](#the-command-is-read-only-and-shows-no-text);
  - a ledger that is unreadable, damaged or has no frontmatter: [AC7](#ledgers-that-dont-read), [AC10](#the-command-is-read-only-and-shows-no-text);
  - a CSV write that fails: [AC6](#the-csv), [AC10](#the-command-is-read-only-and-shows-no-text);
  - a CSV file that is already there: [AC6](#the-csv).
- **Text from a prompt, a message or a tool is shown or written.** The command shows numbers, dates, stage names, partial keys and pack folder names only ([Q2](questions.md)). Class: security. Failure model: a ledger holds numbers only when `pnpm factory:ledger` wrote it, but a person can edit one by hand, or a merge can damage it. A value that does not have its expected type is never printed: the ledger is left out (AC7), or, in the `partial` list, the value is dropped. An error message is never printed. Failure states:
  - text in place of a number, a date or a stage name in a key the tables read: [AC7](#ledgers-that-dont-read), [AC11](#the-command-is-read-only-and-shows-no-text);
  - text in the `partial` list: [AC11](#the-command-is-read-only-and-shows-no-text);
  - a frontmatter line that fails to parse, whose error message would repeat the input: [AC7](#ledgers-that-dont-read), [AC11](#the-command-is-read-only-and-shows-no-text).

## Acceptance criteria

### The table

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given ledgers in `docs/factory/9-a/`, `docs/factory/547-b/` and `docs/factory/60-c/`, `pnpm factory:ledgers` exits 0 and prints one row per ledger, in job id order by number: 9, 60, 547. Each row shows the id and slug from the pack folder name, the UTC date of `started`, `minutes.total`, `minutes.owner_wait`, `minutes.machine` and `minutes.unknown` in hours with one decimal, `cost.total` in dollars with two decimals (`$56.16`), `counts.spec_review_cycles`, `counts.build_rounds`, `counts.questions.owner`, `size.added` and `size.removed`. Proved by: tests/factory-ledgers.node-test.mjs, AC1: one row per ledger, in job id order, with its numbers. |
| AC2 | [test] | Under the rows, the `Total` row holds the sum of each number column, and the `Median` row holds its median. Both are computed from the rounded numbers the rows show. With an even count of rows, the median is the mean of the two middle values, rounded to the column's decimals. The start date column is empty in both rows. Proved by: tests/factory-ledgers.node-test.mjs, AC2: the totals and medians match the rows. |
| AC3 | [test] | A ledger with `owner_wait` in its `partial` list shows `*` after its owner wait, `machine_minutes` puts `*` after its machine time, and `cost` puts `*` after its cost. A `Total` cell has `*` when a number it sums has `*`. A `Median` cell has `*` when its middle value, or one of its two middle values, has `*`. The line `* partial: a lower bound` shows once under the table when a cell has `*`, and not when no cell has. Total time, unknown time and the counts never have `*`. Proved by: tests/factory-ledgers.node-test.mjs, AC3: partial numbers, and the totals and medians that use them, have a star. |
| AC4 | [test] | A second table has one row per stage, in the order `spec`, `enrich`, `proof`, `tests`, `build`, `review`, `pr`. Each row shows the sum across ledgers of `stages.<stage>.minutes`, of `stages.<stage>.owner_wait` and of `cost.stages.<stage>` (0 for a ledger that lists no cost for that stage), and the stage's share of the summed cost of all stages. A cell has `*` when a ledger in its sum has `stage_minutes` (for the time), `owner_wait` (for the owner wait) or `cost` (for the cost and the share) in its `partial` list. Proved by: tests/factory-ledgers.node-test.mjs, AC4: the stage table sums each stage across ledgers. |

### The CSV

| AC | Check | Criterion |
|---|---|---|
| AC5 | [test] | `pnpm factory:ledgers --csv <file>` prints the same tables, and writes `<file>` with a header line, then one line per row in job id order, and no total or median line. Each line has the id, the slug, `started` as the ledger holds it, the four values of `minutes` as the ledger holds them, `cost.total` with four decimals, the three counts, the lines added and removed, then the minutes and the cost of each stage, then a `partial` column. The `partial` column lists every key of the ledger's `partial` list that is a name, keys a later version added included. No cell has `*`. Proved by: tests/factory-ledgers.node-test.mjs, AC5: the CSV holds the rows in raw units with the partial keys. |
| AC6 | [test] | An existing `<file>` is replaced by the new CSV. When `<file>` can't be written (its folder is missing, or it is a folder), the command prints the tables, then one line that says the CSV was not written, and exits 1. Proved by: tests/factory-ledgers.node-test.mjs, AC6: a CSV that can't be written prints one line and exits 1. |

### Ledgers that don't read

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | A ledger that can't be read is left out, and the command prints one line that names its pack folder. The other ledgers still print, and the command exits 0. These cases are each a ledger that can't be read: a file the command has no permission to read; no frontmatter; no `v`, or a `v` that is not a whole number of 1 or more; a key the tables read that is missing or is not valid JSON; and a value in such a key that is not a number where a number goes. Proved by: tests/factory-ledgers.node-test.mjs, AC7: a ledger that can't be read is named on one line and the others print. |
| AC8 | [test] | A ledger with `v: 2`, a key that version 1 doesn't have, a field added inside `minutes` and an unknown key in its `partial` list prints the same row as the same ledger with `v: 1`. Its unknown partial key adds no `*`. Proved by: tests/factory-ledgers.node-test.mjs, AC8: a ledger from a later version reads as version 1. |
| AC9 | [test] | With no `docs/factory/*/ledger.md` in the checkout, the command prints one line that says there is no ledger, and exits 0. When every ledger is left out, it prints the line for each one, then the same no-ledger line, and exits 0. Proved by: tests/factory-ledgers.node-test.mjs, AC9: with no ledger to show, one line and exit 0. |

### The command is read-only and shows no text

| AC | Check | Criterion |
|---|---|---|
| AC10 | [test] | A snapshot of the checkout before and after each of these runs differs only in the CSV file: a run with no `--csv`, a run with `--csv`, a run with a ledger left out, and a run whose CSV write fails. After the failed write, the command has left no new file at the CSV path or beside it. Proved by: tests/factory-ledgers.node-test.mjs, AC10: no run changes a file other than its CSV. |
| AC11 | [test] | A canary string in a ledger, put in place of a number, of `started`, of a stage name and of a `partial` key, and a canary in a frontmatter line that fails to parse, never shows on stdout, on stderr or in the CSV. Proved by: tests/factory-ledgers.node-test.mjs, AC11: no canary text reaches the output or the CSV. |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC12 | [reading] | `package.json` has `"factory:ledgers": "node scripts/factory-ledgers.mjs"`, and `docs/wiki/factory/overview.md` has a line under *How it works today* that says what `pnpm factory:ledgers` prints and writes, with links to this pack and to #565. |

## Out of scope

- Charts, HTML or a live dashboard ([Q1](questions.md)).
- Ledgers for past jobs, and any change to how `pnpm factory:ledger` computes or writes a ledger ([Q1](questions.md), [Q3](questions.md)).
- The check of `formats/ledger.md` *Stale*, and any network call. A stale ledger prints as it is ([Q8](questions.md)).
- Ledgers outside the checkout the command runs from, such as another worktree's ([Q8](questions.md)).
- Token counts, the cost per model or per subagent type, and the owner wait by reason. The rows show what [Q4](questions.md) lists, and the CSV adds what [Q9](questions.md) lists.
- A filter by date, id or stage.

## Risk

No row of `.claude/skills/factory-review/risk.md` matches. The change adds a dev script that only reads, its tests, a `package.json` script entry and a wiki line. It touches no stored data of the app, no IPC and no frontend state. Tier: low.

## Assumptions

- A1: Each ledger that `pnpm factory:ledger` writes has `v`, `started`, `partial`, `minutes`, `stages`, `cost`, `counts` and `size` on one frontmatter line each, with `partial` as a YAML flow list of names and the others after `v` as one line of JSON. settled: scripts/factory-ledger.mjs:673-690
- A2: `cost.stages` lists only the stages that have a cost, so a stage it doesn't list costs 0. settled: .claude/skills/factory/formats/ledger.md, *Frontmatter*, the `tokens` and `cost` items ("A breakdown lists only the keys that have counts")
- A3: `frontmatter` and `field` of `scripts/factory-state.mjs` read a ledger's frontmatter lines. `field` cuts a value at ` #`, which no number, date or name in a ledger holds. settled: scripts/factory-state.mjs:33-47
- A4: `pnpm test:unit` runs every `tests/*.node-test.mjs`, so the gate runs the new test file with no change to the gate. settled: package.json:16, .claude/factory/config.md:43
- A5: The one real ledger today, `docs/factory/547-slice-2-the-ledger/ledger.md`, reads with no error. probe needed: run `pnpm factory:ledgers` in the worktree after the build, and check that it prints one row for 547 and no line that leaves a ledger out.
