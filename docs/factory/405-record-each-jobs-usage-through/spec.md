---
id: 405
title: Record each job's usage through OpenTelemetry
issue: https://github.com/dhruvsaxena1998/myna/issues/405
created: 2026-12-03
---
# Record each job's usage through OpenTelemetry

## Problem

Nobody knows what a factory job costs. Time, tokens, cost and agent count per step came only from each agent's own report, and the foreman's tokens were never counted (#400, *Problem Statement*). Claude Code can export a record of every API request, with the agent that made it, through OpenTelemetry (#393), but nothing on this machine receives that export, and `state.md` doesn't record which sessions ran a job or when each step started, so the records couldn't be matched to a job anyway.

This job builds the receiver, the stored records, the `state.md` fields and the analytics API. The Analytics tab that shows the numbers is a later ticket of #400.

## Behaviour

The words used here:

- A **record** is one OTLP log record exported by Claude Code. A **request record** is a record whose `event.name` attribute is `api_request`: it carries one API request's tokens, cost and model.
- A record's **session** is its `session.id` attribute, read from the record or, when the record has none, from its resource. Its **time** is its `event.timestamp` attribute. Its **agent** is its `agent_id` attribute; a record with no `agent_id` comes from the main session, which for a job is the **foreman**.
- A **step** is one visit to a stage: Spec, Enrich, Build round 1, Review round 1, Build round 2, …, PR (Q4).
- **Not measured** is the JSON value `null`. It is never written as `0`.

### One-time setup (the user)

1. The user adds the `env` block that `SKILL.md` documents to `.claude/settings.local.json` in the main checkout, once per machine (Q3), and restarts any open Claude Code session in this repo. From then on every session in this repo exports its records to the receiver. Nothing about this is committed.

### The receiver

2. `pnpm factory:dash` starts the dashboard as today, and also a second listener, the **receiver**, on `127.0.0.1` at the port `otlp_port` from `.claude/factory/config.md` (`4318`, Q1). The dashboard stays on `port` (`4317`).
3. The receiver accepts `POST /v1/logs` with an OTLP/HTTP JSON body (`content-type: application/json`). It answers `200` with the body `{}`. A valid JSON body that holds no log record gets the same answer and stores nothing.
4. For each log record in the body it appends one line to `.scratch/factory/otel/<session>.jsonl` in the main checkout (Q2). The line is a JSON object with two keys: `resource`, the attributes of the `resourceLogs` entry the record came in, and `record`, the log record, both exactly as received. Nothing is filtered, renamed or summarised: attribution reads these files and may change later. Each line is written whole, ending in a newline, so a crash can damage at most the last line of a file.
5. A session id is used as a file name only when it is made of letters, digits, `-` and `_`. A record whose session id is missing or has any other character goes to `.scratch/factory/otel/_unknown.jsonl` (Q9). The receiver never writes outside `.scratch/factory/otel/`.
6. A request that is not `POST /v1/logs` gets `404`. A `POST /v1/logs` whose `content-type` is not `application/json` gets `415` (a parameter after it, as in `application/json; charset=utf-8`, is accepted); one whose body is not valid JSON gets `400`. In all three cases nothing is stored. (A web page can't send `application/json` to another origin without a preflight, which the receiver never answers, so the content-type check keeps other pages from writing records.)
7. When the receiver's port is already taken, the dashboard still starts and serves the board, and prints one line saying that the OTLP port is in use and usage is not being recorded (Q11).
8. Records sent while the dashboard server is not running are lost. The foreman already starts the dashboard at the start of every `/factory` command (`SKILL.md`, *Every step*).

### What the foreman records in `state.md`

9. **`sessions`**: a list of the foreman's session ids. At intake, and at the start of every later `/factory <id>` or `/factory approve <id>` for the job, the foreman reads `CLAUDE_CODE_SESSION_ID` in a Bash call (Q6) and appends it to `sessions` when it is not already in the list. A session that acts on the job without a command (free text that answers its open questions, `SKILL.md` *Commands*) does the same before its first `state.md` write.
10. **`steps`**: a list with one entry per step, in the order they started. The foreman appends an entry in the same `state.md` write that sets `stage` to a new value or starts a new build round, and never edits or removes an earlier entry:

    ```yaml
    sessions: [0d6a…, 7c1e…]
    steps:                       # appended, never edited; a step ends where the next one starts
      - { stage: spec, start: 2026-12-03T19:13:04 }
      - { stage: enrich, start: 2026-12-03T19:40:12 }
      - { stage: build, round: 1, start: 2026-12-03T19:52:30 }
      - { stage: review, round: 1, start: 2026-12-03T20:31:09 }
      - { stage: build, round: 2, start: 2026-12-03T20:55:41 }
      - { stage: review, round: 2, start: 2026-12-03T21:10:02 }
      - { stage: pr, start: 2026-12-03T21:30:47 }
      - { stage: done, start: 2026-12-03T21:42:15 }
    ```

    `start` is local time with seconds, in the form `stage_since` already uses. `round` is present on `build` and `review` entries. The entry for `done` or `abandoned` is the job's end; it is not a step. A stage visited again (review after a rebase in step 6) gets a new entry.
11. Both fields are new and optional. A `state.md` without them loads as today, in this dashboard and in an older one.

### The analytics API

12. `GET /api/jobs/<id>/analytics` on the dashboard port returns one JSON object for the job. An id that `/api/jobs/<id>/view` would answer with `404` gets the same `404` here.
13. **Which records count for a job (Q5).** The job's **window** runs from the `start` of its first `steps` entry (included) to the `start` of its `done` or `abandoned` entry (excluded). A job with no such entry is still running, and its window ends at the time of the API request (Q8). A record counts for the job when its session is in the job's `sessions` and its time is inside the window. Tokens and cost come only from request records. A stored line that does not parse as JSON (a write cut short by a crash) is skipped, and the other lines of the file still count.
14. **Foreman.** Every request record that counts for the job and has no agent belongs to the foreman, whatever step it fell in. The foreman is one row for the whole job (Q4). The session's small side calls (titles, classifiers, compaction) have no agent, so they land here.
15. **Agents and steps.** An agent's parent is the `parent_agent_id` of its earliest record that has one. Each agent's **root** is found by following parents upwards until an agent with no known parent. A root and every agent below it belong to one step: the step whose time span (its `start`, included, to the next entry's `start`, excluded) holds the earliest record of that whole group that counts for the job. All of the group's request records count in that step, including ones made after the step ended.
16. **The response.**

    ```json
    {
      "measured": true,
      "wall_ms": 8951000,
      "tokens": { "input": 0, "output": 0, "cache_read": 0, "cache_creation": 0, "total": 0 },
      "cost_usd": 0.0,
      "subagents": 9,
      "foreman": { "model": "claude-fable-5-2", "tokens": { "…": 0 }, "cost_usd": 0.0 },
      "steps": [
        {
          "stage": "build", "round": 1, "start": "2026-12-03T19:52:30", "run_ms": 2319000,
          "agents": 2, "tokens": { "…": 0 }, "cost_usd": 0.0,
          "agent_rows": [
            { "id": "a3f2…", "parent": null, "name": "factory-builder", "model": "claude-opus-5-5", "tokens": { "…": 0 }, "cost_usd": 0.0 }
          ]
        }
      ],
      "shared_with": []
    }
    ```

    - `tokens` always has the five keys shown. `input`, `output`, `cache_read` and `cache_creation` are the sums of the request records' `input_tokens`, `output_tokens`, `cache_read_tokens` and `cache_creation_tokens`; `total` is the sum of those four (Q7). `cost_usd` is the sum of their `cost_usd`.
    - Top level: `wall_ms` is the window's length. `tokens` and `cost_usd` cover every request record that counts for the job (the foreman plus all steps). `subagents` is the number of distinct agents among them.
    - `steps` has one entry per `steps` entry in `state.md` except `done` and `abandoned`, in the same order. `round` is `null` where `state.md` has none. `run_ms` is the step's time span; the last step of a running job ends at the request time. `agents` is the number of distinct agents in the step that have at least one request record counting for the job, nested ones included.
    - `agent_rows` has one entry per agent counted in `agents`, ordered by their earliest record. An agent with no request record has no row, though it still links its children to their root. `parent` is the agent's `parent_agent_id`, or `null` for a root. `name` is the `agent.name` of the agent's request records, or else the `agent_type` of its `subagent_completed` record, or else `null`. `model` is the model of the agent's request records; when they used more than one, all of them joined by `, ` in order of first use.
    - `shared_with` lists the ids of other jobs under `.scratch/factory/`, whatever their stage, that share a session id with this job and whose window overlaps this job's. Records in the shared time count in full for each of those jobs; the API reports the overlap and doesn't split it (Q5).
17. **Not measured (Q10).**
    - A step with no request record: its `tokens`, `cost_usd` and `agents` are `null` and its `agent_rows` is `[]`. Its `run_ms` still comes from `state.md`.
    - No foreman request record: `foreman` is `null`.
    - No request record counts for the job at all (a job from before the setup, a job with no `sessions`, or one whose records were lost): `measured` is `false`, and the top-level `tokens`, `cost_usd` and `subagents` are `null`. Otherwise `measured` is `true`.
    - A job with no `steps` in `state.md`: `wall_ms` is `null`, `steps` is `[]`, and nothing counts for the job, so the rule above applies.
18. The API returns numbers, ids, agent names and model names only. No route of the dashboard or the receiver returns a stored record or any part of a tool's input.

### The skill's docs

19. `SKILL.md` gains a section, *Usage*, that holds: the `env` block below for `.claude/settings.local.json`; that it is added once per machine in the main checkout and needs a session restart; that the records are kept raw under `.scratch/factory/otel/`, include tool inputs because of `OTEL_LOG_TOOL_DETAILS=1` (needed for agent names), and stay on this machine; that a record is received only while the dashboard runs; and that `agent_id` and `parent_agent_id` need Claude Code 2.1.310 or later.

    ```json
    "env": {
      "CLAUDE_CODE_ENABLE_TELEMETRY": "1",
      "OTEL_LOGS_EXPORTER": "otlp",
      "OTEL_EXPORTER_OTLP_PROTOCOL": "http/json",
      "OTEL_EXPORTER_OTLP_ENDPOINT": "http://127.0.0.1:4318",
      "OTEL_LOG_TOOL_DETAILS": "1"
    }
    ```

    The endpoint is written out, with `127.0.0.1` and not `localhost`, because the receiver listens on IPv4 only.
20. `SKILL.md` tells the foreman when to write `sessions` and `steps`: in *Commands* or *Every step* for the append on every `/factory` command that acts on a job, in step 1 for the first `steps` entry (`spec`), and wherever a step sets `stage` or starts a build round, including `done` and `abandoned`.
21. `format.md`'s `state.md` block gains `sessions` and `steps` as in step 10, and a line for `.scratch/factory/otel/<session>.jsonl` (what a line holds, local, never committed).
22. `.claude/factory/config.md`'s *Dashboard* block gains `otlp_port: 4318`. The server reads it, and uses `4318` when the key is missing.

### Worktree copies (Q12)

23. `scripts/worktree-setup.sh` no longer copies anything under `.scratch/factory/otel/` into a new worktree. Every other file it copies today is still copied.
24. `.config/wt.toml`'s `pre-remove` copy no longer copies anything under `.scratch/factory/otel/` back to the main checkout. Every other file it copies today is still copied. The receiver writes only to the main checkout (step 4), so no record is lost by this.
25. Each of the two files says in a one-line comment why the records are left out: they live in one place, the main checkout, and hold tool inputs.

### ADR 0004

26. ADR 0004 says "The dashboard is read-only except for starting a job from the backlog". This job changes that on purpose (#393, Q2): the sentence gains a second exception, that the dashboard server stores the usage records Claude Code sends it under `.scratch/factory/otel/`. It still writes no job file and sends nothing to a running job.

## Acceptance criteria

### Receiver

- **AC1** Given the dashboard server is running, when a client sends `POST /v1/logs` with `content-type: application/json` and an OTLP/JSON body to the receiver's port, the response is `200` with the body `{}`. The same request with `content-type: application/json; charset=utf-8` gets the same response.
- **AC2** Given a body holding log records of two sessions, after AC1's request `.scratch/factory/otel/` in the main checkout has one `.jsonl` file per session, named after the session id, with one line per record. Each line parses as JSON with a `resource` and a `record` key whose values equal what was posted.
- **AC3** Given a session file that already has lines, when another batch for that session is posted, the new lines are appended and the earlier lines are unchanged.
- **AC4** Given a record whose `session.id` is missing, or is `../x`, when it is posted, its line is in `.scratch/factory/otel/_unknown.jsonl` and no file is created outside `.scratch/factory/otel/`.
- **AC5** `GET /v1/logs` and `POST /v1/metrics` on the receiver's port each get `404`. `POST /v1/logs` with `content-type: text/plain` gets `415`. `POST /v1/logs` with `content-type: application/json` and the body `{not json` gets `400`. None of the four changes any file under `.scratch/factory/otel/`.
- **AC6** The receiver listens on `127.0.0.1` only, on the port `otlp_port` from `.claude/factory/config.md`, or `4318` when the key is missing. `config.md` has `otlp_port: 4318`, and `port: 4317` is unchanged.
- **AC7** Given the receiver's port is already in use, when the dashboard server starts, `/api/health` on the dashboard port still answers `200`, and the server prints one line that names the port and says usage is not being recorded.
- **AC33** `POST /v1/logs` with `content-type: application/json` and the body `{}` or `{"resourceLogs":[]}` gets `200` with the body `{}` and changes no file under `.scratch/factory/otel/`.

### `state.md`

- **AC8** `format.md`'s `state.md` block documents `sessions` and `steps` in the shape of *Behaviour* step 10, says both are appended and never edited, and documents `.scratch/factory/otel/<session>.jsonl`. No existing field's name or meaning changes.
- **AC9** Given a `state.md` with neither `sessions` nor `steps`, `loadJobs` returns the job with the same fields as before this change, and the tests that load job #258's pack still pass unchanged.
- **AC10** `SKILL.md` tells the foreman to append `CLAUDE_CODE_SESSION_ID` to `sessions`, when not already listed, at intake, at the start of every `/factory <id>` and `/factory approve <id>`, and before the first `state.md` write of a session that acts on the job through free-text answers; and to append a `steps` entry in the write that sets `stage` to a new value (`done` and `abandoned` included) or starts a new build round.

### Analytics API

- **AC11** Given a job whose `state.md` has `sessions` and `steps`, and stored records for it, `GET /api/jobs/<id>/analytics` returns `200` with the keys `measured`, `wall_ms`, `tokens`, `cost_usd`, `subagents`, `foreman`, `steps` and `shared_with`. An unknown id returns `404`.
- **AC12** Each `tokens` object has `input`, `output`, `cache_read`, `cache_creation` and `total`, where `total` is the sum of the other four. The top-level `tokens.total` equals the foreman's plus the sum over all steps, and so does the top-level `cost_usd`, to within 0.000001.
- **AC13** `steps` has one entry per `state.md` `steps` entry other than `done` and `abandoned`, in the same order, each with `stage`, `round`, `start`, `run_ms`, `agents`, `tokens`, `cost_usd` and `agent_rows`. A job with `build` round 1, `review` round 1, `build` round 2 gives three separate entries with those `stage` and `round` values.
- **AC14** `run_ms` of a step is the next entry's `start` minus its own. `wall_ms` is the `done` or `abandoned` entry's `start` minus the first entry's `start`. For a job with no `done` or `abandoned` entry, both are measured to the request time.
- **AC15** A request record with no `agent_id` counts in `foreman` and in no step, including one whose time falls inside a step that has agents. `foreman.tokens` and `foreman.cost_usd` are the sums over those records.
- **AC16** A request record whose session is not in the job's `sessions`, or whose time is before the first `steps` entry's `start` or at or after the `done` entry's `start`, changes nothing in the job's response.
- **AC17** An agent's rows are in the step whose time span holds its earliest record. A request record of that agent timed after the next step's `start` still counts in the agent's step, and not in the later one.
- **AC18** Given agent B with `parent_agent_id` A, and agent C with `parent_agent_id` B, where A's earliest record is in Build round 1 and C's records are timed in Review round 1: A, B and C each have a row in Build round 1's `agent_rows` with `parent` `null`, A and B; that step's `agents` is at least 3; and Review round 1 has no row for C.
- **AC19** Each `agent_rows` entry has `id`, `parent`, `name`, `model`, `tokens` and `cost_usd`. The fixture's custom agent (AC28) has the name it was defined with as its `name`, not `custom`. An agent with no `agent.name` and no `subagent_completed` record has `name: null`. An agent whose request records used two models has both in `model`, joined by `, `.
- **AC20** `subagents` is the number of distinct `agent_id` values among the request records that count for the job, and equals the sum of `agents` over the steps (a step with `agents: null` adds nothing).
- **AC21** A step with no request record has `tokens: null`, `cost_usd: null`, `agents: null`, `agent_rows: []` and a numeric `run_ms`. No `0` appears for a value that has no record behind it.
- **AC22** Given a job with `sessions` and `steps` but no stored record, the response is `200` with `measured: false`, `tokens: null`, `cost_usd: null`, `subagents: null`, `foreman: null`, and every step as in AC21.
- **AC23** Given a job whose `state.md` has neither `sessions` nor `steps` (job #258's shape), the response is `200` with `measured: false`, `wall_ms: null`, `steps: []`, `foreman: null` and `shared_with: []`.
- **AC24** Given two jobs that list the same session id and whose windows overlap, each job's `shared_with` holds the other's id, and a request record timed inside both windows counts in full in both responses. Given the same two jobs with windows that don't overlap, both `shared_with` are `[]`.
- **AC25** Given a posted batch whose `tool_input`, `tool_parameters` and `user.email` values each hold a marker string, no response from `/api/jobs`, `/api/jobs/<id>/view`, `/api/jobs/<id>/analytics` or any request to the receiver's port contains a marker. Neither server has a route that returns a stored line.
- **AC34** Given a session file whose last line is cut short and does not parse as JSON, `GET /api/jobs/<id>/analytics` returns `200` and its numbers equal those from the same file without that line.

### Docs

- **AC26** `SKILL.md` has a *Usage* section with the `env` block of *Behaviour* step 19 (those five keys and values), and says: it goes in `.claude/settings.local.json` once per machine; sessions need a restart; `OTEL_LOG_TOOL_DETAILS=1` keeps agent names and also stores tool inputs; the records stay on this machine under `.scratch/factory/otel/`; records are received only while the dashboard runs.
- **AC27** No committed file sets these variables for a session: `.claude/settings.json` has no `env` block after the change.

### Tests

- **AC28** A fixture of OTLP/JSON log records is committed under `factory/dashboard/`. The builder records it (Q13) with a short scripted `claude -p` run in a throwaway folder outside the repo, with the five variables of step 19 set for that run and the endpoint pointing at a receiver started from this branch that stores into a temporary folder, not the main checkout's `.scratch/`. The fixture holds main-session request records, a subagent, a nested subagent, and one custom agent defined in the throwaway folder. It is either the posted bodies or the lines the receiver stored from them. `build.md` says which, which Claude Code version produced it, and the command that recorded it. If the builder can't record a real session, it stops with `status: blocked` and does not hand-write the records.
- **AC35** The recording is redacted before its first `git add`: no commit on the job's branch holds the unredacted recording, and the unredacted files are deleted once the fixture is made.
- **AC29** In the committed fixture the home path, the email address, the user name, the account, organisation and user ids, and every prompt, response, tool input and tool output text are replaced by placeholders (such as `/Users/user`, `user@example.com`, `redacted`). A search of the fixture for the recording machine's user name, its home path, and any `@`-address other than the placeholder finds nothing. Attribute keys and value types are as recorded, and session ids, agent ids, agent names, model names, token counts, costs and timestamps are kept as recorded.
- **AC36** A test in `server.test.mjs` fails when the fixture contains `/Users/` or `/home/` followed by anything but the placeholder name, or an `@`-address other than the placeholder.
- **AC30** `server.test.mjs` tests attribution on that fixture with a `state.md`: the cases of AC13, AC15, AC16, AC17, AC18, AC21, AC22, AC23 and AC24 each have a test that fails when the rule is broken.
- **AC31** One test starts the server on ports the operating system picks, posts a fixture batch to the receiver over HTTP, reads `GET /api/jobs/<id>/analytics` over HTTP, and checks the numbers match the batch. It writes only inside a temporary folder and closes both listeners, so `node --test` exits on its own.
- **AC32** `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` pass, and the tests that existed before this change pass unedited.

### Worktree copies and ADR

- **AC37** Given the main checkout has `.scratch/factory/otel/a.jsonl` and `.scratch/factory/<id>/state.md`, after `scripts/worktree-setup.sh` runs in a new worktree, the worktree has that `state.md` and no `.scratch/factory/otel/`.
- **AC38** Given a worktree holding `.scratch/factory/otel/a.jsonl` and a `.scratch/factory/<id>/state.md` newer than the main checkout's, after the `pre-remove` command of `.config/wt.toml` runs there, the main checkout has the newer `state.md` and its `.scratch/factory/otel/` is unchanged. The handoff exclude is still in the command.
- **AC39** `docs/adr/0004-software-factory.md`'s read-only sentence names the second exception of step 26, and says the dashboard writes no job file.

### Local listeners (trial 1, Q21)

- **AC40** Both listeners, the board (`port`) and the receiver (`otlp_port`), answer 403 to any request whose `Host` header is not `127.0.0.1:<that port>` or `localhost:<that port>`, before reading the body or acting on it. `POST /api/start` with a foreign `Host` opens nothing. A test covers each listener.
- **AC41** The receiver's 500 body is a fixed generic message; the error's detail (which can hold an absolute path) goes only to the server's log. A test posts a `session.id` too long for a file name and checks the body holds no part of the root path.

## Out of scope

- The Analytics tab, its headline numbers, table, bars, colours and the "not measured" wording (#399, #400 stories 66 to 72). This job returns the data; a later #400 ticket shows it.
- Step **groups** (Spec, Build, Review, Foreman) and step labels such as "Build r1". The API returns `stage` and `round`; the tab maps them.
- Placing records by `events.md` lines or stage-tagged events (#398). Steps come only from `state.md` `steps`.
- Measuring sessions that ran before the setup, including job #258 and jobs #401 to #404, and this job's own sessions up to the point the user adds the `env` block.
- Reading Claude Code's session transcripts, ccusage, Langfuse or any hosted tool (#393).
- OTLP metrics and traces, gRPC, and `http/protobuf`. The receiver takes logs as JSON only.
- A per-agent run time, a price table, or any cost figure other than the export's own `cost_usd` estimate.
- Splitting shared time between jobs that overlap in one session. It is reported in `shared_with` (Q5).
- Deleting, rotating or snapshotting the stored records. They stay until the user removes them.
- Writing `.claude/settings.local.json` for the user, or committing any `env` block (Q3).
- Comparing foreman tokens before and after receipts and handoffs (#400 story 73). The data this job stores makes it possible later.
- Any other change to `scripts/worktree-setup.sh` or `.config/wt.toml`, and removing `otel/` copies that worktrees made before this change already hold.
- A size limit on a posted body, and keeping the board's `change` event from firing when a batch is stored.
- `README.md`: it has no factory section, and this change is not a feature of the app.

## Expected risk

No row of `.claude/skills/trial/risk.md` matches: the change is in `factory/dashboard/server.mjs`, its test and a recorded fixture, `.claude/skills/factory/`, `.claude/factory/config.md`, `scripts/worktree-setup.sh`, `.config/wt.toml` and ADR 0004. It touches no Rust, no app storage, no `src/lib/` store, no `.svelte` file and no `extension/`. The tier is **low**, with the roster architecture, security, evidence, and no ui or ux.

Two rows were checked again after Q12 and Q13 and still don't match. *User data loss* names the app's meetings, folders, transcripts, markdown files and recordings; the worktree change only stops a copy of files the receiver keeps in the main checkout (steps 23 and 24), and deletes nothing. *Permissions & signing* names `scripts/release.sh`, not `scripts/worktree-setup.sh`. Committing a recorded fixture matches no row either; it is the main thing security's brief below asks the trial to check.

The *Stored data* row is about the app's database and settings and does not match, but the same care applies to the two things this job stores: `state.md` only gains fields (AC8, AC9), and a line of `<session>.jsonl` keeps its two keys so a later reader still loads lines written by this build.

For security's brief: neither *Agent sandbox* nor *Permissions & signing* matched. The general list has three targets here. A request body reaches a file path through `session.id` (AC4). A new listener accepts writes from any local process and, without the content-type check, from any web page (AC5, AC6). The stored records hold tool inputs, which can include secrets, so nothing may serve them (AC25). A fourth target is the fixture (Q13): it is recorded from a real session and the branch is pushed to a public repo after every step, so the trial checks the committed fixture for leaks (AC29, AC36) and checks every commit on the branch, not only the final diff, for the unredacted recording (AC35).
