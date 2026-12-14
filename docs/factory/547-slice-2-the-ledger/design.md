# Design

One Node script that uses only Node's built-in modules and the helpers of `scripts/factory-state.mjs`, one test file, and rule and doc changes. Words are defined in [context.md](context.md#glossary). Where Q18 settled option (b): time the log can't place is `unknown`.

## Outputs

| File | What |
|---|---|
| `scripts/factory-ledger.mjs` | `pnpm factory:ledger <id>`. Reads the job's log, the other jobs' logs and `state.md` in the main checkout, git and the pack in the worktree it runs from, and writes the pack's `ledger.md` through a temporary file in `factory/state/<id>/` (AC19, [Q48](questions.md)). |
| `tests/factory-ledger.node-test.mjs` | The tests the spec names. `pnpm test:unit` runs them. It may reuse `tests/factory-log-fixtures.mjs` for the temporary repository and the linked worktree. |
| `package.json` | `"factory:ledger": "node scripts/factory-ledger.mjs"`. `Bash(pnpm:*)` is already allowed. |
| `.claude/skills/factory/formats/ledger.md` | The format of `ledger.md` (AC23), with the keys below. |
| `.claude/skills/factory/format.md` | A `ledger.md` row in the *Pack* table, and the *Job log* rule *A failed hook* (AC23, [Q41](questions.md)). |
| `.claude/skills/factory/SKILL.md` | *Every step*, *Commit and push*: the trailer (AC21). |
| `.claude/skills/factory/stages/7-merge.md` | The ledger step between 7.1 and 7.2, and 7.2's merge with `--match-head-commit` after a pushed ledger commit (AC22, [Q54](questions.md)). |
| `.claude/settings.json` | The allow rule `Bash(git push --force-with-lease origin factory/:*)`, for the ledger step's push after 7.1's rebase (AC22, Q21). |
| Docs | The three wiki pages, `GLOSSARY.md` and the ADR, as `context.md` lists them (AC24). |

## The script: `scripts/factory-ledger.mjs <id>`

1. Check `<id>` is all digits. Find the worktree root with `git rev-parse --show-toplevel` from the current folder, and the main checkout with `mainCheckout` from `factory-state.mjs`. Read `factory/state/<id>/state.md` there. Find the pack: the one folder matching `docs/factory/<id>-*` under the worktree root. Check `origin/main` resolves (`git rev-parse --verify origin/main`) and `origin/main..HEAD` holds at least one commit. Any check that fails: print one line, `ledger: <what is missing>`, and exit 1, having written nothing (AC16).
2. Set `now` to `FACTORY_LEDGER_NOW` (milliseconds) when set, else `Date.now()`. The variable exists only for tests.
3. Read the inputs: the step commits (*Stage minutes*), the log (*The log*), the pinned prices (*Cost*), the pack counts and the size. Hold no text beyond a single parse: every value the script keeps is a number, a hash it only compares, or a name that matches `NAME` from `factory-state.mjs`.
4. Compute every number and the `partial` list.
5. Remove any `ledger.md.tmp-<pid>` in `factory/state/<id>/` whose process is not running (left by a killed run, AC18). Render the file (*The file*), write it to `factory/state/<id>/ledger.md.tmp-<pid>`, named with the process id, then rename it to the pack's `ledger.md` (AC19, A20, [Q48](questions.md)). `writeAtomic` puts its temporary file beside the target, in the pack, so the script does not use it for this write. A rename that fails (the pack folder read-only, a folder where `ledger.md` goes, another volume) is a failed run that changes nothing in the pack. Print `ledger: wrote ledger.md for job <id>`: no part of the pack folder's name, which holds the issue title (AC15, AC17). Exit 0.

Wrap steps 3 to 5 in one `try`. A `catch`, and `uncaughtException` and `unhandledRejection` handlers, print a fixed line, `ledger: failed at <step name>`, remove the run's temporary file in `factory/state/<id>/` if it is there (a file only, never a folder's contents), and exit 1. They never print the error's message or stack, which can hold a path or a line of input (AC17, AC19).

Git commands, each with `spawnSync` and arguments as a list, never through a shell, all read only, and each with a time limit (30 s; a call past it is a git command that fails, AC18). Run each with `-C <worktree root>`.

- Commits: `git log --reverse --format=%H%x00%at%x00%(trailers:key=Factory-Stage,valueonly,separator=%x2C) origin/main..HEAD`.
- The paths each commit changes: `git diff-tree --no-commit-id --name-only -r -z <sha>`, kept only as "all under the pack" or not.
- The merge base: `git merge-base origin/main HEAD`.
- The head: `git rev-parse HEAD`, the ledger's `head` (AC15, [Q48](questions.md)).
- The size: `git diff --numstat -z <merge-base> HEAD -- . ":(exclude)docs/factory/<id>-<slug>"`.

## Stage minutes

- A trailer commit is a commit in `origin/main..HEAD` whose `Factory-Stage` trailer value, trimmed, is one of `STAGES` from `factory-state.mjs`. With more than one value, the last one counts.
- Sort the trailer commits by author date, keeping git's order for equal dates. Each one starts its stage; the stage ends at the next trailer commit's author date, the last one at `now`. A stage's minutes are the sum of its spans.
- Commits with no valid trailer end no stage. Such a commit marks `stage_minutes` partial when every path it changes is under the job's pack (a step commit that lacks its trailer, A7), or when it is the oldest commit of the branch. With no trailer commit at all, every stage has 0 and `stage_minutes` is partial (AC2).
- The job starts at the author date of the oldest commit in `origin/main..HEAD` (A9). The whole job is `now` minus that start.

## The log

- Read `factory/state/<id>/log.jsonl` in the main checkout, if it is there. A log that is there but can't be read counts as no log (AC8, AC18). A last line with no newline after it is skipped and marks nothing (A12). Keep a line when it parses as a JSON object with `v` an integer of at least 1, `time` an integer, `event` one of `claim`, `stop`, `prompt`, `agent-start` and `agent-stop`, and `stage` one of `STAGES`. Every other line is skipped and marks the log numbers partial: `owner_wait`, `machine_minutes`, `tokens` and `cost` (AC8).
- Keep only these fields of a line: `time`, `event`, `session`, `stage`, `waiting` (one of `WAITING`, else `null`), `owner` (a boolean), `prompt` (16 hex characters, else none), `origins` (only entries whose key is 16 hex characters and whose value matches `NAME`), `agent` (8 hex characters), `agent_type` (matches `NAME`, else `other`) and `tokens` (*Tokens*).
- Sort by `time`, then by line number. Ignore lines with `time` after `now`.
- No log file, or a log whose first kept line is after the job start: the log numbers are partial.
- Other jobs' claims ([Q34](questions.md)): read each `factory/state/<n>/log.jsonl` in the main checkout whose `<n>` is all digits and not `<id>`, for reading only. From each line keep only `time` and `session` (8 hex characters) of the lines whose `event` is `claim`, and nothing else. A missing file marks nothing; a file that is there but can't be read, or a line that is not valid JSON or lacks an integer `time`, a known `event` or a `session` of 8 hex characters, marks `owner_wait` and `machine_minutes` partial (AC8, [Q36](questions.md)). A last line with no newline after it is skipped and marks nothing, as in the job's log. Sort these claims by `time`; they add no line to the walk below, they only end a turn's record.

## Owner wait and machine time

Walk the sorted lines once and put each moment from the job start to `now` in one of three buckets: owner wait, machine time or `unknown`. Lines dated before the job start, such as intake's `claim`, change the state below and add no time; a gap that starts before the job start counts only from the start.

State:

- `turn`: whether the foreman's turn runs. It starts as running. A `prompt` or a `claim` sets it running; a `stop` sets it ended. The turn's start is the first `prompt` or `claim` after the last `stop`. A `prompt` that comes while `turn` runs since such a start, with no `stop` between, means that turn's end was not recorded, or the owner typed that message while the turn ran, which reaches `UserPromptSubmit` inside the turn (A13, [Q59](questions.md)): the time from the turn's start to this `prompt` is `unknown`, minus any part a run that is not unbounded covers, and owner wait and machine time are partial ([Q19](questions.md)). This holds for a turn a `claim` started, as a new session's first turn is: its `prompt` comes before the claim and is not logged ([Q31](questions.md)). A `claim` inside a running turn by the session of the line that started the turn is normal: the foreman claims in the turn the owner's message started. A `claim` inside a running turn by another session means the earlier session lost the job before its `Stop`, whose line then reaches no log: the time from the turn's start to the `claim` is `unknown` in the same way, and the `claim` starts a new turn ([Q32](questions.md)). A `claim` of another job (*The log*, other jobs' claims) by the session of the line that started the running turn, dated after the turn's start and before the next line of the job's own log that ends or restarts the turn, means the session turned to another job, and its `stop` went to that job's log: the turn's record ends there. From the turn's start to the next `prompt` or `claim` of the job's own log, or to `now` when none comes, the time is `unknown`, minus any part a run that is not unbounded covers, and owner wait and machine time are partial; that next line starts a new turn ([Q34](questions.md), [Q36](questions.md)). No gap starts at the other job's claim, so the time the session spent on other jobs never counts as owner wait.
- `runs`: per agent hash, the open run's start. An `agent-start` opens a run. A run whose `agent-start` has no `agent-stop` of the same agent before the agent's next `agent-start`, or before the end of the log, lost its end: it counts as open up to that next start or the end of the log, and is unbounded from its start (AC7). Find these before the walk, from the agent's lines. An `agent-stop` closes the agent's open run. An `agent-stop` of an agent with no open run closes nothing: when the agent had an `agent-start` earlier in the log, it is a repeat stop (#545 Q44, Q45) and changes nothing else; when it had none, its start was lost (below).
- `lastStop`: the `stage` and `waiting` of the last `stop` line.
- Origins: before the walk, collect every `stop` line's `origins` into one map from prompt hash to origin. A `prompt` is typed by the owner when the map gives `human`; when the map gives another value, it is not; when the map has no entry, its `owner` value decides (AC6, #545 design *One source for each value*).

The buckets:

- Before the first kept line, when it comes after the job start: `unknown`.
- While `turn` runs, or any run that is not unbounded is open: machine time.
- While `turn` has ended and only unbounded runs are open: `unknown`, and the two numbers are partial.
- A gap starts at every line after which `turn` has ended and no run is open: a `stop` with no open run, the `agent-stop` that closes the last open run after a `stop`, and an `agent-stop` whose start was lost, which ends one gap and starts the next. A repeat stop neither ends nor starts a gap. A gap ends at the next line that is one of these, and its time goes to:
  - a `prompt` the owner typed, a `claim`, or a `stop` (no `prompt` or `claim` came since the last `stop`: an owner's `!` command, which fires no `UserPromptSubmit`, A21): owner wait, with the reason `lastStop.waiting` (`none` when `null`) and the stage `lastStop.stage` of the `stop` that started the gap (A10, [Q56](questions.md)); the `stop` then becomes `lastStop` and starts the next gap. The reply's turn has no start line, so its seconds fall inside this owner wait, and a `prompt` or `claim` line lost there reads the same way (spec *Out of scope*);
  - a `prompt` the owner did not type, or an `agent-start`: machine time;
  - an `agent-stop` of an agent with no `agent-start` before it in the log (a run whose start was lost): `unknown`, and the two numbers are partial;
  - no such line before `now`: `unknown`, and the two numbers are partial.
- Owner wait, machine time and `unknown` add up to the whole job (AC7, AC9). The owner wait per reason and per stage are sums of the same gaps.

## Tokens

- From each kept `stop` and `agent-stop` line, take `tokens`: per model key (matches `NAME`, else `unknown`), the six counts `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, each a non-negative integer or else 0, and `above`, per threshold key that parses as a positive integer, the same six counts.
- Add each line's counts to the total, to its stage, to its model, and to its subagent type: `foreman` for a `stop`, the line's `agent_type` for an `agent-stop`. Keep `above` per model and per line for the cost; the ledger doesn't show `above`.

## Cost

- The pinned prices are the `prices` value of `state.md`, parsed as JSON, with a `fetched` date and `models`. `none`, no line, a value that doesn't parse, or a `fetched` that doesn't match `^\d{4}-\d{2}-\d{2}$`: no prices, `prices: none` in the ledger, and `cost` is partial whenever any priced count is above 0 (AC12). `factory/state/prices.md` is never read (AC11).
- The cost of one line's counts for one model, with tiers `t1 < t2 < … < tk` in the pinned table for that model: base prices on the total minus `above[t1]`; the prices of `ti` on `above[ti]` minus `above[t(i+1)]`; the prices of `tk` on `above[tk]` (A3). Each part is the sum over `input`, `output`, `cache_read`, `cache_write_5m` and `cache_write_1h` of the count times the price per million tokens, divided by 1,000,000. A line with no `above` for a tier the table lists for its model: all its counts at base prices, and `cost` is partial (A8).
- A model key that doesn't match `NAME` is dropped, as is a price that is not a finite number of at least 0 (as `scripts/factory-prices.mjs` checks when it reads `prices.md`). A model with no prices, or a field with no price, and a priced count above 0: no cost for it, and `cost` is partial. Counts that are all 0 cost 0 and mark nothing.
- Compute per line, then add the line's cost to the total, its stage, its model and its subagent type, so every breakdown adds up to the same total before rounding.

## Pack counts and size

- `spec_review_cycles`: lines of `spec-review.md` that match `^## Cycle \d+`.
- `build_rounds`: lines of `build.md` that match `^## Round \d+`.
- `blocking_findings`: for each `review-<n>.md`, the number of items in its frontmatter `blocking:` list, written as a flow list (`[F2, F5]`, `[]`). No frontmatter or no such list: no entry for round `n`, and `blocking_findings` is partial.
- `questions`: the `### Q<n>:` headings of `questions.md`. `open` counts those under `## Open`. Each answered entry's answerer is the last parenthesis of its `**Answer:**` paragraph: `(user)` is `owner`, `(enrich)` is `spec_review`, `(from #<n>)` is `parent`, anything else, or an answered entry with no `**Answer:**` paragraph, is `other`. `superseded` counts headings that end in `[superseded by Q<n>]`.
- `size`: from the `--numstat` output, `files` is the number of entries, `added` and `removed` the sums; a binary file (`-` counts) adds a file and no lines.
- Only these numbers leave the parse; no heading, title or path is kept.

## The file: `ledger.md`

Frontmatter values other than `v`, `id` and `partial` are one line of JSON each, which is valid YAML, as `state.md`'s `prices` is. Keys, in this order:

```yaml
---
v: 1
id: 547
computed: "2026-12-14T09:12:00.000Z"
started: "2026-12-13T10:43:31.000Z"
head: "3f1c0e9a2b7d4c5e6f708192a3b4c5d6e7f80912"
prices: "2026-12-13"
partial: [owner_wait, machine_minutes]
minutes: {"total":1708.5,"owner_wait":1200.2,"machine":480.1,"unknown":28.2}
stages: {"spec":{"minutes":120.4,"owner_wait":60.1},"enrich":{"minutes":30,"owner_wait":0},"proof":{"minutes":0,"owner_wait":0},"tests":{"minutes":0,"owner_wait":0},"build":{"minutes":200,"owner_wait":0},"review":{"minutes":20,"owner_wait":0},"pr":{"minutes":1338.1,"owner_wait":1140.1}}
owner_wait: {"questions":60.1,"tests":0,"spec-change":0,"high-risk-start":0,"verify":0,"permission":0,"approve":1140.1,"rounds-exhausted":0,"apply":0,"none":0}
tokens: {"total":{"input":24,"output":21736,"cache_read":944160,"cache_write_5m":0,"cache_write_1h":39200,"calls":11},"stages":{…},"models":{…},"subagent_types":{…}}
cost: {"total":5.4321,"stages":{…},"models":{…},"subagent_types":{…}}
counts: {"spec_review_cycles":3,"build_rounds":1,"blocking_findings":{"1":0},"questions":{"total":18,"owner":15,"spec_review":0,"parent":6,"other":0,"open":0,"superseded":0}}
size: {"files":7,"added":1210,"removed":14}
---
```

- `computed` is `now` and `started` the job start, as UTC ISO times. `head` is the full hash of `HEAD` at the run, 40 hex characters. `prices` is the pinned `fetched` date or `none`.
- Minutes have one decimal, dollars four. Each number is rounded on its own from the unrounded sums, so a breakdown adds up to its total within 0.1 minutes or 0.0001 dollars per row (AC10).
- `stages` has every stage of `STAGES` and `owner_wait` every reason of `WAITING` plus `none`, zeros included, so a reader finds every key in every ledger. `tokens` and `cost` list only the stages, models and subagent types that have counts.
- `partial` lists, in this order, those of `stage_minutes`, `owner_wait`, `machine_minutes`, `tokens`, `cost` and `blocking_findings` that are partial.
- Keys are sorted inside each object (stages in `STAGES` order, reasons in `WAITING` order then `none`, others by name), so the same inputs give the same bytes (AC15).

The body, below the frontmatter, made from the same rounded numbers:

```markdown
# Ledger

1708.5 minutes in total: 1200.2 waiting on the owner, 480.1 machine time, 28.2 unknown. Cost $5.43. Partial: owner wait, machine time.

## Stages
| Stage | Minutes | Owner wait | Tokens in | Tokens out | Cost |

## Owner wait by reason
| Reason | Minutes |

## Tokens and cost by model
| Model | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |

## Tokens and cost by subagent type
| Subagent type | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |

## Counts
| Count | Value |

## Size
| Files | Lines added | Lines removed |
```

- "Tokens in" is `input` plus `cache_read` plus both cache writes. Tables show dollars with two decimals.
- A partial number has ` (partial)` after it in every table cell that shows it, and in the lead line.
- The lead line follows `format.md`'s *Writing rules*: the counts first.

## The rules

- `SKILL.md`, *Every step*, *Commit and push*, for every commit the foreman makes on the job branch, the freeze of step 3c included: `git -C <worktree> add docs/factory && git -C <worktree> commit -m "<subject>" --trailer "Factory-Stage: <stage>" && git push -u origin <branch>`, where `<stage>` is the `stage` `state.md` holds right after the step. One line on why: the ledger reads each stage's minutes from these trailers, and a step commit without one makes them partial.
- `stages/7-merge.md`: a new step after 7.1, numbered so that 7.2 stays `gh pr merge` or with the steps renumbered and every reference to them updated (`SKILL.md` *Stages* names "step 7.1" and "7.6"). Its text is AC22. The foreman runs the script with the Bash tool's default time limit; the script takes a few seconds (AC20). Any exit code other than 0 is a failed run: the foreman stages, commits, pushes and deletes nothing, merges with the branch as it was, and tells the owner once which ledger the merge carries ([Q48](questions.md)). A run the time limit ends whose `node` process goes on can still rename a whole ledger into the pack later; it stays out of this merge, a later step commit after a return to build may commit it, and its `head` marks it stale, since the commit that adds it does not have its `head` as parent ([Q50](questions.md)). The push of the step is `git push --force-with-lease origin <branch>`: 7.1 may have rebased the branch, and a plain push of the rebased history is rejected (Q21). After a pushed ledger commit, 7.2 is `gh pr merge <pr> --squash --delete-branch --match-head-commit <sha>` with the ledger commit's full hash: GitHub updates a PR's head after a push asynchronously, and the flag makes a merge of the older head fail instead of leaving the ledger out without an error (A4). When it fails, the same command runs once more; when that fails too, the merge runs without the flag and the foreman tells the owner once that the merge may not carry the new ledger. With no pushed ledger commit, 7.2 is the merge as before ([Q54](questions.md)).
- `format.md`: a *Pack* row, `ledger.md` | foreman, with `pnpm factory:ledger` | the job's numbers: [formats/ledger.md](formats/ledger.md). The *Job log* line "The ledger (#547) reads it" stays. Its rule *A failed hook* says the ledger marks partial the numbers of a loss the log shows, and that a loss the log can't show (spec *Out of scope*) changes a number with no mark ([Q20](questions.md), [Q41](questions.md)).
- `formats/ledger.md`: the frontmatter keys above with their units, the meaning of `partial` (the sum of what was recorded, a lower bound) and of `unknown`, the body's tables, the stale rule (a ledger is stale when its `head` is not the parent of the commit that last changed `ledger.md` (a rebase or a later commit), or when a commit after that one changes a file other than `ledger.md`, so a ledger committed right after its run is current, and an earlier run's that merges after a rebase or a later build round is stale; an earlier run's committed with no work after it, a merge that failed and then a run that failed, is not marked, since git can't tell it from a ledger that ran right before a merge that passed, and its numbers miss only the time after its `computed`, [Q48](questions.md), [Q50](questions.md)), that tokens and cost count only the lines logged before the run, so the calls of the turn that runs the ledger and of subagent runs still open then are not in them and mark nothing ([Q35](questions.md)), and the rule that later versions only add keys and never rename one or change its meaning (`AGENTS.md`, *Compatibility*). A reader skips a key it doesn't know.

## One source for each value

- **The stage.** It is kept in `state.md`, in each step commit's trailer and in each log line's `stage`. `state.md` is the single source: the hooks copy it into each line at append time, and the trailer copies it at the commit. Order within a step: the step's work, then `state.md`'s new stage, then the step commit with that stage's trailer, then the turn's `stop`. So a gap's `stop` names the stage of the commit before it, and a stage's owner wait is never more than its minutes unless a trailer is missing, which marks `stage_minutes` partial (*Out of scope*).
- **The ledger.** It is kept in the temporary file in `factory/state/<id>/`, in the worktree file, in the branch commit and on the remote branch. It takes effect at the push before `gh pr merge`, which merges the remote head; the merge names the pushed commit with `--match-head-commit`, so GitHub merges that commit or refuses ([Q54](questions.md)). Order: the run writes the temporary file, renames it into the pack, the foreman commits it, pushes, then merges. The rename is the one point where the pack changes: before it the pack holds the earlier ledger or none, after it the whole new one. A failed run stops before the rename, so the pack and the branch keep the earlier ledger or none, the merge carries it, its `head` marks it stale when the branch moved past it (with no work after it, it is not marked), and the foreman tells the owner once which ledger the merge carries ([Q48](questions.md), [Q50](questions.md)). In each failure state the remote branch names the earlier ledger or the new one (or none), never a mix, because each push is one commit; the push uses `--force-with-lease`, so 7.1's rebase can't reject it and a remote head the foreman hasn't fetched is never overwritten. When the commit or push still fails, the remote head stays what it was (the earlier ledger, or none), the merge goes on, and the foreman tells the owner once which one the merge carries ([Q21](questions.md)).

## Order of steps

1. The script's parts that read: the commits and stage minutes (AC1 to AC3), the log and the three buckets (AC4 to AC9), tokens and cost (AC10 to AC12), the pack counts and size (AC13, AC14).
2. The file and the run: rendering, the write, the failures and the faults (AC15 to AC20), then the `package.json` script.
3. The rules: `SKILL.md`, `stages/7-merge.md`, `format.md`, `formats/ledger.md` (AC21 to AC23).
4. The wiki pages, `GLOSSARY.md` and the ADR (AC24).
