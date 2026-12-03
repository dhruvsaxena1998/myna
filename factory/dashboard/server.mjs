// Factory dashboard server: reads job files (.claude/skills/factory/format.md) and serves the board.
// Read-only, except POST /api/start, which opens Terminal.app running `claude "/factory <issue>"`, and the OTLP
// receiver on its own port, which stores the usage records Claude Code sends under .scratch/factory/otel/ (#405).
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { execFileSync, execFile } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import YAML from "yaml";
import MarkdownIt from "markdown-it";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const md = new MarkdownIt({ html: false, linkify: true });

export const COLUMNS = ["needs-you", "spec", "enrich", "build", "review", "pr", "done"];

/** The main checkout: job state lives there even when the server runs from a worktree. */
function mainRoot() {
  const out = execFileSync("git", ["worktree", "list", "--porcelain"], { cwd: HERE, encoding: "utf8" });
  return out.split("\n")[0].replace(/^worktree /, "");
}

export function frontmatter(text) {
  const m = /^---\n([\s\S]*?)\n---/.exec(text);
  return m ? YAML.parse(m[1]) ?? {} : {};
}

export function readConfig(root) {
  const text = fs.readFileSync(path.join(root, ".claude/factory/config.md"), "utf8");
  const val = (key, dflt) => new RegExp(`^${key}:\\s*([\\w-]+)`, "m").exec(text)?.[1] ?? dflt;
  return { port: Number(val("port", 4317)), otlpPort: Number(val("otlp_port", 4318)), tracker: val("tracker", "github"), stallMinutes: Number(val("stall_minutes", 30)) };
}

export function column(state) {
  if (state.waiting) return "needs-you";
  return COLUMNS.includes(state.stage) ? state.stage : null; // abandoned and unknown stages are hidden
}

/** `YYYY-MM-DD HH:MM actor: text` lines; anything else is skipped. */
export function parseEvents(text, job) {
  return text
    .split("\n")
    .map((l) => /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}) ([\w-]+): (.*)$/.exec(l))
    .filter(Boolean)
    .map(([, time, actor, what]) => ({ time, actor, what, job }));
}

/** Resolve `name` inside `dir`, or null if it escapes it or isn't a plain relative path. */
export function safeJoin(dir, name) {
  if (!/^[\w.-]+(\/[\w.-]+)?$/.test(name) || name.split("/").includes("..")) return null;
  const p = path.resolve(dir, name);
  return p.startsWith(path.resolve(dir) + path.sep) ? p : null;
}

const read = (p) => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "");

function packDir(root, s) {
  const rel = `docs/factory/${s.id}-${s.slug}`;
  const inTree = s.worktree && path.join(s.worktree, rel);
  return inTree && fs.existsSync(inTree) ? inTree : path.join(root, rel);
}

/** Every job's state.md, abandoned ones too (analytics' shared_with needs them; loadJobs drops them). */
function readStates(root) {
  const base = path.join(root, ".scratch/factory");
  if (!fs.existsSync(base)) return [];
  return fs
    .readdirSync(base, { withFileTypes: true })
    .filter((d) => d.isDirectory() && fs.existsSync(path.join(base, d.name, "state.md")))
    .map((d) => {
      const s = frontmatter(read(path.join(base, d.name, "state.md")));
      s.id ??= d.name;
      return s;
    });
}

export function loadJobs(root, stallMinutes = 30, now = Date.now()) {
  return readStates(root)
    .map((s) => {
      const pack = packDir(root, s);
      const beat = s.heartbeat ? Date.parse(s.heartbeat) : NaN;
      return {
        ...s,
        column: column(s),
        pack,
        stalled: s.stage !== "done" && s.stage !== "abandoned" && (Number.isNaN(beat) || now - beat > stallMinutes * 60_000),
        events: parseEvents(read(path.join(pack, "events.md")), s.id),
      };
    })
    .filter((j) => j.column);
}

// The pack view (#401): one tab per pack file kind, in this order, then unknown top-level .md files, then Exhibits.
const KNOWN = [
  ["spec", "Spec", (f) => f === "spec.md"],
  ["design", "Design", (f) => f === "design.md"],
  ["questions", "Questions", (f) => f === "questions.md"],
  ["context", "Context", (f) => f === "context.md"],
  ["research", "Research", (f) => /^research\/[^/]+\.md$/.test(f)],
  ["prototype", "Prototype", (f) => f === "prototype.md"],
  ["verify", "Evidence", (f) => f === "verify.md"],
  ["trials", "Trials", (f) => /^trial-\d+\.md$/.test(f)],
  ["build", "Build", (f) => f === "build.md"],
  ["timeline", "Timeline", (f) => f === "events.md"],
];
const TAGS = /\[(test|reading|screenshot|after apply)\]/g;
const stripFront = (text) => text.replace(/^---\n(?:[\s\S]*?\n)?---(\n|$)/, "");
const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 60);
const base = (f) => f.replace(/^.*\//, "").replace(/\.md$/, "");

/** Check tags become chips, except inside code (markdown-it has already escaped any raw HTML). */
const chips = (html) => html.split(/(<pre[\s\S]*?<\/pre>|<code>[\s\S]*?<\/code>)/).map((part, i) => (i % 2 ? part : part.replace(TAGS, '<span class="chip">$1</span>'))).join("");

/**
 * One file as foldable html: `##` sections shown (`## Round <n>` folds, the highest n open), `###` items fold
 * (open under `## Open` when `openItems`). Text before the first `##`, `#` headings included, shows as written.
 * Pushes the file's `##` headings to `nav` at `depth`; `ids` makes ids unique within the tab.
 */
function renderFile(text, { prefix, nav, depth, ids, openItems = false }) {
  const env = {};
  const tokens = md.parse(stripFront(text), env);
  const parts = [{ level: 0, body: [] }];
  for (let i = 0; i < tokens.length; i++) {
    const t = tokens[i];
    if (t.type === "heading_open" && t.level === 0 && (t.tag === "h2" || t.tag === "h3")) {
      const inline = tokens[i + 1];
      const title = inline.children.filter((c) => c.type === "text" || c.type === "code_inline").map((c) => c.content).join("");
      parts.push({ level: t.tag === "h2" ? 2 : 3, title, head: md.renderer.renderInline(inline.children, md.options, env), body: [] });
      i += 2;
    } else parts.at(-1).body.push(t);
  }
  const html = (p) => md.renderer.render(p.body, md.options, env);
  const uid = (s) => {
    let id = `${prefix}-${slug(s) || "x"}`;
    for (let n = 2; ids.has(id); n++) id = `${prefix}-${slug(s) || "x"}-${n}`;
    return ids.add(id), id;
  };
  const roundN = (p) => (p.level === 2 ? Number(/^Round (\d+)/.exec(p.title)?.[1] ?? NaN) : NaN);
  const lastRound = Math.max(...parts.map(roundN).filter((n) => !Number.isNaN(n)));
  let out = html(parts[0]);
  let section = null; // the closing tag of the open `##` wrapper
  let current = null; // the `##` part that `###` items sit under
  const close = () => section && ((out += section), (section = null));
  for (const p of parts.slice(1)) {
    if (p.level === 2) {
      close();
      const id = uid(p.title);
      nav.push({ id, title: p.title, depth });
      const n = roundN(p);
      out += Number.isNaN(n) ? `<section id="${id}"><h2>${p.head}</h2>${html(p)}` : `<details id="${id}" data-fold${n === lastRound ? " open" : ""}><summary><h2>${p.head}</h2></summary>${html(p)}`;
      section = Number.isNaN(n) ? "</section>" : "</details>";
      current = { title: p.title, open: openItems && p.title.trim() === "Open" };
    } else {
      const body = html(p);
      const who = /(?:<p>|\n)Answer:(?:(?!<\/p>)[\s\S])*\((user|enrich)\)<\/p>/.exec(body)?.[1];
      out += `<details id="${uid(`${current?.title ?? ""}-${p.title}`)}" data-fold${current?.open ? " open" : ""}><summary><h3>${p.head}${who ? ` <span class="chip">${who}</span>` : ""}</h3></summary>${body}</details>`;
    }
  }
  close();
  return out;
}

/** The job sheet's tabs for a pack folder (#401). A missing folder or one with no content gives no tabs. */
export function packView(pack) {
  if (!fs.existsSync(pack)) return { tabs: [] };
  const list = (sub) => (fs.existsSync(path.join(pack, sub)) ? fs.readdirSync(path.join(pack, sub)).map((f) => (sub ? `${sub}/${f}` : f)) : []);
  const byName = (a, b) => a.localeCompare(b, "en", { numeric: true });
  const mdFiles = [...list(""), ...list("research")].filter((f) => f.endsWith(".md") && fs.statSync(path.join(pack, f), { throwIfNoEntry: false })?.isFile()).sort(byName);
  const text = Object.fromEntries(mdFiles.map((f) => [f, read(path.join(pack, f))]));
  const has = (f) => stripFront(text[f]).trim() !== "";
  const groups = [
    ...KNOWN.map(([key, label, match]) => ({ key, label, files: mdFiles.filter(match) })),
    ...mdFiles.filter((f) => !f.includes("/") && !KNOWN.some(([, , match]) => match(f))).map((f) => ({ key: f, label: base(f), files: [f] })),
  ];
  const tabs = [];
  for (const g of groups) {
    const files = g.files.filter(has);
    if (!files.length) continue;
    if (g.key === "timeline") {
      tabs.push({ key: g.key, label: g.label, events: parseEvents(text[files[0]], null) });
      continue;
    }
    const nav = [];
    const ids = new Set();
    const prefix = `pv-${slug(g.key)}`;
    let html;
    if (g.key === "trials" || g.key === "research") {
      html = files
        .map((f, i) => {
          const id = `${prefix}-${slug(base(f))}`;
          const name = md.utils.escapeHtml(base(f)); // file names skip markdown-it, so escape them here
          nav.push({ id, title: base(f), depth: 0 });
          const inner = renderFile(text[f], { prefix: id, nav, depth: 1, ids });
          return g.key === "trials"
            ? `<details id="${id}" data-fold${i === files.length - 1 ? " open" : ""}><summary><h2>${name}</h2></summary>${inner}</details>`
            : `<section id="${id}"><h2>${name}</h2>${inner}</section>`;
        })
        .join("");
    } else html = renderFile(text[files[0]], { prefix, nav, depth: 0, ids, openItems: g.key === "questions" });
    let label = g.label;
    if (g.key === "questions") {
      const open = /^## Open[ \t]*$([\s\S]*?)(?=^## |(?![\s\S]))/m.exec(stripFront(text[files[0]]))?.[1] ?? "";
      label += ` (${(open.match(/^### /gm) ?? []).length})`;
    }
    // Only packView writes a raw "<details": markdown-it (html: false) escapes any "<" from pack text.
    tabs.push({ key: g.key, label, html: chips(html), nav, foldable: html.includes("<details ") });
  }
  const images = list("exhibits").filter((f) => f.endsWith(".png")).sort(byName);
  if (images.length) tabs.push({ key: "exhibits", label: `Exhibits (${images.length})`, images });
  return { tabs };
}

function backlog(root, tracker) {
  if (tracker === "scratch") {
    const base = path.join(root, ".scratch");
    return fs
      .readdirSync(base, { withFileTypes: true })
      .filter((d) => d.isDirectory() && fs.existsSync(path.join(base, d.name, "issues")))
      .flatMap((d) =>
        fs.readdirSync(path.join(base, d.name, "issues")).filter((f) => /^\d+-.*\.md$/.test(f)).map((f) => {
          const text = read(path.join(base, d.name, "issues", f));
          const status = /^Status:\s*(\S+)/m.exec(text)?.[1] ?? "needs-triage";
          return { id: `${d.name}-${f.slice(0, f.indexOf("-"))}`, title: /^#\s+(.*)$/m.exec(text)?.[1] ?? f, group: d.name, labels: [status] };
        }),
      )
      .filter((i) => !["done", "wontfix"].includes(i.labels[0]));
  }
  const out = execFileSync("gh", ["issue", "list", "--state", "open", "--limit", "500", "--json", "number,title,labels,milestone,updatedAt"], { cwd: root, encoding: "utf8" });
  return JSON.parse(out).map((i) => ({ id: String(i.number), title: i.title, group: i.milestone?.title ?? "No milestone", labels: i.labels.map((l) => l.name), updatedAt: i.updatedAt }));
}

const ISSUE_ID = /^(\d+|[a-z0-9-]+-\d+)$/;

function startJob(root, id) {
  const shq = (s) => `'${s.replace(/'/g, `'\\''`)}'`;
  const cmd = `cd ${shq(root)} && claude ${shq(`/factory ${id}`)}`;
  const script = `tell application "Terminal" to do script ${JSON.stringify(cmd)}\ntell application "Terminal" to activate`;
  return new Promise((resolve) => execFile("osascript", ["-e", script], (err) => resolve({ opened: !err, command: `claude "/factory ${id}"`, error: err?.message })));
}

const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".json": "application/json" };

/** An OTLP attribute's value from `[{ key, value: { stringValue | intValue | doubleValue | boolValue } }]`. */
export function attr(list, key) {
  const v = Array.isArray(list) ? list.find((a) => a?.key === key)?.value : undefined;
  return v ? (v.stringValue ?? v.intValue ?? v.doubleValue ?? v.boolValue) : undefined;
}

const arr = (x) => (Array.isArray(x) ? x : []);

/** Append each log record of an OTLP/JSON body, as received, to `<dir>/<session>.jsonl` (or `_unknown.jsonl`). */
export function storeLogs(dir, body) {
  const out = new Map();
  for (const rl of arr(body?.resourceLogs))
    for (const sl of arr(rl?.scopeLogs))
      for (const record of arr(sl?.logRecords)) {
        const resource = rl.resource?.attributes ?? [];
        const s = String(attr(record?.attributes, "session.id") ?? attr(resource, "session.id") ?? "");
        const name = /^[\w-]+$/.test(s) ? s : "_unknown"; // the id becomes a file name only when it can't leave dir
        out.set(name, (out.get(name) ?? "") + JSON.stringify({ resource, record }) + "\n");
      }
  if (out.size) fs.mkdirSync(dir, { recursive: true });
  for (const [name, text] of out) fs.appendFileSync(path.join(dir, `${name}.jsonl`), text); // one write per file and batch
}

const END = new Set(["done", "abandoned"]);
const KINDS = [["input", "input_tokens"], ["output", "output_tokens"], ["cache_read", "cache_read_tokens"], ["cache_creation", "cache_creation_tokens"]];

/** A job's window in ms: first `steps` start (in) to its done/abandoned start (out), or `now` while running. */
function jobWindow(s, now) {
  const steps = arr(s.steps);
  if (!steps.length) return null;
  const end = steps.find((x) => END.has(x?.stage));
  return { from: Date.parse(steps[0].start), to: end ? Date.parse(end.start) : now }; // start has no offset: local time
}

/** The job's records inside its window, oldest first. A line that doesn't parse (cut short by a crash) is skipped. */
function jobRecords(root, s, win) {
  const out = [];
  for (const id of new Set(arr(s.sessions).map(String))) {
    if (!/^[\w-]+$/.test(id)) continue;
    for (const line of read(path.join(root, ".scratch/factory/otel", `${id}.jsonl`)).split("\n")) {
      let A;
      try {
        A = JSON.parse(line).record.attributes;
      } catch {
        continue;
      }
      const t = Date.parse(attr(A, "event.timestamp"));
      if (t >= win.from && t < win.to) out.push({ t, A, event: attr(A, "event.name"), agent: attr(A, "agent_id"), parent: attr(A, "parent_agent_id") });
    }
  }
  return out.sort((a, b) => a.t - b.t);
}

/** Tokens and cost of request records; null when there are none, or for a field none carries (not measured is never 0). */
function sums(reqs) {
  if (!reqs.length) return { tokens: null, cost_usd: null };
  const total = (key) => (reqs.some((r) => attr(r.A, key) !== undefined) ? reqs.reduce((n, r) => n + (Number(attr(r.A, key)) || 0), 0) : null);
  const tokens = Object.fromEntries(KINDS.map(([k, key]) => [k, total(key)]));
  const kinds = Object.values(tokens);
  tokens.total = kinds.every((n) => n === null) ? null : kinds.reduce((a, n) => a + n, 0); // a null kind adds 0
  return { tokens, cost_usd: total("cost_usd") };
}
const models = (reqs) => [...new Set(reqs.map((r) => attr(r.A, "model")).filter(Boolean))].join(", ") || null;

/** `GET /api/jobs/<id>/analytics`: a job's usage from its state.md `sessions` and `steps` and the stored records (#405). */
export function analytics(root, id, now = Date.now()) {
  const states = readStates(root);
  const s = states.find((x) => String(x.id) === String(id)) ?? {};
  const win = jobWindow(s, now);
  const recs = win ? jobRecords(root, s, win) : [];
  const reqs = recs.filter((r) => r.event === "api_request");

  // An agent's parent is the parent_agent_id of its earliest record with one; its group is everything under its top agent.
  const parent = new Map();
  for (const r of recs) if (r.agent && r.parent && !parent.has(r.agent)) parent.set(r.agent, r.parent);
  const top = (a) => {
    for (const seen = new Set(); parent.has(a) && !seen.has(a); a = parent.get(a)) seen.add(a);
    return a;
  };
  const entries = win ? arr(s.steps) : [];
  const starts = entries.map((e) => Date.parse(e.start));
  const groupStep = new Map(); // top agent -> index of the entry whose span holds the group's earliest record
  for (const r of recs) if (r.agent && !groupStep.has(top(r.agent))) groupStep.set(top(r.agent), starts.findLastIndex((st) => st <= r.t));
  const firstSeen = [...new Set(recs.map((r) => r.agent).filter(Boolean))];

  const steps = entries.flatMap((e, i) => {
    if (END.has(e?.stage)) return [];
    const mine = reqs.filter((r) => r.agent && groupStep.get(top(r.agent)) === i);
    const ids = firstSeen.filter((a) => mine.some((r) => r.agent === a));
    const agent_rows = ids.map((a) => {
      const own = mine.filter((r) => r.agent === a);
      const done = recs.find((r) => r.agent === a && r.event === "subagent_completed" && attr(r.A, "agent_type"));
      return { id: a, parent: parent.get(a) ?? null, name: own.map((r) => attr(r.A, "agent.name")).find(Boolean) ?? (done ? attr(done.A, "agent_type") : null), model: models(own), ...sums(own) };
    });
    const end = i + 1 < starts.length ? starts[i + 1] : now;
    const { tokens, cost_usd } = sums(mine);
    return [{ stage: e.stage, round: e.round ?? null, start: e.start, run_ms: end - starts[i], agents: ids.length || null, tokens, cost_usd, agent_rows }];
  });

  const fore = reqs.filter((r) => !r.agent);
  const mySessions = new Set(arr(s.sessions).map(String));
  const shared_with = win
    ? states
        .filter((o) => String(o.id) !== String(id) && arr(o.sessions).some((x) => mySessions.has(String(x))))
        .filter((o) => {
          const w = jobWindow(o, now);
          return w && w.from < win.to && win.from < w.to;
        })
        .map((o) => String(o.id))
    : [];
  const measured = reqs.length > 0;
  return {
    measured,
    wall_ms: win ? win.to - win.from : null,
    ...sums(reqs),
    subagents: measured ? new Set(reqs.map((r) => r.agent).filter(Boolean)).size : null,
    foreman: fore.length ? { model: models(fore), ...sums(fore) } : null,
    steps,
    shared_with,
  };
}

/**
 * DNS rebinding makes a web page same-origin with a localhost port, past any content-type or custom-header check,
 * so both listeners serve only requests addressed to 127.0.0.1 or localhost at their own port (AC40, precedent P3).
 */
const hostOk = (req, server) => [`127.0.0.1:${server.address().port}`, `localhost:${server.address().port}`].includes(req.headers.host);

/** The receiver: `POST /v1/logs`, OTLP/HTTP JSON only. Never returns a stored record. */
function receive(dir) {
  return function (req, res) {
    const reply = (code, body) => (res.writeHead(code, { "content-type": "application/json" }), res.end(JSON.stringify(body)));
    if (!hostOk(req, this)) return reply(403, { error: "forbidden host" });
    if (req.method !== "POST" || new URL(req.url, "http://localhost").pathname !== "/v1/logs") return reply(404, { error: "not found" });
    // application/json from another origin needs a CORS preflight, which this server never answers, so web pages can't write.
    if (!/^application\/json\s*(;|$)/i.test(req.headers["content-type"] ?? "")) return reply(415, { error: "content-type must be application/json" });
    let data = "";
    req.setEncoding("utf8");
    req.on("data", (c) => (data += c));
    req.on("end", () => {
      let body;
      try {
        body = JSON.parse(data);
      } catch {
        return reply(400, { error: "body is not JSON" });
      }
      try {
        storeLogs(dir, body);
      } catch (e) {
        console.error("factory dashboard:", e); // never in the reply: e.message can hold the home path (AC41)
        return reply(500, { error: "could not store the records" });
      }
      reply(200, {});
    });
  };
}

/**
 * Serve the board on `port` and the OTLP receiver on `otlpPort` (both from config.md by default; 0 lets the OS pick).
 * Resolves once both have tried to listen, with the two servers and a `close()` that stops everything.
 */
export async function start({ root = mainRoot(), port, otlpPort } = {}) {
  const cfg = readConfig(path.resolve(HERE, "../..")); // committed config: this checkout's copy, not main's
  port ??= cfg.port;
  otlpPort ??= cfg.otlpPort;
  const dist = path.join(HERE, "dist");
  const clients = new Set();
  let backlogCache = { at: 0, data: null };

  // fs.watch every folder a job writes to; re-armed whenever the set of folders changes.
  const watchers = new Map();
  let timer;
  const notify = () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      rewatch();
      for (const res of clients) res.write("event: change\ndata: {}\n\n");
    }, 250);
  };
  function rewatch() {
    fs.mkdirSync(path.join(root, ".scratch/factory"), { recursive: true });
    const want = new Set([path.join(root, ".scratch/factory"), ...loadJobs(root).map((j) => j.pack).filter(fs.existsSync)]);
    for (const [dir, w] of watchers) if (!want.has(dir)) (w.close(), watchers.delete(dir));
    for (const dir of want) if (!watchers.has(dir)) watchers.set(dir, fs.watch(dir, { recursive: true }, notify));
  }
  rewatch();

  const json = (res, code, body) => (res.writeHead(code, { "content-type": "application/json" }), res.end(JSON.stringify(body)));

  const server = http.createServer(async (req, res) => {
    if (!hostOk(req, server)) return json(res, 403, { error: "forbidden host" });
    const url = new URL(req.url, "http://localhost");
    const p = url.pathname;
    try {
      if (p === "/api/health") return json(res, 200, { ok: true });
      if (p === "/api/jobs") {
        const jobs = loadJobs(root, cfg.stallMinutes);
        const main = frontmatter(read(path.join(root, ".scratch/factory/main.md")));
        return json(res, 200, { jobs: jobs.map(({ events, ...j }) => ({ ...j, lastEvent: events.at(-1) ?? null })), feed: jobs.flatMap((j) => j.events).sort((a, b) => b.time.localeCompare(a.time)).slice(0, 30), main });
      }
      let m = /^\/api\/jobs\/([\w-]+)\/view$/.exec(p);
      if (m) {
        const job = loadJobs(root, cfg.stallMinutes).find((j) => String(j.id) === m[1]);
        return job ? json(res, 200, packView(job.pack)) : json(res, 404, { error: "no such job" });
      }
      m = /^\/api\/jobs\/([\w-]+)\/analytics$/.exec(p);
      if (m) {
        const job = loadJobs(root, cfg.stallMinutes).find((j) => String(j.id) === m[1]);
        return job ? json(res, 200, analytics(root, m[1])) : json(res, 404, { error: "no such job" });
      }
      m = /^\/api\/jobs\/([\w-]+)\/file$/.exec(p);
      if (m) {
        const job = loadJobs(root, cfg.stallMinutes).find((j) => String(j.id) === m[1]);
        const file = job && safeJoin(job.pack, url.searchParams.get("name") ?? "");
        if (!file || !file.endsWith(".png") || !fs.existsSync(file)) return json(res, 404, { error: "not found" });
        return res.writeHead(200, { "content-type": "image/png" }), fs.createReadStream(file).pipe(res);
      }
      if (p === "/api/backlog") {
        if (!backlogCache.data || Date.now() - backlogCache.at > 60_000 || url.searchParams.has("refresh")) backlogCache = { at: Date.now(), data: backlog(root, cfg.tracker) };
        return json(res, 200, { tracker: cfg.tracker, issues: backlogCache.data });
      }
      if (p === "/api/start" && req.method === "POST") {
        // The custom header forces a CORS preflight, which this server never answers, so other web pages can't start jobs.
        if (req.headers["x-factory"] !== "1") return json(res, 403, { error: "missing x-factory header" });
        const id = url.searchParams.get("issue") ?? "";
        if (!ISSUE_ID.test(id)) return json(res, 400, { error: "bad issue id" });
        return json(res, 200, await startJob(root, id));
      }
      if (p === "/api/events") {
        res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache", connection: "keep-alive" });
        res.write(": hi\n\n");
        clients.add(res);
        req.on("close", () => clients.delete(res));
        return;
      }
      // Static build, with index.html for anything else.
      const file = (p !== "/" && safeJoin(dist, p.slice(1))) || path.join(dist, "index.html");
      const target = fs.existsSync(file) ? file : path.join(dist, "index.html");
      res.writeHead(200, { "content-type": TYPES[path.extname(target)] ?? "application/octet-stream" });
      fs.createReadStream(target).on("error", () => res.end()).pipe(res); // no build yet: end instead of hanging
    } catch (e) {
      console.error("factory dashboard:", e);
      json(res, 500, { error: "internal error" }); // never e.message: it can hold the home path (P3)
    }
  });
  const receiver = http.createServer(receive(path.join(root, ".scratch/factory/otel")));
  const close = async () => {
    clearTimeout(timer);
    for (const w of watchers.values()) w.close();
    for (const res of clients) res.end();
    await Promise.all([server, receiver].filter((s) => s.listening).map((s) => new Promise((r) => (s.close(r), s.closeAllConnections()))));
  };
  await new Promise((r) => server.listen(port, "127.0.0.1", r));
  console.log(`factory dashboard: http://localhost:${server.address().port}`);
  await new Promise((r) => {
    receiver.once("listening", r);
    receiver.once("error", (e) => {
      console.log(e.code === "EADDRINUSE" ? `factory dashboard: OTLP port ${otlpPort} is in use, usage is not being recorded` : `factory dashboard: OTLP receiver failed on port ${otlpPort} (${e.message}), usage is not being recorded`);
      r();
    });
    receiver.listen(otlpPort, "127.0.0.1");
  });
  return { server, receiver, close };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) start();
