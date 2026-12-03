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

### C2: Every OTLP append fires the board's file watcher and reloads every open dashboard client
- prosecutor: architecture
- class: quality
- where: factory/dashboard/server.mjs, `rewatch()` (`fs.watch(".scratch/factory", { recursive: true }, notify)`) with `storeLogs` writing under `.scratch/factory/otel/`
- evidence: the board already watches `.scratch/factory` recursively to push SSE `change` events. The receiver now writes `.scratch/factory/otel/<session>.jsonl` inside that tree. Claude Code exports a batch every few seconds, so each write calls `notify` and sends `event: change` to every client. The board then refetches `/api/jobs`, which reparses every `state.md` and `events.md`, on a steady cadence while any job runs. Neither the diff nor the tests exclude `otel/` from the watcher. Nothing in the spec, the builder's oath or the tests mentions it.
- experiment: start the server on a temp root with a connected SSE client (the events endpoint `notify` serves). POST the fixture to the receiver three times, a second apart. Count the `change` events received. Expected under the current code: at least one per POST. Then check whether skipping `otel/` paths in `notify` makes it zero.

### C3: A request without `cost_usd` reports `0` as a measured cost, against the "never zero" rule
- prosecutor: architecture
- class: quality
- where: factory/dashboard/server.mjs, `sums` (`Number(attr(r.A, key)) || 0`)
- evidence: L1. The `sums` doc comment says "not measured is never 0" and covers only the empty case. When requests exist but a field is absent or non-numeric, tokens and cost silently show `0`. That is the same lie for a different input. This is likely with older Claude Code, or a renamed attribute (Assumptions in the Fresh witness's testimony). Cost is the field whose name is least verified.
- experiment: call `analytics` on a record set whose `api_request` entries carry token attributes but no `cost_usd`. Expected current output: `cost_usd: 0`. The fix is to return `null` for a key that no request carries.

### C4: `allStates` duplicates `loadJobs`'s directory scan and `state.md` read
- prosecutor: architecture
- class: quality
- where: factory/dashboard/server.mjs, `allStates` (about line 262) against `loadJobs` (line 63)
- evidence: both do the same four steps: list `.scratch/factory`, keep directories with a `state.md`, read and parse the frontmatter, set `id`. They differ only in the final `column` filter. The analytics route calls `loadJobs` to check the job exists and then `allStates` to read the same state, so it scans twice per request. A change to the state layout has to be made in both.
- experiment: none

Architecture, leads not charged: P1: `worktree-setup.sh` only gains a skip pattern; no external write, no loop on a stale list. L1: charged as C3. L2: `steps` `start` is local time like `stage_since`, written with `date +%Y-%m-%dT%H:%M:%S`; `Date.parse` handles `event.timestamp`'s offset. L3: for security. L4: the old synchronous `listen` threw uncaught on a taken board port too; unchanged. L5: accepted limit of raw append; failure window is a disk error. L6: Claude Code's exporter doesn't gzip by default; fixture recorded through the receiver. L7: session ids are UUIDs. L8: C1. L9: Evidence ruled it out. README, ADR 0004, GLOSSARY: fine.

### C10: The receiver has no Host check and no body or file limit; a rebinding page or local process can fill memory and disk, and read a 500 that carries the home path
- prosecutor: security
- class: security
- where: factory/dashboard/server.mjs, `receive()` (`req.on("data", (c) => (data += c))`, no Host or Origin check, `reply(500, { error: String(e.message ?? e) })`) and `storeLogs` (file name taken from an attacker-chosen `session.id`)
- evidence: the content-type check only stops cross-origin simple requests. It does not stop DNS rebinding: after the rebind the page is same-origin with 127.0.0.1:4318, can send `application/json` without a preflight, and can read responses. Three results (read from code, not run). (1) The body is read with no cap, so one large POST holds it all in the dashboard's memory. (2) Any `session.id` matching `^[\w-]+$` creates a new `.jsonl` file under `.scratch/factory/otel/`, with no limit on the count, the size or the total, so a page or local process can fill the disk. (3) A matching id longer than 255 characters (L7) makes `appendFileSync` throw ENAMETOOLONG, and the 500 body is the raw `e.message`. That message holds the absolute path, e.g. `/Users/<name>/.../.scratch/factory/otel/<id>.jsonl`. Over a rebound origin the page can read it, so it learns the user name and repo location. The same route lets anyone who can reach the port plant records that the analytics will then sum. Crossing: a web page or other local process to the dashboard process and the disk. Outcome: availability, forged cost data and a path leak.
- experiment: start the receiver on port 0 in a temp root (test harness only, no real ports). (a) POST `Content-Type: application/json` with a `Host: evil.example:4318` header and a body of 200 MB of valid JSON, and report the status and the process RSS peak. (b) POST one record whose `session.id` is 300 `a` characters, and report the status code and whether the body contains the temp root's absolute path. (c) POST 5000 records with distinct `session.id`s and count the files created. Confirm that all three succeed with no limit. Fix that would clear it: a body cap (e.g. 10 MB, then 413 and `req.destroy()`), a Host allow-list (`127.0.0.1:<port>` and `localhost:<port>`, else 403), and a generic 500 message (log the detail).

### C11: The AC36 leak test is a deny-list of three shapes; a fixture re-recorded with a new unredacted identifying field would pass
- prosecutor: security
- class: quality
- where: factory/dashboard/server.test.mjs, `test("fixture: no personal data")`
- evidence: the test matches only `/Users|/home` path segments, email addresses, and the current machine's `os.userInfo().username` and `os.homedir()`. My scan of the committed fixture found no leak today. Every identity field is `redacted` or `user@example.com`, and there is no home path, host name, token or name from the project. Redaction was by attribute key, but the test does not check by key. A fixture re-recorded after Claude Code adds a field, or with a field the author missed (`organization.id`, `user.account_uuid`, `server_name`, `plugin.name`, `prompt`, or a UUID, host name or key in a free-text value), passes if the value is not a path, an email or the recorder's own user name. The test also ties its user-name check to whoever runs it, so a different contributor re-recording on another machine checks nothing about their own name, because the test compares against the machine it runs on, which is the same machine in that case, but a CI run on another machine never catches a recording made elsewhere. What was left in (the real `session.id` d80562d5-…, `os.version`, `host.arch`, `terminal.type=rex`, Claude Code version) is low-sensitivity, and the test would not flag it either, nor would it flag the same kinds if they became sensitive.
- experiment: copy the fixture to a temp dir, set `organization.id`, `user.account_uuid` and `server_name` to real-looking values (a UUID, `acme-internal-mcp`) and `prompt` to a sentence, and run the leak test's assertions on that copy. Expect all to pass, which would show the test is blind to those kinds. Suggested fix: allow-list by key (these identity and free-text keys must equal `redacted` or `user@example.com`) instead of a deny-list.

Security, leads not charged: L1, L2, L9: correctness, no boundary. L3, L7: covered by C10. L4: only stops the local tool. L5: data quality; the 500 is in C10. L6: fail-closed. L8: tests only. P1: one `case` pattern in a copy loop; the `wt.toml` exclude is correct for the `.scratch/` root. Also checked, no charge: records written only under gitignored `.scratch/factory/otel/` (`git check-ignore`); no route serves raw record content; session ids limited to `[\w-]+`, no traversal; received JSON never reaches a path, SQL, shell or HTML. Not checked: stored files' mode; client rendering of `agent.name`.

### Phase two: Evidence's experiments

Run once from a throwaway script in a temp dir (since deleted), against temp roots with `port: 0` and `otlpPort: 0`, importing `start` and `analytics` from the worktree's `server.mjs`. (Evidence's first handback was the word "placeholder" with no results; the foreman asked again and this is the report it sent.)

- **C2:** SSE client on `/api/events`, the fixture POSTed 3 times 1 s apart: `POST 1 200 change events so far: 2 (+1)`, `POST 2 … 3 (+1)`, `POST 3 … 4 (+1)`; files under `.scratch/factory/otel/`. **Proves** at least one `change` per POST. The fix half (skip `otel/` in `notify`) not run: inconclusive.
- **C3:** `analytics(root, "7")`, one in-window `api_request` with `input_tokens: 5` and no `cost_usd`: `"tokens":{"input":5,…,"total":5},"cost_usd":0`, `foreman.cost_usd` `0`. **Proves.**
- **C10:** forked server, client sends `Content-Type: application/json` and `Host: evil.example:4318`. (a) 200 MB valid JSON: `status 200 body {}`, server RSS peak 773 MB, no 413, no Host rejection. (b) 300-character `session.id`: `status 500`, body `{"error":"ENAMETOOLONG: name too long, open '/var/folders/…/c10/.scratch/factory/otel/aaaa…`: absolute path leaks. (c) 5000 distinct session ids in one POST: `status 200 files before 0 after 5000`. **Proves** all three parts.
- **C11:** one fixture line with `organization.id` and `user.account_uuid` set to UUIDs, `server_name=acme-internal-mcp`, `prompt="Fix the billing bug for Acme Corp customer Jane"`, run through the test's own regex and user/home checks: `violations []`, `user/home match: false`. **Proves** the test is blind to them (test assertions replicated, not run on a modified fixture).

No new charges. No process left running (foreman checked `ps`).

## 5. Rebuttal

The author witness is `build.md` (factory mode); no builder is present to rebut. Every charge with an experiment was proved by Evidence's run, and C1 and C4 rest on mutations and code reading the builder's oath doesn't contest (its Q7 lists "very large bodies (no size limit, out of scope)" and "a session id over the file-name length limit (would answer 500)" as known gaps). No rebuttal for C1, C2, C3, C4, C10, C11.

## 6. Ruling

Judge (opus), verbatim:

### C1: guilty
- class: correctness
- blocking: yes
- reason: Three boundary mutations (window start `>=`→`>`, end `<`→`<=`, step start `<=`→`<`) leave all 38 tests green. The code is right at server.mjs:292 and :326, but AC30 requires every AC16 case to have a test that fails when the rule breaks. These tests don't, so AC30 is not met. Nobody rebutted it.
- fix required: Add fixture records timed exactly at the first `steps` start (counts), exactly at the `done` start (doesn't count) and exactly at a later step's `start` (goes to that step). Confirm each of the three mutations now fails a test.

### C2: acquitted
- class: quality
- blocking: no
- reason: The experiment does show one `change` event per POST. But spec.md's Out of scope section (line 202) explicitly excludes "keeping the board's `change` event from firing when a batch is stored". It is an accepted limit, not a defect in this change.
- fix required: none (optional follow-up ticket: skip `otel/` paths in `notify`)

### C3: guilty
- class: quality
- blocking: no
- reason: Evidence reproduced it. A request with tokens but no `cost_usd` gives `cost_usd: 0` from `sums` (server.mjs:301, `|| 0`). That goes against spec line 22 ("Not measured … is never written as `0`"), though the spec's rule 17 only defines "not measured" for the case with no request records. I kept it as quality.
- fix required: optional: return `null` for a key that no request record carries.

### C4: guilty
- class: quality
- blocking: no
- reason: `allStates` (server.mjs:262) repeats `loadJobs`'s scan and `state.md` parse, and the analytics route runs both. They differ on purpose: `allStates` keeps abandoned jobs, which `shared_with` needs. Duplicated, but not wrong.
- fix required: optional: share one scan helper and filter afterwards.

### C10: guilty
- class: security
- blocking: yes
- reason: Evidence proved it. A POST with `Host: evil.example:4318` is accepted, so a page that has rebound its domain to 127.0.0.1 gets past the content-type defence the code relies on (server.mjs:371-372). A long `session.id` returns a 500 whose body is the raw `e.message` with the absolute path (server.mjs:386). The body cap is out of scope (spec line 202), so I don't require it. Host checking and the error leak are not excluded.
- fix required: Reject any request whose `Host` is not `127.0.0.1:<otlpPort>` or `localhost:<otlpPort>` with 403. Answer 500 with a generic message and log the detail on the server only. Add a test for each. Optional, still out of scope: a body cap and a cap on the number or size of files.

### C11: guilty
- class: quality
- blocking: no
- reason: Evidence ran the test's own regex and user/home checks on a modified fixture line: the planted UUIDs, `server_name` and `prompt` produced no violations. The committed fixture is clean today, so this is a weakness for future re-recordings, not a leak now.
- fix required: optional: check by key, so the identity and free-text attributes must equal `redacted` or `user@example.com`.

escalated: none

Foreman: the board listener on `main` has the same `Host` gap, and its `POST /api/start` opens Terminal running `claude`. Shown to the user, who ruled (Q21) to fix both listeners in round 2: spec gains AC40 and AC41.

Precedent proposed and approved by the user: P3 (localhost listeners: `Host` allow-list, no raw error text in responses), added to `precedents.md` in this branch. No architecture debt filed.

## 7. Verdict

**Tier low. Blocking: C1 (correctness), C10 (security).** Quality, not blocking: C3, C4, C11 (fix if cheap). No manual checks. Next: build round 2.
