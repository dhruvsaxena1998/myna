---
frozen: d8ebf21e80ed5a7e4e90b6f762a7306bed4a1daf
signed: reviewer
---

12 `[test]` criteria: 12 tests red, 0 `already true`. No row needs the owner.

Every test is red because `scripts/factory-ledgers.mjs` is a stub that throws `not built`, so each run exits 1 with no table and no CSV. To check that the tests themselves are right, they also ran against a throwaway build written from `design.md`, which is not committed. All 12 passed against it. Each of these mutations of that build failed at least one test: binary rounding (`Math.round(x * 10)`), a local date in place of the UTC one, a total of the raw numbers, a median of the raw numbers rounded after (added after the sign-off: AC2's even fixture now has middle values whose shown median differs from the raw one, 61.8 and 63.6 minutes and $1.004 and $1.005), no star on a tied median, `INIT_CWD` ignored, a plain `writeFileSync` in place of `writeAtomic`, a temporary file left behind after a failed rename, no `NAME` filter on `partial`, an error message on the left-out line, no strict `started` form, a share of `cost.total`, no footnote under the stage table, folders sorted as text, and no header-only CSV when no ledger shows.

What the builder needs to know:

- **The seam.** Each test runs `node scripts/factory-ledgers.mjs [args]` with `spawnSync`, from a temporary git repository with a space in its path. The run drops the caller's `GIT_*` and `INIT_CWD`, and sets `TZ=Asia/Kolkata`, so a date in local time is caught. Only AC6's relative-path case sets `INIT_CWD`, to the repository's `docs/`.
- **The ledgers** are version 1 frontmatter lines in the shape `scripts/factory-ledger.mjs` `render` writes: `v`, `id`, `computed`, `started`, `head`, `prices`, `partial`, `minutes`, `stages`, `owner_wait`, `tokens`, `cost`, `counts`, `size`, then a body.
- **How a table line is read.** Cells are split on two or more spaces, or on `|`. A `*` one space after its number joins it, and a comma between thousands is dropped. A job row is the line whose first cell is `<id> <slug>` (`#` before the id, or `-` in place of the space, is allowed). The tests read the last 10 cells as the numbers, so `Total` and `Median` must have 11 cells (their `Started` cell empty) and a job row 12. The stage rows are the lines whose first cell is a stage name, with 5 cells: stage, hours, owner wait, cost, share. The stage table comes after the job table's `Median` row. The footnote is a line that is exactly `* partial: a lower bound` once trimmed. It counts under the job table when it is between `Median` and the `spec` row, and under the stage table when it is after the `pr` row. Tables and footnotes go to stdout.
- **The CSV** is split on commas, as the fixtures hold no comma or quote. It has 28 columns: the 13 of AC5, then `<stage>_minutes` and `<stage>_cost` for each stage in turn, as `design.md` *The CSV* orders them, then `partial`. The tests check the header's count of columns, not its names. Stage minutes are written as `String(n)`, stage costs with four decimals, `0.0000` for a stage `cost.stages` doesn't list.
- **One-line messages.** A left-out ledger: exactly one line of stdout and stderr together holds its folder name (`<id>-<slug>`). A failed CSV write: stderr is exactly one line, which matches `/csv/i` and `/\bnot\b/i` and holds no error code (`/E[A-Z]{3,}/`), no `Error` and no stack. The no-ledger line matches `/no ledger/i`, and it is the only line when no `docs/factory/*/ledger.md` exists. A wrong argument: stdout is empty and stderr is one line that matches `/usage/i`. Outside a git repository: one line in all, matching `/git/i`. A successful `--csv` run may print a line to stderr, as `design.md` does.
- **Read-only checks.** AC10 compares `snapshot` (from `tests/factory-log-fixtures.mjs`) of the whole repository before and after each run. AC6 and AC10 make the write fail with a path in a missing folder, a path that is a folder, and an existing CSV in a folder set to `chmod 555`. AC7 and AC10 make a ledger unreadable with `chmod 000`. The tests that use `chmod` fail with a clear message when run as root (A7).
- **AC11's canary** is `CANARY 565`, matched case-insensitively. It is a `head` and body that are not read, a `cost.stages` key that is not a stage, an item of `partial` (the ledger still shows, with `owner_wait` its only partial key), and, in ledgers that are left out, a number, `started` (quoted and unquoted), a stage name, `v`, the whole `partial` line, and JSON lines whose parse error repeats them.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC1: one row per ledger, in job id order, with its numbers` | `scripts/factory-ledgers.mjs` is a stub that throws `not built`: exit 1, no rows |
| AC2 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC2: the totals and medians match the rows` | the stub throws: exit 1, no `Total` or `Median` row |
| AC3 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC3: partial numbers, and the totals and medians that use them, have a star` | the stub throws: exit 1, no rows |
| AC4 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC4: the stage table sums each stage across ledgers` | the stub throws: exit 1, no stage table |
| AC5 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC5: the CSV holds the rows in raw units with the partial keys` | the stub throws: exit 1, no CSV written |
| AC6 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC6: a CSV that can't be written prints one line and exits 1` | the stub throws: no CSV on a writable path, and a stack on stderr in place of one line |
| AC7 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC7: a ledger that can't be read is named on one line and the others print` | the stub throws: exit 1, no row for the good ledger, no line naming a left-out one |
| AC8 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC8: a ledger from a later version reads as version 1` | the stub throws: exit 1, no row for either version |
| AC9 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC9: with no ledger to show, one line and exit 0` | the stub throws: exit 1, no no-ledger line, no header-only CSV |
| AC10 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC10: no run changes a file other than its CSV` | the stub throws: exit 1 on a run that must succeed, and no CSV on the `--csv` run |
| AC11 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC11: no canary text reaches the output or the CSV` | the stub throws: exit 1, no row for the good ledger, no CSV |
| AC12 | [reading] | – | – |
| AC13 | [test] | `tests/factory-ledgers.node-test.mjs`, `AC13: wrong arguments and no git repository print one line, write nothing and exit 1` | the stub throws: stderr is a stack, not one usage line |

## Stubs

- `scripts/factory-ledgers.mjs`: the whole script, `throw new Error("not built");`. The build replaces it. The `package.json` entry (AC12) is not stubbed; the builder adds it.
