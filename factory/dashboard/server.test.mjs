import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import http from "node:http";
import { safeJoin, loadJobs, readConfig, start, analytics, backlog } from "./server.mjs";
import { parseEvents, olderEvents, frontmatter } from "./pack.mjs";

// #423 AC9: only `<time> [<stage>] <actor>: <text>` lines; an unstaged line and junk are skipped.
test("#423 AC9: parseEvents reads stage-tagged lines only", () => {
  const ev = parseEvents("2026-12-02 10:42 [build] builder: tests red (3 failing)\n2026-12-02 10:45 builder: unstaged\njunk\n2026-12-02 10:51 [Odd-Stage2] foreman: C2 guilty [x]", 7);
  assert.deepEqual(ev, [
    { time: "2026-12-02 10:42", stage: "build", actor: "builder", what: "tests red (3 failing)", job: 7 },
    { time: "2026-12-02 10:51", stage: "Odd-Stage2", actor: "foreman", what: "C2 guilty [x]", job: 7 },
  ]);
  // Q12: the skipped lines in the older form are counted; junk and staged lines are not.
  assert.equal(olderEvents("2026-12-02 10:42 [build] builder: x\n2026-12-02 10:45 builder: unstaged\njunk\n2026-12-02 10:46 foreman: two\n"), 2);
});

test("safeJoin refuses escapes", () => {
  assert.equal(safeJoin("/a/pack", "../secret"), null);
  assert.equal(safeJoin("/a/pack", "/etc/passwd"), null);
  assert.equal(safeJoin("/a/pack", "research/../../x"), null);
  assert.equal(safeJoin("/a/pack", "exhibits/x.png"), "/a/pack/exhibits/x.png");
});

test("loadJobs reads state, prefers the worktree pack, flags stalls", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "factory-"));
  const wt = fs.mkdtempSync(path.join(os.tmpdir(), "factory-wt-"));
  fs.mkdirSync(path.join(root, "factory/state/7"), { recursive: true });
  fs.mkdirSync(path.join(wt, "docs/factory/7-dark-mode"), { recursive: true });
  fs.writeFileSync(path.join(wt, "docs/factory/7-dark-mode/events.md"), "2026-12-02 10:42 [build] builder: gate pass\n");
  fs.writeFileSync(
    path.join(root, "factory/state/7/state.md"),
    `---\nid: 7\nslug: dark-mode\nstage: build\nwaiting: null\nworktree: ${wt}\nheartbeat: 2026-12-02T10:00:00\n---\n`,
  );
  const [job] = loadJobs(root, 30, Date.parse("2026-12-02T10:20:00"));
  assert.equal(job.column, "in-progress");
  assert.equal(job.pack, path.join(wt, "docs/factory/7-dark-mode"));
  assert.equal(job.events.length, 1);
  assert.equal(job.stalled, false);
  assert.equal(loadJobs(root, 30, Date.parse("2026-12-02T11:00:00"))[0].stalled, true);
});

test("frontmatter tolerates files without it", () => {
  assert.deepEqual(frontmatter("# no frontmatter"), {});
});

// ---- #405: the OTLP receiver and the analytics API ----

const tmpRoot = () => fs.mkdtempSync(path.join(os.tmpdir(), "factory-otel-"));
const otelDir = (root) => path.join(root, "factory/state/otel");
/** Every file under `otel/` with its text, so a test can say "nothing changed". */
const otelFiles = (root) => (fs.existsSync(otelDir(root)) ? Object.fromEntries(fs.readdirSync(otelDir(root)).map((f) => [f, fs.readFileSync(path.join(otelDir(root), f), "utf8")])) : {});
const sv = (key, v) => ({ key, value: { stringValue: v } });
/** An OTLP/JSON body: one resourceLogs entry per [resourceAttributes, records]. */
const otlp = (...entries) => ({ resourceLogs: entries.map(([attributes, logRecords]) => ({ resource: { attributes }, scopeLogs: [{ scope: { name: "com.anthropic.claude_code.events" }, logRecords }] })) });

/** Start the dashboard and receiver on ports the OS picks, with `root` as the main checkout. */
async function serve(root, opts = {}) {
  const s = await start({ root, port: 0, otlpPort: 0, ...opts });
  const at = (srv) => `http://127.0.0.1:${srv.address().port}`;
  return { ...s, dash: at(s.server), otlp: s.receiver.listening ? at(s.receiver) : null };
}
const postLogs = (base, body, type = "application/json", p = "/v1/logs") => fetch(base + p, { method: "POST", headers: { "content-type": type }, body: typeof body === "string" ? body : JSON.stringify(body) });

// AC1, AC2, AC3: 200 {} for json (charset too); one file per session, one line per record, appended.
test("receiver: stores each record as one line in its session's file, appending", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const r1 = { attributes: [sv("session.id", "sess-a"), sv("event.name", "api_request")], body: { stringValue: "claude_code.api_request" } };
    const r2 = { attributes: [sv("event.name", "user_prompt")] }; // session only on the resource
    const r3 = { attributes: [sv("session.id", "sess_b2")] };
    const body = otlp([[sv("service.name", "claude-code")], [r1]], [[sv("session.id", "sess-a")], [r2]], [[], [r3]]);
    let res = await postLogs(s.otlp, body);
    assert.equal(res.status, 200);
    assert.deepEqual(await res.json(), {});
    const files = otelFiles(root);
    assert.deepEqual(Object.keys(files).sort(), ["sess-a.jsonl", "sess_b2.jsonl"]);
    const lines = files["sess-a.jsonl"].split("\n");
    assert.equal(lines.pop(), "");
    assert.deepEqual(lines.map((l) => JSON.parse(l)), [
      { resource: [sv("service.name", "claude-code")], record: r1 },
      { resource: [sv("session.id", "sess-a")], record: r2 },
    ]);
    res = await postLogs(s.otlp, otlp([[], [r1]]), "application/json; charset=utf-8");
    assert.equal(res.status, 200);
    assert.deepEqual(await res.json(), {});
    const after = fs.readFileSync(path.join(otelDir(root), "sess-a.jsonl"), "utf8");
    assert.ok(after.startsWith(files["sess-a.jsonl"]));
    assert.deepEqual(JSON.parse(after.trim().split("\n")[2]), { resource: [], record: r1 });
  } finally {
    await s.close();
  }
});

// AC4: a missing or unsafe session id goes to _unknown.jsonl, nothing outside otel/.
test("receiver: missing or unsafe session ids go to _unknown.jsonl", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const res = await postLogs(s.otlp, otlp([[], [{ attributes: [sv("session.id", "../x")] }, { attributes: [] }, { attributes: [sv("session.id", "a/b")] }]]));
    assert.equal(res.status, 200);
    assert.deepEqual(Object.keys(otelFiles(root)), ["_unknown.jsonl"]);
    assert.equal(otelFiles(root)["_unknown.jsonl"].trim().split("\n").length, 3);
    // #424 AC3: nothing outside factory/state/otel/, and no .scratch/ at all.
    assert.deepEqual(fs.readdirSync(path.join(root, "factory/state")).sort(), ["otel"]);
    assert.deepEqual(fs.readdirSync(path.join(root, "factory")), ["state"]);
    assert.ok(!fs.existsSync(path.join(root, "factory/state/x.jsonl")));
    assert.ok(!fs.existsSync(path.join(root, ".scratch")));
  } finally {
    await s.close();
  }
});

// AC5, AC33: wrong route 404, wrong type 415, bad JSON 400, empty bodies 200; none of them stores anything.
test("receiver: refuses other routes, types and bad JSON; empty bodies store nothing", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const one = otlp([[], [{ attributes: [sv("session.id", "s1")] }]]);
    assert.equal((await fetch(s.otlp + "/v1/logs")).status, 404);
    assert.equal((await postLogs(s.otlp, one, "application/json", "/v1/metrics")).status, 404);
    assert.equal((await postLogs(s.otlp, one, "text/plain")).status, 415);
    assert.equal((await postLogs(s.otlp, "{not json")).status, 400);
    for (const body of ["{}", '{"resourceLogs":[]}']) {
      const res = await postLogs(s.otlp, body);
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), {});
    }
    assert.deepEqual(otelFiles(root), {});
  } finally {
    await s.close();
  }
});

// AC6: 127.0.0.1 only, otlp_port from config.md or 4318.
test("receiver: listens on 127.0.0.1 at otlp_port, 4318 by default", async () => {
  const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
  assert.deepEqual([readConfig(repo).port, readConfig(repo).otlpPort], [4317, 4318]);
  assert.match(fs.readFileSync(path.join(repo, ".claude/factory/config.md"), "utf8"), /^otlp_port: 4318\b/m);
  const bare = tmpRoot();
  fs.mkdirSync(path.join(bare, ".claude/factory"), { recursive: true });
  fs.writeFileSync(path.join(bare, ".claude/factory/config.md"), "```yaml\nport: 5000\n```\n");
  assert.equal(readConfig(bare).otlpPort, 4318);
  fs.writeFileSync(path.join(bare, ".claude/factory/config.md"), "port: 5000\notlp_port: 5001\n");
  assert.equal(readConfig(bare).otlpPort, 5001);
  const s = await serve(tmpRoot());
  try {
    assert.equal(s.receiver.address().address, "127.0.0.1");
  } finally {
    await s.close();
  }
});

// AC7: a taken OTLP port leaves the board up and prints one line.
test("receiver: a taken port still serves the board and says usage is not recorded", async (t) => {
  const blocker = http.createServer();
  await new Promise((r) => blocker.listen(0, "127.0.0.1", r));
  const taken = blocker.address().port;
  const log = t.mock.method(console, "log", () => {});
  const s = await serve(tmpRoot(), { otlpPort: taken });
  try {
    assert.equal((await fetch(s.dash + "/api/health")).status, 200);
    const lines = log.mock.calls.map((c) => c.arguments.join(" ")).filter((l) => l.includes(String(taken)));
    assert.equal(lines.length, 1);
    assert.match(lines[0], /in use.*not being recorded/);
  } finally {
    await s.close();
    blocker.close();
  }
});

// ---- the analytics API, on the recorded fixture (AC28) and on hand-made records ----

const FIXTURE_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "fixtures/otel");
const FIXTURE_SESSION = "d80562d5-816f-4698-94ec-cfae93512e44";
const RELAY = "ac5da932f0071a41c"; // the fixture's custom agent, fixture-relay
const NESTED = "afca9c061984b8f89"; // the general-purpose agent fixture-relay started
/** `2026-12-03T14:01:40Z` as the local time with no offset that state.md uses. */
const local = (iso) => {
  const d = new Date(iso);
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
};
const at = (sec) => local(`2026-12-03T14:01:${sec}Z`);
/** A main checkout with the fixture's session file and one state.md per job: { id: { sessions, steps, stage } }. */
function analyticsRoot(jobs, { fixture = true } = {}) {
  const root = tmpRoot();
  fs.mkdirSync(otelDir(root), { recursive: true });
  if (fixture) fs.copyFileSync(path.join(FIXTURE_DIR, `${FIXTURE_SESSION}.jsonl`), path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`));
  for (const [id, s] of Object.entries(jobs)) writeState(root, id, s);
  return root;
}
function writeState(root, id, { sessions, steps, stage = "build" }) {
  fs.mkdirSync(path.join(root, "factory/state", id), { recursive: true });
  const lines = [`id: ${id}`, `slug: job-${id}`, `stage: ${stage}`, "waiting: null"];
  if (sessions) lines.push(`sessions: [${sessions.join(", ")}]`);
  if (steps) lines.push("steps:", ...steps.map(([stage, start, round]) => `  - { stage: ${stage}, ${round ? `round: ${round}, ` : ""}start: ${start} }`));
  fs.writeFileSync(path.join(root, "factory/state", id, "state.md"), `---\n${lines.join("\n")}\n---\n`);
}
/** A stored request (or other) record line, shaped like the fixture's. */
function rec({ session = "s1", t, event = "api_request", agent, parent, name, type, model = "m1", input = 0, output = 0, cr = 0, cc = 0, cost = 0 }) {
  const A = [sv("session.id", session), sv("event.name", event), sv("event.timestamp", t)];
  if (event === "api_request") A.push(sv("model", model), ...[["input_tokens", input], ["output_tokens", output], ["cache_read_tokens", cr], ["cache_creation_tokens", cc]].map(([key, v]) => ({ key, value: { intValue: v } })), ...(cost === null ? [] : [{ key: "cost_usd", value: { doubleValue: cost } }])); // cost: null leaves it out
  if (name) A.push(sv("agent.name", name));
  if (type) A.push(sv("agent_type", type));
  if (agent) A.push(sv("agent_id", agent));
  if (parent) A.push(sv("parent_agent_id", parent));
  return JSON.stringify({ resource: [], record: { attributes: A } }) + "\n";
}
const tok = (input, output, cache_read, cache_creation) => ({ input, output, cache_read, cache_creation, total: input + output + cache_read + cache_creation });
const near = (a, b) => assert.ok(Math.abs(a - b) < 0.000001, `${a} != ${b}`);
const DONE = Date.parse("2026-12-03T14:01:44Z");

// The fixture's job: spec, build r1, review r1, build r2, done.
const FIXTURE_JOB = { sessions: [FIXTURE_SESSION], steps: [["spec", at("37")], ["build", at("40"), 1], ["review", at("41"), 1], ["build", at("42"), 2], ["done", at("44")]], stage: "done" };

// AC11, AC12, AC13, AC15, AC17, AC19, AC20, AC21: the recorded session against a state.md.
test("analytics on the fixture: foreman, steps, nested agents, totals", () => {
  const a = analytics(analyticsRoot({ 7: FIXTURE_JOB }), "7");
  assert.deepEqual(Object.keys(a).sort(), ["by_minute", "cost_usd", "foreman", "measured", "shared_with", "steps", "subagents", "tokens", "wall_ms"]);
  assert.equal(a.measured, true);
  assert.equal(a.wall_ms, 7000);
  // AC15: the three main-session requests, one of them at 14:01:40.796 inside Build r1, are the foreman's.
  assert.deepEqual(a.foreman.tokens, tok(6, 490, 54191, 12688));
  near(a.foreman.cost_usd, 0.00332511);
  assert.equal(a.foreman.model, "claude-haiku-5-5");
  // AC13: one entry per step, done left out.
  assert.deepEqual(a.steps.map((s) => [s.stage, s.round, s.start, s.run_ms]), [["spec", null, at("37"), 3000], ["build", 1, at("40"), 1000], ["review", 1, at("41"), 1000], ["build", 2, at("42"), 2000]]);
  const [spec, build1, review1, build2] = a.steps;
  // AC17, AC19: fixture-relay's request at 14:01:41.768 (after Review r1 started) stays in Build r1, with its nested agent.
  assert.equal(build1.agents, 2);
  assert.deepEqual(build1.agent_rows.map((r) => [r.id, r.parent, r.name, r.model]), [[RELAY, null, "fixture-relay", "claude-haiku-5-5"], [NESTED, RELAY, "general-purpose", "claude-haiku-5-5"]]);
  assert.deepEqual(build1.agent_rows[0].tokens, tok(4, 200, 3058, 5665));
  near(build1.agent_rows[0].cost_usd, 0.000839105);
  assert.deepEqual(build1.agent_rows[1].tokens, tok(2, 4, 0, 13795));
  assert.deepEqual(build1.tokens, tok(6, 204, 3058, 19460));
  near(build1.cost_usd, 0.00256568);
  // AC21: steps with no request record are null, never 0.
  for (const s of [spec, review1, build2]) assert.deepEqual([s.tokens, s.cost_usd, s.agents, s.agent_rows], [null, null, null, []]);
  // The foreman's three requests, each in the step whose span holds it; review r1 has none.
  assert.deepEqual(build1.foreman.tokens, tok(2, 225, 20319, 1112));
  assert.equal(review1.foreman, null);
  assert.equal(spec.foreman.tokens.total + build1.foreman.tokens.total + build2.foreman.tokens.total, a.foreman.tokens.total);
  near(spec.foreman.cost_usd + build1.foreman.cost_usd + build2.foreman.cost_usd, a.foreman.cost_usd);
  // AC12, AC20: totals add up.
  assert.deepEqual(a.tokens, tok(12, 694, 57249, 32148));
  assert.equal(a.tokens.total, a.foreman.tokens.total + build1.tokens.total);
  near(a.cost_usd, 0.00589079);
  near(a.cost_usd, a.foreman.cost_usd + build1.cost_usd);
  assert.equal(a.subagents, 2);
  assert.deepEqual(a.shared_with, []);
  // All the fixture's requests fall in the minute 14:01, so its one bucket holds the totals.
  assert.equal(a.by_minute.length, 1);
  assert.equal(a.by_minute[0][0], Date.parse("2026-12-03T14:01:00Z"));
  assert.equal(a.by_minute[0][1], a.tokens.total);
  near(a.by_minute[0][2], a.cost_usd);
});

// AC16: records of other sessions, and records outside the window, change nothing.
test("analytics: only the job's sessions inside its window count", () => {
  const root = analyticsRoot({ 7: { sessions: [FIXTURE_SESSION], steps: [["build", at("40"), 1], ["done", at("41")]], stage: "done" } });
  fs.writeFileSync(path.join(otelDir(root), "other.jsonl"), rec({ session: "other", t: "2026-12-03T14:01:40.500Z", input: 1000, cost: 1 }) + rec({ session: "other", t: "2026-12-03T14:01:40.500Z", agent: "x", input: 1000, cost: 1 }));
  const a = analytics(root, "7");
  assert.deepEqual(a.foreman.tokens, tok(2, 225, 20319, 1112)); // only 14:01:40.796; 39.156 is before, 43.202 at/after done
  assert.deepEqual(a.steps[0].agent_rows.map((r) => [r.id, r.tokens.total]), [[RELAY, 3172], [NESTED, 13801]]); // relay's 41.768 is after done
  assert.equal(a.subagents, 2);
  assert.equal(a.wall_ms, 1000);
});

// AC16, AC30 (trial 1, C1): the window includes the first step's start and excludes the done start; a record at a step's start is that step's.
test("analytics: records exactly on the window and step boundaries", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.appendFileSync(
    path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`),
    rec({ session: FIXTURE_SESSION, t: T("37.000"), input: 1 }) + // first steps start: counts
      rec({ session: FIXTURE_SESSION, t: T("44.000"), input: 1000 }) + // done start: doesn't count
      rec({ session: FIXTURE_SESSION, t: T("42.000"), agent: "edge", input: 5 }), // Build r2's start: Build r2's
  );
  const a = analytics(root, "7");
  assert.equal(a.foreman.tokens.total, 67375 + 1);
  assert.deepEqual(a.steps.map((s) => s.agent_rows.map((r) => r.id)), [[], [RELAY, NESTED], [], ["edge"]]);
});

// trial 1, C3: a field no request record carries is null, not 0.
test("analytics: a cost no request carries is null", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  fs.writeFileSync(path.join(otelDir(root), "s1.jsonl"), rec({ t: "2026-12-03T14:01:11Z", input: 5, cost: null }));
  const a = analytics(root, "7");
  assert.deepEqual([a.tokens.input, a.tokens.total, a.cost_usd, a.foreman.cost_usd], [5, 5, null, null]);
});

// AC14: a running job is measured to the request time.
test("analytics: a running job's window and last step end at the request time", () => {
  const root = analyticsRoot({ 7: { sessions: [FIXTURE_SESSION], steps: [["spec", at("37")], ["build", at("40"), 1]] } });
  const a = analytics(root, "7", DONE + 6000);
  assert.equal(a.wall_ms, 13000);
  assert.deepEqual(a.steps.map((s) => s.run_ms), [3000, 10000]);
  assert.equal(a.foreman.tokens.total, 67375);
});

// AC18: A > B > C, with C's records in Review r1: all three in Build r1.
test("analytics: nested agents join their root's step", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["review", at("20"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.writeFileSync(
    path.join(otelDir(root), "s1.jsonl"),
    rec({ t: T("11.000"), event: "tool_decision", agent: "A" }) + // A has no request record: no row, but it links B and C
      rec({ t: T("12.000"), agent: "B", parent: "A", input: 5, cost: 0.5 }) +
      rec({ t: T("21.000"), agent: "C", parent: "B", input: 7, cost: 0.25 }) +
      rec({ t: T("22.000"), agent: "C", parent: "B", input: 1 }) +
      rec({ t: T("23.000"), agent: "D", input: 3 }), // D's own root, first seen in Review r1
  );
  const [build, review] = analytics(root, "7").steps;
  assert.deepEqual(build.agent_rows.map((r) => [r.id, r.parent, r.tokens.input]), [["B", "A", 5], ["C", "B", 8]]);
  assert.equal(build.agents, 2);
  near(build.cost_usd, 0.75);
  assert.deepEqual(review.agent_rows.map((r) => r.id), ["D"]);
  // With A's own request, A gets a row too, with parent null.
  fs.appendFileSync(path.join(otelDir(root), "s1.jsonl"), rec({ t: T("11.500"), agent: "A", input: 1 }));
  const b2 = analytics(root, "7").steps[0];
  assert.deepEqual(b2.agent_rows.map((r) => [r.id, r.parent]), [["A", null], ["B", "A"], ["C", "B"]]);
  assert.ok(b2.agents >= 3);
});

// AC19: name from agent.name, else subagent_completed's agent_type, else null; two models joined.
test("analytics: agent names and models", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.writeFileSync(
    path.join(otelDir(root), "s1.jsonl"),
    rec({ t: T("11"), agent: "N", name: "named", model: "opus" }) +
      rec({ t: T("12"), agent: "N", name: "named", model: "haiku" }) +
      rec({ t: T("13"), agent: "N", name: "named", model: "opus" }) +
      rec({ t: T("14"), agent: "T", model: "opus" }) +
      rec({ t: T("15"), agent: "T", event: "subagent_completed", type: "typed" }) +
      rec({ t: T("16"), agent: "Z", model: "opus" }),
  );
  const rows = analytics(root, "7").steps[0].agent_rows;
  assert.deepEqual(rows.map((r) => [r.id, r.name, r.model]), [["N", "named", "opus, haiku"], ["T", "typed", "opus"], ["Z", null, "opus"]]);
  assert.deepEqual(Object.keys(rows[0]).sort(), ["cost_usd", "id", "model", "name", "parent", "tokens"]);
});

// AC22: sessions and steps but no stored record: not measured, nulls not zeros.
test("analytics: no records means measured false and nulls", () => {
  const root = analyticsRoot({ 7: { sessions: ["nothing-here"], steps: [["spec", at("37")], ["build", at("40"), 1], ["done", at("44")]], stage: "done" } });
  const a = analytics(root, "7");
  assert.deepEqual([a.measured, a.tokens, a.cost_usd, a.subagents, a.foreman, a.wall_ms], [false, null, null, null, null, 7000]);
  for (const s of a.steps) assert.deepEqual([s.tokens, s.cost_usd, s.agents, s.agent_rows, typeof s.run_ms], [null, null, null, [], "number"]);
  assert.ok(!JSON.stringify(a).includes(":0"));
});

// AC23, AC9: #258's shape (neither field) still loads, and analytics says not measured.
test("analytics: a state.md without sessions or steps", () => {
  const root = analyticsRoot({ 7: {} });
  assert.deepEqual(Object.keys(loadJobs(root)[0]).sort(), ["column", "events", "id", "pack", "slug", "stage", "stalled", "waiting"]);
  assert.deepEqual(analytics(root, "7"), { measured: false, wall_ms: null, tokens: null, cost_usd: null, subagents: null, foreman: null, steps: [], by_minute: [], shared_with: [] });
});

// AC9: the step 10 shape parses, with start kept as the local-time string.
test("loadJobs reads sessions and steps as written", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB }, { fixture: false });
  const job = loadJobs(root)[0];
  assert.deepEqual(job.sessions, [FIXTURE_SESSION]);
  assert.deepEqual(job.steps[1], { stage: "build", round: 1, start: at("40") });
});

// AC24: jobs that share a session and overlap report each other, and both count the shared records in full.
test("analytics: shared sessions with overlapping windows", () => {
  const other = { sessions: ["x", FIXTURE_SESSION], steps: [["spec", at("42")], ["abandoned", at("50")]], stage: "abandoned" };
  let root = analyticsRoot({ 7: FIXTURE_JOB, 8: other, 9: { sessions: ["x"], steps: [["spec", at("37")]] } });
  assert.deepEqual(analytics(root, "7").shared_with, ["8"]);
  assert.deepEqual(analytics(root, "8").shared_with, ["7", "9"]); // 9 shares only "x" with 8, so 7 does not list it
  assert.deepEqual(analytics(root, "8").foreman.tokens.total, 2 + 156 + 21431 + 3698); // 14:01:43.202 counts in both
  assert.equal(analytics(root, "7").foreman.tokens.total, 67375);
  root = analyticsRoot({ 7: FIXTURE_JOB, 8: { ...other, steps: [["spec", at("44")], ["abandoned", at("50")]] } });
  assert.deepEqual(analytics(root, "7").shared_with, []);
  assert.deepEqual(analytics(root, "8").shared_with, []);
});

// AC34: a line cut short by a crash is skipped; the rest still counts.
test("analytics: a cut-short last line is skipped", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB });
  const before = analytics(root, "7");
  fs.appendFileSync(path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`), rec({ session: FIXTURE_SESSION, t: "2026-12-03T14:01:42Z", input: 99 }).slice(0, 60));
  assert.deepEqual(analytics(root, "7"), before);
});

// AC36: the committed fixture holds no home path, user name or address but the placeholders.
test("fixture: no personal data", () => {
  for (const f of fs.readdirSync(FIXTURE_DIR)) {
    const text = fs.readFileSync(path.join(FIXTURE_DIR, f), "utf8");
    assert.deepEqual([...text.matchAll(/\/(?:Users|home)\/([^/"\\\s]*)/g)].map((m) => m[1]).filter((u) => u !== "user"), [], f);
    assert.deepEqual([...text.matchAll(/[\w.%+-]+@[\w-]+(?:\.[\w-]+)+/g)].map((m) => m[0]).filter((e) => e !== "user@example.com"), [], f);
    assert.ok(!text.includes(os.userInfo().username) && !text.includes(os.homedir()), f);
    // trial 1, C11: by key. A string attribute keeps its value only for keys that say nothing about the user (build.md, Round 1).
    for (const line of text.trim().split("\n")) {
      const { resource, record } = JSON.parse(line);
      for (const { key, value } of [...resource, ...record.attributes]) {
        if (typeof value.stringValue !== "string" || KEPT.has(key)) continue;
        assert.ok(["redacted", "user@example.com"].includes(value.stringValue), `${f}: ${key}=${value.stringValue}`);
      }
    }
  }
});
const KEPT = new Set(
  "session.id agent_id parent_agent_id agent.name agent_type agent.source model final_model event.name event.timestamp query_source tool_name tool_source decision status success permission_mode source speed effort transport_type server_scope anthropic.provider prompt_length duration_ms tool_input_size_bytes tool_result_size_bytes host.arch os.type os.version terminal.type service.name service.version".split(" "),
);

/** The fixture's stored lines as one OTLP/JSON body, the way Claude Code posts them. */
const fixtureBody = () => ({
  resourceLogs: fs.readFileSync(path.join(FIXTURE_DIR, `${FIXTURE_SESSION}.jsonl`), "utf8").trim().split("\n").map((l) => {
    const { resource, record } = JSON.parse(l);
    return { resource: { attributes: resource }, scopeLogs: [{ scope: { name: "com.anthropic.claude_code.events" }, logRecords: [record] }] };
  }),
});

// AC31, AC25, AC11: over HTTP, post the fixture, read analytics; no route returns a stored value.
test("HTTP: post the fixture to the receiver, read the job's analytics", async () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB }, { fixture: false });
  const s = await serve(root);
  try {
    const marked = fixtureBody();
    const MARK = "MARKER-405-leak";
    for (const rl of marked.resourceLogs)
      for (const r of rl.scopeLogs[0].logRecords) for (const a of r.attributes) if (["tool_input", "tool_parameters", "user.email"].includes(a.key)) a.value = { stringValue: MARK };
    const res = await postLogs(s.otlp, marked);
    const replies = [await res.text()];
    assert.equal(res.status, 200);
    const a = await (await fetch(`${s.dash}/api/jobs/7/analytics`)).json();
    assert.deepEqual(a.tokens, tok(12, 694, 57249, 32148));
    near(a.cost_usd, 0.00589079);
    assert.equal(a.subagents, 2);
    assert.equal((await fetch(`${s.dash}/api/jobs/99/analytics`)).status, 404);
    // #424 AC5: raw requests, because fetch would resolve the ../ segments before sending.
    const file = `state/otel/${FIXTURE_SESSION}.jsonl`;
    for (const p of ["/api/jobs", "/api/jobs/7/view", "/api/jobs/7/analytics", `/factory/${file}`, `/../../${file}`, `/api/jobs/7/file?name=../../../factory/${file}`]) replies.push((await raw(s.dash, p)).text);
    for (const p of ["/v1/logs", `/${FIXTURE_SESSION}.jsonl`]) replies.push(await (await fetch(s.otlp + p)).text());
    assert.ok(fs.readFileSync(path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`), "utf8").includes(MARK)); // stored as received
    for (const r of replies) assert.ok(!r.includes(MARK), r.slice(0, 200));
  } finally {
    await s.close();
  }
});

// ---- trial 1, C10, Q21: the Host check on both listeners, no raw error text ----

/** A raw request with any Host header (fetch always sends the URL's). */
function raw(base, p, { method = "GET", host, headers = {}, body } = {}) {
  const u = new URL(base);
  return new Promise((resolve, reject) => {
    const req = http.request({ host: u.hostname, port: u.port, path: p, method, headers: { host: host ?? u.host, ...headers } }, (res) => {
      let text = "";
      res.setEncoding("utf8");
      res.on("data", (c) => {
        text += c;
        if (res.headers["content-type"] === "text/event-stream") res.destroy(); // SSE never ends: the first chunk is enough
      });
      res.on("close", () => resolve({ status: res.statusCode, type: res.headers["content-type"], text }));
    });
    req.on("error", reject);
    req.end(body);
  });
}

// AC40: the board answers 403 to a foreign Host, POST /api/start included; static files and SSE work on localhost and 127.0.0.1.
test("board: Host must be 127.0.0.1 or localhost at its port", async (t) => {
  const s = await serve(tmpRoot());
  const port = s.server.address().port;
  try {
    for (const host of ["evil.example:" + port, "evil.example", `127.0.0.1:${port + 1}`, `localhost.evil.example:${port}`]) {
      assert.equal((await raw(s.dash, "/api/health", { host })).status, 403, host);
      assert.equal((await raw(s.dash, "/", { host })).status, 403, host);
      const r = await raw(s.dash, "/api/start?issue=1", { method: "POST", host, headers: { "x-factory": "1" } });
      assert.equal(r.status, 403, host);
      assert.ok(!r.text.includes("opened"), r.text);
    }
    for (const host of [`127.0.0.1:${port}`, `localhost:${port}`]) {
      assert.equal((await raw(s.dash, "/api/health", { host })).status, 200, host);
      assert.equal((await raw(s.dash, "/", { host })).status, 200, host);
      const sse = await raw(s.dash, "/api/events", { host });
      assert.deepEqual([sse.status, sse.type], [200, "text/event-stream"], host);
    }
  } finally {
    await s.close();
  }
});

// AC40: the receiver answers 403 to a foreign Host and stores nothing.
test("receiver: Host must be 127.0.0.1 or localhost at its port", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  const port = s.receiver.address().port;
  const body = JSON.stringify(otlp([[], [{ attributes: [sv("session.id", "s1")] }]]));
  const post = (host) => raw(s.otlp, "/v1/logs", { method: "POST", host, headers: { "content-type": "application/json" }, body });
  try {
    for (const host of [`evil.example:${port}`, `127.0.0.1:${port + 1}`]) assert.equal((await post(host)).status, 403, host);
    assert.deepEqual(otelFiles(root), {});
    for (const host of [`127.0.0.1:${port}`, `localhost:${port}`]) assert.equal((await post(host)).status, 200, host);
    assert.equal(otelFiles(root)["s1.jsonl"].trim().split("\n").length, 2);
  } finally {
    await s.close();
  }
});

// AC41: a store error answers a fixed 500; the detail, with its path, goes only to the log.
test("receiver: a 500 holds no part of the root path", async (t) => {
  const root = tmpRoot();
  const logged = t.mock.method(console, "error", () => {});
  const s = await serve(root);
  try {
    const res = await postLogs(s.otlp, otlp([[], [{ attributes: [sv("session.id", "a".repeat(300))] }]]));
    const text = await res.text();
    assert.equal(res.status, 500);
    assert.deepEqual(JSON.parse(text), { error: "could not store the records" });
    for (const part of root.split(path.sep).filter((x) => x.length > 3)) assert.ok(!text.includes(part), part);
    assert.ok(logged.mock.calls.some((c) => c.arguments.join(" ").includes("ENAMETOOLONG")));
  } finally {
    await s.close();
  }
});

// ---- #422 trial 1: loadJobs and the routes as the list and sheet read them ----

// C22 (AC1): an unknown stage with nothing waiting is in no section, so loadJobs drops it.
test("AC1 (C22): loadJobs drops an unknown stage with null waiting, keeps a waiting one", () => {
  const root = tmpRoot();
  for (const [id, stage, waiting] of [["1", "weird", "null"], ["2", "weird", "approve"], ["3", "build", "null"]]) {
    fs.mkdirSync(path.join(root, "factory/state", id), { recursive: true });
    fs.writeFileSync(path.join(root, "factory/state", id, "state.md"), `---\nid: ${id}\nslug: s\nstage: ${stage}\nwaiting: ${waiting}\n---\n`);
  }
  assert.deepEqual(loadJobs(root).map((j) => String(j.id)).sort(), ["2", "3"]);
});

// C23 (AC9), #423 AC10: /api/jobs gives the newest staged event as lastEvent; #423 AC3: /view reads verify.md, not state.md.
test("AC9 (C23), #423 AC3, AC10: lastEvent is the newest staged event; /view reads verify.md frontmatter", async () => {
  const root = tmpRoot();
  fs.mkdirSync(path.join(root, "factory/state/7"), { recursive: true });
  fs.mkdirSync(path.join(root, "docs/factory/7-x"), { recursive: true });
  fs.writeFileSync(path.join(root, "factory/state/7/state.md"), "---\nid: 7\nslug: x\nstage: build\nwaiting: null\nverify: 3/5\n---\n");
  fs.writeFileSync(path.join(root, "docs/factory/7-x/verify.md"), "---\nproved: 2/5\nfailing: []\n---\n");
  fs.writeFileSync(path.join(root, "docs/factory/7-x/events.md"), "2026-12-01 09:00 [spec] spec: old\n2026-12-03 10:00 [build] builder: new\n2026-12-03 10:05 foreman: unstaged\n");
  const s = await serve(root);
  try {
    const { jobs } = await (await fetch(`${s.dash}/api/jobs`)).json();
    assert.deepEqual([jobs[0].lastEvent.stage, jobs[0].lastEvent.actor, jobs[0].lastEvent.what], ["build", "builder", "new"]);
    const view = await (await fetch(`${s.dash}/api/jobs/7/view`)).json();
    assert.equal(view.overview.stands.find((x) => x.key === "verify").value, "2/5");
  } finally {
    await s.close();
  }
});

// ---- #424: job state lives in factory/state/ in the main checkout, never in .scratch/factory/ ----

const stateMd = (id) => `---\nid: ${id}\nslug: job-${id}\nstage: build\nwaiting: null\n---\n`;
const put = (root, rel, text) => (fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true }), fs.writeFileSync(path.join(root, rel), text));

// #424 AC1, AC2: jobs and main health are read from factory/state/ only; the old path is not read.
test("state folder: /api/jobs reads factory/state/, not .scratch/factory/", async () => {
  const fresh = tmpRoot();
  put(fresh, "factory/state/7/state.md", stateMd(7));
  put(fresh, "factory/state/main.md", "---\nbroken: true\n---\n");
  const old = tmpRoot();
  put(old, ".scratch/factory/7/state.md", stateMd(7));
  put(old, ".scratch/factory/main.md", "---\nbroken: true\n---\n");
  for (const [root, ids, broken] of [[fresh, ["7"], true], [old, [], undefined]]) {
    const s = await serve(root);
    try {
      const body = await (await fetch(s.dash + "/api/jobs")).json();
      assert.deepEqual(body.jobs.map((j) => String(j.id)), ids);
      assert.equal(body.main.broken, broken);
    } finally {
      await s.close();
    }
  }
});

// #424 AC6: a root with neither folder gets factory/state/ and no .scratch/.
test("state folder: starting on an empty root creates factory/state/ and no .scratch/", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    assert.ok(fs.statSync(path.join(root, "factory/state")).isDirectory());
    assert.ok(!fs.existsSync(path.join(root, ".scratch")));
  } finally {
    await s.close();
  }
});

// #424 AC7: no scratch-tracker branch: `tracker: scratch` reads GitHub exactly like `tracker: github`.
test("backlog: always reads GitHub through gh, whatever the tracker says", async (t) => {
  const bin = tmpRoot();
  const calls = path.join(bin, "calls");
  fs.writeFileSync(path.join(bin, "gh"), `#!/bin/sh\necho "$*" >> "${calls}"\necho '[{"number":5,"title":"T","labels":[],"milestone":null,"updatedAt":"x"}]'\n`, { mode: 0o755 });
  const PATH = process.env.PATH;
  process.env.PATH = `${bin}:${PATH}`;
  t.after(() => (process.env.PATH = PATH));
  const root = tmpRoot();
  put(root, ".scratch/feat/issues/01-a.md", "# A\n\nStatus: ready-for-agent\n");
  const runs = [];
  for (const tracker of ["scratch", "github"]) {
    put(root, ".claude/factory/config.md", `tracker: ${tracker}\n`);
    runs.push(backlog(root, readConfig(root).tracker));
  }
  assert.deepEqual(runs[0], runs[1]);
  assert.deepEqual(runs[0].map((i) => i.id), ["5"]);
  const lines = fs.readFileSync(calls, "utf8").trim().split("\n");
  assert.equal(lines.length, 2);
  assert.equal(lines[0], lines[1]);
  assert.match(lines[0], /^issue list /);
  const s = await serve(root);
  try {
    const body = await (await fetch(s.dash + "/api/backlog")).json();
    assert.deepEqual(Object.keys(body).sort(), ["issues", "tracker"]);
    assert.deepEqual(body.issues.map((i) => i.id), ["5"]);
  } finally {
    await s.close();
  }
});

// ---- #429: config.local.md overrides config.md's keys ----

/** A temp checkout root with `.claude/factory/config.md` and, when given, `config.local.md`. */
function cfgRoot(main, local) {
  const root = tmpRoot();
  fs.mkdirSync(path.join(root, ".claude/factory"), { recursive: true });
  if (main !== undefined) fs.writeFileSync(path.join(root, ".claude/factory/config.md"), main);
  if (local !== undefined) fs.writeFileSync(path.join(root, ".claude/factory/config.local.md"), local);
  return root;
}
const asMain = { port: 5000, otlpPort: 4318, tracker: "github", stallMinutes: 30 };

test("AC3: no config.local.md reads config.md as on main, with one argument or two", () => {
  const folder = cfgRoot("```yaml\nport: 5000\n```\n");
  assert.deepEqual(readConfig(folder), asMain);
  assert.deepEqual(readConfig(folder, folder), asMain);
});

test("AC4: a local key beats config.md's, the others stay", () => {
  const folder = cfgRoot("port: 5000\notlp_port: 5001\n", "```yaml\nport: 6000   # mine\n```\n");
  const cfg = readConfig(folder, folder);
  assert.equal(cfg.port, 6000);
  assert.equal(cfg.otlpPort, 5001);
});

test("AC5: tracker, otlp_port and stall_minutes come from the local config", () => {
  const folder = cfgRoot("tracker: github\nstall_minutes: 30\n", "tracker: other\notlp_port: 7001\nstall_minutes: 5\n");
  const cfg = readConfig(folder, folder);
  assert.deepEqual([cfg.tracker, cfg.otlpPort, cfg.stallMinutes], ["other", 7001, 5]);
});

test("AC6: an empty local config, or one with only a sentence and a Models table, changes nothing", () => {
  for (const local of ["", "Use sonnet for the builder on this machine.\n\n## Models\n\n| Stage | Default | Allowed |\n|---|---|---|\n| builder | sonnet | sonnet |\n"]) {
    const folder = cfgRoot("```yaml\nport: 5000\n```\n", local);
    assert.deepEqual(readConfig(folder, folder), asMain);
  }
});

test("AC24: readConfig with one argument reads no local config", () => {
  const folder = cfgRoot("port: 5000\notlp_port: 5001\n", "```yaml\nport: 6000   # mine\n```\n");
  assert.equal(readConfig(folder).port, 5000);
});

test("AC7: start reads the local config from root and config.md from its own checkout", async () => {
  const root = cfgRoot(undefined, "stall_minutes: 1\n");
  fs.mkdirSync(path.join(root, "factory/state/9"), { recursive: true });
  const beat = new Date(Date.now() - 5 * 60_000).toISOString();
  fs.writeFileSync(path.join(root, "factory/state/9/state.md"), `---\nid: 9\nslug: x\nstage: build\nwaiting: null\nheartbeat: ${beat}\n---\n`);
  const stalled = async () => {
    const s = await serve(root);
    try {
      return (await (await fetch(`${s.dash}/api/jobs`)).json()).jobs[0].stalled;
    } finally {
      await s.close();
    }
  };
  assert.equal(await stalled(), true);
  fs.rmSync(path.join(root, ".claude/factory/config.local.md"));
  assert.equal(await stalled(), false);
});
