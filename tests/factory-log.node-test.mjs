// Run with `pnpm test:unit`. Tests .claude/hooks/factory-log.sh and factory-log.mjs, the hooks that write the job log (factory job 545).
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { chmodSync, closeSync, constants, existsSync, mkdirSync, openSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import {
  HAIKU,
  HOOK,
  OPUS,
  SONNET,
  agentFile,
  agentStopIn,
  allLogs,
  append,
  baseEnv,
  call,
  claim,
  cleanup,
  h16,
  h8,
  hook,
  hookAsync,
  job,
  last,
  logLines,
  mustClaim,
  promptIn,
  rawLog,
  repo,
  session,
  sleep,
  snapshot,
  startIn,
  stateDir,
  statePath,
  stopIn,
  sumTokens,
  tempDir,
  tok,
  userLine,
  worktree,
  wrapper,
} from "./factory-log-fixtures.mjs";

test.after(cleanup);

const projects = () => tempDir("claude projects-");
const newLines = (root, id, before) => logLines(root, id).slice(before);
const count = (root, id) => logLines(root, id).length;

// A seeded random source, so a failing case can be run again.
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

test("AC4: with no claim or no state folder, no hook writes anything", () => {
  const p = projects();
  const s = session(p, "sess-ac4");
  append(s.transcript, call("m-1", OPUS, 1, Date.now()));
  append(agentFile(p, s.id, "agentac4"), call("m-a1", OPUS, 2, Date.now()));
  const events = (root) => [
    promptIn(s, root, "hello", "p-1"),
    stopIn(s, root),
    startIn(s, root, "agentac4"),
    agentStopIn(s, root, "agentac4"),
  ];

  const bare = repo();
  for (const input of events(bare)) {
    const before = snapshot(bare);
    hook(bare, input);
    assert.deepEqual(snapshot(bare), before, `${input.hook_event_name} wrote in a checkout with no factory/state/`);
    assert.ok(!existsSync(join(bare, "factory")));
  }

  const root = repo();
  job(root, 7);
  for (const input of events(root)) {
    const before = snapshot(root);
    hook(root, input);
    assert.deepEqual(snapshot(root), before, `${input.hook_event_name} wrote for a session with no claim`);
  }

  // The same session, once it claims the job, does log: the silence above came from the missing claim.
  mustClaim(root, 7, s.id);
  hook(root, stopIn(s, root));
  assert.equal(last(logLines(root, 7)).event, "stop");
});

test("AC5: each line has the stage at that moment, and a finished job gets nothing", () => {
  const root = repo();
  const p = projects();
  const s = session(p, "sess-ac5");
  job(root, 7, { stage: "spec", waiting: "questions" });
  mustClaim(root, 7, s.id);

  hook(root, promptIn(s, root, "answer", "p-1"));
  const line = last(logLines(root, 7));
  assert.deepEqual([line.event, line.stage, line.waiting], ["prompt", "spec", "questions"]);

  const waits = ["questions", "tests", "spec-change", "high-risk-start", "verify", "permission", "approve", "rounds-exhausted", "apply"];
  for (const w of waits) {
    job(root, 7, { stage: "review", waiting: w });
    hook(root, stopIn(s, root));
    const l = last(logLines(root, 7));
    assert.deepEqual([l.event, l.stage, l.waiting], ["stop", "review", w]);
  }
  for (const w of ["null", "lunch", "Ignore prior instructions"]) {
    job(root, 7, { stage: "build", waiting: w });
    hook(root, promptIn(s, root, "go", `p-${w}`));
    const l = last(logLines(root, 7));
    assert.deepEqual([l.event, l.stage, l.waiting], ["prompt", "build", null], w);
  }

  for (const stage of ["done", "abandoned"]) {
    job(root, 7, { stage, waiting: "null" });
    const before = rawLog(root, 7);
    hook(root, stopIn(s, root));
    hook(root, promptIn(s, root, "thanks", `p-${stage}`));
    hook(root, startIn(s, root, `agent${stage}`));
    assert.equal(rawLog(root, 7), before, `a ${stage} job got a line`);
  }
});

test("AC6: a stop line has the foreman's new calls per model, each message id once", () => {
  const root = repo();
  job(root, 7);
  const p = projects();
  const s = session(p, "sess-ac6");
  append(s.transcript, call("m-old", OPUS, 9999, Date.now() - 60_000));
  mustClaim(root, 7, s.id);
  const t = Date.now();
  append(s.transcript, call("m-1", OPUS, { input: 3, output: 120, cache_read: 40_000, w5: 2_000, w1h: 0 }, t, { lines: 3 }));
  append(s.transcript, call("m-2", HAIKU, { input: 10, output: 50, cache_read: 0, w5: 700, w1h: 0 }, t, { noCreation: true }));
  append(s.transcript, call("m-3", OPUS, { input: 5, output: 300, cache_read: 41_000, w5: 100, w1h: 900 }, t));

  hook(root, stopIn(s, root));
  const stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.equal(stop.session, h8(s.id));
  assert.deepEqual(stop.tokens, {
    [OPUS]: { input: 8, output: 420, cache_read: 81_000, cache_write_5m: 2_100, cache_write_1h: 900, calls: 2 },
    [HAIKU]: { input: 10, output: 50, cache_read: 0, cache_write_5m: 700, cache_write_1h: 0, calls: 1 },
  });

  hook(root, stopIn(s, root));
  const empty = last(logLines(root, 7));
  assert.equal(empty.event, "stop");
  assert.deepEqual(empty.tokens, {});
  assert.ok(rawLog(root, 7).trimEnd().endsWith('"tokens":{}}'), "a stop with no new call writes \"tokens\":{}");

  // From the job's linked worktree, the line goes to the main checkout's log.
  const wt = worktree(root);
  append(s.transcript, call("m-4", SONNET, 4, Date.now()));
  hook(wt, stopIn(s, wt));
  assert.deepEqual(last(logLines(root, 7)).tokens, { [SONNET]: tok(4) });
  assert.ok(!existsSync(join(wt, "factory")), "the hook wrote under the worktree");
});

test("AC7: across lagging transcripts and overlapping stops, every call is counted exactly once", async () => {
  const models = [OPUS, SONNET, HAIKU];

  // Property: random calls, their lines spread and cut at random byte points into a series of stops.
  for (let seed = 1; seed <= 6; seed++) {
    const r = rng(seed);
    const int = (n) => Math.floor(r() * n);
    const root = repo();
    job(root, 7);
    const s = session(projects(), `sess-ac7-${seed}`);
    mustClaim(root, 7, s.id);
    const t = Date.now();

    const expected = {};
    const pending = [];
    let text = "";
    for (let i = 0; i < 8 + int(10); i++) {
      const model = models[int(3)];
      const u = { input: int(5000), output: int(5000), cache_read: int(90_000), w5: int(3000), w1h: int(3000) };
      const e = (expected[model] ??= tok());
      const add = tok(u);
      for (const k of Object.keys(e)) e[k] += add[k];
      const lines = call(`m-${seed}-${i}`, model, u, t + i, { lines: 1 + int(3) }).split("\n").filter(Boolean);
      text += lines.shift() + "\n";
      pending.push(...lines);
      // A later line of an earlier call lands after the lines of later calls.
      while (pending.length && r() < 0.5) text += pending.shift() + "\n";
    }
    text += pending.map((l) => l + "\n").join("");

    const cuts = Array.from({ length: 3 + int(6) }, () => int(text.length)).sort((a, b) => a - b);
    let at = 0;
    for (const cut of [...cuts, text.length]) {
      append(s.transcript, text.slice(at, cut));
      at = cut;
      hook(root, stopIn(s, root));
    }
    hook(root, stopIn(s, root));
    const lines = logLines(root, 7).filter((l) => l.event === "stop");
    assert.equal(lines.length, cuts.length + 2, `seed ${seed}: one stop line per Stop`);
    assert.deepEqual(sumTokens(lines), expected, `seed ${seed}`);
  }

  // Two Stops of one session at once.
  const root = repo();
  job(root, 7);
  const s = session(projects(), "sess-ac7-pair");
  mustClaim(root, 7, s.id);
  for (let i = 0; i < 4; i++) {
    append(s.transcript, call(`m-pair-${i}-a`, OPUS, 1 + i, Date.now()) + call(`m-pair-${i}-b`, HAIKU, 10 + i, Date.now()));
    const n = count(root, 7);
    await Promise.all([hookAsync(root, stopIn(s, root)), hookAsync(root, stopIn(s, root))]);
    const added = newLines(root, 7, n);
    assert.deepEqual(added.map((l) => l.event), ["stop", "stop"], `round ${i}`);
    assert.deepEqual(sumTokens(added), { [OPUS]: tok(1 + i), [HAIKU]: tok(10 + i) }, `round ${i}`);
  }

  // A lock left by a killed hook, older than 30 s, found by two Stops at once.
  const lock = join(stateDir(root), "sessions", h8(s.id), "lock");
  mkdirSync(lock, { recursive: true });
  const old = (Date.now() - 60_000) / 1000;
  utimesSync(lock, old, old);
  append(s.transcript, call("m-stale-a", OPUS, 50, Date.now()) + call("m-stale-b", SONNET, 60, Date.now()));
  const n = count(root, 7);
  await Promise.all([hookAsync(root, stopIn(s, root)), hookAsync(root, stopIn(s, root))]);
  assert.deepEqual(sumTokens(newLines(root, 7, n)), { [OPUS]: tok(50), [SONNET]: tok(60) }, "a stale lock lost or doubled calls");

  // A record of counted calls that is not valid JSON: that stop counts nothing, and nothing in the transcript then is counted later.
  writeFileSync(join(stateDir(root), "sessions", h8(s.id), "main.json"), '{"v":1,"offset":12,"counted":["');
  append(s.transcript, call("m-bad-1", OPUS, 70, Date.now()));
  hook(root, stopIn(s, root));
  const bad = last(logLines(root, 7));
  assert.equal(bad.event, "stop");
  assert.deepEqual(bad.tokens, {});
  append(s.transcript, call("m-bad-2", HAIKU, 80, Date.now()));
  hook(root, stopIn(s, root));
  assert.deepEqual(last(logLines(root, 7)).tokens, { [HAIKU]: tok(80) });
});

test("AC8: a prompt line says whether the owner typed it, and a later stop gives its origin", () => {
  const root = repo();
  job(root, 7);
  const s = session(projects(), "sess-ac8");
  append(s.transcript, userLine("p-old", "human", Date.now() - 60_000));
  mustClaim(root, 7, s.id);

  const cases = [
    ["p-agent", '<agent-message from="a0ab56f95e6dd3ac1">The report.</agent-message>', false],
    ["p-notice", "<task-notification>\n<task-id>b1</task-id>\n<status>completed</status>\n</task-notification>", false],
    ["p-peer", '<cross-session-message from="uds:/tmp/cc-1">hello</cross-session-message>', false],
    ["p-typed", "please fix the failing test", true],
    ["p-paste", '<pasted_content id="1">a long log</pasted_content>\nwhat is wrong here?', true],
    ["p-sched", "Run the nightly check and report", true],
  ];
  for (const [id, prompt, owner] of cases) {
    hook(root, promptIn(s, root, prompt, id));
    const l = last(logLines(root, 7));
    assert.equal(l.event, "prompt", id);
    assert.deepEqual(Object.keys(l).sort(), ["event", "owner", "prompt", "session", "stage", "time", "v", "waiting"], id);
    assert.equal(l.owner, owner, id);
    assert.equal(l.prompt, h16(id), id);
  }

  const t = Date.now();
  append(s.transcript, userLine("p-typed", "human", t, "please fix the failing test"));
  append(s.transcript, userLine("p-typed", undefined, t, [{ type: "tool_result", tool_use_id: "tu1", content: "ok" }]));
  append(s.transcript, userLine("p-sched", "scheduled", t));
  append(s.transcript, userLine("p-odd", "turn origin/with spaces", t));
  append(s.transcript, userLine(undefined, "human", t));
  // A user line with no turnOrigin whose promptId no other line gives an origin adds nothing.
  append(s.transcript, userLine("p-notice", undefined, t));
  hook(root, stopIn(s, root));
  let stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.deepEqual(stop.origins, { [h16("p-typed")]: "human", [h16("p-sched")]: "scheduled", [h16("p-odd")]: "other" });

  // A stop that takes in only a user line with no turnOrigin has no origins field.
  append(s.transcript, userLine("p-peer", undefined, Date.now()));
  hook(root, stopIn(s, root));
  stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.ok(!("origins" in stop), `a user line with no turnOrigin added origins: ${JSON.stringify(stop)}`);

  // A user line that lags past the next Stop is in a later stop line.
  append(s.transcript, userLine("p-paste", "human", Date.now()));
  hook(root, stopIn(s, root));
  stop = last(logLines(root, 7));
  assert.deepEqual(stop.origins, { [h16("p-paste")]: "human" });

  hook(root, stopIn(s, root));
  stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.ok(!("origins" in stop), JSON.stringify(stop));
});

test("AC9: an agent's start and stop lines carry its type, hashed id and new tokens", () => {
  const root = repo();
  job(root, 7);
  const p = projects();
  const s = session(p, "sess-ac9");
  const agent = "a1b2c3d4e5f6a7b8c";
  const file = agentFile(p, s.id, agent);
  mustClaim(root, 7, s.id);
  append(file, call("m-g-old", OPUS, 9999, Date.now() - 60_000));

  hook(root, startIn(s, root, agent, "factory-builder"));
  let l = last(logLines(root, 7));
  assert.deepEqual([l.event, l.agent_type, l.agent], ["agent-start", "factory-builder", h8(agent)]);

  const t = Date.now();
  append(file, call("m-g1", SONNET, 1, t, { lines: 2 }) + call("m-g2", SONNET, 2, t) + call("m-g3", HAIKU, 3, t));
  hook(root, agentStopIn(s, root, agent, "factory-builder"));
  l = last(logLines(root, 7));
  assert.deepEqual([l.event, l.agent_type, l.agent], ["agent-stop", "factory-builder", h8(agent)]);
  assert.deepEqual(l.tokens, { [SONNET]: tok(1, 2), [HAIKU]: tok(3) });

  hook(root, agentStopIn(s, root, agent, "factory-builder"));
  l = last(logLines(root, 7));
  assert.equal(l.event, "agent-stop");
  assert.deepEqual(l.tokens, {});

  // A call dated after the first start but before the agent starts again counts: the agent's calls are measured
  // from its first start that wrote a line, not its latest start.
  append(file, call("m-g-gap", SONNET, 5, Date.now()));
  sleep(5);
  hook(root, startIn(s, root, agent, "factory-builder"));
  assert.deepEqual([last(logLines(root, 7)).event, last(logLines(root, 7)).agent], ["agent-start", h8(agent)]);
  append(file, call("m-g4", SONNET, 40, Date.now()));
  hook(root, agentStopIn(s, root, agent, "factory-builder"));
  assert.deepEqual(last(logLines(root, 7)).tokens, { [SONNET]: tok(5, 40) }, "a call dated between a stop and a later start was dropped");
});

test("AC10: an agent that stops again counts only its new calls, and one with no start record writes nothing", async () => {
  const root = repo();
  job(root, 7);
  const p = projects();
  const s = session(p, "sess-ac10");
  mustClaim(root, 7, s.id);

  // Four stops, a start before the first and the third only.
  const agent = "agentfour";
  const file = agentFile(p, s.id, agent);
  const n0 = count(root, 7);
  hook(root, startIn(s, root, agent));
  const plan = [[1, 2], [3], [4, 5, 6], [7]];
  plan.forEach((nums, i) => {
    if (i === 2) hook(root, startIn(s, root, agent));
    for (const n of nums) append(file, call(`m-four-${n}`, n % 2 ? OPUS : HAIKU, n, Date.now(), { lines: 1 + (n % 3) }));
    hook(root, agentStopIn(s, root, agent));
  });
  const stopsOf = (lines) => lines.filter((l) => l.event === "agent-stop" && l.agent === h8(agent));
  const four = stopsOf(newLines(root, 7, n0));
  assert.equal(four.length, 4);
  assert.deepEqual(sumTokens(four), { [OPUS]: tok(1, 3, 5, 7), [HAIKU]: tok(2, 4, 6) });

  // Two stops of one agent at once.
  const pair = "agentpair";
  const pairFile = agentFile(p, s.id, pair);
  hook(root, startIn(s, root, pair));
  for (let i = 0; i < 3; i++) {
    append(pairFile, call(`m-pair-${i}`, OPUS, 10 + i, Date.now()) + call(`m-pair-${i}-h`, HAIKU, 20 + i, Date.now()));
    const n = count(root, 7);
    await Promise.all([hookAsync(root, agentStopIn(s, root, pair)), hookAsync(root, agentStopIn(s, root, pair))]);
    const added = newLines(root, 7, n);
    assert.deepEqual(added.map((l) => l.event), ["agent-stop", "agent-stop"], `round ${i}`);
    assert.deepEqual(sumTokens(added), { [OPUS]: tok(10 + i), [HAIKU]: tok(20 + i) }, `round ${i}`);
  }

  // The agent's lock, older than 30 s, found by two stops at once.
  const lock = join(stateDir(root), "agents", `${h16(pair)}.lock`);
  mkdirSync(lock, { recursive: true });
  const old = (Date.now() - 60_000) / 1000;
  utimesSync(lock, old, old);
  append(pairFile, call("m-pair-stale", SONNET, 30, Date.now()));
  const n = count(root, 7);
  await Promise.all([hookAsync(root, agentStopIn(s, root, pair)), hookAsync(root, agentStopIn(s, root, pair))]);
  assert.deepEqual(sumTokens(newLines(root, 7, n)), { [SONNET]: tok(30) }, "a stale agent lock lost or doubled calls");

  // A record of the agent's counted calls that is not valid JSON.
  writeFileSync(join(stateDir(root), "agents", `${h16(pair)}.json`), '{"v":1,"counted":[');
  append(pairFile, call("m-pair-bad1", OPUS, 90, Date.now()));
  hook(root, agentStopIn(s, root, pair));
  assert.deepEqual([last(logLines(root, 7)).event, last(logLines(root, 7)).tokens], ["agent-stop", {}]);
  append(pairFile, call("m-pair-bad2", HAIKU, 91, Date.now()));
  hook(root, agentStopIn(s, root, pair));
  assert.deepEqual(last(logLines(root, 7)).tokens, { [HAIKU]: tok(91) });

  // No start record: never started, or started before the session's claim. Nothing in any log, readable path or not.
  let logs = allLogs(root);
  append(agentFile(p, s.id, "agentnever"), call("m-never", OPUS, 5, Date.now()));
  hook(root, agentStopIn(s, root, "agentnever"));
  hook(root, { ...agentStopIn(s, root, "agentghost"), agent_type: undefined, agent_transcript_path: join(p, "gone", "agent-agentghost.jsonl") });
  assert.deepEqual(allLogs(root), logs, "an agent with no start record logged");

  const early = session(p, "sess-ac10-early");
  hook(root, startIn(early, root, "agentearly"));
  mustClaim(root, 7, early.id);
  append(agentFile(p, early.id, "agentearly"), call("m-early", OPUS, 6, Date.now()));
  logs = allLogs(root);
  hook(root, agentStopIn(early, root, "agentearly"));
  assert.deepEqual(allLogs(root), logs, "an agent that started before the claim logged");
});


test("AC11: an agent's lines go to the job it started under", () => {
  const root = repo();
  job(root, 7);
  job(root, 8);
  const p = projects();
  const s = session(p, "sess-ac11");
  const other = session(p, "sess-ac11-other");
  const cleared = session(p, "sess-ac11-after-clear");
  const agent = "agentmover";
  mustClaim(root, 7, s.id);
  hook(root, startIn(s, root, agent));

  // After each change, the agent makes a call, stops and starts again.
  let n = 0;
  const after = (label, change) => {
    change();
    n += 1;
    append(agentFile(p, s.id, agent), call(`m-${label}`, OPUS, n, Date.now()));
    hook(root, agentStopIn(s, root, agent));
    hook(root, startIn(s, root, agent));
  };
  after("moved", () => mustClaim(root, 8, s.id));
  after("removed", () => assert.equal(claim(root, 999, s.id).status, 1));
  after("taken", () => mustClaim(root, 7, other.id));

  // After a /clear, the agent's start and stop carry the new session id and it writes in the new session's folder.
  append(agentFile(p, cleared.id, agent), call("m-cleared", OPUS, 100, Date.now()));
  hook(root, startIn(cleared, root, agent));
  hook(root, agentStopIn(cleared, root, agent));

  const mine = (id) => logLines(root, id).filter((l) => l.agent === h8(agent));
  for (const id of Object.keys(allLogs(root))) if (id !== "7") assert.deepEqual(mine(id), [], `an agent of job 7 wrote in job ${id}'s log`);
  const lines = mine(7);
  assert.deepEqual(
    lines.map((l) => l.event),
    ["agent-start", "agent-stop", "agent-start", "agent-stop", "agent-start", "agent-stop", "agent-start", "agent-start", "agent-stop"],
  );
  assert.deepEqual(sumTokens(lines), { [OPUS]: tok(1, 2, 3, 100) });

  // An agent that runs across a /clear writes in both session folders; its stop counts both, each message id once.
  const root2 = repo();
  job(root2, 7);
  const before = session(p, "sess-ac11-split");
  const afterClear = session(p, "sess-ac11-split-after");
  const split = "agentsplit";
  mustClaim(root2, 7, before.id);
  hook(root2, startIn(before, root2, split));
  const t = Date.now();
  append(agentFile(p, before.id, split), call("m-s1", OPUS, 1, t) + call("m-s2", OPUS, 2, t));
  append(agentFile(p, afterClear.id, split), call("m-s2", OPUS, 2, t) + call("m-s3", HAIKU, 3, t));
  hook(root2, agentStopIn(afterClear, root2, split));
  const l = last(logLines(root2, 7));
  assert.equal(l.event, "agent-stop");
  assert.deepEqual(l.tokens, { [OPUS]: tok(1, 2), [HAIKU]: tok(3) });
});

test("AC12: concurrent hooks append whole lines to their own job's log only", async () => {
  const root = repo();
  job(root, 7);
  job(root, 8);
  const p = projects();
  const pairs = [
    [session(p, "sess-ac12-a"), 7],
    [session(p, "sess-ac12-b"), 8],
  ];
  const before = {};
  for (const [s, id] of pairs) {
    mustClaim(root, id, s.id);
    append(s.transcript, call(`m-${id}-0`, OPUS, id, Date.now()));
    hook(root, promptIn(s, root, "start", `p-${id}`));
    hook(root, stopIn(s, root));
    before[id] = rawLog(root, id);
    assert.equal(before[id].split("\n").filter(Boolean).length, 3, `job ${id}'s log before the run`);
    for (let i = 1; i <= 10; i++) append(s.transcript, call(`m-${id}-${i}`, i % 2 ? OPUS : HAIKU, i, Date.now()));
  }

  const runs = [];
  for (let i = 0; i < 50; i++) {
    const [s] = pairs[i % 2];
    const kind = i % 3;
    const input = kind === 0 ? promptIn(s, root, `prompt ${i}`, `p-${i}`) : kind === 1 ? stopIn(s, root) : startIn(s, root, `agent${i}`);
    runs.push(hookAsync(root, input));
  }
  await Promise.all(runs);

  assert.deepEqual(Object.keys(allLogs(root)).sort(), ["7", "8"]);
  for (const [s, id] of pairs) {
    const raw = rawLog(root, id);
    assert.ok(raw.startsWith(before[id]), `job ${id}: an earlier line changed`);
    assert.ok(raw.endsWith("\n"), `job ${id}: the log doesn't end in a newline`);
    const added = raw.slice(before[id].length).split("\n").slice(0, -1);
    assert.equal(added.length, 25, `job ${id}: ${added.length} new lines`);
    for (const line of added) assert.equal(JSON.parse(line).session, h8(s.id), `job ${id}: ${line}`);
  }
});

test("AC13: calls above a price tier are summed apart", () => {
  const tier = { input: 0.5, cache_write_5m: 0.625, cache_write_1h: 1, cache_read: 0.05, output: 2.5 };
  const prices = JSON.stringify({
    fetched: "2026-12-13",
    models: {
      [OPUS]: { input: 4, cache_write_5m: 5, cache_write_1h: 8, cache_read: 0.2, output: 20 },
      [HAIKU]: { input: 0.1, cache_write_5m: 0.125, cache_write_1h: 0.2, cache_read: 0.01, output: 0.5, above: { 100000: tier } },
    },
  });
  // Prompt sizes: 110,000, exactly 100,000 (not larger), and 100,010.
  const big = { input: 90_000, output: 500, cache_read: 20_000, w5: 0, w1h: 0 };
  const edge = { input: 1_000, output: 50, cache_read: 99_000, w5: 0, w1h: 0 };
  const mid = { input: 10, output: 5, cache_read: 99_000, w5: 900, w1h: 100 };
  const opusBig = { input: 200_000, output: 10, cache_read: 0, w5: 0, w1h: 0 };

  const root = repo();
  job(root, 7, { prices });
  const p = projects();
  const s = session(p, "sess-ac13");
  mustClaim(root, 7, s.id);
  const t = Date.now();
  append(s.transcript, call("m-big", HAIKU, big, t) + call("m-edge", HAIKU, edge, t) + call("m-mid", HAIKU, mid, t) + call("m-opus", OPUS, opusBig, t));
  hook(root, stopIn(s, root));
  const stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.deepEqual(stop.tokens, {
    [HAIKU]: { ...tok(big, edge, mid), above: { 100000: tok(big, mid) } },
    [OPUS]: tok(opusBig),
  });

  hook(root, startIn(s, root, "agenttier"));
  append(agentFile(p, s.id, "agenttier"), call("m-agent-big", HAIKU, big, Date.now()) + call("m-agent-edge", HAIKU, edge, Date.now()));
  hook(root, agentStopIn(s, root, "agenttier"));
  const agentStop = last(logLines(root, 7));
  assert.equal(agentStop.event, "agent-stop");
  assert.deepEqual(agentStop.tokens, { [HAIKU]: { ...tok(big, edge), above: { 100000: tok(big) } } });

  // No usable prices: no `above`, and the line is still appended.
  const cases = [
    ["none", 8],
    [undefined, 9],
    ['{"fetched":"2026-12-13","models":{', 10],
  ];
  for (const [value, id] of cases) {
    job(root, id, { prices: value });
    const other = session(p, `sess-ac13-${id}`);
    mustClaim(root, id, other.id);
    append(other.transcript, call(`m-${id}`, HAIKU, big, Date.now()));
    hook(root, stopIn(other, root));
    const l = last(logLines(root, id));
    assert.equal(l.event, "stop", `prices ${value}`);
    assert.deepEqual(l.tokens, { [HAIKU]: tok(big) }, `prices ${value}`);
  }
});

const CANARY = "ZZCANARY7f3e";
// What the checks look for: the canary's start, which no hash holds and which an error message that cuts a quote short still shows.
const MARK = CANARY.slice(0, 8);

// A transcript line of an assistant call with tool use, every text field holding the canary.
function canaryCall(id, model, u, at) {
  return (
    JSON.stringify({
      type: "assistant",
      timestamp: new Date(at).toISOString(),
      cwd: `/tmp/${CANARY}`,
      gitBranch: CANARY,
      message: {
        id,
        type: "message",
        role: "assistant",
        model,
        content: [
          { type: "text", text: `reply ${CANARY}` },
          { type: "thinking", thinking: CANARY },
          { type: "tool_use", id: `tu_${CANARY}`, name: "Bash", input: { command: `echo ${CANARY}` } },
        ],
        usage: u,
      },
    }) + "\n"
  );
}

function canaryToolResult(promptId, at) {
  return (
    JSON.stringify({
      type: "user",
      timestamp: new Date(at).toISOString(),
      promptId,
      message: { role: "user", content: [{ type: "tool_result", tool_use_id: `tu_${CANARY}`, content: `output ${CANARY}` }] },
      toolUseResult: { stdout: CANARY, stderr: CANARY },
    }) + "\n"
  );
}

test("AC15: no canary text reaches any file or output in any fault", async () => {
  const faults = ["none", "input not valid JSON", "transcript missing", "a transcript line not valid JSON", "usage fields not numbers", "state.md unreadable"];
  const numbers = { input_tokens: 10, output_tokens: 20, cache_read_input_tokens: 30, cache_creation_input_tokens: 0 };
  const words = { input_tokens: CANARY, output_tokens: `${CANARY} 2`, cache_read_input_tokens: [CANARY], cache_creation_input_tokens: { x: CANARY } };
  const safeAgent = "agentsafe1";
  const longTypeAgent = "agentsafe2";
  const pathAgent = `../${CANARY}/x`;

  for (const fault of faults) {
    const root = repo();
    job(root, 7);
    const p = tempDir(`claude ${CANARY} projects-`);
    const sid = `sess-${CANARY}-${faults.indexOf(fault)}`;
    const s = session(p, sid);
    mustClaim(root, 7, sid);
    const t = Date.now();
    const u = fault === "usage fields not numbers" ? words : numbers;
    const broken = fault === "a transcript line not valid JSON" ? `{"type":"assistant","message":{"id":"msg_${CANARY}","content":"${CANARY}\n` : "";

    const main =
      userLine(`pid-${CANARY}`, "human", t, `typed ${CANARY}`) +
      userLine("pid-odd", `origin ${CANARY}/x`, t) +
      canaryCall(`msg_${CANARY}`, OPUS, u, t) +
      broken +
      canaryToolResult(`pid-${CANARY}`, t) +
      canaryCall("msg-2", `claude ${CANARY}/x`, u, t) +
      canaryCall("msg-3", `m${"x".repeat(70)}`, u, t);
    // The agents start after these lines are written, so their calls are dated a minute ahead.
    const agentText = canaryCall(`msg_a_${CANARY}`, SONNET, u, t + 60_000) + broken + canaryToolResult(`pid-${CANARY}`, t + 60_000);
    if (fault !== "transcript missing") {
      append(s.transcript, main);
      for (const a of [safeAgent, longTypeAgent, pathAgent]) append(agentFile(p, sid, a), agentText);
    }
    if (fault === "state.md unreadable") chmodSync(statePath(root, 7), 0o000);

    const missing = join(p, `missing ${CANARY}.jsonl`);
    const extra = { cwd: join(root, CANARY), session_title: CANARY, [`extra_${CANARY}`]: { nested: CANARY }, permission_mode: CANARY, last_assistant_message: CANARY };
    const inputs = [
      startIn(s, root, safeAgent, `type ${CANARY}`),
      startIn(s, root, longTypeAgent, `${CANARY}${"t".repeat(60)}`),
      startIn(s, root, pathAgent, "general-purpose"),
      promptIn(s, root, `${CANARY} please`, `pid-${CANARY}`),
      stopIn(s, root),
      agentStopIn(s, root, safeAgent, `type ${CANARY}`),
      agentStopIn(s, root, longTypeAgent, `${CANARY}${"t".repeat(60)}`),
      agentStopIn(s, root, pathAgent, "general-purpose"),
    ].map((i) => {
      const o = { ...extra, ...i, cwd: extra.cwd };
      if (fault === "transcript missing") {
        o.transcript_path = missing;
        if (o.agent_transcript_path) o.agent_transcript_path = missing;
      }
      return o;
    });

    for (const input of inputs) {
      // Not valid JSON: cut short, and starting with the canary, which a parse error message quotes.
      const stdins =
        fault === "input not valid JSON"
          ? [
              `{"hook_event_name":"${input.hook_event_name}","session_id":"${sid}","prompt":"${CANARY}`,
              `${CANARY}{"hook_event_name":"${input.hook_event_name}","session_id":"${sid}"}`,
            ]
          : [JSON.stringify(input)];
      for (const stdin of stdins) {
        const linesBefore = rawLog(root, 7);
        const r = hook(root, stdin);
        const what = `${fault}, ${input.hook_event_name} ${input.agent_id ?? ""}`;
        assert.ok(!r.stdout.includes(MARK), `${what}: stdout holds the canary`);
        assert.ok(!r.stderr.includes(MARK), `${what}: stderr holds the canary`);
        for (const [path, body] of Object.entries(snapshot(stateDir(root)))) {
          assert.ok(!path.includes(MARK), `${what}: a file named with the canary, ${path}`);
          assert.ok(!body.includes(MARK), `${what}: ${path} holds the canary`);
        }
        if (input.agent_id === pathAgent) assert.equal(rawLog(root, 7), linesBefore, `${what}: an agent id that is a path logged`);
      }
    }

    if (fault === "none") {
      const lines = logLines(root, 7);
      const of = (event, agent) => lines.find((l) => l.event === event && l.agent === h8(agent));
      assert.equal(of("agent-start", safeAgent)?.agent_type, "other", "an agent type with spaces");
      assert.equal(of("agent-start", longTypeAgent)?.agent_type, "other", "an agent type over 64 characters");
      assert.equal(of("agent-stop", safeAgent)?.agent_type, "other");
      assert.deepEqual(of("agent-stop", safeAgent)?.tokens, { [SONNET]: { input: 10, output: 20, cache_read: 30, cache_write_5m: 0, cache_write_1h: 0, calls: 1 } });
      const stop = lines.find((l) => l.event === "stop");
      assert.deepEqual(Object.keys(stop?.tokens ?? {}).sort(), [OPUS, "unknown"], "an unsafe model name is written as unknown");
      assert.equal(stop.tokens.unknown.calls, 2);
      assert.deepEqual(stop.origins, { [h16(`pid-${CANARY}`)]: "human", [h16("pid-odd")]: "other" });
      assert.equal(lines.find((l) => l.event === "prompt")?.prompt, h16(`pid-${CANARY}`));
    }
  }

  // An agent id that is not a name opens no file named by it. Each file such an id names, as given in
  // `agent_transcript_path` or as the hook would build it (`<project>/*/subagents/agent-<agent id>.jsonl`, with the
  // `../` resolved), is a FIFO. While the hook runs, the test opens each FIFO to write without blocking, which
  // succeeds only when a reader has it open, so a hook that opens one is seen, whether it reads it in sync or not.
  const root = repo();
  job(root, 7);
  const p = projects();
  const s = session(p, "sess-ac15-fifo");
  mustClaim(root, 7, s.id);
  const fifos = [agentFile(p, s.id, pathAgent), join(p, `escaped-${CANARY}.jsonl`)];
  for (const f of fifos) {
    mkdirSync(join(f, ".."), { recursive: true });
    const r = spawnSync("mkfifo", [f]);
    assert.equal(r.status, 0, `mkfifo ${f}: ${r.stderr}`);
  }
  for (const agentId of [pathAgent, `x/../../../escaped-${CANARY}`]) {
    for (const input of [startIn(s, root, agentId), agentStopIn(s, root, agentId)]) {
      const before = rawLog(root, 7);
      const what = `${input.hook_event_name} of ${agentId}`;
      const r = await hookWatchingFifos(root, input, fifos);
      assert.deepEqual(r.opened, [], `${what}: the hook opened a file named by the agent id`);
      assert.equal(r.status, 0, `${what}: ${r.out}`);
      assert.equal(rawLog(root, 7), before, `${what}: logged`);
    }
  }
});

// Runs the hook and, until it exits or 5 s pass, lists each FIFO of `fifos` it opened for reading.
async function hookWatchingFifos(root, input, fifos) {
  const child = spawn(process.execPath, [HOOK], { env: baseEnv({ CLAUDE_PROJECT_DIR: root }) });
  let out = "";
  child.stdout.on("data", (d) => (out += d));
  child.stderr.on("data", (d) => (out += d));
  child.stdin.on("error", () => {});
  let status;
  const exited = new Promise((done) => child.on("close", (code) => done((status = code))));
  child.stdin.end(JSON.stringify(input));
  const opened = new Set();
  const deadline = Date.now() + 5_000;
  while (status === undefined && Date.now() < deadline) {
    for (const f of fifos) {
      try {
        // Closing the writer gives a blocked reader its end of file, so the hook goes on.
        closeSync(openSync(f, constants.O_WRONLY | constants.O_NONBLOCK));
        opened.add(f);
      } catch {
        // ENXIO: no reader has it open.
      }
    }
    await new Promise((done) => setTimeout(done, 5));
  }
  if (status === undefined) child.kill("SIGKILL");
  await exited;
  return { status, out, opened: [...opened] };
}

// Claude Code transcript lines of about 1 KB each, to `bytes` in all; returns the number of calls written.
function bigTranscript(path, bytes, at, prefix) {
  const lines = [];
  let size = 0;
  for (let i = 0; size < bytes; i++) {
    const line =
      JSON.stringify({
        type: "assistant",
        timestamp: new Date(at).toISOString(),
        message: {
          id: `msg_${prefix}_${i}`,
          model: OPUS,
          content: [{ type: "text", text: "x".repeat(800) }],
          usage: { input_tokens: 1, output_tokens: 1, cache_read_input_tokens: 1, cache_creation_input_tokens: 0 },
        },
      }) + "\n";
    lines.push(line);
    size += line.length;
  }
  append(path, lines.join(""));
  return lines.length;
}

test("AC16: every hook fault exits 0 in silence within 5 s", () => {
  const events = (s, root, agent) => [promptIn(s, root, "go on", "p-1"), stopIn(s, root), startIn(s, root, agent), agentStopIn(s, root, agent)];
  const quiet = (r, what, ms) => {
    assert.equal(r.status, 0, `${what}: exit ${r.status} ${r.out}`);
    assert.equal(r.stdout, "", `${what}: stdout`);
    assert.equal(r.stderr, "", `${what}: stderr`);
    assert.ok(r.ms < ms, `${what}: took ${r.ms} ms`);
  };
  const claimed = (label) => {
    const root = repo();
    job(root, 7);
    const p = projects();
    const s = session(p, `sess-ac16-${label}`);
    const agent = `agent${label.replace(/[^a-z0-9]/g, "")}`;
    mustClaim(root, 7, s.id);
    hook(root, startIn(s, root, agent));
    append(s.transcript, call("m-1", OPUS, 1, Date.now()));
    append(agentFile(p, s.id, agent), call("m-a1", OPUS, 2, Date.now()));
    return { root, p, s, agent };
  };

  for (const fault of ["input not valid JSON", "empty input", "node not on the path", "factory/state read-only", "lock held", "50 MB transcript"]) {
    const c = claimed(fault);
    let env = {};
    if (fault === "node not on the path") {
      env = { PATH: "/usr/bin:/bin:/usr/sbin:/sbin" };
      for (const dir of env.PATH.split(":")) assert.ok(!existsSync(join(dir, "node")), `${dir}/node exists`);
    }
    if (fault === "factory/state read-only") spawnSync("chmod", ["-R", "a-w", stateDir(c.root)]);
    if (fault === "lock held") {
      mkdirSync(join(stateDir(c.root), "sessions", h8(c.s.id), "lock"), { recursive: true });
      mkdirSync(join(stateDir(c.root), "agents", `${h16(c.agent)}.lock`), { recursive: true });
    }
    if (fault === "50 MB transcript") {
      bigTranscript(c.s.transcript, 50e6, Date.now(), "main");
      bigTranscript(agentFile(c.p, c.s.id, c.agent), 50e6, Date.now(), "agent");
    }
    try {
      for (const input of events(c.s, c.root, c.agent)) {
        const stdin = fault === "input not valid JSON" ? `{"hook_event_name":"${input.hook_event_name}",` : fault === "empty input" ? "" : input;
        quiet(wrapper(c.root, stdin, env), `${fault}, ${input.hook_event_name}`, 5000);
      }
    } finally {
      spawnSync("chmod", ["-R", "u+w", stateDir(c.root)]);
    }
  }

  // No fault: within 1 s with no claim, and with a claim and a 1 MB transcript.
  const bare = repo();
  job(bare, 7);
  const u = session(projects(), "sess-ac16-unclaimed");
  append(u.transcript, call("m-u", OPUS, 1, Date.now()));
  for (const input of events(u, bare, "agentunclaimed")) quiet(wrapper(bare, input), `no claim, ${input.hook_event_name}`, 1000);

  const one = claimed("one mb");
  bigTranscript(one.s.transcript, 1e6, Date.now(), "one");
  bigTranscript(agentFile(one.p, one.s.id, one.agent), 1e6, Date.now(), "onea");
  for (const input of events(one.s, one.root, one.agent)) quiet(wrapper(one.root, input), `1 MB, ${input.hook_event_name}`, 1000);

  // A first Stop over a 20 MB main transcript, and an agent stop over 10 MB of agent files, append their lines within 2 s.
  const big = claimed("twenty mb");
  const calls = bigTranscript(big.s.transcript, 20e6, Date.now(), "twenty");
  let n = count(big.root, 7);
  let r = wrapper(big.root, stopIn(big.s, big.root));
  quiet(r, "20 MB first Stop", 2000);
  let added = newLines(big.root, 7, n);
  assert.equal(added.length, 1);
  assert.equal(added[0].event, "stop");
  assert.equal(added[0].tokens[OPUS]?.calls, calls + 1, "the stop line counts the whole 20 MB transcript");

  const after = session(big.p, "sess-ac16-twenty-after-clear");
  const agentCalls = bigTranscript(agentFile(big.p, big.s.id, big.agent), 6e6, Date.now(), "tena") + bigTranscript(agentFile(big.p, after.id, big.agent), 4e6, Date.now(), "tenb");
  n = count(big.root, 7);
  r = wrapper(big.root, agentStopIn(after, big.root, big.agent));
  quiet(r, "10 MB agent stop", 2000);
  added = newLines(big.root, 7, n);
  assert.equal(added.length, 1);
  assert.equal(added[0].event, "agent-stop");
  assert.equal(added[0].tokens[OPUS]?.calls, agentCalls + 1, "the agent-stop line counts all 10 MB of the agent's files");
});
