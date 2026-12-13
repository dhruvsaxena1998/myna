---
id: 545
title: "Factory: record each job's numbers and owner wait"
issue: https://github.com/dhruvsaxena1998/myna/issues/545
created: 2026-12-13
---
## Summary

Each factory job gets a [job log](context.md#glossary): one JSON line per event, written by hooks into `factory/state/<id>/log.jsonl` in the main checkout. A session [claims](context.md#glossary) its job, and from then on its stops, the owner's messages, and its agents' starts, ends and [token counts](context.md#glossary) go to that job's log. At intake each job [pins the day's prices](context.md#glossary) from models.dev. The log holds numbers, times and names, never text. The ledger that reads the log is slice 2 (#547) and stays out. Low risk, 23 criteria: 18 by test, 5 by reading.

## Problem

The factory records no numbers about a job while it runs. The clean-up of 2026-12-12 removed the usage records with the dashboard ([overview](../../wiki/factory/overview.md), *Decisions*), so nobody can tell how long a job waited on the owner, what its agents cost, or whether a change to the factory made jobs better. The ledger of #547 needs these numbers as they happen, and every job that runs before the log exists is lost data ([Q9](questions.md)).

## What changes

- After `/factory <id>`, `/factory approve <id>`, or a new job's intake, the session's events for that job appear as lines in `factory/state/<id>/log.jsonl` in the main checkout.
- Each line has a format version, a Unix time, the event kind, the 8-character hash of the session id, and the job's stage at that moment. The event kinds are `claim`, `stop`, `prompt`, `agent-start` and `agent-stop`.
- A `stop` line has the foreman's token counts per model for the API calls not counted before. An `agent-stop` line has the agent's token counts per model. A `prompt` line says only whether the owner typed the message.
- A session that claimed no job, or whose job is `done` or `abandoned`, writes nothing. Sessions that work on other things see no output and no delay they can notice.
- `factory/state/prices.md` holds the day's Anthropic prices from models.dev with the date they were fetched. Each job's `state.md` has a `prices` field with the table its intake used, or `none`.
- `format.md`, the factory skill, `config.md`, the three factory wiki pages and `GLOSSARY.md` describe the log, the claim and the prices.

How: [design.md](design.md).

## Must never happen

- **Text from a message, a reply or a tool is stored or shown.** The hooks read the prompt and the transcripts in memory and keep only numbers, model names and agent types ([Q3](questions.md), [Q7](questions.md), #546 *Shared decisions*). Class: security. Failure model ([Q6](questions.md)): a hook that fails writes nothing for that event and stays silent. Failure states:
  - text in `prompt`, `last_assistant_message` or any other hook input field: [AC15](#privacy-and-safety);
  - text, tool input and tool output in transcript lines: [AC15](#privacy-and-safety);
  - a hook input that is not valid JSON, or a crash, whose error would echo the input: [AC15](#privacy-and-safety), [AC16](#privacy-and-safety);
  - an agent type or model name that holds text instead of a name: [AC15](#privacy-and-safety).
- **A hook disturbs a session.** It prints to the session, exits non-zero or runs long ([Q6](questions.md)). Class: correctness. Failure states: `node` not on the path, input not valid JSON, the state folder unwritable, a large transcript, a lock held by another hook: [AC16](#privacy-and-safety), [AC17](#privacy-and-safety).
- **One job's events go to another job's log.** Jobs that run at the same time keep separate numbers ([Q9](questions.md), #546 *Shared decisions*). Class: correctness. Failure states:
  - the session claims another job: [AC2](#the-claim);
  - an agent started under one job stops after the session claimed another: [AC11](#the-hooks);
  - two sessions on two jobs at once: [AC12](#the-hooks);
  - a claim that names a path instead of a job id: [AC3](#the-claim).
- **An API call is counted twice.** Class: correctness. Failure states:
  - the transcript lags, so a call appears only after the stop: [AC7](#the-hooks);
  - a call written as several transcript lines: [AC6](#the-hooks);
  - a crash between recording what was counted and appending the line: [AC14](#the-hooks);
  - a second `SubagentStop` for one agent: [AC10](#the-hooks);
  - two `Stop` hooks of one session at once: [AC7](#the-hooks).
- **A job's state or the price table is lost or damaged.** Class: data loss. Failure model (foreman's decision in the brief, [Q8](questions.md)): a failed fetch keeps the old table and intake goes on; a `state.md` the script can't read fails loudly and is left as it was. Failure states:
  - the fetch times out, fails, or returns a body that is not JSON or has another shape: [AC20](#the-prices);
  - a crash between writing a new file and putting it in place: [AC20](#the-prices);
  - `state.md` missing or with no frontmatter: [AC20](#the-prices);
  - fields of `state.md` other than `prices` changed by the copy: [AC18](#the-prices);
  - an earlier log line rewritten by a later append: [AC12](#the-hooks).

## Acceptance criteria

### The claim

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given a job whose `state.md` has stage `build`, and `CLAUDE_CODE_SESSION_ID` set, `pnpm factory:claim <id>` run from the job's linked worktree writes the session's claim in the main checkout's `factory/state/sessions/<hash>/claim`, and appends to the main checkout's `factory/state/<id>/log.jsonl` exactly one line: `{"v":1,"time":<ms>,"event":"claim","session":"<hash>","stage":"build"}`, where `<hash>` is the first 8 hex characters of the SHA-256 of the session id and `<ms>` is the Unix time in milliseconds. Proved by: tests/factory-claim.node-test.mjs, "AC1: a claim from a worktree maps the session to the job in the main checkout and logs one claim line". |
| AC2 | [test] | A second claim of the same job appends a second `claim` line and keeps the session's first claim time. A claim of job B by a session that claimed job A moves the session to B: the next `stop` event of that session goes to B's log, and A's log gets no new line. Proved by: tests/factory-claim.node-test.mjs, "AC2: claiming twice is safe and a claim of another job moves the session". |
| AC3 | [test] | A claim of a job with no `state.md`, with stage `done` or `abandoned`, or with an id that is not all digits, writes no log line anywhere, removes the session's earlier claim, prints one line saying why, and exits 1. A claim with no `CLAUDE_CODE_SESSION_ID` writes nothing, prints one line, and exits 1. Proved by: tests/factory-claim.node-test.mjs, "AC3: a claim of a missing, finished or unsafe job writes nothing and clears the session". |

### The hooks

| AC | Check | Criterion |
|---|---|---|
| AC4 | [test] | Given no `factory/state/` folder, or a session with no claim, each of the four hook events (`Stop`, `UserPromptSubmit`, `SubagentStart`, `SubagentStop`) writes no file and makes no folder anywhere in the main checkout. Proved by: tests/factory-log.node-test.mjs, "AC4: with no claim or no state folder, no hook writes anything". |
| AC5 | [test] | Given a claimed job whose `state.md` stage changes from `spec` to `done` between two events, the first event's line has `"stage":"spec"`, and the second event writes nothing. A job with stage `abandoned` also gets nothing. Proved by: tests/factory-log.node-test.mjs, "AC5: each line has the stage at that moment, and a finished job gets nothing". |
| AC6 | [test] | A `Stop` after a claim appends one `stop` line whose `tokens` object has, per model, `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, summed over the main transcript's API calls dated at or after the session's first claim and not counted before. A call written as 3 transcript lines with one `message.id` counts once. A `Stop` with no new call appends a `stop` line with `"tokens":{}`. Proved by: tests/factory-log.node-test.mjs, "AC6: a stop line has the foreman's new calls per model, each message id once". |
| AC7 | [test] | Property test: for a transcript of random calls split at random points into a series of `Stop` events, with lines of a call landing after the stop that should have seen them, the sum of every `stop` line's tokens equals the transcript's per-model sums with each `message.id` once. Two `Stop` hooks of one session started at once count each call once between them. Proved by: tests/factory-log.node-test.mjs, "AC7: across lagging transcripts and overlapping stops, every call is counted exactly once". |
| AC8 | [test] | A `UserPromptSubmit` appends one `prompt` line with `"owner":true` for a typed message, and `"owner":false` for a message that starts with any tag in the hook's list of tags for agent reports, scheduled tasks and messages from other sessions. The line has no field beyond `v`, `time`, `event`, `session`, `stage` and `owner`. Proved by: tests/factory-log.node-test.mjs, "AC8: a prompt line says only whether the owner typed it". |
| AC9 | [test] | A `SubagentStart` appends one `agent-start` line with `agent_type` and `agent`, the first 8 hex characters of the SHA-256 of the agent id. The matching `SubagentStop` appends one `agent-stop` line with the same two fields and a `tokens` object in the form of AC6, summed from the agent's transcript with each `message.id` once. Proved by: tests/factory-log.node-test.mjs, "AC9: an agent's start and stop lines carry its type, hashed id and tokens". |
| AC10 | [test] | A second `SubagentStop` for the same agent id writes nothing. A `SubagentStop` with no earlier `SubagentStart` appends its `agent-stop` line to the session's claimed job. Proved by: tests/factory-log.node-test.mjs, "AC10: an agent is stopped once, even with a lost start or a repeated stop". |
| AC11 | [test] | An agent that starts while the session claims job A, and stops after the session claimed job B, has its `agent-stop` line in A's log and no line in B's log. Proved by: tests/factory-log.node-test.mjs, "AC11: an agent's stop goes to the job it started under". |
| AC12 | [test] | 50 hook processes from two sessions, one claiming job A and one job B, run at once: A's log and B's log each hold exactly their own session's lines, every line parses as JSON and ends in a newline, and the lines that were in each log before the run are unchanged byte for byte. Proved by: tests/factory-log.node-test.mjs, "AC12: concurrent hooks append whole lines to their own job's log only". |
| AC13 | [test] | Given a job whose `state.md` prices list a tier for a model above a prompt size, that model's tokens in a `stop` or `agent-stop` line also hold `above`, keyed by the threshold, with the same fields summed over only the calls whose prompt (input plus cache read plus cache writes) was larger. With `prices: none`, no `above` is written. Proved by: tests/factory-log.node-test.mjs, "AC13: calls above a price tier are summed apart". |
| AC14 | [reading] | In the hook script, each event is written with a single append of one whole line ending in a newline. What was counted (the session's counted message ids, the agent's stop marker) is recorded before that append, so a crash between the two loses the event and never counts it twice. |

### Privacy and safety

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | Fault matrix: a unique canary string is put in every text field of the hook inputs (`prompt`, `last_assistant_message`, `cwd`, and every field the hooks don't store), in every text, tool-input and tool-output field of the transcripts, and in `agent_type` and model name values that are not names (with spaces or slashes, or over 64 characters). Each event kind runs with each of these faults: none, input not valid JSON, transcript missing, a transcript line not valid JSON, usage fields not numbers, `state.md` unreadable. After every run, no file under `factory/state/` and nothing on the hook's stdout or stderr holds the canary. An unsafe `agent_type` is written as `other` and an unsafe model name as `unknown`. Proved by: tests/factory-log.node-test.mjs, "AC15: no canary text reaches any file or output in any fault". |
| AC16 | [test] | Fault matrix: each event kind runs with each of these faults: input not valid JSON, empty input, `node` not on the path, `factory/state/` read-only, the session's lock held by another hook, a 50 MB transcript. The hook exits 0, prints nothing on stdout or stderr, and returns within 5 s. Proved by: tests/factory-log.node-test.mjs, "AC16: every hook fault exits 0 in silence within 5 s". |
| AC17 | [reading] | `.claude/settings.json` registers `.claude/hooks/factory-log.sh` on `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop`, with a `timeout` of 10 s, and keeps its `SessionStart` entry. The wrapper sends the script's stdout and stderr to `/dev/null`, runs it only when `node` is found, and ends with `exit 0`. |

### The prices

| AC | Check | Criterion |
|---|---|---|
| AC18 | [test] | Given no `factory/state/prices.md`, `pnpm factory:prices <id>` with the source pointed at a local server that returns a models.dev sample writes `prices.md` with `format: 1`, `fetched: <today>` and the source, and one table row per Anthropic model and tier with `input`, `cache_write_5m`, `cache_write_1h` (2 times `input`), `cache_read` and `output`, and no other provider. It writes the same table as `prices` in the job's `state.md`, with its `fetched` date. Every other line of `state.md` is unchanged byte for byte. Proved by: tests/factory-prices.node-test.mjs, "AC18: a first fetch writes the day's table and pins it in the job's state". |
| AC19 | [test] | Given a `prices.md` fetched today, a second job's `pnpm factory:prices <id>` makes no request to the source and copies that table into its `state.md`. Proved by: tests/factory-prices.node-test.mjs, "AC19: a second job on the same day uses the day's table without a fetch". |
| AC20 | [test] | Fault matrix: the source times out, answers 500, returns a body that is not JSON, or returns JSON with no Anthropic model in the expected shape; each with an older `prices.md` present and with no `prices.md`. The script makes at most 4 requests, leaves an older `prices.md` unchanged byte for byte, writes that table with its older `fetched` date into `state.md` (or `prices: none` when there is no table), prints one line naming the failed call and the table's date, and exits 0. A leftover temporary file from a crash is ignored and removed. A `state.md` that is missing or has no frontmatter is left as it was, and the script exits 1 with one line saying why. Proved by: tests/factory-prices.node-test.mjs, "AC20: a failed fetch or a bad state file never damages the table or the job's state". |
| AC21 | [reading] | The prices script gives the fetch a 60 s timeout and at most 3 retries waiting 2, 4 and 8 s, starts itself under `caffeinate -i` with the `MYNA_CAFFEINATED` guard, and writes `prices.md` and `state.md` each to a temporary file that it then renames into place. |

### The rules and the docs

| AC | Check | Criterion |
|---|---|---|
| AC22 | [reading] | The factory skill tells the foreman to run `pnpm factory:claim <id>` as its first action on `/factory <id>` and `/factory approve <id>`, and whenever it turns to another job in the same session. Intake (`stages/1-intake.md`) runs the claim and then `pnpm factory:prices <id>` once `state.md` is written. `format.md` names the log, `prices.md` and the sessions folder in its *Ids* table, adds `prices` to *Runtime state*, and has a section for the job log that gives each event's fields, the format version and the rule that fields are only added. `config.md` has a `## Prices` section with the source and the rule, and no price. |
| AC23 | [reading] | `docs/wiki/factory/overview.md`, `pack.md` and `stages.md` carry the changes `context.md` lists under `## Wiki pages`. `GLOSSARY.md` has the terms job log, claim and owner wait under a `## Factory` heading. The ADR that `context.md` lists under `## New ADR` is in `docs/adr/`. |

## Out of scope

- The ledger: computing owner wait, cost, minutes per stage and counts, committing `ledger.md`, and deleting the log after the merge (#547, [Q2](questions.md)).
- Any report across jobs, and logs for jobs that ran before this merges ([Q1](questions.md), #546).
- Marking numbers `partial`: slice 2 does that from gaps in the log ([Q6](questions.md)).
- A turn that ends with an API error (`StopFailure`) or an interrupt: Claude Code runs no `Stop` hook, so no `stop` line is written. Its calls are counted at the next `stop`.
- Fast mode and the US-only price multiplier: the log doesn't record them, and the prices are the standard ones.
- Removing old folders under `factory/state/sessions/`.
- OpenTelemetry metrics ([Q3](questions.md) option b).

## Risk

The diff adds Node scripts and a shell wrapper under `.claude/hooks/` and `scripts/`, their tests under `tests/`, hook entries in `.claude/settings.json`, two `package.json` scripts and docs. It touches no file under `src/`, `src-tauri/` or `extension/`. No row of `.claude/skills/factory-review/risk.md` above *Low* matches: *Stored data* and *Concurrency* name the app's storage and Rust primitives, and the hooks' lock is in dev tooling. Tier: **low**.

## Assumptions

- A1: The hook's `session_id` equals `CLAUDE_CODE_SESSION_ID` in a Bash command, across `/clear` and `/compact`. settled: docs/factory/545-factory-record-each-jobs-numbers/research/session-id.md:7
- A2: `SubagentStart` and `SubagentStop` carry the parent session's `session_id`, the one the foreman's claim used. probe needed: a test hook that writes only the event name and the hash of `session_id`, a background agent started from a session, and a compare with the hash of that session's `CLAUDE_CODE_SESSION_ID`.
- A3: `SubagentStop` fires for a background agent that finishes after the parent's turn has ended. probe needed: the same test hook, a background agent that runs past the parent's `Stop`, and a check that its `SubagentStop` line comes after the `Stop` line. If it doesn't fire, the spec changes to the fallback in research/hook-token-usage.md section 4: at each `Stop`, sum the session's agent transcripts not yet recorded.
- A4: A background agent's report, a scheduled task and a message from another session reach `UserPromptSubmit` with a fixed tag at the start of `prompt` that a typed message never has. probe needed: a test hook that writes only the first 30 characters of `prompt` to a file in the worktree for each of the three cases, read once and deleted; the tags found become the hook's tag list.
- A5: The transcript may lag at `Stop`, and a call missing at one `Stop` is in the file at the next one with the same `message.id`, so counting by `message.id` never counts it twice. probe needed: a test hook that records, at each `Stop`, the message ids and their line counts in the transcript over several turns, then a compare of each `Stop`'s set with the next.
- A6: Concurrent appends of single lines under 1 KB to one file from separate processes don't interleave on macOS APFS. probe needed: 100 processes that each append 100 lines of 900 bytes to one file with one `appendFileSync` call per line, then a check that every line parses.
- A7: `node` is on the path of the processes Claude Code starts for hooks in this repo. probe needed: a test hook that writes the result of `command -v node` to a file in the worktree.
- A8: models.dev keeps the `api.json` shape seen on 2026-12-13: `anthropic.models.<id>.cost` with `input`, `output`, `cache_read`, `cache_write` and a `tiers` list. settled: docs/factory/545-factory-record-each-jobs-numbers/research/session-id.md:18, for that date; AC20 covers a changed shape.
- A9: Anthropic prices a 1-hour cache write at 2 times the input price, for every model. settled: docs/factory/545-factory-record-each-jobs-numbers/research/hook-token-usage.md:67
- A10: An assistant line in a transcript has a `timestamp` that the hook can compare with the claim time. probe needed: a script that prints, for each assistant line of one local transcript, only whether `timestamp` parses as a date.
- A11: The exact shape of a models.dev `tiers` entry (its threshold field and its cost fields). probe needed: a script that fetches `api.json` and prints only the keys and number types of `anthropic.models.claude-haiku-5-5.cost.tiers`.
