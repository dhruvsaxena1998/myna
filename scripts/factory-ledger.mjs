// `pnpm factory:ledger <id>` (issue #547): computes a factory job's ledger, `ledger.md` in its pack, from the step
// commits' `Factory-Stage` trailers, the job log and the pack. Run from the job's worktree. Reads the job logs,
// state.md, git and the pack only, and writes ledger.md through a temporary file in factory/state/<id>/ and a rename.
// Holds no text: every value it keeps is a number, a hash it only compares, or a name. Prints one line; exits 1 when
// it writes nothing. Node's built-in modules only. Format: .claude/skills/factory/formats/ledger.md.
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, renameSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { NAME, STAGES, WAITING, field, frontmatter, mainCheckout, stateRoot } from "./factory-state.mjs";

const REASONS = [...WAITING, "none"];
const FIELDS = ["input", "output", "cache_read", "cache_write_5m", "cache_write_1h", "calls"];
const PRICED = FIELDS.filter((f) => f !== "calls");
const EVENTS = ["claim", "stop", "prompt", "agent-start", "agent-stop"];
const LOG_KEYS = ["owner_wait", "machine_minutes", "tokens", "cost"];
const PARTIAL_ORDER = ["stage_minutes", "owner_wait", "machine_minutes", "tokens", "cost", "blocking_findings"];
const HEX8 = /^[0-9a-f]{8}$/;
const HEX16 = /^[0-9a-f]{16}$/;
const M = 60_000;
// FACTORY_LEDGER_GIT_TIMEOUT_MS exists only for the tests, as FACTORY_LEDGER_NOW does.
const GIT_TIMEOUT = Number(process.env.FACTORY_LEDGER_GIT_TIMEOUT_MS) > 0 ? Number(process.env.FACTORY_LEDGER_GIT_TIMEOUT_MS) : 30_000;

let step = "start";
let tmpPath = null;

// Removes the run's own temporary file, a file only.
function dropTmp() {
  if (!tmpPath) return;
  try {
    unlinkSync(tmpPath);
  } catch {}
}

// One fixed line, never an input value or an error message.
function fail(why) {
  dropTmp();
  console.error(`ledger: ${why}`);
  process.exit(1);
}
process.on("uncaughtException", () => fail(`failed at ${step}`));
process.on("unhandledRejection", () => fail(`failed at ${step}`));

const gitEnv = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));

// A git command that reads, never through a shell. Its stdout, or null when it fails or runs past its time limit.
function git(cwd, args) {
  const r = spawnSync("git", ["-C", cwd, ...args], { encoding: "utf8", env: gitEnv, timeout: GIT_TIMEOUT, stdio: ["ignore", "pipe", "pipe"], maxBuffer: 256 * 1024 * 1024 });
  return r.status === 0 && typeof r.stdout === "string" ? r.stdout : null;
}

function mustGit(cwd, args) {
  const out = git(cwd, args);
  if (out === null) throw new Error("git");
  return out;
}

const read = (path) => {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
};

const isInt = (v) => Number.isInteger(v);
const count = (v) => (Number.isInteger(v) && v >= 0 ? v : 0);
const zeroTokens = () => Object.fromEntries(FIELDS.map((f) => [f, 0]));

// ---------------------------------------------------------------------------------------------------------------------
// Finding the job (AC16).

const id = process.argv[2] ?? "";
if (!/^\d+$/.test(id)) fail("the id is not a number");
const top = git(process.cwd(), ["rev-parse", "--show-toplevel"]);
if (top === null) fail("not in a git repository");
const root = top.trim();
const main = mainCheckout(root);
if (!main) fail("not in a git repository");
const jobDir = join(stateRoot(main), id);
const stateText = read(join(jobDir, "state.md"));
if (stateText === null) fail(`no state.md for job ${id}`);
let packs = [];
try {
  packs = readdirSync(join(root, "docs/factory"), { withFileTypes: true }).filter((d) => d.isDirectory() && d.name.startsWith(`${id}-`));
} catch {}
if (packs.length !== 1) fail(packs.length ? `more than one pack folder for job ${id}` : `no pack folder for job ${id}`);
const packRel = `docs/factory/${packs[0].name}`;
const pack = join(root, packRel);
if (git(root, ["rev-parse", "--verify", "-q", "origin/main"]) === null) fail("no origin/main");
const rawCommits = git(root, ["log", "--reverse", "--topo-order", "-z", "--name-only", "--format=%x01%H%x00%at%x00%(trailers:key=Factory-Stage,valueonly,separator=%x2C)", "origin/main..HEAD"]);
if (rawCommits === null) fail("can't read the job branch");
if (!rawCommits.includes("\x01")) fail("no commit on the job branch");

const envNow = Number(process.env.FACTORY_LEDGER_NOW);
const now = process.env.FACTORY_LEDGER_NOW && Number.isFinite(envNow) ? envNow : Date.now();

function run() {
  const partial = new Set();

  step = "the commits";
  const stages = stageMinutes(rawCommits, partial);
  const head = mustGit(root, ["rev-parse", "HEAD"]).trim();
  if (!/^[0-9a-f]{40}$/.test(head)) throw new Error("head");

  step = "the log";
  const log = readLog(stages.start, partial);
  const time = walk(log.lines, log.claims, stages.start, partial);

  step = "the prices";
  const prices = pinnedPrices(stateText);
  const money = tokensAndCost(log.lines, prices, partial);

  step = "the pack";
  const counts = packCounts(partial);

  step = "the size";
  const size = changeSize();

  step = "the write";
  const list = PARTIAL_ORDER.filter((k) => partial.has(k));
  const text = render({ stages, head, time, prices, money, counts, size, partial: list });
  removeStaleTemps();
  tmpPath = join(jobDir, `ledger.md.tmp-${process.pid}`);
  writeFileSync(tmpPath, text);
  renameSync(tmpPath, join(pack, "ledger.md"));
  tmpPath = null;
  console.log(`ledger: wrote ledger.md for job ${id}`);
}

// ---------------------------------------------------------------------------------------------------------------------
// Stage minutes (AC1 to AC3).

function stageMinutes(raw, partial) {
  const commits = raw
    .split("\x01")
    .slice(1)
    .map((chunk) => {
      const parts = chunk.split("\0");
      const values = (parts[2] ?? "").split(",").map((v) => v.trim()).filter(Boolean);
      const paths = parts.slice(3).map((p) => p.replace(/^\n+/, "")).filter(Boolean);
      return {
        at: Number(parts[1]) * 1000,
        stage: values.length ? values[values.length - 1] : null,
        packOnly: paths.length > 0 && paths.every((p) => p.startsWith(`${packRel}/`)),
      };
    });
  const start = commits[0].at;
  const trailer = [];
  commits.forEach((c, i) => {
    if (c.stage !== null && STAGES.includes(c.stage)) trailer.push(c);
    else if (c.stage !== null || c.packOnly || i === 0) partial.add("stage_minutes");
  });
  if (!trailer.length) partial.add("stage_minutes");
  trailer.sort((a, b) => a.at - b.at);
  const ms = Object.fromEntries(STAGES.map((s) => [s, 0]));
  trailer.forEach((c, i) => {
    const end = i + 1 < trailer.length ? trailer[i + 1].at : now;
    ms[c.stage] += Math.max(0, end - c.at);
  });
  return { start, ms };
}

// ---------------------------------------------------------------------------------------------------------------------
// The log (AC8).

// The whole lines of a log file: a last line with no newline after it may still be written, and is left out.
function wholeLines(text) {
  const lines = text.split("\n");
  lines.pop();
  return lines;
}

function readLog(start, partial) {
  const lines = [];
  const text = read(join(jobDir, "log.jsonl"));
  if (text === null) for (const k of LOG_KEYS) partial.add(k);
  else {
    wholeLines(text).forEach((raw, n) => {
      const l = keep(raw);
      if (l === null) for (const k of LOG_KEYS) partial.add(k);
      else if (l.time <= now) lines.push({ ...l, n });
    });
  }
  lines.sort((a, b) => a.time - b.time || a.n - b.n);
  if (!lines.length || lines[0].time > start) for (const k of LOG_KEYS) partial.add(k);
  return { lines, claims: otherClaims(partial) };
}

// The fields of a log line the ledger uses, each a number, a hash or a name; null for a line it skips.
function keep(raw) {
  let o;
  try {
    o = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!o || typeof o !== "object" || Array.isArray(o)) return null;
  if (!isInt(o.v) || o.v < 1 || !isInt(o.time) || !EVENTS.includes(o.event) || !STAGES.includes(o.stage)) return null;
  const origins = {};
  if (o.origins && typeof o.origins === "object") {
    for (const [k, v] of Object.entries(o.origins)) if (HEX16.test(k) && typeof v === "string" && NAME.test(v)) origins[k] = v;
  }
  return {
    time: o.time,
    event: o.event,
    session: typeof o.session === "string" && HEX8.test(o.session) ? o.session : null,
    stage: o.stage,
    waiting: WAITING.includes(o.waiting) ? o.waiting : null,
    owner: o.owner === true,
    prompt: typeof o.prompt === "string" && HEX16.test(o.prompt) ? o.prompt : null,
    origins,
    agent: typeof o.agent === "string" && HEX8.test(o.agent) ? o.agent : null,
    agentType: typeof o.agent_type === "string" && NAME.test(o.agent_type) ? o.agent_type : "other",
    tokens: keepTokens(o.tokens),
  };
}

// Per model name (`unknown` when the key is not a name): the six counts, and `above` per positive threshold.
function keepTokens(t) {
  const out = {};
  if (!t || typeof t !== "object" || Array.isArray(t)) return out;
  const counts = (x) => Object.fromEntries(FIELDS.map((f) => [f, count(x?.[f])]));
  for (const [key, v] of Object.entries(t)) {
    if (!v || typeof v !== "object") continue;
    const model = NAME.test(key) ? key : "unknown";
    const e = (out[model] ??= { ...zeroTokens(), above: {} });
    const c = counts(v);
    for (const f of FIELDS) e[f] += c[f];
    if (v.above && typeof v.above === "object") {
      for (const [th, a] of Object.entries(v.above)) {
        if (!/^[1-9]\d*$/.test(th) || !a || typeof a !== "object") continue;
        const ea = (e.above[th] ??= zeroTokens());
        const ca = counts(a);
        for (const f of FIELDS) ea[f] += ca[f];
      }
    }
  }
  return out;
}

// The `claim` lines of the other jobs' logs, `time` and `session` only (Q34, Q36).
function otherClaims(partial) {
  const claims = [];
  let names = [];
  try {
    names = readdirSync(stateRoot(main)).filter((n) => /^\d+$/.test(n) && n !== id);
  } catch {}
  const mark = () => {
    partial.add("owner_wait");
    partial.add("machine_minutes");
  };
  for (const n of names) {
    let text;
    try {
      text = readFileSync(join(stateRoot(main), n, "log.jsonl"), "utf8");
    } catch (e) {
      if (e?.code !== "ENOENT") mark();
      continue;
    }
    for (const raw of wholeLines(text)) {
      let o;
      try {
        o = JSON.parse(raw);
      } catch {
        mark();
        continue;
      }
      if (!o || typeof o !== "object" || !isInt(o.time) || !EVENTS.includes(o.event) || typeof o.session !== "string" || !HEX8.test(o.session)) {
        mark();
        continue;
      }
      if (o.event === "claim" && o.time <= now) claims.push({ time: o.time, session: o.session });
    }
  }
  return claims.sort((a, b) => a.time - b.time);
}

// ---------------------------------------------------------------------------------------------------------------------
// Owner wait, machine time and unknown (AC4 to AC9): one walk that puts each moment from the job start to now in one
// bucket. A gap (the turn ended, no subagent run open) goes to the bucket of the line that ends it.

function walk(lines, claims, start, partial) {
  const acc = { owner: 0, machine: 0, unknown: 0, reason: Object.fromEntries(REASONS.map((r) => [r, 0])), stage: Object.fromEntries(STAGES.map((s) => [s, 0])) };
  const lost = () => {
    partial.add("owner_wait");
    partial.add("machine_minutes");
  };
  const clip = (a, b) => Math.max(0, Math.min(b, now) - Math.max(a, start));

  if (!lines.length) {
    acc.unknown += Math.max(0, now - start);
    return acc;
  }

  // A prompt's origin from any stop line (#545 Q43).
  const origins = new Map();
  for (const l of lines) if (l.event === "stop") for (const [k, v] of Object.entries(l.origins)) origins.set(k, v);
  const typed = (l) => (l.prompt !== null && origins.has(l.prompt) ? origins.get(l.prompt) === "human" : l.owner);

  // A run is bounded when its agent's next line after the start is an agent-stop. Otherwise its end was lost, and it
  // counts as open, unbounded, up to the agent's next start or the end of the log.
  const bounded = new Map();
  const lastOf = new Map();
  lines.forEach((l, i) => {
    if (l.agent === null || (l.event !== "agent-start" && l.event !== "agent-stop")) return;
    const prev = lastOf.get(l.agent);
    if (prev !== undefined && lines[prev].event === "agent-start") bounded.set(prev, l.event === "agent-stop");
    lastOf.set(l.agent, i);
  });

  let running = true; // the foreman's turn
  let turnStart = null;
  let turnSession = null;
  let orphan = false; // the turn's record ended at another job's claim, up to the next prompt or claim (Q34)
  let segs = []; // the current turn's spans: [from, to, a bounded run open]
  const runs = new Map(); // agent to whether its open run is bounded
  let openBounded = 0;
  let openUnbounded = 0;
  const started = new Set();
  let lastStop = null;
  let gap = null;
  let prev = lines[0].time;
  acc.unknown += clip(start, prev);

  const account = (a, b) => {
    const d = clip(a, b);
    if (d <= 0) return;
    if (orphan) {
      if (openBounded) acc.machine += d;
      else {
        acc.unknown += d;
        lost();
      }
    } else if (running) segs.push([a, b, openBounded > 0]);
    else if (openBounded) acc.machine += d;
    else if (gap) gap.d += d;
    else {
      acc.unknown += d;
      lost();
    }
  };
  // Ends the turn's spans: machine time, or, when its end was not recorded, unknown except where a bounded run covers it.
  const closeTurn = (recorded) => {
    for (const [a, b, covered] of segs) {
      if (recorded || covered) acc.machine += clip(a, b);
      else acc.unknown += clip(a, b);
    }
    if (!recorded) lost();
    segs = [];
  };
  const startTurn = (l) => {
    running = true;
    orphan = false;
    turnStart = l.time;
    turnSession = l.session;
    segs = [];
  };
  const idle = () => !running && !orphan && openBounded + openUnbounded === 0;
  const openGap = (l) => {
    gap = { d: 0, reason: lastStop?.reason ?? "none", stage: lastStop?.stage ?? l.stage };
  };
  const endGap = (bucket) => {
    if (!gap) return;
    if (bucket === "owner") {
      acc.owner += gap.d;
      acc.reason[gap.reason] += gap.d;
      acc.stage[gap.stage] += gap.d;
    } else if (bucket === "machine") acc.machine += gap.d;
    else {
      acc.unknown += gap.d;
      lost();
    }
    gap = null;
  };

  const own = (l, i) => {
    switch (l.event) {
      case "prompt":
      case "claim": {
        if (orphan) startTurn(l);
        else if (running) {
          if (turnStart === null) {
            closeTurn(true);
            startTurn(l);
          } else if (l.event === "claim" && l.session !== null && l.session === turnSession) {
            // The foreman claims in the turn the owner's message started: nothing changes.
          } else {
            // A prompt, or another session's claim, before the turn's stop: its end was not recorded (Q19, Q32, Q59).
            closeTurn(false);
            startTurn(l);
          }
        } else {
          endGap(l.event === "claim" || typed(l) ? "owner" : "machine");
          startTurn(l);
        }
        break;
      }
      case "stop": {
        if (!orphan && running) {
          closeTurn(true);
          running = false;
        } else endGap("owner"); // no prompt or claim since the last stop: an owner's `!` command (Q56)
        lastStop = { stage: l.stage, reason: l.waiting ?? "none" };
        if (idle()) openGap(l);
        break;
      }
      case "agent-start": {
        if (l.agent === null) break;
        if (runs.has(l.agent)) {
          if (runs.get(l.agent)) openBounded--;
          else openUnbounded--;
        }
        const b = bounded.get(i) === true;
        runs.set(l.agent, b);
        if (b) openBounded++;
        else openUnbounded++;
        started.add(l.agent);
        endGap("machine");
        break;
      }
      case "agent-stop": {
        if (l.agent !== null && runs.has(l.agent)) {
          runs.delete(l.agent);
          openBounded--;
          if (idle()) openGap(l);
        } else if (l.agent === null || !started.has(l.agent)) {
          // Its start was lost: the gap it ends is unknown, and a new one starts.
          lost();
          if (gap) {
            endGap("unknown");
            openGap(l);
          }
        }
        // Otherwise a repeat stop (#545 Q44, Q45), which changes nothing.
        break;
      }
    }
  };
  // Another job's claim by the session that started the running turn ends the turn's record (Q34).
  const other = (cl) => {
    if (!orphan && running && turnStart !== null && turnSession !== null && cl.time > turnStart && cl.session === turnSession) {
      closeTurn(false);
      orphan = true;
    }
  };

  let c = 0;
  const upTo = (t) => {
    while (c < claims.length && claims[c].time < t) {
      account(prev, claims[c].time);
      prev = Math.max(prev, claims[c].time);
      other(claims[c++]);
    }
  };
  lines.forEach((l, i) => {
    upTo(l.time);
    account(prev, l.time);
    prev = Math.max(prev, l.time);
    own(l, i);
  });
  upTo(Infinity);
  account(prev, now);
  if (!orphan && running) closeTurn(true);
  endGap("unknown");
  return acc;
}

// ---------------------------------------------------------------------------------------------------------------------
// Tokens and cost (AC10 to AC12).

// The job's pinned prices from state.md's `prices` line; null when there is no table (`prices: none` in the ledger).
function pinnedPrices(text) {
  const fm = frontmatter(text);
  const raw = fm ? field(fm, "prices") : undefined;
  if (raw === undefined || raw === "none") return null;
  let o;
  try {
    o = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!o || typeof o !== "object" || typeof o.fetched !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(o.fetched)) return null;
  const price = (x) => (typeof x === "number" && Number.isFinite(x) && x >= 0 ? x : undefined);
  const fields = (x) => Object.fromEntries(PRICED.map((f) => [f, price(x?.[f])]));
  const models = new Map();
  if (o.models && typeof o.models === "object") {
    for (const [name, m] of Object.entries(o.models)) {
      if (!NAME.test(name) || !m || typeof m !== "object") continue;
      const tiers = [];
      if (m.above && typeof m.above === "object") {
        for (const [th, p] of Object.entries(m.above)) if (/^[1-9]\d*$/.test(th)) tiers.push({ th, at: Number(th), prices: fields(p) });
      }
      tiers.sort((a, b) => a.at - b.at);
      models.set(name, { base: fields(m), tiers });
    }
  }
  return { fetched: o.fetched, models };
}

function tokensAndCost(lines, prices, partial) {
  const tokens = { total: zeroTokens(), stages: {}, models: {}, subagent_types: {} };
  const cost = { total: 0, stages: {}, models: {}, subagent_types: {} };
  const unpriced = () => partial.add("cost");
  // The dollars of the priced counts `n` at the prices `p`; a count above 0 with no price adds nothing and marks the cost.
  const dollars = (n, p) => {
    let s = 0;
    for (const f of PRICED) {
      if (n[f] <= 0) continue;
      if (p?.[f] === undefined) unpriced();
      else s += (n[f] * p[f]) / 1_000_000;
    }
    return s;
  };
  const minus = (a, b) => Object.fromEntries(PRICED.map((f) => [f, Math.max(0, a[f] - (b ? b[f] : 0))]));
  for (const l of lines) {
    if (l.event !== "stop" && l.event !== "agent-stop") continue;
    const type = l.event === "stop" ? "foreman" : l.agentType;
    for (const [model, t] of Object.entries(l.tokens)) {
      if (FIELDS.every((f) => t[f] === 0)) continue;
      const keys = [["stages", l.stage], ["models", model], ["subagent_types", type]];
      for (const [part, key] of keys) {
        const e = (tokens[part][key] ??= zeroTokens());
        for (const f of FIELDS) e[f] += t[f];
      }
      for (const f of FIELDS) tokens.total[f] += t[f];

      // Base prices on the total minus the lowest tier's `above`; each tier's on its `above` minus the next one's (A3).
      let usd = 0;
      const table = prices?.models.get(model);
      if (PRICED.some((f) => t[f] > 0)) {
        if (!table) unpriced();
        else if (table.tiers.some((x) => !t.above[x.th])) {
          unpriced();
          usd = dollars(t, table.base);
        } else {
          const tiers = table.tiers;
          usd = dollars(minus(t, tiers.length ? t.above[tiers[0].th] : null), table.base);
          tiers.forEach((x, i) => {
            usd += dollars(minus(t.above[x.th], i + 1 < tiers.length ? t.above[tiers[i + 1].th] : null), x.prices);
          });
        }
      }
      cost.total += usd;
      for (const [part, key] of keys) cost[part][key] = (cost[part][key] ?? 0) + usd;
    }
  }
  return { tokens, cost };
}

// ---------------------------------------------------------------------------------------------------------------------
// Pack counts and size (AC13, AC14). Only numbers leave these: no heading, title or path.

function packCounts(partial) {
  const text = (name) => read(join(pack, name)) ?? "";
  const lines = (name, re) => text(name).split("\n").filter((l) => re.test(l)).length;
  const blocking = {};
  let names = [];
  try {
    names = readdirSync(pack);
  } catch {}
  for (const name of names) {
    const m = /^review-(\d+)\.md$/.exec(name);
    if (!m) continue;
    const fm = frontmatter(text(name));
    const line = fm ? fm.lines.slice(1, fm.close).find((l) => l.startsWith("blocking:")) : undefined;
    const list = line === undefined ? null : /^blocking:\s*\[([^\]]*)\]\s*(#.*)?$/.exec(line);
    if (!list) partial.add("blocking_findings");
    else blocking[String(Number(m[1]))] = list[1].split(",").filter((x) => x.trim() !== "").length;
  }
  return {
    spec_review_cycles: lines("spec-review.md", /^## Cycle \d+/),
    build_rounds: lines("build.md", /^## Round \d+/),
    blocking_findings: Object.fromEntries(Object.entries(blocking).sort((a, b) => Number(a[0]) - Number(b[0]))),
    questions: questionCounts(text("questions.md")),
  };
}

function questionCounts(text) {
  const q = { total: 0, owner: 0, spec_review: 0, parent: 0, other: 0, open: 0, superseded: 0 };
  const lines = text.split("\n");
  const heading = (l) => /^#{2,3} /.test(l);
  let open = false;
  for (let i = 0; i < lines.length; i++) {
    const section = /^## (.+)$/.exec(lines[i]);
    if (section) {
      open = section[1].trim() === "Open";
      continue;
    }
    if (!/^### Q\d+:/.test(lines[i])) continue;
    q.total++;
    if (/\[superseded by Q\d+\]\s*$/.test(lines[i])) q.superseded++;
    if (open) {
      q.open++;
      continue;
    }
    // The answerer is the last parenthesis of the entry's `**Answer:**` paragraph.
    let answer = null;
    for (let j = i + 1; j < lines.length && !heading(lines[j]); j++) {
      if (!lines[j].startsWith("**Answer:**")) continue;
      answer = "";
      for (let k = j; k < lines.length && lines[k].trim() !== "" && !heading(lines[k]); k++) answer += ` ${lines[k]}`;
      break;
    }
    const parens = answer === null ? [] : [...answer.matchAll(/\(([^()]*)\)/g)];
    const by = parens.length ? parens[parens.length - 1][1].trim() : null;
    if (by === "user") q.owner++;
    else if (by === "enrich") q.spec_review++;
    else if (by !== null && /^from #\d+$/.test(by)) q.parent++;
    else q.other++;
  }
  return q;
}

function changeSize() {
  const base = mustGit(root, ["merge-base", "origin/main", "HEAD"]).trim();
  const parts = mustGit(root, ["diff", "--numstat", "-z", "-M", base, "HEAD", "--", ".", `:(exclude)${packRel}`]).split("\0");
  const size = { files: 0, added: 0, removed: 0 };
  for (let i = 0; i < parts.length; i++) {
    const m = /^\n?(-|\d+)\t(-|\d+)\t(.*)$/s.exec(parts[i]);
    if (!m) continue;
    size.files++;
    if (m[1] !== "-") size.added += Number(m[1]);
    if (m[2] !== "-") size.removed += Number(m[2]);
    if (m[3] === "") i += 2; // a rename: its two paths follow
  }
  return size;
}

// ---------------------------------------------------------------------------------------------------------------------
// The file (AC15, AC18, AC19).

// Deletes the `ledger.md.tmp-<pid>` files in factory/state/<id>/ whose process is not running, files only.
function removeStaleTemps() {
  let names = [];
  try {
    names = readdirSync(jobDir);
  } catch {
    return;
  }
  for (const name of names) {
    const m = /^ledger\.md\.tmp-(\d+)$/.exec(name);
    if (!m || Number(m[1]) === process.pid || alive(Number(m[1]))) continue;
    try {
      if (statSync(join(jobDir, name)).isFile()) unlinkSync(join(jobDir, name));
    } catch {}
  }
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e?.code === "EPERM";
  }
}

const min1 = (ms) => Math.round((ms / M) * 10) / 10;
const usd4 = (x) => Math.round(x * 10_000) / 10_000;
const tok = (t) => Object.fromEntries(FIELDS.map((f) => [f, t[f]]));
const byName = (o, f) => Object.fromEntries(Object.keys(o).sort().map((k) => [k, f(o[k])]));
const byStage = (o, f) => Object.fromEntries(STAGES.filter((k) => k in o).map((k) => [k, f(o[k])]));

function render({ stages, head, time, prices, money, counts, size, partial }) {
  const mark = (s, key) => (partial.includes(key) ? `${s} (partial)` : s);
  const minutes = { total: min1(Math.max(0, now - stages.start)), owner_wait: min1(time.owner), machine: min1(time.machine), unknown: min1(time.unknown) };
  const stageRows = Object.fromEntries(STAGES.map((s) => [s, { minutes: min1(stages.ms[s]), owner_wait: min1(time.stage[s]) }]));
  const ownerWait = Object.fromEntries(REASONS.map((r) => [r, min1(time.reason[r])]));
  const t = money.tokens;
  const tokens = { total: tok(t.total), stages: byStage(t.stages, tok), models: byName(t.models, tok), subagent_types: byName(t.subagent_types, tok) };
  const c = money.cost;
  const cost = { total: usd4(c.total), stages: byStage(c.stages, usd4), models: byName(c.models, usd4), subagent_types: byName(c.subagent_types, usd4) };
  const fm = [
    "---",
    "v: 1",
    `id: ${Number(id)}`,
    `computed: ${JSON.stringify(new Date(now).toISOString())}`,
    `started: ${JSON.stringify(new Date(stages.start).toISOString())}`,
    `head: ${JSON.stringify(head)}`,
    `prices: ${prices ? JSON.stringify(prices.fetched) : "none"}`,
    `partial: [${partial.join(", ")}]`,
    `minutes: ${JSON.stringify(minutes)}`,
    `stages: ${JSON.stringify(stageRows)}`,
    `owner_wait: ${JSON.stringify(ownerWait)}`,
    `tokens: ${JSON.stringify(tokens)}`,
    `cost: ${JSON.stringify(cost)}`,
    `counts: ${JSON.stringify(counts)}`,
    `size: ${JSON.stringify(size)}`,
    "---",
  ];

  const $ = (x) => `$${x.toFixed(2)}`;
  const tokensIn = (x) => x.input + x.cache_read + x.cache_write_5m + x.cache_write_1h;
  const none = zeroTokens();
  const row = (cells) => `| ${cells.join(" | ")} |`;
  const header = (cells) => [row(cells), row(cells.map(() => "---"))];
  const tokenHeader = ["Input", "Output", "Cache read", "Cache write 5m", "Cache write 1h", "Calls", "Cost"];
  const named = (part) =>
    [...new Set([...Object.keys(tokens[part]), ...Object.keys(cost[part])])].sort().map((k) => {
      const x = tokens[part][k] ?? none;
      return row([`\`${k}\``, ...FIELDS.map((f) => mark(String(x[f]), "tokens")), mark($(cost[part][k] ?? 0), "cost")]);
    });
  const words = { stage_minutes: "stage minutes", owner_wait: "owner wait", machine_minutes: "machine time", tokens: "tokens", cost: "cost", blocking_findings: "blocking findings" };
  const q = counts.questions;
  const body = [
    "",
    "# Ledger",
    "",
    `${minutes.total} minutes in total: ${mark(String(minutes.owner_wait), "owner_wait")} waiting on the owner, ${mark(String(minutes.machine), "machine_minutes")} machine time, ${minutes.unknown} unknown. Cost ${mark($(cost.total), "cost")}. Partial: ${partial.length ? partial.map((k) => words[k]).join(", ") : "none"}.`,
    "",
    "## Stages",
    "",
    ...header(["Stage", "Minutes", "Owner wait", "Tokens in", "Tokens out", "Cost"]),
    ...STAGES.map((s) => {
      const x = tokens.stages[s] ?? none;
      return row([s, mark(String(stageRows[s].minutes), "stage_minutes"), mark(String(stageRows[s].owner_wait), "owner_wait"), mark(String(tokensIn(x)), "tokens"), mark(String(x.output), "tokens"), mark($(cost.stages[s] ?? 0), "cost")]);
    }),
    "",
    "## Owner wait by reason",
    "",
    ...header(["Reason", "Minutes"]),
    ...REASONS.map((r) => row([r, mark(String(ownerWait[r]), "owner_wait")])),
    "",
    "## Tokens and cost by model",
    "",
    ...header(["Model", ...tokenHeader]),
    ...named("models"),
    "",
    "## Tokens and cost by subagent type",
    "",
    ...header(["Subagent type", ...tokenHeader]),
    ...named("subagent_types"),
    "",
    "## Counts",
    "",
    ...header(["Count", "Value"]),
    row(["Spec review cycles", String(counts.spec_review_cycles)]),
    row(["Build rounds", String(counts.build_rounds)]),
    ...Object.entries(counts.blocking_findings).map(([n, v]) => row([`Blocking findings, round ${n}`, mark(String(v), "blocking_findings")])),
    row(["Questions in total", String(q.total)]),
    row(["Questions answered by the owner", String(q.owner)]),
    row(["Questions answered by the spec review", String(q.spec_review)]),
    row(["Questions answered from the parent issue", String(q.parent)]),
    row(["Questions answered other ways", String(q.other)]),
    row(["Questions open", String(q.open)]),
    row(["Questions superseded", String(q.superseded)]),
    "",
    "## Size",
    "",
    ...header(["Files", "Lines added", "Lines removed"]),
    row([String(size.files), String(size.added), String(size.removed)]),
    "",
  ];
  return [...fm, ...body].join("\n");
}

// Run last, after every helper above is defined.
try {
  run();
} catch {
  fail(`failed at ${step}`);
}
