// `pnpm factory:prices <id>` (issue #545): fetches the day's Anthropic prices from models.dev into
// factory/state/prices.md, at most once a day, and pins that table as `prices` in job <id>'s state.md. A failed
// fetch keeps the old table, or pins `prices: none`, and exits 0; a state.md it can't read is left as it was, exit 1.
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { NAME, field, frontmatter, mainCheckout, stateRoot, writeAtomic } from "./factory-state.mjs";

// Every run under `caffeinate -i`, so the Mac doesn't sleep during the fetch.
if (!process.env.MYNA_CAFFEINATED) {
  const r = spawnSync("caffeinate", ["-i", process.execPath, ...process.argv.slice(1)], { stdio: "inherit", env: { ...process.env, MYNA_CAFFEINATED: "1" } });
  if (!r.error) process.exit(r.status ?? 1);
}

const SOURCE = process.env.FACTORY_PRICES_URL || "https://models.dev/api.json";
// Test-only overrides of the 60 s timeout and the 2, 4 and 8 s waits between retries.
const TIMEOUT_MS = Number(process.env.FACTORY_PRICES_TIMEOUT_MS) || 60_000;
const BACKOFF_MS = Number(process.env.FACTORY_PRICES_BACKOFF_MS) || 2_000;
const RETRIES = 3;
const TMP_STALE_MS = 10 * 60_000;
const FIELDS = ["input", "cache_write_5m", "cache_write_1h", "cache_read", "output"];

function fail(why) {
  console.log(`prices: ${why}`);
  process.exit(1);
}
// A write that fails (a folder that is not writable) ends in one line, not a stack trace.
process.on("uncaughtException", (e) => fail(`failed: ${e?.code ?? e?.message ?? e}`));
process.on("unhandledRejection", (e) => fail(`failed: ${e?.code ?? e?.message ?? e}`));

const pad = (n) => String(n).padStart(2, "0");
const now = new Date();
const today = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
const isDate = (s) => /^\d{4}-\d{2}-\d{2}$/.test(s) && !Number.isNaN(Date.parse(s));

const id = process.argv[2] ?? "";
if (!/^\d+$/.test(id)) fail("the job id is not a number");
const main = mainCheckout(process.cwd());
if (!main) fail("not in a git repository");
const state = stateRoot(main);
const statePath = join(state, id, "state.md");
const pricesPath = join(state, "prices.md");

let stateText;
try {
  stateText = readFileSync(statePath, "utf8");
} catch {
  fail(`job ${id} has no readable state.md`);
}
const fm = frontmatter(stateText);
if (!fm) fail(`job ${id}'s state.md has no frontmatter`);
const current = field(fm, "prices");
if (current !== undefined && current !== "none") {
  let pin;
  try {
    pin = JSON.parse(current);
  } catch {
    // Not a table: handled below.
  }
  if (typeof pin?.fetched !== "string") fail(`job ${id}'s state.md has a prices value that is neither none nor a table`);
  console.log(`prices: kept the table of ${pin.fetched}`);
  process.exit(0);
}

// A temporary file older than 10 minutes was left by a killed run; a younger one may be another run's.
for (const name of readdirSync(state)) {
  if (!name.startsWith("prices.md.tmp-")) continue;
  const p = join(state, name);
  try {
    if (Date.now() - statSync(p).mtimeMs > TMP_STALE_MS) rmSync(p, { force: true });
  } catch {
    // Another run removed it.
  }
}

let table = readTable();
let said = table ? `prices: pinned the table of ${table.fetched}` : "prices: none";
if (table?.fetched !== today) {
  const got = await fetchTable();
  if (got.table) {
    table = got.table;
    writeAtomic(pricesPath, tableText(table));
    said = `prices: pinned the table of ${table.fetched}`;
  } else {
    said = table ? `prices: ${got.failed}; using the table of ${table.fetched}` : `prices: ${got.failed}; no table, prices none`;
  }
}
pin(table);
console.log(said);

// prices.md as { fetched, models }, or null when it is missing or doesn't parse.
function readTable() {
  let text;
  try {
    text = readFileSync(pricesPath, "utf8");
  } catch {
    return null;
  }
  const t = frontmatter(text);
  if (!t || field(t, "format") !== "1") return null;
  const fetched = field(t, "fetched");
  if (!isDate(fetched)) return null;
  const models = {};
  for (const l of t.lines.slice(t.close + 1)) {
    if (!l.startsWith("|") || l.startsWith("| Model") || l.startsWith("|---")) continue;
    const cells = l.split("|").slice(1, -1).map((c) => c.trim());
    const nums = cells.slice(1).map(Number);
    if (cells.length !== 7 || !NAME.test(cells[0]) || cells.slice(1).some((c) => c === "") || nums.some((n) => !Number.isFinite(n) || n < 0)) return null;
    const [above, ...prices] = nums;
    const row = Object.fromEntries(FIELDS.map((f, i) => [f, prices[i]]));
    const m = (models[cells[0]] ??= {});
    if (above === 0) Object.assign(m, row);
    else (m.above ??= {})[above] = row;
  }
  for (const [model, m] of Object.entries(models)) if (m.input === undefined) delete models[model];
  return Object.keys(models).length ? { fetched, models } : null;
}

// Fetches and parses the source: { table } or { failed: <what failed> }. Retries a call that fails or times out.
async function fetchTable() {
  let failed;
  for (let attempt = 0; attempt <= RETRIES; attempt++) {
    if (attempt > 0) await new Promise((done) => setTimeout(done, BACKOFF_MS * 2 ** (attempt - 1)));
    let body;
    try {
      const res = await fetch(SOURCE, { signal: AbortSignal.timeout(TIMEOUT_MS) });
      if (!res.ok) {
        failed = `GET ${SOURCE} answered ${res.status} after ${attempt + 1} tries`;
        continue;
      }
      body = await res.text();
    } catch (e) {
      failed = `GET ${SOURCE} ${e?.name === "TimeoutError" ? "timed out" : "failed"} after ${attempt + 1} tries`;
      continue;
    }
    let json;
    try {
      json = JSON.parse(body);
    } catch {
      return { failed: `GET ${SOURCE} returned a body that is not JSON` };
    }
    const models = anthropicModels(json);
    return Object.keys(models).length ? { table: { fetched: today, models } } : { failed: `GET ${SOURCE} returned no Anthropic model in the expected shape` };
  }
  return { failed };
}

// The Anthropic models of a models.dev api.json, in dollars per million tokens; the 1-hour cache write is 2 times input.
function anthropicModels(json) {
  const num = (v) => typeof v === "number" && Number.isFinite(v) && v >= 0;
  const row = (c) => (["input", "output", "cache_read", "cache_write"].every((k) => num(c?.[k])) ? { input: c.input, cache_write_5m: c.cache_write, cache_write_1h: 2 * c.input, cache_read: c.cache_read, output: c.output } : null);
  const out = {};
  for (const [model, m] of Object.entries(json?.anthropic?.models ?? {})) {
    const base = row(m?.cost);
    if (!NAME.test(model) || !base) continue;
    for (const t of Array.isArray(m.cost.tiers) ? m.cost.tiers : []) {
      const r = row(t);
      if (r && num(t?.tier?.size) && t.tier.size > 0) (base.above ??= {})[t.tier.size] = r;
    }
    out[model] = base;
  }
  return out;
}

function tableText({ fetched, models }) {
  const rows = [];
  for (const [model, m] of Object.entries(models)) {
    rows.push(`| ${model} | 0 | ${FIELDS.map((f) => m[f]).join(" | ")} |`);
    for (const [above, r] of Object.entries(m.above ?? {})) rows.push(`| ${model} | ${above} | ${FIELDS.map((f) => r[f]).join(" | ")} |`);
  }
  return [
    "---",
    "format: 1",
    `fetched: ${fetched}`,
    `source: ${SOURCE}`,
    "---",
    "| Model | Above | Input | Cache write 5m | Cache write 1h | Cache read | Output |",
    "|---|---|---|---|---|---|---|",
    ...rows,
    "",
  ].join("\n");
}

// Writes the table, or `none`, as the `prices` line of state.md: replaces the old line or adds one before the closing
// `---`. Every other line stays as it was.
function pin(t) {
  const value = t ? JSON.stringify({ fetched: t.fetched, models: t.models }) : "none";
  const lines = [...fm.lines];
  const at = lines.slice(1, fm.close).findIndex((l) => l.startsWith("prices:"));
  if (at >= 0) lines[at + 1] = `prices: ${value}`;
  else lines.splice(fm.close, 0, `prices: ${value}`);
  writeAtomic(statePath, lines.join("\n"));
}
