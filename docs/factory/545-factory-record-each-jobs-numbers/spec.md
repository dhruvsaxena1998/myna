---
id: 545
title: "Factory: record each job's numbers and owner wait"
issue: https://github.com/dhruvsaxena1998/myna/issues/545
created: 2026-12-13
---
## Summary

Each factory job gets a [job log](context.md#glossary): one JSON line per event, written by hooks into `factory/state/<id>/log.jsonl` in the main checkout. A session [claims](context.md#glossary) its job, and from then on its stops, the owner's messages, and its agents' starts, ends and [token counts](context.md#glossary) go to that job's log. At intake each job [pins the day's prices](context.md#glossary) from models.dev. The log holds numbers, times and names, never text. The ledger that reads the log is slice 2 (#547) and stays out. Low risk, 26 criteria: 19 by test, 7 by reading.

## Problem

The factory records no numbers about a job while it runs. The clean-up of 2026-12-12 removed the usage records with the dashboard ([overview](../../wiki/factory/overview.md), *Decisions*), so nobody can tell how long a job waited on the owner, what its agents cost, or whether a change to the factory made jobs better. The ledger of #547 needs these numbers as they happen, and every job that runs before the log exists is lost data ([Q9](questions.md)).

## What changes

- After `/factory <id>`, `/factory approve <id>`, or a new job's intake, the session's events for that job appear as lines in `factory/state/<id>/log.jsonl` in the main checkout.
- Each line has a format version, a Unix time, the event kind, the 8-character hash of the session id, and the job's stage and `waiting` reason at that moment. The event kinds are `claim`, `stop`, `prompt`, `agent-start` and `agent-stop`.
- A `stop` line has the foreman's token counts per model for the API calls not counted before. An `agent-stop` line has the agent's token counts per model. A `prompt` line says only whether the owner typed the message.
- One session holds a job at a time: a claim takes the job from every other session that claimed it, and their later events go to no log ([Q22](questions.md)).
- A session that claimed no job, whose job another session claimed since, or whose job is `done` or `abandoned`, writes nothing. Sessions that work on other things see no output and no delay they can notice.
- `factory/state/prices.md` holds the day's Anthropic prices from models.dev with the date they were fetched. Each job's `state.md` has a `prices` field with the table its intake used, or `none`.
- `format.md`, the factory skill, `config.md`, the three factory wiki pages and `GLOSSARY.md` describe the log, the claim and the prices.

How: [design.md](design.md).

## Must never happen

- **Text from a message, a reply or a tool is stored or shown.** The hooks read the prompt and the transcripts in memory and keep only numbers, model names and agent types ([Q3](questions.md), [Q7](questions.md), #546 *Shared decisions*). Class: security. Failure model ([Q6](questions.md)): a hook that fails writes nothing for that event and stays silent. Failure states:
  - text in `prompt`, `last_assistant_message` or any other hook input field: [AC15](#privacy-and-safety);
  - text, tool input and tool output in transcript lines: [AC15](#privacy-and-safety);
  - a hook input that is not valid JSON, or a crash, whose error would echo the input: [AC15](#privacy-and-safety), [AC16](#privacy-and-safety);
  - an agent type or model name that holds text instead of a name: [AC15](#privacy-and-safety);
  - a `message.id` that holds text, kept in the record of counted calls: [AC15](#privacy-and-safety);
  - the proof's probe of the prompt tags (A4) reading a typed message: A4 runs its test hook only in a session opened for the probe, whose typed messages are the probe's own fixed prompts, and records only a leading tag ([Q15](questions.md), [Q30](questions.md)).
- **A hook disturbs a session.** It prints to the session, exits non-zero or runs long ([Q6](questions.md)). Class: correctness. Failure states:
  - `node` not on the path, input not valid JSON, the state folder unwritable, a large transcript, a lock held by another hook: [AC16](#privacy-and-safety), [AC17](#privacy-and-safety);
  - the normal path, with no fault, in a session with or without a claim: [AC16](#privacy-and-safety) ([Q14](questions.md));
  - a long transcript read whole at the first `Stop` after a claim, which a hook killed by its own timer would read again at every later `Stop`: [AC16](#privacy-and-safety) ([Q31](questions.md)).
- **One job's events go to another job's log.** Jobs that run at the same time keep separate numbers ([Q9](questions.md), #546 *Shared decisions*). Class: correctness. Failure states:
  - the session claims another job: [AC2](#the-claim);
  - calls of job A that no `stop` counted yet when the session claims job B: [AC2](#the-claim) ([Q11](questions.md));
  - an agent started under one job stops after the session claimed another, after its claim was removed, or after `/clear` gave the session a new id: [AC11](#the-hooks) ([Q12](questions.md));
  - an agent with no start record (its `SubagentStart` found no claim, or failed): [AC10](#the-hooks) ([Q12](questions.md));
  - two sessions on two jobs at once: [AC12](#the-hooks);
  - a claim that names a path instead of a job id: [AC3](#the-claim);
  - a crash in a claim between its writes, when the session had claimed another job before: [AC25](#the-claim) ([Q24](questions.md));
  - a second session claims the job while the first stays open, so the first session's later messages and calls would land in the job's log: [AC24](#the-claim) ([Q22](questions.md), [Q24](questions.md));
  - two sessions claim one job at the same moment: [AC24](#the-claim) ([Q24](questions.md)).
- **An API call is counted twice.** Token counts by `message.id` ([Q3](questions.md)), only calls of the session's time on the job ([Q10](questions.md)). Class: correctness. Failure states:
  - the transcript lags, so a call appears only after the stop: [AC7](#the-hooks);
  - a call written as several transcript lines: [AC6](#the-hooks);
  - a crash between recording what was counted and appending the line: [AC14](#the-hooks);
  - a second `SubagentStop` for one agent: [AC10](#the-hooks);
  - two `Stop` hooks of one session at once: [AC7](#the-hooks);
  - a lock left by a killed hook, found stale by two `Stop` hooks at once: [AC7](#the-hooks) ([Q13](questions.md));
  - a record of counted calls (`main.json`) that is not valid JSON: [AC7](#the-hooks) ([Q13](questions.md)).
- **A job's state or the price table is lost or damaged.** Class: data loss. Failure model (foreman's decision in the brief, [Q8](questions.md)): a failed fetch keeps the old table and intake goes on; a `state.md` the script can't read fails loudly and is left as it was. Failure states:
  - the fetch times out, fails, or returns a body that is not JSON or has another shape: [AC20](#the-prices);
  - a crash between writing a new file and putting it in place: [AC20](#the-prices);
  - a crash after `prices.md` is written and before `state.md` is: [AC19](#the-prices) ([Q16](questions.md));
  - two runs of the prices script at once: [AC20](#the-prices) ([Q16](questions.md));
  - a `prices.md` that is there but doesn't parse: [AC20](#the-prices) ([Q16](questions.md));
  - a second run for a job that already pinned its prices: [AC19](#the-prices) ([Q16](questions.md));
  - `state.md` missing or with no frontmatter: [AC20](#the-prices);
  - a `prices` line in `state.md` that is neither `none` nor a table, which a second `prices` line would duplicate: [AC20](#the-prices) ([Q28](questions.md));
  - fields of `state.md` other than `prices` changed by the copy: [AC18](#the-prices);
  - the foreman's later writes of `state.md` dropping the `prices` line: [AC22](#the-rules-and-the-docs) ([Q16](questions.md));
  - an earlier log line rewritten by a later append: [AC12](#the-hooks).

## Acceptance criteria

### The claim

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given a job whose `state.md` has stage `build` and `waiting: null`, and `CLAUDE_CODE_SESSION_ID` set, `pnpm factory:claim <id>` run from the job's linked worktree appends to the main checkout's `factory/state/<id>/log.jsonl` exactly one line, `{"v":1,"time":<ms>,"event":"claim","session":"<hash>","stage":"build","waiting":null}`, then writes `<hash>` in the main checkout's `factory/state/<id>/session`, and then writes the session's claim in `factory/state/sessions/<hash>/claim`. `<hash>` is the first 8 hex characters of the SHA-256 of the session id and `<ms>` is the Unix time in milliseconds. Proved by: tests/factory-claim.node-test.mjs, "AC1: a claim from a worktree maps the session to the job in the main checkout and logs one claim line". |
| AC2 | [test] | A second claim of the same job, with no other session's claim of it in between, appends a second `claim` line, and the session's next `stop` still counts the calls dated between the first and the second claim. A claim of job B by a session that claimed job A moves the session to B: the session's next `stop` goes to B's log and counts only calls dated at or after B's claim; a call dated before B's claim that no `stop` counted goes to no log, and no later `stop` counts it; A's log gets no new line. Proved by: tests/factory-claim.node-test.mjs, "AC2: claiming twice is safe and a claim of another job moves the session". |
| AC3 | [test] | A claim of a job with no `state.md`, with a `stage` that is missing or not one of `spec`, `enrich`, `proof`, `tests`, `build`, `review` and `pr` (`done` and `abandoned` included), or with an id that is not all digits, writes no log line anywhere, removes the session's earlier claim, prints one line saying why, and exits 1. A claim whose log line can't be appended (the job's folder read-only) removes the session's earlier claim, prints one line, and exits 1. A claim whose job `session` file or session claim file can't be written (a folder in its place) prints one line and exits 1, and the session's later `Stop`, `UserPromptSubmit` and `SubagentStart` events write nothing in any log. A claim with no `CLAUDE_CODE_SESSION_ID` writes nothing, prints one line, and exits 1. Proved by: tests/factory-claim.node-test.mjs, "AC3: a claim of a missing, finished or unsafe job writes nothing and clears the session". |
| AC24 | [test] | Given session S1 that claimed job A, a claim of A by session S2 writes S2's hash in `factory/state/A/session`. After it, S1's `Stop`, `UserPromptSubmit` and `SubagentStart` events write nothing in any log, and S2's go to A's log. An agent that S1 started under A before S2's claim still has its `agent-stop` line in A's log (AC11). When S1 claims A again, it takes A back, and its next `stop` counts only calls dated at or after that claim. Two claims of A by S1 and S2 started at once leave exactly one of the two sessions whose later events reach A's log. A job whose `session` file is missing or unreadable gets no line from a `Stop`, `UserPromptSubmit` or `SubagentStart` hook; an agent that started under the job before then still gets its `agent-stop` line (AC11). Proved by: tests/factory-claim.node-test.mjs, "AC24: a claim takes the job from every other session". |
| AC25 | [reading] | In the claim script, the session's earlier claim file is removed before the `claim` line is appended, the job's `session` file is written after that line, and the session's claim file last, each file through a temporary file and a rename. A crash at any point leaves the session unclaimed, or claimed by the job its last `claim` line names. |

### The hooks

| AC | Check | Criterion |
|---|---|---|
| AC4 | [test] | Given no `factory/state/` folder, or a session with no claim and no agent that started under one, each of the four hook events (`Stop`, `UserPromptSubmit`, `SubagentStart`, `SubagentStop`) writes no file and makes no folder anywhere in the main checkout. Proved by: tests/factory-log.node-test.mjs, "AC4: with no claim or no state folder, no hook writes anything". |
| AC5 | [test] | Given a claimed job whose `state.md` changes from stage `spec` with `waiting: questions` to stage `done` between two events, the first event's line has `"stage":"spec","waiting":"questions"`, and the second event writes nothing. A `waiting` value that is not one of those `format.md` *Runtime state* lists is written as `null`. A job with stage `abandoned` also gets nothing. Proved by: tests/factory-log.node-test.mjs, "AC5: each line has the stage at that moment, and a finished job gets nothing". |
| AC6 | [test] | A `Stop` after a claim appends one `stop` line whose `tokens` object has, per model, `input`, `output`, `cache_read`, `cache_write_5m`, `cache_write_1h` and `calls`, summed over the main transcript's API calls dated at or after the time the session started on the job (its first claim of the job, reset by the claims AC2 and AC24 name) and not counted before. A call written as 3 transcript lines with one `message.id` counts once. A `Stop` with no new call appends a `stop` line with `"tokens":{}`. Proved by: tests/factory-log.node-test.mjs, "AC6: a stop line has the foreman's new calls per model, each message id once". |
| AC7 | [test] | Property test: for a transcript of random calls split at random points into a series of `Stop` events, with lines of a call landing after the stop that should have seen them, the sum of every `stop` line's tokens equals the transcript's per-model sums with each `message.id` once. Two `Stop` hooks of one session started at once count each call once between them, and each appends its `stop` line, the one that finds the lock held with `"tokens":{}`. Given a `lock` older than 30 s, two `Stop` hooks started at once count each call once between them. Given a `main.json` that is not valid JSON, the next `Stop` appends `"tokens":{}` and no later `stop` counts a call that was in the transcript at that `Stop`. Proved by: tests/factory-log.node-test.mjs, "AC7: across lagging transcripts and overlapping stops, every call is counted exactly once". |
| AC8 | [test] | The hook's list of tags holds at least one tag for each case that A4 finds reaching `UserPromptSubmit`: an agent's report, a scheduled task, a message from another session, and the notice of a background command or a Monitor. A `UserPromptSubmit` appends one `prompt` line with `"owner":false` for a message that starts with a tag in the list, one test case per tag, and `"owner":true` for a typed message. The line has no field beyond `v`, `time`, `event`, `session`, `stage`, `waiting` and `owner`. Proved by: tests/factory-log.node-test.mjs, "AC8: a prompt line says only whether the owner typed it". |
| AC9 | [test] | A `SubagentStart` appends one `agent-start` line with `agent_type` and `agent`, the first 8 hex characters of the SHA-256 of the agent id. The matching `SubagentStop` appends one `agent-stop` line with the same two fields and a `tokens` object in the form of AC6, summed from the agent's transcript with each `message.id` once. Proved by: tests/factory-log.node-test.mjs, "AC9: an agent's start and stop lines carry its type, hashed id and tokens". |
| AC10 | [test] | A second `SubagentStop` for the same agent id writes nothing. A `SubagentStop` with no agent record, because its `SubagentStart` came before the session's claim or its hook failed, writes nothing in any job's log. Proved by: tests/factory-log.node-test.mjs, "AC10: an agent is stopped once, even with a lost start or a repeated stop". |
| AC11 | [test] | An agent that starts while the session claims job A has its `agent-stop` line in A's log and no line in any other log when it stops after the session claimed job B, after the session's claim was removed (AC3), and when its `SubagentStop` carries another session id (a `/clear` between start and stop). Proved by: tests/factory-log.node-test.mjs, "AC11: an agent's stop goes to the job it started under". |
| AC12 | [test] | 50 hook processes from two sessions, one claiming job A and one job B, run at once: A's log and B's log each hold exactly their own session's lines, every line parses as JSON and ends in a newline, and the lines that were in each log before the run are unchanged byte for byte. Proved by: tests/factory-log.node-test.mjs, "AC12: concurrent hooks append whole lines to their own job's log only". |
| AC13 | [test] | Given a job whose `state.md` prices list a tier for a model above a prompt size, that model's tokens in a `stop` or `agent-stop` line also hold `above`, keyed by the threshold, with the same fields summed over only the calls whose prompt (input plus cache read plus cache writes) was larger. With `prices: none`, no `prices` field, or a `prices` value that is not valid JSON, no `above` is written and the line is still appended. Proved by: tests/factory-log.node-test.mjs, "AC13: calls above a price tier are summed apart". |
| AC14 | [reading] | In the hook script, each event is written with a single append of one whole line ending in a newline. What was counted (the session's counted message ids, the agent's stop marker) is recorded before that append, so a crash between the two loses the event and never counts it twice. |

### Privacy and safety

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | Fault matrix: a unique canary string is put in every text field of the hook inputs (`prompt`, `last_assistant_message`, `cwd`, and every field the hooks don't store), in every text, tool-input and tool-output field of the transcripts, in `message.id` values, and in `agent_type` and model name values that are not names (with spaces or slashes, or over 64 characters). Each event kind runs with each of these faults: none, input not valid JSON, transcript missing, a transcript line not valid JSON, usage fields not numbers, `state.md` unreadable. After every run, no file under `factory/state/` and nothing on the hook's stdout or stderr holds the canary. An unsafe `agent_type` is written as `other` and an unsafe model name as `unknown`. Proved by: tests/factory-log.node-test.mjs, "AC15: no canary text reaches any file or output in any fault". |
| AC16 | [test] | Fault matrix: each event kind runs with each of these faults: input not valid JSON, empty input, `node` not on the path, `factory/state/` read-only, the session's lock held by another hook, a 50 MB transcript. The hook exits 0, prints nothing on stdout or stderr, and returns within 5 s. With no fault, each event kind returns within 1 s, both in a session with no claim and in a claimed session with a 1 MB transcript. With no fault, a claimed session's first `Stop` over a 20 MB main transcript that no `Stop` read before appends its `stop` line within 2 s. Proved by: tests/factory-log.node-test.mjs, "AC16: every hook fault exits 0 in silence within 5 s". |
| AC17 | [reading] | `.claude/settings.json` registers `.claude/hooks/factory-log.sh` on `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop`, with a `timeout` of 10 s, and keeps its `SessionStart` entry. The wrapper sends the script's stdout and stderr to `/dev/null`, runs it only when `node` is found, and ends with `exit 0`. |

### The prices

| AC | Check | Criterion |
|---|---|---|
| AC18 | [test] | Given no `factory/state/prices.md`, `pnpm factory:prices <id>` with the source pointed at a local server that returns a models.dev sample writes `prices.md` with `format: 1`, `fetched: <today>` (the date in the local time zone; the test sets `TZ`) and the source, and one table row per Anthropic model and tier with `input`, `cache_write_5m`, `cache_write_1h` (2 times `input`), `cache_read` and `output`, and no other provider. It writes the same table as `prices` in the job's `state.md`, with its `fetched` date. Every other line of `state.md` is unchanged byte for byte. Proved by: tests/factory-prices.node-test.mjs, "AC18: a first fetch writes the day's table and pins it in the job's state". |
| AC19 | [test] | Given a `prices.md` fetched today, a second job's `pnpm factory:prices <id>` makes no request to the source and copies that table into its `state.md`. A run for a job whose `state.md` already has a `prices` table leaves `state.md` and `prices.md` unchanged byte for byte, makes no request, prints one line naming the pinned date, and exits 0. A run for a job with `prices: none` or no `prices` field pins the table this run gets, as AC18. Proved by: tests/factory-prices.node-test.mjs, "AC19: a second job on the same day uses the day's table without a fetch". |
| AC20 | [test] | Fault matrix: the source times out, answers 500, returns a body that is not JSON, or returns JSON with no Anthropic model in the expected shape; each with an older `prices.md` present, with no `prices.md`, and with a `prices.md` that doesn't parse (no `format: 1`, no valid `fetched` date, or no table row). The script makes at most 4 requests, leaves any `prices.md` there unchanged byte for byte, and exits 0. With a good older table it writes that table with its older `fetched` date into `state.md` and prints `prices: <the failed call>; using the table of <date>`; with no table or one that doesn't parse, it writes `prices: none` and prints `prices: <the failed call>; no table, prices none`. A `prices.md` that doesn't parse is fetched again even when it says `fetched` today, and a good fetch replaces it. A temporary file older than 10 minutes is removed, and a younger one is left alone. Two runs for two jobs started at once both pin a table, and `prices.md` ends whole. A `state.md` that is missing, has no frontmatter, or has a `prices` value that is neither `none` nor valid JSON with `fetched` is left as it was byte for byte, and the script exits 1 with one line saying why. Proved by: tests/factory-prices.node-test.mjs, "AC20: a failed fetch or a bad state file never damages the table or the job's state". |
| AC21 | [reading] | The prices script gives the fetch a 60 s timeout and at most 3 retries waiting 2, 4 and 8 s, starts itself under `caffeinate -i` with the `MYNA_CAFFEINATED` guard, and writes `prices.md` and `state.md` each to a temporary file that it then renames into place. |

### The rules and the docs

| AC | Check | Criterion |
|---|---|---|
| AC22 | [reading] | The factory skill tells the foreman to run `pnpm factory:claim <id>` as its first action on `/factory <id>` and `/factory approve <id>`, and whenever it turns to another job in the same session, and its *State* rule says the foreman's writes of `state.md` keep the `prices` line as it is. Intake (`stages/1-intake.md`) runs the claim and then `pnpm factory:prices <id>` after step 4 has written `models`. `format.md` names the log, the job's `session` file, `prices.md`, the sessions folder and the agents folder in its *Ids* table, adds `prices` to *Runtime state* with the shape of its JSON (`fetched`, and per model the five prices and the tiers above a prompt size), and has a section for the job log that gives each event's fields, the format version and the rule that fields are only added. `config.md` has a `## Prices` section with the source and the rule, and no price. |
| AC26 | [reading] | The factory skill tells the foreman that when `pnpm factory:claim <id>` or `pnpm factory:prices <id>` exits 1, it goes on with the job as if the script had passed, and shows the owner the script's printed line once, in its next message ([Q35](questions.md)). |
| AC23 | [reading] | `docs/wiki/factory/overview.md`, `pack.md` and `stages.md` carry the changes `context.md` lists under `## Wiki pages`. `GLOSSARY.md` has the terms job log, claim, owner wait and event under a `## Factory` heading, each with an `_Avoid_` line, and the job log's and the event's keep them apart from **Trace** and **AI log**. The ADR that `context.md` lists under `## New ADR` is in `docs/adr/`. |

## Out of scope

- The ledger: computing owner wait, cost, minutes per stage and counts, committing `ledger.md`, and deleting the log after the merge (#547, [Q2](questions.md)).
- Any report across jobs, and logs for jobs that ended before this merges ([Q1](questions.md), #546). A job in flight on the merge day is logged from its next claim, gets no pinned prices and so no `above`, and slice 2 marks its numbers `partial` ([Q23](questions.md)).
- Marking numbers `partial`: slice 2 does that from gaps in the log ([Q6](questions.md)).
- A turn that ends with an API error (`StopFailure`) or an interrupt: Claude Code runs no `Stop` hook, so no `stop` line is written. Its calls are counted at the next `stop`.
- Fast mode and the US-only price multiplier: the log doesn't record them, and the prices are the standard ones.
- Removing old folders under `factory/state/sessions/` and old files under `factory/state/agents/`.
- OpenTelemetry metrics ([Q3](questions.md) option b).

## Risk

The diff adds Node scripts and a shell wrapper under `.claude/hooks/` and `scripts/`, their tests under `tests/`, hook entries in `.claude/settings.json`, two `package.json` scripts and docs. It touches no file under `src/`, `src-tauri/` or `extension/`. No row of `.claude/skills/factory-review/risk.md` above *Low* matches: *Stored data* and *Concurrency* name the app's storage and Rust primitives, and the hooks' lock is in dev tooling. The `spawnSync` calls (`caffeinate`, `git`) are a dev script starting tools and waiting for them, not the app's threads or async code that *Concurrency* means. *User data loss* names a user's notes, recordings and markdown files; the prices script rewrites `factory/state/<id>/state.md`, the factory's own gitignored job state, and AC18 to AC20 cover it. Tier: **low**.

## Assumptions

- A1: The hook's `session_id` equals `CLAUDE_CODE_SESSION_ID` in a Bash command, across `/clear` and `/compact`. settled: docs/factory/545-factory-record-each-jobs-numbers/research/session-id.md:7
- A2: `SubagentStart` and `SubagentStop` carry the parent session's `session_id`, the one the foreman's claim used. probe needed: a test hook that writes only the event name and the hash of `session_id`, a background agent started from a session, and a compare with the hash of that session's `CLAUDE_CODE_SESSION_ID`.
- A3: `SubagentStop` fires for a background agent that finishes after the parent's turn has ended. probe needed: the same test hook, a background agent that runs past the parent's `Stop`, and a check that its `SubagentStop` line comes after the `Stop` line. If it doesn't fire, the spec changes to the fallback in research/hook-token-usage.md section 4: at each `Stop`, sum the session's agent transcripts not yet recorded.
- A4: A background agent's report, a scheduled task, a message from another session, and the notice that a background command finished or a Monitor fired, each either don't reach `UserPromptSubmit` or reach it with a fixed tag at the start of `prompt` that a typed message never has. probe needed: a test hook, registered only in a session opened for the probe (`claude --settings <probe file>`) in which the only typed messages are the probe's own fixed prompts, that, for a `prompt` that starts with `<`, writes only the text up to and including the first `>`, at most 40 characters, and for any other `prompt` writes only `other`, to a file in the worktree for each of the five cases, read once and deleted; the tags found become the hook's tag list. No message of the owner's own sessions reaches the test hook. If a case reaches `UserPromptSubmit` with no fixed tag, the spec changes before the build.
- A5: The transcript may lag at `Stop`, and a call missing at one `Stop` is in the file at the next one with the same `message.id`, so counting by `message.id` never counts it twice. probe needed: a test hook that records, at each `Stop`, the message ids and their line counts in the transcript over several turns, then a compare of each `Stop`'s set with the next.
- A6: Concurrent appends of single lines under 1 KB to one file from separate processes don't interleave on macOS APFS. probe needed: 100 processes that each append 100 lines of 900 bytes to one file with one `appendFileSync` call per line, then a check that every line parses.
- A7: `node` is on the path of the processes Claude Code starts for hooks in this repo. probe needed: a test hook that writes the result of `command -v node` to a file in the worktree.
- A8: models.dev keeps the `api.json` shape seen on 2026-12-13: `anthropic.models.<id>.cost` with `input`, `output`, `cache_read`, `cache_write` and a `tiers` list. settled: docs/factory/545-factory-record-each-jobs-numbers/research/session-id.md:18, for that date; AC20 covers a changed shape.
- A9: Anthropic prices a 1-hour cache write at 2 times the input price, for every model. settled: docs/factory/545-factory-record-each-jobs-numbers/research/hook-token-usage.md:67
- A10: An assistant line in a transcript has a `timestamp` that the hook can compare with the claim time. probe needed: a script that prints, for each assistant line of one local transcript, only whether `timestamp` parses as a date.
- A11: The exact shape of a models.dev `tiers` entry (its threshold field and its cost fields). probe needed: a script that fetches `api.json` and prints only the keys and number types of `anthropic.models.claude-haiku-5-5.cost.tiers`.
- A12: An agent's transcript holds every API call of the agent when its `SubagentStop` fires, so reading it once counts the agent whole. probe needed: a test hook that records, at `SubagentStop`, the message ids in the agent transcript, then a compare with the same file a minute later.
- A13: A second `SubagentStop` for one agent id is only a repeat, never a resumed agent with new calls. probe needed: the test hook of A2 run while a finished agent is sent a message, and a check of whether its id fires `SubagentStart` or `SubagentStop` again and whether its transcript gains calls.
- A14: Every transcript line of one `message.id` carries the call's final `usage`, so counting any one line of a call is right. probe needed: a script that prints, for each `message.id` with more than one line in a local transcript, only whether the numeric `usage` fields of its lines are equal.
- A15: Nothing but the foreman writes a job's `state.md`, and the foreman runs the prices script in its own turn, so no write lands between the script's read and its rename. settled: .claude/skills/factory/SKILL.md:30 (the foreman updates it after each step); .claude/hooks/factory-resume.sh:24 only reads it.
- A16: `SubagentStart` and `SubagentStop` carry the same `agent_id` for one agent, also when a `/clear` comes between them. probe needed: the test hook of A2, writing the hash of `agent_id` too, with a background agent that runs across a `/clear`.
