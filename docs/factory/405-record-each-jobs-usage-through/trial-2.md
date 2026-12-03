# Trial 2: job 405, round 2 (retrial)

Target: the round-2 diff `821874f..HEAD` plus the blocking charges of trial 1: C1 (correctness) and C10 (security), and the spec change Q21 (AC40, AC41). Steps 4–7 only (SKILL.md, *Retrial*). Tier stays **low**. Panel: evidence (verify all ACs, rerun the C1 mutations and the C10 experiments), security (C10, AC40/AC41, P3 on the new diff). Precedent P3 applies (`factory/dashboard/**`). Author testimony: `build.md` Round 2.

## 4. Charges

### Evidence (Verify and retrial experiments)

Verify: 41/41 proved (`verify.md` Round 2), no manual rows. `pnpm --dir factory/dashboard test` 43 pass; `check` 0 errors, 0 warnings. Fresh mutation proofs for AC16/AC30 (C1's three mutations), AC40 (board and receiver: remove `hostOk`, make it always true, drop the `localhost` entry: each red) and AC41 (raw `e.message` reply or no `console.error`: red).

- **C1, cleared.** `t >= win.from` → `t > win.from`, `t < win.to` → `t <= win.to`, `st <= r.t` → `st < r.t`: each makes `analytics: records exactly on the window and step boundaries` fail (`fail 1, pass 42`).
- **C10, cleared.** Throwaway script on `start({root: <mktemp>, port: 0, otlpPort: 0})`: board `GET /api/health` with `Host: evil.example:<port>` → `403 {"error":"forbidden host"}`; board `POST /api/start?issue=1` with a foreign Host → `403` (no request with a correct Host was sent there); receiver `POST /v1/logs` with `evil.example:<port>` and `127.0.0.1:<port+1>` → both `403`, nothing stored. 300-character `session.id` → `500 {"error":"could not store the records"}`, the `ENAMETOOLONG` path only on stderr. Receiver accepts `Host: 127.0.0.1:<port>` and `localhost:<port>` (`200 {}`, `s1.jsonl` stored).

### C20: the board's generic 500 has no test
- prosecutor: evidence
- class: quality
- where: factory/dashboard/server.mjs:485 (`json(res, 500, { error: "internal error" })`)
- evidence: mutating the reply to `String(e.message)` leaves all 43 tests green ("ℹ fail 0, pass 43"). AC41 names only the receiver, so this is a gap rather than an AC failure.
- experiment: none
- precedent: P3

### Security

C10 cleared by the code as read for both listeners (AC40) and the receiver's 500 (AC41): `hostOk` is an exact match on the listener's bound port, fails closed (missing Host, case, trailing dot, `[::1]`, port mismatch → 403); it runs first on the board (before `/api/start`, file routes, SSE, static) and on the receiver before the method, content-type and body read. No other `e.message` reaches a response except C30. `changeOrigin` only sets the dev proxy's upstream Host. `readStates` keeps `loadJobs`'s behaviour.

### C30: `POST /api/start` still returns raw `err.message` in its response body (P3 second clause, missed by the round-2 sweep)
- file: factory/dashboard/server.mjs:238 (`startJob`), returned via line 464 (`return json(res, 200, await startJob(root, id))`)
- severity: low
- principal/resource: the dashboard user. A failed `osascript` has an `err.message` of the form `Command failed: osascript -e tell application "Terminal" to do script "cd '<absolute root path>' && claude ..."`. That puts the home path and username into a board response body.
- trust boundary: local HTTP listener to any client that gets past the Host check and sends `x-factory: 1`. After the Host check that is the board's own page. It is still the raw-error-text pattern P3 names, in a response path round 2 did not touch.
- experiment: make `osascript` fail, for example by stubbing `execFile` or setting PATH to an empty dir. Then `POST /api/start?issue=1` with `Host: 127.0.0.1:<port>` and `x-factory: 1` returns `{"opened":false,"error":"Command failed: osascript -e ... cd '/Users/<name>/...'"}`.
- fix: log the error with `console.error` and return a fixed string such as `"could not open Terminal"`. Add a test.

Foreman: `startJob`'s error reply is unchanged from `main` (pre-existing). Experiment not run: it requires a request with a correct Host to reach `/api/start`, which opens Terminal when `osascript` works.

## 5. Rebuttal

No builder present; `build.md` Round 2 doesn't address C20 or C30. No rebuttal.

## 6. Ruling

Judge (opus), verbatim:

### C1: cleared
- class: correctness
- blocking: no
- reason: The new test `analytics: records exactly on the window and step boundaries` (server.test.mjs:460) fails under each of the three mutations trial 1 named (`fail 1, pass 42` each time). The code at server.mjs:290 and :325 is unchanged and correct. AC30's boundary cases are now pinned.
- fix required: none

### C10: cleared
- class: security
- blocking: no
- reason: `hostOk` (server.mjs:369) checks for an exact match before anything else runs, on both the board (:433) and the receiver (:375). The receiver's 500 is now a fixed message (:393). Tests cover both listeners (server.test.mjs:658, :684) and the long `session.id` case (:699–704, with `ENAMETOOLONG` going only to the log). Evidence's mutations turn these tests red, and its throwaway script got 403 and the generic 500.
- fix required: none (the body cap is still out of scope, as trial 1 ruled)

### C20: guilty
- class: quality
- blocking: no
- reason: Changing the board's catch-all reply (server.mjs:485) to `String(e.message)` leaves all 43 tests green. The code is right today, and AC41 only requires a test for the receiver. So this is a coverage gap, not an unmet AC.
- fix required: optional: add a board test that forces a route to throw and checks the 500 body is `{"error":"internal error"}`.

### C30: guilty
- class: quality (set by the judge; filed without a class)
- blocking: no
- reason: server.mjs:238 does return `err?.message` in the `/api/start` body (:464). A failed `osascript` puts the command text, which includes the root path, into that message. But the request first has to pass `hostOk` (:433) and send `x-factory: 1`, which forces a CORS preflight the server never answers. So the only page that can read the reply is the user's own board, and nothing crosses a trust boundary. That makes it a P3 hygiene gap, not a security defect. It was already on `main` (line 229 there), and this diff didn't touch that path.
- fix required: optional, cheap: log `err` with `console.error` and return a fixed `error: "could not open Terminal"`, with a test that stubs the failure.

Remarks: the experiment for C30 was not run. The ruling rests on reading the code at :238, :433 and :464, which settles the code path, and on Node's `execFile` error text containing the command it ran.

escalated: none

Precedents: P3 applied by guilty C20 and C30: hits 1 → 3. No architecture debt filed.

## 7. Verdict

**Tier low. No blocking charges.** C1 and C10 cleared. Quality, not blocking, left in the record: C20, C30 (and from trial 1, C3, C4 and C11 were fixed in round 2). No manual checks. The PR waits for the owner (Q20).
