// Factory dashboard server: reads job files (.claude/skills/factory/format.md) and serves the board.
// Read-only, except POST /api/start, which opens Terminal.app running `claude "/factory <issue>"`.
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
  return { port: Number(val("port", 4317)), tracker: val("tracker", "github"), stallMinutes: Number(val("stall_minutes", 30)) };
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

export function loadJobs(root, stallMinutes = 30, now = Date.now()) {
  const base = path.join(root, ".scratch/factory");
  if (!fs.existsSync(base)) return [];
  return fs
    .readdirSync(base, { withFileTypes: true })
    .filter((d) => d.isDirectory() && fs.existsSync(path.join(base, d.name, "state.md")))
    .map((d) => {
      const s = frontmatter(read(path.join(base, d.name, "state.md")));
      s.id ??= d.name;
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

function packFiles(pack) {
  const list = (sub) => (fs.existsSync(path.join(pack, sub)) ? fs.readdirSync(path.join(pack, sub)).map((f) => (sub ? `${sub}/${f}` : f)) : []);
  return [...list(""), ...list("research"), ...list("exhibits")].filter((f) => /\.(md|png)$/.test(f));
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

export function start() {
  const root = mainRoot();
  const cfg = readConfig(path.resolve(HERE, "../..")); // committed config: this checkout's copy, not main's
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
    const url = new URL(req.url, "http://localhost");
    const p = url.pathname;
    try {
      if (p === "/api/health") return json(res, 200, { ok: true });
      if (p === "/api/jobs") {
        const jobs = loadJobs(root, cfg.stallMinutes);
        const main = frontmatter(read(path.join(root, ".scratch/factory/main.md")));
        return json(res, 200, { jobs: jobs.map(({ events, ...j }) => ({ ...j, lastEvent: events.at(-1) ?? null })), feed: jobs.flatMap((j) => j.events).sort((a, b) => b.time.localeCompare(a.time)).slice(0, 30), main });
      }
      let m = /^\/api\/jobs\/([\w-]+)\/files$/.exec(p);
      if (m) {
        const job = loadJobs(root, cfg.stallMinutes).find((j) => String(j.id) === m[1]);
        return job ? json(res, 200, { files: fs.existsSync(job.pack) ? packFiles(job.pack) : [], events: job.events }) : json(res, 404, { error: "no such job" });
      }
      m = /^\/api\/jobs\/([\w-]+)\/file$/.exec(p);
      if (m) {
        const job = loadJobs(root, cfg.stallMinutes).find((j) => String(j.id) === m[1]);
        const file = job && safeJoin(job.pack, url.searchParams.get("name") ?? "");
        if (!file || !fs.existsSync(file)) return json(res, 404, { error: "not found" });
        if (file.endsWith(".png")) return res.writeHead(200, { "content-type": "image/png" }), fs.createReadStream(file).pipe(res);
        return json(res, 200, { html: md.render(read(file).replace(/^---\n[\s\S]*?\n---\n/, "")) });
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
      fs.createReadStream(target).pipe(res);
    } catch (e) {
      json(res, 500, { error: String(e.message ?? e) });
    }
  });
  server.listen(cfg.port, "127.0.0.1", () => console.log(`factory dashboard: http://localhost:${cfg.port}`));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) start();
