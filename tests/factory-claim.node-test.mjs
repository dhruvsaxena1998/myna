// Run with `pnpm test:unit`. Tests scripts/factory-claim.mjs, `pnpm factory:claim <id>`, and how the hooks follow a claim (factory job 545).
import assert from "node:assert/strict";
import { chmodSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import {
  OPUS,
  REPO,
  agentFile,
  agentStopIn,
  allLogs,
  append,
  call,
  claim,
  claimAsync,
  cleanup,
  h8,
  hook,
  job,
  jobDir,
  last,
  logLines,
  logPath,
  mustClaim,
  outLines,
  promptIn,
  rawLog,
  repo,
  session,
  sleep,
  snapshot,
  startIn,
  stateDir,
  stopIn,
  tempDir,
  tok,
  worktree,
} from "./factory-log-fixtures.mjs";

test.after(cleanup);

const stops = (lines) => lines.filter((l) => l.event === "stop");

test("AC1: a claim from a worktree maps the session to the job in the main checkout and logs one claim line", () => {
  const root = repo();
  job(root, 7, { stage: "build", waiting: "null" });
  const wt = worktree(root);
  const sid = "0b9e7c52-session-one";
  const before = Date.now();
  const r = claim(wt, 7, sid);
  const after = Date.now();
  assert.equal(r.status, 0, r.out);

  const raw = readFileSync(logPath(root, 7), "utf8");
  assert.ok(raw.endsWith("\n"), raw);
  const lines = raw.split("\n").filter(Boolean);
  assert.equal(lines.length, 1, raw);
  const time = JSON.parse(lines[0]).time;
  assert.ok(Number.isInteger(time) && time >= before && time <= after, `time ${time} not in [${before}, ${after}]`);
  assert.equal(lines[0], JSON.stringify({ v: 1, time, event: "claim", session: h8(sid), stage: "build", waiting: null }));

  assert.equal(readFileSync(join(jobDir(root, 7), "session"), "utf8").trim(), h8(sid));
  assert.ok(existsSync(join(stateDir(root), "sessions", h8(sid), "claim")), "no session claim file");
  assert.ok(!existsSync(join(wt, "factory")), "the claim wrote under the worktree");
  for (const [path, body] of Object.entries(snapshot(stateDir(root)))) assert.ok(!body.includes(sid), `${path} holds the full session id`);

  const pkg = JSON.parse(readFileSync(join(REPO, "package.json"), "utf8"));
  assert.equal(pkg.scripts["factory:claim"], "node scripts/factory-claim.mjs");
});

test("AC2: claiming twice is safe and a claim of another job moves the session", () => {
  const root = repo();
  job(root, 7);
  job(root, 8);
  const s = session(tempDir("claude projects-"), "sess-ac2");

  // A call of the session before it worked on any job never counts.
  append(s.transcript, call("m-before", OPUS, 1, Date.now() - 60_000));
  mustClaim(root, 7, s.id);
  append(s.transcript, call("m-between", OPUS, 10, Date.now()));
  sleep(5);
  mustClaim(root, 7, s.id);
  assert.equal(logLines(root, 7).filter((l) => l.event === "claim").length, 2, "a second claim of the same job appends a second claim line");
  hook(root, stopIn(s, root));
  let stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.deepEqual(stop.tokens, { [OPUS]: tok(10) }, "the call between two claims of the same job counts");

  // A claim of job 8 moves the session: the call of job 7 no stop counted goes to no log.
  append(s.transcript, call("m-a1", OPUS, 100, Date.now()));
  sleep(5);
  const sevenBefore = rawLog(root, 7);
  mustClaim(root, 8, s.id);
  append(s.transcript, call("m-b1", OPUS, 1000, Date.now()));
  hook(root, stopIn(s, root));
  stop = last(logLines(root, 8));
  assert.equal(stop.event, "stop");
  assert.deepEqual(stop.tokens, { [OPUS]: tok(1000) });
  append(s.transcript, call("m-b2", OPUS, 10000, Date.now()));
  hook(root, stopIn(s, root));
  assert.deepEqual(last(logLines(root, 8)).tokens, { [OPUS]: tok(10000) }, "no later stop counts the call made before the move");
  assert.equal(rawLog(root, 7), sevenBefore, "job 7's log gets no line after the session moved to job 8");

  // A session whose claim a failed claim removed starts afresh on its next claim of the job.
  mustClaim(root, 7, s.id);
  append(s.transcript, call("m-x1", OPUS, 3, Date.now()));
  sleep(5);
  assert.equal(claim(root, 999, s.id).status, 1);
  sleep(5);
  mustClaim(root, 7, s.id);
  append(s.transcript, call("m-y1", OPUS, 30, Date.now()));
  hook(root, stopIn(s, root));
  stop = last(logLines(root, 7));
  assert.equal(stop.event, "stop");
  assert.deepEqual(stop.tokens, { [OPUS]: tok(30) }, "after a removed claim, only calls from the new claim count");

  // A session whose job's `session` file is missing or unreadable doesn't hold the job, though its own claim names it:
  // its next claim of the job starts it afresh, so a call dated before that claim never counts.
  for (const [n, fault] of [[1, "missing"], [2, "unreadable"]]) {
    mustClaim(root, 7, s.id);
    hook(root, stopIn(s, root));
    append(s.transcript, call(`m-${fault}-gap`, OPUS, 4 * n, Date.now()));
    sleep(5);
    const file = join(jobDir(root, 7), "session");
    if (fault === "missing") rmSync(file);
    else chmodSync(file, 0o000);
    try {
      mustClaim(root, 7, s.id);
    } finally {
      if (existsSync(file)) chmodSync(file, 0o644);
    }
    assert.equal(readFileSync(file, "utf8").trim(), h8(s.id), `${fault}: the claim wrote the job's session file`);
    append(s.transcript, call(`m-${fault}-new`, OPUS, 50 * n, Date.now()));
    hook(root, stopIn(s, root));
    stop = last(logLines(root, 7));
    assert.equal(stop.event, "stop", fault);
    assert.deepEqual(stop.tokens, { [OPUS]: tok(50 * n) }, `after a ${fault} session file, only calls from the new claim count`);
  }
});

test("AC3: a claim of a missing, finished or unsafe job writes nothing and clears the session", () => {
  const root = repo();
  job(root, 8);
  job(root, 10, { stage: undefined });
  job(root, 11, { stage: "done" });
  job(root, 12, { stage: "abandoned" });
  job(root, 13, { stage: "shipping" });
  const s = session(tempDir("claude projects-"), "sess-ac3");

  // Every stage of a running job can be claimed: only a stage outside these seven is refused.
  for (const [n, stage] of ["spec", "enrich", "proof", "tests", "build", "review", "pr"].entries()) {
    const id = 20 + n;
    job(root, id, { stage });
    const r = claim(root, id, s.id);
    assert.equal(r.status, 0, `claim at ${stage}: ${r.out}`);
    const lines = logLines(root, id);
    assert.deepEqual(lines.map((l) => [l.event, l.stage]), [["claim", stage]], `claim at ${stage} logs one claim line`);
  }

  const refused = ["9", "10", "11", "12", "13", "7a", "../8", "8/../8"];
  for (const id of refused) {
    mustClaim(root, 8, s.id);
    const logs = allLogs(root);
    const r = claim(root, id, s.id);
    assert.equal(r.status, 1, `claim of ${id}: ${r.out}`);
    assert.equal(outLines(r).length, 1, `claim of ${id} prints one line: ${r.out}`);
    assert.deepEqual(allLogs(root), logs, `claim of ${id} wrote a log line`);
    hook(root, stopIn(s, root));
    hook(root, promptIn(s, root, "go on", `p-${id}`));
    assert.deepEqual(allLogs(root), logs, `after a refused claim of ${id}, the session's earlier claim still logs`);
  }

  // The job's folder is read-only, so the claim line can't be appended.
  job(root, 7);
  mustClaim(root, 8, s.id);
  chmodSync(jobDir(root, 7), 0o555);
  try {
    const logs = allLogs(root);
    const r = claim(root, 7, s.id);
    assert.equal(r.status, 1, r.out);
    assert.equal(outLines(r).length, 1, r.out);
    hook(root, stopIn(s, root));
    assert.deepEqual(allLogs(root), logs, "a claim whose append failed left the earlier claim in place");
  } finally {
    chmodSync(jobDir(root, 7), 0o755);
  }

  // A folder in place of the job's `session` file: the session stays unclaimed.
  job(root, 14);
  mkdirSync(join(jobDir(root, 14), "session", "x"), { recursive: true });
  mustClaim(root, 8, s.id);
  let r = claim(root, 14, s.id);
  assert.equal(r.status, 1, r.out);
  assert.equal(outLines(r).length, 1, r.out);
  let logs = allLogs(root);
  hook(root, stopIn(s, root));
  hook(root, promptIn(s, root, "go on", "p-14"));
  hook(root, startIn(s, root, "agentnew14"));
  assert.deepEqual(allLogs(root), logs, "a session whose claim couldn't write the job's session file logged");

  // A folder in place of the session's claim file.
  const t = session(s.project, "sess-ac3-other");
  job(root, 15);
  mkdirSync(join(stateDir(root), "sessions", h8(t.id), "claim", "x"), { recursive: true });
  r = claim(root, 15, t.id);
  assert.equal(r.status, 1, r.out);
  assert.equal(outLines(r).length, 1, r.out);
  logs = allLogs(root);
  hook(root, stopIn(t, root));
  hook(root, promptIn(t, root, "go on", "p-15"));
  hook(root, startIn(t, root, "agentnew15"));
  assert.deepEqual(allLogs(root), logs, "a session whose claim file couldn't be written logged");

  // No session id.
  const before = snapshot(stateDir(root));
  r = claim(root, 8, undefined);
  assert.equal(r.status, 1, r.out);
  assert.equal(outLines(r).length, 1, r.out);
  assert.deepEqual(snapshot(stateDir(root)), before, "a claim with no session id wrote something");
});

test("AC24: a claim takes the job from every other session", async () => {
  const root = repo();
  job(root, 7);
  const p = tempDir("claude projects-");
  const s1 = session(p, "sess-ac24-one");
  const s2 = session(p, "sess-ac24-two");

  mustClaim(root, 7, s1.id);
  hook(root, startIn(s1, root, "agentold1"));
  mustClaim(root, 7, s2.id);
  assert.equal(readFileSync(join(jobDir(root, 7), "session"), "utf8").trim(), h8(s2.id));

  let before = rawLog(root, 7);
  hook(root, stopIn(s1, root));
  hook(root, promptIn(s1, root, "go on", "p-s1"));
  hook(root, startIn(s1, root, "agentnew1"));
  assert.equal(rawLog(root, 7), before, "the session that lost the job still logs");
  assert.deepEqual(allLogs(root), { 7: before });

  // S2's Stop, UserPromptSubmit and a new agent's start go to job 7's log.
  hook(root, stopIn(s2, root));
  assert.deepEqual([last(logLines(root, 7)).event, last(logLines(root, 7)).session], ["stop", h8(s2.id)]);
  hook(root, promptIn(s2, root, "go on", "p-s2"));
  assert.deepEqual([last(logLines(root, 7)).event, last(logLines(root, 7)).session], ["prompt", h8(s2.id)], "S2's prompt went to no log");
  hook(root, startIn(s2, root, "agentnew2"));
  assert.deepEqual([last(logLines(root, 7)).event, last(logLines(root, 7)).agent], ["agent-start", h8("agentnew2")], "S2's new agent went to no log");
  assert.deepEqual(Object.keys(allLogs(root)), ["7"]);

  // An agent S1 started under job 7 before S2's claim still reaches job 7's log.
  append(agentFile(p, s1.id, "agentold1"), call("m-old1", OPUS, 7, Date.now()));
  hook(root, agentStopIn(s1, root, "agentold1"));
  hook(root, startIn(s1, root, "agentold1"));
  const agentLines = logLines(root, 7).filter((l) => l.agent === h8("agentold1"));
  assert.deepEqual(agentLines.map((l) => l.event), ["agent-start", "agent-stop", "agent-start"]);

  // S1 takes the job back and counts only calls from its new claim.
  append(s1.transcript, call("m-s1-gap", OPUS, 2, Date.now()));
  sleep(5);
  mustClaim(root, 7, s1.id);
  append(s1.transcript, call("m-s1-back", OPUS, 20, Date.now()));
  hook(root, stopIn(s1, root));
  let stop = last(logLines(root, 7));
  assert.deepEqual([stop.event, stop.session], ["stop", h8(s1.id)]);
  assert.deepEqual(stop.tokens, { [OPUS]: tok(20) });
  before = rawLog(root, 7);
  hook(root, stopIn(s2, root));
  assert.equal(rawLog(root, 7), before, "S2 still logs after S1 took the job back");

  // Two claims at once leave exactly one session logging.
  for (let i = 0; i < 5; i++) {
    const id = 20 + i;
    job(root, id);
    const [a, b] = await Promise.all([claimAsync(root, id, s1.id), claimAsync(root, id, s2.id)]);
    assert.equal(a.status, 0, a.out);
    assert.equal(b.status, 0, b.out);
    const n = logLines(root, id).length;
    hook(root, stopIn(s1, root));
    hook(root, stopIn(s2, root));
    const added = logLines(root, id).slice(n);
    assert.equal(added.length, 1, `round ${i}: ${JSON.stringify(added)}`);
    assert.equal(added[0].session, readFileSync(join(jobDir(root, id), "session"), "utf8").trim());
  }

  // A missing or unreadable `session` file: no line from Stop, UserPromptSubmit or a new agent's start,
  // while an agent that started under the job before still gets its lines.
  for (const fault of ["missing", "unreadable"]) {
    const s = session(p, `sess-ac24-${fault}`);
    const agent = `agent${fault}`;
    mustClaim(root, 7, s.id);
    hook(root, startIn(s, root, agent));
    const file = join(jobDir(root, 7), "session");
    if (fault === "missing") rmSync(file);
    else chmodSync(file, 0o000);
    try {
      before = rawLog(root, 7);
      hook(root, stopIn(s, root));
      hook(root, promptIn(s, root, "go on", `p-${fault}`));
      hook(root, startIn(s, root, `${agent}new`));
      assert.equal(rawLog(root, 7), before, `a ${fault} session file still let the session log`);
      append(agentFile(p, s.id, agent), call(`m-${fault}`, OPUS, 5, Date.now()));
      hook(root, agentStopIn(s, root, agent));
      hook(root, startIn(s, root, agent));
      const added = logLines(root, 7).slice(before.split("\n").filter(Boolean).length);
      assert.deepEqual(added.map((l) => [l.event, l.agent]), [["agent-stop", h8(agent)], ["agent-start", h8(agent)]], fault);
    } finally {
      if (fault === "unreadable") chmodSync(file, 0o644);
    }
  }
});
