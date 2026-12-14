# Design

One Node script that uses only Node's built-in modules and the helpers of `scripts/factory-state.mjs`, one test file, a `package.json` entry and a wiki line. Words are defined in [context.md](context.md#glossary). Where an open question is non-blocking, this design takes its recommended option: [Q10](questions.md) (a), [Q11](questions.md) (a), [Q12](questions.md) (a).

## Outputs

| File | What |
|---|---|
| `scripts/factory-ledgers.mjs` | `pnpm factory:ledgers [--csv <file>]`. Reads `docs/factory/*/ledger.md` in the checkout it runs from, prints the tables, and writes the CSV file when asked (AC1 to AC11). |
| `tests/factory-ledgers.node-test.mjs` | The tests the spec names, one `test("AC<n>: …")` each. `pnpm test:unit` runs them (A4). |
| `package.json` | `"factory:ledgers": "node scripts/factory-ledgers.mjs"`, after `factory:ledger` (AC12). |
| `docs/wiki/factory/overview.md` | One line under *How it works today*, after the ledger line, and one decision under *Decisions* (AC12; `context.md`, *Wiki pages*). |

No change to `format.md`, `formats/ledger.md`, `GLOSSARY.md`, `README.md` or the factory skill. The command is not a step of a job, so no stage file names it.

## The script: `scripts/factory-ledgers.mjs`

A header comment in the style of `scripts/factory-ledger.mjs`: what it does, the issue (#565), what it reads and writes, and "Node's built-in modules only".

1. **Arguments.** No argument, or `--csv <file>`. Anything else, or `--csv` with no file: print `ledgers: usage: pnpm factory:ledgers [--csv <file>]` to stderr and exit 1. Resolve `<file>` against the current folder.
2. **The checkout.** `git rev-parse --show-toplevel` from the current folder, with `spawnSync`, arguments as a list, `GIT_*` variables dropped and a time limit, as `factory-ledger.mjs` does. When it fails: print `ledgers: not in a git repository` and exit 1.
3. **Find the ledgers.** List the folders of `<root>/docs/factory/` whose name matches `^(\d+)-(.+)$` and that hold a `ledger.md`. A missing `docs/factory/` is no ledger. Sort by the id as a number (AC1).
4. **Read each ledger** (*Reading a ledger*). A ledger that fails is left out: print `ledgers: left out docs/factory/<folder>/ledger.md: can't read its frontmatter` to stderr. The line never holds an error message or a value from the file (AC7, AC11).
5. **No row.** When no ledger was found, or every one was left out, print `ledgers: no ledger to show` and exit 0 (AC9).
6. **Print** the job table, then an empty line, then the stage table, to stdout (*The tables*).
7. **The CSV.** With `--csv`, build the text (*The CSV*) and write it with `writeAtomic` from `factory-state.mjs`: a temporary file beside the target, then a rename, and the temporary file removed when either fails. When it throws: print `ledgers: the CSV was not written` to stderr and exit 1 (AC6, AC10, [Q12](questions.md)). Else print `ledgers: wrote <file as given>` to stderr.
8. Exit 0.

An `uncaughtException` handler prints `ledgers: failed` to stderr and exits 1. It never prints the error's message or stack, which can hold a line of input (AC11).

The script writes nothing but the CSV and its temporary file (AC10). It reads no file outside `docs/factory/` and makes no network call ([Q8](questions.md)).

## Reading a ledger

Use `frontmatter` and `field` from `scripts/factory-state.mjs` (A3). A ledger is read only when every check below passes. One check that fails leaves the whole ledger out ([Q10](questions.md)).

| Key | Check | Kept |
|---|---|---|
| `v` | a whole number of 1 or more; a higher version reads the same (AC8) | nothing |
| `started` | a date that `Date.parse` reads, after `field` strips its quotes | the date, as an ISO string from `new Date(…).toISOString()`, never the raw text |
| `partial` | a line of the form `[a, b]` or `[]` | each item that matches `NAME` from `factory-state.mjs`; any other item is dropped (AC11) |
| `minutes` | JSON; `total`, `owner_wait`, `machine` and `unknown` are finite numbers | those four |
| `stages` | JSON object; for each of `STAGES` from `factory-state.mjs`, `minutes` and `owner_wait` are finite numbers | those, per stage |
| `cost` | JSON; `total` is a finite number; `stages`, when there, is an object whose values for `STAGES` are finite numbers when present | `total`, and the cost of each of `STAGES`, 0 when not listed (A2) |
| `counts` | JSON; `spec_review_cycles`, `build_rounds` and `questions.owner` are whole numbers of 0 or more | those three |
| `size` | JSON; `added` and `removed` are whole numbers of 0 or more | those two |

Other keys, and other fields inside these keys, are not read (AC8; `formats/ledger.md`, *Versions*). Stage keys other than `STAGES` are not read either. The id and slug come from the folder name, which matched `^(\d+)-(.+)$`.

Wrap the read of one ledger in a `try`, so a `JSON.parse` that throws or a file that can't be read leaves that ledger out, with the line of step 4.

## The tables

Plain text with columns padded to their widest cell, two spaces apart, a header line, and numbers right-aligned.

**The job table** (AC1 to AC3). Columns, in this order: `Job` (`<id> <slug>`), `Started` (`YYYY-MM-DD`, the UTC date), `Total h`, `Owner wait h`, `Machine h`, `Unknown h`, `Cost`, `Spec reviews`, `Build rounds`, `Owner answers`, `Added`, `Removed`.

- Hours: minutes / 60, rounded to one decimal, always shown with one decimal (`21.6`). Cost: `$` and two decimals (`$56.16`).
- `*` follows the number: owner wait when `partial` has `owner_wait`, machine time when it has `machine_minutes`, cost when it has `cost`. No other column has a mark. A partial key with no column here adds no mark.
- Keep each cell's rounded number and its mark. `Total` sums the rounded numbers of the column, rounds to the column's decimals, and has `*` when one summed cell has `*`. `Median` sorts the rounded numbers. With an odd count it takes the middle one; with an even count, the mean of the two middle ones, rounded to the column's decimals. It has `*` when a cell it took has `*`. When two cells have the same number and only one has `*`, the sort puts the marked cell first, so the result is the same on every run. Both rows leave `Started` empty (AC2).
- Under the table, `* partial: a lower bound` when one cell of the table, `Total` and `Median` included, has `*` (AC3).

**The stage table** (AC4, [Q7](questions.md), [Q11](questions.md)). Columns: `Stage`, `Hours`, `Owner wait h`, `Cost`, `Share`. One row per stage of `STAGES`, in that order.

- Sum the raw minutes and dollars across the rows, then round: hours with one decimal, dollars with two.
- `Share`: the stage's summed cost over the sum of every stage's summed cost, as a whole percent (`48%`). `0%` when that sum is 0.
- `*`: on `Hours` when a ledger has `stage_minutes`; on `Owner wait h` when a ledger has `owner_wait`; on `Cost` and `Share` when a ledger has `cost`.
- Under the table, the same `* partial: a lower bound` line when one of its cells has `*`.

## The CSV

Comma-separated, `\n` line ends, a header line, then one line per row in the job table's order. No total or median line (AC5, [Q9](questions.md)).

Columns: `id`, `slug`, `started` (the ISO string kept in *Reading a ledger*), `total_minutes`, `owner_wait_minutes`, `machine_minutes`, `unknown_minutes` (the ledger's numbers, as `String(n)`), `cost` (`toFixed(4)`), `spec_review_cycles`, `build_rounds`, `questions_owner`, `lines_added`, `lines_removed`, then for each stage of `STAGES`, `<stage>_minutes` and `<stage>_cost` (`toFixed(4)`), then `partial`: the kept partial keys joined by a space. No cell has `*`.

The slug matched `^(\d+)-(.+)$` from a folder name. Quote a cell in double quotes, with each inner `"` doubled, when it holds a comma, a quote or a line end.

## The tests: `tests/factory-ledgers.node-test.mjs`

- A header comment in the style of `tests/factory-ledger.node-test.mjs`: run with `pnpm test:unit`, what it tests, and how each test builds its folder.
- Each test makes a temporary folder with `tempDir` from `tests/factory-log-fixtures.mjs`, runs `git init` in it, and writes `docs/factory/<id>-<slug>/ledger.md` files from a helper that renders a version 1 frontmatter the way `scripts/factory-ledger.mjs` `render` does (A1), with overrides per test. `test.after(cleanup)`.
- Run the script with `spawnSync(process.execPath, [script, ...args], { cwd })`, with the caller's `GIT_*` variables dropped.
- AC10 uses `snapshot` from `tests/factory-log-fixtures.mjs` before and after each run. AC6 and AC10 make the CSV write fail with a path in a missing folder, and with a path that is a folder. AC7 uses `chmod 000` for the unreadable file.
- AC11 uses one canary string, such as `CANARY-565`, and checks that it is in none of stdout, stderr and the CSV.

## Order of steps

1. The test file, red: every `AC<n>` test fails because the script is missing.
2. `scripts/factory-ledgers.mjs` and the `package.json` entry, until `node --test tests/factory-ledgers.node-test.mjs` is green.
3. Run `pnpm factory:ledgers` in the worktree, and record that it prints one row for 547 and leaves no ledger out (A5).
4. The wiki lines of `context.md`, *Wiki pages*.
5. `pnpm test:unit` and `pnpm check`.
