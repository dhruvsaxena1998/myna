// Run with `pnpm test:unit`. Tests scripts/factory-prices.mjs, `pnpm factory:prices <id>`: the day's prices and the pin in a job's state (factory job 545).
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import test from "node:test";
import { HAIKU, OPUS, PRICES, REPO, baseEnv, cleanup, jobDir, outLines, repo, runAsync, stateDir, statePath, worktree } from "./factory-log-fixtures.mjs";

test.after(cleanup);

// UTC+14 and UTC-11: at any hour, the local date in one of them is not the UTC date.
const TZ = "Pacific/Kiritimati";
const TZ_WEST = "Pacific/Pago_Pago";
const today = (tz = TZ) => new Intl.DateTimeFormat("en-CA", { timeZone: tz, year: "numeric", month: "2-digit", day: "2-digit" }).format(new Date());

// A models.dev sample: two Anthropic models, one with a tier, and another provider.
const SAMPLE = {
  openai: { id: "openai", models: { "gpt-9": { id: "gpt-9", cost: { input: 1, output: 2, cache_read: 0.1, cache_write: 1.25 } } } },
  anthropic: {
    id: "anthropic",
    name: "Anthropic",
    models: {
      [OPUS]: { id: OPUS, name: "Claude Opus 5.5", cost: { input: 4, output: 20, cache_read: 0.2, cache_write: 5 } },
      [HAIKU]: {
        id: HAIKU,
        name: "Claude Haiku 5.5",
        cost: {
          input: 0.1,
          output: 0.5,
          cache_read: 0.01,
          cache_write: 0.125,
          tiers: [{ input: 0.5, output: 2.5, cache_read: 0.05, cache_write: 0.625, tier: { type: "context", size: 100000 } }],
        },
      },
    },
  },
};

const ROWS = [
  { model: HAIKU, above: 0, input: 0.1, cache_write_5m: 0.125, cache_write_1h: 0.2, cache_read: 0.01, output: 0.5 },
  { model: HAIKU, above: 100000, input: 0.5, cache_write_5m: 0.625, cache_write_1h: 1, cache_read: 0.05, output: 2.5 },
  { model: OPUS, above: 0, input: 4, cache_write_5m: 5, cache_write_1h: 8, cache_read: 0.2, output: 20 },
];

const PINNED = {
  [OPUS]: { input: 4, cache_write_5m: 5, cache_write_1h: 8, cache_read: 0.2, output: 20 },
  [HAIKU]: {
    input: 0.1,
    cache_write_5m: 0.125,
    cache_write_1h: 0.2,
    cache_read: 0.01,
    output: 0.5,
    above: { 100000: { input: 0.5, cache_write_5m: 0.625, cache_write_1h: 1, cache_read: 0.05, output: 2.5 } },
  },
};

// An older good table, in the prices.md format.
const OLD_DATE = "2026-01-02";
const OLD_TABLE = `---
format: 1
fetched: ${OLD_DATE}
source: https://models.dev/api.json
---
| Model | Above | Input | Cache write 5m | Cache write 1h | Cache read | Output |
|---|---|---|---|---|---|---|
| ${OPUS} | 0 | 3 | 3.75 | 6 | 0.3 | 15 |
`;
const OLD_PINNED = { [OPUS]: { input: 3, cache_write_5m: 3.75, cache_write_1h: 6, cache_read: 0.3, output: 15 } };

// prices.md files that don't parse. Each but "no valid date" says it was fetched on `date`, so a run on that day
// that trusts the date without checking the rest would use it.
const dated = (date) => OLD_TABLE.replace(`fetched: ${OLD_DATE}`, `fetched: ${date}`);
const badTables = (date) => ({
  "no format": dated(date).replace("format: 1\n", ""),
  "another format": dated(date).replace("format: 1\n", "format: 2\n"),
  "no valid date": OLD_TABLE.replace(`fetched: ${OLD_DATE}`, "fetched: last tuesday"),
  "no row": dated(date).replace(/\| claude-opus.*\n/, ""),
});

// A local source. `mode`: good, slow (good after 200 ms), hang, 500, notjson, shape.
async function source(mode) {
  let requests = 0;
  const open = new Set();
  const server = createServer((req, res) => {
    requests += 1;
    const answer = {
      good: () => res.end(JSON.stringify(SAMPLE)),
      slow: () => setTimeout(() => res.end(JSON.stringify(SAMPLE)), 200),
      hang: () => {},
      500: () => {
        res.statusCode = 500;
        res.end("server error");
      },
      notjson: () => res.end("<html>not json</html>"),
      shape: () => res.end(JSON.stringify({ openai: SAMPLE.openai, anthropic: { models: { [OPUS]: { cost: { input: "4" } } } } })),
    }[mode];
    answer();
  });
  server.on("connection", (s) => {
    open.add(s);
    s.on("close", () => open.delete(s));
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  const url = `http://127.0.0.1:${server.address().port}/api.json`;
  return {
    url,
    requests: () => requests,
    close: () => {
      for (const s of open) s.destroy();
      return new Promise((done) => server.close(done));
    },
  };
}

function prices(cwd, id, url, tz = TZ) {
  const env = baseEnv({
    FACTORY_PRICES_URL: url,
    FACTORY_PRICES_TIMEOUT_MS: "300",
    FACTORY_PRICES_BACKOFF_MS: "10",
    MYNA_CAFFEINATED: "1",
    TZ: tz,
  });
  return runAsync(process.execPath, [PRICES, String(id)], { cwd, env });
}

const STATE = (root, id, pricesLine) =>
  [
    "---",
    `id: ${id}`,
    `slug: job-${id}`,
    `title: Job ${id}`,
    "stage: spec            # spec | enrich | proof",
    "waiting: questions",
    "risk: low",
    `worktree: ${root}`,
    ...(pricesLine === undefined ? [] : [pricesLine]),
    "models:                 # stage: model, effort, reason",
    "  spec: { model: opus, reason: clear UI change }",
    "---",
    "",
  ].join("\n");

function writeState(root, id, pricesLine) {
  mkdirSync(jobDir(root, id), { recursive: true });
  writeFileSync(statePath(root, id), STATE(root, id, pricesLine));
}

const pricesMd = (root) => join(stateDir(root), "prices.md");
const read = (p) => (existsSync(p) ? readFileSync(p, "utf8") : null);

// The `prices` value of a state.md, and its lines without it.
function pinned(root, id) {
  const lines = readFileSync(statePath(root, id), "utf8").split("\n");
  const at = lines.findIndex((l) => l.startsWith("prices:"));
  assert.ok(at > 0, "state.md has no prices line");
  const close = lines.indexOf("---", 1);
  assert.ok(at < close, "the prices line is outside the frontmatter");
  assert.equal(lines.filter((l) => l.startsWith("prices:")).length, 1, "state.md has two prices lines");
  const value = lines[at].slice("prices:".length).trim();
  return { value, json: value === "none" ? "none" : JSON.parse(value), rest: lines.filter((_, i) => i !== at).join("\n") };
}

// prices.md as { fm, rows }, rows read by the table's header names.
function parseTable(text) {
  const m = text.match(/^---\n([\s\S]*?)\n---\n([\s\S]*)$/);
  assert.ok(m, `prices.md has no frontmatter:\n${text}`);
  const fm = Object.fromEntries(m[1].split("\n").map((l) => [l.slice(0, l.indexOf(":")).trim(), l.slice(l.indexOf(":") + 1).trim()]));
  const table = m[2].split("\n").filter((l) => l.startsWith("|"));
  const cells = (l) => l.split("|").slice(1, -1).map((c) => c.trim());
  const head = cells(table[0]).map((h) => h.toLowerCase().replace(/ /g, "_"));
  const rows = table.slice(2).map((l) => Object.fromEntries(cells(l).map((c, i) => [head[i], head[i] === "model" ? c : Number(c)])));
  rows.sort((a, b) => a.model.localeCompare(b.model) || a.above - b.above);
  return { fm, rows };
}

test("AC18: a first fetch writes the day's table and pins it in the job's state", async () => {
  const src = await source("good");
  try {
    for (const [pricesLine, tz] of [
      [undefined, TZ],
      ["prices: none", TZ_WEST],
    ]) {
      const root = repo();
      writeState(root, 7, pricesLine);
      const before = readFileSync(statePath(root, 7), "utf8");
      const wt = worktree(root);
      const r = await prices(wt, 7, src.url, tz);
      assert.equal(r.status, 0, r.out);

      const { fm, rows } = parseTable(readFileSync(pricesMd(root), "utf8"));
      assert.equal(fm.format, "1");
      assert.equal(fm.fetched, today(tz));
      assert.equal(fm.source, src.url);
      assert.deepEqual(rows, ROWS);

      const pin = pinned(root, 7);
      assert.deepEqual(pin.json, { fetched: today(tz), models: PINNED });
      const without = before.split("\n").filter((l) => !l.startsWith("prices:")).join("\n");
      assert.equal(pin.rest, without, "a line of state.md other than prices changed");
      assert.ok(!existsSync(join(wt, "factory")), "the script wrote under the worktree");
    }
  } finally {
    await src.close();
  }
  const pkg = JSON.parse(readFileSync(join(REPO, "package.json"), "utf8"));
  assert.equal(pkg.scripts["factory:prices"], "node scripts/factory-prices.mjs");
});

test("AC19: a second job on the same day uses the day's table without a fetch", async () => {
  const src = await source("good");
  try {
    const root = repo();
    writeState(root, 7);
    writeState(root, 8);
    writeState(root, 9, "prices: none");
    assert.equal((await prices(root, 7, src.url)).status, 0);
    assert.equal(src.requests(), 1);
    const table = readFileSync(pricesMd(root), "utf8");

    let r = await prices(root, 8, src.url);
    assert.equal(r.status, 0, r.out);
    assert.equal(src.requests(), 1, "a second job fetched again");
    assert.deepEqual(pinned(root, 8).json, { fetched: today(), models: PINNED });

    // A job that already pinned its prices keeps them.
    const state7 = readFileSync(statePath(root, 7), "utf8");
    r = await prices(root, 7, src.url);
    assert.equal(r.status, 0, r.out);
    assert.equal(outLines(r).length, 1, r.out);
    assert.ok(r.out.includes(today()), r.out);
    assert.equal(readFileSync(statePath(root, 7), "utf8"), state7);
    assert.equal(readFileSync(pricesMd(root), "utf8"), table);
    assert.equal(src.requests(), 1);

    r = await prices(root, 9, src.url);
    assert.equal(r.status, 0, r.out);
    assert.deepEqual(pinned(root, 9).json, { fetched: today(), models: PINNED });

    // A pinned table of an earlier day is kept too.
    writeState(root, 10, `prices: ${JSON.stringify({ fetched: OLD_DATE, models: OLD_PINNED })}`);
    const state10 = readFileSync(statePath(root, 10), "utf8");
    r = await prices(root, 10, src.url);
    assert.equal(r.status, 0, r.out);
    assert.ok(r.out.includes(OLD_DATE), r.out);
    assert.equal(readFileSync(statePath(root, 10), "utf8"), state10);
    assert.equal(src.requests(), 1);
  } finally {
    await src.close();
  }
});

test("AC20: a failed fetch or a bad state file never damages the table or the job's state", async () => {
  // Each failed call, with each table there.
  const tables = { "an older table": OLD_TABLE, "no table": null, ...badTables(today()) };
  for (const mode of ["hang", "500", "notjson", "shape"]) {
    const src = await source(mode);
    try {
      let id = 1;
      for (const [label, table] of Object.entries(tables)) {
        const root = repo();
        mkdirSync(stateDir(root), { recursive: true });
        if (table !== null) writeFileSync(pricesMd(root), table);
        writeState(root, id);
        const before = src.requests();
        const r = await prices(root, id, src.url);
        const what = `${mode}, ${label}`;
        assert.equal(r.status, 0, `${what}: ${r.out}`);
        assert.ok(src.requests() - before >= 1 && src.requests() - before <= 4, `${what}: ${src.requests() - before} requests`);
        assert.equal(read(pricesMd(root)), table, `${what}: prices.md changed`);
        const line = outLines(r).find((l) => l.startsWith("prices: "));
        assert.ok(line, `${what}: ${r.out}`);
        if (label === "an older table") {
          assert.deepEqual(pinned(root, id).json, { fetched: OLD_DATE, models: OLD_PINNED }, what);
          assert.ok(line.endsWith(`; using the table of ${OLD_DATE}`), `${what}: ${line}`);
        } else {
          assert.equal(pinned(root, id).value, "none", what);
          assert.ok(line.endsWith("; no table, prices none"), `${what}: ${line}`);
        }
        id += 1;
      }
    } finally {
      await src.close();
    }
  }

  const good = await source("good");
  try {
    // A prices.md that doesn't parse is fetched again even when it says today, and a good fetch replaces it.
    for (const [label, table] of Object.entries(badTables(today()))) {
      const root = repo();
      mkdirSync(stateDir(root), { recursive: true });
      writeFileSync(pricesMd(root), table);
      writeState(root, 7);
      const before = good.requests();
      const r = await prices(root, 7, good.url);
      assert.equal(r.status, 0, `${label}: ${r.out}`);
      assert.equal(good.requests() - before, 1, label);
      const { fm, rows } = parseTable(readFileSync(pricesMd(root), "utf8"));
      assert.deepEqual([fm.format, fm.fetched, rows], ["1", today(), ROWS], label);
      assert.deepEqual(pinned(root, 7).json, { fetched: today(), models: PINNED }, label);
    }

    // A temporary file older than 10 minutes is removed; a younger one is left alone.
    const root = repo();
    mkdirSync(stateDir(root), { recursive: true });
    const stale = join(stateDir(root), "prices.md.tmp-111");
    const young = join(stateDir(root), "prices.md.tmp-222");
    writeFileSync(stale, "half a table");
    writeFileSync(young, "another run's table");
    const old = (Date.now() - 20 * 60_000) / 1000;
    utimesSync(stale, old, old);
    writeState(root, 7);
    assert.equal((await prices(root, 7, good.url)).status, 0);
    assert.ok(!existsSync(stale), "the stale temporary file is still there");
    assert.ok(existsSync(young) && statSync(young).isFile(), "a younger temporary file was removed");

    // A state.md that is missing, has no frontmatter, or has a prices value that is neither none nor a table.
    const states = {
      missing: null,
      "no frontmatter": "id: 7\nstage: build\nwaiting: null\n",
      "a prices value that is not JSON": STATE(root, 7, "prices: {broken"),
      "a prices value that is a number": STATE(root, 7, "prices: 42"),
      "a prices table with no fetched": STATE(root, 7, `prices: ${JSON.stringify({ models: OLD_PINNED })}`),
    };
    for (const [label, body] of Object.entries(states)) {
      const r2 = repo();
      mkdirSync(jobDir(r2, 7), { recursive: true });
      if (body !== null) writeFileSync(statePath(r2, 7), body);
      const r = await prices(r2, 7, good.url);
      assert.equal(r.status, 1, `${label}: ${r.out}`);
      assert.equal(outLines(r).length, 1, `${label}: ${r.out}`);
      assert.equal(read(statePath(r2, 7)), body, `${label}: state.md changed`);
    }
  } finally {
    await good.close();
  }

  // Two runs for two jobs at once.
  const slow = await source("slow");
  try {
    const root = repo();
    writeState(root, 7);
    writeState(root, 8);
    const [a, b] = await Promise.all([prices(root, 7, slow.url), prices(root, 8, slow.url)]);
    assert.equal(a.status, 0, a.out);
    assert.equal(b.status, 0, b.out);
    assert.deepEqual(pinned(root, 7).json, { fetched: today(), models: PINNED });
    assert.deepEqual(pinned(root, 8).json, { fetched: today(), models: PINNED });
    const { fm, rows } = parseTable(readFileSync(pricesMd(root), "utf8"));
    assert.deepEqual([fm.format, fm.fetched, rows], ["1", today(), ROWS]);
  } finally {
    await slow.close();
  }
});
