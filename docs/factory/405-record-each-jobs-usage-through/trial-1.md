# Trial 1: job 405, round 1

Target: `$(git merge-base main HEAD)..HEAD` on `factory/405-record-each-jobs-usage-through`. Spec: `spec.md` (AC1–AC39). Factory mode.

## 1. Tier

**Low.** No row of `risk.md` matches the changed lines: `factory/dashboard/server.mjs` and its tests (the factory's local dashboard, not the app: no `#[tauri::command]`, storage, sandbox or extension), a recorded fixture under `factory/dashboard/fixtures/otel/`, factory skill and format docs, `.claude/factory/config.md`, ADR 0004, and an exclude added to `scripts/worktree-setup.sh` and `.config/wt.toml` (not `scripts/release.sh`).

Roster: architecture, security, evidence. No ui/ux (no `src/routes/`, `.svelte` or `extension/`). Security hunts the general list only; its brief adds the receiver (HTTP input on localhost) and the committed fixture (leaks, Q13).

Precedents: P1 (paths `scripts/**`) matches `scripts/worktree-setup.sh`; it goes to every prosecutor as a standing charge to check. P2 doesn't match.

Foreman pre-check of the fixture (before the trial, since the branch is already pushed): every identity attribute (`user.email`, `user.id`, `user.account_id`, `user.account_uuid`, `organization.id`, plan, seat type, request ids, prompt, response, tool input and parameters, plugin, marketplace and MCP server names) holds `redacted` or `user@example.com`; no home path or email found by grep. Left in: OS version, CPU arch, terminal type, Claude Code version.

## 2. Testimony

### Author witness

The oath in `build.md`, Round 1.

### Fresh witness

1. **Architecture.** Runtime code: `factory/dashboard/server.mjs` only; the rest is docs/config (`SKILL.md`, `format.md`, `config.md`, `wt.toml`, `worktree-setup.sh`, ADR 0004), tests and the fixture. Before: `start()` synchronous, served the board on 4317 from `.scratch/factory/*/state.md`. After, write path: `start()` is async and opens a receiver on `otlp_port` (default 4318, 127.0.0.1), only `POST /v1/logs` with `application/json`; `storeLogs` appends `{resource, record}` lines to `.scratch/factory/otel/<session.id>.jsonl` (session id from record or resource attributes; ids not matching `^[\w-]+$` go to `_unknown.jsonl`). Read path: `GET /api/jobs/<id>/analytics` → `analytics(root, id)`: reads `sessions` and `steps` from `state.md`, job window from first step start to the `done`/`abandoned` start or now, loads in-window records of the job's sessions, sums `api_request` events, groups agents under their top ancestor via `parent_agent_id`, puts each group in the step whose span holds its earliest record; records without `agent_id` form the foreman row; returns job and step totals, agent rows, `measured`, `shared_with`. Skill tells the foreman to append `sessions` and `steps`, documents the OTel env block.
2. **Why this approach.** Inferred: receiver on its own port (ticket; keeps the write path apart from the read-only board); raw JSONL aggregated at read time (no schema, recomputable; re-parses per request); attribution by window and `agent_id` (per-job tagging can't work in a shared foreman session); HTTP/JSON only, no protobuf/gRPC.
3. **Assumptions.** Event/attribute names (`api_request`, `subagent_completed`, `event.timestamp`, token and cost fields, `agent_id`, `parent_agent_id`, `agent.name`, `agent_type`) checked only by the fixture; a wrong name gives silent empty / `measured: false`. `agent_id` only on subagent records; older Claude Code puts all spend on the foreman row. **Missing `cost_usd` reports 0, not "not measured"** (`Number(...) || 0`), conflicting with "never zero". Step `start` has no offset and parses in local zone; `event.timestamp` assumed to carry one. No dedup: exporter retries double counts. Session id assumed in `session.id`. Port 4318 taken → only a log line. Env block added by hand. **Abandoned jobs:** the route uses `loadJobs`, which drops abandoned jobs, so an abandoned job gets 404.
4. **Races & failure.** `appendFileSync` in one process: no interleaving. Cut-short last line skipped by the JSON.parse catch (also on read during write). Storage error → 500 → exporter may retry and duplicate. Dashboard down → records lost (documented). **Unbounded request body** (`data += c`): a local process could exhaust memory. Overlapping jobs in one session counted in both; `shared_with` flags it. **CLI `start()` has no catch**: unhandled rejection if the board port is taken. No Myna data touched. Old `state.md` without the new fields loads, `measured: false`.
5. **Proof.** Ran nothing (read-only). `node --test server.test.mjs` expected all pass: analytics on the fixture, window, nested agents, names/models, no records/sessions; receiver storage/append, `_unknown`, 404/415/400, 127.0.0.1 binding, taken port; one HTTP test posts the fixture and reads analytics back; a fixture no-personal-data test. Manual: `pnpm factory:dash`, `curl -XPOST … 127.0.0.1:4318/v1/logs` → `{}` and a session file; `curl localhost:4317/api/jobs/<id>/analytics` → `measured: true` once `state.md` lists the session.
6. **Blast radius.** `start()` now async with options; only caller seen is the CLI line (grep for others errored). `readConfig` gains `otlpPort`. Static serving now ends the response on a read error. Intended: listener on 4318, files under `.scratch/factory/otel/`, copy excludes, loader reads `sessions`/`steps`, ADR 0004 amended. Stored records hold tool inputs (local, gitignored). Correctness depends on the foreman writing `sessions`/`steps`.
7. **Not tested.** Live export (fixture only; unknown if field names are real). Missing `cost_usd`. Retries/duplicates, large bodies, **gzip `Content-Encoding`** (real exporters may gzip by default; would hit 400). IPv6 `localhost` (receiver IPv4 only; docs warn). Time zones/DST. Foreman following the new steps.

## 3. Leads

| Q | Result |
|---|---|
| 1 | agree (both: two listeners on 127.0.0.1, `storeLogs` per session, `analytics` by window and root agent; abandoned jobs answer 404 by the `loadJobs` rule) |
| 2 | agree |
| 3 | **L1:** a request record without `cost_usd` adds 0 (`Number(...) \|\| 0`, `server.mjs` `sums`), so a step whose records lack cost reports `0`, not `null` (witness only). **L2:** step `start` parsed as local time, `event.timestamp` with offset: both name it; builder relies on `yaml` keeping it a string. |
| 4 | agree on interleaving and cut lines. **L3:** no request body limit (both; builder calls it out of scope). **L4:** the CLI entry ignores `start()`'s promise, no catch if the board port is taken (witness only). **L5:** exporter retry after a 500 stores a batch twice (both). |
| 5 | agree. Evidence: 38/38 tests, 32 mutations, all but boundary and parent-order ones red. |
| 6 | agree |
| 7 | **L6:** gzip `Content-Encoding` would get 400 (witness only; the fixture was recorded through the receiver from a real exporter). **L7:** session id over the file-name length limit answers 500 (builder only). **L8:** window and step boundaries untested (Evidence C1). **L9:** "parent from the earliest record that has one" not distinguished from latest (Evidence, no charge). |

Acceptance matrix: `verify.md` Round 1, 39/39 with a proof; AC16 weak at the boundary (C1).

## 4. Charges

### C1: Window and step boundaries are not pinned by any test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs, `jobRecords` (`t >= win.from && t < win.to`) and the `starts.findLastIndex((st) => st <= r.t)` line in `analytics`
- evidence: three one-line mutations leave all 38 tests green: window end `<` to `<=`, window start `>=` to `>`, and step-span start `<=` to `<`. Spec AC16 ("at or after the done entry's start") and Behaviour steps 13 and 15 (start included, end excluded) are untested at the boundary. No test record falls exactly on a boundary.
- experiment: none needed. Add a record timed exactly at the `done` start and one exactly at a step's `start`.
