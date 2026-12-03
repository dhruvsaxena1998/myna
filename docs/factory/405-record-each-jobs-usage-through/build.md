# Build

## Round 1

### What changed

- `factory/dashboard/server.mjs`: the OTLP receiver (`storeLogs`, `receive`, `attr`), the analytics (`analytics`, with `allStates`, `jobWindow`, `jobRecords`, `sums`), the `/api/jobs/<id>/analytics` route, `readConfig` reads `otlp_port` (default 4318), and `start({ root, port, otlpPort })` now listens on both ports, prints one line when the OTLP port is taken, and resolves to `{ server, receiver, close }` so a test can run it on OS-picked ports. A missing `dist/` now ends a static request instead of leaving it hanging.
- `factory/dashboard/server.test.mjs`: 17 new tests (receiver, analytics on the fixture and on hand-made records, the fixture leak check, one HTTP test). The 21 earlier tests are unedited.
- `factory/dashboard/fixtures/otel/d80562d5-816f-4698-94ec-cfae93512e44.jsonl`: the recorded fixture (AC28), redacted.
- `.claude/factory/config.md`: `otlp_port: 4318` in *Dashboard*.
- `.claude/skills/factory/SKILL.md`: *Every step* holds the one rule for `sessions` and `steps`; step 1.3, 7.5 and *Abandoning* point to it; new *Usage* section with the `env` block.
- `.claude/skills/factory/format.md`: `sessions`, `steps` in the `state.md` block, a row and a section for `.scratch/factory/otel/<session>.jsonl`.
- `scripts/worktree-setup.sh`, `.config/wt.toml`: skip `.scratch/factory/otel/` in both copies, with a one-line why.
- `docs/adr/0004-software-factory.md`: the read-only sentence names the second exception and says the dashboard writes no job file.
- No `GLOSSARY.md` entry or new ADR: no new domain term beyond the factory's own words, and the one decision change is the ADR 0004 amendment the spec asks for. No `README.md` change (spec, *Out of scope*).

### The fixture (AC28, AC29, AC35)

- What it is: the **lines the receiver stored** (`{"resource", "record"}` per line), 32 records of one session, from Claude Code **2.1.335**.
- How it was recorded: a receiver from this branch (`start({ root: <tmp>/store, port: 0, otlpPort: 0 })`) storing into a temporary folder under `/tmp`, and in a throwaway folder `<tmp>/work` (outside the repo) holding one custom agent `.claude/agents/fixture-relay.md` (haiku, tools `Agent`, told to start one `general-purpose` subagent):

  ```
  env -u CLAUDECODE -u CLAUDE_CODE_SESSION_ID (and the other CLAUDE_CODE_* vars of the calling session) \
    CLAUDE_CODE_ENABLE_TELEMETRY=1 OTEL_LOGS_EXPORTER=otlp OTEL_EXPORTER_OTLP_PROTOCOL=http/json \
    OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:<receiver port> OTEL_LOG_TOOL_DETAILS=1 OTEL_LOGS_EXPORT_INTERVAL=1000 \
    claude -p --model haiku --setting-sources project --allowedTools Agent -- "Use the Agent tool once to start the fixture-relay agent with the prompt 'go'. Then reply with one word: done."
  ```

  It holds main-session (foreman) request records, the custom agent `fixture-relay` (`ac5da932f0071a41c`, its `agent.name` is `fixture-relay`, `query_source` `agent:custom`), and its nested `general-purpose` agent (`afca9c061984b8f89`, `parent_agent_id` `ac5da…`).
- Redaction, before the first `git add`, by a script kept outside the repo: every attribute keeps its key and value type; string values are kept only for an allowlist that says nothing about the user (session, agent and parent ids, agent names and types, models, event names, timestamps, query source, tool names, decision and status words, durations and sizes, host arch, OS type and version, service name and version); `user.email` becomes `user@example.com`; every other string (user, account and organisation ids, plan, prompts, responses, `tool_input`, `tool_parameters`, request and message ids, plugin, marketplace and MCP server names, managed-settings values) becomes `redacted`; a record body is kept only when it is `claude_code.<event>`. Numbers and booleans (tokens, costs, durations, flags) are as recorded. The raw store, the throwaway folder and the receiver were deleted once the fixture was written; no commit holds them. A scan found no `/Users/`, `/home/`, user name or `@`-address but the placeholder, and the AC36 test keeps checking.
- Facts it settled: `session.id` sits on the record, not the resource; token counts are `intValue` as JSON numbers, `cost_usd` a `doubleValue`; main-session records have no `agent_id`.

### Oath (author witness)

1. **Architecture.** `factory/dashboard/server.mjs` `start()` now runs two `http` servers on `127.0.0.1`: the board on `port` (4317) and the receiver on `otlp_port` (4318). Before: one read-only server reading `.scratch/factory/*/state.md` and pack files. After: Claude Code (configured by the user's `.claude/settings.local.json` `env`) posts OTLP/JSON batches to `POST /v1/logs`; `receive` checks route, content-type and JSON, and `storeLogs` appends one `{resource, record}` line per log record to `<main>/.scratch/factory/otel/<session>.jsonl` (one `appendFileSync` per file per batch). `GET /api/jobs/<id>/analytics` (404 by the same `loadJobs` rule as `/view`) calls `analytics(root, id, now)`: reads every `state.md` (abandoned too, for `shared_with`), takes the job's window from `steps`, reads the files of its `sessions`, keeps records inside the window, sums request records for the foreman (no `agent_id`) and per step (agents grouped under their top ancestor, placed by the group's earliest record). State lives in `state.md` (`sessions`, `steps`, written by the foreman per SKILL.md) and the `otel/` files.
2. **Why this approach.** One file per session keeps the store append-only and lets analytics read only a job's own sessions; raw lines (Q2) let attribution change later. A separate listener, not a route on 4317, because the exporter's default HTTP port is 4318 and its path is fixed. Content-type check instead of a token: it is the house rule (`/api/start`) and costs nothing. Analytics computed per request instead of an index: the files are small and the API is called by one board.
3. **Assumptions.** (a) `Date.parse` reads `steps[].start` without an offset as local time (ECMAScript rule) and `yaml` 1.2 core keeps it a string; if YAML ever returned a Date, times would shift by the UTC offset. (b) A session file only holds that session's records (true by construction). (c) Claude Code keeps sending `event.timestamp`, `agent_id`, `parent_agent_id` as in 2.1.335; a record without `event.timestamp` counts for no job. (d) `appendFileSync` of one batch is not interleaved with another (single-threaded server, sync write). (e) Agents' parent chains have no cycle (guarded anyway).
4. **Races and failure.** Two batches can't interleave: writes are synchronous in one process. A crash mid-write can cut the last line of a file; analytics skips a line that doesn't parse (AC34). A failed write answers 500 and the exporter may retry, possibly storing a batch twice in another file it already reached (one batch's earlier files written, a later one failed): rare, and counted twice. Each stored batch fires the board's `change` event (spec, out of scope). If the OTLP port is taken, the board still starts and one line says usage isn't recorded. An older dashboard reading a `state.md` with `sessions`/`steps` ignores them (new optional fields); an older build of this server would not start the receiver at all.
5. **Proof.** `pnpm --dir factory/dashboard test`: 38 pass (21 before). The analytics tests' expected numbers are literals summed by hand from the fixture's six request records, not recomputed by the code's path. AC37/AC38 by hand in a throwaway git repo under `/tmp`: `scripts/worktree-setup.sh` in a new worktree copied `.scratch/factory/7/state.md` and no `otel/`; the `pre-remove` command from `.config/wt.toml` (with the main path substituted) copied a newer `state.md` back and left the main checkout's `otel/a.jsonl` unchanged, with no `b.jsonl` added.
6. **Blast radius.** `start()` is called by `server.mjs`'s own entry (`pnpm factory:dash`) only; it now returns a promise, which the entry ignores as before. `readConfig` gained a key. `/api/jobs` now also passes `sessions` and `steps` through from `state.md` (ids and times only). Worktree setup and removal skip one more path. The intended side effect: the dashboard writes under `.scratch/factory/otel/`.
7. **Not tested.** A real long session through the user's `settings.local.json` (the fixture is one short `claude -p` run); behaviour under the real exporter's retries; very large bodies (no size limit, out of scope); a session id over the file-name length limit (would answer 500); the SKILL.md instructions being followed by a foreman (docs only); AC37/AC38 are checked by hand, not by a committed test, because `worktree-setup.sh` needs mise and a git worktree.

### Gate

Ran from the worktree, in order, each with a deadline (dashboard tests 60 s each run, the rest under the config's 5 min, watched in the background):

- dashboard tests `pnpm --dir factory/dashboard test`: **pass**, 0.4 s (tests 21 -> 38)
- dashboard types `pnpm --dir factory/dashboard check`: **pass**, 3 s
- frontend types `pnpm check`: **pass**, 4 s
- unit tests `pnpm test:unit`: **pass**, 3 s (17)
- extension tests `pnpm test:extension`: **pass**, under 1 s (30)
- skipped, not touched: app build (`pnpm tauri build`), Rust tests, clippy (the diff has no Rust or app code); UI tests (the diff doesn't touch `src/` or `tests/`).

<details><summary>dashboard tests: last lines</summary>

```
✔ analytics on the fixture: foreman, steps, nested agents, totals (4.434333ms)
✔ analytics: only the job's sessions inside its window count (2.119542ms)
✔ analytics: a running job's window and last step end at the request time (1.983291ms)
✔ analytics: nested agents join their root's step (1.864583ms)
✔ analytics: agent names and models (1.256459ms)
✔ analytics: no records means measured false and nulls (1.596333ms)
✔ analytics: a state.md without sessions or steps (1.691375ms)
✔ loadJobs reads sessions and steps as written (1.049292ms)
✔ analytics: shared sessions with overlapping windows (7.317458ms)
✔ analytics: a cut-short last line is skipped (2.946417ms)
✔ fixture: no personal data (1.972208ms)
✔ HTTP: post the fixture to the receiver, read the job's analytics (10.541041ms)
ℹ tests 38
ℹ suites 0
ℹ pass 38
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 357.678042
```

</details>

<details><summary>dashboard types: last lines</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796306824784 START "./factory/dashboard"
1796306824788 COMPLETED 654 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>frontend types: last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796306828412 START "."
1796306828413 COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ AC16: from a linked worktree, the job is read from the main checkout (143.054292ms)
✔ AC20: trailing comments and surrounding quotes are dropped from values (131.853584ms)
✔ AC21: a job with an unsafe slug or no worktree is left out, and the script still exits 0 (186.836667ms)
✔ AC22: a job whose worktree isn't one of the repository's is left out; a real one with @ and a space is listed (325.266166ms)
✔ AC23: a job whose folder isn't named its id is left out (155.082458ms)
✔ the cleaned line shows as it is, with each changed run marked with what was heard (0.68975ms)
✔ an unchanged line has nothing marked, and words only taken out don't show (0.086083ms)
✔ a word cleanup added is marked with nothing heard (0.076416ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.157541ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.067791ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.486709ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.101417ms)
ℹ tests 17
ℹ suites 0
ℹ pass 17
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2621.923625
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.12575ms)
✔ the constants are the fixture's (1.032709ms)
✔ every message matches the fixture (0.218416ms)
✔ what the add-on doesn't understand is ignored (0.063459ms)
✔ frames match the fixture (0.099208ms)
✔ the bundled file is valid (0.968708ms)
✔ a good remote file is taken, and a numeric version is allowed (0.168166ms)
✔ anything off is refused (0.32325ms)
✔ a selector the page can't compile is refused when the caller can check (0.051708ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.312625ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.087458ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (4.21125ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 211.076792
```

</details>

Test counts: dashboard 21 before, 38 after.

### Left running

None. The recording receiver and every test server were stopped; the owner's dashboard on 4317 was not touched.
