import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { column, parseEvents, safeJoin, loadJobs, frontmatter, packView } from "./server.mjs";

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
  fs.mkdirSync(path.join(root, ".scratch/factory/7"), { recursive: true });
  fs.mkdirSync(path.join(wt, "docs/factory/7-dark-mode"), { recursive: true });
  fs.writeFileSync(path.join(wt, "docs/factory/7-dark-mode/events.md"), "2026-12-02 10:42 builder: gate pass\n");
  fs.writeFileSync(
    path.join(root, ".scratch/factory/7/state.md"),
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
