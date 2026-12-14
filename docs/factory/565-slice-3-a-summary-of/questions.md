## Open

### Q4: What does each row show?

**Blocking:** yes — it sets the script's output, which the tests check.

**Impact:** the summary leaves out a number the owner wants, or crowds the terminal — the owner — normal use — a few lines to change.

- (a) Job id and slug, start date, total hours, owner wait hours, machine hours, unknown hours, cost, spec review cycles, build rounds, questions the owner answered, and lines added and removed. Hours with one decimal, cost in dollars with two.
- (b) The same, in minutes, as the ledger stores them.
- (c) Fewer: id, total hours, owner wait, cost, spec review cycles.

Recommendation: (a). Hours read faster than minutes for jobs that run a day, and the slug says which job it is without opening the issue.

### Q5: How does a row show a partial number?

**Blocking:** yes — it is how the owner tells a lower bound from a full number.

**Impact:** a lower bound read as a full number — the owner — normal use (most ledgers have some partial number) — one rule.

- (a) A `*` after the number, and one line under the table: `* partial: a lower bound`. The CSV gets a `partial` column listing the ledger's partial keys.
- (b) ` (partial)` after the number, as the ledger does.

Recommendation: (a). ` (partial)` on half the cells doubles the table's width in a terminal.

### Q6: Do the totals and medians count partial rows?

**Blocking:** yes — it changes the two summary lines.

**Impact:** a median that hides partial jobs, or one that mixes lower bounds in — the owner — normal use — one rule.

- (a) Count every row; a total or median that used a partial number gets the `*` too.
- (b) Leave partial numbers out of the totals and medians.

Recommendation: (a). Leaving them out would drop most of today's jobs, and the mark already says the number is a lower bound.

### Q7: A table per stage across jobs?

**Blocking:** yes — it adds a second table to the scope.

**Impact:** no view of which stage costs the most across jobs — the owner — normal use — a second table later.

- (a) Yes: a second table, one row per stage, with the summed minutes, owner wait and cost across jobs, and each stage's share of the cost.
- (b) No, only the per-job rows.

Recommendation: (a). #547 spent $27 of $56 in the spec review; this table shows whether that holds across jobs, which is the question the factory changes are meant to answer.

### Q8: Which ledgers, and what about a stale one?

**Blocking:** no — the default reads what is on disk, and a later flag is cheap.

**Impact:** a stale ledger counted as current — the owner — after one fault (a failed ledger run before a merge) — a later column.

- (a) Every `docs/factory/*/ledger.md` in the checkout it runs from, read as is. No network call and no stale check.
- (b) Also run #547's stale rule, which needs the PR's commits from GitHub.

Recommendation: (a). A stale ledger is rare, and the stale rule needs a network call per job.

### Q9: What goes in the CSV?

**Blocking:** no — columns of a file, cheap to change.

**Impact:** a spreadsheet missing a column — the owner — normal use — one line.

- (a) The row's columns in raw units (minutes, dollars with four decimals), plus minutes and cost per stage, plus the `partial` column.
- (b) Only the row's columns, as printed.

Recommendation: (a). A spreadsheet wants raw numbers, and per-stage columns let it chart what the stage table sums.

## Answered

### Q2: No text in the ledger

**Answer:** No prompt text, message text or tool content is stored or shown. The ledger holds numbers only. (from #546)

### Q3: Which jobs

**Answer:** Metrics start with the first job after slice 1 merges. Past jobs get no log or ledger. (from #546)
