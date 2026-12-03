// The pack view renderer (pack.mjs, #422). Criteria ids are spec.md's in docs/factory/422-dashboard-job-list-and-a/.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { packView, trialStatus } from "./pack.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const PACKS = path.resolve(HERE, "../../docs/factory");
const pack = (id) => path.join(PACKS, fs.readdirSync(PACKS).find((d) => d.startsWith(`${id}-`)));

/** A pack with every known file, written to a temp folder. `files` overrides or adds entries (undefined leaves one out). */
function fixturePack(files = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  const all = {
    "spec.md": [
      "---\nid: 9\nissue: https://github.com/o/r/issues/9\n---\n# Spec: #9\n\nIntro line.",
      "## Problem\n\nFirst para.\n\nSecond para.\n\nThird para.",
      "## Behaviour\n\n### The list\n\nRows and sections.\n\n### The sheet\n\nWider.",
      "## Acceptance criteria\n\n- **AC1** `[test]` thing\n\n| AC | Note |\n|---|---|\n| AC1 | the three commands pass |",
      "## Out of scope\n\n- nothing",
      "## Empty",
      "## Expected risk\n\nLow.\n",
    ].join("\n\n"),
    "design.md": "# Design\n\n## Layout\n\nx\n",
    "questions.md": [
      "# Questions\n\n## Open\n\n### Q1: first?\n\nWhy.\n\n### Q2: second?\n\nWhy.",
      "## Answered\n\n### Q3: third?\n\nAnswer: yes. (enrich)",
      "### Q4: fourth?\n\nThe question.\n\nAnswer: no, keep it. (user)\n\nA note after.",
      "### Q5: fifth?\n\nSuperseded by Q7: withdrawn, and Q8 too.\n\nAnswer: maybe.",
      "### Q6: sixth?\n\nAnswer: Q5 is superseded by Q7 and Q11. (enrich)\n",
    ].join("\n\n"),
    "context.md": "# Context\n\n## Code\n\nx\n\n### server.mjs\n\ny\n",
    "research/b-topic.md": "# B\n\n## Findings\n\nx\n\n## Sources\n\ny\n",
    "research/a-topic.md": "# A\n\n## Summary\n\nx\n",
    "prototype.md": "# Prototype\n\n## What\n\nx\n",
    "verify.md": [
      "# Verify\n\n| AC | Result |\n|---|---|\n| AC1 | pass |",
      "## Matrix\n\nm",
      "## Round 2 (retrial)\n\n### AC1 passed\n\nx",
      "## Round 3\n\n| AC | Result |\n|---|---|\n| AC1 | PASS |\n| AC2 | fail: broke |\n| AC3 | waiting |\n| AC4 | `fail` |\n| AC5 | passed |\n",
    ].join("\n\n"),
    "trial-1.md": [
      "# Trial 1\n\n## 1. Tier: medium",
      "## 4. Charges\n\n### C1: (correctness): Something breaks\n\nbody\n\n### C2: Another thing",
      "## 6. Rulings\n\n### C1: guilty\n\n### C2: acquitted",
      "## 7. Verdict\n\nTier medium. **Blocking:** C1 (guilty correctness, AC14). Rest fine.\n",
    ].join("\n\n"),
    "trial-2.md": "# Trial 2\n\nTier: **low**\n\n## Charges\n\n### C3: New thing\n\n### C1: cleared\n\n### C3: guilty (quality)\n\n## Verdict\n\nNo blocking charges. C3 is quality.\n",
    "trial-10.md": "# Trial 10\n\n## Charges\n\n### C4: pending\n",
    "build.md": "# Build\n\nPreface.\n\n## Notes\n\nn\n\n## Round 1\n\n### What changed\n\na\n\n### Oath\n\no\n\n## Round 2 (retrial)\n\n### What changed\n\nb\n\n### Gate\n\ng\n",
    "events.md": ["2026-12-01 09:00 foreman: one", "2026-12-02 09:00 foreman: two", "2026-12-03 10:00 spec: three", "junk", "2026-12-03 10:01 enrich: four", "2026-12-03 10:02 router: five", "2026-12-03 10:05 builder: tests green", ""].join("\n"),
    "zeta.md": "# Zeta\n\nz\n",
    "alpha.md": "Built: today\n\n# Alpha\n\n## One\n\na\n",
    "apply.sh": "echo hi\n",
    "gen/inner.md": "# Inner\n\n## X\n",
    "exhibits/shot.png": "png",
    ...files,
  };
  for (const [name, text] of Object.entries(all)) {
    if (text === undefined) continue;
    fs.mkdirSync(path.dirname(path.join(dir, name)), { recursive: true });
    fs.writeFileSync(path.join(dir, name), text);
  }
  return dir;
}

const labels = (view) => view.tabs.map((t) => t.label);
const tab = (view, key) => view.tabs.find((t) => t.key === key);
const plain = (h) => h.replace(/<[^>]+>/g, "").trim();
/** Every fold in a tab's html: its id, heading text, whether it starts open, and the summary's hint and preview. */
const folds = (html) =>
  [...html.matchAll(/<details id="([^"]+)" class="([^"]*)" data-fold( open)?><summary>([\s\S]*?)<\/summary>/g)].map(([, id, cls, open, sum]) => ({
    id,
    cls,
    open: !!open,
    head: plain(/<h[234]>([\s\S]*?)<\/h[234]>/.exec(sum)?.[1] ?? ""),
    hint: plain(/<span class="hint">([\s\S]*?)<\/span>(?![\s\S]*<span class="hint">)/.exec(sum)?.[1] ?? ""),
    sum,
  }));
const STATE = { verify: "1/5" };

// AC21: tab order and labels; unknown top-level files by name, capitalised; subfolders and non-markdown ignored.
test("AC21: tabs in order, Overview first, unknown files before Timeline, Exhibits last", () => {
  const view = packView(fixturePack(), STATE);
  assert.deepEqual(labels(view), ["Overview", "Spec", "Questions", "Evidence", "Trials", "Build", "Context", "Design", "Research", "Prototype", "Alpha", "Zeta", "Timeline", "Exhibits"]);
  assert.deepEqual(tab(view, "exhibits").images, ["exhibits/shot.png"]);
  // AC23: the divider goes before the first "more" tab
  assert.deepEqual(view.tabs.filter((t) => !t.more).map((t) => t.key), ["overview", "spec", "questions", "verify", "trials", "build"]);
});

// AC21: empty, whitespace-only and frontmatter-only files give no tab; Overview stays.
test("AC21, AC25: empty files give no tab, an empty pack only Overview", () => {
  const view = packView(
    fixturePack({ "design.md": "  \n\n", "prototype.md": "---\nid: 9\n---\n", "zeta.md": "", "research/a-topic.md": "", "research/b-topic.md": "---\nx: 1\n---\n\n", "trial-1.md": "", "trial-2.md": " ", "trial-10.md": "---\n---\n", "exhibits/shot.png": undefined }),
    {},
  );
  assert.deepEqual(labels(view), ["Overview", "Spec", "Questions", "Evidence", "Build", "Context", "Alpha", "Timeline"]);
  assert.equal(view.overview.empty, false);
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  fs.writeFileSync(path.join(empty, "spec.md"), "---\nid: 1\n---\n");
  assert.deepEqual(labels(packView(empty, {})), ["Overview"]);
  assert.equal(packView(empty, {}).overview.empty, true);
  assert.equal(packView(path.join(empty, "no-such-pack"), {}).overview.empty, true);
});

// AC22: tab counts.
test("AC22: tab counts", () => {
  const view = packView(fixturePack(), STATE);
  assert.deepEqual([tab(view, "questions").count, tab(view, "questions").countTone], ["2", "red"]);
  assert.equal(tab(view, "verify").count, "1/5");
  assert.equal(tab(view, "trials").count, "3");
  assert.equal(tab(view, "build").count, "r2");
  const none = packView(fixturePack({ "questions.md": "## Open\n\n## Answered\n\n### Q1: x\n\nAnswer: y\n", "build.md": "# Build\n\n## Notes\n\nn\n" }), { verify: "lots" });
  assert.equal(tab(none, "questions").count, undefined);
  assert.equal(tab(none, "verify").count, undefined);
  assert.equal(tab(none, "build").count, undefined);
});

// AC29: the problem block.
test("AC29: The problem is the first two paragraphs of ## Problem", () => {
  assert.equal(packView(fixturePack(), STATE).overview.problem, "<p>First para.</p>\n<p>Second para.</p>\n");
  assert.equal(packView(fixturePack({ "spec.md": "## Problem\n\n- a list\n\n## Behaviour\n\nx\n" }), {}).overview.problem, null);
  assert.equal(packView(fixturePack({ "spec.md": "## Behaviour\n\nx\n" }), {}).overview.problem, null);
});

// AC30: what changes.
test("AC30: What changes from Behaviour's ### headings, else its first six list items", () => {
  const view = packView(fixturePack(), STATE);
  const ch = view.overview.changes;
  assert.deepEqual(ch.map((c) => c.text), ["The list", "The sheet"]);
  for (const c of ch) assert.ok(tab(view, "spec").html.includes(`id="${c.id}"`), c.id);
  const long = "y".repeat(130);
  const items = packView(fixturePack({ "spec.md": `## Behavior\n\n1. one \`code\`\n   - nested\n2. two\n3. three\n4. four\n5. five\n6. six\n7. seven\n\n- ${long}\n` }), {}).overview.changes;
  assert.deepEqual(items.map((c) => c.text), ["one code nested", "two", "three", "four", "five", "six"]);
  assert.ok(items.every((c) => c.id === null));
  const cut = packView(fixturePack({ "spec.md": `## Behaviour\n\n- ${long}\n` }), {}).overview.changes;
  assert.equal(cut[0].text.length, 120);
  assert.deepEqual(packView(fixturePack({ "spec.md": "## Behaviour\n\nJust text.\n" }), {}).overview.changes, []);
});

const stand = (view, key) => view.overview.stands.find((s) => s.key === key);

// AC31: Evidence in Where it stands.
test("AC31: evidence count and line", () => {
  const ev = (verify, state) => stand(packView(fixturePack({ "verify.md": verify }), state), "verify");
  assert.deepEqual(stand(packView(fixturePack(), STATE), "verify"), { key: "verify", label: "Evidence", value: "1/5", tone: null, line: "AC2: fail: broke · AC3: waiting · AC4: fail" });
  const allPass = "| AC | R |\n|---|---|\n| AC1 | pass |\n";
  assert.equal(ev(allPass, { verify: "3/3" }).line, "Every criterion proved");
  assert.equal(ev(allPass, { verify: "1/3" }).line, "2 waiting");
  assert.deepEqual([ev(allPass, {}).value, ev(allPass, {}).line], ["—", "No matrix yet"]);
  assert.deepEqual([ev(allPass, { verify: "x/3" }).value, ev(allPass, { verify: "x/3" }).line], ["—", "No matrix yet"]);
  assert.equal(ev(undefined, { verify: "3/3" }).line, "Every criterion proved");
});

// AC32: Latest trial in Where it stands.
test("AC32: latest trial chip and line", () => {
  assert.deepEqual(stand(packView(fixturePack(), STATE), "trials"), { key: "trials", label: "Latest trial", value: "in progress", tone: "amber", line: "No verdict yet" });
  const two = packView(fixturePack({ "trial-10.md": undefined }), STATE);
  assert.deepEqual(stand(two, "trials"), { key: "trials", label: "Latest trial", value: "clear", tone: "green", line: "No blocking charges. C3 is quality." });
  const one = packView(fixturePack({ "trial-10.md": undefined, "trial-2.md": undefined }), STATE);
  assert.deepEqual(stand(one, "trials"), { key: "trials", label: "Latest trial", value: "1 blocking", tone: "red", line: "Tier medium. Blocking: C1 (guilty correctness, AC14). Rest fine." });
  const long = packView(fixturePack({ "trial-10.md": undefined, "trial-1.md": undefined, "trial-2.md": `## Verdict\n\nNo blocking. ${"w".repeat(300)}\n` }), STATE);
  assert.equal(stand(long, "trials").line.length, 180);
  const none = packView(fixturePack({ "trial-10.md": undefined, "trial-1.md": undefined, "trial-2.md": undefined }), STATE);
  assert.deepEqual(stand(none, "trials"), { key: "trials", label: "Latest trial", value: "—", tone: null, line: "Not reviewed yet" });
});

// AC33: Questions in Where it stands; AC27's open question titles.
test("AC33, AC27: questions cell and the open questions", () => {
  const view = packView(fixturePack(), STATE);
  assert.deepEqual(stand(view, "questions"), { key: "questions", label: "Questions", value: "2 open", tone: "red", line: "6 asked" });
  assert.deepEqual(view.overview.open, ["Q1: first?", "Q2: second?"]);
  const answered = packView(fixturePack({ "questions.md": "## Open\n\n## Answered\n\n### Q1: x\n\nAnswer: y\n" }), {});
  assert.deepEqual(stand(answered, "questions"), { key: "questions", label: "Questions", value: "all answered", tone: null, line: "1 asked" });
  assert.deepEqual(answered.overview.open, []);
  const none = packView(fixturePack({ "questions.md": undefined }), {});
  assert.deepEqual(stand(none, "questions"), { key: "questions", label: "Questions", value: "—", tone: null, line: "None asked" });
});

// AC35: Latest.
test("AC35: the last five events, newest first", () => {
  const view = packView(fixturePack(), STATE);
  assert.deepEqual(view.overview.latest, [
    { when: "12-03 10:05", actor: "builder", what: "tests green" },
    { when: "12-03 10:02", actor: "router", what: "five" },
    { when: "12-03 10:01", actor: "enrich", what: "four" },
    { when: "12-03 10:00", actor: "spec", what: "three" },
    { when: "12-02 09:00", actor: "foreman", what: "two" },
  ]);
  assert.deepEqual(packView(fixturePack({ "events.md": undefined }), {}).overview.latest, []);
});

// AC36: Read more.
test("AC36: Read more cards in order with reading times", () => {
  const words = (n) => Array.from({ length: n }, () => "w").join(" \n ");
  const view = packView(fixturePack({ "spec.md": `## Problem\n\n${words(690)}`, "context.md": "a b" }), STATE);
  assert.deepEqual(view.overview.more, [
    { key: "spec", label: "Spec", text: "Problem, behaviour and every acceptance criterion · 3 min" },
    { key: "questions", label: "Questions", text: "What was asked and how it was answered · 1 min" },
    { key: "verify", label: "Evidence", text: "How each criterion was proved · 1 min" },
    { key: "trials", label: "Trials", text: "Charges, rebuttals and rulings · 1 min" },
    { key: "build", label: "Build", text: "What changed each round and the gate · 1 min" },
    { key: "context", label: "Context", text: "ADRs, words and code it relies on · 1 min" },
  ]);
  const few = packView(fixturePack({ "questions.md": undefined, "context.md": undefined, "trial-1.md": undefined, "trial-2.md": undefined, "trial-10.md": undefined }), {});
  assert.deepEqual(few.overview.more.map((m) => m.key), ["spec", "verify", "build"]);
});

// AC37, AC38: spec folds.
test("AC37, AC38: spec sections, item counts, previews and None", () => {
  const html = tab(packView(fixturePack(), STATE), "spec").html;
  const f = folds(html);
  const h2 = f.filter((x) => x.cls === "s");
  assert.deepEqual(h2.map((x) => [x.head, x.open]), [["Problem", true], ["Behaviour", true], ["Acceptance criteria", false], ["Out of scope", false], ["Expected risk", false]]);
  assert.deepEqual(f.filter((x) => x.cls === "i").map((x) => [x.head, x.open]), [["The list", true], ["The sheet", true]]);
  assert.match(h2[1].sum, /<span class="hint">2 items<\/span>/);
  assert.match(h2[0].sum, /<span class="hint"><span class="pv-s">First para\. Second para\. Third para\.<\/span><\/span>/);
  assert.match(f.find((x) => x.head === "The list").sum, /<span class="pv only-closed">Rows and sections\.<\/span>/);
  assert.match(html, /<div class="empty-sec" id="[^"]+"><h2>Empty<\/h2><span>None<\/span><\/div>/);
  const one = folds(tab(packView(fixturePack({ "spec.md": `## Problem\n\n### Only\n\nx\n\n## Long\n\n${"a".repeat(100)}\n\n### Q\n\n${"b ".repeat(100)}\n` }), {}), "spec").html);
  assert.match(one[0].sum, /<span class="hint">1 item<\/span>/);
  const long = folds(tab(packView(fixturePack({ "spec.md": `## Long\n\n${"a".repeat(100)}\n` }), {}), "spec").html);
  assert.equal(/<span class="pv-s">(a+)…<\/span>/.exec(long[0].sum)[1].length, 70);
  const item = one.find((x) => x.head === "Q");
  assert.equal(/<span class="pv only-closed">([^<]*)…<\/span>/.exec(item.sum)[1].length, 160);
});

// AC49: the first # after frontmatter is dropped; any other # is a small label.
test("AC49: # headings", () => {
  const view = packView(fixturePack(), STATE);
  assert.ok(!tab(view, "spec").html.includes("Spec: #9"));
  assert.match(tab(view, "spec").html, /^<p>Intro line\.<\/p>/);
  assert.match(tab(view, "alpha.md").html, /^<p>Built: today<\/p>\n<p class="label">Alpha<\/p>/);
  assert.ok(!/<h1/.test(view.tabs.map((t) => t.html ?? "").join("")));
});

// AC39, AC40: questions. Each is a flat entry (title, full answer); anything else it says folds under Context.
/** Every question entry: its heading html, answer html, and whether it has a Context fold. */
const questions = (html) =>
  [...html.matchAll(/<div id="([^"]+)" class="q"><h3>([\s\S]*?)<\/h3>([\s\S]*?)<\/div>(?=<div id="[^"]+" class="q">|<\/details>|$)/g)].map(([, id, head, body]) => ({
    id,
    head,
    answer: /<p class="answer">([\s\S]*?)<\/p>/.exec(body)?.[1] ?? null,
    context: body.includes(`<details id="${id}-context" class="ctx" data-fold>`),
  }));
test("AC39, AC40: question entries, full answers, who answered, superseded tags", () => {
  const html = tab(packView(fixturePack(), STATE), "questions").html;
  assert.deepEqual(folds(html).filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Open", true], ["Answered", true]]);
  const items = questions(html);
  assert.deepEqual(items.map((x) => plain(x.head)), ["Q1: first?", "Q2: second?", "Q3: third? enrich", "Q4: fourth? user", "Q5: fifth? superseded · Q7", "Q6: sixth? enrich"]);
  const q = (n) => items.find((x) => plain(x.head).startsWith(`Q${n}:`));
  assert.equal(q(1).answer, null, "an open question shows its whole body, no answer line");
  assert.equal(q(3).answer, "<b>Answer:</b> yes.");
  assert.equal(q(4).answer, "<b>Answer:</b> no, keep it.");
  assert.match(q(4).head, /Q4: fourth\? <span class="chip">user<\/span>/);
  assert.match(q(5).head, /<span class="chip chip-amber">superseded · Q7<\/span>/);
  assert.ok(!q(6).head.includes("superseded ·"), "mid-answer is no tag");
  const long = questions(tab(packView(fixturePack({ "questions.md": `## Answered\n\n### Q1: x\n\nAnswer: ${"z".repeat(300)}\n` }), {}), "questions").html)[0];
  assert.equal(long.answer, `<b>Answer:</b> ${"z".repeat(300)}`, "the answer is never cut");
  assert.equal(long.context, false, "nothing but the answer: no Context fold");
  const ctx = tab(packView(fixturePack({ "questions.md": "## Answered\n\n### Q1: x\n\nWhy it was asked.\n\nAnswer: y (user)\n" }), {}), "questions").html;
  assert.equal(questions(ctx)[0].context, true);
  assert.ok(ctx.includes("<p>Why it was asked.</p>") && ctx.split("Answer:").length === 2, "context folds; the answer shows once");
});

// AC41: build.
test("AC41: build rounds newest first, only the first open, What changed open", () => {
  const html = tab(packView(fixturePack(), STATE), "build").html;
  assert.match(html, /^<p>Preface\.<\/p>/);
  const f = folds(html);
  assert.deepEqual(f.filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Round 2 (retrial)", true], ["Round 1", false], ["Notes", false]]);
  assert.deepEqual(f.filter((x) => x.cls === "i").map((x) => [x.head, x.open]), [["What changed", true], ["Gate", false], ["What changed", true], ["Oath", false]]);
});

// AC42: evidence.
test("AC42: evidence rounds newest first, only the first open, every ### folded, lead first", () => {
  const html = tab(packView(fixturePack(), STATE), "verify").html;
  assert.match(html, /^<table>/);
  const f = folds(html);
  assert.deepEqual(f.filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Round 3", true], ["Round 2 (retrial)", false], ["Matrix", false]]);
  assert.ok(f.filter((x) => x.cls === "i").every((x) => !x.open));
});

// AC47: other files start fully open; Research keeps one section per file.
test("AC47: other tabs open everything; Research one section per file", () => {
  const view = packView(fixturePack(), STATE);
  for (const k of ["context", "design", "prototype", "alpha.md", "research"]) assert.ok(folds(tab(view, k).html).every((x) => x.open), k);
  const research = tab(view, "research");
  assert.deepEqual(research.nav.map((n) => [n.depth, n.title]), [[0, "a-topic"], [1, "Summary"], [0, "b-topic"], [1, "Findings"], [1, "Sources"]]);
  assert.match(research.html, /<section id="[^"]+"><h2 class="file">a-topic<\/h2>/);
  for (const t of view.tabs.filter((t) => t.nav)) for (const n of t.nav) assert.ok(t.html.includes(`id="${n.id}"`), `${t.key}: ${n.id}`);
});

// AC48 (the data behind it): nav lists ## headings in displayed order; spec adds its ### items under them.
test("AC48: nav in displayed order", () => {
  const view = packView(fixturePack(), STATE);
  assert.deepEqual(tab(view, "build").nav.map((n) => n.title), ["Round 2 (retrial)", "Round 1", "Notes"]);
  assert.deepEqual(tab(view, "spec").nav.map((n) => n.title), ["Problem", "Behaviour", "The list", "The sheet", "Acceptance criteria", "Out of scope", "Empty", "Expected risk"]);
});

// AC43: trial cards.
test("AC43: trial cards, newest first", () => {
  const cards = tab(packView(fixturePack(), STATE), "trials").cards;
  assert.deepEqual(cards.map((c) => [c.n, c.latest, c.tier, c.blocking, c.verdict]), [
    [10, true, null, null, null],
    [2, false, "low", 0, "No blocking charges. C3 is quality."],
    [1, false, "medium", 1, "Tier medium. Blocking: C1 (guilty correctness, AC14). Rest fine."],
  ]);
  assert.deepEqual(cards.map((c) => [c.charges, c.summary]), [
    [[], null],
    [[], "1 charges: C3 guilty"],
    [[], "2 charges: C1 guilty"],
  ]);
  const latest = tab(packView(fixturePack({ "trial-10.md": undefined }), STATE), "trials").cards[0];
  assert.deepEqual(latest.charges, [{ id: "C3", title: "New thing", ruling: "guilty" }]);
  assert.equal(latest.summary, null);
  const none = tab(packView(fixturePack({ "trial-1.md": "## Verdict\n\nAll good, none guilty.\n" }), STATE), "trials").cards.at(-1);
  assert.deepEqual([none.charges, none.summary], [[], null], "a trial with no charge shows neither");
  // the full record: file order, verdict sections open, everything else folded; reading time without the minimum
  const rec = folds(cards[2].html);
  assert.deepEqual([rec[0].head, rec[0].hint, rec[0].open], ["Full record", "0 min", false]);
  assert.deepEqual(rec.slice(1).filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["4. Charges", false], ["6. Rulings", false], ["7. Verdict", true]]);
  assert.ok(rec.slice(1).filter((x) => x.cls === "i").every((x) => !x.open));
  const acquitted = tab(packView(fixturePack({ "trial-10.md": undefined, "trial-2.md": "## Verdict\n\nNo blocking.\n\n### C1: acquitted\n\n### C2: acquitted\n" }), STATE), "trials").cards[0];
  assert.equal(acquitted.charges.length, 2);
  const later = tab(packView(fixturePack({ "trial-10.md": undefined, "trial-1.md": "## Verdict\n\nNo blocking.\n\n### C1: acquitted\n" }), STATE), "trials").cards[1];
  assert.equal(later.summary, "1 charges: none guilty");
});

// AC45, AC46: a trial's status.
test("AC45: tier, verdict line, charges, blocking count", () => {
  const s = (text, all = [text]) => trialStatus(text, all);
  assert.equal(s("Tier **low** here\n\n## Verdict\n\nx\n").tier, "low");
  assert.equal(s("## 1. Tier: HIGH\n").tier, "high");
  assert.equal(s("Tier is low\n").tier, null);
  assert.equal(s("## Verdict\n\n**Blocking:** `C1`, and _more_.\n\n### Note\n\nsub text\n\n## After\n\nno\n").verdict, "Blocking: C1, and more. Note sub text");
  // the last verdict heading wins
  assert.equal(s("# Verdict\n\nfirst\n\n## 7. Verdict\n\nsecond\n").verdict, "second");
  // rulings: the last per id wins; ruling words only
  const c = s("### C1: guilty\n\n### C2: unproven\n\n### C1: acquitted (cleared)\n\n### C3: cleared\n\n#### C4: guilty\n\n### C5: Escalated to owner\n");
  assert.deepEqual(c.charges.map((x) => [x.id, x.ruling]), [["C1", "acquitted"], ["C2", "unproven"], ["C5", "escalated"]]);
  // blocking: "no blocking" wins; else ids after "Blocking:" that are charge ids in any trial file; else guilty count
  const other = "### X3: the charge\n\n#### S2: another\n";
  assert.equal(s("## Verdict\n\nNo Blocking charges. Blocking: X3.\n").blocking, 0);
  assert.equal(s("## Verdict\n\nBlocking: X3 (guilty correctness, AC14), S2. Next.\n", [other]).blocking, 2);
  assert.equal(s("## Verdict\n\nBlocking: C1 (x); S2 (y).\n", ["### C1: t\n\n### S2: u\n"]).blocking, 1);
  assert.equal(s("### C1: guilty\n\n### C2: guilty\n\n### C3: acquitted\n\n## Verdict\n\nTwo things.\n").blocking, 2);
  assert.equal(s("### C1: guilty\n").blocking, null);
  assert.equal(s("### C1: guilty\n").verdict, null);
  assert.equal(s("### Verdict\n\nnot a # or ## heading\n").verdict, null);
});

test("AC46: charge titles from the lowest trial up, ruling headings skipped, (…): removed", () => {
  const t1 = "### C1: guilty\n\n#### C2: (quality, minor): Late title\n";
  const t2 = "### C1: (correctness): First title\n\n### C2: Other\n\n### C1: guilty\n\n### C2: guilty\n\n### C9: guilty\n\n## Verdict\n\nx\n";
  const st = trialStatus(t2, [t1, t2]);
  assert.deepEqual(st.charges, [
    { id: "C1", title: "First title", ruling: "guilty" },
    { id: "C2", title: "Late title", ruling: "guilty" },
    { id: "C9", title: "", ruling: "guilty" },
  ]);
});

// AC50: verdict-word chips on Evidence and Trials only, in table cells and ### / #### headings, outside code.
test("AC50: verdict words are chips on Evidence and Trials only", () => {
  const view = packView(fixturePack(), STATE);
  const v = tab(view, "verify").html;
  assert.match(v, /<td><span class="chip chip-green">PASS<\/span><\/td>/);
  assert.match(v, /<td><span class="chip chip-red">fail<\/span>: broke<\/td>/);
  assert.match(v, /<td><span class="chip chip-amber">waiting<\/span><\/td>/);
  assert.match(v, /<td><span class="chip chip-green">passed<\/span><\/td>/);
  assert.match(v, /<td><code>fail<\/code><\/td>/);
  assert.match(v, /<h3>AC1 <span class="chip chip-green">passed<\/span><\/h3>/);
  assert.match(tab(view, "trials").cards.at(-1).html, /<h3>C1: <span class="chip chip-red">guilty<\/span><\/h3>/);
  assert.match(tab(view, "trials").cards.at(-1).html, /<h3>C2: <span class="chip chip-green">acquitted<\/span><\/h3>/);
  assert.match(tab(view, "spec").html, /<td>the three commands pass<\/td>/);
  // check tags stay chips on every tab, outside code
  assert.match(tab(view, "spec").html, /<span class="chip">test<\/span>/);
  const tags = tab(packView(fixturePack({ "spec.md": "## Checks\n\nInline `[test]` stays code. [other] stays.\n\n```\n[reading]\n```\n" }), {}), "spec").html;
  assert.ok(tags.includes("<code>[test]</code>") && tags.includes("[other] stays") && /<pre><code>\[reading\]\n<\/code><\/pre>/.test(tags));
});

test("Timeline carries the parsed events; a dangling symlink is skipped; research file names are escaped", () => {
  const view = packView(fixturePack(), STATE);
  assert.equal(tab(view, "timeline").events.length, 6);
  const dir = fixturePack();
  fs.symlinkSync(path.join(dir, "no-such-file"), path.join(dir, "dangling.md"));
  assert.equal(labels(packView(dir, {}))[1], "Spec");
  const html = tab(packView(fixturePack({ "research/<img src=x onerror=alert(1)>.md": "## H\n\nx\n" }), {}), "research").html;
  assert.ok(!html.includes("<img"));
});

// AC20: the issue link only when spec.md's frontmatter issue is an http(s) URL.
test("AC20: issue link from spec frontmatter", () => {
  assert.equal(packView(fixturePack(), {}).overview.issue, "https://github.com/o/r/issues/9");
  assert.equal(packView(fixturePack({ "spec.md": "---\nissue: javascript:alert(1)\n---\n## Problem\n\nx\n" }), {}).overview.issue, null);
  assert.equal(packView(fixturePack({ "spec.md": "---\nissue: .scratch/x/issues/01.md\n---\n## Problem\n\nx\n" }), {}).overview.issue, null);
});

// AC58: pack text never reaches the page as markup.
test("AC58: no raw markup in any HTML field", () => {
  const X = "<script>alert(1)</script><img src=x onerror=alert(1)>";
  const dir = fixturePack({
    "spec.md": `---\nissue: "${X}"\ntitle: "${X}"\n---\n## Problem\n\n${X} problem\n\n## Behaviour\n\n### ${X} heading\n\nx\n`,
    "questions.md": `## Open\n\n### Q1: ${X}\n\nWhy.\n\n## Answered\n\n### Q2: ok\n\nAnswer: ${X} (user)\n\nSuperseded by Q9 ${X}\n`,
    "trial-10.md": undefined,
    "trial-2.md": `### C1: ${X}\n\n### C1: guilty\n\n## Verdict\n\n${X} Blocking: C1.\n`,
    "events.md": `2026-12-03 10:00 builder: ${X}\n`,
    "verify.md": `| AC | R |\n|---|---|\n| ${X} | fail ${X} |\n\n### ${X} pass\n`,
  });
  const view = packView(dir, { verify: "1/2" });
  const html = [...view.tabs.flatMap((t) => [t.html, ...(t.cards ?? []).map((c) => c.html)]), view.overview.problem].filter(Boolean).join("\n");
  assert.ok(!/<script|<img/i.test(html));
  assert.ok(html.includes("&lt;script&gt;"));
  assert.equal(view.overview.issue, null);
});

// AC59: the renderer is its own module.
test("AC59: server.mjs imports the renderer and not markdown-it", () => {
  const src = fs.readFileSync(path.join(HERE, "server.mjs"), "utf8");
  assert.ok(!src.includes("markdown-it"));
  assert.match(src, /from "\.\/pack\.mjs"/);
  assert.ok(!/function (renderFile|chips)\b|const KNOWN\b/.test(src));
});

// AC54: every pack on this branch's base renders, with the pins.
test("AC54: the six packs render, with the approved pins", () => {
  for (const id of [258, 401, 402, 403, 404, 405]) {
    const dir = pack(id);
    const view = packView(dir, {});
    const files = fs.readdirSync(dir).filter((f) => f.endsWith(".md") && fs.readFileSync(path.join(dir, f), "utf8").replace(/^---\n(?:[\s\S]*?\n)?---(\n|$)/, "").trim());
    for (const f of files) {
      const key = f === "verify.md" ? "verify" : f === "events.md" ? "timeline" : /^trial-/.test(f) ? "trials" : ["spec.md", "questions.md", "context.md", "design.md", "prototype.md", "build.md"].includes(f) ? f.slice(0, -3) : f;
      assert.ok(tab(view, key), `${id}: ${f}`);
    }
    assert.ok(view.overview.problem?.length > 10, `${id}: problem`);
  }
  const t405 = tab(packView(pack(405), {}), "trials").cards;
  assert.equal(t405[0].blocking, 0);
  assert.deepEqual(t405[0].charges.map((c) => [c.id, c.ruling, !!c.title]), [["C20", "guilty", true], ["C30", "guilty", true]]);
  assert.equal(t405[1].blocking, 2);
  assert.equal(tab(packView(pack(401), {}), "trials").cards.find((c) => c.n === 2).blocking, 1);
  const q403 = questions(tab(packView(pack(403), {}), "questions").html);
  assert.match(q403.find((x) => plain(x.head).startsWith("Q1:")).head, /superseded · Q7/);
  assert.ok(!q403.find((x) => plain(x.head).startsWith("Q13:")).head.includes("superseded ·"));
  const b258 = folds(tab(packView(pack(258), {}), "build").html).filter((x) => x.cls === "s");
  assert.deepEqual(b258.map((x) => [x.head.slice(0, 7), x.open]), [["Round 4", true], ["Round 3", false], ["Round 2", false], ["Round 1", false]]);
  assert.equal(stand(packView(pack(258), {}), "verify").line, "AC36, AC37: waiting");
});

// ---- trial 1, round 2: the sub-claims no test pinned ----

// C1 (AC31): three failing rows at most; n equals m, not n ≥ m; the count must be exactly two numbers.
test("AC31 (C1): first three failing rows; equal counts only; a strict n/m", () => {
  const ev = (verify, state) => stand(packView(fixturePack({ "verify.md": verify }), state), "verify");
  const four = "| AC | R |\n|---|---|\n| AC1 | fail |\n| AC2 | fail |\n| AC3 | fail |\n| AC4 | fail |\n";
  assert.equal(ev(four, {}).line, "AC1: fail · AC2: fail · AC3: fail");
  const allPass = "| AC | R |\n|---|---|\n| AC1 | pass |\n";
  assert.equal(ev(allPass, { verify: "3/5" }).line, "2 waiting");
  assert.equal(ev(allPass, { verify: "5/5" }).line, "Every criterion proved");
  assert.notEqual(ev(allPass, { verify: "6/5" }).line, "Every criterion proved");
  assert.deepEqual([ev(allPass, { verify: "3/5x" }).value, ev(allPass, { verify: "3/5x" }).line], ["—", "No matrix yet"]);
});

// C2 (AC38): the American spelling starts open too.
test("AC38 (C2): ## Behavior starts open", () => {
  const f = folds(tab(packView(fixturePack({ "spec.md": "## Behavior\n\nx\n\n## Other\n\ny\n" }), {}), "spec").html);
  assert.deepEqual(f.map((x) => [x.head, x.open]), [["Behavior", true], ["Other", false]]);
});

// C3 (AC39): the answer is the paragraph that starts with `Answer:`, not one that mentions it.
test("AC39 (C3): an Answer: mid-paragraph is not the answer", () => {
  const html = tab(packView(fixturePack({ "questions.md": "## Answered\n\n### Q1: x\n\nThe Answer: field is unclear.\n\nAnswer: the real one. (user)\n" }), {}), "questions").html;
  assert.equal(questions(html)[0].answer, "<b>Answer:</b> the real one.");
});

// C4 (AC41): sections that are not rounds keep their file order.
test("AC41 (C4): non-round sections after the rounds, in file order", () => {
  const view = packView(fixturePack({ "build.md": "## Round 1\n\na\n\n## Notes\n\nn\n\n## Appendix\n\np\n" }), {});
  assert.deepEqual(tab(view, "build").nav.map((n) => n.title), ["Round 1", "Notes", "Appendix"]);
});

// C5 (AC43): the Full record's minutes are words / 230, rounded.
test("questions show in Q number order, whatever the file order", () => {
  const html = tab(packView(fixturePack({ "questions.md": "## Answered\n\n### Q10: c\n\nAnswer: c\n\n### Q2: b\n\nAnswer: b\n\n### Q1: a\n\nAnswer: a\n" }), {}), "questions").html;
  assert.deepEqual(questions(html).map((x) => plain(x.head).match(/Q\d+/)[0]), ["Q1", "Q2", "Q10"]);
});

test("inline code naming a file is marked, other code isn't", () => {
  const html = tab(packView(fixturePack({ "questions.md": "## Answered\n\n### Q1: x\n\nAnswer: `a/b.md`, `SKILL.md`, `docs/` and `pnpm check`, `45c3..HEAD`. (user)\n" }), {}), "questions").html;
  assert.deepEqual([...html.matchAll(/<code class="file">([^<]*)<\/code>/g)].map((m) => m[1]), ["a/b.md", "SKILL.md", "docs/"]);
  assert.match(html, /<code>pnpm check<\/code>/);
});

test("AC43 (C5): Full record reading time", () => {
  const text = Array.from({ length: 1150 }, () => "w").join(" ");
  const card = tab(packView(fixturePack({ "trial-1.md": text, "trial-2.md": undefined, "trial-10.md": undefined }), {}), "trials").cards[0];
  assert.equal(folds(card.html)[0].hint, "5 min");
});

// C6 (AC45): withdrawn is a ruling.
test("AC45 (C6): ### C1: withdrawn is a charge with ruling withdrawn", () => {
  assert.deepEqual(trialStatus("### C1: withdrawn\n", ["### C1: withdrawn\n"]).charges, [{ id: "C1", title: "", ruling: "withdrawn" }]);
});

// C7 (AC50): [after apply] is a check tag.
test("AC50 (C7): [after apply] becomes a chip", () => {
  assert.match(tab(packView(fixturePack({ "spec.md": "## Checks\n\n- **AC1** [after apply] thing\n" }), {}), "spec").html, /<span class="chip">after apply<\/span>/);
});

// C8, C18 (AC20): a spec frontmatter YAML can't parse costs only the issue link.
test("AC20 (C8, C18): bad spec frontmatter renders without the issue link", () => {
  const view = packView(fixturePack({ "spec.md": "---\nissue: [unclosed\n---\n## Problem\n\nx\n" }), {});
  assert.equal(view.overview.issue, null);
  assert.ok(tab(view, "spec"));
});
