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

## Round 2

Fixes trial 1's blocking charges C1 and C10, the spec change from Q21 (AC40, AC41), and the three quality charges C3, C4 and C11 (all cheap, all fixed).

### What changed

- `factory/dashboard/server.mjs`: `hostOk` refuses (403) any request to the board or the receiver whose `Host` is not `127.0.0.1:<that listener's port>` or `localhost:<that port>`, first thing in both handlers, before the body is read or `/api/start` acts (AC40, C10). Both 500s now answer a fixed message and log the error with `console.error` (AC41, C10; the board's catch-all had the same leak, P3). `sums` returns `null` for a token kind or `cost_usd` that no request record carries, and `tokens.total` is `null` only when all four kinds are (C3). `readStates` is the one `.scratch/factory/*/state.md` scan; `loadJobs` and `analytics` both use it, so `allStates` is gone (C4).
- `factory/dashboard/server.test.mjs`: boundary records on the fixture (first `steps` start counts, `done` start doesn't, a record at Build r2's start goes to Build r2) (C1, AC16, AC30); a request without `cost_usd` (C3); the fixture leak test also checks every string attribute by key: a key outside the kept list must be `redacted` or `user@example.com` (C11); a raw `http.request` helper to send any `Host`; Host tests for each listener, including `POST /api/start` and the board's static files and SSE on both allowed hosts (AC40); a 300-character `session.id` gives the fixed 500 with no part of the root path, and the detail is logged (AC41). `rec({ cost: null })` leaves `cost_usd` out.
- `factory/dashboard/vite.config.ts`: the `pnpm dev` proxy to the board sets `changeOrigin: true`, so it sends `Host: 127.0.0.1:4317` instead of the Vite port and is not refused.
- No README change: the board and receiver behave the same for a browser on `localhost` or `127.0.0.1`; nothing user-visible changed. No new term or decision (P3 already records the rule).

Mutation checks (C1), each run against the full suite, then reverted: window start `>=` to `>`, window end `<` to `<=`, step start `<=` to `<`: each fails exactly "analytics: records exactly on the window and step boundaries". C11 check: setting one `server_name` in the fixture to `acme-internal-mcp` fails "fixture: no personal data" with `server_name=acme-internal-mcp`; the fixture was restored (`git status` clean for it).

### Oath (author witness)

1. **Architecture.** Same two listeners from `start()` in `factory/dashboard/server.mjs`. New: each request first passes `hostOk(req, server)`, which compares the `Host` header with the listener's own bound port (`server.address().port`, so port 0 in tests works). The receiver's handler is now a `function` so `this` is its server. Errors no longer flow into responses: `receive`'s store failure and the board's catch-all log to stderr and reply with fixed text. `analytics` now reads states through `readStates`, shared with `loadJobs`. State still lives in `state.md` and `.scratch/factory/otel/`.
2. **Why this approach.** An exact allow-list of two `host:port` strings, not a hostname-only check: the judge's ruling and AC40 name the port, and a rebinding page always sends its own name. Comparing with the bound port, not the configured one, so the check is right with `port: 0`. Not checking `Origin`: browsers omit it on same-origin GETs, and Host alone defeats rebinding. A fixed 500 text instead of a sanitised message: nothing to get wrong. A body cap and file caps are out of scope (spec, judge's ruling) and were not added.
3. **Assumptions.** (a) Browsers send `Host` exactly as `localhost:<port>` or `127.0.0.1:<port>` for those URLs: true for HTTP/1.1; a browser using `[::1]` or a trailing dot (`localhost.:4317`) would get 403, and the board binds `127.0.0.1` only, so `[::1]` can't reach it anyway. (b) Claude Code's OTLP exporter, pointed at `http://localhost:4318` or `http://127.0.0.1:4318`, sends that host and port in `Host` (standard for Node/undici and OTel exporters); if the user's `OTEL_EXPORTER_OTLP_ENDPOINT` uses another name for the machine, records are refused with 403 and usage silently stops being recorded. (c) A Node `http` request listener is called with `this` bound to its server (it is an `EventEmitter` emit). (d) `pnpm dev`'s proxy with `changeOrigin` rewrites `Host` to the target's.
4. **Races and failure.** No new shared state. A 403 is decided before any body read, so nothing is written. A store failure now logs and answers 500; the exporter may retry, as before. Older builds: no stored data or format changed; `sums` returning `null` for an uncarried field only changes the API reply, which no older build reads.
5. **Proof.** `pnpm --dir factory/dashboard test`: 43 pass, 0 fail (38 before). The five new tests and what each checks are listed above; the three C1 mutations each turn the boundary test red; a planted fixture value turns the leak test red. Gate below.
6. **Blast radius.** Every request to both listeners passes the Host check: the board UI loaded from `http://localhost:4317` or `http://127.0.0.1:4317` (the URL the server prints is `http://localhost:<port>`), its SSE, `/api/start`, and Claude Code's exporter. `pnpm dev` through the proxy (fixed in `vite.config.ts`). The analytics reply can now hold `null` for a token kind or cost when the records lack that field, where it held `0`; the board doesn't show analytics yet (#400). `loadJobs` callers see the same jobs.
7. **Not tested.** A real browser on the board after this change (the tests use raw `http.request` with the same `Host` a browser sends; the owner's dashboard on 4317 runs from `main` and was not touched); `pnpm dev` through the Vite proxy (config only, not run); Claude Code's exporter against the new check (no `claude` runs this round), which is assumption (b); IPv6 `[::1]` hosts.

### Gate

Ran from the worktree, in order, each with a deadline (dashboard tests 60 s, the rest 5 min). Skipped, not touched: app build, Rust tests and clippy (no Rust or app code), UI tests (no `src/` or `tests/` change).

- dashboard tests `pnpm --dir factory/dashboard test`: **pass**, 1 s (tests 38 -> 43)
- dashboard types `pnpm --dir factory/dashboard check`: **pass**, 1 s
- frontend types `pnpm check`: **pass**, 3 s
- unit tests `pnpm test:unit`: **pass**, 3 s (17)
- extension tests `pnpm test:extension`: **pass**, under 1 s (30)

<details><summary>dashboard tests: last lines</summary>

```
✔ analytics: a state.md without sessions or steps (1.39475ms)
✔ loadJobs reads sessions and steps as written (0.979584ms)
✔ analytics: shared sessions with overlapping windows (7.073666ms)
✔ analytics: a cut-short last line is skipped (2.356083ms)
✔ fixture: no personal data (2.534625ms)
factory dashboard: http://localhost:55794
✔ HTTP: post the fixture to the receiver, read the job's analytics (9.911667ms)
factory dashboard: http://localhost:55798
✔ board: Host must be 127.0.0.1 or localhost at its port (5.580792ms)
factory dashboard: http://localhost:55801
✔ receiver: Host must be 127.0.0.1 or localhost at its port (2.170666ms)
✔ receiver: a 500 holds no part of the root path (1.666667ms)
ℹ tests 43
ℹ suites 0
ℹ pass 43
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 333.214875
```

</details>

<details><summary>dashboard types: last lines</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796307790654 START "./factory/dashboard"
1796307790658 COMPLETED 654 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>frontend types: last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796307793824 START "."
1796307793826 COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ AC16: from a linked worktree, the job is read from the main checkout (139.375292ms)
✔ AC20: trailing comments and surrounding quotes are dropped from values (114.247167ms)
✔ AC21: a job with an unsafe slug or no worktree is left out, and the script still exits 0 (183.969917ms)
✔ AC22: a job whose worktree isn't one of the repository's is left out; a real one with @ and a space is listed (315.954125ms)
✔ AC23: a job whose folder isn't named its id is left out (151.971458ms)
✔ the cleaned line shows as it is, with each changed run marked with what was heard (0.688459ms)
✔ an unchanged line has nothing marked, and words only taken out don't show (0.085458ms)
✔ a word cleanup added is marked with nothing heard (0.074208ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.157875ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.068166ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.391792ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.112375ms)
ℹ tests 17
ℹ suites 0
ℹ pass 17
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2072.471667
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.146542ms)
✔ the constants are the fixture's (0.735167ms)
✔ every message matches the fixture (0.18925ms)
✔ what the add-on doesn't understand is ignored (0.054958ms)
✔ frames match the fixture (0.084041ms)
✔ the bundled file is valid (0.936375ms)
✔ a good remote file is taken, and a numeric version is allowed (0.169583ms)
✔ anything off is refused (0.338792ms)
✔ a selector the page can't compile is refused when the caller can check (0.320084ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.131459ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.098208ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (4.237375ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 192.192709
```

</details>

Test counts: dashboard 38 before, 43 after.

### Left running

None. Every test server was closed by its test; the owner's dashboard on 4317 was not touched, and no test bound 4317 or 4318.
