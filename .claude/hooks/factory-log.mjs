// Hook for UserPromptSubmit, Stop, SubagentStart and SubagentStop (issue #545), run by factory-log.sh: appends the
// event to the job log of the factory job this session claimed (scripts/factory-claim.mjs). It keeps numbers, model
// names, agent types and hashes, never text: the prompt and the transcripts are read in memory only. Any failure
// exits 0 and writes nothing for that event; it never prints.
import { closeSync, fstatSync, mkdirSync, openSync, readdirSync, readFileSync, readSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { NAME, appendLine, field, hash16, hash8, jobState, mainCheckout, stateRoot, writeAtomic } from "../../scripts/factory-state.mjs";

const quit = () => process.exit(0);
setTimeout(quit, 3_000);
process.on("uncaughtException", quit);
process.on("unhandledRejection", quit);

// The prompt of a message the owner didn't type starts with one of these tags (proof A4).
const NOT_OWNER_PREFIXES = ["<agent-message ", "<task-notification>", "<cross-session-message "];
const AGENT_ID = /^[A-Za-z0-9_-]{1,64}$/;
const LOCK_STALE_MS = 30_000;

let stdin = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (d) => (stdin += d));
process.stdin.on("end", () => {
  try {
    run(stdin);
  } catch {
    // A failed hook writes nothing more for this event (Q6).
  }
  quit();
});

const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));
const named = (v, fallback) => (typeof v === "string" && NAME.test(v) ? v : fallback);

function run(text) {
  let ev;
  {
    // Only these fields leave the parse; the input object, with its text, is dropped here.
    const input = JSON.parse(text);
    const prompt = input.prompt;
    ev = {
      event: input.hook_event_name,
      session: typeof input.session_id === "string" ? input.session_id : null,
      agentId: input.agent_id,
      agentType: named(input.agent_type, "other"),
      transcript: typeof input.transcript_path === "string" ? input.transcript_path : null,
      owner: !(typeof prompt === "string" && NOT_OWNER_PREFIXES.some((p) => prompt.startsWith(p))),
      prompt: hash16(typeof input.prompt_id === "string" ? input.prompt_id : ""),
    };
  }
  if (!["UserPromptSubmit", "Stop", "SubagentStart", "SubagentStop"].includes(ev.event) || !ev.session) return;
  const isAgent = ev.event === "SubagentStart" || ev.event === "SubagentStop";
  // The agent id names files below, so it must be a name and nothing else.
  if (isAgent && !(typeof ev.agentId === "string" && AGENT_ID.test(ev.agentId))) return;

  const main = mainCheckout(process.env.CLAUDE_PROJECT_DIR || process.cwd());
  if (!main) return;
  const state = stateRoot(main);
  if (!statSync(state, { throwIfNoEntry: false })?.isDirectory()) return;
  const hash = hash8(ev.session);

  // The job: an agent's from its start record, else the session's claim, held only when the job names this session.
  const agentRecord = isAgent ? join(state, "agents", hash16(ev.agentId)) : null;
  let record = null;
  if (isAgent) {
    try {
      record = readJson(agentRecord);
    } catch (e) {
      if (e.code !== "ENOENT") return;
    }
    if (record && !/^\d+$/.test(String(record.job))) return;
  }
  if (ev.event === "SubagentStop" && !record) return;
  let job = record ? String(record.job) : null;
  let since = null;
  if (!record) {
    const claim = readJson(join(state, "sessions", hash, "claim"));
    if (!/^\d+$/.test(String(claim.job)) || !Number.isInteger(claim.since)) return;
    if (readFileSync(join(state, claim.job, "session"), "utf8").trim() !== hash) return;
    job = claim.job;
    since = claim.since;
  }
  const { stage, waiting, fm } = jobState(join(state, job, "state.md"));
  if (!stage) return;
  const line = (event, rest = {}) => logLine(state, job, { stage, waiting }, hash, event, rest);
  const tiers = priceTiers(fm);

  if (ev.event === "UserPromptSubmit") return line("prompt", { owner: ev.owner, prompt: ev.prompt });

  const agent = { agent_type: ev.agentType, agent: hash8(ev.agentId) };
  if (ev.event === "SubagentStart") {
    if (!record) {
      mkdirSync(join(state, "agents"), { recursive: true });
      try {
        writeFileSync(agentRecord, JSON.stringify({ v: 1, job, since: Date.now() }) + "\n", { flag: "wx" });
      } catch (e) {
        if (e.code !== "EEXIST") throw e;
        // Another start of this agent made the record first: the agent goes to the job that record names.
        const first = String(readJson(agentRecord).job);
        if (first !== job) {
          if (!/^\d+$/.test(first)) return;
          const other = jobState(join(state, first, "state.md"));
          return other.stage ? logLine(state, first, other, hash, "agent-start", agent) : undefined;
        }
      }
    }
    return line("agent-start", agent);
  }

  if (ev.event === "SubagentStop") {
    const lock = `${agentRecord}.lock`;
    if (!takeLock(lock)) return line("agent-stop", { ...agent, tokens: {} });
    try {
      const files = agentFiles(ev.transcript, ev.agentId);
      const text = files.map((f) => readFileSync(f, "utf8")).join("\n");
      const counted = countedIds(`${agentRecord}.json`);
      const { tokens, ids } = tally(text, counted ?? new Set(), counted ? record.since : Infinity, tiers);
      writeAtomic(`${agentRecord}.json`, JSON.stringify({ v: 1, counted: [...(counted ?? new Set()), ...ids] }) + "\n");
      line("agent-stop", { ...agent, tokens });
    } finally {
      rmSync(lock, { recursive: true, force: true });
    }
    return;
  }

  // Stop: the foreman's calls in the main transcript since the last Stop read it.
  const dir = join(state, "sessions", hash);
  const lock = join(dir, "lock");
  if (!takeLock(lock)) return line("stop", { tokens: {} });
  try {
    const record = join(dir, "main.json");
    let seen;
    try {
      seen = readJson(record);
      if (!Array.isArray(seen.counted) || !Number.isInteger(seen.offset)) seen = undefined;
    } catch (e) {
      seen = e.code === "ENOENT" ? { offset: 0, counted: [] } : undefined;
    }
    // A record that is not valid JSON: everything in the transcript now counts as counted, in no line.
    const fresh = seen === undefined;
    const counted = new Set(fresh ? [] : seen.counted);
    const { text, end } = readFrom(ev.transcript, fresh ? 0 : seen.offset);
    const { tokens, ids, origins } = tally(text, counted, fresh ? Infinity : since, tiers);
    writeAtomic(record, JSON.stringify({ v: 1, offset: end, counted: [...counted, ...ids] }) + "\n");
    line("stop", Object.keys(origins).length ? { origins, tokens } : { tokens });
  } finally {
    rmSync(lock, { recursive: true, force: true });
  }
}

// Appends one event line to job `job`'s log, with the stage and waiting read from its state.md.
function logLine(state, job, { stage, waiting }, hash, event, rest) {
  appendLine(join(state, job, "log.jsonl"), { v: 1, time: Date.now(), event, session: hash, stage, waiting, ...rest });
}

// Takes a lock folder. A lock younger than 30 s is held; an older one was left by a killed hook, and only the hook
// whose rename of it succeeds removes it and takes the lock again.
function takeLock(lock) {
  try {
    mkdirSync(lock);
    return true;
  } catch (e) {
    if (e.code !== "EEXIST") return false;
  }
  try {
    if (Date.now() - statSync(lock).mtimeMs < LOCK_STALE_MS) return false;
    const stale = `${lock}.stale-${process.pid}`;
    renameSync(lock, stale);
    rmSync(stale, { recursive: true, force: true });
    mkdirSync(lock);
    return true;
  } catch {
    return false;
  }
}

// The agent's transcript files in every session folder of the project, so both sides of a /clear are read (A12).
function agentFiles(transcript, agentId) {
  if (!transcript) return [];
  const project = dirname(transcript);
  const name = `agent-${agentId}.jsonl`;
  const out = [];
  for (const d of readdirSync(project, { withFileTypes: true })) {
    if (!d.isDirectory()) continue;
    const f = join(project, d.name, "subagents", name);
    if (statSync(f, { throwIfNoEntry: false })?.isFile()) out.push(f);
  }
  return out;
}

// The agent's counted message ids: an empty set when there is no record, null when the record is not valid JSON.
function countedIds(path) {
  try {
    const r = readJson(path);
    return Array.isArray(r.counted) ? new Set(r.counted) : null;
  } catch (e) {
    return e.code === "ENOENT" ? new Set() : null;
  }
}

// The transcript from byte `offset` to its last complete line, and the offset after it. A file shorter than
// `offset` was replaced, so it is read from the start. A missing transcript reads as nothing.
function readFrom(path, offset) {
  if (!path) return { text: "", end: offset };
  let fd;
  try {
    fd = openSync(path, "r");
  } catch {
    return { text: "", end: offset };
  }
  try {
    const size = fstatSync(fd).size;
    const from = size < offset ? 0 : offset;
    const buf = Buffer.alloc(size - from);
    let got = 0;
    while (got < buf.length) {
      const n = readSync(fd, buf, got, buf.length - got, from + got);
      if (n === 0) break;
      got += n;
    }
    const nl = buf.lastIndexOf(0x0a, got - 1);
    return nl < 0 ? { text: "", end: from } : { text: buf.toString("utf8", 0, nl + 1), end: from + nl + 1 };
  } finally {
    closeSync(fd);
  }
}

// The model's price tiers from the job's pinned `prices`: { model: [threshold, …] }. Empty when there are none.
function priceTiers(fm) {
  try {
    const models = JSON.parse(field(fm, "prices")).models;
    const out = {};
    for (const [model, p] of Object.entries(models)) {
      const t = Object.keys(p?.above ?? {}).map(Number).filter((n) => Number.isFinite(n));
      if (t.length) out[model] = t;
    }
    return out;
  } catch {
    return {};
  }
}

const count = (v) => (Number.isInteger(v) && v >= 0 ? v : 0);
const zero = () => ({ input: 0, output: 0, cache_read: 0, cache_write_5m: 0, cache_write_1h: 0, calls: 0 });
function add(t, u) {
  for (const k of Object.keys(u)) t[k] += u[k];
}

// Sums the new calls of a transcript part per model, each message id once: a call whose hashed id is in `counted`
// is skipped, and one dated before `since` is only marked counted. Also gives the origins of the prompts it read.
function tally(text, counted, since, tiers) {
  const tokens = {};
  const ids = [];
  const origins = {};
  for (const raw of text.split("\n")) {
    if (!raw.includes('"assistant"') && !raw.includes('"turnOrigin"')) continue;
    let o;
    try {
      o = JSON.parse(raw);
    } catch {
      continue;
    }
    const at = Date.parse(o?.timestamp);
    if (o?.type === "user") {
      if (typeof o.promptId !== "string" || typeof o.turnOrigin !== "string" || !(at >= since)) continue;
      origins[hash16(o.promptId)] ??= named(o.turnOrigin, "other");
      continue;
    }
    const m = o?.message;
    if (o?.type !== "assistant" || typeof m?.id !== "string") continue;
    const id = hash16(m.id);
    if (counted.has(id)) continue;
    counted.add(id);
    ids.push(id);
    if (!(at >= since)) continue;
    const u = m.usage ?? {};
    const cc = u.cache_creation;
    const c = {
      input: count(u.input_tokens),
      output: count(u.output_tokens),
      cache_read: count(u.cache_read_input_tokens),
      cache_write_5m: cc && typeof cc === "object" ? count(cc.ephemeral_5m_input_tokens) : count(u.cache_creation_input_tokens),
      cache_write_1h: cc && typeof cc === "object" ? count(cc.ephemeral_1h_input_tokens) : 0,
      calls: 1,
    };
    const model = named(m.model, "unknown");
    const t = (tokens[model] ??= zero());
    add(t, c);
    const size = c.input + c.cache_read + c.cache_write_5m + c.cache_write_1h;
    for (const threshold of tiers[model] ?? []) {
      t.above ??= {};
      const a = (t.above[threshold] ??= zero());
      if (size > threshold) add(a, c);
    }
  }
  return { tokens, ids, origins };
}
