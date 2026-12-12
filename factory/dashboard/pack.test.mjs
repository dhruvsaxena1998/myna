// The pack view renderer (pack.mjs). A test named `#423 AC<n>` checks docs/factory/423-pack-format-answer-first-files/
// spec.md; any other AC id is #422's (docs/factory/422-dashboard-job-list-and-a/spec.md).
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { packView, trialStatus } from "./pack.mjs";
import { packLink } from "./src/lib/list.ts";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const PACKS = path.resolve(HERE, "../../docs/factory");
/** The committed pack in the new format (#423 AC11). */
const FIXTURE = path.join(HERE, "fixtures/pack");

/**
 * The committed fixture pack plus files the tab tests need, copied to a temp folder. `files` overrides or adds
 * entries (undefined leaves one out).
 */
function fixturePack(files = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  const all = {
    ...Object.fromEntries(fs.readdirSync(FIXTURE).map((f) => [f, fs.readFileSync(path.join(FIXTURE, f), "utf8")])),
    "research/b-topic.md": "# B\n\n## Findings\n\nx\n\n## Sources\n\ny\n",
    "research/a-topic.md": "# A\n\n## Summary\n\nx\n",
    "prototype.md": "# Prototype\n\n## What\n\nx\n",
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
const stand = (view, key) => view.overview.stands.find((s) => s.key === key);
/** Every question entry: its heading html, body html, answer html, and whether it has a Context fold. */
const questions = (html) =>
  [...html.matchAll(/<div id="([^"]+)" class="q"><h3>([\s\S]*?)<\/h3>([\s\S]*?)<\/div>(?=<div id="[^"]+" class="q">|<\/details>|$)/g)].map(([, id, head, body]) => ({
    id,
    head,
    body,
    answer: /<p class="answer">([\s\S]*?)<\/p>/.exec(body)?.[1] ?? null,
    context: body.includes(`<details id="${id}-context" class="ctx" data-fold>`),
  }));
const qhtml = (text) => tab(packView(fixturePack({ "questions.md": text })), "questions").html;

// AC21: tab order and labels; unknown top-level files by name, capitalised; subfolders and non-markdown ignored.
test("AC21: tabs in order, Overview first, unknown files before Timeline, Exhibits last", () => {
  const view = packView(fixturePack());
  assert.deepEqual(labels(view), ["Overview", "Spec", "Questions", "Evidence", "Trials", "Build", "Context", "Design", "Research", "Prototype", "Alpha", "Zeta", "Timeline", "Exhibits"]);
  assert.deepEqual(tab(view, "exhibits").images, ["exhibits/shot.png"]);
  // AC23: the divider goes before the first "more" tab
  assert.deepEqual(view.tabs.filter((t) => !t.more).map((t) => t.key), ["overview", "spec", "questions", "verify", "trials", "build"]);
});

// AC21: empty, whitespace-only and frontmatter-only files give no tab; Overview stays.
test("AC21, AC25: empty files give no tab, an empty pack only Overview", () => {
  const view = packView(
    fixturePack({ "design.md": "  \n\n", "prototype.md": "---\nid: 9\n---\n", "zeta.md": "", "research/a-topic.md": "", "research/b-topic.md": "---\nx: 1\n---\n\n", "trial-1.md": "", "trial-2.md": " ", "trial-10.md": "---\n---\n", "exhibits/shot.png": undefined }),
  );
  assert.deepEqual(labels(view), ["Overview", "Spec", "Questions", "Evidence", "Build", "Context", "Alpha", "Timeline"]);
  assert.equal(view.overview.empty, false);
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), "pack-"));
  fs.writeFileSync(path.join(empty, "spec.md"), "---\nid: 1\n---\n");
  assert.deepEqual(labels(packView(empty)), ["Overview"]);
  assert.equal(packView(empty).overview.empty, true);
  assert.equal(packView(path.join(empty, "no-such-pack")).overview.empty, true);
});

// AC22: tab counts.
test("AC22: tab counts", () => {
  const view = packView(fixturePack());
  assert.deepEqual([tab(view, "questions").count, tab(view, "questions").countTone], ["1", "red"]);
  assert.equal(tab(view, "verify").count, "1/3");
  assert.equal(tab(view, "trials").count, "2");
  assert.equal(tab(view, "build").count, "r2");
  const none = packView(fixturePack({ "questions.md": "## Open\n\n## Answered\n\n### Q1: x\n\n**Answer:** y\n", "build.md": "## Notes\n\nn\n", "verify.md": "## Round 1\n\nx\n" }));
  assert.equal(tab(none, "questions").count, undefined);
  assert.equal(tab(none, "verify").count, undefined);
  assert.equal(tab(none, "build").count, undefined);
});

// #423 AC1: the Summary block is spec.md's ## Summary as written; never ## Problem.
test("#423 AC1: the Overview's Summary is ## Summary as written, else absent", () => {
  const view = packView(fixturePack());
  assert.equal(
    view.overview.summary,
    "<p>The list shows rows, and the sheet is wider. Out: paging.\nRisk tier: low. 3 criteria: 2 by <code>[test]</code>, 1 by <code>[reading]</code>.</p>\n",
  );
  assert.equal("problem" in view.overview, false, "## Problem is no Overview block");
  assert.equal(packView(fixturePack({ "spec.md": "## Problem\n\nFirst para.\n" })).overview.summary, null);
  assert.equal(packView(fixturePack({ "spec.md": "## Summary\n\n## Problem\n\nFirst para.\n" })).overview.summary, null, "an empty section is absent");
  assert.equal(packView(fixturePack({ "spec.md": "## Summary\n\n  \n" })).overview.summary, null);
  assert.match(packView(fixturePack({ "spec.md": "## Summary\n\nOne.\n\n### Sub\n\nTwo.\n\n## Problem\n\nNo.\n" })).overview.summary, /^<p>One\.<\/p>\n<h3>Sub<\/h3>\n<p>Two\.<\/p>\n$/);
});

// #423 AC2: What changes is ## What changes as written; ## Behaviour is not read.
test("#423 AC2: What changes is ## What changes as written, else absent", () => {
  const ch = packView(fixturePack()).overview.changes;
  assert.match(ch, /^<p>The words used here are in <a href="context\.md#glossary">/);
  assert.match(ch, /<ol>\n<li>The list shows rows\.<\/li>\n<li>The sheet is wider\.<\/li>\n<\/ol>\n$/);
  assert.equal(packView(fixturePack({ "spec.md": "## Behaviour\n\n### The list\n\nRows.\n" })).overview.changes, null);
  assert.equal(packView(fixturePack({ "spec.md": "## Behavior\n\n- one\n" })).overview.changes, null);
  assert.equal(packView(fixturePack({ "spec.md": "## What changes\n\n## Risk\n\nLow.\n" })).overview.changes, null);
  assert.equal(packView(fixturePack({ "spec.md": undefined })).overview.changes, null);
});

// #423 AC3: Evidence from verify.md frontmatter proved and failing; never state.md or the tables.
test("#423 AC3: evidence count and line from verify.md frontmatter", () => {
  const ev = (verify) => {
    const view = packView(fixturePack({ "verify.md": verify }));
    return { ...stand(view, "verify"), count: tab(view, "verify")?.count };
  };
  const fm = (front, body = "## Round 1\n\n| AC | R |\n|---|---|\n| AC1 | fail |\n| AC2 | waiting |\n") => `---\n${front}\n---\n\n${body}`;
  assert.deepEqual(stand(packView(fixturePack()), "verify"), { key: "verify", label: "Evidence", value: "1/3", tone: null, line: "AC2 · 1 waiting" });
  assert.deepEqual([ev(fm("proved: 3/5\nfailing: [AC2, AC5]")).line, ev(fm("proved: 3/5\nfailing: [AC2, AC5]")).count], ["AC2 · AC5", "3/5"]);
  assert.equal(ev(fm("proved: 1/5\nfailing: [AC2]")).line, "AC2 · 3 waiting");
  assert.equal(ev(fm("proved: 3/3\nfailing: []")).line, "Every criterion proved", "the tables are not read");
  assert.equal(ev(fm("proved: 1/3\nfailing: []")).line, "2 waiting");
  assert.equal(ev(fm("failing: [AC7]")).line, "AC7", "failing ids without a count");
  const none = ev(fm("x: 1"));
  assert.deepEqual([none.value, none.line, none.count], ["—", "Count not recorded", undefined], "(e) content but no count (Q12)");
  assert.deepEqual([ev(undefined).value, ev(undefined).line], ["—", "No matrix yet"], "(d) no verify.md");
  assert.equal(ev("---\nx: 1\n---\n\n").line, "No matrix yet", "(d) an empty verify.md");
  assert.equal(packView.length, 1, "packView takes no state, so state.md verify is never read");
});

// #423 AC4: the Spec tab's folds.
test("#423 AC4: Summary, Problem, What changes and Must never happen start open; other ## folded; ### open", () => {
  const f = folds(tab(packView(fixturePack()), "spec").html);
  assert.deepEqual(
    f.filter((x) => x.cls === "s").map((x) => [x.head, x.open]),
    [["Summary", true], ["Problem", true], ["What changes", true], ["Must never happen", true], ["Acceptance criteria", false], ["Out of scope", false], ["Risk", false]],
  );
  assert.deepEqual(f.filter((x) => x.cls === "i").map((x) => [x.head, x.open]), [["The list", true], ["The sheet", true]]);
  const old = folds(tab(packView(fixturePack({ "spec.md": "## Behaviour\n\nx\n\n## Behavior\n\ny\n" })), "spec").html);
  assert.ok(old.every((x) => !x.open), "## Behaviour starts folded");
});

// AC37, AC38: spec fold hints, previews and None.
test("AC37, AC38: spec sections, item counts, previews and None", () => {
  const spec = "## Problem\n\nFirst para.\n\nSecond para.\n\nThird para.\n\n## What changes\n\n### The list\n\nRows and sections.\n\n### The sheet\n\nWider.\n\n## Empty\n";
  const html = tab(packView(fixturePack({ "spec.md": spec })), "spec").html;
  const h2 = folds(html).filter((x) => x.cls === "s");
  assert.match(h2[1].sum, /<span class="hint">2 items<\/span>/);
  assert.match(h2[0].sum, /<span class="hint"><span class="pv-s">First para\. Second para\. Third para\.<\/span><\/span>/);
  assert.match(folds(html).find((x) => x.head === "The list").sum, /<span class="pv only-closed">Rows and sections\.<\/span>/);
  assert.match(html, /<div class="empty-sec" id="[^"]+"><h2>Empty<\/h2><span>None<\/span><\/div>/);
  const one = folds(tab(packView(fixturePack({ "spec.md": `## Problem\n\n### Only\n\nx\n\n## Long\n\n${"a".repeat(100)}\n\n### Q\n\n${"b ".repeat(100)}\n` })), "spec").html);
  assert.match(one[0].sum, /<span class="hint">1 item<\/span>/);
  const long = folds(tab(packView(fixturePack({ "spec.md": `## Long\n\n${"a".repeat(100)}\n` })), "spec").html);
  assert.equal(/<span class="pv-s">(a+)…<\/span>/.exec(long[0].sum)[1].length, 70);
  const item = one.find((x) => x.head === "Q");
  assert.equal(/<span class="pv only-closed">([^<]*)…<\/span>/.exec(item.sum)[1].length, 160);
});

// AC49: the first # after frontmatter is dropped; any other # is a small label.
test("AC49: # headings", () => {
  const view = packView(fixturePack({ "spec.md": "---\nid: 9\n---\n# Spec: #9\n\nIntro line.\n\n## Summary\n\nx\n" }));
  assert.ok(!tab(view, "spec").html.includes("Spec: #9"));
  assert.match(tab(view, "spec").html, /^<p>Intro line\.<\/p>/);
  assert.match(tab(view, "alpha.md").html, /^<p>Built: today<\/p>\n<p class="label">Alpha<\/p>/);
  assert.ok(!/<h1/.test(view.tabs.map((t) => t.html ?? "").join("")));
});

// #423 AC5: the answer is the paragraph that starts with **Answer:**; who answered is a chip.
test("#423 AC5: question entries, full answers, who answered", () => {
  const html = tab(packView(fixturePack()), "questions").html;
  assert.deepEqual(folds(html).filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Open", true], ["Answered", true]]);
  const items = questions(html);
  assert.deepEqual(items.map((x) => plain(x.head)), ["Q4: Which colour for a stalled row?", "Q1: Keep the list? user superseded · Q3", "Q2: How many rows per page? enrich", "Q3: Keep the list, with a filter? user"]);
  const q = (n) => items.find((x) => plain(x.head).startsWith(`Q${n}:`));
  assert.equal(q(4).answer, null, "an open question shows its whole body, no answer line");
  assert.match(q(4).body, /<p>Red or amber\. Recommendation: amber\.<\/p>/);
  assert.equal(q(1).answer, "<b>Answer:</b> Yes, as it is.");
  assert.equal(q(2).answer, "<b>Answer:</b> Fifty.");
  assert.match(q(2).head, /How many rows per page\? <span class="chip">enrich<\/span>/);
  assert.equal([q(1), q(2), q(3)].map((x) => x.context).join(), "true,false,true");
  assert.ok(q(1).body.includes("<p>Asked at intake.</p>") && q(1).body.split("Answer:").length === 2, "context folds; the label shows once");
  const long = questions(qhtml(`## Answered\n\n### Q1: x\n\n**Answer:** ${"z".repeat(300)}\n`))[0];
  assert.equal(long.answer, `<b>Answer:</b> ${"z".repeat(300)}`, "the answer is never cut");
  const mid = questions(qhtml("## Answered\n\n### Q1: x\n\nThe **Answer:** field is unclear.\n\n**Answer:** the real one. (user)\n"))[0];
  assert.equal(mid.answer, "<b>Answer:</b> the real one.");
  // A plain Answer: paragraph is not an answer (Q5).
  const old = questions(qhtml("## Answered\n\n### Q1: x\n\nAnswer: yes. (user)\n"))[0];
  assert.deepEqual([old.answer, old.context, plain(old.head)], [null, false, "Q1: x"]);
  assert.match(old.body, /<p>Answer: yes\. \(user\)<\/p>/);
});

// #423 AC6: the superseded chip comes from the end of the heading only.
test("#423 AC6: [superseded by Q<n>] at the end of a heading is a chip; nothing else is", () => {
  const items = questions(tab(packView(fixturePack()), "questions").html);
  const q1 = items.find((x) => plain(x.head).startsWith("Q1:"));
  assert.match(q1.head, /<span class="chip chip-amber">superseded · Q3<\/span>/);
  assert.ok(!q1.head.includes("[superseded"), "the title drops the bracketed part");
  assert.ok(items.filter((x) => x !== q1).every((x) => !x.head.includes("superseded ·")));
  const open = packView(fixturePack({ "questions.md": "## Open\n\n### Q2: why? [superseded by Q12]\n\nx\n" }));
  assert.deepEqual(open.overview.open, ["Q2: why?"]);
  const prose = questions(qhtml("## Answered\n\n### Q5: fifth?\n\nSuperseded by Q7: withdrawn.\n\n**Answer:** Q4 is superseded by Q7. (enrich)\n\n### Q6: [superseded by Q9] early\n\n**Answer:** x (user)\n"));
  assert.ok(prose.every((x) => !x.head.includes("superseded ·")), "a paragraph or mid-heading tag gives no chip");
});

// #423 AC7: a trial's status from its frontmatter and ## Verdict; titles from headings.
test("#423 AC7: trial status from frontmatter and ## Verdict", () => {
  const view = packView(fixturePack());
  const cards = tab(view, "trials").cards;
  assert.deepEqual(cards.map((c) => [c.n, c.latest, c.tier, c.blocking, c.verdict]), [
    [2, true, "low", 0, "Tier low. No blocking charges."],
    [1, false, "low", 1, "Tier low. Blocking: C1."],
  ]);
  assert.deepEqual(cards[0].charges, [
    { id: "C1", title: "The list loses a row on reload", ruling: "acquitted" },
    { id: "C3", title: "The filter is slow", ruling: "unproven" },
  ]);
  assert.deepEqual([cards[1].charges, cards[1].summary, cards[0].summary], [[], "2 charges: C1 guilty", null]);
  assert.deepEqual(stand(view, "trials"), { key: "trials", label: "Latest trial", value: "clear", tone: "green", line: "Tier low. No blocking charges." });
  const one = packView(fixturePack({ "trial-2.md": undefined }));
  assert.deepEqual(stand(one, "trials"), { key: "trials", label: "Latest trial", value: "1 blocking", tone: "red", line: "Tier low. Blocking: C1." });
  const long = packView(fixturePack({ "trial-2.md": `---\nblocking: []\n---\n\n## Verdict\n\n${"w".repeat(300)}\n` }));
  assert.equal(stand(long, "trials").line.length, 180);
  const none = packView(fixturePack({ "trial-1.md": undefined, "trial-2.md": undefined }));
  assert.deepEqual(stand(none, "trials"), { key: "trials", label: "Latest trial", value: "—", tone: null, line: "Not reviewed yet" });
  // The full record: file order, the Verdict open, everything else folded.
  const rec = folds(cards[1].html);
  assert.deepEqual([rec[0].head, rec[0].hint, rec[0].open], ["Full record", "0 min", false]);
  assert.deepEqual(rec.slice(1).filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Verdict", true], ["Charges", false], ["Rulings", false]]);
  // Trial 1 C4: one verdict heading. `## Verdict (round 2)` neither folds open nor gives a verdict.
  const r2 = packView(fixturePack({ "trial-2.md": "---\nblocking: []\n---\n\n## Verdict (round 2)\n\nv\n\n## Verdict\n\nw\n" }));
  assert.deepEqual(folds(tab(r2, "trials").cards[0].html).slice(1).filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Verdict (round 2)", false], ["Verdict", true]]);
  assert.equal(tab(r2, "trials").cards[0].verdict, null);
  // The verdict is ## Verdict's first paragraph, only when it is the first ##.
  const s = (text) => trialStatus(text, [text]);
  assert.equal(s("---\nblocking: []\n---\n\n## Verdict\n\n**Blocking:** `C1`, and _more_.\n\nSecond.\n\n## After\n\nno\n").verdict, "Blocking: C1, and more.");
  assert.equal(s("---\nblocking: []\n---\n\n## Charges\n\nx\n\n## Verdict\n\nlate\n").verdict, null);
  // Charges keep the order written; prose and ruling headings are not read.
  assert.deepEqual(s("---\ncharges:\n  C9: escalated\n  C2: guilty\n---\n\n### C2: guilty\n\n### C4: guilty\n").charges.map((c) => [c.id, c.ruling]), [["C9", "escalated"], ["C2", "guilty"]]);
  assert.deepEqual(s("---\nblocking: []\n---\n\n## Verdict\n\nBlocking: C1, C2.\n\n### C1: guilty\n\nTier: high\n"), { tier: null, verdict: "Blocking: C1, C2.", charges: [], blocking: 0 });
});

// #422 AC46, kept by #423 AC7: charge titles from the lowest trial up, ruling headings skipped, (…): removed.
test("AC46: charge titles from the lowest trial up, ruling headings skipped, (…): removed", () => {
  const t1 = "### C1: guilty\n\n#### C2: (quality, minor): Late title\n";
  const t2 = "---\ncharges: { C1: guilty, C2: guilty, C9: guilty }\n---\n\n### C1: (correctness): First title\n\n### C2: Other\n\n### C1: guilty\n\n## Verdict\n\nx\n";
  assert.deepEqual(trialStatus(t2, [t1, t2]).charges, [
    { id: "C1", title: "First title", ruling: "guilty" },
    { id: "C2", title: "Late title", ruling: "guilty" },
    { id: "C9", title: "", ruling: "guilty" },
  ]);
});

// #423 AC8: a trial's empty states.
test("#423 AC8: absent tier, blocking, charges or ## Verdict show their empty states", () => {
  const view = (trial) => packView(fixturePack({ "trial-1.md": undefined, "trial-2.md": trial }));
  const card = (trial) => tab(view(trial), "trials").cards[0];
  const noBlocking = "---\ntier: medium\ncharges: { C1: guilty }\n---\n\n## Verdict\n\nNo blocking charges.\n\n### C1: acquitted\n";
  // ## Verdict first but no blocking list: the verdict line, and "not recorded" (Q12).
  assert.deepEqual([card(noBlocking).blocking, card(noBlocking).verdict, card(noBlocking).tier], [null, "No blocking charges.", "medium"]);
  assert.deepEqual(stand(view(noBlocking), "trials"), { key: "trials", label: "Latest trial", value: "—", tone: null, line: "Verdict not recorded" });
  // No blocking list and no ## Verdict first: no verdict yet.
  const pending = "---\ntier: medium\n---\n\n## Charges\n\nx\n\n## Verdict\n\nlate\n";
  assert.deepEqual([card(pending).blocking, card(pending).verdict], [null, null]);
  assert.deepEqual(stand(view(pending), "trials"), { key: "trials", label: "Latest trial", value: "in progress", tone: "amber", line: "No verdict yet" });
  const bare = card("## Verdict\n\nTier: high. No blocking charges.\n\n### C1: guilty\n");
  assert.deepEqual([bare.tier, bare.blocking, bare.charges, bare.summary], [null, null, [], null]);
  const noVerdict = "---\nblocking: []\n---\n\n## Charges\n\nx\n";
  assert.deepEqual([card(noVerdict).verdict, card(noVerdict).blocking], [null, 0]);
  assert.deepEqual(stand(view(noVerdict), "trials"), { key: "trials", label: "Latest trial", value: "clear", tone: "green", line: "" });
  assert.deepEqual(stand(view("---\nblocking: [C1]\n---\n\n## Charges\n\nx\n"), "trials"), { key: "trials", label: "Latest trial", value: "1 blocking", tone: "red", line: "" });
  const earlier = tab(packView(fixturePack({ "trial-1.md": "## Verdict\n\nx\n\n### C1: guilty\n" })), "trials").cards[1];
  assert.deepEqual([earlier.charges, earlier.summary], [[], null], "an earlier trial with no charges map shows no charges line");
});

// #423 AC9: parseEvents reads only stage-tagged lines (server.test.mjs).

// #423 AC10: Latest and the Timeline from stage-tagged lines (the job row: server.test.mjs).
test("#423 AC10: the last five events, newest first; the Timeline carries each stage", () => {
  const view = packView(fixturePack());
  assert.deepEqual(view.overview.latest, [
    { when: "12-03 09:00", actor: "foreman", what: "PR opened" },
    { when: "12-02 11:00", actor: "builder", what: "gate pass" },
    { when: "12-02 10:00", actor: "foreman", what: "trial 1, C1 guilty" },
    { when: "12-02 09:00", actor: "builder", what: "tests green" },
    { when: "12-01 10:00", actor: "enrich", what: "pass" },
  ]);
  assert.deepEqual(tab(view, "timeline").events.map((e) => e.stage), ["spec", "spec", "enrich", "build", "trial", "build", "pr"]);
  assert.deepEqual(packView(fixturePack({ "events.md": undefined })).overview.latest, []);
  const older = packView(fixturePack({ "events.md": "2026-12-01 09:00 foreman: unstaged\n" }));
  assert.deepEqual([older.overview.latest, older.overview.note], [[], "1 event lines in an older format aren't shown"]);
  assert.deepEqual([tab(older, "timeline").events, tab(older, "timeline").note], [[], "1 event lines in an older format aren't shown"]);
  assert.deepEqual([packView(fixturePack()).overview.note, tab(packView(fixturePack()), "timeline").note], [null, undefined], "no older lines, no note");
});

// #423 AC11: every value the dashboard reads from a new field, on the committed fixture pack.
test("#423 AC11: the committed fixture pack in the new format", () => {
  const view = packView(FIXTURE);
  assert.match(view.overview.summary, /^<p>The list shows rows/);
  assert.match(view.overview.changes, /<li>The sheet is wider\.<\/li>/);
  assert.deepEqual([stand(view, "verify").value, stand(view, "verify").line, tab(view, "verify").count], ["1/3", "AC2 · 1 waiting", "1/3"]);
  const [t2, t1] = tab(view, "trials").cards;
  assert.deepEqual([t1.tier, t1.blocking, t1.verdict, t2.tier, t2.blocking, t2.verdict], ["low", 1, "Tier low. Blocking: C1.", "low", 0, "Tier low. No blocking charges."]);
  assert.deepEqual(t2.charges.map((c) => [c.id, c.ruling]), [["C1", "acquitted"], ["C3", "unproven"]]);
  const qs = questions(tab(view, "questions").html);
  assert.deepEqual(qs.map((x) => [/chip">(user|enrich)</.exec(x.head)?.[1] ?? null, /superseded · (Q\d+)/.exec(x.head)?.[1] ?? null, !!x.answer]), [
    [null, null, false],
    ["user", "Q3", true],
    ["enrich", null, true],
    ["user", null, true],
  ]);
  const rounds = (key) => folds(tab(view, key).html).filter((x) => x.cls === "s").map((x) => [x.head, x.open]);
  assert.deepEqual(rounds("build"), [["Round 2", true], ["Round 1", false]]);
  assert.deepEqual(rounds("verify"), [["Round 2", true], ["Round 1", false]]);
  assert.equal(tab(view, "build").count, "r2");
  assert.deepEqual(new Set(tab(view, "timeline").events.map((e) => e.stage)), new Set(["spec", "enrich", "build", "trial", "pr"]));
  for (const f of fs.readdirSync(FIXTURE)) assert.ok((fs.readFileSync(path.join(FIXTURE, f), "utf8").match(/^# /gm) ?? []).length <= 1, `${f}: one # or none`);
});

// #423 AC12: a field of the wrong type, or frontmatter that isn't YAML, is absent; the rest still shows.
test("#423 AC12: malformed frontmatter fields count as absent", () => {
  const verify = (front) => stand(packView(fixturePack({ "verify.md": `---\n${front}\n---\n\n## Round 1\n\nx\n` })), "verify");
  for (const front of ["proved: soon", "proved: 7/5", "proved: 3", "proved: 1/3/4"]) assert.deepEqual([verify(front).value, verify(front).line], ["—", "Count not recorded"], front);
  assert.equal(verify("proved: 1/3\nfailing: AC7").line, "2 waiting", "failing: AC7 is no list");
  assert.equal(verify("proved: [unclosed\nfailing: [AC2]").line, "Count not recorded", "bad YAML: every field absent");
  const card = (front) => tab(packView(fixturePack({ "trial-1.md": undefined, "trial-2.md": `---\n${front}\n---\n\n## Verdict\n\nv\n` })), "trials").cards[0];
  assert.equal(card("blocking: yes").blocking, null);
  assert.deepEqual(card("blocking: []\ncharges: [C1]").charges, []);
  assert.equal(card("tier: 3\nblocking: []").tier, null);
  assert.equal(card("tier: extreme\nblocking: []").tier, null);
  assert.deepEqual([card("tier: [unclosed\nblocking: []").tier, card("tier: [unclosed\nblocking: []").blocking], [null, null]);
  // The rest of the pack still shows.
  const view = packView(fixturePack({ "verify.md": "---\nproved: [\n---\n\nx\n", "trial-2.md": "---\n: : :\n---\n\n## Verdict\n\nv\n", "spec.md": "---\nissue: [\n---\n\n## Summary\n\nStill here.\n" }));
  assert.equal(view.overview.summary, "<p>Still here.</p>\n");
  assert.ok(tab(view, "verify").html.includes("x") && tab(view, "trials").cards.length === 2 && tab(view, "questions"));
});

// #423 AC13: every pack on this branch renders without an error and has its Overview. No old value is pinned.
test("#423 AC13: every pack folder under docs/factory renders", () => {
  const dirs = fs.readdirSync(PACKS, { withFileTypes: true }).filter((d) => d.isDirectory());
  assert.ok(dirs.length >= 10);
  for (const d of dirs) assert.equal(packView(path.join(PACKS, d.name)).tabs[0].key, "overview", d.name);
});

// #423 AC14 (and #422 AC58): pack text never reaches the page as markup.
test("#423 AC14: no raw markup in any HTML field", () => {
  const X = "<script>alert(1)</script><img src=x onerror=alert(1)>";
  const Y = JSON.stringify(X); // a YAML string
  const dir = fixturePack({
    "spec.md": `---\nissue: ${Y}\ntitle: ${Y}\n---\n## Summary\n\n${X} summary\n\n## What changes\n\n${X} change\n\n### ${X} heading\n\nx\n`,
    "questions.md": `## Open\n\n### Q1: ${X}\n\nWhy.\n\n## Answered\n\n### Q2: ${X} [superseded by Q3]\n\n**Answer:** ${X} (user)\n`,
    "trial-1.md": undefined,
    "trial-2.md": `---\ntier: ${Y}\nblocking: [${Y}]\ncharges:\n  ${Y}: ${Y}\n---\n\n## Verdict\n\n${X} verdict.\n\n### ${X}: title\n`,
    "events.md": `2026-12-03 10:00 [build] builder: ${X}\n2026-12-03 10:01 [<img>] builder: x\n`,
    "verify.md": `---\nproved: ${Y}\nfailing: [${Y}]\n---\n\n| AC | R |\n|---|---|\n| ${X} | fail ${X} |\n\n### ${X} pass\n`,
  });
  const view = packView(dir);
  const html = [...view.tabs.flatMap((t) => [t.html, ...(t.cards ?? []).map((c) => c.html)]), view.overview.summary, view.overview.changes].filter(Boolean).join("\n");
  assert.ok(!/<script|<img/i.test(html));
  assert.ok(html.includes("&lt;script&gt;"));
  assert.equal(view.overview.issue, null);
  // The markup reached the text fields, so the test exercised them.
  assert.ok(stand(view, "verify").line.includes("<script>") && tab(view, "trials").cards[0].charges[0].id.includes("<script>"));
});

// AC41: build.
test("AC41: build rounds newest first, only the first open, What changed open", () => {
  const f = folds(tab(packView(fixturePack()), "build").html);
  assert.deepEqual(f.filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Round 2", true], ["Round 1", false]]);
  assert.deepEqual(f.filter((x) => x.cls === "i").map((x) => [x.head, x.open]).slice(0, 4), [["What changed", true], ["Oath", false], ["Gate", false], ["Left running", false]]);
  assert.match(tab(packView(fixturePack({ "build.md": "Preface.\n\n## Round 1\n\nx\n" })), "build").html, /^<p>Preface\.<\/p>/);
});

// AC41 (C4): sections that are not rounds keep their file order.
test("AC41 (C4): non-round sections after the rounds, in file order", () => {
  const view = packView(fixturePack({ "build.md": "## Notes\n\nn\n\n## Round 1\n\na\n\n## Round 2 (retrial)\n\nb\n\n## Appendix\n\np\n" }));
  assert.deepEqual(tab(view, "build").nav.map((n) => n.title), ["Round 2 (retrial)", "Round 1", "Notes", "Appendix"]);
});

// AC42: evidence.
test("AC42: evidence rounds newest first, only the first open, every ### folded, lead first", () => {
  const html = tab(packView(fixturePack()), "verify").html;
  assert.match(html, /^<p>1\/3 proved<\/p>\n<table>/);
  const f = folds(html);
  assert.deepEqual(f.filter((x) => x.cls === "s").map((x) => [x.head, x.open]), [["Round 2", true], ["Round 1", false]]);
  assert.ok(f.filter((x) => x.cls === "i").every((x) => !x.open));
});

// AC47: other files start fully open; Research keeps one section per file.
test("AC47: other tabs open everything; Research one section per file", () => {
  const view = packView(fixturePack());
  for (const k of ["context", "design", "prototype", "alpha.md", "research"]) assert.ok(folds(tab(view, k).html).every((x) => x.open), k);
  const research = tab(view, "research");
  assert.deepEqual(research.nav.map((n) => [n.depth, n.title]), [[0, "a-topic"], [1, "Summary"], [0, "b-topic"], [1, "Findings"], [1, "Sources"]]);
  assert.match(research.html, /<section id="[^"]+"><h2 class="file">a-topic<\/h2>/);
  for (const t of view.tabs.filter((t) => t.nav)) for (const n of t.nav) assert.ok(t.html.includes(`id="${n.id}"`), `${t.key}: ${n.id}`);
});

// AC48 (the data behind it): nav lists ## headings in displayed order; spec adds its ### items under them.
test("AC48: nav in displayed order", () => {
  const view = packView(fixturePack());
  assert.deepEqual(tab(view, "build").nav.map((n) => n.title), ["Round 2", "Round 1"]);
  assert.deepEqual(tab(view, "spec").nav.map((n) => n.title), ["Summary", "Problem", "What changes", "Must never happen", "Acceptance criteria", "The list", "The sheet", "Out of scope", "Risk"]);
});

// AC33: Questions in Where it stands; AC27's open question titles.
test("AC33, AC27: questions cell and the open questions", () => {
  const view = packView(fixturePack());
  assert.deepEqual(stand(view, "questions"), { key: "questions", label: "Questions", value: "1 open", tone: "red", line: "4 asked" });
  assert.deepEqual(view.overview.open, ["Q4: Which colour for a stalled row?"]);
  const answered = packView(fixturePack({ "questions.md": "## Open\n\n## Answered\n\n### Q1: x\n\n**Answer:** y\n" }));
  assert.deepEqual(stand(answered, "questions"), { key: "questions", label: "Questions", value: "all answered", tone: null, line: "1 asked" });
  assert.deepEqual(answered.overview.open, []);
  const none = packView(fixturePack({ "questions.md": undefined }));
  assert.deepEqual(stand(none, "questions"), { key: "questions", label: "Questions", value: "—", tone: null, line: "None asked" });
});

const BLOCKING = '<span class="chip chip-red">blocking</span>';

test("#455 AC45: an open entry labelled Blocking: yes has the blocking chip in its <h3>", () => {
  const [q] = questions(qhtml("## Open\n\n### Q1: Scope?\n\n**Blocking:** yes — it changes scope.\n\nA or B. Recommendation: A.\n"));
  assert.ok(q.head.includes(BLOCKING), q.head);
  assert.ok(fs.readFileSync(path.join(HERE, "CONTRACT.md"), "utf8").includes(BLOCKING), "CONTRACT.md describes the chip");
});

test("#455 AC46: no chip for Blocking: no, no label, or a Blocking: yes under Answered", () => {
  const qs = questions(
    qhtml(
      "## Open\n\n### Q1: Label?\n\n**Blocking:** no — wording only.\n\nRecommendation: A.\n\n### Q2: Old?\n\nNo label here.\n\n## Answered\n\n### Q3: Done?\n\n**Answer:** A. (user)\n\n**Blocking:** yes — it changed scope.\n",
    ),
  );
  assert.equal(qs.length, 3);
  assert.ok(qs.every((x) => !x.head.includes("blocking")), qs.map((x) => x.head).join("\n"));
});

test("#455 AC47: the Blocking: and Taken for the build: lines show in full in the body", () => {
  const [q] = questions(qhtml("## Open\n\n### Q1: Label?\n\n**Blocking:** no — wording only.\n\n**Taken for the build:** (a) the short label.\n\n- (a) short\n- (b) long\n"));
  assert.match(q.body, /<p><strong>Blocking:<\/strong> no — wording only\.<\/p>/);
  assert.match(q.body, /<p><strong>Taken for the build:<\/strong> \(a\) the short label\.<\/p>/);
});

test("#455 AC48: the unchanged fixture pack has no blocking chip and the same counts", () => {
  const view = packView(FIXTURE);
  assert.ok(!tab(view, "questions").html.includes(BLOCKING));
  assert.equal(tab(view, "questions").count, "1");
  assert.deepEqual([stand(view, "questions").value, stand(view, "questions").line], ["1 open", "4 asked"]);
});

// AC36: Read more.
test("AC36: Read more cards in order with reading times", () => {
  const words = (n) => Array.from({ length: n }, () => "w").join(" \n ");
  const view = packView(fixturePack({ "spec.md": `## Problem\n\n${words(690)}`, "context.md": "a b" }));
  assert.deepEqual(view.overview.more, [
    { key: "spec", label: "Spec", text: "Summary, problem, what changes and every acceptance criterion · 3 min" },
    { key: "questions", label: "Questions", text: "What was asked and how it was answered · 1 min" },
    { key: "verify", label: "Evidence", text: "How each criterion was proved · 1 min" },
    { key: "trials", label: "Trials", text: "Charges, rebuttals and rulings · 1 min" },
    { key: "build", label: "Build", text: "What changed each round and the gate · 1 min" },
    { key: "context", label: "Context", text: "ADRs, words and code it relies on · 1 min" },
  ]);
  const few = packView(fixturePack({ "questions.md": undefined, "context.md": undefined, "trial-1.md": undefined, "trial-2.md": undefined }));
  assert.deepEqual(few.overview.more.map((m) => m.key), ["spec", "verify", "build"]);
});

// AC50: verdict-word chips on Evidence and Trials only, in table cells and ### / #### headings, outside code.
test("AC50: verdict words are chips on Evidence and Trials only", () => {
  const verify = "| AC | Result |\n|---|---|\n| AC1 | PASS |\n| AC2 | fail: broke |\n| AC3 | waiting |\n| AC4 | `fail` |\n| AC5 | passed |\n\n## Round 2\n\n### AC1 passed\n\nx\n";
  const view = packView(fixturePack({ "verify.md": verify }));
  const v = tab(view, "verify").html;
  assert.match(v, /<td><span class="chip chip-green">PASS<\/span><\/td>/);
  assert.match(v, /<td><span class="chip chip-red">fail<\/span>: broke<\/td>/);
  assert.match(v, /<td><span class="chip chip-amber">waiting<\/span><\/td>/);
  assert.match(v, /<td><span class="chip chip-green">passed<\/span><\/td>/);
  assert.match(v, /<td><code>fail<\/code><\/td>/);
  assert.match(v, /<h3>AC1 <span class="chip chip-green">passed<\/span><\/h3>/);
  assert.match(tab(view, "trials").cards.at(-1).html, /<h3>C1: <span class="chip chip-red">guilty<\/span><\/h3>/);
  assert.match(tab(view, "trials").cards.at(-1).html, /<h3>C2: <span class="chip chip-green">acquitted<\/span><\/h3>/);
  assert.match(tab(view, "spec").html, /<td>The list shows one row per job\.<\/td>/);
  // check tags stay chips on every tab, outside code
  assert.match(tab(view, "spec").html, /<td><span class="chip">test<\/span><\/td>/);
  const tags = tab(packView(fixturePack({ "spec.md": "## Checks\n\nInline `[test]` stays code. [other] stays.\n\n```\n[reading]\n```\n" })), "spec").html;
  assert.ok(tags.includes("<code>[test]</code>") && tags.includes("[other] stays") && /<pre><code>\[reading\]\n<\/code><\/pre>/.test(tags));
});

// AC50 (C7): [after apply] is a check tag.
test("AC50 (C7): [after apply] becomes a chip", () => {
  assert.match(tab(packView(fixturePack({ "spec.md": "## Checks\n\n| AC | Check | Criterion |\n|---|---|---|\n| AC1 | [after apply] | thing |\n" })), "spec").html, /<span class="chip">after apply<\/span>/);
});

test("Timeline carries the parsed events; a dangling symlink is skipped; research file names are escaped", () => {
  assert.equal(tab(packView(fixturePack()), "timeline").events.length, 7);
  const dir = fixturePack();
  fs.symlinkSync(path.join(dir, "no-such-file"), path.join(dir, "dangling.md"));
  assert.equal(labels(packView(dir))[1], "Spec");
  const html = tab(packView(fixturePack({ "research/<img src=x onerror=alert(1)>.md": "## H\n\nx\n" })), "research").html;
  assert.ok(!html.includes("<img"));
});

// AC20: the issue link only when spec.md's frontmatter issue is an http(s) URL.
test("AC20: issue link from spec frontmatter", () => {
  assert.equal(packView(fixturePack()).overview.issue, "https://github.com/o/r/issues/9");
  assert.equal(packView(fixturePack({ "spec.md": "---\nissue: javascript:alert(1)\n---\n## Problem\n\nx\n" })).overview.issue, null);
  assert.equal(packView(fixturePack({ "spec.md": "---\nissue: .scratch/x/issues/01.md\n---\n## Problem\n\nx\n" })).overview.issue, null);
});

// AC20 (C8, C18): a spec frontmatter YAML can't parse costs only the issue link.
test("AC20 (C8, C18): bad spec frontmatter renders without the issue link", () => {
  const view = packView(fixturePack({ "spec.md": "---\nissue: [unclosed\n---\n## Problem\n\nx\n" }));
  assert.equal(view.overview.issue, null);
  assert.ok(tab(view, "spec"));
});

// AC59: the renderer is its own module.
test("AC59: server.mjs imports the renderer and not markdown-it", () => {
  const src = fs.readFileSync(path.join(HERE, "server.mjs"), "utf8");
  assert.ok(!src.includes("markdown-it"));
  assert.match(src, /from "\.\/pack\.mjs"/);
  assert.ok(!/function (renderFile|chips)\b|const KNOWN\b/.test(src));
});

test("questions show in Q number order, whatever the file order", () => {
  const html = qhtml("## Answered\n\n### Q10: c\n\n**Answer:** c\n\n### Q2: b\n\n**Answer:** b\n\n### Q1: a\n\n**Answer:** a\n");
  assert.deepEqual(questions(html).map((x) => plain(x.head).match(/Q\d+/)[0]), ["Q1", "Q2", "Q10"]);
});

test("inline code naming a file is marked, other code isn't", () => {
  const html = qhtml("## Answered\n\n### Q1: x\n\n**Answer:** `a/b.md`, `SKILL.md`, `docs/` and `pnpm check`, `45c3..HEAD`. (user)\n");
  assert.deepEqual([...html.matchAll(/<code class="file">([^<]*)<\/code>/g)].map((m) => m[1]), ["a/b.md", "SKILL.md", "docs/"]);
  assert.match(html, /<code>pnpm check<\/code>/);
});

// AC43 (C5): the Full record's minutes are words / 230, rounded.
test("AC43 (C5): Full record reading time", () => {
  const text = Array.from({ length: 1150 }, () => "w").join(" ");
  const card = tab(packView(fixturePack({ "trial-1.md": text, "trial-2.md": undefined })), "trials").cards[0];
  assert.equal(folds(card.html)[0].hint, "5 min");
});

// #406 AC1: the Timeline tab, and no Analytics tab (docs/factory/406-readable-timeline-and-gantt-chart/spec.md).
test("#406 AC1: one Timeline tab and no Analytics tab", () => {
  const tabs = packView(fixturePack()).tabs;
  assert.deepEqual(tabs.filter((t) => t.key === "timeline").map((t) => t.label), ["Timeline"]);
  assert.ok(!tabs.some((t) => t.key === "analytics"));
});

// #406 AC40: lines in the older form go to `older`; `events` and `note` stay as they were.
test("#406 AC40: the older lines in their own field", () => {
  const t = tab(packView(fixturePack({ "events.md": "2026-12-01 09:00 foreman: unstaged\n2026-12-01 09:10 [spec] spec: tagged\n2026-12-01 09:20 builder: also old\n" })), "timeline");
  assert.deepEqual(t.events.map((e) => e.what), ["tagged"]);
  assert.equal(t.note, "2 event lines in an older format aren't shown");
  assert.deepEqual(t.older, [
    { time: "2026-12-01 09:00", actor: "foreman", what: "unstaged" },
    { time: "2026-12-01 09:20", actor: "builder", what: "also old" },
  ]);
  assert.equal(tab(packView(fixturePack()), "timeline").older, undefined, "no older lines, no field");
});

test("#524: review-<n>.md files show in a Reviews tab, and the overview names the latest review", () => {
  const rev = "---\ntier: medium\nblocking: [F2]\ncharges:\n  F1: follow-up\n  F2: blocking\n---\n\n## Verdict\n\nTier medium. Blocking: F2.\n\n## Spec\n\n### F2: AC4 is not met\n\nx\n";
  const view = packView(fixturePack({ "trial-1.md": undefined, "trial-2.md": undefined, "review-1.md": rev }));
  const t = tab(view, "trials");
  assert.equal(t.label, "Reviews");
  assert.deepEqual(t.cards.map((c) => [c.n, c.tier, c.blocking]), [[1, "medium", 1]]);
  assert.deepEqual(stand(view, "trials"), { key: "trials", label: "Latest review", value: "1 blocking", tone: "red", line: "Tier medium. Blocking: F2." });
  assert.deepEqual(packLink("review-1.md#f2", ["trials"]), { tab: "trials", id: "pv-trials-review-1-f2" });
});
