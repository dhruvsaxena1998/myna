# `ledger.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

The job's numbers. `pnpm factory:ledger <id>` computes it in step 7, from the step commits' `Factory-Stage` trailers, the job log and the pack, and the foreman commits it right before the merge. It holds numbers, times, the head commit's hash, stage names, waiting reasons, model names and subagent types only, never text from a message, a commit or a pack file.

## Frontmatter

Each value other than `v`, `id` and `partial` is one line of JSON, which is valid YAML. The keys, in this order:

```yaml
v: 1                    # the format version
id: 547                 # the job id
computed: "2026-12-14T09:12:00.000Z"   # the run time, UTC
started: "2026-12-13T10:43:31.000Z"    # the job start: the author date of the branch's oldest commit, UTC
head: "3f1c0e9a2b7d4c5e6f708192a3b4c5d6e7f80912"   # the full hash of HEAD at the run
prices: "2026-12-13"    # the `fetched` date of the job's pinned prices, or none
partial: [owner_wait, machine_minutes]   # the partial numbers; [] when none
minutes: {"total":1708.5,"owner_wait":1200.2,"machine":480.1,"unknown":28.2}
stages: {"spec":{"minutes":120.4,"owner_wait":60.1},"enrich":{"minutes":30,"owner_wait":0},"proof":{"minutes":0,"owner_wait":0},"tests":{"minutes":0,"owner_wait":0},"build":{"minutes":200,"owner_wait":0},"review":{"minutes":20,"owner_wait":0},"pr":{"minutes":1338.1,"owner_wait":1140.1}}
owner_wait: {"questions":60.1,"tests":0,"spec-change":0,"high-risk-start":0,"verify":0,"permission":0,"approve":1140.1,"rounds-exhausted":0,"apply":0,"none":0}
tokens: {"total":{"input":24,"output":21736,"cache_read":944160,"cache_write_5m":0,"cache_write_1h":39200,"calls":11},"stages":{},"models":{},"subagent_types":{}}
cost: {"total":5.4321,"stages":{},"models":{},"subagent_types":{}}
counts: {"spec_review_cycles":3,"build_rounds":1,"blocking_findings":{"1":0},"questions":{"total":18,"owner":15,"spec_review":0,"parent":6,"other":0,"open":0,"superseded":0}}
size: {"files":7,"added":1210,"removed":14}
```

- `minutes`, in minutes with one decimal: `total`, the whole job, from `started` to `computed`; `owner_wait`, the [owner wait](../../../../GLOSSARY.md); `machine`, the machine time; `unknown`, time the log can't place in owner wait or machine time. The last three add up to `total`.
- `stages`, per stage: `minutes`, from each step commit with that stage in its trailer to the next step commit with a trailer, by author date, and from the last one to the run; `owner_wait`, the owner wait of the gaps whose `stop` has that stage. Every stage is listed, zeros included.
- `owner_wait`, in minutes, per `waiting` reason of `format.md` *Runtime state*, plus `none`: the reason at the `stop` that started each gap. Every reason is listed, zeros included. Its sum, and the sum of `stages.<stage>.owner_wait`, are `minutes.owner_wait`.
- `tokens`: the six counts `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, in `total`, per stage, per model (`unknown` when the log's key is not a name) and per subagent type (`foreman` for the foreman's `stop` lines, `other` when it is not a name). Each breakdown adds up to `total` exactly. A breakdown lists only the keys that have counts.
- `cost`, in dollars with four decimals, at the job's pinned prices in `state.md`, never at the day's `factory/state/prices.md`. Same breakdowns as `tokens`; each adds up to `total` within 0.0001 dollars per row.
- `counts`: `spec_review_cycles`, the `## Cycle <n>` headings of `spec-review.md`; `build_rounds`, the `## Round <n>` headings of `build.md`; `blocking_findings`, per round `n`, the items of the `blocking:` list in `review-<n>.md`; `questions`, the `### Q<n>:` entries of `questions.md`: `total`, `owner` (answered `(user)`), `spec_review` (`(enrich)`), `parent` (`(from #<n>)`), `other` (any other answer), `open` (under `## Open`) and `superseded`. A missing pack file counts 0.
- `size`: the files changed, and the lines added and removed, in the diff from the merge base of `origin/main` to `head`, without the job's pack. A binary file counts as a file with no lines.

## Partial

A number is `partial` when its events may not all be recorded. It is then the sum of what was recorded, a lower bound, never a guess. `partial` can list, in this order:

- `stage_minutes`: the branch's oldest commit, or a commit that changes only pack files, has no `Factory-Stage` trailer, or a trailer names no stage.
- `owner_wait` and `machine_minutes`: some time went to `unknown`. This happens when a line is missing or damaged, when the log starts after the job, when a subagent run has no start or no stop, and when a `prompt` comes while a turn runs, which also happens with no line lost: a message the owner typed during the turn.
- `tokens` and `cost`: the log is missing, damaged or starts after the job.
- `cost`, also: no pinned prices, a model or a field with no price, or tokens of a model with price tiers on a line with no `above` for a tier.
- `blocking_findings`: a `review-<n>.md` has no `blocking:` list.

A loss the log can't show, such as a `prompt` lost just before a `claim`, changes a number with no mark (spec *Out of scope* of #547).

Tokens and cost count only the lines logged before the run. The calls of the turn that runs the ledger, and of subagent runs still open then, are not in them, and mark nothing.

## Body

Below the frontmatter, `# Ledger`, a lead line with the whole job, its three parts and the cost, then these tables, made from the same rounded numbers:

| Heading | Columns |
|---|---|
| `## Stages` | Stage, Minutes, Owner wait, Tokens in (input plus cache read plus both cache writes), Tokens out, Cost |
| `## Owner wait by reason` | Reason, Minutes |
| `## Tokens and cost by model` | Model, Input, Output, Cache read, Cache write 5m, Cache write 1h, Calls, Cost |
| `## Tokens and cost by subagent type` | Subagent type, the same columns |
| `## Counts` | Count, Value |
| `## Size` | Files, Lines added, Lines removed |

A partial number has ` (partial)` after it in every cell that shows it. Tables show dollars with two decimals.

## Stale

A ledger is stale when its `head` is not the parent of the commit that last changed `ledger.md` (a rebase, or a commit before it), or when a commit after that one changes a file other than `ledger.md`. So a ledger committed right after its run is current, and an earlier run's ledger that merges after a rebase or a later build round is stale. Check the rule against the PR's commits (`gh pr view <n> --json commits`), not against `main`: the merge squashes them, so `main` holds none of their hashes.

An earlier run's ledger committed with no work after it (a merge that failed, then a run that failed) is not marked: git can't tell it from a ledger that ran right before a merge that passed. Its numbers miss only the time after its `computed`.

## Versions

Later versions only add keys. They never rename a key or change its meaning (`AGENTS.md`, *Compatibility*). A reader skips a key it doesn't know.
