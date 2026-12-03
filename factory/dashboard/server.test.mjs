import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import http from "node:http";
import { column, parseEvents, safeJoin, loadJobs, frontmatter, packView, readConfig, start, analytics, backlog } from "./server.mjs";

const PACK_258 = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../docs/factory/258-move-scratch-tracker-to-github");

/** A pack with every known file, written to a temp folder. `files` overrides or adds entries. */
function fixturePack(files = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  const all = {
    "spec.md": "---\nid: 9\n---\n# Spec: #9\n\nIntro line.\n\n## Problem\n\nText.\n\n## Behaviour\n\nMore.\n",
    "design.md": "# Design\n\n## Layout\n\nx\n",
    "questions.md": "# Questions\n\n## Open\n\n### Q1: first?\n\nWhy.\n\n### Q2: second?\n\nWhy.\n\n## Answered\n\n### Q3: third?\n\nAnswer: yes. (enrich)\n\n### Q4: fourth?\n\nAnswer: no, keep it. (user)\n\nA note after.\n\n### Q5: fifth?\n\nAnswer: maybe.\n",
    "context.md": "# Context\n\n## Code\n\nx\n",
    "research/b-topic.md": "# B\n\n## Findings\n\nx\n\n## Sources\n\ny\n",
    "research/a-topic.md": "# A\n\n## Summary\n\nx\n",
    "prototype.md": "# Prototype\n\n## What\n\nx\n",
    "verify.md": "# Verify\n\n## Matrix\n\nround one\n\n## Round 2 (retrial)\n\nx\n\n## Round 3\n\ny\n",
    "trial-2.md": "# Trial 2\n\n## 4. Charges\n\nx\n\n## 7. Verdict\n\ny\n",
    "trial-10.md": "# Trial 10\n\n## 7. Verdict\n\ny\n",
    "trial-9.md": "# Trial 9\n\n## 7. Verdict\n\ny\n",
    "build.md": "# Build\n\n## Round 1\n\nx\n\n### Oath\n\no\n\n## Round 2\n\ny\n",
    "events.md": "2026-12-03 10:00 foreman: started\n2026-12-03 10:05 builder: tests green\n",
    "zeta.md": "# Zeta\n\nz\n",
    "alpha.md": "Built: today\n\n# Alpha\n\n## One\n\na\n",
    "apply.sh": "echo hi\n",
    "data.tsv": "a\tb\n",
    "gen/inner.md": "# Inner\n\n## X\n",
    "exhibits/shot.png": "png",
    ...files,
  };
  for (const [name, text] of Object.entries(all)) {
    if (text === undefined) continue; // an override of undefined leaves the file out
    fs.mkdirSync(path.dirname(path.join(dir, name)), { recursive: true });
    fs.writeFileSync(path.join(dir, name), text);
  }
  return dir;
}

const labels = (view) => view.tabs.map((t) => t.label);
const tab = (view, key) => view.tabs.find((t) => t.key === key);
/** Every foldable part in a tab's html: its id, heading text, and whether it starts open. */
const folds = (html) =>
  [...html.matchAll(/<details id="([^"]+)" data-fold( open)?><summary><h[23]>(.*?)<\/h[23]>/g)].map(([, id, open, head]) => ({ id, open: !!open, head: head.replace(/<[^>]+>/g, "") }));

test("column: waiting wins, unknown stages hidden", () => {
  assert.equal(column({ stage: "build", waiting: "questions" }), "needs-you");
  assert.equal(column({ stage: "review", waiting: null }), "review");
  assert.equal(column({ stage: "abandoned" }), null);
});

test("parseEvents keeps only well-formed lines", () => {
  const ev = parseEvents("2026-12-02 10:42 builder: tests red (3 failing)\njunk\n2026-12-02 10:51 trial: C2 guilty", 7);
  assert.deepEqual(ev.map((e) => e.actor), ["builder", "trial"]);
  assert.equal(ev[0].job, 7);
});

test("safeJoin refuses escapes", () => {
  assert.equal(safeJoin("/a/pack", "../secret"), null);
  assert.equal(safeJoin("/a/pack", "/etc/passwd"), null);
  assert.equal(safeJoin("/a/pack", "research/../../x"), null);
  assert.equal(safeJoin("/a/pack", "exhibits/x.png"), "/a/pack/exhibits/x.png");
});

test("loadJobs reads state, prefers the worktree pack, flags stalls", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "factory-"));
  const wt = fs.mkdtempSync(path.join(os.tmpdir(), "factory-wt-"));
  fs.mkdirSync(path.join(root, "factory/state/7"), { recursive: true });
  fs.mkdirSync(path.join(wt, "docs/factory/7-dark-mode"), { recursive: true });
  fs.writeFileSync(path.join(wt, "docs/factory/7-dark-mode/events.md"), "2026-12-02 10:42 builder: gate pass\n");
  fs.writeFileSync(
    path.join(root, "factory/state/7/state.md"),
    `---\nid: 7\nslug: dark-mode\nstage: build\nwaiting: null\nworktree: ${wt}\nheartbeat: 2026-12-02T10:00:00\n---\n`,
  );
  const [job] = loadJobs(root, 30, Date.parse("2026-12-02T10:20:00"));
  assert.equal(job.column, "build");
  assert.equal(job.pack, path.join(wt, "docs/factory/7-dark-mode"));
  assert.equal(job.events.length, 1);
  assert.equal(job.stalled, false);
  assert.equal(loadJobs(root, 30, Date.parse("2026-12-02T11:00:00"))[0].stalled, true);
});

test("frontmatter tolerates files without it", () => {
  assert.deepEqual(frontmatter("# no frontmatter"), {});
});

// AC1, AC2, AC4, AC5, AC18: tab order and labels; unknown files after Timeline by name; subfolders and non-markdown ignored; Exhibits last.
test("packView: tabs in fixed order, unknown files after Timeline, Exhibits last", () => {
  const view = packView(fixturePack());
  assert.deepEqual(labels(view), ["Spec", "Design", "Questions (2)", "Context", "Research", "Prototype", "Evidence", "Trials", "Build", "Timeline", "alpha", "zeta", "Exhibits (1)"]);
  assert.deepEqual(tab(view, "exhibits").images, ["exhibits/shot.png"]);
});

// AC3, AC7: empty, whitespace-only and frontmatter-only files give no tab; Research and Trials need one file with content.
test("packView: empty files give no tab, a pack with nothing gives no tabs", () => {
  const view = packView(
    fixturePack({ "design.md": "  \n\n", "prototype.md": "---\nid: 9\n---\n", "zeta.md": "", "research/a-topic.md": "", "research/b-topic.md": "---\nx: 1\n---\n\n", "trial-2.md": "", "trial-9.md": " ", "trial-10.md": "", "exhibits/shot.png": undefined }),
  );
  assert.deepEqual(labels(view), ["Spec", "Questions (2)", "Context", "Evidence", "Build", "Timeline", "alpha"]);
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  fs.writeFileSync(path.join(empty, "spec.md"), "---\nid: 1\n---\n");
  assert.deepEqual(packView(empty).tabs, []);
  assert.deepEqual(packView(path.join(empty, "no-such-pack")).tabs, []);
});

// AC5: no PNGs, no Exhibits tab.
test("packView: no exhibits, no Exhibits tab", () => {
  const dir = fixturePack();
  fs.rmSync(path.join(dir, "exhibits"), { recursive: true });
  assert.equal(labels(packView(dir)).at(-1), "zeta");
  assert.equal(tab(packView(dir), "exhibits"), undefined);
});

// AC1-AC4, AC18, AC23: #258's pack as committed.
test("packView on #258: tabs, unknown migration.md, subfolders and scripts ignored, Questions (0)", () => {
  const view = packView(PACK_258);
  assert.deepEqual(labels(view), ["Spec", "Questions (0)", "Context", "Evidence", "Trials", "Build", "Timeline", "migration"]);
});

// AC9, AC10: sidebar lists ## headings in file order; # headings and text before the first ## stay out but are shown.
test("packView: sidebar lists ## only; # heading and preamble shown unfolded", () => {
  const view = packView(PACK_258);
  const mig = tab(view, "migration.md");
  assert.deepEqual(mig.nav.map((n) => n.title), ["Files", "GitHub closes", "Names", "Calls for the owner", "To create"]);
  assert.ok(mig.nav.every((n) => n.depth === 0));
  assert.match(mig.html, /^<p>Built: 2026-12-02 17:00 UTC<\/p>\n<h1>Migration table: #258<\/h1>/);
  assert.deepEqual(tab(view, "context").nav.map((n) => n.title), ["Decisions and rules", "Glossary", "Code and config", "GitHub, as of 2026-12-02", "Scratch files, as of 2026-12-02"]);
  // every nav id points at an element in the tab
  for (const t of view.tabs.filter((t) => t.nav)) for (const n of t.nav) assert.ok(t.html.includes(`id="${n.id}"`), `${t.key}: ${n.id}`);
});

// AC9, AC13, AC15 (Q12): Trials and Research sidebar is one entry per file with its ## headings nested under it.
test("packView: Trials and Research sidebar nest each file's ## headings", () => {
  const trials = tab(packView(PACK_258), "trials");
  const top = trials.nav.filter((n) => n.depth === 0).map((n) => n.title);
  assert.deepEqual(top, ["trial-1", "trial-2", "trial-3", "trial-4"]);
  const t4 = trials.nav.findIndex((n) => n.title === "trial-4");
  assert.deepEqual(trials.nav.slice(t4 + 1).map((n) => [n.depth, n.title.slice(0, 8)]), [[1, "Evidence"], [1, "Verdict"]]);
  const research = tab(packView(fixturePack()), "research");
  assert.deepEqual(research.nav.map((n) => [n.depth, n.title]), [[0, "a-topic"], [1, "Summary"], [0, "b-topic"], [1, "Findings"], [1, "Sources"]]);
  assert.deepEqual(folds(research.html), []); // research blocks are ## sections, not folds
  assert.match(research.html, /<section id="[^"]+"><h2>a-topic<\/h2>/);
});

// AC13: trials ordered by n as a number, only the highest open.
test("packView: trials fold, ordered numerically, highest open", () => {
  const f = folds(tab(packView(fixturePack()), "trials").html).filter((x) => /^trial-/.test(x.head));
  assert.deepEqual(f.map((x) => [x.head, x.open]), [["trial-2", false], ["trial-9", false], ["trial-10", true]]);
  const t258 = folds(tab(packView(PACK_258), "trials").html).filter((x) => /^trial-\d+$/.test(x.head));
  assert.deepEqual(t258.map((x) => [x.head, x.open]), [["trial-1", false], ["trial-2", false], ["trial-3", false], ["trial-4", true]]);
});

// AC12: ## Round <n> folds (suffixes too), highest open; content before the first round shows as sections.
test("packView: rounds fold with the latest open, verify.md's unheaded round 1 stays sections", () => {
  const view = packView(PACK_258);
  const build = folds(tab(view, "build").html).filter((x) => /^Round/.test(x.head));
  assert.deepEqual(build.map((x) => [x.head, x.open]), [["Round 1", false], ["Round 2", false], ["Round 3", false], ["Round 4", true]]);
  const verify = tab(view, "verify");
  const rounds = folds(verify.html).filter((x) => /^Round/.test(x.head));
  assert.deepEqual(rounds.map((x) => [x.head.slice(0, 7), x.open]), [["Round 2", false], ["Round 3", false], ["Round 4", true]]);
  assert.match(rounds[0].head, /^Round 2 \(retrial of 1ac6695\.\.HEAD/);
  assert.match(verify.html, /<section id="[^"]+"><h2>Mapping samples/);
  assert.match(verify.html, /^<h1>Acceptance matrix/);
});

// AC10, AC11: ## sections never fold; ### items fold and start folded, open under ## Open in Questions.
test("packView: ### items fold, open only under ## Open in Questions", () => {
  const view = packView(fixturePack());
  const q = folds(tab(view, "questions").html);
  assert.deepEqual(q.map((x) => [x.head.replace(/ (user|enrich)$/, ""), x.open]), [["Q1: first?", true], ["Q2: second?", true], ["Q3: third?", false], ["Q4: fourth?", false], ["Q5: fifth?", false]]);
  assert.deepEqual(folds(tab(view, "spec").html), []);
  const build = folds(tab(view, "build").html);
  assert.deepEqual(build.map((x) => [x.head, x.open]), [["Round 1", false], ["Oath", false], ["Round 2", true]]);
  assert.ok(folds(tab(packView(PACK_258), "questions").html).every((x) => !x.open));
});

// AC17: an answered question shows who answered as a chip on its heading.
test("packView: answered-by chip from the Answer: paragraph", () => {
  const html = tab(packView(fixturePack()), "questions").html;
  assert.match(html, /<h3>Q3: third\? <span class="chip">enrich<\/span><\/h3>/);
  assert.match(html, /<h3>Q4: fourth\? <span class="chip">user<\/span><\/h3>/);
  assert.match(html, /<h3>Q5: fifth\?<\/h3>/);
  assert.match(tab(packView(PACK_258), "questions").html, /<h3>Q1: [^<]*<span class="chip">user<\/span><\/h3>/);
});

// AC16, AC20: check tags become chips, also in table cells, but not other brackets or code; raw HTML escaped; frontmatter hidden.
test("packView: chips outside code only, raw HTML escaped, frontmatter hidden", () => {
  const spec = [
    "---\nid: 9\nsecret: front\n---",
    "## Checks",
    "AC1 [test] and [reading] and [screenshot] and [after apply], but [other] stays.",
    "| AC | check |\n|---|---|\n| AC2 | [test] |",
    "Inline `[test]` stays code.",
    "```\n[reading]\n```",
    "<script>alert(1)</script> <img src=x onerror=alert(1)>",
  ].join("\n\n");
  const html = tab(packView(fixturePack({ "spec.md": spec })), "spec").html;
  for (const t of ["test", "reading", "screenshot", "after apply"]) assert.ok(html.includes(`<span class="chip">${t}</span>`), t);
  assert.match(html, /<td><span class="chip">test<\/span><\/td>/);
  assert.ok(html.includes("[other] stays"));
  assert.ok(html.includes("<code>[test]</code>"));
  assert.match(html, /<pre><code>\[reading\]\n<\/code><\/pre>/);
  assert.ok(html.includes("&lt;script&gt;alert(1)&lt;/script&gt;") && html.includes("&lt;img src=x onerror=alert(1)&gt;"));
  assert.ok(!html.includes("<script") && !html.includes("<img") && !html.includes("secret"));
});

// AC19: Timeline holds the parsed events (the client lists them newest first).
test("packView: Timeline carries the parsed events", () => {
  const t = tab(packView(fixturePack()), "timeline");
  assert.deepEqual(t.events.map((e) => [e.time, e.actor, e.what]), [["2026-12-03 10:00", "foreman", "started"], ["2026-12-03 10:05", "builder", "tests green"]]);
});

// AC3 (trial 1, V1): an empty frontmatter block counts as frontmatter only.
test("packView: an empty frontmatter block gives no tab", () => {
  const view = packView(fixturePack({ "blank.md": "---\n---\n", "zeta.md": "---\n---" }));
  assert.ok(!labels(view).includes("blank") && !labels(view).includes("zeta"));
});

// AC20 (trial 1, S1): file names that reach the html are escaped.
test("packView: research file names are escaped", () => {
  const html = tab(packView(fixturePack({ "research/<img src=x onerror=alert(1)>.md": "## H\n\nx\n" })), "research").html;
  assert.ok(!html.includes("<img"));
  assert.ok(html.includes("<h2>&lt;img src=x onerror=alert(1)&gt;</h2>"));
});

// AC8 (trial 1, A2): a file that vanishes or a broken symlink doesn't fail the whole view.
test("packView: a dangling symlink is skipped", () => {
  const dir = fixturePack();
  fs.symlinkSync(path.join(dir, "no-such-file"), path.join(dir, "dangling.md"));
  assert.equal(labels(packView(dir))[0], "Spec");
});

// AC14, Q14 (trial 2, X3): a tab is foldable only when it has a fold, not when its text mentions the attribute.
test("packView: foldable flag per tab", () => {
  const view = packView(fixturePack({ "zeta.md": "## Notes\n\nThe data-fold attribute, also as `data-fold` and `<details data-fold>`.\n" }));
  assert.equal(tab(view, "zeta.md").foldable, false);
  assert.equal(tab(view, "spec").foldable, false);
  assert.equal(tab(view, "build").foldable, true);
  assert.equal(tab(view, "trials").foldable, true);
});

// ---- #405: the OTLP receiver and the analytics API ----

const tmpRoot = () => fs.mkdtempSync(path.join(os.tmpdir(), "factory-otel-"));
const otelDir = (root) => path.join(root, "factory/state/otel");
/** Every file under `otel/` with its text, so a test can say "nothing changed". */
const otelFiles = (root) => (fs.existsSync(otelDir(root)) ? Object.fromEntries(fs.readdirSync(otelDir(root)).map((f) => [f, fs.readFileSync(path.join(otelDir(root), f), "utf8")])) : {});
const sv = (key, v) => ({ key, value: { stringValue: v } });
/** An OTLP/JSON body: one resourceLogs entry per [resourceAttributes, records]. */
const otlp = (...entries) => ({ resourceLogs: entries.map(([attributes, logRecords]) => ({ resource: { attributes }, scopeLogs: [{ scope: { name: "com.anthropic.claude_code.events" }, logRecords }] })) });

/** Start the dashboard and receiver on ports the OS picks, with `root` as the main checkout. */
async function serve(root, opts = {}) {
  const s = await start({ root, port: 0, otlpPort: 0, ...opts });
  const at = (srv) => `http://127.0.0.1:${srv.address().port}`;
  return { ...s, dash: at(s.server), otlp: s.receiver.listening ? at(s.receiver) : null };
}
const postLogs = (base, body, type = "application/json", p = "/v1/logs") => fetch(base + p, { method: "POST", headers: { "content-type": type }, body: typeof body === "string" ? body : JSON.stringify(body) });

// AC1, AC2, AC3: 200 {} for json (charset too); one file per session, one line per record, appended.
test("receiver: stores each record as one line in its session's file, appending", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const r1 = { attributes: [sv("session.id", "sess-a"), sv("event.name", "api_request")], body: { stringValue: "claude_code.api_request" } };
    const r2 = { attributes: [sv("event.name", "user_prompt")] }; // session only on the resource
    const r3 = { attributes: [sv("session.id", "sess_b2")] };
    const body = otlp([[sv("service.name", "claude-code")], [r1]], [[sv("session.id", "sess-a")], [r2]], [[], [r3]]);
    let res = await postLogs(s.otlp, body);
    assert.equal(res.status, 200);
    assert.deepEqual(await res.json(), {});
    const files = otelFiles(root);
    assert.deepEqual(Object.keys(files).sort(), ["sess-a.jsonl", "sess_b2.jsonl"]);
    const lines = files["sess-a.jsonl"].split("\n");
    assert.equal(lines.pop(), "");
    assert.deepEqual(lines.map((l) => JSON.parse(l)), [
      { resource: [sv("service.name", "claude-code")], record: r1 },
      { resource: [sv("session.id", "sess-a")], record: r2 },
    ]);
    res = await postLogs(s.otlp, otlp([[], [r1]]), "application/json; charset=utf-8");
    assert.equal(res.status, 200);
    assert.deepEqual(await res.json(), {});
    const after = fs.readFileSync(path.join(otelDir(root), "sess-a.jsonl"), "utf8");
    assert.ok(after.startsWith(files["sess-a.jsonl"]));
    assert.deepEqual(JSON.parse(after.trim().split("\n")[2]), { resource: [], record: r1 });
  } finally {
    await s.close();
  }
});

// AC4: a missing or unsafe session id goes to _unknown.jsonl, nothing outside otel/.
test("receiver: missing or unsafe session ids go to _unknown.jsonl", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const res = await postLogs(s.otlp, otlp([[], [{ attributes: [sv("session.id", "../x")] }, { attributes: [] }, { attributes: [sv("session.id", "a/b")] }]]));
    assert.equal(res.status, 200);
    assert.deepEqual(Object.keys(otelFiles(root)), ["_unknown.jsonl"]);
    assert.equal(otelFiles(root)["_unknown.jsonl"].trim().split("\n").length, 3);
    // #424 AC3: nothing outside factory/state/otel/, and no .scratch/ at all.
    assert.deepEqual(fs.readdirSync(path.join(root, "factory/state")).sort(), ["otel"]);
    assert.deepEqual(fs.readdirSync(path.join(root, "factory")), ["state"]);
    assert.ok(!fs.existsSync(path.join(root, "factory/state/x.jsonl")));
    assert.ok(!fs.existsSync(path.join(root, ".scratch")));
  } finally {
    await s.close();
  }
});

// AC5, AC33: wrong route 404, wrong type 415, bad JSON 400, empty bodies 200; none of them stores anything.
test("receiver: refuses other routes, types and bad JSON; empty bodies store nothing", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    const one = otlp([[], [{ attributes: [sv("session.id", "s1")] }]]);
    assert.equal((await fetch(s.otlp + "/v1/logs")).status, 404);
    assert.equal((await postLogs(s.otlp, one, "application/json", "/v1/metrics")).status, 404);
    assert.equal((await postLogs(s.otlp, one, "text/plain")).status, 415);
    assert.equal((await postLogs(s.otlp, "{not json")).status, 400);
    for (const body of ["{}", '{"resourceLogs":[]}']) {
      const res = await postLogs(s.otlp, body);
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), {});
    }
    assert.deepEqual(otelFiles(root), {});
  } finally {
    await s.close();
  }
});

// AC6: 127.0.0.1 only, otlp_port from config.md or 4318.
test("receiver: listens on 127.0.0.1 at otlp_port, 4318 by default", async () => {
  const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
  assert.deepEqual([readConfig(repo).port, readConfig(repo).otlpPort], [4317, 4318]);
  assert.match(fs.readFileSync(path.join(repo, ".claude/factory/config.md"), "utf8"), /^otlp_port: 4318\b/m);
  const bare = tmpRoot();
  fs.mkdirSync(path.join(bare, ".claude/factory"), { recursive: true });
  fs.writeFileSync(path.join(bare, ".claude/factory/config.md"), "```yaml\nport: 5000\n```\n");
  assert.equal(readConfig(bare).otlpPort, 4318);
  fs.writeFileSync(path.join(bare, ".claude/factory/config.md"), "port: 5000\notlp_port: 5001\n");
  assert.equal(readConfig(bare).otlpPort, 5001);
  const s = await serve(tmpRoot());
  try {
    assert.equal(s.receiver.address().address, "127.0.0.1");
  } finally {
    await s.close();
  }
});

// AC7: a taken OTLP port leaves the board up and prints one line.
test("receiver: a taken port still serves the board and says usage is not recorded", async (t) => {
  const blocker = http.createServer();
  await new Promise((r) => blocker.listen(0, "127.0.0.1", r));
  const taken = blocker.address().port;
  const log = t.mock.method(console, "log", () => {});
  const s = await serve(tmpRoot(), { otlpPort: taken });
  try {
    assert.equal((await fetch(s.dash + "/api/health")).status, 200);
    const lines = log.mock.calls.map((c) => c.arguments.join(" ")).filter((l) => l.includes(String(taken)));
    assert.equal(lines.length, 1);
    assert.match(lines[0], /in use.*not being recorded/);
  } finally {
    await s.close();
    blocker.close();
  }
});

// ---- the analytics API, on the recorded fixture (AC28) and on hand-made records ----

const FIXTURE_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "fixtures/otel");
const FIXTURE_SESSION = "d80562d5-816f-4698-94ec-cfae93512e44";
const RELAY = "ac5da932f0071a41c"; // the fixture's custom agent, fixture-relay
const NESTED = "afca9c061984b8f89"; // the general-purpose agent fixture-relay started
/** `2026-12-03T14:01:40Z` as the local time with no offset that state.md uses. */
const local = (iso) => {
  const d = new Date(iso);
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
};
const at = (sec) => local(`2026-12-03T14:01:${sec}Z`);
/** A main checkout with the fixture's session file and one state.md per job: { id: { sessions, steps, stage } }. */
function analyticsRoot(jobs, { fixture = true } = {}) {
  const root = tmpRoot();
  fs.mkdirSync(otelDir(root), { recursive: true });
  if (fixture) fs.copyFileSync(path.join(FIXTURE_DIR, `${FIXTURE_SESSION}.jsonl`), path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`));
  for (const [id, s] of Object.entries(jobs)) writeState(root, id, s);
  return root;
}
function writeState(root, id, { sessions, steps, stage = "build" }) {
  fs.mkdirSync(path.join(root, "factory/state", id), { recursive: true });
  const lines = [`id: ${id}`, `slug: job-${id}`, `stage: ${stage}`, "waiting: null"];
  if (sessions) lines.push(`sessions: [${sessions.join(", ")}]`);
  if (steps) lines.push("steps:", ...steps.map(([stage, start, round]) => `  - { stage: ${stage}, ${round ? `round: ${round}, ` : ""}start: ${start} }`));
  fs.writeFileSync(path.join(root, "factory/state", id, "state.md"), `---\n${lines.join("\n")}\n---\n`);
}
/** A stored request (or other) record line, shaped like the fixture's. */
function rec({ session = "s1", t, event = "api_request", agent, parent, name, type, model = "m1", input = 0, output = 0, cr = 0, cc = 0, cost = 0 }) {
  const A = [sv("session.id", session), sv("event.name", event), sv("event.timestamp", t)];
  if (event === "api_request") A.push(sv("model", model), ...[["input_tokens", input], ["output_tokens", output], ["cache_read_tokens", cr], ["cache_creation_tokens", cc]].map(([key, v]) => ({ key, value: { intValue: v } })), ...(cost === null ? [] : [{ key: "cost_usd", value: { doubleValue: cost } }])); // cost: null leaves it out
  if (name) A.push(sv("agent.name", name));
  if (type) A.push(sv("agent_type", type));
  if (agent) A.push(sv("agent_id", agent));
  if (parent) A.push(sv("parent_agent_id", parent));
  return JSON.stringify({ resource: [], record: { attributes: A } }) + "\n";
}
const tok = (input, output, cache_read, cache_creation) => ({ input, output, cache_read, cache_creation, total: input + output + cache_read + cache_creation });
const near = (a, b) => assert.ok(Math.abs(a - b) < 0.000001, `${a} != ${b}`);
const DONE = Date.parse("2026-12-03T14:01:44Z");

// The fixture's job: spec, build r1, review r1, build r2, done.
const FIXTURE_JOB = { sessions: [FIXTURE_SESSION], steps: [["spec", at("37")], ["build", at("40"), 1], ["review", at("41"), 1], ["build", at("42"), 2], ["done", at("44")]], stage: "done" };

// AC11, AC12, AC13, AC15, AC17, AC19, AC20, AC21: the recorded session against a state.md.
test("analytics on the fixture: foreman, steps, nested agents, totals", () => {
  const a = analytics(analyticsRoot({ 7: FIXTURE_JOB }), "7");
  assert.deepEqual(Object.keys(a).sort(), ["cost_usd", "foreman", "measured", "shared_with", "steps", "subagents", "tokens", "wall_ms"]);
  assert.equal(a.measured, true);
  assert.equal(a.wall_ms, 7000);
  // AC15: the three main-session requests, one of them at 14:01:40.796 inside Build r1, are the foreman's.
  assert.deepEqual(a.foreman.tokens, tok(6, 490, 54191, 12688));
  near(a.foreman.cost_usd, 0.00332511);
  assert.equal(a.foreman.model, "claude-haiku-5-5");
  // AC13: one entry per step, done left out.
  assert.deepEqual(a.steps.map((s) => [s.stage, s.round, s.start, s.run_ms]), [["spec", null, at("37"), 3000], ["build", 1, at("40"), 1000], ["review", 1, at("41"), 1000], ["build", 2, at("42"), 2000]]);
  const [spec, build1, review1, build2] = a.steps;
  // AC17, AC19: fixture-relay's request at 14:01:41.768 (after Review r1 started) stays in Build r1, with its nested agent.
  assert.equal(build1.agents, 2);
  assert.deepEqual(build1.agent_rows.map((r) => [r.id, r.parent, r.name, r.model]), [[RELAY, null, "fixture-relay", "claude-haiku-5-5"], [NESTED, RELAY, "general-purpose", "claude-haiku-5-5"]]);
  assert.deepEqual(build1.agent_rows[0].tokens, tok(4, 200, 3058, 5665));
  near(build1.agent_rows[0].cost_usd, 0.000839105);
  assert.deepEqual(build1.agent_rows[1].tokens, tok(2, 4, 0, 13795));
  assert.deepEqual(build1.tokens, tok(6, 204, 3058, 19460));
  near(build1.cost_usd, 0.00256568);
  // AC21: steps with no request record are null, never 0.
  for (const s of [spec, review1, build2]) assert.deepEqual([s.tokens, s.cost_usd, s.agents, s.agent_rows], [null, null, null, []]);
  // AC12, AC20: totals add up.
  assert.deepEqual(a.tokens, tok(12, 694, 57249, 32148));
  assert.equal(a.tokens.total, a.foreman.tokens.total + build1.tokens.total);
  near(a.cost_usd, 0.00589079);
  near(a.cost_usd, a.foreman.cost_usd + build1.cost_usd);
  assert.equal(a.subagents, 2);
  assert.deepEqual(a.shared_with, []);
});

// AC16: records of other sessions, and records outside the window, change nothing.
test("analytics: only the job's sessions inside its window count", () => {
  const root = analyticsRoot({ 7: { sessions: [FIXTURE_SESSION], steps: [["build", at("40"), 1], ["done", at("41")]], stage: "done" } });
  fs.writeFileSync(path.join(otelDir(root), "other.jsonl"), rec({ session: "other", t: "2026-12-03T14:01:40.500Z", input: 1000, cost: 1 }) + rec({ session: "other", t: "2026-12-03T14:01:40.500Z", agent: "x", input: 1000, cost: 1 }));
  const a = analytics(root, "7");
  assert.deepEqual(a.foreman.tokens, tok(2, 225, 20319, 1112)); // only 14:01:40.796; 39.156 is before, 43.202 at/after done
  assert.deepEqual(a.steps[0].agent_rows.map((r) => [r.id, r.tokens.total]), [[RELAY, 3172], [NESTED, 13801]]); // relay's 41.768 is after done
  assert.equal(a.subagents, 2);
  assert.equal(a.wall_ms, 1000);
});

// AC16, AC30 (trial 1, C1): the window includes the first step's start and excludes the done start; a record at a step's start is that step's.
test("analytics: records exactly on the window and step boundaries", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.appendFileSync(
    path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`),
    rec({ session: FIXTURE_SESSION, t: T("37.000"), input: 1 }) + // first steps start: counts
      rec({ session: FIXTURE_SESSION, t: T("44.000"), input: 1000 }) + // done start: doesn't count
      rec({ session: FIXTURE_SESSION, t: T("42.000"), agent: "edge", input: 5 }), // Build r2's start: Build r2's
  );
  const a = analytics(root, "7");
  assert.equal(a.foreman.tokens.total, 67375 + 1);
  assert.deepEqual(a.steps.map((s) => s.agent_rows.map((r) => r.id)), [[], [RELAY, NESTED], [], ["edge"]]);
});

// trial 1, C3: a field no request record carries is null, not 0.
test("analytics: a cost no request carries is null", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  fs.writeFileSync(path.join(otelDir(root), "s1.jsonl"), rec({ t: "2026-12-03T14:01:11Z", input: 5, cost: null }));
  const a = analytics(root, "7");
  assert.deepEqual([a.tokens.input, a.tokens.total, a.cost_usd, a.foreman.cost_usd], [5, 5, null, null]);
});

// AC14: a running job is measured to the request time.
test("analytics: a running job's window and last step end at the request time", () => {
  const root = analyticsRoot({ 7: { sessions: [FIXTURE_SESSION], steps: [["spec", at("37")], ["build", at("40"), 1]] } });
  const a = analytics(root, "7", DONE + 6000);
  assert.equal(a.wall_ms, 13000);
  assert.deepEqual(a.steps.map((s) => s.run_ms), [3000, 10000]);
  assert.equal(a.foreman.tokens.total, 67375);
});

// AC18: A > B > C, with C's records in Review r1: all three in Build r1.
test("analytics: nested agents join their root's step", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["review", at("20"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.writeFileSync(
    path.join(otelDir(root), "s1.jsonl"),
    rec({ t: T("11.000"), event: "tool_decision", agent: "A" }) + // A has no request record: no row, but it links B and C
      rec({ t: T("12.000"), agent: "B", parent: "A", input: 5, cost: 0.5 }) +
      rec({ t: T("21.000"), agent: "C", parent: "B", input: 7, cost: 0.25 }) +
      rec({ t: T("22.000"), agent: "C", parent: "B", input: 1 }) +
      rec({ t: T("23.000"), agent: "D", input: 3 }), // D's own root, first seen in Review r1
  );
  const [build, review] = analytics(root, "7").steps;
  assert.deepEqual(build.agent_rows.map((r) => [r.id, r.parent, r.tokens.input]), [["B", "A", 5], ["C", "B", 8]]);
  assert.equal(build.agents, 2);
  near(build.cost_usd, 0.75);
  assert.deepEqual(review.agent_rows.map((r) => r.id), ["D"]);
  // With A's own request, A gets a row too, with parent null.
  fs.appendFileSync(path.join(otelDir(root), "s1.jsonl"), rec({ t: T("11.500"), agent: "A", input: 1 }));
  const b2 = analytics(root, "7").steps[0];
  assert.deepEqual(b2.agent_rows.map((r) => [r.id, r.parent]), [["A", null], ["B", "A"], ["C", "B"]]);
  assert.ok(b2.agents >= 3);
});

// AC19: name from agent.name, else subagent_completed's agent_type, else null; two models joined.
test("analytics: agent names and models", () => {
  const root = analyticsRoot({ 7: { sessions: ["s1"], steps: [["build", at("10"), 1], ["done", at("30")]], stage: "done" } }, { fixture: false });
  const T = (s) => `2026-12-03T14:01:${s}Z`;
  fs.writeFileSync(
    path.join(otelDir(root), "s1.jsonl"),
    rec({ t: T("11"), agent: "N", name: "named", model: "opus" }) +
      rec({ t: T("12"), agent: "N", name: "named", model: "haiku" }) +
      rec({ t: T("13"), agent: "N", name: "named", model: "opus" }) +
      rec({ t: T("14"), agent: "T", model: "opus" }) +
      rec({ t: T("15"), agent: "T", event: "subagent_completed", type: "typed" }) +
      rec({ t: T("16"), agent: "Z", model: "opus" }),
  );
  const rows = analytics(root, "7").steps[0].agent_rows;
  assert.deepEqual(rows.map((r) => [r.id, r.name, r.model]), [["N", "named", "opus, haiku"], ["T", "typed", "opus"], ["Z", null, "opus"]]);
  assert.deepEqual(Object.keys(rows[0]).sort(), ["cost_usd", "id", "model", "name", "parent", "tokens"]);
});

// AC22: sessions and steps but no stored record: not measured, nulls not zeros.
test("analytics: no records means measured false and nulls", () => {
  const root = analyticsRoot({ 7: { sessions: ["nothing-here"], steps: [["spec", at("37")], ["build", at("40"), 1], ["done", at("44")]], stage: "done" } });
  const a = analytics(root, "7");
  assert.deepEqual([a.measured, a.tokens, a.cost_usd, a.subagents, a.foreman, a.wall_ms], [false, null, null, null, null, 7000]);
  for (const s of a.steps) assert.deepEqual([s.tokens, s.cost_usd, s.agents, s.agent_rows, typeof s.run_ms], [null, null, null, [], "number"]);
  assert.ok(!JSON.stringify(a).includes(":0"));
});

// AC23, AC9: #258's shape (neither field) still loads, and analytics says not measured.
test("analytics: a state.md without sessions or steps", () => {
  const root = analyticsRoot({ 7: {} });
  assert.deepEqual(Object.keys(loadJobs(root)[0]).sort(), ["column", "events", "id", "pack", "slug", "stage", "stalled", "waiting"]);
  assert.deepEqual(analytics(root, "7"), { measured: false, wall_ms: null, tokens: null, cost_usd: null, subagents: null, foreman: null, steps: [], shared_with: [] });
});

// AC9: the step 10 shape parses, with start kept as the local-time string.
test("loadJobs reads sessions and steps as written", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB }, { fixture: false });
  const job = loadJobs(root)[0];
  assert.deepEqual(job.sessions, [FIXTURE_SESSION]);
  assert.deepEqual(job.steps[1], { stage: "build", round: 1, start: at("40") });
});

// AC24: jobs that share a session and overlap report each other, and both count the shared records in full.
test("analytics: shared sessions with overlapping windows", () => {
  const other = { sessions: ["x", FIXTURE_SESSION], steps: [["spec", at("42")], ["abandoned", at("50")]], stage: "abandoned" };
  let root = analyticsRoot({ 7: FIXTURE_JOB, 8: other, 9: { sessions: ["x"], steps: [["spec", at("37")]] } });
  assert.deepEqual(analytics(root, "7").shared_with, ["8"]);
  assert.deepEqual(analytics(root, "8").shared_with, ["7", "9"]); // 9 shares only "x" with 8, so 7 does not list it
  assert.deepEqual(analytics(root, "8").foreman.tokens.total, 2 + 156 + 21431 + 3698); // 14:01:43.202 counts in both
  assert.equal(analytics(root, "7").foreman.tokens.total, 67375);
  root = analyticsRoot({ 7: FIXTURE_JOB, 8: { ...other, steps: [["spec", at("44")], ["abandoned", at("50")]] } });
  assert.deepEqual(analytics(root, "7").shared_with, []);
  assert.deepEqual(analytics(root, "8").shared_with, []);
});

// AC34: a line cut short by a crash is skipped; the rest still counts.
test("analytics: a cut-short last line is skipped", () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB });
  const before = analytics(root, "7");
  fs.appendFileSync(path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`), rec({ session: FIXTURE_SESSION, t: "2026-12-03T14:01:42Z", input: 99 }).slice(0, 60));
  assert.deepEqual(analytics(root, "7"), before);
});

// AC36: the committed fixture holds no home path, user name or address but the placeholders.
test("fixture: no personal data", () => {
  for (const f of fs.readdirSync(FIXTURE_DIR)) {
    const text = fs.readFileSync(path.join(FIXTURE_DIR, f), "utf8");
    assert.deepEqual([...text.matchAll(/\/(?:Users|home)\/([^/"\\\s]*)/g)].map((m) => m[1]).filter((u) => u !== "user"), [], f);
    assert.deepEqual([...text.matchAll(/[\w.%+-]+@[\w-]+(?:\.[\w-]+)+/g)].map((m) => m[0]).filter((e) => e !== "user@example.com"), [], f);
    assert.ok(!text.includes(os.userInfo().username) && !text.includes(os.homedir()), f);
    // trial 1, C11: by key. A string attribute keeps its value only for keys that say nothing about the user (build.md, Round 1).
    for (const line of text.trim().split("\n")) {
      const { resource, record } = JSON.parse(line);
      for (const { key, value } of [...resource, ...record.attributes]) {
        if (typeof value.stringValue !== "string" || KEPT.has(key)) continue;
        assert.ok(["redacted", "user@example.com"].includes(value.stringValue), `${f}: ${key}=${value.stringValue}`);
      }
    }
  }
});
const KEPT = new Set(
  "session.id agent_id parent_agent_id agent.name agent_type agent.source model final_model event.name event.timestamp query_source tool_name tool_source decision status success permission_mode source speed effort transport_type server_scope anthropic.provider prompt_length duration_ms tool_input_size_bytes tool_result_size_bytes host.arch os.type os.version terminal.type service.name service.version".split(" "),
);

/** The fixture's stored lines as one OTLP/JSON body, the way Claude Code posts them. */
const fixtureBody = () => ({
  resourceLogs: fs.readFileSync(path.join(FIXTURE_DIR, `${FIXTURE_SESSION}.jsonl`), "utf8").trim().split("\n").map((l) => {
    const { resource, record } = JSON.parse(l);
    return { resource: { attributes: resource }, scopeLogs: [{ scope: { name: "com.anthropic.claude_code.events" }, logRecords: [record] }] };
  }),
});

// AC31, AC25, AC11: over HTTP, post the fixture, read analytics; no route returns a stored value.
test("HTTP: post the fixture to the receiver, read the job's analytics", async () => {
  const root = analyticsRoot({ 7: FIXTURE_JOB }, { fixture: false });
  const s = await serve(root);
  try {
    const marked = fixtureBody();
    const MARK = "MARKER-405-leak";
    for (const rl of marked.resourceLogs)
      for (const r of rl.scopeLogs[0].logRecords) for (const a of r.attributes) if (["tool_input", "tool_parameters", "user.email"].includes(a.key)) a.value = { stringValue: MARK };
    const res = await postLogs(s.otlp, marked);
    const replies = [await res.text()];
    assert.equal(res.status, 200);
    const a = await (await fetch(`${s.dash}/api/jobs/7/analytics`)).json();
    assert.deepEqual(a.tokens, tok(12, 694, 57249, 32148));
    near(a.cost_usd, 0.00589079);
    assert.equal(a.subagents, 2);
    assert.equal((await fetch(`${s.dash}/api/jobs/99/analytics`)).status, 404);
    // #424 AC5: raw requests, because fetch would resolve the ../ segments before sending.
    const file = `state/otel/${FIXTURE_SESSION}.jsonl`;
    for (const p of ["/api/jobs", "/api/jobs/7/view", "/api/jobs/7/analytics", `/factory/${file}`, `/../../${file}`, `/api/jobs/7/file?name=../../../factory/${file}`]) replies.push((await raw(s.dash, p)).text);
    for (const p of ["/v1/logs", `/${FIXTURE_SESSION}.jsonl`]) replies.push(await (await fetch(s.otlp + p)).text());
    assert.ok(fs.readFileSync(path.join(otelDir(root), `${FIXTURE_SESSION}.jsonl`), "utf8").includes(MARK)); // stored as received
    for (const r of replies) assert.ok(!r.includes(MARK), r.slice(0, 200));
  } finally {
    await s.close();
  }
});

// ---- trial 1, C10, Q21: the Host check on both listeners, no raw error text ----

/** A raw request with any Host header (fetch always sends the URL's). */
function raw(base, p, { method = "GET", host, headers = {}, body } = {}) {
  const u = new URL(base);
  return new Promise((resolve, reject) => {
    const req = http.request({ host: u.hostname, port: u.port, path: p, method, headers: { host: host ?? u.host, ...headers } }, (res) => {
      let text = "";
      res.setEncoding("utf8");
      res.on("data", (c) => {
        text += c;
        if (res.headers["content-type"] === "text/event-stream") res.destroy(); // SSE never ends: the first chunk is enough
      });
      res.on("close", () => resolve({ status: res.statusCode, type: res.headers["content-type"], text }));
    });
    req.on("error", reject);
    req.end(body);
  });
}

// AC40: the board answers 403 to a foreign Host, POST /api/start included; static files and SSE work on localhost and 127.0.0.1.
test("board: Host must be 127.0.0.1 or localhost at its port", async (t) => {
  const s = await serve(tmpRoot());
  const port = s.server.address().port;
  try {
    for (const host of ["evil.example:" + port, "evil.example", `127.0.0.1:${port + 1}`, `localhost.evil.example:${port}`]) {
      assert.equal((await raw(s.dash, "/api/health", { host })).status, 403, host);
      assert.equal((await raw(s.dash, "/", { host })).status, 403, host);
      const r = await raw(s.dash, "/api/start?issue=1", { method: "POST", host, headers: { "x-factory": "1" } });
      assert.equal(r.status, 403, host);
      assert.ok(!r.text.includes("opened"), r.text);
    }
    for (const host of [`127.0.0.1:${port}`, `localhost:${port}`]) {
      assert.equal((await raw(s.dash, "/api/health", { host })).status, 200, host);
      assert.equal((await raw(s.dash, "/", { host })).status, 200, host);
      const sse = await raw(s.dash, "/api/events", { host });
      assert.deepEqual([sse.status, sse.type], [200, "text/event-stream"], host);
    }
  } finally {
    await s.close();
  }
});

// AC40: the receiver answers 403 to a foreign Host and stores nothing.
test("receiver: Host must be 127.0.0.1 or localhost at its port", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  const port = s.receiver.address().port;
  const body = JSON.stringify(otlp([[], [{ attributes: [sv("session.id", "s1")] }]]));
  const post = (host) => raw(s.otlp, "/v1/logs", { method: "POST", host, headers: { "content-type": "application/json" }, body });
  try {
    for (const host of [`evil.example:${port}`, `127.0.0.1:${port + 1}`]) assert.equal((await post(host)).status, 403, host);
    assert.deepEqual(otelFiles(root), {});
    for (const host of [`127.0.0.1:${port}`, `localhost:${port}`]) assert.equal((await post(host)).status, 200, host);
    assert.equal(otelFiles(root)["s1.jsonl"].trim().split("\n").length, 2);
  } finally {
    await s.close();
  }
});

// AC41: a store error answers a fixed 500; the detail, with its path, goes only to the log.
test("receiver: a 500 holds no part of the root path", async (t) => {
  const root = tmpRoot();
  const logged = t.mock.method(console, "error", () => {});
  const s = await serve(root);
  try {
    const res = await postLogs(s.otlp, otlp([[], [{ attributes: [sv("session.id", "a".repeat(300))] }]]));
    const text = await res.text();
    assert.equal(res.status, 500);
    assert.deepEqual(JSON.parse(text), { error: "could not store the records" });
    for (const part of root.split(path.sep).filter((x) => x.length > 3)) assert.ok(!text.includes(part), part);
    assert.ok(logged.mock.calls.some((c) => c.arguments.join(" ").includes("ENAMETOOLONG")));
  } finally {
    await s.close();
  }
});

// ---- #424: job state lives in factory/state/ in the main checkout, never in .scratch/factory/ ----

const stateMd = (id) => `---\nid: ${id}\nslug: job-${id}\nstage: build\nwaiting: null\n---\n`;
const put = (root, rel, text) => (fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true }), fs.writeFileSync(path.join(root, rel), text));

// #424 AC1, AC2: jobs and main health are read from factory/state/ only; the old path is not read.
test("state folder: /api/jobs reads factory/state/, not .scratch/factory/", async () => {
  const fresh = tmpRoot();
  put(fresh, "factory/state/7/state.md", stateMd(7));
  put(fresh, "factory/state/main.md", "---\nbroken: true\n---\n");
  const old = tmpRoot();
  put(old, ".scratch/factory/7/state.md", stateMd(7));
  put(old, ".scratch/factory/main.md", "---\nbroken: true\n---\n");
  for (const [root, ids, broken] of [[fresh, ["7"], true], [old, [], undefined]]) {
    const s = await serve(root);
    try {
      const body = await (await fetch(s.dash + "/api/jobs")).json();
      assert.deepEqual(body.jobs.map((j) => String(j.id)), ids);
      assert.equal(body.main.broken, broken);
    } finally {
      await s.close();
    }
  }
});

// #424 AC6: a root with neither folder gets factory/state/ and no .scratch/.
test("state folder: starting on an empty root creates factory/state/ and no .scratch/", async () => {
  const root = tmpRoot();
  const s = await serve(root);
  try {
    assert.ok(fs.statSync(path.join(root, "factory/state")).isDirectory());
    assert.ok(!fs.existsSync(path.join(root, ".scratch")));
  } finally {
    await s.close();
  }
});

// #424 AC7: no scratch-tracker branch: `tracker: scratch` reads GitHub exactly like `tracker: github`.
test("backlog: always reads GitHub through gh, whatever the tracker says", async (t) => {
  const bin = tmpRoot();
  const calls = path.join(bin, "calls");
  fs.writeFileSync(path.join(bin, "gh"), `#!/bin/sh\necho "$*" >> "${calls}"\necho '[{"number":5,"title":"T","labels":[],"milestone":null,"updatedAt":"x"}]'\n`, { mode: 0o755 });
  const PATH = process.env.PATH;
  process.env.PATH = `${bin}:${PATH}`;
  t.after(() => (process.env.PATH = PATH));
  const root = tmpRoot();
  put(root, ".scratch/feat/issues/01-a.md", "# A\n\nStatus: ready-for-agent\n");
  const runs = [];
  for (const tracker of ["scratch", "github"]) {
    put(root, ".claude/factory/config.md", `tracker: ${tracker}\n`);
    runs.push(backlog(root, readConfig(root).tracker));
  }
  assert.deepEqual(runs[0], runs[1]);
  assert.deepEqual(runs[0].map((i) => i.id), ["5"]);
  const lines = fs.readFileSync(calls, "utf8").trim().split("\n");
  assert.equal(lines.length, 2);
  assert.equal(lines[0], lines[1]);
  assert.match(lines[0], /^issue list /);
  const s = await serve(root);
  try {
    const body = await (await fetch(s.dash + "/api/backlog")).json();
    assert.deepEqual(Object.keys(body).sort(), ["issues", "tracker"]);
    assert.deepEqual(body.issues.map((i) => i.id), ["5"]);
  } finally {
    await s.close();
  }
});
