// `pnpm factory:ledgers [--csv <file>]` (issue #565): prints one row per factory job from the frontmatter of every
// `docs/factory/<id>-<slug>/ledger.md` in the checkout it runs from, a Total and a Median row, and a table per stage.
// With `--csv <file>` it also writes the rows in raw units, through a temporary file and a rename. Reads nothing
// outside docs/factory/, writes nothing but the CSV and makes no network call. Shows numbers, dates, stage names,
// partial keys and pack folder names only, never an error message or other text from a ledger. Node's built-in modules
// only. Format: .claude/skills/factory/formats/ledger.md.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { NAME, STAGES, field, frontmatter, writeAtomic } from "./factory-state.mjs";

const USAGE = "ledgers: usage: pnpm factory:ledgers [--csv <file>]";
const FOOT = "* partial: a lower bound";
const PACK = /^(\d+)-(.+)$/;
const STARTED = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{3})?Z$/;

// One fixed line, never the error's message or stack, which can hold a line of input.
process.on("uncaughtException", () => {
  console.error("ledgers: failed");
  process.exit(1);
});
// `| head` closes stdout early: stop quietly.
process.stdout.on("error", () => process.exit(0));

// ---------------------------------------------------------------------------------------------------------------------
// Reading a ledger.

const isObject = (x) => typeof x === "object" && x !== null && !Array.isArray(x);
const isNum = (x) => typeof x === "number" && Number.isFinite(x);
const isWhole = (x) => Number.isInteger(x) && x >= 0;

function need(ok) {
  if (!ok) throw new Error("bad value");
}

// A frontmatter line that holds one JSON object.
function json(fm, key) {
  const v = field(fm, key);
  need(v !== undefined);
  const parsed = JSON.parse(v);
  need(isObject(parsed));
  return parsed;
}

// The numbers of one ledger, or a throw when any check fails. Keeps no text but partial key names.
function readLedger(path) {
  const fm = frontmatter(readFileSync(path, "utf8"));
  need(fm);
  need(/^[1-9]\d*$/.test(field(fm, "v") ?? ""));

  const rawStarted = field(fm, "started") ?? "";
  need(STARTED.test(rawStarted));
  const date = new Date(rawStarted);
  need(!Number.isNaN(date.getTime()));
  const started = date.toISOString();
  need(started.slice(0, 19) === rawStarted.slice(0, 19));

  const list = /^\[(.*)\]$/.exec(field(fm, "partial") ?? "");
  need(list);
  const partial = list[1].trim() === "" ? [] : list[1].split(",").map((s) => s.trim()).filter((s) => NAME.test(s));

  const m = json(fm, "minutes");
  need(["total", "owner_wait", "machine", "unknown"].every((k) => isNum(m[k])));

  const st = json(fm, "stages");
  const stages = {};
  for (const s of STAGES) {
    need(isObject(st[s]) && isNum(st[s].minutes) && isNum(st[s].owner_wait));
    stages[s] = { minutes: st[s].minutes, owner_wait: st[s].owner_wait, cost: 0 };
  }

  const cost = json(fm, "cost");
  need(isNum(cost.total));
  if (cost.stages !== undefined) {
    need(isObject(cost.stages));
    for (const s of STAGES) {
      if (cost.stages[s] === undefined) continue;
      need(isNum(cost.stages[s]));
      stages[s].cost = cost.stages[s];
    }
  }

  const c = json(fm, "counts");
  need(isWhole(c.spec_review_cycles) && isWhole(c.build_rounds) && isObject(c.questions) && isWhole(c.questions.owner));
  const size = json(fm, "size");
  need(isWhole(size.added) && isWhole(size.removed));

  return {
    started,
    partial,
    minutes: { total: m.total, owner_wait: m.owner_wait, machine: m.machine, unknown: m.unknown },
    stages,
    cost: cost.total,
    counts: [c.spec_review_cycles, c.build_rounds, c.questions.owner, size.added, size.removed],
  };
}

// ---------------------------------------------------------------------------------------------------------------------
// The tables.

// A value rounded half up on its decimal value, not its binary one: 1.45 -> 1.5, not 1.4.
const roundHalfUp = (x) => Math.round(Number(x.toPrecision(12)));

// Each kind of number is kept as a whole count of its smallest shown unit: tenths of an hour, cents, ones.
const KINDS = {
  hours: { units: (min) => roundHalfUp((min / 60) * 10), show: (u) => (u / 10).toFixed(1) },
  dollars: { units: (usd) => roundHalfUp(usd * 100), show: (u) => `$${(u / 100).toFixed(2)}` },
  count: { units: (n) => n, show: (u) => String(u) },
};

const cell = (kind, units, star) => ({ text: KINDS[kind].show(units) + (star ? "*" : ""), units, star });

const totalCell = (kind, cells) => cell(kind, cells.reduce((sum, c) => sum + c.units, 0), cells.some((c) => c.star));

// The median of the shown numbers, starred when a cell that holds a middle value it took has a star.
function medianCell(kind, cells) {
  const sorted = cells.map((c) => c.units).sort((a, b) => a - b);
  const n = sorted.length;
  const mids = n % 2 ? [sorted[(n - 1) / 2]] : [sorted[n / 2 - 1], sorted[n / 2]];
  const units = roundHalfUp(mids.reduce((a, b) => a + b, 0) / mids.length);
  return cell(kind, units, cells.some((c) => c.star && mids.includes(c.units)));
}

// Columns padded to their widest cell, two spaces apart, numbers right-aligned, and the footnote when a cell has a
// star. In a column with a star, a number without one ends in a space, so the digits line up.
function render(header, rows, leftCols) {
  const starred = header.map((_, i) => rows.some((r) => r[i].star));
  const texts = [header, ...rows.map((r) => r.map((c, i) => (typeof c === "string" ? c : c.text + (starred[i] && !c.star ? " " : ""))))];
  const widths = header.map((_, i) => Math.max(...texts.map((r) => r[i].length)));
  const lines = texts.map((r) => r.map((t, i) => (i < leftCols ? t.padEnd(widths[i]) : t.padStart(widths[i]))).join("  ").trimEnd());
  if (starred.some(Boolean)) lines.push(FOOT);
  return lines.join("\n");
}

const JOB_KINDS = ["hours", "hours", "hours", "hours", "dollars", "count", "count", "count", "count", "count"];

function jobTable(jobs) {
  const rows = jobs.map((j) => {
    const p = (key) => j.partial.includes(key);
    const nums = [j.minutes.total, j.minutes.owner_wait, j.minutes.machine, j.minutes.unknown, j.cost, ...j.counts];
    const stars = [false, p("owner_wait"), p("machine_minutes"), false, p("cost"), false, false, false, false, false];
    return [`${j.id} ${j.slug}`, j.started.slice(0, 10), ...nums.map((x, i) => cell(JOB_KINDS[i], KINDS[JOB_KINDS[i]].units(x), stars[i]))];
  });
  const column = (i) => rows.map((r) => r[i + 2]);
  const total = ["Total", "", ...JOB_KINDS.map((k, i) => totalCell(k, column(i)))];
  const median = ["Median", "", ...JOB_KINDS.map((k, i) => medianCell(k, column(i)))];
  const header = ["Job", "Started", "Total h", "Owner wait h", "Machine h", "Unknown h", "Cost", "Spec reviews", "Build rounds", "Owner answers", "Added", "Removed"];
  return render(header, [...rows, total, median], 2);
}

function stageTable(jobs) {
  const any = (key) => jobs.some((j) => j.partial.includes(key));
  const sum = (s, k) => jobs.reduce((acc, j) => acc + j.stages[s][k], 0);
  const allCost = STAGES.reduce((acc, s) => acc + sum(s, "cost"), 0);
  const rows = STAGES.map((s) => {
    const share = allCost === 0 ? 0 : roundHalfUp((sum(s, "cost") / allCost) * 100);
    return [
      s,
      cell("hours", KINDS.hours.units(sum(s, "minutes")), any("stage_minutes")),
      cell("hours", KINDS.hours.units(sum(s, "owner_wait")), any("owner_wait")),
      cell("dollars", KINDS.dollars.units(sum(s, "cost")), any("cost")),
      { text: `${share}%${any("cost") ? "*" : ""}`, star: any("cost") },
    ];
  });
  return render(["Stage", "Hours", "Owner wait h", "Cost", "Share"], rows, 1);
}

// ---------------------------------------------------------------------------------------------------------------------
// The CSV.

const quote = (s) => (/[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s);

function csvText(jobs) {
  const header = ["id", "slug", "started", "total_minutes", "owner_wait_minutes", "machine_minutes", "unknown_minutes", "cost", "spec_review_cycles", "build_rounds", "questions_owner", "lines_added", "lines_removed", ...STAGES.flatMap((s) => [`${s}_minutes`, `${s}_cost`]), "partial"];
  const lines = jobs.map((j) =>
    [
      String(j.id),
      j.slug,
      j.started,
      ...[j.minutes.total, j.minutes.owner_wait, j.minutes.machine, j.minutes.unknown].map(String),
      j.cost.toFixed(4),
      ...j.counts.map(String),
      ...STAGES.flatMap((s) => [String(j.stages[s].minutes), j.stages[s].cost.toFixed(4)]),
      j.partial.join(" "),
    ]
      .map(quote)
      .join(","),
  );
  return [header.join(","), ...lines].join("\n") + "\n";
}

// ---------------------------------------------------------------------------------------------------------------------
// The run. Returns the exit code, so stdout drains before the process ends.

function main() {
  const args = process.argv.slice(2);
  if (args[0] === "--") args.shift();
  const csvOk = args.length === 2 && args[0] === "--csv" && args[1] !== "" && !args[1].startsWith("--");
  if (args.length !== 0 && !csvOk) {
    console.error(USAGE);
    return 1;
  }
  const csv = csvOk ? args[1] : null;
  // pnpm runs the script from the package root and keeps the folder the command was typed in in INIT_CWD.
  const csvPath = csv === null ? null : resolve(process.env.INIT_CWD || process.cwd(), csv);

  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
  const git = spawnSync("git", ["rev-parse", "--show-toplevel"], { encoding: "utf8", env, timeout: 30_000, stdio: ["ignore", "pipe", "ignore"] });
  const root = git.status === 0 && typeof git.stdout === "string" ? git.stdout.trim() : "";
  if (!root) {
    console.error("ledgers: not in a git repository");
    return 1;
  }

  const base = join(root, "docs/factory");
  let folders = [];
  try {
    folders = readdirSync(base);
  } catch {}
  const packs = folders
    .map((folder) => ({ folder, m: PACK.exec(folder) }))
    .filter(({ folder, m }) => m && existsSync(join(base, folder, "ledger.md")))
    .sort((a, b) => Number(a.m[1]) - Number(b.m[1]) || (a.folder < b.folder ? -1 : 1));

  const jobs = [];
  for (const { folder, m } of packs) {
    try {
      jobs.push({ id: Number(m[1]), slug: m[2], ...readLedger(join(base, folder, "ledger.md")) });
    } catch {
      console.error(`ledgers: left out docs/factory/${folder}/ledger.md: can't read its frontmatter`);
    }
  }

  if (jobs.length === 0) console.error("ledgers: no ledger to show");
  else console.log(`${jobTable(jobs)}\n\n${stageTable(jobs)}`);

  if (csvPath !== null) {
    try {
      writeAtomic(csvPath, csvText(jobs));
    } catch {
      console.error("ledgers: the CSV was not written");
      return 1;
    }
    console.error(`ledgers: wrote ${csv}`);
  }
  return 0;
}

process.exitCode = main();
