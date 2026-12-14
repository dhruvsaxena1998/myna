// Run with `pnpm test:unit`. Tests scripts/factory-ledger.mjs, `pnpm factory:ledger <id>`: a factory job's ledger from its
// step commits, its job log and its pack (factory job 547). Each test builds a temporary main checkout with a bare
// `origin`, a linked worktree for the job, a job log and a state.md, and fixes the run time with FACTORY_LEDGER_NOW.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { HAIKU, OPUS, REPO, SONNET, baseEnv, cleanup, h16, h8, outLines, runAsync, snapshot, tempDir } from "./factory-log-fixtures.mjs";

test.after(cleanup);

const LEDGER = join(REPO, "scripts/factory-ledger.mjs");
const ID = 547;
const SLUG = "slice-2-the-ledger";
const STAGES = ["spec", "enrich", "proof", "tests", "build", "review", "pr"];
const REASONS = ["questions", "tests", "spec-change", "high-risk-start", "verify", "permission", "approve", "rounds-exhausted", "apply", "none"];
const LOG_KEYS = ["owner_wait", "machine_minutes", "tokens", "cost"];
const KEYS = ["v", "id", "computed", "started", "head", "prices", "partial", "minutes", "stages", "owner_wait", "tokens", "cost", "counts", "size"];
const FIELDS = ["input", "output", "cache_read", "cache_write_5m", "cache_write_1h", "calls"];

// Times on one day, 2026-12-10, in UTC.
const DAY = Date.UTC(2026, 11, 10);
const M = 60_000;
const at = (hm) => {
  const [h, m] = hm.split(":").map(Number);
  return DAY + (h * 60 + m) * M;
};

// Session hashes, as the log holds them.
const SA = h8("session-a");
const SB = h8("session-b");

const tk = (input, output, cache_read, cache_write_5m, cache_write_1h, calls) => ({ input, output, cache_read, cache_write_5m, cache_write_1h, calls });

// The job's pinned prices, in dollars per million tokens, as `pnpm factory:prices` writes them to state.md.
const PINNED = {
  fetched: "2026-12-01",
  models: {
    [OPUS]: { input: 4, cache_write_5m: 5, cache_write_1h: 8, cache_read: 0.2, output: 20 },
    [SONNET]: { input: 2, cache_write_5m: 2.5, cache_write_1h: 4, cache_read: 0.1, output: 10 },
  },
};
const PRICES = JSON.stringify(PINNED);

// ---------------------------------------------------------------------------------------------------------------------
// The temporary repositories.

// The environment of a git command the test runs: no GIT_* of the caller, no user or system config, a fixed identity.
function gitEnv(extra = {}) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
  return {
    ...env,
    GIT_CONFIG_GLOBAL: "/dev/null",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_AUTHOR_NAME: "t",
    GIT_AUTHOR_EMAIL: "t@t",
    GIT_COMMITTER_NAME: "t",
    GIT_COMMITTER_EMAIL: "t@t",
    ...extra,
  };
}

// A git command in `dir`. `date` sets the author and committer dates (ms); without it git uses the real time.
function git(dir, args, { date, env = {} } = {}) {
  const e = gitEnv(env);
  if (date !== undefined) {
    const d = `@${Math.floor(date / 1000)} +0000`;
    e.GIT_AUTHOR_DATE = d;
    e.GIT_COMMITTER_DATE = d;
  }
  return execFileSync("git", ["-C", dir, ...args], { env: e, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}

const statePath = (env, id = env.id) => join(env.root, "factory/state", String(id), "state.md");
const logPath = (env, id = env.id) => join(env.root, "factory/state", String(id), "log.jsonl");
const jobState = (env) => join(env.root, "factory/state", String(env.id));
const ledgerPath = (env) => join(env.pack, "ledger.md");

// Writes the job's state.md in the main checkout. `prices` null leaves the `prices` line out.
function writeState(env, { prices = PRICES, title = "Slice 2: the ledger" } = {}) {
  mkdirSync(jobState(env), { recursive: true });
  const lines = ["---", `id: ${env.id}`, `slug: ${env.slug}`, `title: ${title}`, "stage: pr", "waiting: null", "risk: low", `worktree: ${env.wt}`, `branch: ${env.branch}`];
  if (prices !== null) lines.push(`prices: ${prices}`);
  lines.push("---", "");
  writeFileSync(statePath(env), lines.join("\n"));
}

// A main checkout with a bare `origin`, `origin/main` one commit long (or holding `base` files), the job's state.md and
// a linked worktree on the job branch, cut from `origin/main`, with an empty pack folder.
function setup({ id = ID, slug = SLUG, prices = PRICES, base = {}, title } = {}) {
  const dir = tempDir("factory ledger-");
  const origin = join(dir, "origin.git");
  const root = join(dir, "main checkout");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", origin], { env: gitEnv(), stdio: "ignore" });
  mkdirSync(root);
  git(root, ["init", "-q", "-b", "main"]);
  writeFileSync(join(root, "README.md"), "base\n");
  writeFileSync(join(root, ".gitignore"), "factory/state/\n");
  for (const [name, text] of Object.entries(base)) {
    mkdirSync(join(root, name, ".."), { recursive: true });
    writeFileSync(join(root, name), text);
  }
  git(root, ["add", "-A"]);
  git(root, ["commit", "-q", "-m", "base"], { date: DAY - 86_400_000 });
  git(root, ["remote", "add", "origin", origin]);
  git(root, ["push", "-q", "origin", "main"]);
  git(root, ["fetch", "-q", "origin"]);
  const wt = join(dir, "job tree");
  const branch = `factory/${id}-${slug}`;
  git(root, ["worktree", "add", "-q", "-b", branch, wt, "origin/main"]);
  const pack = join(wt, "docs/factory", `${id}-${slug}`);
  mkdirSync(pack, { recursive: true });
  const env = { dir, origin, root, wt, pack, id, slug, branch };
  writeState(env, { prices, title });
  return env;
}

// A step commit: a pack file changes, with a `Factory-Stage: <stage>` trailer when `stage` is not null.
function stepCommit(env, stage, time, { env: gitExtra, subject = `factory ${env.id}: step` } = {}) {
  appendFileSync(join(env.pack, "progress.md"), `${stage} ${time}\n`);
  git(env.wt, ["add", "-A", "docs/factory"]);
  const args = ["commit", "-q", "-m", subject];
  if (stage !== null) args.push("--trailer", `Factory-Stage: ${stage}`);
  git(env.wt, args, { date: time, env: gitExtra });
}

// A builder commit: a file outside the pack changes, with no trailer.
function codeCommit(env, time, { file = "src/code.txt", env: gitExtra, subject = "build: code" } = {}) {
  mkdirSync(join(env.wt, file, ".."), { recursive: true });
  appendFileSync(join(env.wt, file), `line ${time}\n`);
  git(env.wt, ["add", "-A", "--", file]);
  git(env.wt, ["commit", "-q", "-m", subject], { date: time, env: gitExtra });
}

function writePack(env, files) {
  for (const [name, text] of Object.entries(files)) writeFileSync(join(env.pack, name), text);
}

// The branch of AC1: step commits at spec 10:00 and 10:30, enrich 11:00, build 12:00, review 12:40, build 13:00 and
// pr 13:30, and two builder commits at 12:10 and 12:20.
function ac1Branch(env) {
  stepCommit(env, "spec", at("10:00"));
  stepCommit(env, "spec", at("10:30"));
  stepCommit(env, "enrich", at("11:00"));
  stepCommit(env, "build", at("12:00"));
  codeCommit(env, at("12:10"));
  codeCommit(env, at("12:20"));
  stepCommit(env, "review", at("12:40"));
  stepCommit(env, "build", at("13:00"));
  stepCommit(env, "pr", at("13:30"));
}
const AC1_MINUTES = { spec: 60, enrich: 60, proof: 0, tests: 0, build: 70, review: 20, pr: 30 };

// ---------------------------------------------------------------------------------------------------------------------
// Job log lines.

let promptCount = 0;
const line = (time, event, fields = {}) => ({ v: 1, time, event, session: SA, stage: "build", waiting: null, ...fields });
const claimL = (hm, f = {}) => line(at(hm), "claim", f);
const stopL = (hm, f = {}) => line(at(hm), "stop", f);
const promptL = (hm, owner, f = {}) => line(at(hm), "prompt", { owner, prompt: h16(`prompt-${hm}-${promptCount++}`), ...f });
const startL = (hm, agent, f = {}) => line(at(hm), "agent-start", { agent: h8(agent), agent_type: "factory-builder", ...f });
const agentStopL = (hm, agent, f = {}) => line(at(hm), "agent-stop", { agent: h8(agent), agent_type: "factory-builder", ...f });

// Writes a job log: objects as JSON lines, strings as they are, each with a newline after it.
function writeLog(env, lines, id = env.id) {
  mkdirSync(join(env.root, "factory/state", String(id)), { recursive: true });
  writeFileSync(logPath(env, id), lines.map((l) => (typeof l === "string" ? l : JSON.stringify(l)) + "\n").join(""));
}

// ---------------------------------------------------------------------------------------------------------------------
// Runs and the ledger.

// The environment of a run: no CLAUDE_*, FACTORY_* or GIT_* of the session that runs the tests.
function runEnv(extra = {}) {
  const env = Object.fromEntries(Object.entries(baseEnv()).filter(([k]) => !k.startsWith("GIT_")));
  return { ...env, ...extra };
}

// `node scripts/factory-ledger.mjs <id>` from the worktree, at the run time `now`. `path` goes first on PATH.
function run(env, now, { cwd = env.wt, id = env.id, extra = {}, path } = {}) {
  const e = runEnv({ FACTORY_LEDGER_NOW: String(now), ...extra });
  if (path) e.PATH = `${path}:${e.PATH}`;
  const t = Date.now();
  const r = spawnSync(process.execPath, [LEDGER, String(id)], { cwd, env: e, encoding: "utf8", timeout: 60_000 });
  return { status: r.status, signal: r.signal, stdout: r.stdout ?? "", stderr: r.stderr ?? "", out: `${r.stdout ?? ""}${r.stderr ?? ""}`, ms: Date.now() - t };
}

function runAsyncLedger(env, now) {
  return runAsync(process.execPath, [LEDGER, String(env.id)], { cwd: env.wt, env: runEnv({ FACTORY_LEDGER_NOW: String(now) }) });
}

// A value of the YAML this test reads: an integer or decimal, JSON (a flow mapping, a quoted string, `[]`), a flow list
// of plain words, or a plain word. Anything else fails the test.
function yamlValue(raw) {
  const v = raw.trim();
  if (/^-?\d+(\.\d+)?$/.test(v)) return Number(v);
  try {
    return JSON.parse(v);
  } catch {}
  const flow = /^\[([A-Za-z0-9_, -]*)\]$/.exec(v);
  if (flow) return flow[1].trim() === "" ? [] : flow[1].split(",").map((s) => s.trim());
  if (/^[A-Za-z0-9_.:-]+$/.test(v)) return v;
  assert.fail(`a frontmatter value that is not YAML this test reads: ${v.slice(0, 80)}`);
}

function parseLedger(text) {
  const lines = text.split("\n");
  assert.equal(lines[0], "---", "ledger.md does not start with frontmatter");
  const close = lines.indexOf("---", 1);
  assert.ok(close > 0, "ledger.md has no closing ---");
  const fm = {};
  const keys = [];
  for (const l of lines.slice(1, close)) {
    const m = /^([a-z_]+): (.+)$/.exec(l);
    assert.ok(m, `a frontmatter line that is not a key: ${l.slice(0, 80)}`);
    assert.ok(!(m[1] in fm), `key ${m[1]} twice`);
    fm[m[1]] = yamlValue(m[2]);
    keys.push(m[1]);
  }
  return { fm, keys, fmLines: lines.slice(1, close), body: lines.slice(close + 1).join("\n") };
}

const readLedger = (env) => parseLedger(readFileSync(ledgerPath(env), "utf8"));

// Runs and returns the ledger's frontmatter; the run must exit 0.
function ledger(env, now, opts) {
  const r = run(env, now, opts);
  assert.equal(r.status, 0, `the run failed (${r.status}): ${r.out.slice(0, 600)}`);
  return readLedger(env).fm;
}

function near(actual, expected, tol, what) {
  assert.ok(typeof actual === "number" && Math.abs(actual - expected) <= tol, `${what}: ${actual}, expected ${expected}`);
}

// The minutes of the whole job, owner wait, machine time and unknown, each within rounding, and their sum.
function buckets(fm, { total, owner, machine, unknown }, what) {
  near(fm.minutes.total, total, 0.05, `${what}: whole job`);
  near(fm.minutes.owner_wait, owner, 0.05, `${what}: owner wait`);
  near(fm.minutes.machine, machine, 0.05, `${what}: machine time`);
  near(fm.minutes.unknown, unknown, 0.05, `${what}: unknown`);
}

function addsUp(fm, what) {
  const m = fm.minutes;
  near(m.owner_wait + m.machine + m.unknown, m.total, 0.2, `${what}: owner wait, machine time and unknown add up to the whole job`);
  const byReason = REASONS.reduce((s, k) => s + fm.owner_wait[k], 0);
  near(byReason, m.owner_wait, 0.6, `${what}: owner wait by reason adds up to the owner wait`);
  const byStage = STAGES.reduce((s, k) => s + fm.stages[k].owner_wait, 0);
  near(byStage, m.owner_wait, 0.4, `${what}: owner wait by stage adds up to the owner wait`);
}

const has = (fm, key) => fm.partial.includes(key);

function stageMinutes(fm, expected, what) {
  for (const s of STAGES) near(fm.stages[s].minutes, expected[s], 0.05, `${what}: ${s} minutes`);
}

// A `git` first on PATH that fails for `diff` (echoing its arguments to stderr, as git does) or sleeps for it, and passes
// every other command to the real git.
function fakeGit(mode) {
  const dir = tempDir("fake git-");
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const act = mode === "fail" ? `echo "fatal: cannot diff $*" >&2; exit 128` : "exec /bin/sleep 30";
  writeFileSync(join(dir, "git"), `#!/bin/sh\nfor a in "$@"; do\n  if [ "$a" = diff ]; then\n    ${act}\n  fi\ndone\nexec "${real}" "$@"\n`);
  chmodSync(join(dir, "git"), 0o755);
  return dir;
}

// ---------------------------------------------------------------------------------------------------------------------
// Stage minutes.

test("AC1: stage minutes come from the step commits' trailers and author dates", () => {
  const env = setup();
  ac1Branch(env);
  const fm = ledger(env, at("14:00"));
  stageMinutes(fm, AC1_MINUTES, "AC1");
  assert.ok(!has(fm, "stage_minutes"), `partial lists stage_minutes: ${fm.partial}`);
});

test("AC2: step commits without a trailer make the stage minutes partial", () => {
  const zero = Object.fromEntries(STAGES.map((s) => [s, 0]));
  const cases = {
    "the oldest commit has no trailer": (env) => {
      codeCommit(env, at("09:00"));
      stepCommit(env, "spec", at("10:00"));
      stepCommit(env, "build", at("11:00"));
    },
    "a pack-only commit with no trailer": (env) => {
      stepCommit(env, "spec", at("10:00"));
      stepCommit(env, null, at("10:20"));
      stepCommit(env, "build", at("11:00"));
    },
    "a trailer that names no stage": (env) => {
      stepCommit(env, "spec", at("10:00"));
      stepCommit(env, "deploy", at("10:20"));
      stepCommit(env, "build", at("11:00"));
    },
  };
  for (const [name, make] of Object.entries(cases)) {
    const env = setup();
    make(env);
    const fm = ledger(env, at("12:00"));
    stageMinutes(fm, { ...zero, spec: 60, build: 60 }, `AC2, ${name}`);
    assert.ok(has(fm, "stage_minutes"), `AC2, ${name}: partial does not list stage_minutes: ${fm.partial}`);
  }

  const env = setup();
  codeCommit(env, at("10:00"));
  stepCommit(env, null, at("11:00"));
  const fm = ledger(env, at("12:00"));
  stageMinutes(fm, zero, "AC2, no trailer commit");
  assert.ok(has(fm, "stage_minutes"), `AC2, no trailer commit: partial does not list stage_minutes: ${fm.partial}`);
});

test("AC3: a rebase onto a newer main leaves the stage minutes as they were", () => {
  const env = setup();
  ac1Branch(env);
  const before = ledger(env, at("14:00"));
  stageMinutes(before, AC1_MINUTES, "AC3, before the rebase");
  const head = git(env.wt, ["rev-parse", "HEAD"]);

  for (const [i, hm] of [[1, "13:45"], [2, "13:50"]]) {
    writeFileSync(join(env.root, `main-${i}.txt`), `main ${i}\n`);
    git(env.root, ["add", "-A", "--", `main-${i}.txt`]);
    git(env.root, ["commit", "-q", "-m", `main ${i}`], { date: at(hm) });
  }
  git(env.root, ["push", "-q", "origin", "main"]);
  git(env.wt, ["fetch", "-q", "origin"]);
  rmSync(ledgerPath(env), { force: true });
  git(env.wt, ["rebase", "-q", "origin/main"]);
  assert.notEqual(git(env.wt, ["rev-parse", "HEAD"]), head, "the rebase rewrote no commit");

  const after = ledger(env, at("14:00"));
  stageMinutes(after, AC1_MINUTES, "AC3, after the rebase");
  assert.deepEqual(after.stages, before.stages);
});

// ---------------------------------------------------------------------------------------------------------------------
// Owner wait and machine time.

test("AC4: a gap is owner wait when the owner's message, a claim or an owner's command ends it", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:30"));
  writeLog(env, [
    claimL("09:30"),
    stopL("10:00", { stage: "spec", waiting: "questions" }),
    promptL("10:20", true),
    stopL("11:00", { stage: "pr", waiting: null }),
    claimL("11:30", { session: SB }),
    stopL("12:00", { session: SB, stage: "build", waiting: null }),
    promptL("12:05", false, { session: SB }),
  ]);
  const fm = ledger(env, at("12:30"));
  buckets(fm, { total: 180, owner: 50, machine: 130, unknown: 0 }, "AC4");
  near(fm.owner_wait.questions, 20, 0.05, "AC4: owner wait for questions");
  near(fm.owner_wait.none, 30, 0.05, "AC4: owner wait with no reason");
  for (const k of REASONS.filter((k) => k !== "questions" && k !== "none")) near(fm.owner_wait[k], 0, 0.05, `AC4: owner wait for ${k}`);
  near(fm.stages.spec.owner_wait, 20, 0.05, "AC4: owner wait in spec");
  near(fm.stages.pr.owner_wait, 30, 0.05, "AC4: owner wait in pr");
  for (const s of STAGES.filter((s) => s !== "spec" && s !== "pr")) near(fm.stages[s].owner_wait, 0, 0.05, `AC4: owner wait in ${s}`);
  addsUp(fm, "AC4");
  assert.ok(!has(fm, "owner_wait") && !has(fm, "machine_minutes"), `AC4: partial ${fm.partial}`);

  // An owner's `!` command: a `stop` with no `prompt` or `claim` since the last `stop`.
  const bang = setup();
  stepCommit(bang, "spec", at("09:30"));
  writeLog(bang, [
    claimL("09:30"),
    stopL("10:00", { stage: "review", waiting: "approve" }),
    stopL("10:40", { stage: "review", waiting: null }),
    promptL("11:00", true),
  ]);
  const b = ledger(bang, at("11:30"));
  buckets(b, { total: 120, owner: 60, machine: 60, unknown: 0 }, "AC4, owner's command");
  near(b.owner_wait.approve, 40, 0.05, "AC4, owner's command: owner wait for approve");
  near(b.owner_wait.none, 20, 0.05, "AC4, owner's command: owner wait with no reason");
  near(b.stages.review.owner_wait, 60, 0.05, "AC4, owner's command: owner wait in review");
  addsUp(b, "AC4, owner's command");
  assert.ok(!has(b, "owner_wait") && !has(b, "machine_minutes"), `AC4, owner's command: partial ${b.partial}`);
});

test("AC5: owner wait counts only while no subagent run of the job is open", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  const first = [claimL("09:00"), startL("09:50", "x"), stopL("10:00"), agentStopL("10:30", "x"), promptL("11:00", true)];

  writeLog(env, first);
  buckets(ledger(env, at("11:30")), { total: 150, owner: 30, machine: 120, unknown: 0 }, "AC5, a background run");

  writeLog(env, [...first, startL("10:10", "y", { agent_type: "factory-reviewer" }), agentStopL("10:45", "y", { agent_type: "factory-reviewer" })]);
  buckets(ledger(env, at("11:30")), { total: 150, owner: 15, machine: 135, unknown: 0 }, "AC5, two runs that overlap");

  writeLog(env, [...first, stopL("12:00"), startL("12:10", "x"), agentStopL("12:40", "x"), promptL("13:00", true)]);
  const fm = ledger(env, at("13:30"));
  buckets(fm, { total: 270, owner: 50, machine: 220, unknown: 0 }, "AC5, a subagent that starts again");
  addsUp(fm, "AC5");
});

test("AC6: the origin a stop gives decides whether the owner typed a message", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  const p = h16("ac6-prompt");
  const cases = [
    { origin: "human", owner: false, typed: true },
    { origin: "peer", owner: true, typed: false },
    { origin: "task_notification", owner: true, typed: false },
    { origin: "scheduled", owner: true, typed: false },
    { origin: "sdk", owner: true, typed: false },
    { origin: "other", owner: true, typed: false },
    { origin: undefined, owner: true, typed: true },
    { origin: undefined, owner: false, typed: false },
  ];
  for (const c of cases) {
    const origins = c.origin === undefined ? { [h16("another prompt")]: "human" } : { [p]: c.origin };
    writeLog(env, [claimL("09:00"), stopL("10:00"), line(at("10:30"), "prompt", { owner: c.owner, prompt: p }), stopL("11:00", { origins })]);
    const fm = ledger(env, at("11:00"));
    const what = `AC6, origin ${c.origin ?? "unmapped"}, owner ${c.owner}`;
    buckets(fm, { total: 120, owner: c.typed ? 30 : 0, machine: c.typed ? 90 : 120, unknown: 0 }, what);
  }
});

test("AC7: a gap with missing events adds nothing and marks the numbers partial", () => {
  const cases = [
    {
      name: "an agent-stop whose start was lost",
      log: [claimL("09:00"), stopL("10:00"), agentStopL("10:20", "z"), promptL("10:50", true)],
      now: "11:00",
      want: { total: 120, owner: 30, machine: 70, unknown: 20 },
      partial: true,
    },
    {
      name: "a gap the end of the log ends",
      log: [claimL("09:00"), stopL("10:00")],
      now: "10:30",
      want: { total: 90, owner: 0, machine: 60, unknown: 30 },
      partial: true,
    },
    {
      // A message the owner typed while the turn ran (A13): one turn, two prompts, one stop.
      name: "an owner's message during a running turn",
      log: (() => {
        const h1 = h16("ac7-h1");
        const h2 = h16("ac7-h2");
        return [
          claimL("09:00"),
          stopL("10:00"),
          line(at("10:10"), "prompt", { owner: true, prompt: h1 }),
          line(at("10:40"), "prompt", { owner: true, prompt: h2 }),
          stopL("11:00", { origins: { [h1]: "human", [h2]: "human" } }),
          promptL("11:20", true),
        ];
      })(),
      now: "11:30",
      want: { total: 150, owner: 30, machine: 90, unknown: 30 },
      partial: true,
    },
    {
      name: "a prompt after a prompt, part covered by a subagent run",
      log: [claimL("09:00"), stopL("10:00"), promptL("10:10", true), startL("10:15", "x"), agentStopL("10:25", "x"), promptL("10:40", true), stopL("11:00"), promptL("11:20", true)],
      now: "11:30",
      want: { total: 150, owner: 30, machine: 100, unknown: 20 },
      partial: true,
    },
    {
      name: "a turn a new session's claim started, with no stop before the next prompt",
      log: [claimL("09:00"), stopL("10:00"), claimL("10:20", { session: SB }), promptL("10:50", true, { session: SB }), stopL("11:00", { session: SB }), promptL("11:20", true, { session: SB })],
      now: "11:30",
      want: { total: 150, owner: 40, machine: 80, unknown: 30 },
      partial: true,
    },
    {
      name: "a claim by another session while a turn runs",
      log: [claimL("09:00"), startL("09:10", "x"), agentStopL("09:20", "x"), claimL("09:40", { session: SB }), stopL("10:00", { session: SB }), promptL("10:30", true, { session: SB })],
      now: "10:40",
      want: { total: 100, owner: 30, machine: 40, unknown: 30 },
      partial: true,
    },
    {
      name: "a claim by the session that started the turn",
      log: [claimL("09:00"), claimL("09:40"), stopL("10:00"), promptL("10:30", true)],
      now: "10:40",
      want: { total: 100, owner: 30, machine: 70, unknown: 0 },
      partial: false,
    },
    {
      name: "a claim of another job by the turn's session",
      log: [claimL("09:00"), startL("09:40", "x"), agentStopL("09:50", "x"), claimL("10:30"), stopL("11:00"), promptL("11:20", true)],
      others: { 548: [claimL("09:30", { stage: "build" })] },
      now: "11:30",
      want: { total: 150, owner: 20, machine: 50, unknown: 80 },
      partial: true,
    },
    {
      name: "a claim of another job by the turn's session, with no line after it",
      log: [claimL("09:00")],
      others: { 548: [claimL("09:30")] },
      now: "10:00",
      want: { total: 60, owner: 0, machine: 0, unknown: 60 },
      partial: true,
    },
    {
      name: "claims in other logs that end no turn",
      log: [claimL("09:00"), stopL("10:00"), promptL("10:30", true)],
      others: { 548: [claimL("08:50"), claimL("09:30", { session: SB })], abc: [claimL("09:30")] },
      now: "10:40",
      want: { total: 100, owner: 30, machine: 70, unknown: 0 },
      partial: false,
    },
    {
      name: "a subagent run with no agent-stop and no later start",
      log: [claimL("09:00"), startL("09:30", "x"), stopL("10:00"), promptL("10:30", true)],
      now: "10:40",
      want: { total: 100, owner: 0, machine: 70, unknown: 30 },
      partial: true,
    },
    {
      name: "a subagent run with no agent-stop before its next start",
      log: [claimL("09:00"), startL("09:30", "x"), stopL("10:00"), startL("10:20", "x"), agentStopL("10:40", "x"), promptL("11:00", true)],
      now: "11:10",
      want: { total: 130, owner: 20, machine: 90, unknown: 20 },
      partial: true,
    },
    {
      name: "a repeat agent-stop",
      log: [claimL("09:00"), startL("09:30", "x"), agentStopL("09:40", "x"), stopL("10:00"), agentStopL("10:20", "x"), promptL("10:50", true)],
      now: "11:00",
      want: { total: 120, owner: 50, machine: 70, unknown: 0 },
      partial: false,
    },
  ];
  for (const c of cases) {
    const env = setup();
    stepCommit(env, "spec", at("09:00"));
    writeLog(env, c.log);
    for (const [n, lines] of Object.entries(c.others ?? {})) writeLog(env, lines, n);
    const fm = ledger(env, at(c.now));
    buckets(fm, c.want, `AC7, ${c.name}`);
    addsUp(fm, `AC7, ${c.name}`);
    if (c.partial) assert.ok(has(fm, "owner_wait") && has(fm, "machine_minutes"), `AC7, ${c.name}: partial ${fm.partial}`);
    else assert.ok(!has(fm, "owner_wait") && !has(fm, "machine_minutes"), `AC7, ${c.name}: partial ${fm.partial}`);
  }
});

test("AC8: a missing, late or damaged log gives partial numbers", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  writePack(env, { "spec-review.md": "## Cycle 2 (full)\n\n## Cycle 1 (full)\n" });
  const tokens = { [OPUS]: tk(1000, 0, 0, 0, 0, 1) };
  const good = [claimL("09:00"), stopL("10:00", { tokens }), promptL("10:20", true)];
  const now = at("10:30");
  const allPartial = (fm, what) => {
    for (const k of LOG_KEYS) assert.ok(has(fm, k), `${what}: partial does not list ${k}: ${fm.partial}`);
  };
  const nonePartial = (fm, what) => {
    for (const k of LOG_KEYS) assert.ok(!has(fm, k), `${what}: partial lists ${k}: ${fm.partial}`);
  };

  // The good log, for reference.
  writeLog(env, good);
  let fm = ledger(env, now);
  buckets(fm, { total: 90, owner: 20, machine: 70, unknown: 0 }, "AC8, the good log");
  near(fm.cost.total, 0.004, 0.00005, "AC8, the good log: cost");
  nonePartial(fm, "AC8, the good log");

  // No log, and a log the script can't read.
  for (const name of ["no log", "an unreadable log"]) {
    writeLog(env, good);
    if (name === "no log") rmSync(logPath(env));
    else chmodSync(logPath(env), 0o000);
    fm = ledger(env, now);
    chmodSync(jobState(env), 0o755);
    if (existsSync(logPath(env))) chmodSync(logPath(env), 0o644);
    buckets(fm, { total: 90, owner: 0, machine: 0, unknown: 90 }, `AC8, ${name}`);
    for (const f of FIELDS) assert.equal(fm.tokens.total[f], 0, `AC8, ${name}: tokens ${f}`);
    assert.equal(fm.cost.total, 0, `AC8, ${name}: cost`);
    allPartial(fm, `AC8, ${name}`);
    near(fm.stages.spec.minutes, 90, 0.05, `AC8, ${name}: stage minutes`);
    assert.equal(fm.counts.spec_review_cycles, 2, `AC8, ${name}: pack counts`);
  }

  // A log whose first line comes after the job started.
  writeLog(env, [claimL("09:30"), stopL("10:00", { tokens }), promptL("10:20", true)]);
  fm = ledger(env, now);
  buckets(fm, { total: 90, owner: 20, machine: 40, unknown: 30 }, "AC8, a late log");
  allPartial(fm, "AC8, a late log");

  // Lines that are skipped. Each is a `stop` at 09:30: read, it would turn 09:30 to 10:00 into owner wait.
  const t = at("09:30");
  const ok = { v: 1, time: t, event: "stop", session: SA, stage: "build", waiting: null };
  const without = (k) => Object.fromEntries(Object.entries(ok).filter(([key]) => key !== k));
  const damaged = {
    "not JSON": `{"v":1,"time":${t},"event":"stop","session":"${SA}","stage":"build"`,
    "no v": JSON.stringify(without("v")),
    "v a string": JSON.stringify({ ...ok, v: "1" }),
    "v 0": JSON.stringify({ ...ok, v: 0 }),
    "v not an integer": JSON.stringify({ ...ok, v: 1.5 }),
    "no time": JSON.stringify(without("time")),
    "time a string": JSON.stringify({ ...ok, time: String(t) }),
    "no event": JSON.stringify(without("event")),
    "an unknown event": JSON.stringify({ ...ok, event: "bogus" }),
    "no stage": JSON.stringify(without("stage")),
    "an unknown stage": JSON.stringify({ ...ok, stage: "done" }),
  };
  for (const [name, bad] of Object.entries(damaged)) {
    writeLog(env, [good[0], bad, ...good.slice(1)]);
    fm = ledger(env, now);
    buckets(fm, { total: 90, owner: 20, machine: 70, unknown: 0 }, `AC8, a line with ${name}`);
    allPartial(fm, `AC8, a line with ${name}`);
  }

  // A line with v 2 and the known fields is read.
  writeLog(env, [good[0], good[1], { ...good[2], v: 2, added_later: 1 }]);
  fm = ledger(env, now);
  buckets(fm, { total: 90, owner: 20, machine: 70, unknown: 0 }, "AC8, a v 2 line");
  nonePartial(fm, "AC8, a v 2 line");

  // A last line with no newline after it, which a hook may be writing.
  writeLog(env, good);
  appendFileSync(logPath(env), JSON.stringify(stopL("10:25")));
  fm = ledger(env, now);
  buckets(fm, { total: 90, owner: 20, machine: 70, unknown: 0 }, "AC8, a last line with no newline");
  nonePartial(fm, "AC8, a last line with no newline");

  // Another job's log: damaged or unreadable marks owner wait and machine time only; missing marks nothing.
  writeLog(env, good);
  const otherOk = { v: 1, time: at("08:00"), event: "claim", session: SB, stage: "build", waiting: null };
  const otherBad = {
    "not JSON": `{"v":1,"time":${at("08:00")},"event":"claim"`,
    "no event": JSON.stringify(Object.fromEntries(Object.entries(otherOk).filter(([k]) => k !== "event"))),
    "an unknown event": JSON.stringify({ ...otherOk, event: "bogus" }),
    "a time that is not an integer": JSON.stringify({ ...otherOk, time: at("08:00") + 0.5 }),
    "no session": JSON.stringify(Object.fromEntries(Object.entries(otherOk).filter(([k]) => k !== "session"))),
  };
  for (const [name, bad] of Object.entries(otherBad)) {
    writeLog(env, [otherOk, bad], 548);
    fm = ledger(env, now);
    const what = `AC8, another job's log with a line with ${name}`;
    buckets(fm, { total: 90, owner: 20, machine: 70, unknown: 0 }, what);
    assert.ok(has(fm, "owner_wait") && has(fm, "machine_minutes"), `${what}: partial ${fm.partial}`);
    assert.ok(!has(fm, "tokens") && !has(fm, "cost"), `${what}: partial ${fm.partial}`);
  }
  writeLog(env, [otherOk], 548);
  chmodSync(logPath(env, 548), 0o000);
  fm = ledger(env, now);
  chmodSync(logPath(env, 548), 0o644);
  assert.ok(has(fm, "owner_wait") && has(fm, "machine_minutes"), `AC8, another job's log unreadable: partial ${fm.partial}`);
  assert.ok(!has(fm, "tokens") && !has(fm, "cost"), `AC8, another job's log unreadable: partial ${fm.partial}`);
  rmSync(logPath(env, 548));
  writeFileSync(join(env.root, "factory/state/548/state.md"), "---\nid: 548\n---\n");
  fm = ledger(env, now);
  nonePartial(fm, "AC8, another job with no log");

  // Lines in the order of their time, and lines with the same time in file order.
  writeLog(env, [good[0], good[2], good[1]]);
  buckets(ledger(env, now), { total: 90, owner: 20, machine: 70, unknown: 0 }, "AC8, lines out of order in the file");
  writeLog(env, [claimL("09:00"), stopL("10:00"), stopL("10:20"), promptL("10:20", true)]);
  buckets(ledger(env, now), { total: 90, owner: 20, machine: 70, unknown: 0 }, "AC8, a stop then a prompt at the same time");
  writeLog(env, [claimL("09:00"), stopL("10:00"), promptL("10:20", true), stopL("10:20")]);
  buckets(ledger(env, now), { total: 90, owner: 20, machine: 60, unknown: 10 }, "AC8, a prompt then a stop at the same time");
});

// A random log of turns, subagent runs that overlap and start again, messages from the owner and from others, claims
// and owner's `!` commands, from 09:00. Times are in whole seconds.
function randomLog(seed) {
  const r = rng(seed);
  const int = (lo, hi) => lo + Math.floor(r() * (hi - lo + 1));
  const pick = (a) => a[int(0, a.length - 1)];
  const lines = [];
  const L = (time, event, f = {}) => lines.push({ v: 1, time, event, session: SA, stage: "build", waiting: null, ...f });
  const freeAt = {};
  let n = 0;
  let pending = {};
  let t = at("09:00");
  L(t, "claim");
  const turns = int(4, 9);
  for (let i = 0; i < turns; i++) {
    const len = int(3, 40) * M + int(0, 59) * 1000;
    const end = t + len;
    for (let j = int(0, 3); j > 0; j--) {
      const a = pick(["x", "y", "z"]);
      const s = t + 1000 * int(1, Math.floor((len * 0.8) / 1000));
      if ((freeAt[a] ?? 0) >= s) continue;
      const e = r() < 0.35 ? end + int(1, 30) * M + int(0, 59) * 1000 : s + 1000 * int(1, Math.max(1, Math.floor((end - s) / 1000) - 1));
      L(s, "agent-start", { agent: h8(a), agent_type: "factory-builder" });
      L(e, "agent-stop", { agent: h8(a), agent_type: "factory-builder", tokens: {} });
      freeAt[a] = e;
    }
    if (r() < 0.25) {
      const p = h16(`mid-${seed}-${n++}`);
      L(t + Math.floor(len / 2 / 1000) * 1000, "prompt", { owner: true, prompt: p });
      pending[p] = "human";
    }
    L(end, "stop", { stage: pick(STAGES), waiting: pick([null, "questions", "approve", "verify"]), ...(Object.keys(pending).length ? { origins: pending } : {}) });
    pending = {};
    t = end + int(1, 50) * M + int(0, 59) * 1000;
    const kind = pick(["owner", "owner", "other", "notification", "claim", "claim-b", "bang", "agent"]);
    const p = h16(`gap-${seed}-${n++}`);
    if (kind === "owner") {
      L(t, "prompt", { owner: true, prompt: p });
      pending[p] = "human";
    } else if (kind === "other") L(t, "prompt", { owner: false, prompt: p });
    else if (kind === "notification") {
      L(t, "prompt", { owner: true, prompt: p });
      pending[p] = "task_notification";
    } else if (kind === "claim") L(t, "claim");
    else if (kind === "claim-b") L(t, "claim", { session: SB });
    else if (kind === "agent") {
      const a = pick(["x", "y", "z"]);
      if ((freeAt[a] ?? 0) < t) {
        const e = t + int(1, 10) * M;
        L(t, "agent-start", { agent: h8(a), agent_type: "factory-reviewer" });
        L(e, "agent-stop", { agent: h8(a), agent_type: "factory-reviewer", tokens: {} });
        freeAt[a] = e;
        t = e + int(1, 20) * M;
      }
      L(t, "prompt", { owner: true, prompt: p });
      pending[p] = "human";
    }
    // "bang": an owner's `!` command starts the next turn with no line.
  }
  return lines;
}

// A seeded random source, so a failing case can be run again.
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let x = a;
    x = Math.imul(x ^ (x >>> 15), x | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

// The lines in the order the ledger reads them: by time, then file order.
const sorted = (lines) => lines.map((l, i) => [l, i]).sort((a, b) => a[0].time - b[0].time || a[1] - b[1]).map(([l]) => l);

// The minutes of [from, to] covered by a turn (a `prompt` or `claim` to the next `stop`) or a subagent run (an
// `agent-start` to the next `agent-stop` of the same agent), as the given log shows them. Owner wait never covers them.
function busyMinutes(lines, from, to) {
  const s = sorted(lines);
  const spans = [];
  s.forEach((l, i) => {
    if (l.event === "prompt" || l.event === "claim") {
      const stop = s.slice(i + 1).find((x) => x.event === "stop");
      spans.push([l.time, stop ? stop.time : to]);
    } else if (l.event === "agent-start") {
      const stop = s.slice(i + 1).find((x) => x.event === "agent-stop" && x.agent === l.agent);
      spans.push([l.time, stop ? stop.time : to]);
    }
  });
  const clipped = spans.map(([a, b]) => [Math.max(a, from), Math.min(b, to)]).filter(([a, b]) => b > a).sort((a, b) => a[0] - b[0]);
  let total = 0;
  let cur = null;
  for (const [a, b] of clipped) {
    if (cur && a <= cur[1]) cur[1] = Math.max(cur[1], b);
    else {
      if (cur) total += cur[1] - cur[0];
      cur = [a, b];
    }
  }
  if (cur) total += cur[1] - cur[0];
  return total / M;
}

// A `prompt` or `claim` that is the only one between two `stop` lines: the log can't tell its loss from an owner's `!`
// command, so the property doesn't drop it.
function soleStarts(lines) {
  const keep = new Set();
  let seg = [];
  for (const l of sorted(lines)) {
    if (l.event === "stop") {
      if (seg.length === 1) keep.add(seg[0]);
      seg = [];
    } else if (l.event === "prompt" || l.event === "claim") seg.push(l);
  }
  if (seg.length === 1) keep.add(seg[0]);
  return keep;
}

test("AC9: across random logs, owner wait never overlaps a turn or a subagent run", { timeout: 300_000 }, () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  const start = at("09:00");
  const check = (lines, now, what) => {
    writeLog(env, lines);
    const fm = ledger(env, now);
    addsUp(fm, what);
    const busy = busyMinutes(lines, start, now);
    assert.ok(fm.minutes.owner_wait + busy <= fm.minutes.total + 0.15, `${what}: owner wait ${fm.minutes.owner_wait} overlaps ${busy} busy minutes of ${fm.minutes.total}`);
    return fm;
  };
  for (let seed = 1; seed <= 12; seed++) {
    const r = rng(1000 + seed);
    const full = randomLog(seed);
    const now = Math.max(...full.map((l) => l.time)) + Math.floor(r() * 31) * M;
    const whole = check(full, now, `seed ${seed}, no line dropped`);

    const sole = soleStarts(full);
    const dropped = full.filter((l) => sole.has(l) || r() >= 0.2);
    check(dropped, now, `seed ${seed}, random lines dropped`);

    const starts = {};
    for (const l of full) if (l.event === "agent-start") starts[l.agent] = (starts[l.agent] ?? 0) + 1;
    const droppable = (l) => l.event === "stop" || l.event === "agent-stop" || (l.event === "agent-start" && starts[l.agent] === 1);
    const lossy = full.filter((l) => !droppable(l) || r() >= 0.3);
    const fm = check(lossy, now, `seed ${seed}, stop and agent lines dropped`);
    assert.ok(fm.minutes.owner_wait <= whole.minutes.owner_wait + 0.1, `seed ${seed}: dropped lines give more owner wait (${fm.minutes.owner_wait}) than the whole log (${whole.minutes.owner_wait})`);
  }
});


// ---------------------------------------------------------------------------------------------------------------------
// Tokens and cost.

test("AC10: tokens and cost per stage, model and subagent type add up to the totals", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  writeLog(env, [
    claimL("09:00"),
    startL("09:10", "r1", { stage: "spec", agent_type: "factory-reviewer" }),
    stopL("09:20", { stage: "spec", tokens: { [OPUS]: tk(1000, 2000, 30000, 4000, 5000, 2) } }),
    agentStopL("09:30", "r1", { stage: "spec", agent_type: "factory-reviewer", tokens: { [SONNET]: tk(500, 700, 9000, 100, 0, 1) } }),
    promptL("09:40", true, { stage: "build" }),
    startL("09:45", "b1", { stage: "build", agent_type: "factory-builder" }),
    stopL("10:00", { stage: "build", tokens: { [OPUS]: tk(200, 3000, 50000, 0, 1000, 3), [SONNET]: tk(10, 20, 30, 40, 50, 1) } }),
    agentStopL("10:30", "b1", { stage: "build", agent_type: "factory-builder", tokens: { [OPUS]: tk(7000, 9000, 120000, 8000, 0, 4), [SONNET]: tk(300, 400, 0, 0, 600, 2) } }),
    promptL("10:40", true, { stage: "review" }),
    startL("10:45", "r2", { stage: "review", agent_type: "factory-reviewer" }),
    agentStopL("11:00", "r2", { stage: "review", agent_type: "factory-reviewer", tokens: { [SONNET]: tk(1500, 2500, 40000, 3000, 2000, 2) } }),
    stopL("11:10", { stage: "review", tokens: { [OPUS]: tk(100, 500, 10000, 0, 0, 1) } }),
  ]);
  const fm = ledger(env, at("11:30"));
  const t = fm.tokens;
  assert.deepEqual(t.total, tk(10610, 18120, 259030, 15140, 8650, 16), "token totals");
  assert.deepEqual(t.stages, { spec: tk(1500, 2700, 39000, 4100, 5000, 3), build: tk(7510, 12420, 170030, 8040, 1650, 10), review: tk(1600, 3000, 50000, 3000, 2000, 3) });
  assert.deepEqual(t.models, { [OPUS]: tk(8300, 14500, 210000, 12000, 6000, 10), [SONNET]: tk(2310, 3620, 49030, 3140, 2650, 6) });
  assert.deepEqual(t.subagent_types, { foreman: tk(1310, 5520, 90030, 4040, 6050, 7), "factory-builder": tk(7300, 9400, 120000, 8000, 600, 6), "factory-reviewer": tk(2000, 3200, 49000, 3100, 2000, 3) });
  for (const part of ["stages", "models", "subagent_types"]) {
    for (const f of FIELDS) {
      const sum = Object.values(t[part]).reduce((s, x) => s + x[f], 0);
      assert.equal(sum, t.total[f], `tokens per ${part}, ${f}, add up to the total`);
    }
  }

  // OPUS 0.4732 and SONNET 0.064173 dollars at the pinned prices.
  near(fm.cost.total, 0.537373, 0.0001, "cost total");
  near(fm.cost.models[OPUS], 0.4732, 0.0001, "cost of opus");
  near(fm.cost.models[SONNET], 0.064173, 0.0001, "cost of sonnet");
  for (const part of ["stages", "models", "subagent_types"]) {
    const rows = Object.values(fm.cost[part]);
    const sum = rows.reduce((s, x) => s + x, 0);
    near(sum, fm.cost.total, 0.0001 * rows.length, `cost per ${part} adds up to the total`);
  }
  assert.ok(!has(fm, "tokens") && !has(fm, "cost"), `AC10: partial ${fm.partial}`);
});

test("AC11: cost uses the job's pinned prices and each price tier", () => {
  const tiers = {
    input: [1, 2, 4],
    output: [10, 20, 40],
    cache_read: [0.1, 0.2, 0.4],
    cache_write_5m: [1.25, 2.5, 5],
    cache_write_1h: [2, 4, 8],
  };
  const price = (i) => Object.fromEntries(Object.entries(tiers).map(([f, p]) => [f, p[i]]));
  const pinned = { fetched: "2026-12-01", models: { [HAIKU]: { ...price(0), above: { 100000: price(1), 200000: price(2) } } } };
  const env = setup({ prices: JSON.stringify(pinned) });
  stepCommit(env, "spec", at("09:00"));
  // The day's table, which changed after the job pinned its prices.
  writeFileSync(
    join(env.root, "factory/state/prices.md"),
    `---\nformat: 1\nfetched: 2026-12-09\nsource: https://models.dev/api.json\n---\n| Model | Above | Input | Cache write 5m | Cache write 1h | Cache read | Output |\n|---|---|---|---|---|---|---|\n| ${HAIKU} | 0 | 100 | 100 | 100 | 100 | 100 |\n| ${HAIKU} | 100000 | 200 | 200 | 200 | 200 | 200 |\n`,
  );
  const only = (f, n) => ({ ...tk(0, 0, 0, 0, 0, 0), [f]: n });
  const expected = { input: 2.0, output: 20.0, cache_read: 0.2, cache_write_5m: 2.5, cache_write_1h: 4.0 };
  for (const [f, cost] of Object.entries(expected)) {
    const tokens = { [HAIKU]: { ...only(f, 1_000_000), calls: 3, above: { 100000: { ...only(f, 600_000), calls: 2 }, 200000: { ...only(f, 200_000), calls: 1 } } } };
    writeLog(env, [claimL("09:00"), stopL("10:00", { tokens }), promptL("10:20", true)]);
    const fm = ledger(env, at("10:30"));
    near(fm.cost.total, cost, 0.0001, `cost of ${f}`);
    assert.equal(fm.prices, "2026-12-01", "the ledger's prices key is the pinned table's date");
    assert.ok(!has(fm, "cost"), `AC11, ${f}: partial ${fm.partial}`);
  }
});

test("AC12: missing prices give a partial cost", () => {
  const priced = { [OPUS]: tk(1000, 0, 0, 0, 0, 1) };
  const callsOnly = { [OPUS]: tk(0, 0, 0, 0, 0, 3) };
  const logWith = (tokens) => [claimL("09:00"), stopL("10:00", tokens ? { tokens } : {}), promptL("10:20", true)];
  const runWith = (prices, tokens) => {
    const env = setup({ prices });
    stepCommit(env, "spec", at("09:00"));
    writeLog(env, logWith(tokens));
    return ledger(env, at("10:30"));
  };

  const noTable = {
    "prices: none": "none",
    "no prices line": null,
    "a prices value that is not JSON": '{"fetched":"2026-12-01","models":',
    "a fetched that is not a date": JSON.stringify({ ...PINNED, fetched: "2026-1-2" }),
  };
  for (const [name, prices] of Object.entries(noTable)) {
    let fm = runWith(prices, priced);
    assert.equal(fm.prices, "none", `AC12, ${name}: the prices key`);
    assert.equal(fm.cost.total, 0, `AC12, ${name}: cost`);
    assert.ok(has(fm, "cost"), `AC12, ${name}: partial does not list cost: ${fm.partial}`);
    for (const [what, tokens] of [["only calls", callsOnly], ["no tokens", undefined]]) {
      fm = runWith(prices, tokens);
      assert.equal(fm.prices, "none", `AC12, ${name}, ${what}: the prices key`);
      assert.ok(!has(fm, "cost"), `AC12, ${name}, ${what}: partial lists cost: ${fm.partial}`);
    }
  }

  // A model with tokens and no price: the priced model still counts.
  let fm = runWith(PRICES, { ...priced, [HAIKU]: tk(1000, 0, 0, 0, 0, 1) });
  near(fm.cost.total, 0.004, 0.00005, "AC12, a model with no price: cost");
  assert.equal(fm.prices, "2026-12-01");
  assert.ok(has(fm, "cost"), `AC12, a model with no price: partial ${fm.partial}`);

  // A price that is not a finite number of at least 0: that field has no price.
  for (const bad of ["4", -1, null]) {
    const table = { fetched: "2026-12-01", models: { [OPUS]: { ...PINNED.models[OPUS], input: bad } } };
    fm = runWith(JSON.stringify(table), { [OPUS]: tk(1000, 1000, 0, 0, 0, 1) });
    near(fm.cost.total, 0.02, 0.00005, `AC12, an input price of ${JSON.stringify(bad)}: cost`);
    assert.ok(has(fm, "cost"), `AC12, an input price of ${JSON.stringify(bad)}: partial ${fm.partial}`);
  }

  // A model whose priced fields are all 0.
  fm = runWith(PRICES, { ...priced, unknown: tk(0, 0, 0, 0, 0, 2) });
  near(fm.cost.total, 0.004, 0.00005, "AC12, unknown with only calls: cost");
  assert.ok(!has(fm, "cost"), `AC12, unknown with only calls: partial ${fm.partial}`);

  // Tokens of a model with tiers, on a line with no `above`: base prices, marked partial.
  const tiered = { fetched: "2026-12-01", models: { [HAIKU]: { input: 1, output: 10, cache_read: 0.1, cache_write_5m: 1.25, cache_write_1h: 2, above: { 100000: { input: 2, output: 20, cache_read: 0.2, cache_write_5m: 2.5, cache_write_1h: 4 } } } } };
  fm = runWith(JSON.stringify(tiered), { [HAIKU]: tk(1_000_000, 0, 0, 0, 0, 2) });
  near(fm.cost.total, 1.0, 0.0001, "AC12, no above for a tier: cost at base prices");
  assert.ok(has(fm, "cost"), `AC12, no above for a tier: partial ${fm.partial}`);
});

// ---------------------------------------------------------------------------------------------------------------------
// Pack counts and size.

const QUESTIONS = `## Open

### Q9: An open question?

**Blocking:** no — wording only.

- (a) One.
- (b) Two.

Recommendation: (a).

## Answered

### Q8: Owner one

**Answer:** Yes. (user)

### Q7: Owner two [superseded by Q8]

**Answer:** No. Recommendation taken. (user)

### Q6: Owner three

**Answer:** Keep it (as asked in Q2). (user)

### Q5: Owner four

**Answer:** Fine. (user)

A paragraph after the answer that ends with another parenthesis (enrich)

### Q4: Owner five [superseded by Q6]

**Answer:** Fine. (user)

### Q3: The spec review's fix

**Answer:** Fixed in the pack. (enrich)

### Q2: No text

**Answer:** Numbers only. (from #546)

### Q1: The goal, in my words

**Answer:** The ledger. (from #546)
`;

test("AC13: the pack counts come from the pack's headings and frontmatter", () => {
  const env = setup();
  stepCommit(env, "spec", at("09:00"));
  writePack(env, {
    "spec-review.md": "## Cycle 3 (full)\n\n### Gaps\n\nNo gaps.\n\n## Cycle 2 (focused)\n\n### Cycle notes\n\n## Cycle 1 (full)\n\n## Cycles\n",
    "build.md": "# Rounds\n\n## Round 2\n\n### Round 3 notes\n\n## Round 1\n",
    "review-1.md": "---\ntier: low\nblocking: [F2, F5]\nfindings:\n  F1: follow-up\n  F2: blocking\n  F5: blocking\n---\n\n## Verdict\n",
    "review-2.md": "---\ntier: low\nblocking: []\nfindings:\n  F6: dropped\n---\n\n## Verdict\n",
    "questions.md": QUESTIONS,
  });
  writeLog(env, [claimL("09:00")]);
  let fm = ledger(env, at("10:00"));
  assert.equal(fm.counts.spec_review_cycles, 3);
  assert.equal(fm.counts.build_rounds, 2);
  assert.deepEqual(fm.counts.blocking_findings, { 1: 2, 2: 0 });
  assert.deepEqual(fm.counts.questions, { total: 9, owner: 5, spec_review: 1, parent: 2, other: 0, open: 1, superseded: 2 });
  assert.ok(!has(fm, "blocking_findings"), `AC13: partial ${fm.partial}`);

  // Answered entries whose answerer is neither the owner, the spec review nor the parent issue.
  writePack(env, { "questions.md": QUESTIONS + "\n### Q10: Another parenthesis\n\n**Answer:** Yes (see Q3).\n\n### Q11: No answer paragraph\n\nSome text. (user)\n" });
  fm = ledger(env, at("10:00"));
  assert.deepEqual(fm.counts.questions, { total: 11, owner: 5, spec_review: 1, parent: 2, other: 2, open: 1, superseded: 2 });

  // A review with no `blocking:` list, and missing pack files.
  writePack(env, { "review-3.md": "---\ntier: low\nfindings:\n  F7: dropped\n---\n\n## Verdict\n" });
  rmSync(join(env.pack, "spec-review.md"));
  rmSync(join(env.pack, "build.md"));
  rmSync(join(env.pack, "questions.md"));
  fm = ledger(env, at("10:00"));
  assert.equal(fm.counts.spec_review_cycles, 0);
  assert.equal(fm.counts.build_rounds, 0);
  assert.deepEqual(fm.counts.blocking_findings, { 1: 2, 2: 0 });
  assert.deepEqual(fm.counts.questions, { total: 0, owner: 0, spec_review: 0, parent: 0, other: 0, open: 0, superseded: 0 });
  assert.ok(has(fm, "blocking_findings"), `AC13, a review with no blocking list: partial ${fm.partial}`);
});

test("AC14: the size counts the diff against main without the job's pack", () => {
  const lines = (prefix, n) => Array.from({ length: n }, (_, i) => `${prefix} ${i + 1}`).join("\n") + "\n";
  const env = setup({ base: { "a.txt": lines("a", 20), "src/c.js": lines("c", 5) } });
  stepCommit(env, "spec", at("09:00"));
  // a.txt: 5 lines removed, 30 added. c.js: 2 removed, 10 added. img.bin: a new binary file.
  writeFileSync(join(env.wt, "a.txt"), lines("a", 20).split("\n").slice(5).join("\n") + lines("new a", 30));
  writeFileSync(join(env.wt, "src/c.js"), lines("c", 5).split("\n").slice(2).join("\n") + lines("new c", 10));
  writeFileSync(join(env.wt, "img.bin"), Buffer.from([0, 1, 2, 0, 255, 0, 10, 0, 3]));
  git(env.wt, ["add", "-A", "--", "a.txt", "src/c.js", "img.bin"]);
  git(env.wt, ["commit", "-q", "-m", "build: code"], { date: at("10:00") });
  writePack(env, { "spec.md": lines("spec", 50), "ledger.md": "---\nv: 1\n---\n" + lines("old", 30) });
  stepCommit(env, "build", at("11:00"));

  // origin/main moves on after the cut.
  writeFileSync(join(env.root, "later.txt"), lines("later", 100));
  writeFileSync(join(env.root, "a.txt"), lines("a", 20) + lines("main a", 12));
  git(env.root, ["add", "-A", "--", "later.txt", "a.txt"]);
  git(env.root, ["commit", "-q", "-m", "main moves"], { date: at("10:30") });
  git(env.root, ["push", "-q", "origin", "main"]);
  git(env.wt, ["fetch", "-q", "origin"]);

  const fm = ledger(env, at("12:00"));
  assert.deepEqual(fm.size, { files: 3, added: 40, removed: 7 });
});

// ---------------------------------------------------------------------------------------------------------------------
// The ledger file and the script.

// A whole job: the branch of AC1, a log with no missing event, priced tokens, and a pack. Nothing is partial.
function wholeJob() {
  const env = setup();
  writePack(env, {
    "spec-review.md": "## Cycle 1 (full)\n",
    "build.md": "# Rounds\n\n## Round 1\n",
    "review-1.md": "---\ntier: low\nblocking: []\n---\n",
    "questions.md": "## Open\n\n## Answered\n\n### Q1: The goal, in my words\n\n**Answer:** The ledger. (user)\n",
  });
  ac1Branch(env);
  const h = h16("ac15-prompt");
  writeLog(env, [
    claimL("10:00", { stage: "spec" }),
    stopL("10:20", { stage: "spec", waiting: "questions", tokens: { [OPUS]: tk(1000, 2000, 3000, 0, 0, 2) } }),
    line(at("10:40"), "prompt", { stage: "spec", owner: true, prompt: h }),
    stopL("13:40", { stage: "pr", origins: { [h]: "human" }, tokens: { [OPUS]: tk(500, 500, 0, 0, 0, 1) } }),
    promptL("13:50", true, { stage: "pr" }),
  ]);
  return env;
}

// The job of AC15: the branch of AC1, a log with no missing event whose tokens fall in three stages, two models and two
// subagent types, and a pack whose counts differ from each other. Nothing is partial.
function ac15Job() {
  const env = setup();
  writePack(env, {
    "spec-review.md": "## Cycle 2 (focused)\n\n## Cycle 1 (full)\n",
    "build.md": "# Rounds\n\n## Round 3\n\n## Round 2\n\n## Round 1\n",
    "review-1.md": "---\ntier: low\nblocking: [F1, F2, F3, F4]\n---\n",
    "review-2.md": "---\ntier: low\nblocking: []\n---\n",
    "questions.md":
      "## Open\n\n### Q7: Seven?\n\n### Q6: Six?\n\n## Answered\n\n### Q5: Five\n\n**Answer:** Yes. (user)\n\n### Q4: Four\n\n**Answer:** Yes. (user)\n\n" +
      "### Q3: Three [superseded by Q4]\n\n**Answer:** No. (user)\n\n### Q2: Two\n\n**Answer:** Fixed. (enrich)\n\n### Q1: The goal, in my words\n\n**Answer:** The ledger. (from #546)\n",
  });
  ac1Branch(env);
  const h = h16("ac15-prompt");
  writeLog(env, [
    claimL("10:00", { stage: "spec" }),
    startL("10:05", "r1", { stage: "spec", agent_type: "factory-reviewer" }),
    agentStopL("10:15", "r1", { stage: "spec", agent_type: "factory-reviewer", tokens: { [SONNET]: tk(300, 400, 5000, 100, 200, 2) } }),
    stopL("10:20", { stage: "spec", waiting: "questions", tokens: { [OPUS]: tk(1000, 2000, 3000, 0, 0, 2) } }),
    line(at("10:40"), "prompt", { stage: "spec", owner: true, prompt: h }),
    startL("12:00", "b1", { stage: "build" }),
    agentStopL("12:30", "b1", { stage: "build", tokens: { [OPUS]: tk(7000, 9000, 120000, 8000, 0, 4) } }),
    stopL("13:40", { stage: "pr", origins: { [h]: "human" }, tokens: { [OPUS]: tk(500, 500, 0, 0, 0, 1), [SONNET]: tk(10, 20, 30, 40, 50, 1) } }),
    promptL("13:50", true, { stage: "pr" }),
  ]);
  return env;
}

// The top-level keys of the frontmatter `formats/ledger.md` shows in its ```yaml blocks, as `formats/review.md` does.
function formatKeys() {
  const text = readFileSync(join(REPO, ".claude/skills/factory/formats/ledger.md"), "utf8");
  const keys = new Set();
  for (const [, block] of text.matchAll(/^```yaml\n([\s\S]*?)^```/gm)) {
    for (const m of block.matchAll(/^([a-z_]+):/gm)) keys.add(m[1]);
  }
  return [...keys];
}

// The tables of a ledger's body, by `##` heading: the header cells in lower case and the rows, each from header to cell.
function bodyTables(body) {
  const out = {};
  let heading = null;
  for (const l of body.split("\n")) {
    const h = /^## (.+)$/.exec(l);
    if (h) {
      heading = h[1].trim();
      continue;
    }
    if (heading === null || !l.trim().startsWith("|")) continue;
    const cells = l.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((c) => c.trim());
    const t = (out[heading] ??= { header: null, rows: [] });
    if (!t.header) {
      t.header = cells.map((c) => c.toLowerCase());
      continue;
    }
    if (cells.every((c) => /^:?-+:?$/.test(c))) continue;
    assert.equal(cells.length, t.header.length, `a row of ## ${heading} has ${cells.length} cells, its header ${t.header.length}`);
    t.rows.push(Object.fromEntries(t.header.map((k, i) => [k, cells[i]])));
  }
  return out;
}

// A table cell's number: digits (commas allowed), dollars with a `$`, and ` (partial)` after it exactly when `partial`.
function tableNumber(text, partial, what) {
  const m = /^\$?(-?[\d,]+(?:\.\d+)?)( \(partial\))?$/.exec(text);
  assert.ok(m, `${what}: "${text}" is not a number`);
  assert.equal(Boolean(m[2]), partial, partial ? `${what}: "${text}" is partial and has no (partial) after it` : `${what}: "${text}" has (partial) after it and is not partial`);
  return Number(m[1].replaceAll(",", ""));
}

const NO_TOKENS = tk(0, 0, 0, 0, 0, 0);
const TOKEN_COLUMNS = { input: "input", output: "output", "cache read": "cache_read", "cache write 5m": "cache_write_5m", "cache write 1h": "cache_write_1h", calls: "calls" };
const COUNT_WORDS = { owner: /\bowner\b/, spec_review: /\bspec review\b/, parent: /\bparent\b/, other: /\bother\b/, open: /\bopen\b/, superseded: /\bsupersed/ };

// Every table of the body shows the numbers the frontmatter holds, with ` (partial)` after each partial number and
// after no other. A row may be left out only when all its numbers are 0; a row the frontmatter has no entry for fails.
function tablesShowFrontmatter(fm, body, what) {
  const t = bodyTables(body);
  const p = (key) => fm.partial.includes(key);
  const table = (name, columns) => {
    const s = t[name];
    assert.ok(s, `${what}: no table under ## ${name}`);
    for (const c of columns) assert.ok(s.header.includes(c), `${what}: ## ${name} has no ${c} column`);
    const rows = new Map();
    for (const r of s.rows) {
      const label = r[s.header[0]].replaceAll("`", "").trim();
      assert.ok(!rows.has(label), `${what}: ## ${name} has the row ${label} twice`);
      rows.set(label, r);
    }
    return rows;
  };
  const minutes = (row, col, key, expected, where) => {
    assert.ok(Math.abs(tableNumber(row[col], p(key), where) - expected) < 1e-6, `${where}: ${row[col]}, the frontmatter has ${expected}`);
  };
  const dollars = (row, expected, where) => {
    assert.ok(Math.abs(tableNumber(row.cost, p("cost"), where) - expected) <= 0.005 + 1e-9, `${where}: ${row.cost}, the frontmatter has ${expected}`);
  };
  const tokensIn = (x) => x.input + x.cache_read + x.cache_write_5m + x.cache_write_1h;
  const keyed = (rows, keys, name, lower) => {
    for (const label of rows.keys()) assert.ok(keys.includes(lower ? label.toLowerCase() : label), `${what}: ## ${name} has a row the frontmatter doesn't: ${label}`);
    const get = (k) => [...rows].find(([label]) => (lower ? label.toLowerCase() : label) === k)?.[1];
    return get;
  };

  // Stages.
  const stages = keyed(table("Stages", ["minutes", "owner wait", "tokens in", "tokens out", "cost"]), STAGES, "Stages", true);
  for (const s of STAGES) {
    const tok = fm.tokens.stages[s] ?? NO_TOKENS;
    const cost = fm.cost.stages[s] ?? 0;
    const row = stages(s);
    const where = `${what}: ## Stages, ${s}`;
    if (!row) {
      assert.ok([fm.stages[s].minutes, fm.stages[s].owner_wait, tokensIn(tok), tok.output, cost].every((n) => n === 0), `${where}: no row`);
      continue;
    }
    minutes(row, "minutes", "stage_minutes", fm.stages[s].minutes, `${where}, minutes`);
    minutes(row, "owner wait", "owner_wait", fm.stages[s].owner_wait, `${where}, owner wait`);
    assert.equal(tableNumber(row["tokens in"], p("tokens"), `${where}, tokens in`), tokensIn(tok), `${where}, tokens in`);
    assert.equal(tableNumber(row["tokens out"], p("tokens"), `${where}, tokens out`), tok.output, `${where}, tokens out`);
    dollars(row, cost, `${where}, cost`);
  }

  // Owner wait by reason.
  const reasons = keyed(table("Owner wait by reason", ["minutes"]), REASONS, "Owner wait by reason", true);
  for (const k of REASONS) {
    const row = reasons(k);
    const where = `${what}: ## Owner wait by reason, ${k}`;
    if (!row) assert.equal(fm.owner_wait[k], 0, `${where}: no row`);
    else minutes(row, "minutes", "owner_wait", fm.owner_wait[k], where);
  }

  // Tokens and cost by model and by subagent type.
  for (const [name, part] of [["Tokens and cost by model", "models"], ["Tokens and cost by subagent type", "subagent_types"]]) {
    const keys = [...new Set([...Object.keys(fm.tokens[part]), ...Object.keys(fm.cost[part])])];
    const get = keyed(table(name, [...Object.keys(TOKEN_COLUMNS), "cost"]), keys, name, false);
    for (const k of keys) {
      const tok = fm.tokens[part][k] ?? NO_TOKENS;
      const cost = fm.cost[part][k] ?? 0;
      const row = get(k);
      const where = `${what}: ## ${name}, ${k}`;
      if (!row) {
        assert.ok(FIELDS.every((f) => tok[f] === 0) && cost === 0, `${where}: no row`);
        continue;
      }
      for (const [col, f] of Object.entries(TOKEN_COLUMNS)) assert.equal(tableNumber(row[col], p("tokens"), `${where}, ${col}`), tok[f], `${where}, ${col}`);
      dollars(row, cost, `${where}, cost`);
    }
  }

  // Counts: each row is named by the words of its frontmatter key, a blocking-findings row by its round.
  const counts = [...table("Counts", ["value"]).entries()].map(([label, row]) => [label.toLowerCase().replace(/[_-]/g, " "), row]);
  const c = fm.counts;
  const isQuestion = (l) => /question/.test(l);
  const expected = [
    ["spec review cycles", (l) => /spec review/.test(l) && /cycle/.test(l) && !isQuestion(l), c.spec_review_cycles, false],
    ["build rounds", (l) => /build/.test(l) && /round/.test(l), c.build_rounds, false],
    ...Object.entries(c.blocking_findings).map(([n, v]) => [`blocking findings, round ${n}`, (l) => /blocking/.test(l) && new RegExp(`\\b${n}\\b`).test(l), v, true]),
    ...Object.entries(COUNT_WORDS).map(([k, re]) => [`questions, ${k}`, (l) => isQuestion(l) && re.test(l), c.questions[k], false]),
    ["questions in total", (l) => isQuestion(l) && !Object.values(COUNT_WORDS).some((re) => re.test(l)), c.questions.total, false],
  ];
  const used = new Set();
  for (const [name, match, value, blocking] of expected) {
    const found = counts.filter(([l]) => match(l));
    assert.equal(found.length, 1, `${what}: ## Counts has ${found.length} rows for ${name}: ${found.map(([l]) => l).join(", ")}`);
    const [label, row] = found[0];
    used.add(label);
    assert.equal(tableNumber(row.value, blocking && p("blocking_findings"), `${what}: ## Counts, ${name}`), value, `${what}: ## Counts, ${name}`);
  }
  for (const [label] of counts) assert.ok(used.has(label), `${what}: ## Counts has a row the frontmatter doesn't: ${label}`);

  // Size: one row, never partial.
  const size = t.Size;
  assert.ok(size, `${what}: no table under ## Size`);
  assert.equal(size.rows.length, 1, `${what}: ## Size has ${size.rows.length} rows`);
  for (const [col, key] of [["files", "files"], ["lines added", "added"], ["lines removed", "removed"]]) {
    assert.ok(size.header.includes(col), `${what}: ## Size has no ${col} column`);
    assert.equal(tableNumber(size.rows[0][col], false, `${what}: ## Size, ${col}`), fm.size[key], `${what}: ## Size, ${col}`);
  }
}

test("AC15: the ledger is one file of frontmatter and tables, and a second run replaces it", () => {
  const env = ac15Job();
  const now = at("14:00");
  const r = run(env, now);
  assert.equal(r.status, 0, r.out.slice(0, 600));
  assert.deepEqual(outLines(r), [`ledger: wrote ledger.md for job ${ID}`]);
  assert.ok(!r.out.includes(SLUG) && !r.out.includes("the-ledger"), "the output holds the pack folder's name");

  const text = readFileSync(ledgerPath(env), "utf8");
  const { fm, keys, fmLines, body } = parseLedger(text);
  assert.equal(fmLines[0], "v: 1", "the frontmatter starts with v: 1");
  const listed = formatKeys();
  for (const k of KEYS) assert.ok(listed.includes(k), `formats/ledger.md does not list ${k} in its frontmatter`);
  for (const k of listed) assert.ok(keys.includes(k), `the frontmatter has no ${k}, which formats/ledger.md lists`);
  assert.equal(fm.v, 1);
  assert.equal(fm.id, ID);
  assert.equal(fm.head, git(env.wt, ["rev-parse", "HEAD"]));
  assert.equal(fm.computed, new Date(now).toISOString());
  assert.equal(fm.started, new Date(at("10:00")).toISOString());
  assert.equal(fm.prices, "2026-12-01");
  assert.deepEqual(fm.partial, []);
  assert.ok(fmLines.includes("partial: []"), "partial is not written as []");
  stageMinutes(fm, AC1_MINUTES, "AC15");
  buckets(fm, { total: 240, owner: 30, machine: 210, unknown: 0 }, "AC15");
  assert.deepEqual(fm.counts, { spec_review_cycles: 2, build_rounds: 3, blocking_findings: { 1: 4, 2: 0 }, questions: { total: 7, owner: 3, spec_review: 1, parent: 1, other: 0, open: 2, superseded: 1 } });

  // Every table shows the frontmatter's numbers, and no (partial) mark.
  assert.ok(!body.includes("(partial)"), "a table marks a number partial that is not");
  tablesShowFrontmatter(fm, body, "AC15, a whole job");

  // Same inputs, same bytes.
  assert.equal(run(env, now).status, 0);
  assert.equal(readFileSync(ledgerPath(env), "utf8"), text, "two runs with the same inputs wrote different bytes");

  // New inputs replace an earlier ledger.md whole: here a longer one, and a log that now ends in a gap.
  writeFileSync(ledgerPath(env), "JUNK\n".repeat(5000));
  appendFileSync(logPath(env), JSON.stringify(stopL("13:55", { stage: "pr" })) + "\n");
  assert.equal(run(env, now).status, 0);
  const again = readFileSync(ledgerPath(env), "utf8");
  assert.ok(!again.includes("JUNK"), "the new run left part of the earlier file");
  let next = parseLedger(again);
  assert.deepEqual(next.fm.partial, ["owner_wait", "machine_minutes"]);
  tablesShowFrontmatter(next.fm, next.body, "AC15, owner wait partial");

  // Partial stage minutes (a pack commit with no trailer), cost (no prices) and blocking findings (a review with no list).
  stepCommit(env, null, at("13:45"));
  writeState(env, { prices: "none" });
  writePack(env, { "review-3.md": "---\ntier: low\n---\n" });
  assert.equal(run(env, now).status, 0);
  next = readLedger(env);
  assert.deepEqual(next.fm.partial, ["stage_minutes", "owner_wait", "machine_minutes", "cost", "blocking_findings"]);
  tablesShowFrontmatter(next.fm, next.body, "AC15, stage minutes, owner wait, cost and blocking findings partial");

  // A damaged log line: tokens too.
  appendFileSync(logPath(env), "not json\n");
  assert.equal(run(env, now).status, 0);
  next = readLedger(env);
  assert.deepEqual(next.fm.partial, ["stage_minutes", "owner_wait", "machine_minutes", "tokens", "cost", "blocking_findings"]);
  tablesShowFrontmatter(next.fm, next.body, "AC15, every number partial");

  // A missing log, missing pack files and no prices line are not failures; nor is a log that can't be read.
  const bare = setup({ prices: null });
  stepCommit(bare, "spec", at("10:00"));
  const r2 = run(bare, now);
  assert.equal(r2.status, 0, r2.out.slice(0, 600));
  next = readLedger(bare);
  tablesShowFrontmatter(next.fm, next.body, "AC15, no log, no pack files, no prices");
  writeLog(bare, [claimL("10:00")]);
  chmodSync(logPath(bare), 0o000);
  const r3 = run(bare, now);
  chmodSync(logPath(bare), 0o644);
  assert.equal(r3.status, 0, r3.out.slice(0, 600));

  const pkg = JSON.parse(readFileSync(join(REPO, "package.json"), "utf8"));
  assert.equal(pkg.scripts["factory:ledger"], "node scripts/factory-ledger.mjs");
});

test("AC16: a run that can't find its job writes nothing and exits 1", () => {
  const now = at("14:00");
  const cases = {
    "an id that is not all digits": (env) => ({ id: "54x" }),
    "an id with a path in it": (env) => ({ id: "../547" }),
    "no state.md": (env) => {
      rmSync(statePath(env));
      return {};
    },
    "no pack folder": (env) => {
      rmSync(env.pack, { recursive: true });
      return {};
    },
    "two pack folders": (env) => {
      mkdirSync(join(env.wt, "docs/factory", `${ID}-another-title`), { recursive: true });
      writeFileSync(join(env.wt, "docs/factory", `${ID}-another-title`, "spec.md"), "x\n");
      return {};
    },
    "outside a git repository": () => ({ cwd: tempDir("no repo-") }),
    "no origin/main": (env) => {
      git(env.root, ["remote", "remove", "origin"]);
      return {};
    },
  };
  const snap = (env, cwd) => JSON.stringify([snapshot(join(env.root, "factory")), snapshot(env.wt), cwd ? snapshot(cwd) : null]);
  for (const [name, make] of Object.entries(cases)) {
    const env = setup();
    stepCommit(env, "spec", at("10:00"));
    const opts = make(env);
    const before = snap(env, opts.cwd);
    const r = run(env, now, opts);
    assert.equal(r.status, 1, `AC16, ${name}: exit ${r.status}: ${r.out.slice(0, 300)}`);
    assert.equal(outLines(r).length, 1, `AC16, ${name}: not one line: ${r.out.slice(0, 300)}`);
    assert.equal(snap(env, opts.cwd), before, `AC16, ${name}: the run wrote a file`);
  }

  // No commit in origin/main..HEAD.
  const empty = setup();
  const before = snap(empty);
  const r = run(empty, now);
  assert.equal(r.status, 1, `AC16, no commit: exit ${r.status}: ${r.out.slice(0, 300)}`);
  assert.equal(outLines(r).length, 1, `AC16, no commit: not one line: ${r.out.slice(0, 300)}`);
  assert.equal(snap(empty), before, "AC16, no commit: the run wrote a file");
});

const CANARY = "ZZCANARY-q7w3";

// A job with the canary in every input the security item lists.
function canaryJob(prices) {
  const env = setup({ slug: `${CANARY}-title`, prices, title: CANARY });
  const name = { GIT_AUTHOR_NAME: CANARY };
  writePack(env, {
    "spec.md": `# ${CANARY}\n\n${CANARY} text.\n`,
    "questions.md": `## Open\n\n## Answered\n\n### Q1: ${CANARY} title\n\n**Answer:** ${CANARY} answer. (user)\n`,
    "review-1.md": `---\ntier: low\nblocking: [F1]\nfindings:\n  F1: blocking\n---\n\n## Verdict\n\n### F1: ${CANARY} finding\n`,
    "spec-review.md": `## Cycle 1 (full)\n\n### Gaps\n\n- ${CANARY} gap.\n`,
    "build.md": `# Rounds\n\n## Round 1\n\n${CANARY} round.\n`,
  });
  stepCommit(env, "spec", at("09:00"), { env: name, subject: `factory 547: ${CANARY} subject\n\n${CANARY} body` });
  codeCommit(env, at("09:30"), { file: `src/${CANARY}.txt`, env: name, subject: `${CANARY} code\n\n${CANARY} body` });
  stepCommit(env, "build", at("09:40"), { env: name, subject: `${CANARY} step` });

  const notNames = [`${CANARY} with spaces`, `${CANARY}/slash`, `${CANARY}${"x".repeat(70)}`];
  const tokens = Object.fromEntries([...notNames.map((m) => [m, tk(100, 100, 0, 0, 0, 1)]), [OPUS, tk(1000, 0, 0, 0, 0, 1)]]);
  writeLog(env, [
    claimL("09:00", { note: CANARY }),
    stopL("10:00", { waiting: CANARY, tokens, origins: { [CANARY]: "human", [h16("x")]: CANARY } }),
    promptL("10:30", true, { prompt: CANARY }),
    startL("10:35", "a1", { agent_type: notNames[0] }),
    agentStopL("10:45", "a1", { agent_type: notNames[1], tokens: { [OPUS]: tk(10, 10, 0, 0, 0, 1) } }),
    startL("10:46", "a2", { agent_type: notNames[2] }),
    agentStopL("10:48", "a2", { agent_type: notNames[2], tokens: {} }),
    stopL("10:50", { stage: CANARY }),
    stopL("11:00", { waiting: `${CANARY}/x` }),
    promptL("11:20", true),
  ]);
  writeLog(env, [claimL("08:00", { stage: CANARY, session: CANARY, note: CANARY }), claimL("08:10", { session: SB, note: CANARY })], 548);
  return env;
}

test("AC17: no canary text reaches the ledger or the output in any fault", () => {
  const goodModels = { [OPUS]: PINNED.models[OPUS] };
  const variants = {
    "a model key and a price": JSON.stringify({ fetched: "2026-12-01", models: { ...goodModels, [CANARY]: { ...PINNED.models[OPUS] }, [SONNET]: { ...PINNED.models[SONNET], input: CANARY } } }),
    "the fetched value": JSON.stringify({ fetched: CANARY, models: goodModels }),
  };
  const faults = {
    none: () => ({}),
    "a log line that is not JSON": (env) => {
      appendFileSync(logPath(env), `{"v":1,"time":${at("10:10")},"event":"stop","x":"${CANARY}\n${CANARY} not json\n`);
      return {};
    },
    "a prices value that is not JSON": (env) => {
      writeState(env, { prices: `{"fetched":"2026-12-01","models":${CANARY}`, title: CANARY });
      return {};
    },
    "state.md missing": (env) => {
      rmSync(statePath(env));
      return {};
    },
    "the pack folder missing": (env) => {
      rmSync(env.pack, { recursive: true });
      return {};
    },
    "git diff failing": () => ({ path: fakeGit("fail") }),
  };
  const passes = ["none", "a log line that is not JSON", "a prices value that is not JSON"];
  for (const [variant, prices] of Object.entries(variants)) {
    for (const [fault, make] of Object.entries(faults)) {
      const what = `AC17, the canary in ${variant}, ${fault}`;
      const env = canaryJob(prices);
      const opts = make(env);
      const r = run(env, at("11:30"), opts);
      const text = existsSync(ledgerPath(env)) ? readFileSync(ledgerPath(env), "utf8") : "";
      for (const [where, s] of [["ledger.md", text], ["stdout", r.stdout], ["stderr", r.stderr]]) {
        assert.ok(!s.toUpperCase().includes("ZZCANARY"), `${what}: the canary reached ${where}`);
      }
      if (passes.includes(fault)) {
        assert.equal(r.status, 0, `${what}: exit ${r.status}`);
        const { fm } = parseLedger(text);
        assert.ok(fm.tokens.models.unknown, `${what}: a model name that is not a name is not counted as unknown`);
        assert.equal(fm.tokens.models.unknown.input, 300, `${what}: unknown input tokens`);
        assert.ok(fm.tokens.subagent_types.other, `${what}: a subagent type that is not a name is not counted as other`);
        near(fm.owner_wait.none, 50, 0.05, `${what}: a waiting value not listed is not counted as none`);
      } else {
        assert.equal(r.status, 1, `${what}: exit ${r.status}`);
        assert.equal(outLines(r).length, 1, `${what}: not one line`);
      }
    }
  }
});

test("AC18: no fault changes the log, the job's state or another pack file", async () => {
  const EARLIER = "---\nv: 1\nid: 547\n---\n# Ledger\n\nAn earlier run.\n";
  const now = at("14:00");
  const make = () => {
    const env = wholeJob();
    writePack(env, { "ledger.md": EARLIER });
    stepCommit(env, "pr", at("13:45"));
    writeLog(env, [claimL("08:00", { session: SB }), stopL("08:10", { session: SB })], 548);
    return env;
  };
  const bytes = (p) => {
    try {
      return readFileSync(p, "latin1");
    } catch {
      return null;
    }
  };
  const restore = (env) => spawnSync("chmod", ["-R", "u+rwX", join(env.root, "factory"), env.pack]);
  const capture = (env) => {
    const pack = snapshot(env.pack);
    if (pack["ledger.md"] !== "<dir>") delete pack["ledger.md"];
    return { log: bytes(logPath(env)), other: bytes(logPath(env, 548)), state: bytes(statePath(env)), pack };
  };
  const temps = (env) => (existsSync(jobState(env)) ? readdirSync(jobState(env)).filter((n) => n.startsWith("ledger.md.tmp-")) : []);
  const newLedger = (env, what) => {
    const { fm, body } = readLedger(env);
    assert.equal(fm.v, 1, `${what}: not a whole new ledger`);
    for (const k of KEYS) assert.ok(k in fm, `${what}: the new ledger has no ${k}`);
    assert.match(body, /# Ledger/, `${what}: the new ledger has no body`);
  };
  const after = (env, before, what) => {
    restore(env);
    const now2 = capture(env);
    assert.equal(now2.log, before.log, `${what}: the job log changed`);
    assert.equal(now2.other, before.other, `${what}: the other job's log changed`);
    assert.equal(now2.state, before.state, `${what}: state.md changed`);
    assert.deepEqual(now2.pack, before.pack, `${what}: a pack file other than ledger.md changed, or a file was added`);
    assert.deepEqual(temps(env), [], `${what}: a temporary file is left in factory/state/<id>/`);
  };
  const failing = (r, env, what, earlier = EARLIER) => {
    assert.equal(r.status, 1, `${what}: exit ${r.status}: ${r.out.slice(0, 300)}`);
    assert.equal(outLines(r).length, 1, `${what}: not one line: ${r.out.slice(0, 300)}`);
    if (earlier !== null) assert.equal(bytes(ledgerPath(env)), earlier, `${what}: ledger.md is not the earlier file`);
  };

  // The log unreadable: a new ledger with the four log keys partial.
  {
    const env = make();
    const before = capture(env);
    chmodSync(logPath(env), 0o000);
    const r = run(env, now);
    restore(env);
    chmodSync(logPath(env), 0o644);
    assert.equal(r.status, 0, `the log unreadable: exit ${r.status}: ${r.out.slice(0, 300)}`);
    newLedger(env, "the log unreadable");
    for (const k of LOG_KEYS) assert.ok(has(readLedger(env).fm, k), `the log unreadable: ${k} not partial`);
    after(env, before, "the log unreadable");
  }

  // The other job's log unreadable: a new ledger with owner wait and machine time partial.
  {
    const env = make();
    const before = capture(env);
    chmodSync(logPath(env, 548), 0o000);
    const r = run(env, now);
    chmodSync(logPath(env, 548), 0o644);
    assert.equal(r.status, 0, `the other log unreadable: exit ${r.status}: ${r.out.slice(0, 300)}`);
    newLedger(env, "the other log unreadable");
    const fm = readLedger(env).fm;
    assert.ok(has(fm, "owner_wait") && has(fm, "machine_minutes"), `the other log unreadable: partial ${fm.partial}`);
    after(env, before, "the other log unreadable");
  }

  // Faults that end the run: no new ledger, one line, exit 1.
  const failures = {
    "state.md missing": (env) => {
      rmSync(statePath(env));
      return {};
    },
    "factory/state/<id>/ read-only": (env) => {
      chmodSync(jobState(env), 0o555);
      return {};
    },
    "the pack folder read-only": (env) => {
      chmodSync(env.pack, 0o555);
      return {};
    },
    "git diff failing": () => ({ path: fakeGit("fail") }),
    "a git call past its time limit": () => ({ path: fakeGit("sleep"), extra: { FACTORY_LEDGER_GIT_TIMEOUT_MS: "500" } }),
  };
  for (const [name, fault] of Object.entries(failures)) {
    const env = make();
    const opts = fault(env);
    const before = capture(env);
    const r = run(env, now, opts);
    restore(env);
    failing(r, env, name);
    if (name === "a git call past its time limit") assert.ok(r.ms < 15_000, `${name}: the run took ${r.ms} ms`);
    after(env, before, name);
  }

  // A folder that holds a file where ledger.md goes.
  {
    const env = make();
    rmSync(ledgerPath(env));
    mkdirSync(ledgerPath(env));
    writeFileSync(join(ledgerPath(env), "inside.md"), "a file in the folder\n");
    const before = capture(env);
    const r = run(env, now);
    failing(r, env, "a folder where ledger.md goes", null);
    after(env, before, "a folder where ledger.md goes");
    assert.equal(readFileSync(join(ledgerPath(env), "inside.md"), "utf8"), "a file in the folder\n");
  }

  // Two runs started at the same moment.
  {
    const env = make();
    const before = capture(env);
    const [a, b] = await Promise.all([runAsyncLedger(env, now), runAsyncLedger(env, now)]);
    for (const [n, r] of [["first", a], ["second", b]]) {
      assert.ok(r.status === 0 || r.status === 1, `two runs, the ${n}: exit ${r.status}`);
      if (r.status === 1) assert.equal(outLines(r).length, 1, `two runs, the ${n}: not one line`);
    }
    assert.ok(a.status === 0 || b.status === 0, "two runs: neither wrote a ledger");
    newLedger(env, "two runs");
    after(env, before, "two runs");
  }

  // A temporary file left by a killed run, whose process is not running.
  {
    const env = make();
    const dead = spawnSync(process.execPath, ["-e", "process.exit(0)"]).pid;
    const stale = join(jobState(env), `ledger.md.tmp-${dead}`);
    writeFileSync(stale, "half a ledger");
    const before = capture(env);
    const r = run(env, now);
    assert.equal(r.status, 0, `a stale temporary file: exit ${r.status}: ${r.out.slice(0, 300)}`);
    newLedger(env, "a stale temporary file");
    assert.ok(!existsSync(stale), "the stale temporary file is still there");
    after(env, before, "a stale temporary file");
  }
});

test("AC20: a large log and a long branch finish within 5 s", { timeout: 300_000 }, () => {
  const env = setup();
  // 200 commits: every fifth a step commit with a trailer, the rest builder commits.
  const parent = git(env.root, ["rev-parse", "origin/main"]);
  let stream = "";
  for (let i = 0; i < 200; i++) {
    const secs = Math.floor((at("08:00") + i * M) / 1000);
    const stage = i % 5 === 0 ? STAGES[(i / 5) % STAGES.length] : null;
    const path = stage ? `docs/factory/${ID}-${SLUG}/progress.md` : `src/f${i % 10}.txt`;
    const msg = stage ? `factory ${ID}: step ${i}\n\nFactory-Stage: ${stage}\n` : `build: code ${i}\n`;
    const content = `commit ${i}\n`;
    stream += `commit refs/heads/bulk\nauthor t <t@t> ${secs} +0000\ncommitter t <t@t> ${secs} +0000\ndata ${Buffer.byteLength(msg)}\n${msg}`;
    if (i === 0) stream += `from ${parent}\n`;
    stream += `M 100644 inline ${path}\ndata ${Buffer.byteLength(content)}\n${content}\n`;
  }
  execFileSync("git", ["-C", env.root, "fast-import", "--quiet"], { input: stream, env: gitEnv() });
  git(env.wt, ["reset", "-q", "--hard", "bulk"]);
  assert.equal(git(env.wt, ["rev-list", "--count", "origin/main..HEAD"]), "200");

  // 20,000 lines in the job's log, from 08:00, 0.5 s apart.
  const start = at("08:00");
  const out = [];
  for (let i = 0; i < 20_000; i++) {
    const t = start + i * 500;
    const k = i % 5;
    if (k === 0) out.push({ v: 1, time: t, event: "prompt", session: SA, stage: "build", waiting: null, owner: true, prompt: h16(`p${i}`) });
    else if (k === 1) out.push({ v: 1, time: t, event: "agent-start", session: SA, stage: "build", waiting: null, agent: h8(`a${i % 7}`), agent_type: "factory-builder" });
    else if (k === 2) out.push({ v: 1, time: t, event: "agent-stop", session: SA, stage: "build", waiting: null, agent: h8(`a${(i - 1) % 7}`), agent_type: "factory-builder", tokens: { [OPUS]: tk(10, 20, 30, 0, 0, 1) } });
    else if (k === 3) out.push({ v: 1, time: t, event: "stop", session: SA, stage: "build", waiting: "questions", tokens: { [SONNET]: tk(5, 5, 5, 5, 5, 1) } });
    else out.push({ v: 1, time: t, event: "claim", session: SA, stage: "build", waiting: null });
  }
  writeLog(env, out);
  for (const other of [548, 549]) {
    const lines = [];
    for (let i = 0; i < 20_000; i++) lines.push({ v: 1, time: start + i * 500 + 250, event: i % 2 ? "stop" : "claim", session: SB, stage: "build", waiting: null });
    writeLog(env, lines, other);
  }

  const r = run(env, start + 20_000 * 500);
  assert.equal(r.status, 0, `exit ${r.status}: ${r.out.slice(0, 300)}`);
  assert.ok(existsSync(ledgerPath(env)), "no ledger.md");
  assert.ok(r.ms < 5_000, `the run took ${r.ms} ms`);
});
