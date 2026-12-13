# Design

Three Node scripts that use only Node's built-in modules, one shell wrapper, three test files, and rule and doc changes. Words are defined in [context.md](context.md#glossary).

## Outputs

| File | What |
|---|---|
| `.claude/hooks/factory-log.sh` | The hook wrapper. Runs `factory-log.mjs` with the hook input on stdin, output discarded, always `exit 0`. |
| `.claude/hooks/factory-log.mjs` | The hook script for `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop`. |
| `scripts/factory-claim.mjs` | The claim. `pnpm factory:claim <id>`. |
| `scripts/factory-prices.mjs` | The day's prices and the copy into a job's `state.md`. `pnpm factory:prices <id>`. |
| `scripts/factory-state.mjs` | Shared helpers: find the main checkout, the 8-character hash, read the `stage` and `prices` of a `state.md`, append a log line, write a file through a temporary file and a rename. |
| `tests/factory-log.node-test.mjs`, `tests/factory-claim.node-test.mjs`, `tests/factory-prices.node-test.mjs` | The tests the spec names. `pnpm test:unit` runs them. |
| `.claude/settings.json` | Four hook entries (AC17). The `SessionStart` entry stays. |
| `package.json` | `"factory:claim": "node scripts/factory-claim.mjs"`, `"factory:prices": "node scripts/factory-prices.mjs"`. `Bash(pnpm:*)` is already allowed, so the foreman needs no new permission. |
| Rules and docs | `.claude/skills/factory/SKILL.md`, `stages/1-intake.md`, `format.md`, `.claude/factory/config.md`, the three wiki pages, `GLOSSARY.md`, the new ADR (AC22, AC23, AC26). |

## Files under `factory/state/` in the main checkout

| Path | Written by | Contents |
|---|---|---|
| `<id>/log.jsonl` | claim, hooks | The job log: one line per event, append only. |
| `<id>/session` | claim | The hash of the one session that holds the job (Q22). |
| `sessions/<hash>/claim` | claim | JSON `{"v":1,"job":"<id>","since":<ms>,"time":<ms>}`. `since` is when the session started on this job: a claim of the same job keeps it, a claim of another job sets it to this claim's time. `time` is this claim's time. |
| `sessions/<hash>/main.json` | `Stop` hook | JSON `{"v":1,"offset":<bytes>,"counted":["<16 hex>",…]}`: how far the main transcript was read, and the first 16 hex characters of the SHA-256 of each message id counted. A message id is never written as read. |
| `agents/<agent16>` | `SubagentStart` hook | JSON `{"v":1,"job":"<id>","since":<ms>}`: the job the agent started under and the time of that start. Made with exclusive create (`wx`) at the agent's first start that logs, and never changed: a later start of the same agent reads it (Q45). Outside `sessions/`, so a start or stop that carries another session id (after `/clear`) finds it. |
| `agents/<agent16>.json` | `SubagentStop` hook | JSON `{"v":1,"counted":["<16 hex>",…]}`: the hashed message ids of the agent's calls that an `agent-stop` line counted (Q44). |
| `agents/<agent16>.lock` | `SubagentStop` hook | A folder made with `mkdir` while a `SubagentStop` of the agent runs. |
| `sessions/<hash>/lock` | `Stop` hook | A folder made with `mkdir` while a `Stop` runs. |
| `prices.md` | prices script | The day's table. |

`<hash>` and `<agent>` are the first 8 hex characters of the SHA-256 of the session id and the agent id; `<agent16>` is the first 16, so agents of every session share one folder without a clash. The full ids are never written.

### One source for each value

- **The claim.** Which job a session works on is in `sessions/<hash>/claim`; which session holds a job is in `<id>/session`. The `claim` lines of the log, which slice 2 reads, record each claim that got as far as its append; they are not the record of who holds the job. A claim whose write of `<id>/session` fails after its line is appended (AC3) leaves that line in the log while the job stays with the session that held it before, whose events still reach the log. A hook logs only when both files agree: the session's claim names the job and the job's `session` names the session. That check is the single point where a claim takes effect. The order of the writes: remove the session's earlier claim file, append the `claim` line, write `<id>/session`, write the session's claim file (AC25). A failed append stops after the removal, so the hooks write nothing rather than log to the earlier job. A crash after the removal leaves the session unclaimed; a crash after `<id>/session` leaves the job held by no claimed session. Either way the events are lost (Q6) until the foreman claims again, and none goes to another job. Two claims of one job at once: the last rename of `<id>/session` wins, and only that session logs (AC24).
- **What a `Stop` counted.** In `main.json` and in the `stop` lines. `main.json` is written first and is the record: a crash before the append loses the event and never counts it twice (AC14).
- **The agent's job.** Only in `agents/<agent16>`, written once, before the agent's first `agent-start` line. Every later start and stop of the agent reads it and goes to that job, whatever the session claims then (AC11).
- **What an agent's stops counted.** In `agents/<agent16>.json` and in the `agent-stop` lines. The `.json` is written first and is the record, as `main.json` is for the session (AC14).
- **A prompt's origin.** The `prompt` line holds `owner`, the tag check at the time of the hook, and the hash of its prompt id; a later `stop` line's `origins` holds the transcript's `turnOrigin` for that hash (Q43). Neither line is rewritten. Slice 2 takes the origin when a `stop` gives one, and `owner` when none does.
- **The price table.** In `prices.md` and in each job's `state.md` `prices`. `prices.md` is written first, then `state.md`. The job's `state.md` pin is the one its cost uses; `prices.md` only feeds the next pin. A crash between the two leaves a new `prices.md` and a `state.md` with no `prices`, and a re-run pins it (AC19).

## The log line

One JSON object, one line, keys in this order:

| Key | Every event | Value |
|---|---|---|
| `v` | yes | `1`, the format version. |
| `time` | yes | Unix time in milliseconds, an integer. |
| `event` | yes | `claim`, `stop`, `prompt`, `agent-start` or `agent-stop`. |
| `session` | yes | The session hash. |
| `stage` | yes | The job's `state.md` `stage` read at that moment, when it is one of `spec`, `enrich`, `proof`, `tests`, `build`, `review`, `pr`. |
| `waiting` | yes | The job's `state.md` `waiting` read at that moment when it is one of the values `format.md` *Runtime state* lists, else `null`. Slice 2 reads owner wait by reason from it (#546 *Shared decisions*). |
| `owner` | `prompt` | `true` or `false`. |
| `prompt` | `prompt` | The first 16 hex characters of the SHA-256 of the input's `prompt_id`. |
| `origins` | `stop`, when it read a user line with a `turnOrigin` | `{ "<prompt hash>": "<turnOrigin>" }`, the value when it matches `^[A-Za-z0-9_:.-]{1,64}$`, else `other`. |
| `agent_type` | `agent-start`, `agent-stop` | The hook input's `agent_type` when it matches `^[A-Za-z0-9_:.-]{1,64}$`, else `other`. |
| `agent` | `agent-start`, `agent-stop` | The agent hash. |
| `tokens` | `stop`, `agent-stop` | `{ "<model>": { "input", "output", "cache_read", "cache_write_5m", "cache_write_1h", "calls", "above"? } }`. `<model>` is `message.model` when it matches the same pattern, else `unknown`. |

Rules:

- Fields are only added. A later version adds keys and raises `v` only when a key's meaning changes, which the compatibility rule forbids (`AGENTS.md`, *Compatibility*). A reader skips a line it can't parse.
- `cache_write_5m` and `cache_write_1h` come from `usage.cache_creation.ephemeral_5m_input_tokens` and `ephemeral_1h_input_tokens`. When `cache_creation` is absent, all of `cache_creation_input_tokens` counts as `cache_write_5m`.
- A usage field that is not a non-negative integer counts as 0 for that call. A line that is not valid JSON is skipped.
- `above` is `{ "<threshold>": { the same five fields and "calls" } }` for each tier the job's `prices` lists for that model, over the calls whose `input + cache_read + cache_write_5m + cache_write_1h` is larger than the threshold. The base fields hold every call, so the base-price part is the base minus `above`.
- A line stays short: per model about 150 bytes, per origin about 40. A line never exceeds 1 KB with the models the factory uses and the few prompts of one turn.

## The claim: `scripts/factory-claim.mjs <id>`

1. Read `CLAUDE_CODE_SESSION_ID`. Missing: print `claim: no session id`, exit 1.
2. Find the main checkout: the first `worktree` of `git worktree list --porcelain`, from the current folder (as `factory-resume.sh` does).
3. Check `<id>` is all digits and `factory/state/<id>/state.md` exists with a `stage` in the list of the log line's `stage`. When not: remove `sessions/<hash>/claim` if present, print one line saying why, exit 1.
4. Read the session's claim and the job's `session`, then remove `sessions/<hash>/claim` if present.
5. Append the `claim` line to `<id>/log.jsonl`. When the append fails: print one line, exit 1.
6. Write `<hash>` to `<id>/session` through a temporary file and a rename. This takes the job from any other session (Q22). When the write fails: print one line, exit 1; the session stays unclaimed (AC3).
7. Write `sessions/<hash>/claim` through a temporary file and a rename. Keep the old `since` only when the old claim named the same job and the job's `session` read in step 4 was this session's hash; else `since` is this claim's time (AC2, AC24). When the write fails: print one line, exit 1; the session stays unclaimed (AC3). Print `claimed <id>`. Exit 0.

The foreman runs it as its first action on `/factory <id>` and `/factory approve <id>`, at intake once `state.md` is written, and before acting on another job in the same session. When the claim or the prices script exits 1, the foreman goes on with the job and shows the owner the printed line once, in its next message (AC26, Q35). A claim ends an owner wait in the ledger (slice 2): an approval can come days later in a new session, whose first message comes before the claim and so is not logged.

## The hooks: `.claude/hooks/factory-log.sh` and `factory-log.mjs`

The wrapper, modeled on `factory-resume.sh`:

```sh
#!/bin/bash
# Hook for UserPromptSubmit, Stop, SubagentStart and SubagentStop (.claude/settings.json): appends the event to the
# claimed factory job's log. Never prints: stdout of UserPromptSubmit becomes session context. Always exits 0.
command -v node >/dev/null 2>&1 && node "$(dirname "$0")/factory-log.mjs" >/dev/null 2>&1
exit 0
```

The script, for each event:

1. Start a 3 s timer that exits the process with code 0, so the hook ends well inside AC16's 5 s. Wrap everything in one `try`; a `catch` exits 0 and writes nothing. Install `process.on("uncaughtException")` and `unhandledRejection` handlers that do the same, so no stack trace with input is printed even if the wrapper's redirect is missing.
2. Read stdin and parse it. Keep only `hook_event_name`, `session_id`, `agent_id`, `agent_type`, `transcript_path`, `agent_transcript_path` and, for `UserPromptSubmit`, the result of the tag check on `prompt` and the hash of `prompt_id`. Drop the parsed object before any write. For `SubagentStart` and `SubagentStop`, an `agent_id` that doesn't match `^[A-Za-z0-9_-]{1,64}$`: exit 0, since it names files in step 6.
3. Find the main checkout from `CLAUDE_PROJECT_DIR`, else `cwd`. No `factory/state/` folder: exit 0.
4. The job: for `SubagentStart` and `SubagentStop`, the `job` of `agents/<agent16>` when it is there and readable. Such an event doesn't read the claim or the job's `session`: its agent goes to the job it started under (AC11, AC24). A `SubagentStop` with no readable record: exit 0 (AC10). For a `SubagentStart` with no record, and every other event, the `job` of `sessions/<hash>/claim`; missing, unreadable, or not all digits: exit 0. Then read `<job>/session`; missing, unreadable, or not this session's hash: exit 0 (AC24).
5. Read the job's `state.md` `stage` and `waiting`. No `stage`, unreadable, `done`, `abandoned` or not in the list: exit 0.
6. Per event:
   - `UserPromptSubmit`: `owner` is `false` when `prompt` starts with one of `NOT_OWNER_PREFIXES`, `<agent-message `, `<task-notification>` and `<cross-session-message ` (proof A4), else `true`. Append `prompt` with `owner` and the hash of `prompt_id`.
   - `SubagentStart`: when step 4 found no record, exclusive-create `agents/<agent16>` with the job and this event's time as `since`; when that fails because another start made it first, read it and use its job. Then append `agent-start`.
   - `SubagentStop`: take the agent's lock with `mkdir agents/<agent16>.lock`, by the `Stop` rule below (held and younger than 30 s: append `agent-stop` with `"tokens":{}` and exit). Read `agents/<agent16>.json` (missing: nothing counted; not valid JSON: as `main.json` below, mark every call of the files as counted, write a fresh `.json`, append `"tokens":{}`). Find the agent's files: `<project>/*/subagents/agent-<agent_id>.jsonl`, where `<project>` is the folder of `transcript_path`, so the files of both sessions around a `/clear` are read (A12). Read each whole. Take the assistant lines whose hashed `message.id` is not in `counted`; those dated before the record's `since` are added to `counted` and summed into no line (Q10); sum the rest per model. Write `agents/<agent16>.json` with the new ids, through a temporary file and a rename, then append `agent-stop`, then remove the lock. A stop with no new call appends `"tokens":{}`, so each run of the agent has its end in the log (Q45).
   - `Stop`: take the lock with `mkdir sessions/<hash>/lock`. If it exists and is younger than 30 s, append `stop` with `"tokens":{}` and exit: the next `Stop` counts these calls. If older, rename it to `lock.stale-<pid>`; only the hook whose rename succeeds removes that and goes on to `mkdir` the lock, and a hook whose rename or `mkdir` fails acts as if the lock were held. Read `main.json`; when it is there and not valid JSON, treat every assistant line of the transcript as counted, write a fresh `main.json` at the transcript's end, append `"tokens":{}` and stop here. Read the main transcript from `offset` (from 0 when the file is shorter than `offset`) up to its last complete line. Take the assistant lines whose hashed `message.id` is not in `counted`. Those dated before the claim's `since` are added to `counted` and summed into no line (Q10, Q11); sum the rest. From the user lines of the same part, those with a `promptId` and a string `turnOrigin`, dated at or after `since`, give `origins` (Q43); each user line is read by one `Stop` only, because `offset` moves past it. Write `main.json` with the new `offset` and the new ids added to `counted`, through a temporary file and a rename. Then append `stop`. Remove the lock.
7. Append with one `fs.appendFileSync(path, line + "\n")` call, which opens with `O_APPEND`.

The order in step 6, the record of what was counted before the append, makes a crash lose an event instead of counting it twice (AC14). A lost event is what slice 2 marks `partial` (Q6).

Finding the main checkout and reading the claim run on every prompt of every session in the repo, so the path with no claim stays within AC16's 1 s.

The tests run the script with a fixed `CLAUDE_PROJECT_DIR` in a temporary git repository, as `tests/factory-resume.node-test.mjs` does, with transcript files they write. For the "`node` not on the path" case they run the wrapper with a `PATH` that has no `node`.

## The prices: `scripts/factory-prices.mjs <id>`

1. First line of the script's start: re-exec under `caffeinate -i` with the `MYNA_CAFFEINATED` guard (`.claude/agents/factory-builder.md`, *Network calls*). In Node: when the variable is unset, `spawnSync("caffeinate", ["-i", process.execPath, ...process.argv.slice(1)], { stdio: "inherit", env: { ...process.env, MYNA_CAFFEINATED: "1" } })` and exit with its status.
2. Find the main checkout as the claim does (its step 2), and read the job's `state.md` there; every file this script reads or writes is under that checkout's `factory/state/`. Missing or with no `---` frontmatter: print one line, exit 1, change nothing. When its `prices` line holds a table (valid JSON with `fetched`), print `prices: kept the table of <date>` and exit 0: a job keeps the prices of its start day (Q5). `prices: none` or no `prices` line goes on. Any other `prices` value: print one line, exit 1, change nothing (AC20, the failure model of Q8).
3. Remove a `prices.md.tmp-*` older than 10 minutes; a younger one may be another run's (each run names its temporary file with its process id). Read `prices.md`. When it parses (`format: 1`, a valid `fetched` date, at least one row) and its `fetched` is today (local date), use it and go to step 6. A `prices.md` that doesn't parse counts as no table.
4. Fetch the source, `FACTORY_PRICES_URL` or else `https://models.dev/api.json`, with `fetch` and `AbortSignal.timeout(60_000)`, and at most 3 retries waiting 2, 4 and 8 s. A test sets `FACTORY_PRICES_TIMEOUT_MS` and `FACTORY_PRICES_BACKOFF_MS` to make these short; they exist only for tests. The fetch only reads, so a re-run is safe.
5. Parse. Keep `anthropic.models.<id>.cost` for each model whose `input`, `output`, `cache_read` and `cache_write` are numbers, and each `tiers` entry with a numeric threshold and the same numbers. `cache_write_5m` is `cache_write`; `cache_write_1h` is 2 times `input` (research/hook-token-usage.md, section 6). No model kept counts as a failed fetch. On success, write `prices.md` through a temporary file and a rename. On a failed fetch, leave `prices.md` as it is, use it when it parses, and print `prices: <the failed call>; using the table of <date>` or `prices: <the failed call>; no table, prices none`.
6. Write the table into `state.md` as one line, `prices: {"fetched":"<date>","models":{"<model>":{"input":…,"cache_write_5m":…,"cache_write_1h":…,"cache_read":…,"output":…,"above":{"<threshold>":{the same five prices}}}}}` (JSON is valid YAML; `above` only for a model with tiers; dollars per million tokens), or `prices: none`. `format.md` *Runtime state* gives this shape, which slice 2 reads (AC22). Replace an existing `prices: none` line, or add one before the closing `---`. Keep every other line byte for byte. Write through a temporary file and a rename. Exit 0.

The exit 0 after a failed fetch departs from the builder's network rule (exit non-zero after the last retry). The reason: the foreman's decision is that intake goes on with the old table or `none`, and the printed line names the failed call.

`prices.md`:

```markdown
---
format: 1
fetched: 2026-12-13
source: https://models.dev/api.json
---
| Model | Above | Input | Cache write 5m | Cache write 1h | Cache read | Output |
|---|---|---|---|---|---|---|
| claude-opus-5-5 | 0 | 4 | 5 | 8 | 0.2 | 20 |
| claude-haiku-5-5 | 0 | 0.1 | 0.125 | 0.2 | 0.01 | 0.5 |
| claude-haiku-5-5 | 100000 | 0.5 | 0.625 | 1 | 0.05 | 2.5 |
```

Dollars per million tokens. `Above` is the prompt size the row applies above; `0` is the base price.

## Order of steps

1. `scripts/factory-state.mjs` and its helpers.
2. The claim and its tests (AC1 to AC3, AC24, AC25).
3. The hook script, the wrapper and their tests (AC4 to AC17), then the `settings.json` entries.
4. The prices script and its tests (AC18 to AC21).
5. The rules: `SKILL.md` (*Commands* or *Every step*: the claim, and going on after a claim or prices run that exits 1 (AC26); *State*: keep the `prices` line), `stages/1-intake.md` (after step 4: claim, then prices), `format.md` (*Ids*, *Runtime state*, a `## Job log` section with the line table above), `config.md` (`## Prices`: source models.dev, fetched at most once a day into `factory/state/prices.md`, each job pins it at intake, the 1-hour cache write is 2 times input).
6. The wiki pages, `GLOSSARY.md` (a `## Factory` group with job log, claim, owner wait and event) and the ADR, as `context.md` lists them.
7. `pnpm test:unit`, then the gate.
