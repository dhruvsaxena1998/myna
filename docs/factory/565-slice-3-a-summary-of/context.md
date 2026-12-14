# Context

## Decisions and ADRs

- [questions.md](questions.md) Q1: the confirmed goal, one command that shows every job's ledger side by side, and what was not asked. Q4: the row's columns and units. Q5: `*` for a partial number, and the CSV's `partial` column. Q6: totals and medians count every row and carry the `*`. Q7: the stage table. Q8: the ledgers of the checkout it runs from, read as they are, with no stale check. Q9: the CSV's columns. Q2 and Q3: the shared decisions of #546. Q10: a damaged ledger is left out whole. Q11: the stage table's units. Q12: the CSV is replaced through a temporary file and a rename. Q13 to Q21, Q23 and Q24: the spec review's fixes, which the owner kept (Q25). Q22: with `--csv` and no ledger to show, the CSV holds the header line only.
- [#546](https://github.com/dhruvsaxena1998/myna/issues/546) *Shared decisions*: no prompt, message or tool text is stored or shown, which the second *Must never happen* item keeps.
- [`docs/adr/0007-factory-ledger-committed-at-the-merge.md`](../../adr/0007-factory-ledger-committed-at-the-merge.md): every merged job has one final `ledger.md` in its pack, which is why reading `docs/factory/*/ledger.md` finds every job's numbers.
- [`docs/adr/0006-factory-numbers-from-hooks-and-transcripts.md`](../../adr/0006-factory-numbers-from-hooks-and-transcripts.md): where the ledger's numbers come from, and why some are partial.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: ledger keys are only added, so a reader of version 1 keys reads a later ledger (AC8).

## Glossary terms from `GLOSSARY.md`

- **Ledger** and **Partial** (`## Factory`): what the command reads, and the mark it turns into `*`.
- **Owner wait** and **Machine time** (`## Factory`): two of the row's columns, as the ledger computes them.

## Code

- [`.claude/skills/factory/formats/ledger.md`](../../../.claude/skills/factory/formats/ledger.md): the frontmatter contract the command reads: the keys, their units, the `partial` keys and *Versions*.
- [`docs/factory/547-slice-2-the-ledger/ledger.md`](../547-slice-2-the-ledger/ledger.md): the one real ledger today, the input of A5.
- [`scripts/factory-ledger.mjs`](../../../scripts/factory-ledger.mjs): `render` writes the frontmatter (A1), and the file is the house style for a factory script: the header comment, the fixed one-line errors, `git` through `spawnSync` with `GIT_*` dropped.
- [`scripts/factory-state.mjs`](../../../scripts/factory-state.mjs): `frontmatter`, `field`, `STAGES`, `NAME` and `writeAtomic`, which the new script reuses.
- [`tests/factory-ledger.node-test.mjs`](../../../tests/factory-ledger.node-test.mjs) and [`tests/factory-log-fixtures.mjs`](../../../tests/factory-log-fixtures.mjs): the house style for node tests named `AC<n>: …`, and `tempDir`, `cleanup` and `snapshot`.
- [`package.json`](../../../package.json): `test:unit` runs `tests/*.node-test.mjs`; it gains `factory:ledgers`.

## New ADR

None.

## Wiki pages

- `docs/wiki/factory/overview.md`: a line under *How it works today* on `pnpm factory:ledgers`, what it prints and that `--csv` writes the rows, and a decision under *Decisions*: it reads the ledgers of its own checkout as they are, with no stale check and no network call (Q8).

## Glossary

| Word | Meaning |
|---|---|
| Ledger | A factory job's numbers, `ledger.md` in its pack. See `GLOSSARY.md`, **Ledger**. |
| Partial | A mark on a ledger number whose events may not all be recorded: a lower bound. See `GLOSSARY.md`, **Partial**. In this job's tables it shows as `*`. |
| Owner wait | The time a job waits on the owner. See `GLOSSARY.md`, **Owner wait**. |
| Machine time | The time the job log shows as the factory's own work. See `GLOSSARY.md`, **Machine time**. |
| Unknown time | `minutes.unknown` of a ledger: time the job log can't place in owner wait or machine time ([formats/ledger.md](../../../.claude/skills/factory/formats/ledger.md)). |
| Stage | One of `spec`, `enrich`, `proof`, `tests`, `build`, `review`, `pr`: the running stages of `format.md`, *Runtime state*, and the keys of a ledger's `stages`. |
| Partial key | An item of a ledger's `partial` list, such as `owner_wait` or `cost` ([formats/ledger.md](../../../.claude/skills/factory/formats/ledger.md), *Partial*). |
| Partial key name | An item of the `partial` list that matches `^[A-Za-z0-9_:.-]{1,64}$`, `NAME` of `scripts/factory-state.mjs`. Any other item may be text, and is dropped. |
| Left out | A ledger the command can't read: it is in no row, total, median or CSV line, and one line names its pack folder. |
| Median | The middle value of a column's rounded numbers, or the mean of the two middle values when the count is even, rounded half up (AC2). |
