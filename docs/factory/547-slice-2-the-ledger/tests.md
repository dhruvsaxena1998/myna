---
frozen: c990c971785ee81576a839b45c451d56a1410cf8
signed: reviewer
---

19 `[test]` criteria: 19 tests red, 0 `already true`. No row needs the owner.

Each test is red because `scripts/factory-ledger.mjs` is a stub that throws `not built`. To check that the tests themselves are right, they also ran against a throwaway build written from `design.md`, which is not committed. Against it, every test passed except AC15, which stops at the two parts the builder adds: `.claude/skills/factory/formats/ledger.md` and the `package.json` script. Mutations of that build were caught too: see *Mutations* below. After the sign-off, AC15's table check was rewritten; its checker ran against ledgers rendered by hand from the design's tables, and against the mutations listed under AC15 in *Mutations*.

What the builder needs to know:

- **The seam.** Every test runs `node scripts/factory-ledger.mjs <id>` from the job's worktree. The test builds a temporary main checkout with a space in its path, a bare `origin`, `origin/main`, and a linked worktree on `factory/<id>-<slug>`, cut from `origin/main`. It writes `factory/state/<id>/state.md` and `log.jsonl` in the main checkout, and the pack in the worktree. Commits get author and committer dates through `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE`. AC3's rebase sets a new committer date, so the stage minutes must come from author dates.
- **Environment.** `FACTORY_LEDGER_NOW` is the run time in milliseconds. AC18 lowers the git time limit with `FACTORY_LEDGER_GIT_TIMEOUT_MS=500`, a name these tests choose, as the spec review's note allows. Read it like `FACTORY_LEDGER_NOW`, for tests only. Every run drops the `CLAUDE_*`, `FACTORY_*` and `GIT_*` variables of the session that runs the tests.
- **The frontmatter shape is the design's.** The tests read `minutes.{total,owner_wait,machine,unknown}`, `stages.<stage>.{minutes,owner_wait}` for all seven stages, `owner_wait.<reason>` for every `WAITING` value plus `none`, `tokens.{total,stages,models,subagent_types}` with the six counts, `cost.{total,stages,models,subagent_types}` in dollars, `counts.{spec_review_cycles,build_rounds,blocking_findings,questions}` with `questions.{total,owner,spec_review,parent,other,open,superseded}`, `size.{files,added,removed}`, `partial`, `prices`, `head`, `computed`, `started`, `id` and `v`. A value is read as an integer, a decimal, JSON, a flow list of plain words, or a plain word. Minutes are compared within 0.05 and dollars within 0.0001.
- **The tables (AC15).** Each table is found under its `##` heading from the design (*Stages*, *Owner wait by reason*, *Tokens and cost by model*, *Tokens and cost by subagent type*, *Counts*, *Size*), and each column by its header from the design, in any case. Every cell must show the frontmatter's number: minutes equal to the frontmatter's rounded value, token counts exactly, dollars within 0.005 (a `$` before them is allowed, as are commas in counts). The first column names the row: the stage, the reason, the model or the subagent type, backticks allowed. A row may be left out only when all its numbers are 0, and a row the frontmatter has no entry for fails. *Counts* rows are found by the words of their key: `spec review` and `cycle`; `build` and `round`; one row per round of `blocking_findings` with `blocking` and the round number; `question` with `owner`, `spec review`, `parent`, `other`, `open` or `supersed`; and `question` with none of those for the total. *Size* has one row. Every number has ` (partial)` after it when, and only when, its key is in `partial`: *Minutes* in *Stages* for `stage_minutes`; *Owner wait* in *Stages* and *Minutes* in *Owner wait by reason* for `owner_wait`; *Tokens in*, *Tokens out* and the six token columns for `tokens`; every *Cost* for `cost`; the blocking-findings rows for `blocking_findings`. The test checks this on a whole job, then with owner wait partial, then with stage minutes, owner wait, cost and blocking findings partial (a pack commit with no trailer, `prices: none`, a review with no `blocking:` list), then with every key partial (a damaged log line), and on a run with no log. The frontmatter must have every top-level key of the ```yaml blocks of `formats/ledger.md` (written as `formats/review.md` shows its frontmatter), and those blocks must list every key above.
- **Git faults.** AC17 and AC18 put a `git` first on `PATH` that fails for any argument `diff`, echoing its arguments (which hold the pack path) to stderr, or runs `exec /bin/sleep 30`. Every other command goes to the real git. Compute the size with `git diff --numstat`, as the design says, or the fault never fires.
- **The canary.** AC17 looks for `ZZCANARY` in `ledger.md`, stdout and stderr, ignoring case. The canary is in the commits, the author name, a changed path, the pack folder's name, every pack file, `state.md`'s `title` and `prices`, unknown log keys, other jobs' logs, names that are not names, and a `prompt` hash. The canary string itself matches `NAME`. It is used only where the spec allows a name to be dropped or mapped.
- **AC18's runs.** Each starts with an earlier `ledger.md` committed in the pack and a log for job 548. A fault that ends the run must print one line and leave the earlier `ledger.md` byte for byte. A stale temporary file is `factory/state/<id>/ledger.md.tmp-<pid>`, with the pid of a process that already exited. Two runs at once: at least one must write a ledger.
- **AC7's mid-turn case** (spec review note): an owner's `prompt` with origin `human` during a running turn, then one `stop`. The time from the turn's start to it is `unknown`, and the time after it is machine time.
- **AC9** uses seeds 1 to 12, so a failing case can be run again. Its first clause is checked against the log as the script reads it: owner wait plus the minutes covered by a `prompt` or `claim` up to the next `stop`, or by an `agent-start` up to its agent's next `agent-stop`, is at most the whole job.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `tests/factory-ledger.node-test.mjs`, `AC1: stage minutes come from the step commits' trailers and author dates` | the script is a stub (`not built`) |
| AC2 | [test] | `tests/factory-ledger.node-test.mjs`, `AC2: step commits without a trailer make the stage minutes partial` | the script is a stub |
| AC3 | [test] | `tests/factory-ledger.node-test.mjs`, `AC3: a rebase onto a newer main leaves the stage minutes as they were` | the script is a stub |
| AC4 | [test] | `tests/factory-ledger.node-test.mjs`, `AC4: a gap is owner wait when the owner's message, a claim or an owner's command ends it` | the script is a stub |
| AC5 | [test] | `tests/factory-ledger.node-test.mjs`, `AC5: owner wait counts only while no subagent run of the job is open` | the script is a stub |
| AC6 | [test] | `tests/factory-ledger.node-test.mjs`, `AC6: the origin a stop gives decides whether the owner typed a message` | the script is a stub |
| AC7 | [test] | `tests/factory-ledger.node-test.mjs`, `AC7: a gap with missing events adds nothing and marks the numbers partial` | the script is a stub. 13 cases, each with the whole job, owner wait, machine time and `unknown` |
| AC8 | [test] | `tests/factory-ledger.node-test.mjs`, `AC8: a missing, late or damaged log gives partial numbers` | the script is a stub |
| AC9 | [test] | `tests/factory-ledger.node-test.mjs`, `AC9: across random logs, owner wait never overlaps a turn or a subagent run` | the script is a stub |
| AC10 | [test] | `tests/factory-ledger.node-test.mjs`, `AC10: tokens and cost per stage, model and subagent type add up to the totals` | the script is a stub |
| AC11 | [test] | `tests/factory-ledger.node-test.mjs`, `AC11: cost uses the job's pinned prices and each price tier` | the script is a stub |
| AC12 | [test] | `tests/factory-ledger.node-test.mjs`, `AC12: missing prices give a partial cost` | the script is a stub |
| AC13 | [test] | `tests/factory-ledger.node-test.mjs`, `AC13: the pack counts come from the pack's headings and frontmatter` | the script is a stub |
| AC14 | [test] | `tests/factory-ledger.node-test.mjs`, `AC14: the size counts the diff against main without the job's pack` | the script is a stub |
| AC15 | [test] | `tests/factory-ledger.node-test.mjs`, `AC15: the ledger is one file of frontmatter and tables, and a second run replaces it` | the script is a stub (`not built`). Also `formats/ledger.md` doesn't exist and `package.json` has no `factory:ledger` |
| AC16 | [test] | `tests/factory-ledger.node-test.mjs`, `AC16: a run that can't find its job writes nothing and exits 1` | the stub prints a stack trace, not one line |
| AC17 | [test] | `tests/factory-ledger.node-test.mjs`, `AC17: no canary text reaches the ledger or the output in any fault` | the stub exits 1 where the run must write a ledger, with names mapped to `unknown`, `other` and `none` |
| AC18 | [test] | `tests/factory-ledger.node-test.mjs`, `AC18: no fault changes the log, the job's state or another pack file` | the stub exits 1 where the run must write a ledger, and prints more than one line where it must fail |
| AC19 | [reading] | – | – |
| AC20 | [test] | `tests/factory-ledger.node-test.mjs`, `AC20: a large log and a long branch finish within 5 s` | the script is a stub |
| AC21 | [reading] | – | – |
| AC22 | [reading] | – | – |
| AC23 | [reading] | – | – |
| AC24 | [reading] | – | – |

## Mutations

Each mutation of the throwaway build failed the test named:

- author date read as committer date: AC3.
- a gap that a `stop` ends counted as `unknown`, not owner wait: AC4.
- origins ignored, only `owner` read: AC6.
- a `prompt` during a running turn read as machine time: AC7.
- other jobs' claims ignored: AC7.
- a repeat `agent-stop` read as a lost start: AC7.
- the last line read when no newline follows it: AC8.
- a `v: 2` line skipped: AC8.
- every count priced at base prices, tiers ignored: AC11.
- the size diffed against `origin/main`, not the merge base: AC14.
- a failed git call's stderr passed on: AC17.
- the pack folder's name in the printed line: AC15 and AC17.
- AC15's table check, against hand-rendered ledgers: a stage's minutes, a stage's cost, a model's output tokens, a count or the size off by one; a model's row left out; no `(partial)` on a partial owner wait or blocking findings; the cost column marked from `tokens` instead of `cost`; every column marked when only owner wait is partial.
- `agent_type` kept as it is: AC17.
- stale temporary files kept: AC18.
- no time limit on git calls: AC18.

## Stubs

- `scripts/factory-ledger.mjs`: the whole script, `throw new Error("not built")`.
