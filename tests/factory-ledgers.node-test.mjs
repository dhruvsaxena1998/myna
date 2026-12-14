// Run with `pnpm test:unit`. Tests scripts/factory-ledgers.mjs, `pnpm factory:ledgers [--csv <file>]`: one table of
// every job's ledger, a table per stage, and the rows as CSV (factory job 565). Each test makes a temporary git
// repository with a space in its path, writes `docs/factory/<id>-<slug>/ledger.md` files the way
// scripts/factory-ledger.mjs `render` writes a version 1 frontmatter, with overrides per test, and runs the script from
// it with the caller's GIT_* and INIT_CWD dropped and TZ set to a zone east of UTC.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { REPO, baseEnv, cleanup, snapshot, tempDir } from "./factory-log-fixtures.mjs";

test.after(cleanup);

const SCRIPT = join(REPO, "scripts/factory-ledgers.mjs");
const STAGES = ["spec", "enrich", "proof", "tests", "build", "review", "pr"];
const FOOT = "* partial: a lower bound";
const DROP = Symbol("drop");

// ---------------------------------------------------------------------------------------------------------------------
// The temporary checkouts and the ledgers in them.

function gitEnv() {
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
  return { ...env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" };
}

function checkout() {
  const root = tempDir("factory ledgers-");
  execFileSync("git", ["-C", root, "init", "-q"], { env: gitEnv(), stdio: "ignore" });
  return root;
}

// A's chmod cases need a user the file system refuses (proof.md, A7).
function notRoot() {
  assert.notEqual(process.getuid(), 0, "these tests can't run as root: chmod 000 and a read-only folder don't refuse root");
}

const stagesOf = (m = {}) => Object.fromEntries(STAGES.map((s) => [s, { minutes: 0, owner_wait: 0, ...(m[s] ?? {}) }]));

// The text of a version 1 ledger. `minutes`, `counts` and `size` merge into the defaults; `stages` is per stage, as
// { spec: { minutes, owner_wait } }, the rest 0; `cost` replaces the default whole. `raw` sets a frontmatter line's
// text as given, or leaves it out with DROP. `extra` adds raw lines before the closing `---`.
function ledgerText(o = {}) {
  const minutes = { total: 60, owner_wait: 0, machine: 60, unknown: 0, ...(o.minutes ?? {}) };
  const counts = {
    spec_review_cycles: 1,
    build_rounds: 1,
    blocking_findings: { 1: 0 },
    ...(o.counts ?? {}),
    questions: { total: 0, owner: 0, spec_review: 0, parent: 0, other: 0, open: 0, superseded: 0, ...(o.counts?.questions ?? {}) },
  };
  const size = { files: 1, added: 1, removed: 0, ...(o.size ?? {}) };
  const cost = o.cost ?? { total: 1, stages: { build: 1 }, models: {}, subagent_types: {} };
  const lines = {
    v: String(o.v ?? 1),
    id: "1",
    computed: JSON.stringify("2026-12-14T08:00:00.000Z"),
    started: JSON.stringify(o.started ?? "2026-12-10T09:00:00.000Z"),
    head: JSON.stringify("3579608fe3d49d537450cbad252d095778970f06"),
    prices: JSON.stringify("2026-12-01"),
    partial: `[${(o.partial ?? []).join(", ")}]`,
    minutes: JSON.stringify(minutes),
    stages: JSON.stringify(o.rawStages ?? stagesOf(o.stages)),
    owner_wait: JSON.stringify({ questions: minutes.owner_wait, none: 0 }),
    tokens: JSON.stringify({ total: { input: 1, output: 1, cache_read: 0, cache_write_5m: 0, cache_write_1h: 0, calls: 1 }, stages: {}, models: {}, subagent_types: {} }),
    cost: JSON.stringify(cost),
    counts: JSON.stringify(counts),
    size: JSON.stringify(size),
  };
  for (const [k, v] of Object.entries(o.raw ?? {})) {
    if (v === DROP) delete lines[k];
    else lines[k] = v;
  }
  const fm = Object.entries(lines).map(([k, v]) => `${k}: ${v}`);
  return ["---", ...fm, ...(o.extra ?? []), "---", "", "# Ledger", "", o.body ?? "60 minutes in total.", ""].join("\n");
}

function ledger(root, folder, o = {}) {
  const dir = join(root, "docs/factory", folder);
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "ledger.md");
  writeFileSync(path, o.text ?? ledgerText(o));
  return path;
}

// ---------------------------------------------------------------------------------------------------------------------
// The run and its output.

function run(cwd, args = [], { initCwd } = {}) {
  const env = Object.fromEntries(Object.entries(baseEnv()).filter(([k]) => !k.startsWith("GIT_") && k !== "INIT_CWD"));
  env.TZ = "Asia/Kolkata";
  if (initCwd !== undefined) env.INIT_CWD = initCwd;
  const r = spawnSync(process.execPath, [SCRIPT, ...args], { cwd, env, encoding: "utf8", timeout: 30_000 });
  const stdout = r.stdout ?? "";
  const stderr = r.stderr ?? "";
  return { status: r.status, stdout, stderr, out: `${stdout}${stderr}`, lines: stdout.split("\n") };
}

const nonEmpty = (text) => text.split("\n").filter((l) => l.trim() !== "");

// The cells of a table line: padded columns two or more spaces apart (a `|` between cells is allowed too). A `*` set
// one space after its number joins it.
function cellsOf(line) {
  return line
    .trim()
    .replace(/^\|\s*|\s*\|$/g, "")
    .split(/\s{2,}|\s*\|\s*/)
    .map((c) => c.replace(/\s+\*$/, "*").replace(/(\d),(?=\d{3}\b)/g, "$1"));
}

// The job table's row of job `id`: the line whose first cell is `<id> <slug>`.
function jobRow(r, id) {
  const found = r.lines.map((l, i) => ({ i, cells: cellsOf(l) })).filter(({ cells }) => new RegExp(`^#?${id}[ -]\\S`).test(cells[0]));
  return found.length === 1 ? found[0] : null;
}

const jobRowIds = (r) => r.lines.map(cellsOf).map((c) => /^#?(\d+)[ -]\S/.exec(c[0])).filter(Boolean).map((m) => Number(m[1]));

function namedRow(r, name) {
  const found = r.lines.map((l, i) => ({ i, cells: cellsOf(l) })).filter(({ cells }) => cells[0] === name);
  return found.length === 1 ? found[0] : null;
}

function mustRow(r, row, what) {
  assert.ok(row, `${what}: no single row for it.\nexit ${r.status}\nstdout:\n${r.stdout}\nstderr:\n${r.stderr}`);
  return row.cells;
}

// The number cells of a job, Total or Median row, without the Job and Started cells.
const numbers = (cells) => cells.slice(-10);

// Footnote lines under the job table (between its Median row and the stage table's `spec` row) and under the stage
// table (after its `pr` row).
function footnotes(r) {
  const median = namedRow(r, "Median");
  const spec = namedRow(r, "spec");
  const pr = namedRow(r, "pr");
  assert.ok(median && spec && pr, `the tables are not there.\nstdout:\n${r.stdout}\nstderr:\n${r.stderr}`);
  const isFoot = (l) => l.trim() === FOOT;
  return {
    job: r.lines.slice(median.i + 1, spec.i).filter(isFoot).length,
    stage: r.lines.slice(pr.i + 1).filter(isFoot).length,
    all: r.lines.filter(isFoot).length,
  };
}

const csvLines = (path) => readFileSync(path, "utf8").split("\n").filter((l, i, a) => !(l === "" && i === a.length - 1));

// ---------------------------------------------------------------------------------------------------------------------
// Fixtures shared by tests.

// AC1's three ledgers, written so that the folder order (547-b, 60-c, 9-a) is not the job id order.
function threeLedgers(root) {
  ledger(root, "547-b", {
    started: "2026-12-13T10:43:31.000Z",
    minutes: { total: 600, owner_wait: 120, machine: 450, unknown: 30 },
    cost: { total: 0.5, stages: {} },
    counts: { spec_review_cycles: 1, build_rounds: 1, questions: { owner: 0 } },
    size: { added: 0, removed: 0 },
  });
  ledger(root, "60-c", {
    started: "2026-12-05T08:00:00.000Z",
    minutes: { total: 90, owner_wait: 30, machine: 54, unknown: 6 },
    cost: { total: 12.3456, stages: {} },
    counts: { spec_review_cycles: 3, build_rounds: 2, questions: { owner: 5 } },
    size: { added: 100, removed: 20 },
  });
  // 23:30 UTC is 05:00 the next day in Asia/Kolkata, the TZ of every run: the date must be the UTC one.
  ledger(root, "9-a", {
    started: "2026-12-01T23:30:00.000Z",
    minutes: { total: 1295.6, owner_wait: 1075.1, machine: 220.1, unknown: 0.4 },
    cost: { total: 56.1645, stages: {} },
    counts: { spec_review_cycles: 20, build_rounds: 1, questions: { owner: 29 } },
    size: { added: 2639, removed: 6 },
  });
}

// One good ledger, for tests that need a row to show.
function oneLedger(root, folder = "1-good", o = {}) {
  return ledger(root, folder, {
    minutes: { total: 90, owner_wait: 30, machine: 54, unknown: 6 },
    cost: { total: 12.3456, stages: { spec: 2 } },
    counts: { spec_review_cycles: 3, build_rounds: 2, questions: { owner: 5 } },
    size: { added: 100, removed: 20 },
    ...o,
  });
}
const ONE_ROW = ["1 good", "2026-12-10", "1.5", "0.5", "0.9", "0.1", "$12.35", "3", "2", "5", "100", "20"];

// ---------------------------------------------------------------------------------------------------------------------
// The table

test("AC1: one row per ledger, in job id order, with its numbers", () => {
  const root = checkout();
  threeLedgers(root);
  const r = run(root);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(jobRowIds(r), [9, 60, 547], `rows in job id order by number:\n${r.stdout}`);
  assert.deepEqual(mustRow(r, jobRow(r, 9), "job 9"), ["9 a", "2026-12-01", "21.6", "17.9", "3.7", "0.0", "$56.16", "20", "1", "29", "2639", "6"]);
  assert.deepEqual(mustRow(r, jobRow(r, 60), "job 60"), ["60 c", "2026-12-05", "1.5", "0.5", "0.9", "0.1", "$12.35", "3", "2", "5", "100", "20"]);
  assert.deepEqual(mustRow(r, jobRow(r, 547), "job 547"), ["547 b", "2026-12-13", "10.0", "2.0", "7.5", "0.5", "$0.50", "1", "1", "0", "0", "0"]);
});

test("AC2: the totals and medians match the rows", () => {
  // An odd count of rows: AC1's three ledgers.
  const odd = checkout();
  threeLedgers(odd);
  const r1 = run(odd);
  assert.equal(r1.status, 0, r1.out);
  const total1 = mustRow(r1, namedRow(r1, "Total"), "Total, three rows");
  const median1 = mustRow(r1, namedRow(r1, "Median"), "Median, three rows");
  assert.equal(total1.length, 11, `Total leaves Started empty: ${JSON.stringify(total1)}`);
  assert.equal(median1.length, 11, `Median leaves Started empty: ${JSON.stringify(median1)}`);
  assert.deepEqual(numbers(total1), ["33.1", "20.4", "12.1", "0.6", "$69.01", "24", "4", "34", "2739", "26"]);
  assert.deepEqual(numbers(median1), ["10.0", "2.0", "3.7", "0.1", "$12.35", "3", "1", "5", "100", "6"]);

  // An even count of rows, with halves that binary rounding gets wrong, and totals of rounded numbers that differ from
  // the rounded total of the raw ones (owner wait: 4 x 0.1 h shown, 12 minutes raw; cost: $4.82 shown, $4.81 raw), and
  // medians of the shown numbers that differ from the rounded median of the raw ones (total time: 1.0 and 1.1 h shown,
  // median 1.1; 61.8 and 63.6 min raw, median 1.045 h -> 1.0. Cost: $1.00 and $1.01 shown, median $1.01; $1.004 and
  // $1.005 raw, median $1.0045 -> $1.00).
  const even = checkout();
  const four = [
    ["1-w", { total: 61.8, owner_wait: 3, machine: 84, unknown: 9 }, 0.125, 20, 1, 10, 1],
    ["2-x", { total: 63.6, owner_wait: 3, machine: 90, unknown: 0 }, 1.004, 21, 2, 20, 2],
    ["3-y", { total: 36, owner_wait: 3, machine: 30, unknown: 0 }, 1.005, 1, 3, 30, 4],
    ["4-z", { total: 120, owner_wait: 3, machine: 180, unknown: 0 }, 2.675, 30, 4, 41, 8],
  ];
  for (const [folder, minutes, cost, cycles, rounds, added, removed] of four) {
    ledger(even, folder, {
      minutes,
      cost: { total: cost, stages: {} },
      counts: { spec_review_cycles: cycles, build_rounds: rounds, questions: { owner: 0 } },
      size: { added, removed },
    });
  }
  const r2 = run(even);
  assert.equal(r2.status, 0, r2.out);
  // 9 minutes is 0.15 h, shown 0.2; $0.125 shows $0.13 and $2.675 shows $2.68.
  assert.deepEqual(mustRow(r2, jobRow(r2, 1), "job 1"), ["1 w", "2026-12-10", "1.0", "0.1", "1.4", "0.2", "$0.13", "20", "1", "0", "10", "1"]);
  assert.deepEqual(mustRow(r2, jobRow(r2, 4), "job 4"), ["4 z", "2026-12-10", "2.0", "0.1", "3.0", "0.0", "$2.68", "30", "4", "0", "41", "8"]);
  const total2 = mustRow(r2, namedRow(r2, "Total"), "Total, four rows");
  const median2 = mustRow(r2, namedRow(r2, "Median"), "Median, four rows");
  assert.equal(total2.length, 11, `Total leaves Started empty: ${JSON.stringify(total2)}`);
  assert.equal(median2.length, 11, `Median leaves Started empty: ${JSON.stringify(median2)}`);
  assert.deepEqual(numbers(total2), ["4.7", "0.4", "6.4", "0.2", "$4.82", "72", "10", "0", "101", "15"]);
  // Medians of two middle values: 1.05 -> 1.1, 1.45 -> 1.5, $1.005 -> $1.01, 20.5 -> 21, 2.5 -> 3.
  assert.deepEqual(numbers(median2), ["1.1", "0.1", "1.5", "0.0", "$1.01", "21", "3", "0", "25", "3"]);
});

test("AC3: partial numbers, and the totals and medians that use them, have a star", () => {
  const root = checkout();
  ledger(root, "1-a", { partial: ["owner_wait", "cost", "stage_minutes", "tokens"], minutes: { owner_wait: 120, machine: 60 }, cost: { total: 1, stages: {} } });
  ledger(root, "2-b", { partial: ["machine_minutes"], minutes: { owner_wait: 120, machine: 120 }, cost: { total: 2, stages: {} } });
  ledger(root, "3-c", { partial: [], minutes: { owner_wait: 180, machine: 180 }, cost: { total: 3, stages: {} } });
  const r = run(root);
  assert.equal(r.status, 0, r.out);
  const owner = (c) => numbers(c)[1];
  const machine = (c) => numbers(c)[2];
  const cost = (c) => numbers(c)[4];
  const a = mustRow(r, jobRow(r, 1), "job 1");
  const b = mustRow(r, jobRow(r, 2), "job 2");
  const c = mustRow(r, jobRow(r, 3), "job 3");
  const total = mustRow(r, namedRow(r, "Total"), "Total");
  const median = mustRow(r, namedRow(r, "Median"), "Median");
  assert.deepEqual([owner(a), machine(a), cost(a)], ["2.0*", "1.0", "$1.00*"]);
  assert.deepEqual([owner(b), machine(b), cost(b)], ["2.0", "2.0*", "$2.00"]);
  assert.deepEqual([owner(c), machine(c), cost(c)], ["3.0", "3.0", "$3.00"]);
  assert.deepEqual([owner(total), machine(total), cost(total)], ["7.0*", "6.0*", "$6.00*"]);
  // Of 2*, 2 and 3 the median 2 has the mark; of $1.00*, $2.00 and $3.00 the median $2.00 has none.
  assert.deepEqual([owner(median), machine(median), cost(median)], ["2.0*", "2.0*", "$2.00"]);
  for (const [name, cells] of [["job 1", a], ["job 2", b], ["job 3", c], ["Total", total], ["Median", median]]) {
    const n = numbers(cells);
    for (const i of [0, 3, 5, 6, 7, 8, 9]) assert.ok(!n[i].includes("*"), `${name}: total time, unknown time and the counts have no star: ${JSON.stringify(cells)}`);
  }
  assert.equal(footnotes(r).job, 1, `one footnote under the job table:\n${r.stdout}`);

  // An even count: the median has the mark when one of its two middle values has it, and not for a mark elsewhere.
  const even = checkout();
  ledger(even, "1-a", { partial: ["machine_minutes"], minutes: { owner_wait: 60, machine: 60 } });
  ledger(even, "2-b", { minutes: { owner_wait: 120, machine: 120 } });
  ledger(even, "3-c", { partial: ["owner_wait"], minutes: { owner_wait: 180, machine: 180 } });
  ledger(even, "4-d", { minutes: { owner_wait: 240, machine: 240 } });
  const r2 = run(even);
  assert.equal(r2.status, 0, r2.out);
  const median2 = mustRow(r2, namedRow(r2, "Median"), "Median, four rows");
  assert.deepEqual([owner(median2), machine(median2)], ["2.5*", "2.5"]);

  // A partial key with no column in the job table: no star and no footnote under it.
  const none = checkout();
  ledger(none, "1-a", { partial: ["stage_minutes", "tokens"], minutes: { owner_wait: 60 } });
  ledger(none, "2-b", { minutes: { owner_wait: 120 } });
  const r3 = run(none);
  assert.equal(r3.status, 0, r3.out);
  for (const row of [jobRow(r3, 1), jobRow(r3, 2), namedRow(r3, "Total"), namedRow(r3, "Median")]) {
    const cells = mustRow(r3, row, "job table row");
    assert.ok(!cells.join(" ").includes("*"), `no star in the job table: ${JSON.stringify(cells)}`);
  }
  assert.equal(footnotes(r3).job, 0, `no footnote under the job table:\n${r3.stdout}`);

  // No partial key at all: no star and no footnote anywhere.
  const clean = checkout();
  ledger(clean, "1-a", { minutes: { owner_wait: 60 } });
  const r4 = run(clean);
  assert.equal(r4.status, 0, r4.out);
  mustRow(r4, jobRow(r4, 1), "job 1");
  assert.ok(!r4.stdout.includes("*"), `no star:\n${r4.stdout}`);
  assert.equal(footnotes(r4).all, 0);
});

test("AC4: the stage table sums each stage across ledgers", () => {
  const two = (root, p1 = [], p2 = [], costs = true) => {
    ledger(root, "1-a", {
      partial: p1,
      stages: { spec: { minutes: 60, owner_wait: 30 }, enrich: { minutes: 30 }, proof: { minutes: 6 }, build: { minutes: 3 }, pr: { minutes: 1.5 } },
      cost: costs ? { total: 10, stages: { spec: 1.004, enrich: 2.5, build: 0.5 } } : { total: 10, stages: {} },
    });
    ledger(root, "2-b", {
      partial: p2,
      stages: { spec: { minutes: 30, owner_wait: 3 }, enrich: { minutes: 33, owner_wait: 6 }, proof: { minutes: 3 }, tests: { minutes: 12 }, review: { minutes: 9 }, pr: { minutes: 1.5 } },
      cost: costs ? { total: 10, stages: { spec: 1.004, tests: 1, pr: 0.99 } } : { total: 10 },
    });
  };
  const stageRows = (r) => STAGES.map((s) => ({ s, row: namedRow(r, s) }));
  // Raw sums, then rounded: proof 9 min is 0.15 h -> 0.2, pr 1.5 + 1.5 min -> 0.1 (each alone rounds to 0.0), spec
  // $1.004 + $1.004 -> $2.01. Shares are of the stages' summed cost, $6.998, not of cost.total.
  const expected = {
    spec: ["1.5", "0.6", "$2.01", "29%"],
    enrich: ["1.1", "0.1", "$2.50", "36%"],
    proof: ["0.2", "0.0", "$0.00", "0%"],
    tests: ["0.2", "0.0", "$1.00", "14%"],
    build: ["0.1", "0.0", "$0.50", "7%"],
    review: ["0.2", "0.0", "$0.00", "0%"],
    pr: ["0.1", "0.0", "$0.99", "14%"],
  };

  const root = checkout();
  two(root);
  const r = run(root);
  assert.equal(r.status, 0, r.out);
  const rows = stageRows(r);
  const at = rows.map(({ s, row }) => mustRow(r, row, `stage ${s}`) && row.i);
  assert.deepEqual([...at].sort((x, y) => x - y), at, `stages in the order ${STAGES.join(", ")}`);
  assert.ok(at[0] > namedRow(r, "Median").i, "the stage table comes after the job table");
  for (const { s, row } of rows) assert.deepEqual(row.cells, [s, ...expected[s]], `stage ${s}`);
  assert.equal(footnotes(r).all, 0);

  // stage_minutes partial: a star on every Hours cell only; the footnote under the stage table, none under the jobs.
  const sm = checkout();
  two(sm, [], ["stage_minutes"]);
  const r2 = run(sm);
  assert.equal(r2.status, 0, r2.out);
  for (const { s, row } of stageRows(r2)) {
    const [h, o, c, p] = expected[s];
    assert.deepEqual(mustRow(r2, row, `stage ${s}`), [s, `${h}*`, o, c, p], `stage ${s}, stage minutes partial`);
  }
  assert.deepEqual(footnotes(r2), { job: 0, stage: 1, all: 1 });

  // owner_wait and cost partial: stars on the owner wait, the cost and the share; a footnote under each table.
  const oc = checkout();
  two(oc, ["owner_wait", "cost"], []);
  const r3 = run(oc);
  assert.equal(r3.status, 0, r3.out);
  for (const { s, row } of stageRows(r3)) {
    const [h, o, c, p] = expected[s];
    assert.deepEqual(mustRow(r3, row, `stage ${s}`), [s, h, `${o}*`, `${c}*`, `${p}*`], `stage ${s}, owner wait and cost partial`);
  }
  assert.deepEqual(footnotes(r3), { job: 1, stage: 1, all: 2 });

  // No stage cost in any ledger (an empty cost.stages, and none at all): every cost $0.00 and every share 0%.
  const zero = checkout();
  two(zero, [], [], false);
  const r4 = run(zero);
  assert.equal(r4.status, 0, r4.out);
  for (const { s, row } of stageRows(r4)) {
    const [h, o] = expected[s];
    assert.deepEqual(mustRow(r4, row, `stage ${s}`), [s, h, o, "$0.00", "0%"], `stage ${s}, no stage cost`);
  }
});

// ---------------------------------------------------------------------------------------------------------------------
// The CSV

test("AC5: the CSV holds the rows in raw units with the partial keys", () => {
  const root = checkout();
  const long = "k".repeat(65);
  ledger(root, "60-c", {
    started: "2026-12-05T08:00:00.000Z",
    minutes: { total: 90, owner_wait: 30, machine: 54, unknown: 6 },
    stages: { spec: { minutes: 10 }, enrich: { minutes: 20 }, tests: { minutes: 60 } },
    cost: { total: 0.5, stages: { tests: 0.5 } },
    counts: { spec_review_cycles: 3, build_rounds: 2, questions: { owner: 5 } },
    size: { added: 100, removed: 20 },
  });
  ledger(root, "9-a", {
    partial: ["owner_wait", "bad item!", "cost", "future_key", long],
    minutes: { total: 1295.6, owner_wait: 1075.1, machine: 220.1, unknown: 0.4 },
    stages: { spec: { minutes: 246 }, enrich: { minutes: 911.8 }, proof: { minutes: 11.7 }, tests: { minutes: 89.2 }, build: { minutes: 28.1 }, pr: { minutes: 5.7 } },
    cost: { total: 56.1645, stages: { spec: 4.2114, enrich: 27.0823, pr: 0.7871 } },
    counts: { spec_review_cycles: 20, build_rounds: 1, questions: { owner: 29 } },
    size: { added: 2639, removed: 6 },
    // Milliseconds left out: the CSV still has the ISO form with them.
    raw: { started: '"2026-12-13T10:43:31Z"' },
  });
  const csv = join(root, "out.csv");
  const plain = run(root);
  const r = run(root, ["--csv", csv]);
  assert.equal(r.status, 0, r.out);
  assert.ok(existsSync(csv), `no CSV written:\n${r.out}`);
  assert.equal(r.stdout, plain.stdout, "the same tables as a run with no --csv");
  const lines = csvLines(csv);
  assert.equal(lines.length, 3, `a header and one line per row, no total or median:\n${lines.join("\n")}`);
  const header = lines[0].split(",");
  assert.equal(header.length, 28, `28 columns: ${lines[0]}`);
  assert.ok(!/^\d/.test(header[0]), `the first line is a header: ${lines[0]}`);
  assert.equal(
    lines[1],
    "9,a,2026-12-13T10:43:31.000Z,1295.6,1075.1,220.1,0.4,56.1645,20,1,29,2639,6," +
      "246,4.2114,911.8,27.0823,11.7,0.0000,89.2,0.0000,28.1,0.0000,0,0.0000,5.7,0.7871," +
      "owner_wait cost future_key",
  );
  assert.equal(
    lines[2],
    "60,c,2026-12-05T08:00:00.000Z,90,30,54,6,0.5000,3,2,5,100,20," +
      "10,0.0000,20,0.0000,0,0.0000,60,0.5000,0,0.0000,0,0.0000,0,0.0000," +
      "",
  );
  assert.ok(!readFileSync(csv, "utf8").includes("*"), "no cell has a star");
});

test("AC6: a CSV that can't be written prints one line and exits 1", () => {
  notRoot();
  const root = checkout();
  oneLedger(root);
  const header = (() => {
    const r = run(root, ["--csv", join(root, "first.csv")]);
    assert.equal(r.status, 0, r.out);
    return csvLines(join(root, "first.csv"))[0];
  })();

  // An existing file is replaced.
  const existing = join(root, "out.csv");
  writeFileSync(existing, "old bytes\n");
  const rep = run(root, ["--csv", existing]);
  assert.equal(rep.status, 0, rep.out);
  const replaced = csvLines(existing);
  assert.equal(replaced[0], header);
  assert.ok(!readFileSync(existing, "utf8").includes("old bytes"), "the old file is replaced");

  // A relative path is taken from INIT_CWD, the folder the command was typed in, not from the current folder.
  mkdirSync(join(root, "docs"), { recursive: true });
  const typed = run(root, ["--csv", "rel.csv"], { initCwd: join(root, "docs") });
  assert.equal(typed.status, 0, typed.out);
  assert.ok(existsSync(join(root, "docs/rel.csv")), `docs/rel.csv not written:\n${typed.out}`);
  assert.ok(!existsSync(join(root, "rel.csv")), "no rel.csv at the checkout's root");
  assert.equal(csvLines(join(root, "docs/rel.csv"))[0], header);
  // With no INIT_CWD, from the current folder.
  const here = run(join(root, "docs"), ["--csv", "here.csv"]);
  assert.equal(here.status, 0, here.out);
  assert.ok(existsSync(join(root, "docs/here.csv")), `docs/here.csv not written:\n${here.out}`);
  assert.ok(!existsSync(join(root, "here.csv")), "no here.csv at the checkout's root");

  // A file that can't be written: its folder is missing, it is a folder, or its folder is read-only.
  mkdirSync(join(root, "a folder"));
  mkdirSync(join(root, "ro"));
  const ro = join(root, "ro/out.csv");
  writeFileSync(ro, "old bytes\n");
  chmodSync(join(root, "ro"), 0o555);
  try {
    for (const [name, path] of [["missing folder", join(root, "nope/out.csv")], ["a folder", join(root, "a folder")], ["read-only folder", ro]]) {
      const r = run(root, ["--csv", path]);
      assert.equal(r.status, 1, `${name}: exit 1\n${r.out}`);
      assert.deepEqual(mustRow(r, jobRow(r, 1), `${name}: the tables still print`), ONE_ROW);
      const err = nonEmpty(r.stderr);
      assert.equal(err.length, 1, `${name}: one line\n${r.stderr}`);
      assert.match(err[0], /csv/i, `${name}: the line says the CSV was not written`);
      assert.match(err[0], /\bnot\b/i, `${name}: the line says the CSV was not written`);
      assert.doesNotMatch(err[0], /E[A-Z]{3,}|Error|\bat /, `${name}: no error message`);
    }
    assert.equal(readFileSync(ro, "utf8"), "old bytes\n", "a failed write keeps the old bytes");
    assert.ok(statSync(join(root, "a folder")).isDirectory());
    assert.ok(!existsSync(join(root, "nope")));
  } finally {
    chmodSync(join(root, "ro"), 0o755);
  }
});

// ---------------------------------------------------------------------------------------------------------------------
// Ledgers that don't read

test("AC7: a ledger that can't be read is named on one line and the others print", () => {
  notRoot();
  const root = checkout();
  oneLedger(root);
  const okCounts = { spec_review_cycles: 1, build_rounds: 1, questions: { owner: 0 } };
  const cases = {
    "10-unreadable": {},
    "11-no-frontmatter": { text: "# Ledger\n\n60 minutes in total.\n" },
    "12-no-closing": { text: "---\nv: 1\nstarted: \"2026-12-10T09:00:00.000Z\"\n" },
    "13-no-v": { raw: { v: DROP } },
    "14-v-zero": { raw: { v: "0" } },
    "15-v-fraction": { raw: { v: "1.5" } },
    "16-v-word": { raw: { v: "one" } },
    "17-no-started": { raw: { started: DROP } },
    "18-started-not-real": { raw: { started: '"2026-02-30T10:00:00.000Z"' } },
    "19-started-other-form": { raw: { started: '"2026-12-13 10:43:31"' } },
    "20-started-words": { raw: { started: '"Dec 13 2026"' } },
    "21-started-year-565": { raw: { started: '"565"' } },
    "22-no-partial": { raw: { partial: DROP } },
    "23-partial-not-list": { raw: { partial: "owner_wait" } },
    "24-partial-unclosed": { raw: { partial: "[owner_wait, cost" } },
    "25-no-minutes": { raw: { minutes: DROP } },
    "26-minutes-bad-json": { raw: { minutes: '{"total":60,' } },
    "27-no-stages": { raw: { stages: DROP } },
    "28-stages-bad-json": { raw: { stages: "{spec}" } },
    "29-no-cost": { raw: { cost: DROP } },
    "30-cost-bad-json": { raw: { cost: "{" } },
    "31-no-counts": { raw: { counts: DROP } },
    "32-counts-bad-json": { raw: { counts: "[1," } },
    "33-no-size": { raw: { size: DROP } },
    "34-size-bad-json": { raw: { size: "added=1" } },
    "35-stage-missing": { rawStages: Object.fromEntries(STAGES.filter((s) => s !== "pr").map((s) => [s, { minutes: 0, owner_wait: 0 }])) },
    "36-cost-stages-array": { cost: { total: 1, stages: [] } },
    "37-cost-stages-null": { cost: { total: 1, stages: null } },
    "38-cost-stages-number": { cost: { total: 1, stages: 3 } },
    "39-total-string": { raw: { minutes: '{"total":"60","owner_wait":0,"machine":60,"unknown":0}' } },
    "40-machine-null": { raw: { minutes: '{"total":60,"owner_wait":0,"machine":null,"unknown":0}' } },
    "41-unknown-missing": { raw: { minutes: '{"total":60,"owner_wait":0,"machine":60}' } },
    "42-owner-infinite": { raw: { minutes: '{"total":60,"owner_wait":1e999,"machine":60,"unknown":0}' } },
    "43-stage-minutes-string": { rawStages: { ...stagesOf(), spec: { minutes: "x", owner_wait: 0 } } },
    "44-stage-owner-missing": { rawStages: { ...stagesOf(), build: { minutes: 3 } } },
    "45-cost-total-string": { cost: { total: "1", stages: {} } },
    "46-cost-stage-string": { cost: { total: 1, stages: { spec: "1" } } },
    "47-cycles-fraction": { counts: { ...okCounts, spec_review_cycles: 1.5 } },
    "48-rounds-negative": { counts: { ...okCounts, build_rounds: -1 } },
    "49-owner-answers-string": { counts: { ...okCounts, questions: { owner: "3" } } },
    "50-no-questions": { raw: { counts: '{"spec_review_cycles":1,"build_rounds":1}' } },
    "51-added-fraction": { size: { added: 2.5 } },
    "52-removed-negative": { size: { removed: -2 } },
    "53-no-added": { raw: { size: '{"files":1,"removed":0}' } },
  };
  for (const [folder, o] of Object.entries(cases)) ledger(root, folder, o);
  chmodSync(join(root, "docs/factory/10-unreadable/ledger.md"), 0o000);
  try {
    const r = run(root);
    assert.equal(r.status, 0, r.out);
    assert.deepEqual(mustRow(r, jobRow(r, 1), "the good ledger"), ONE_ROW);
    assert.deepEqual(jobRowIds(r), [1], `only the good ledger has a row:\n${r.stdout}`);
    const all = nonEmpty(r.out);
    for (const folder of Object.keys(cases)) {
      const naming = all.filter((l) => l.includes(folder));
      assert.equal(naming.length, 1, `${folder}: one line names its pack folder\n${r.out}`);
    }
    const total = mustRow(r, namedRow(r, "Total"), "Total");
    assert.deepEqual(numbers(total), numbers(ONE_ROW), "a ledger left out is in no total");
  } finally {
    chmodSync(join(root, "docs/factory/10-unreadable/ledger.md"), 0o644);
  }
});

test("AC8: a ledger from a later version reads as version 1", () => {
  const o = {
    minutes: { total: 90, owner_wait: 30, machine: 54, unknown: 6 },
    cost: { total: 12.3456, stages: { spec: 2 } },
    counts: { spec_review_cycles: 3, build_rounds: 2, questions: { owner: 5 } },
    size: { added: 100, removed: 20 },
  };
  const v1 = checkout();
  ledger(v1, "1-good", o);
  const v2 = checkout();
  ledger(v2, "1-good", {
    ...o,
    v: 2,
    partial: ["future_key"],
    raw: { minutes: '{"total":90,"owner_wait":30,"machine":54,"unknown":6,"queued":12}' },
    extra: ['new_key: {"a":1}'],
  });
  const r1 = run(v1);
  const r2 = run(v2);
  assert.equal(r1.status, 0, r1.out);
  assert.equal(r2.status, 0, r2.out);
  assert.deepEqual(mustRow(r1, jobRow(r1, 1), "version 1"), ONE_ROW);
  assert.deepEqual(mustRow(r2, jobRow(r2, 1), "version 2"), ONE_ROW, "the same row, and the unknown partial key adds no star");
  assert.equal(r2.stdout, r1.stdout);
  assert.ok(!r2.stdout.includes("*"));
});

test("AC9: with no ledger to show, one line and exit 0", () => {
  // No docs/factory at all, and a pack folder with no ledger.md.
  const empty = checkout();
  const r1 = run(empty);
  assert.equal(r1.status, 0, r1.out);
  const lines1 = nonEmpty(r1.out);
  assert.equal(lines1.length, 1, `one line:\n${r1.out}`);
  assert.match(lines1[0], /no ledger/i);
  const noLine = lines1[0];
  const packOnly = checkout();
  mkdirSync(join(packOnly, "docs/factory/7-pack"), { recursive: true });
  writeFileSync(join(packOnly, "docs/factory/7-pack/spec.md"), "# Spec\n");
  const r2 = run(packOnly);
  assert.equal(r2.status, 0, r2.out);
  assert.deepEqual(nonEmpty(r2.out), [noLine]);

  // Every ledger left out: a line for each, then the same no-ledger line.
  const bad = checkout();
  ledger(bad, "3-no-v", { raw: { v: DROP } });
  ledger(bad, "4-no-frontmatter", { text: "# Ledger\n" });
  const r3 = run(bad);
  assert.equal(r3.status, 0, r3.out);
  const lines3 = nonEmpty(r3.out);
  assert.equal(lines3.length, 3, `two left-out lines and the no-ledger line:\n${r3.out}`);
  assert.equal(lines3.filter((l) => l === noLine).length, 1, r3.out);
  for (const folder of ["3-no-v", "4-no-frontmatter"]) {
    assert.equal(lines3.filter((l) => l.includes(folder)).length, 1, `${folder} is named:\n${r3.out}`);
    // On the same stream, the left-out line comes before the no-ledger line.
    for (const stream of [nonEmpty(r3.stdout), nonEmpty(r3.stderr)]) {
      const named = stream.findIndex((l) => l.includes(folder));
      const none = stream.indexOf(noLine);
      if (named >= 0 && none >= 0) assert.ok(named < none, `${folder}: its line comes before the no-ledger line:\n${r3.out}`);
    }
  }

  // With --csv: the header line only, replacing an existing file.
  const good = checkout();
  oneLedger(good);
  const rh = run(good, ["--csv", join(good, "h.csv")]);
  assert.equal(rh.status, 0, rh.out);
  const header = csvLines(join(good, "h.csv"))[0];
  for (const [name, root] of [["no ledger", empty], ["every ledger left out", bad]]) {
    const csv = join(root, "out.csv");
    writeFileSync(csv, "old bytes\n");
    const r = run(root, ["--csv", csv]);
    assert.equal(r.status, 0, `${name}: exit 0\n${r.out}`);
    assert.deepEqual(csvLines(csv), [header], `${name}: the header line only`);
  }
});

// ---------------------------------------------------------------------------------------------------------------------
// The command is read-only and shows no text

test("AC10: no run changes a file other than its CSV", () => {
  notRoot();
  const root = checkout();
  oneLedger(root);
  ledger(root, "2-other", { minutes: { total: 30 } });

  let before = snapshot(root);
  const plain = run(root);
  assert.equal(plain.status, 0, plain.out);
  mustRow(plain, jobRow(plain, 1), "a run with no --csv");
  assert.deepEqual(snapshot(root), before, "a run with no --csv changes nothing");

  const csv = join(root, "out.csv");
  const withCsv = run(root, ["--csv", csv]);
  assert.equal(withCsv.status, 0, withCsv.out);
  assert.ok(existsSync(csv), `no CSV:\n${withCsv.out}`);
  const after = snapshot(root);
  assert.deepEqual(Object.keys(after).filter((k) => !(k in before)), ["out.csv"], "the CSV is the one new file");
  delete after["out.csv"];
  assert.deepEqual(after, before, "a run with --csv changes nothing but its CSV");

  // Ledgers left out: unreadable, damaged, no frontmatter.
  const unreadable = ledger(root, "3-unreadable");
  ledger(root, "4-damaged", { raw: { minutes: '{"total":' } });
  ledger(root, "5-no-frontmatter", { text: "# Ledger\n" });
  chmodSync(unreadable, 0o000);
  mkdirSync(join(root, "ro"));
  writeFileSync(join(root, "ro/out.csv"), "old bytes\n");
  mkdirSync(join(root, "a folder"));
  chmodSync(join(root, "ro"), 0o555);
  try {
    before = snapshot(root);
    const left = run(root);
    assert.equal(left.status, 0, left.out);
    assert.ok(nonEmpty(left.out).some((l) => l.includes("4-damaged")), `the damaged ledger is named:\n${left.out}`);
    assert.deepEqual(snapshot(root), before, "a run with ledgers left out changes nothing");

    // CSV writes that fail, with the ledgers left out still there.
    for (const [name, path] of [["missing folder", join(root, "nope/out.csv")], ["a folder", join(root, "a folder")], ["read-only folder", join(root, "ro/out.csv")]]) {
      const r = run(root, ["--csv", path]);
      assert.equal(r.status, 1, `${name}: exit 1\n${r.out}`);
      assert.deepEqual(snapshot(root), before, `${name}: no new file at the CSV path or beside it, and no other change`);
    }
  } finally {
    chmodSync(join(root, "ro"), 0o755);
    chmodSync(unreadable, 0o644);
  }
});

test("AC11: no canary text reaches the output or the CSV", () => {
  const CANARY = "CANARY 565";
  const root = checkout();
  // A ledger that reads: the canary in its partial list, in a stage name the tables don't read, in its head and body.
  oneLedger(root, "1-good", {
    partial: ["owner_wait", CANARY],
    cost: { total: 12.3456, stages: { spec: 2, [CANARY]: 1.5 } },
    raw: { head: JSON.stringify(CANARY) },
    body: CANARY,
  });
  // Ledgers left out: the canary in place of a number, of started, of a stage name, of v, of the partial list, and in
  // lines whose parse error would repeat them.
  ledger(root, "2-number", { raw: { minutes: JSON.stringify({ total: CANARY, owner_wait: 0, machine: 60, unknown: 0 }) } });
  ledger(root, "3-started", { raw: { started: JSON.stringify(CANARY) } });
  ledger(root, "4-stage", { rawStages: { ...Object.fromEntries(STAGES.filter((s) => s !== "pr").map((s) => [s, { minutes: 0, owner_wait: 0 }])), [CANARY]: { minutes: 0, owner_wait: 0 } } });
  ledger(root, "5-v", { raw: { v: CANARY } });
  ledger(root, "6-partial", { raw: { partial: CANARY } });
  ledger(root, "7-parse", { raw: { minutes: `{"total": ${CANARY}}` } });
  ledger(root, "8-parse-counts", { raw: { counts: `${CANARY} {` } });
  ledger(root, "9-started-unquoted", { raw: { started: `${CANARY}-01-01T00:00:00.000Z` } });

  const csv = join(root, "out.csv");
  const r = run(root, ["--csv", csv]);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(jobRowIds(r), [1], `only the good ledger has a row:\n${r.stdout}`);
  assert.deepEqual(mustRow(r, jobRow(r, 1), "the good ledger"), ["1 good", "2026-12-10", "1.5", "0.5*", "0.9", "0.1", "$12.35", "3", "2", "5", "100", "20"]);
  assert.ok(existsSync(csv), `no CSV:\n${r.out}`);
  const text = readFileSync(csv, "utf8");
  const rows = csvLines(csv);
  assert.equal(rows.length, 2, text);
  assert.equal(rows[1].split(",").at(-1), "owner_wait", "the canary is dropped from the partial column");
  for (const [where, s] of [["stdout", r.stdout], ["stderr", r.stderr], ["the CSV", text]]) {
    assert.doesNotMatch(s, /canary/i, `the canary shows in ${where}:\n${s}`);
  }
});

test("AC13: wrong arguments and no git repository print one line, write nothing and exit 1", () => {
  const root = checkout();
  oneLedger(root);
  for (const args of [["--bogus"], ["out.csv"], ["--csv"], ["--csv", "out.csv", "--bogus"], ["--bogus", "--csv", "out.csv"]]) {
    const before = snapshot(root);
    const r = run(root, args);
    assert.equal(r.status, 1, `${args.join(" ")}: exit 1\n${r.out}`);
    assert.equal(r.stdout, "", `${args.join(" ")}: nothing on stdout`);
    const err = nonEmpty(r.stderr);
    assert.equal(err.length, 1, `${args.join(" ")}: one line\n${r.stderr}`);
    assert.match(err[0], /usage/i, `${args.join(" ")}: a usage line`);
    assert.deepEqual(snapshot(root), before, `${args.join(" ")}: no file written`);
  }

  const outside = tempDir("factory ledgers no git-");
  const probe = spawnSync("git", ["-C", outside, "rev-parse", "--show-toplevel"], { env: gitEnv(), encoding: "utf8" });
  assert.notEqual(probe.status, 0, `fixture: ${outside} must be outside any git repository`);
  oneLedger(outside);
  const before = snapshot(outside);
  const r = run(outside, ["--csv", "out.csv"]);
  assert.equal(r.status, 1, r.out);
  const lines = nonEmpty(r.out);
  assert.equal(lines.length, 1, `one line:\n${r.out}`);
  assert.match(lines[0], /git/i, "the line says it is not in a git repository");
  assert.deepEqual(snapshot(outside), before, "no file written");
});
