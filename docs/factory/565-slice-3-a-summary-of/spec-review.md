## Cycle 4 (final)

No review. The answers the pack didn't carry yet:

- Q22 (a): AC9 cites the owner's answer instead of an open question; `design.md` step 5 says a failed header-only write prints `ledgers: the CSV was not written` and exits 1, as AC6 does, and exit 0 otherwise; `context.md` lists Q22 as answered.
- Q25 (a): `design.md` and `context.md` say the owner kept the spec review's fixes Q13 to Q21, Q23 and Q24.

## Cycle 3 (focused, then full)

### Goal, in my words

- **Goal:** one command shows the owner the numbers of every finished job in this checkout side by side, with totals, medians and a split of time and money by stage, and writes the rows to a CSV on request, so the owner can tell whether a change to the factory makes jobs faster, cheaper or lighter on the owner.
- **Problem:** each job's numbers sit in their own pack, so comparing jobs means opening the ledgers one by one.
- **Not asked:** charts, HTML or a dashboard; numbers for past jobs; any change to how a ledger is written; the stale check; other worktrees' ledgers; a filter.
- **Unsure:** none; the CSV with no ledger to show is Q22, open and non-blocking, and the pack takes its option (a).
- **Against Q1:** no difference. The stage table comes from Q7 and "this checkout only" from Q8, both the owner's answers.

### Gaps

No gaps.

- Focused: the cycle 2 fixes (Q23, the `* partial` line under each table; Q24, `INIT_CWD` dropped in the test helper) hold against AC3, AC4, AC5, AC6, AC10 and *The tests*, so the check went on as a full one.
- Full: the 13 checks hold. Each way the two *Must never happen* items break at tier low names a criterion (MNH 1: AC6, AC7, AC9, AC10, AC13; MNH 2: AC5, AC7, AC11). The assumptions A1 to A4 and A6 match the code (`scripts/factory-state.mjs:33-47`, `:64-73`, `scripts/factory-ledger.mjs:673-690`, `package.json:16`); A5, A7 and A8 stay `probe needed`. Q22's label and impact line follow `formats/questions.md`.

### Notes for the builder

- AC9 with `--csv` whose header-only write fails: no tables print, so print the no-ledger line, then `ledgers: the CSV was not written`, and exit 1, as AC6 does for any failed write. `design.md` step 5's "fail the same way. Then exit 0" means exit 0 only when the write worked.
- The CSV's `<stage>_minutes` cells are the ledger's numbers as `String(n)`, like the four `minutes` columns.
- The notes of cycles 1 and 2 still hold.

## Cycle 2 (focused, then full)

### Goal, in my words

- **Goal:** the owner sees the numbers of every finished job in this checkout side by side, with totals, medians and where time and money go by stage, and can take the rows into a spreadsheet, to tell whether a change to the factory makes jobs faster, cheaper or lighter on the owner.
- **Problem:** each job's numbers sit in their own pack, so comparing jobs means opening the ledgers one by one.
- **Not asked:** charts, HTML or a dashboard; numbers for past jobs; any change to how a ledger is written; the stale check; other worktrees' ledgers; a filter.
- **Unsure:** none left; the CSV with no ledger to show is Q22, open and non-blocking, and the pack takes its option (a).
- **Against Q1:** no difference. The stage table comes from Q7 and "this checkout only" from Q8, both the owner's answers.

### Gaps

- Focused: nothing in the pack changed after the cycle 1 commit, so the check went on as a full one.
- Testable, AC3 against AC4 and design.md: AC3 showed the `* partial` line "once", AC4 said nothing of it, and the design prints it under both tables, so a test that counts it fails a build that follows the design. fixed in Q23
- MNH 1, the tests run by the gate: the design's test helper keeps the caller's `INIT_CWD`, which `pnpm test:unit` sets to the developer's checkout, so a test with a relative `--csv` path writes there, outside its temporary folder, and AC5 and AC10 fail in the gate but pass under `node --test`. fixed in Q24

### Notes for the builder

- `[a, b]` in AC7 and *Reading a ledger* means any flow list, one item included (`[cost]`), as `render` writes it.
- `pnpm factory:ledgers -- --csv out.csv` may pass a literal `--` to the script; skipping one leading `--` costs one line and saves a usage error.
- The cycle 1 notes still hold: the temporary file left by a kill between the write and the rename, folders that don't match `^(\d+)-(.+)$`, a tie on the id, EPIPE on `| head`, CRLF line ends.

## Cycle 1 (full)

### Goal, in my words

- **Goal:** the owner can see the numbers of every finished job in this checkout side by side, with totals, medians and a split by stage, and can take the rows into a spreadsheet. So the owner can tell whether a change to the factory makes jobs faster, cheaper or lighter on the owner.
- **Problem:** each job's numbers sit in their own pack, so comparing jobs means opening the ledgers one by one, and nothing shows where the money and the owner's time go across jobs.
- **Not asked:** charts, HTML or a dashboard; numbers for jobs from before the ledger; any change to how a ledger is computed or written; the stale check; ledgers of other worktrees; a filter.
- **Unsure:** what an existing CSV file holds after a write that fails; whether `--csv` writes a file when there is no ledger to show.
- **Against Q1:** no difference. The stage table comes from Q7 and the "this checkout only" reading from Q8, both answered by the owner.

### Gaps

- Consistent, Q10 to Q12 against the pack: `spec.md` MNH 1, `context.md` and the lead of `design.md` still called them open after the owner answered them. fixed in Q13 [code]
- MNH 1, a CSV write that fails over an existing file: the failure model said "leaves nothing at the CSV path", against Q12 (a) and `writeAtomic`, and no criterion checked that the old file keeps its bytes. fixed in Q13 [code] [states]
- Testable, AC2 and the rounding of a half: no rule, and `Math.round` and `toFixed` give different cells for the same number, so a frozen test can fail a correct build. fixed in Q14 [code] [format]
- AC3, the median's `*` when equal numbers tie: two readings, and the design's tie-break made the mark depend on the sort. fixed in Q15 [break] [states]
- AC5 against design.md, the CSV's `started`: "as the ledger holds it" against the ISO string the design writes for MNH 2; "a name" undefined, and no separator for the `partial` cell. fixed in Q16 [code] [format]
- Promises, MNH 2 against AC5 and AC11: the canary `CANARY-565` matches `NAME`, so AC5 writes it to the CSV and AC11 fails against the design. fixed in Q16 [break] [code]
- AC7 against design.md, the cases that leave a ledger out: a `started` that is not a date, a `partial` line that is not a list, a stage missing from `stages`, a `cost.stages` that is not an object, and a count that is not a whole number of 0 or more were left out by the design and listed by no criterion; `Date.parse` also read text as a date. fixed in Q17 [break] [code] [states] [format]
- MNH 1, a relative `--csv` path typed in a subfolder: `pnpm` runs the script from the package root, so the design wrote `<root>/out.csv`, a file the owner didn't ask for, and no criterion covered it. fixed in Q18 [break]
- Assumptions not listed: a rename onto a folder fails (AC6, AC10), and `chmod` refuses only when the tests don't run as root (AC6, AC7). fixed in Q19 [break]
- Complete, wrong arguments and a run outside a git repository: states the change creates, with no criterion for what the owner sees or that no file is written. fixed in Q20 [states]
- Testable, AC4: no units, decimals or `0%` for the stage table's cells, which Q11 (a) sets. fixed in Q21 [states] [format]
- Testable, AC12: the decision under *Decisions* of the factory overview page, which `context.md` *Wiki pages* promises, was checked by nothing. fixed in Q21 [code] [format]
- Design against AC6 and AC9, `--csv` with no ledger to show: the design exits before the CSV step, so no file is written and an old one stays, with exit 0. A state the change creates, the owner's to decide. asked in Q22 [code] [states]

### Notes for the builder

- A kill between the temporary write and the rename leaves `<file>.tmp-<pid>` beside the CSV. Rare; `factory-ledger.mjs` sweeps its stale temporary files in a few lines that could be copied.
- A folder of `docs/factory/` that holds a `ledger.md` but doesn't match `^(\d+)-(.+)$` is skipped with no line. None exists today; printing the left-out line for it too costs one branch.
- Two folders with the same id sort in readdir order. Break the tie by the slug so the row order is the same on every run.
- `pnpm factory:ledgers | head` closes stdout early, so the EPIPE reaches the `uncaughtException` handler and prints `ledgers: failed` with exit 1. Handle EPIPE on stdout by exiting 0 quietly.
- `frontmatter` needs `lines[0] === "---"` exactly, so a ledger saved with CRLF line ends is left out. Acceptable for this job.
- Compatible: the command stores nothing of the app's, reads a later ledger by skipping unknown keys (AC8), and `field` matches `key:` exactly, so `partial_x:` can't be read as `partial`. Risk: low is right; no row of `risk.md` matches. One source: the command stores only the CSV, built in one write, so no value is kept in two places.
