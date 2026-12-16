# Job files

The contract between the foreman and the factory agents. Past packs in `docs/factory/` are records: they keep the format they were written in and are never converted.

## Ids

A job's id is its issue's id: the GitHub issue number (`142`). The slug is the issue title in kebab case, at most 5 words.

| Thing | Name |
|---|---|
| Branch and worktree | `factory/<id>-<slug>` |
| Pack (committed) | `docs/factory/<id>-<slug>/` |
| Runtime state (local) | `factory/state/<id>/state.md` |
| Job log (local) | `factory/state/<id>/log.jsonl` (*Job log*) |
| The session that holds the job (local) | `factory/state/<id>/session`: the session hash |
| `main` health (local) | `factory/state/main.md` |
| The day's prices (local) | `factory/state/prices.md` |
| Sessions folder (local) | `factory/state/sessions/<hash>/`: the session's `claim`, and `main.json`, what its `stop` lines counted |
| Agents folder (local) | `factory/state/agents/<agent16>`: the job a subagent started under, and `<agent16>.json`, what its `agent-stop` lines counted |

The local files live in the factory state folder, `factory/state/` in the main checkout: gitignored and never committed (what worktree setup copies: `AGENTS.md`, *Worktrees*).

## Pack: `docs/factory/<id>-<slug>/`

Committed. The lasting record of the job.

| File | Written by | Contents |
|---|---|---|
| `spec.md` | factory-spec, factory-enrich | The contract: [formats/spec.md](formats/spec.md) |
| `design.md` | factory-spec, checked by factory-enrich | How the builder carries out the spec: its outputs, rules, order of steps and scripts |
| `context.md` | factory-spec | ADRs, `GLOSSARY.md` terms and code areas the job relies on, each with a link and one line on why; then `## Glossary` |
| `questions.md` | foreman, factory-spec, factory-enrich | The questions and their answers: [formats/questions.md](formats/questions.md) |
| `slices.md` | foreman | Only when the owner approved slices: the goal, each slice in order (title, what it makes work, risk, blocked by, status), and the shared decisions (`stages/2-spec.md`, *Size*) |
| `spec-review.md` | factory-enrich | One `## Cycle <n>` per spec review cycle: [formats/spec-review.md](formats/spec-review.md) |
| `tests.md` | factory-test-writer, foreman | The AC→test table, the stubs and the freeze: [formats/tests.md](formats/tests.md) |
| `proof.md` | factory-prover, foreman | The probe of each assumption, with its command and output: [formats/proof.md](formats/proof.md) |
| `research/*.md` | research subagent, diagnosis subagent | One file per question researched; `diagnosis.md` for a diagnosis (factory skill, *Diagnosis*) |
| `prototype.md` | foreman | What the prototype answered, with screenshots in `exhibits/` |
| `build.md` | factory-builder | One `## Round <n>` per build round: [formats/build.md](formats/build.md) |
| `review-<n>.md` | foreman | The review record for build round `n`: [formats/review.md](formats/review.md) |
| `ledger.md` | `pnpm factory:ledger`, committed by the foreman | The job's numbers, made in step 7: [formats/ledger.md](formats/ledger.md) |
| `exhibits/*.png` | prototype, review | Screenshots, `<route>-<state>-<theme>.png` |

Write the prose of every pack file with [`factory-write`](../factory-write/SKILL.md). The formats on this page and in [formats/](formats/) stay as written: the frontmatter, the headings, the tables' columns, `**Answer:**` and the superseded tag.

**Writing rules**, for every pack file:

- A file has one `#` heading or none. A file written in pieces (rounds, sections by different writers) uses `##` for each piece.
- A file that is mostly a table opens with a **lead** above the table: the counts, and the items that need the owner.
- Every file puts its answer first: the verdict before the testimony, the answer before the discussion, the newest round before the earlier ones.

## Runtime state: `factory/state/<id>/state.md`

Local and gitignored, because it changes often. Frontmatter only:

```yaml
id: 142
slug: dark-mode-for-the-pill
title: Dark mode for the pill
stage: build            # spec | enrich | proof | tests | build | review | pr | done | abandoned
waiting: null           # null, or why it waits on the user: questions | tests | spec-change | high-risk-start | verify | permission | approve | rounds-exhausted | apply
risk: medium            # low | medium | high, once known
round: 2                # build round
open_questions: 0
blocking_questions: 0   # open questions that are blocking; an open entry with no label counts
worktree: /abs/path/to/myna.factory-142-dark-mode-for-the-pill
branch: factory/142-dark-mode-for-the-pill
pr: https://github.com/<owner>/<repo>/pull/150   # once opened
models:                 # stage: model, effort, reason
  spec: { model: opus, reason: clear UI change }
  builder: { model: sonnet, effort: high, reason: small, well specified }
prices: {"fetched":"2026-12-13","models":{"claude-haiku-5-5":{"input":0.1,"cache_write_5m":0.125,"cache_write_1h":0.2,"cache_read":0.01,"output":0.5,"above":{"100000":{"input":0.5,"cache_write_5m":0.625,"cache_write_1h":1,"cache_read":0.05,"output":2.5}}}}}
```

`prices` is the table `pnpm factory:prices <id>` pinned at intake, as one line of JSON, or `none` when there was no table. `fetched` is the date of the table. Per model, in dollars per million tokens: `input`, `cache_write_5m`, `cache_write_1h`, `cache_read` and `output`, and `above`, the same five prices for each prompt size (input plus cache read plus cache writes) above which they apply, keyed by that size. A job keeps the prices of its start day, so the foreman's writes of `state.md` keep this line as it is.


## Job log: `factory/state/<id>/log.jsonl`

Local and gitignored. One JSON object per line, one line per event, appended by `pnpm factory:claim <id>` and the hooks in `.claude/hooks/factory-log.sh` once a Claude Code session claims the job. It holds numbers, times, model names, subagent types and hashes, never the text of a message, a reply or a tool. The ledger (#547) reads it.

| Key | Events | Value |
|---|---|---|
| `v` | every | `1`, the format version |
| `time` | every | Unix time in milliseconds |
| `event` | every | `claim`, `stop` (the foreman's turn ended), `prompt` (a message reached the session), `agent-start` or `agent-stop` (a subagent run) |
| `session` | every | The session hash: the first 8 hex characters of the SHA-256 of the session id |
| `stage`, `waiting` | every | The job's `stage` and `waiting` at that moment; a `waiting` that *Runtime state* doesn't list is `null` |
| `owner` | `prompt` | `false` when the message starts with `<agent-message `, `<task-notification>` or `<cross-session-message `, else `true` |
| `prompt` | `prompt` | The first 16 hex characters of the SHA-256 of the prompt id |
| `origins` | `stop` | `{ "<prompt hash>": "<turnOrigin>" }` for the prompts whose Claude Code transcript line this stop read: `human`, `peer`, `task_notification`, `scheduled`, or `other` |
| `agent_type` | `agent-start`, `agent-stop` | The subagent type, or `other` when it is not a name |
| `agent` | `agent-start`, `agent-stop` | The first 8 hex characters of the SHA-256 of the agent id |
| `tokens` | `stop`, `agent-stop` | Per model (`unknown` when not a name): `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, over the API calls no earlier line counted, each message id once; plus `above`, the same over the calls above each price tier of the job's `prices` |

- **Fields are only added.** A later version adds keys and never renames one or changes its meaning (`AGENTS.md`, *Compatibility*). A reader skips a line it can't parse.
- **The claim.** A session's events reach the log only while its `sessions/<hash>/claim` names the job and the job's `session` file names the session. A claim of the job by another session takes it. A subagent's lines go to the job it started under, whatever the session claims later.
- **A failed hook** writes nothing for that event and stays silent. The ledger marks `partial` the numbers of a loss the log shows: a damaged line, a run with no start or no stop, a turn with no `stop`. A loss the log can't show, such as a `prompt` lost just before a `claim`, changes a number with no mark (#547 spec, *Out of scope*).

## `main` health: `factory/state/main.md`

Written after each merge's check of `main` (factory step 7). Frontmatter: `broken: true | false`, `issue: <link>`, `checked: <time>`.
