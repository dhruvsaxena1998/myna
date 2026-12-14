## Open

## Answered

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
