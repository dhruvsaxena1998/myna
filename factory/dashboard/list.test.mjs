// The job list's logic (#422): sections, filter, a row's second line and stage bar. src/lib/list.ts is plain
// TypeScript that Node runs by stripping its types, so the Svelte side and these tests share one copy.
import { test } from "node:test";
import assert from "node:assert/strict";
import { column } from "./server.mjs";
import { group, need, secondLine, stageBar, readStored, rulingChip, packLink } from "./src/lib/list.ts";

const job = (o) => ({ id: 1, slug: "s", title: "T", stage: "build", waiting: null, ...o });

// AC1: each job in at most one section.
test("AC1: section per job", () => {
  assert.equal(column(job({ waiting: "questions" })), "needs-you");
  assert.equal(column(job({ stage: "weird", waiting: "approve" })), "needs-you");
  assert.equal(column(job({ stage: "done", waiting: "approve" })), "done");
  assert.equal(column(job({ stage: "abandoned", waiting: "approve" })), null);
  for (const s of ["spec", "enrich", "build", "review", "pr"]) assert.equal(column(job({ stage: s })), "in-progress");
  assert.equal(column(job({ stage: "done" })), "done");
  assert.equal(column(job({ stage: "abandoned" })), null);
  assert.equal(column(job({ stage: "weird" })), null);
});

const withCol = (o) => {
  const j = job(o);
  return { ...j, column: column(j) };
};

// AC2 (order), AC5, AC6: sections hold matching jobs newest first; Done cut to 10 without a filter; filter ignores case.
test("AC5, AC6: grouping, Done cut to 10, filter shows every match", () => {
  const done = Array.from({ length: 12 }, (_, i) => withCol({ id: 100 + i, stage: "done", title: `Done ${i}`, stage_since: `2026-12-${String(i + 1).padStart(2, "0")}T10:00:00` }));
  const jobs = [...done, withCol({ id: 5, stage: "build", title: "Dark Mode" }), withCol({ id: 6, stage: "spec", title: "x", stage_since: "2026-12-01T00:00:00" }), withCol({ id: 7, waiting: "approve", title: "Ask" })];
  const g = group(jobs, "");
  assert.equal(g.lists.done.length, 10);
  assert.equal(g.lists.done[0].id, 111);
  assert.equal(g.doneTotal, 12);
  assert.deepEqual(g.lists["in-progress"].map((j) => j.id), [6, 5]); // no stage_since last
  assert.deepEqual(g.lists["needs-you"].map((j) => j.id), [7]);
  assert.equal(group(jobs, "", true).lists.done.length, 12);
  const f = group(jobs, "DONE");
  assert.equal(f.lists.done.length, 12);
  assert.equal(f.doneTotal, 12);
  assert.equal(f.cut, false);
  assert.equal(g.cut, true);
  assert.deepEqual(group(jobs, "dark").lists["in-progress"].map((j) => j.id), [5]);
  assert.deepEqual(group(jobs, "5 dark").lists["in-progress"].map((j) => j.id), [5]);
  assert.equal(group([withCol({ id: 9, title: undefined, slug: "the-slug" })], "SLUG").lists["in-progress"].length, 1);
  assert.equal(group(done.slice(0, 10), "").cut, false);
});

// AC9: the second line.
test("AC9: second line from waiting phrase and last event", () => {
  const ev = { time: "2026-12-03 10:00", actor: "builder", what: "tests green" };
  assert.deepEqual(secondLine(withCol({ waiting: "approve", lastEvent: ev })), { phrase: "Approve the merge", text: " · tests green" });
  assert.deepEqual(secondLine(withCol({ waiting: "odd-value", lastEvent: null })), { phrase: "odd-value", text: "" });
  assert.deepEqual(secondLine(withCol({ lastEvent: ev })), { phrase: "", text: "builder: tests green" });
  assert.deepEqual(secondLine(withCol({ lastEvent: null })), { phrase: "", text: "" });
  // a done job with a leftover waiting value is not in Needs you: no phrase
  assert.deepEqual(secondLine(withCol({ stage: "done", waiting: "approve", lastEvent: ev })), { phrase: "", text: "builder: tests green" });
});

// The table in "What a job needs from the owner".
test("AC27, AC9: phrase and command per waiting value", () => {
  const rows = {
    questions: ["Answer open questions", "/factory 7"],
    approve: ["Approve the merge", "/factory approve 7"],
    verify: ["Check something by hand", "/factory 7"],
    "spec-change": ["Approve a spec change", "/factory 7"],
    "high-risk-start": ["Confirm a high-risk start", "/factory 7"],
    permission: ["Grant a permission", "/factory 7"],
    "rounds-exhausted": ["Out of build rounds: decide", "/factory 7"],
    apply: ["Run the approved apply step", "/factory 7"],
    "something-new": ["something-new", "/factory 7"],
  };
  for (const [w, [phrase, command]] of Object.entries(rows)) assert.deepEqual(need(w, 7), { phrase, command }, w);
});

// AC10: the stage bar.
test("AC10: stage bar steps and label", () => {
  assert.deepEqual(stageBar(job({ stage: "build", round: 2 })), { steps: ["on", "on", "now", "", ""], label: "build · r2" });
  assert.deepEqual(stageBar(job({ stage: "build" })), { steps: ["on", "on", "now", "", ""], label: "build" });
  assert.deepEqual(stageBar(job({ stage: "spec", round: 2 })), { steps: ["now", "", "", "", ""], label: "spec" });
  assert.deepEqual(stageBar(job({ stage: "pr" })), { steps: ["on", "on", "on", "on", "now"], label: "pr" });
  assert.deepEqual(stageBar(job({ stage: "done" })), { steps: ["on", "on", "on", "on", "on"], label: "merged" });
  assert.deepEqual(stageBar(job({ stage: "weird", waiting: "approve" })), { steps: ["", "", "", "", ""], label: "weird" });
});

// What the dashboard remembers is read defensively: missing, unreadable or unknown values give the default.
test("readStored: bad remembered values fall back to the default", () => {
  const store = { a: "relaxed", b: "{oops", c: "huge", d: '{"done":true,"x":1}' };
  const get = (k) => store[k] ?? null;
  const oneOf = (v) => (["compact", "comfortable", "relaxed"].includes(v) ? v : undefined);
  assert.equal(readStored(get, "a", oneOf, "comfortable"), "relaxed");
  assert.equal(readStored(get, "c", oneOf, "comfortable"), "comfortable");
  assert.equal(readStored(get, "missing", oneOf, "comfortable"), "comfortable");
  assert.equal(readStored(() => { throw new Error("denied"); }, "a", oneOf, "comfortable"), "comfortable");
});

// AC43, AC45 (trial 1, C6): a charge row's ruling chip: guilty red; acquitted, dismissed, withdrawn green; others amber.
test("AC43 (C6): ruling chip colours", () => {
  assert.equal(rulingChip("guilty"), "chip-red");
  for (const r of ["acquitted", "dismissed", "withdrawn"]) assert.equal(rulingChip(r), "chip-green", r);
  for (const r of ["unproven", "escalated"]) assert.equal(rulingChip(r), "chip-amber", r);
});

// Trial 1 C50: a pack-relative link goes to its file's tab and anchor; anything else is not a pack link.
test("C50: packLink maps <file>.md#frag to a tab and fold id", () => {
  const keys = ["overview", "spec", "verify", "trials", "context", "research", "notes.md", "timeline"];
  assert.deepEqual(packLink("context.md#glossary", keys), { tab: "context", id: "pv-context-glossary" });
  assert.deepEqual(packLink("spec.md", keys), { tab: "spec", id: null });
  assert.deepEqual(packLink("verify.md#round-1", keys), { tab: "verify", id: "pv-verify-round-1" });
  assert.deepEqual(packLink("trial-2.md#rulings", keys), { tab: "trials", id: "pv-trials-trial-2-rulings" });
  assert.deepEqual(packLink("research/api.md#limits", keys), { tab: "research", id: "pv-research-api-limits" });
  assert.deepEqual(packLink("notes.md#a", keys), { tab: "notes.md", id: "pv-notes-md-a" });
  for (const h of ["design.md", "../../README.md", "https://x.dev/a.md", "mailto:a@b", "#top", "src/a.ts"]) assert.equal(packLink(h, keys), null, h);
});

// ---- #406: the Timeline tab's Gantt lanes ----
import { phaseOf, stretches, isStop, spend } from "./src/lib/timeline.ts";

test("timeline: a stretch spends the minute buckets from its start up to its end", () => {
  const b = [[0, 10, 0.1], [60_000, 20, null], [120_000, 30, 0.3]];
  assert.deepEqual(spend({ from: 0, to: 120_000 }, b), { tokens: 30, cost_usd: 0.1 });
  assert.deepEqual(spend({ from: 60_000, to: 120_000 }, b), { tokens: 20, cost_usd: null });
  assert.deepEqual(spend({ from: 180_000, to: 240_000 }, b), { tokens: null, cost_usd: null });
});

const ev = (time, actor, what = "x", stage) => ({ time: `2026-12-05 ${time}`, actor, what, ...(stage ? { stage } : {}) });

test("timeline: a [stage] tag sets the phase; untagged lines go by actor", () => {
  assert.equal(phaseOf(ev("10:00", "foreman", "spec passed", "enrich")), "Enrich");
  assert.equal(phaseOf(ev("10:00", "foreman", "x", "review")), "Trial");
  assert.equal(phaseOf(ev("10:00", "foreman", "PR opened", "pr")), "Foreman");
  assert.equal(phaseOf(ev("10:00", "user", "Q1 (a)", "spec")), "Waiting on owner");
  assert.equal(phaseOf(ev("10:00", "builder")), "Build");
  assert.equal(phaseOf(ev("10:00", "trial")), "Trial");
  assert.equal(phaseOf(ev("10:00", "foreman", "apply done")), "Apply");
  assert.equal(phaseOf(ev("10:00", "foreman", "approved by owner; merging")), "Waiting on owner");
  assert.equal(phaseOf(ev("10:00", "foreman")), "Foreman");
});

test("timeline: stretches take the later event's phase, merge neighbours and fold short owner or foreman blips", () => {
  const s = stretches([
    ev("10:00", "foreman", "intake", "spec"),
    ev("10:20", "spec", "pack written", "spec"),
    ev("10:21", "foreman", "spec done; waiting on Q1", "spec"), // 1 min foreman: folds into Spec
    ev("10:50", "user", "Q1 (a)"), // 29 min owner wait
    ev("11:30", "builder", "tests green", "build"),
    ev("11:31", "user", "go on"), // 1 min owner: folds into Build
    ev("12:00", "trial", "verdict", "trial"),
  ]);
  assert.deepEqual(s.map((x) => [x.phase, x.events.length, (x.to - x.from) / 60_000]), [["Spec", 2, 21], ["Waiting on owner", 1, 29], ["Build", 2, 41], ["Trial", 1, 29]]);
  assert.deepEqual(stretches([ev("10:00", "foreman")]), []); // one event spans no time
});

test("timeline: stop markers are foreman lines about a run stopped by a failure", () => {
  assert.ok(isStop(ev("10:00", "foreman", "apply stopped on a network timeout at #338")));
  assert.ok(!isStop(ev("10:00", "foreman", "spec passed; stopped before build at the user's request")));
  assert.ok(!isStop(ev("10:00", "user", "stopped the judge before it ruled")));
});
