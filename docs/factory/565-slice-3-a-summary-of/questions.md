## Open

### Q25: Keep the spec review's fixes?

**Blocking:** yes — the review step before the proof (factory step 3, *On pass*).

**Impact:** a fix the owner disagrees with gets built into the summary — the owner — normal use — a changed answer reruns the spec review.

The spec review settled Q13 to Q21, Q23 and Q24 from the recorded answers, without asking.

- (a) Keep them all.
- (b) Overturn the ones named.

Recommendation: (a).

### Q22: With `--csv` and no ledger to show, what happens to the CSV file?

**Blocking:** no — one small default when no row prints, and a later change is a few lines.

**Impact:** the owner asks for a CSV and gets an old file, or a header with no rows, that doesn't match what they expected — the owner — after one fault (today one damaged ledger is enough, as there is one ledger) — a few lines.

With no ledger, or every ledger left out, the command prints `ledgers: no ledger to show` and exits 0 (AC9). The spec didn't say whether `--csv <file>` writes anything then.

- (a) Write `<file>` with the header line only, replacing an existing one, so the file always matches the run.
- (b) Write no file, print one more line that says the CSV was not written, and exit 0. An existing file stays as it was.

Recommendation: (a). It keeps one rule for the file, as AC6 replaces an existing file on every run, and a spreadsheet that reads the file shows no rows instead of old ones.

## Answered

### Q24: The tests' environment and `INIT_CWD`

**Answer:** The test helper drops `INIT_CWD` with the caller's `GIT_*` variables, and only AC6's relative-path test sets it, to its own `docs/` (`design.md`, *The tests*). (enrich)

The gate runs the tests through `pnpm test:unit`, and `pnpm` sets `INIT_CWD` to the folder it was typed in: the developer's checkout. The script resolves a relative `--csv` path against `INIT_CWD` (AC6), so a test that passes a relative path would write into the developer's checkout, not its temporary folder. That breaks the first *Must never happen* item in the gate, and fails AC5 and AC10 there while `node --test` passes.

### Q23: The `* partial` line under each table

**Answer:** Each table has its own line: AC3 shows it once under the job table, and AC4 once under the stage table, each when a cell of that table has `*`. This is what `design.md` already did, and Q5's one line under the table, applied to each table. (enrich)

Before, AC3 said the line shows once, and AC4 said nothing of it, so a test that counts the line in the output failed a build that follows `design.md`, which prints it under both tables.

### Q21: The stage table's units in AC4, and the wiki decision in AC12

**Answer:** AC4 now carries the owner's Q11 (a): raw sums rounded to hours with one decimal and dollars with two, the share as a whole percent, `0%` when the summed cost is 0. AC12 now also checks the decision under *Decisions* of `docs/wiki/factory/overview.md` that `context.md` *Wiki pages* promises. (enrich)

Before, a stage cell's text had no clear pass or fail, and nothing checked the decision entry.

### Q20: Wrong arguments, and a run outside a git repository

**Answer:** New AC13: an unknown argument or `--csv` with no file prints one usage line to stderr, writes no file and exits 1; outside a git repository, one line, no file, exit 1. This is what `design.md` already did; the criterion makes the first *Must never happen* item hold for a mistyped command. (enrich)

### Q19: Assumptions the tests rely on

**Answer:** Added A6 (a rename onto a folder fails, so `writeAtomic` throws and cleans up; settled by POSIX `rename(2)`), A7 (the tests don't run as root, so `chmod` refuses reads and writes; probe needed) and A8 (`pnpm` keeps the folder the command was typed in in `INIT_CWD`; probe needed, checked by hand). (enrich)

### Q18: Which folder a relative `--csv` path is taken from

**Answer:** The folder the command was typed in: `INIT_CWD` when `pnpm` set it, else the current folder (AC6). `pnpm` runs a script from the package root, so taking the path from the current folder would write `<root>/out.csv` when the owner typed `--csv out.csv` in `docs/`: a file the owner didn't ask for, which the first *Must never happen* item forbids. (enrich)

### Q17: Every case that leaves a ledger out

**Answer:** AC7 now lists every check of `design.md` *Reading a ledger*: a `started` that is not a real date in the form `pnpm factory:ledger` writes, a `partial` line that is not a list, a stage missing from `stages`, a `cost.stages` that is not an object, a value that is not a finite number, and a count that is not a whole number of 0 or more. Each is a damaged key, which the owner's Q10 (a) leaves out whole. The `started` check is now a strict ISO form, because `Date.parse` reads text such as `CANARY-565` as a date in year 565. (enrich)

### Q16: What the CSV's `started` and `partial` columns hold

**Answer:** `started` is the ISO string `toISOString()` gives, never the raw text, as `design.md` does for the second *Must never happen* item. The `partial` column holds the items that are a partial key name (`context.md` *Glossary*: `NAME` of `scripts/factory-state.mjs`), joined by a space. AC11's canary in the `partial` list holds a space, so it is not a name: the canary `CANARY-565` matched `NAME`, so AC5 put it in the CSV and AC11 failed. (enrich)

### Q15: The median's `*` when equal numbers tie

**Answer:** A `Median` cell has `*` when a cell of its column holds the same rounded number as a middle value it took and has `*` (AC3). Equal numbers can't be told apart, so this is the one reading that doesn't depend on how the sort orders them, and it follows Q6: a median that may have used a partial number gets the mark. (enrich)

### Q14: How the tables round a half

**Answer:** A value exactly halfway rounds up, judged on its decimal value: a count median of 20.5 shows `21`, 1.25 hours `1.3`, 9 minutes `0.2` hours (AC2). Before, `Math.round` and `toFixed` gave different cells for the same number, so a frozen test could fail a correct build. Half up is how a person rounds by hand. (enrich)

### Q13: Q10 to Q12 answered; a failed write over an existing CSV

**Answer:** The pack now cites the owner's answers to Q10 to Q12 instead of calling them open. The first *Must never happen* item says a failed CSV write leaves the old file unchanged, or nothing when there was none, as Q12 (a) and `writeAtomic` do, and AC6 now checks that an existing CSV keeps its old bytes when the write fails (a read-only folder). (enrich)

### Q12: What happens to the CSV file when the write fails, or the file is already there?

**Answer:** (a) Replace an existing file through a temporary file and a rename; on a failed write, print the tables first, then one line, and exit 1. Recommendation taken. (user)

- (a) Replace an existing file. Write through a temporary file beside it and a rename, so a failed write leaves the old file or nothing. Print the tables first, then one line, and exit 1.
- (b) Refuse to replace an existing file, and exit 1.
- (c) Write the file in place, and leave whatever was written when it fails.

Recommendation: (a). The owner asked for that file, so a rerun should update it, and `writeAtomic` in `scripts/factory-state.mjs` already does the write with a rename.

### Q11: Which units does the stage table use?

**Answer:** (a) Hours with one decimal, dollars with two, and the share as a whole percent; a share of a total cost of 0 shows `0%`. Recommendation taken. (user)

- (a) Hours with one decimal, as the job table does ([Q4](#q4-what-does-each-row-show)), dollars with two decimals, and the share as a whole percent (`48%`). A share of a total cost of 0 shows `0%`.
- (b) Minutes with one decimal, as the ledger stores them.

Recommendation: (a). [Q7](#q7-a-table-per-stage-across-jobs) says "summed minutes" for the quantity, and hours read faster for jobs that run a day, which is why Q4 took hours.

### Q10: A ledger with a key missing or damaged: leave it out, or show a row with blanks?

**Answer:** (a) Leave the whole ledger out and name its pack folder on one line, as for a ledger with no frontmatter. Recommendation taken. (user)

- (a) Leave the whole ledger out and name its pack folder on one line, as for a ledger with no frontmatter.
- (b) Show the row, with an empty cell for each key that is missing or damaged, and leave it out of that column's total and median.

Recommendation: (a). The issue's criterion leaves out a ledger it can't read, and a row with gaps would make the totals sum a different set of jobs in each column.

### Q9: What goes in the CSV?

**Answer:** (a) The row's columns in raw units (minutes, dollars with four decimals), plus minutes and cost per stage, plus the `partial` column. Recommendation taken. (user)

- (a) The row's columns in raw units (minutes, dollars with four decimals), plus minutes and cost per stage, plus the `partial` column.
- (b) Only the row's columns, as printed.

Recommendation: (a). A spreadsheet wants raw numbers, and per-stage columns let it chart what the stage table sums.

### Q8: Which ledgers, and what about a stale one?

**Answer:** (a) Every `docs/factory/*/ledger.md` in the checkout it runs from, read as is; no network call and no stale check. Recommendation taken. (user)

- (a) Every `docs/factory/*/ledger.md` in the checkout it runs from, read as is. No network call and no stale check.
- (b) Also run #547's stale rule, which needs the PR's commits from GitHub.

Recommendation: (a). A stale ledger is rare, and the stale rule needs a network call per job.

### Q7: A table per stage across jobs?

**Answer:** (a) A second table, one row per stage: summed minutes, owner wait and cost across jobs, and each stage's share of the cost. Recommendation taken. (user)

- (a) Yes: a second table, one row per stage, with the summed minutes, owner wait and cost across jobs, and each stage's share of the cost.
- (b) No, only the per-job rows.

Recommendation: (a). #547 spent $27 of $56 in the spec review; this table shows whether that holds across jobs, which is the question the factory changes are meant to answer.

### Q6: Do the totals and medians count partial rows?

**Answer:** (a) Count every row; a total or median that used a partial number gets the `*` too. Recommendation taken. (user)

- (a) Count every row; a total or median that used a partial number gets the `*` too.
- (b) Leave partial numbers out of the totals and medians.

Recommendation: (a). Leaving them out would drop most of today's jobs, and the mark already says the number is a lower bound.

### Q5: How does a row show a partial number?

**Answer:** (a) A `*` after a partial number and one line under the table, `* partial: a lower bound`; the CSV gets a `partial` column listing the ledger's partial keys. Recommendation taken. (user)

- (a) A `*` after the number, and one line under the table: `* partial: a lower bound`. The CSV gets a `partial` column listing the ledger's partial keys.
- (b) ` (partial)` after the number, as the ledger does.

Recommendation: (a). ` (partial)` on half the cells doubles the table's width in a terminal.

### Q4: What does each row show?

**Answer:** (a) Job id and slug, start date, total, owner wait, machine and unknown hours, cost, spec review cycles, build rounds, questions the owner answered, lines added and removed; hours with one decimal, dollars with two. Recommendation taken. (user)

- (a) Job id and slug, start date, total hours, owner wait hours, machine hours, unknown hours, cost, spec review cycles, build rounds, questions the owner answered, and lines added and removed. Hours with one decimal, cost in dollars with two.
- (b) The same, in minutes, as the ledger stores them.
- (c) Fewer: id, total hours, owner wait, cost, spec review cycles.

Recommendation: (a). Hours read faster than minutes for jobs that run a day, and the slug says which job it is without opening the issue.

### Q1: The goal, in my words

**Answer:** One command, `pnpm factory:ledgers`, shows every job's ledger side by side: one row per job, then totals and medians, and a CSV on request, so the owner can see whether changes to the factory make jobs faster, cheaper or lighter on the owner. The problem: each ledger sits in its own pack, so comparing jobs means opening them one by one. Not asked: charts or HTML, a live dashboard, ledgers for past jobs, any change to how ledgers are written. (user)

### Q2: No text in the ledger

**Answer:** No prompt text, message text or tool content is stored or shown. The ledger holds numbers only. (from #546)

### Q3: Which jobs

**Answer:** Metrics start with the first job after slice 1 merges. Past jobs get no log or ledger. (from #546)
