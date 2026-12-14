---
tier: low
blocking: []
findings:
  F1: dropped
  F2: follow-up
  F3: follow-up
---
## Verdict

Tier low. No blocking findings. Two follow-ups, both smells in `scripts/factory-ledgers.mjs`, filed in [#566](https://github.com/dhruvsaxena1998/myna/issues/566).

The diff touches no row of `risk.md`: no stored data of the app, no names a build looks up, no concurrency, sandbox, permissions or signing, IPC, background work, extension or shared frontend state. It is dev tooling: a read-only script, its tests, one `package.json` line and two wiki lines.

Reviewed range: `34fe583e..62af5c17`, without the pack.

## Frozen tests

`node scripts/frozen-tests.mjs`: 12 frozen tests unchanged.

## Spec

The reviewer's restatement matches Q1. AC1 to AC11 and AC13 are done, and the 12 frozen tests pass. AC12 is done: `package.json:21` has the entry, and `docs/wiki/factory/overview.md` has the line under *How it works today* and the decision under *Decisions*, citing Q8 and Q21.

### F1: A success line `ledgers: wrote <file>` that no criterion asks for

- axis: spec
- where: scripts/factory-ledgers.mjs:243
- failure: a successful `--csv out.csv` run prints `ledgers: wrote out.csv` to stderr; no criterion defines it.
- impact: one extra stderr line — the owner — every `--csv` run
- source: none
- ruling: dropped. `design.md` step 7 asks for it ("Else print `ledgers: wrote <file as given>` to stderr"), so the line is in the reviewed design, and it goes to stderr, so the tables the criteria check are unchanged.

## Standards

No rule of `CODE_STANDARDS.md` has `paths` that match `scripts/*.mjs`, so the reviewer checked the smells only.

### F2: The git environment and git call are copied a third time

- axis: standards
- where: scripts/factory-ledgers.mjs:207-209
- failure: the expression that strips `GIT_*` variables repeats `scripts/factory-state.mjs:23` and `scripts/factory-ledger.mjs:43`, with a third `spawnSync("git", …)` wrapper; a change to it needs three edits.
- impact: the copies drift apart — whoever edits the factory scripts — when git or hook handling changes
- source: Duplicated code
- ruling: follow-up (#566).

### F3: The job table's columns live in four parallel lists

- axis: standards
- where: scripts/factory-ledgers.mjs:135-147
- failure: `JOB_KINDS`, `nums`, `stars` and `header` are joined only by index, with a hidden `+2` offset in `column(i)`; adding a column means four edits, and a missed one puts a star or unit on the wrong column.
- impact: a wrong star or unit after a later edit — whoever adds a ledger field — each time the table changes
- source: Data clumps
- ruling: follow-up (#566).

## Correctness

No findings. The reviewer ran the 12 frozen tests (all pass) and ran the script with `--csv` on #547's real ledger. It checked by reading: dates that roll over are refused, halves round up on the decimal value, median stars follow AC3, a ledger path that is a folder is left out with one fixed line, damaged frontmatter never reaches the output, `writeAtomic` removes its temporary file on a failed write, and a relative `--csv` path resolves from `INIT_CWD`.

## Manual checks

None.
