// The Timeline tab's model (#406): timeline() in src/lib/timeline.ts, plain TypeScript that Node runs by stripping
// its types. Each test names its criterion of docs/factory/406-readable-timeline-and-gantt-chart/spec.md.
import { test } from "node:test";
import assert from "node:assert/strict";
import { timeline, duration, tokens } from "./src/lib/timeline.ts";

const D = "2026-12-06";
const at = (hhmm, day = D) => Date.parse(`${day}T${hhmm}`); // local time, as timeline() reads it
/** A stage-tagged line: "09:00 [spec] spec: text", with an optional "YYYY-MM-DD " in front. */
const ev = (line) => {
  const [, day, time, stage, actor, what] = /^(?:(\S+) )?(\d\d:\d\d) \[(\w+)\] ([\w-]+): (.*)$/.exec(line);
  return { time: `${day ?? D} ${time}`, stage, actor, what };
};
/** A line in the older form: "09:00 builder: text". */
const old = (line) => {
  const [, time, actor, what] = /^(\d\d:\d\d) ([\w-]+): (.*)$/.exec(line);
  return { time: `${D} ${time}`, actor, what };
};
const tok = (total) => ({ input: null, output: null, cache_read: null, cache_creation: null, total });
const step = (stage, start, min, o = {}) => ({ stage, round: null, start: `${D}T${start}:00`, run_ms: min * 60000, agents: 1, tokens: tok(1000), cost_usd: 1, agent_rows: [], ...o });
const analytics = (steps, o = {}) => ({ measured: true, wall_ms: 3600000, tokens: tok(1234567), cost_usd: 10.19, subagents: 5, foreman: { model: "opus", tokens: tok(500), cost_usd: 1.21 }, steps, shared_with: [], ...o });
const NONE = { measured: false, wall_ms: null, tokens: null, cost_usd: null, subagents: null, foreman: null, steps: [], shared_with: [] };
const run = (o) => timeline({ events: [], older: [], analytics: null, active: false, now: at("23:00"), ...o });
const lanes = (r) => r.chart.lanes.map((l) => l.name);
const NM = "not measured";

const SIX = [step("spec", "09:00", 10), step("enrich", "09:10", 5), step("build", "09:15", 16, { round: 1 }), step("review", "09:31", 9, { round: 1 }), step("build", "09:40", 10, { round: 2 }), step("pr", "09:50", 5)];

test("AC4: the headline numbers of a measured job", () => {
  const r = run({ analytics: analytics(SIX, { wall_ms: 2184000 }) });
  assert.deepEqual(r.headline.map((h) => h.value), ["36 min", "$10.19", "1.23M", "5", "$1.21"]);
});

test("AC5: a null usage field reads not measured; a measured 0 keeps its number", () => {
  const r = run({ analytics: analytics(SIX, { cost_usd: null, tokens: null, subagents: null, foreman: null }) });
  assert.deepEqual(r.headline.map((h) => h.value).slice(1), [NM, NM, NM, NM]);
  assert.equal(run({ analytics: analytics(SIX, { subagents: 0 }) }).headline[3].value, "0");
});

test("AC6: a job without steps has its wall time from the events, the rest not measured", () => {
  const r = run({ analytics: NONE, events: [ev("09:00 [spec] spec: start"), ev("11:30 [pr] foreman: merged")] });
  assert.deepEqual(r.headline.map((h) => h.value), ["2 h 30 min", NM, NM, NM, NM]);
});

test("AC7: one stage bar per step, from start to start plus run_ms", () => {
  const r = run({ analytics: analytics(SIX) });
  const stage = r.chart.bars.filter((b) => !["waiting", "apply"].includes(b.lane));
  assert.deepEqual(stage.map((b) => b.name), ["Spec", "Enrich", "Build", "Trial", "Build", "PR/Merge"]);
  assert.deepEqual(stage.map((b) => [b.start, b.end]), SIX.map((s) => [Date.parse(s.start), Date.parse(s.start) + s.run_ms]));
});

test("AC8: lanes in a fixed order, empty ones absent, never a Foreman lane", () => {
  const events = [ev("09:00 [spec] foreman: waiting on Q1"), ev("09:30 [spec] user: answered"), ev("09:52 [apply] foreman: apply started"), ev("09:54 [apply] foreman: apply done")];
  assert.deepEqual(lanes(run({ analytics: analytics(SIX), events })), ["Spec", "Enrich", "Build", "Trial", "PR/Merge", "Waiting on owner", "Apply"]);
  assert.deepEqual(lanes(run({ analytics: analytics([step("build", "09:00", 10)]) })), ["Build"]);
  const fallback = run({ events: [ev("09:00 [spec] foreman: a"), ev("09:10 [build] foreman: b"), ev("09:20 [pr] foreman: c")], older: [old("09:30 foreman: d")] });
  assert.ok(fallback.chart.lanes.every((l) => l.name !== "Foreman" && l.key !== "foreman"));
});

test("AC9: a stage bar's label is run time, agents and cost, or not measured", () => {
  const r = run({ analytics: analytics([step("build", "09:00", 16, { cost_usd: 5.88 }), step("review", "09:16", 5, { agents: 2, cost_usd: 2.29 }), step("pr", "09:21", 11, { agents: null }), step("spec", "09:32", 3, { cost_usd: null })]) });
  assert.deepEqual(r.chart.bars.map((b) => b.label), ["16 min · 1 agent · $5.88", "5 min · 2 agents · $2.29", "11 min · not measured", "3 min · not measured"]);
  const w = run({ events: [ev("10:00 [pr] foreman: waiting on review"), ev("12:00 [pr] user: approved")] });
  assert.deepEqual(w.chart.bars.map((b) => [b.lane, b.label]), [["waiting", "2 h"]]);
});

test("AC10: Waiting on owner stretches", () => {
  const r = run({ events: [ev("10:00 [pr] foreman: PR opened; waiting on the owner's review"), ev("12:00 [pr] user: approved")] });
  assert.deepEqual(r.chart.bars.filter((b) => b.lane === "waiting").map((b) => [b.start, b.end]), [[at("10:00"), at("12:00")]]);
  const approved = run({ events: [ev("10:00 [pr] foreman: PR opened"), ev("11:00 [pr] foreman: approved by the owner"), ev("12:00 [pr] foreman: approved by owner")] });
  assert.deepEqual(approved.chart.bars.map((b) => b.lane), ["waiting"]);
  const status = run({ events: [ev("10:00 [build] foreman: status: AC37 waiting to pass"), ev("11:00 [build] builder: tests green")] });
  assert.deepEqual(status.chart.bars.map((b) => b.lane), ["build"]);
});

test("AC11: a wait under 2 minutes folds; exactly 2 minutes stays", () => {
  const lines = (m) => [ev("09:00 [build] builder: start"), ev("10:00 [build] builder: red"), ev("10:30 [build] foreman: waiting on Q2"), ev(`10:3${m} [build] user: answered`), ev("11:00 [build] builder: green")];
  const short = run({ events: lines(1) });
  assert.deepEqual(short.chart.bars.map((b) => [b.lane, b.start, b.end]), [["build", at("09:00"), at("11:00")]]);
  assert.ok(short.chart.bars[0].events.some((e) => e.what === "answered"));
  assert.deepEqual(run({ events: lines(2) }).chart.bars.sort((x, y) => x.start - y.start).map((b) => b.lane), ["build", "waiting", "build"]);
  const steps = run({ analytics: analytics([step("build", "09:00", 120)]), events: lines(1) });
  assert.deepEqual(steps.chart.bars.map((b) => b.lane), ["build"]);
  assert.equal(steps.chart.bars[0].events.length + steps.chart.bars[0].more, 5);
});

test("AC12: an Apply bar between two events, the later tagged apply and not by the user", () => {
  const r = run({ events: [ev("09:00 [pr] foreman: merged"), ev("09:30 [apply] foreman: apply ran")] });
  assert.deepEqual(r.chart.bars.map((b) => [b.lane, b.start, b.end]), [["apply", at("09:00"), at("09:30")]]);
  assert.ok(!lanes(run({ events: [ev("09:00 [pr] foreman: merged"), ev("09:30 [pr] foreman: done")] })).includes("Apply"));
});

test("AC13: fallback from tagged lines; consecutive stretches of one lane join", () => {
  const events = ["09:00 [spec] spec: a", "09:10 [enrich] enrich: b", "09:20 [build] builder: c", "09:25 [build] builder: c2", "09:30 [trial] trial: d", "09:40 [build] builder: e", "09:50 [pr] foreman: f"].map(ev);
  const r = run({ analytics: NONE, events });
  assert.deepEqual(r.chart.bars.map((b) => [b.lane, b.start, b.end]), [
    ["enrich", at("09:00"), at("09:10")],
    ["build", at("09:10"), at("09:25")],
    ["trial", at("09:25"), at("09:30")],
    ["build", at("09:30"), at("09:40")],
    ["pr", at("09:40"), at("09:50")],
  ]);
});

test("AC14: fallback from older lines by actor; others join the stretch before; a tag wins", () => {
  const older = ["09:00 foreman: intake", "09:05 router: models", "09:10 enrich: pass", "09:20 builder: red", "09:25 gate: pass", "09:30 trial: verdict", "09:40 foreman: next", "09:50 research: note"].map(old);
  const r = run({ older });
  assert.deepEqual(r.chart.bars.map((b) => [b.lane, b.start, b.end]), [
    ["spec", at("09:00"), at("09:05")],
    ["enrich", at("09:05"), at("09:10")],
    ["build", at("09:10"), at("09:25")],
    ["trial", at("09:25"), at("09:40")],
    ["spec", at("09:40"), at("09:50")],
  ]);
  const both = run({ events: [ev("09:00 [pr] builder: x"), ev("09:10 [pr] builder: y")] });
  assert.deepEqual(both.chart.bars.map((b) => b.lane), ["pr"]);
  assert.deepEqual(run({ older: [old("09:00 trial: a"), old("09:10 foreman: b")] }).chart.bars.map((b) => b.lane), ["spec"], "no stretch before: Spec");
});

test("AC15: fewer than two events and no steps, no chart; the raw events still show", () => {
  const r = run({ events: [ev("09:00 [spec] spec: only")] });
  assert.equal(r.chart, null);
  assert.equal(r.days[0].rows.length, 1);
  assert.equal(run({}).chart, null);
});

test("AC19: ticks on whole hours, longer steps over 12 hours, the date at midnight", () => {
  const t = (from, to) => run({ events: [ev(from), ev(to)] }).chart.ticks.map((x) => x.label);
  assert.deepEqual(t("09:30 [build] builder: a", "12:30 [build] builder: b"), ["10:00", "11:00", "12:00"]);
  assert.deepEqual(t("09:30 [build] builder: a", "2026-12-07 05:30 [build] builder: b"), ["10:00", "12:00", "14:00", "16:00", "18:00", "20:00", "22:00", "12-07 00:00", "02:00", "04:00"]);
  assert.deepEqual(t("09:30 [build] builder: a", "2026-12-07 15:30 [build] builder: b"), ["12:00", "15:00", "18:00", "21:00", "12-07 00:00", "03:00", "06:00", "09:00", "12:00", "15:00"]);
  const twelve = t("09:00 [build] builder: a", "21:00 [build] builder: b");
  assert.equal(twelve.length, 13, "12 hours or less keeps hourly ticks");
});

test("AC20: an active job's last stage bar runs to now", () => {
  const now = at("10:30");
  const r = run({ analytics: analytics([step("spec", "09:00", 10), step("build", "09:10", 3)]), active: true, now });
  const last = r.chart.bars.at(-1);
  assert.deepEqual([last.end, last.running, r.chart.bars[0].running], [now, true, false]);
  assert.match(last.label, /^1 h 20 min · /);
  assert.equal(r.rows[1].run, "1 h 20 min");
  const done = run({ analytics: analytics([step("spec", "09:00", 10), step("build", "09:10", 3)]), active: false, now });
  assert.ok(done.chart.bars.every((b) => !b.running));
  const fb = run({ events: [ev("09:00 [spec] spec: a"), ev("09:10 [build] builder: b")], active: true, now });
  assert.deepEqual([fb.chart.bars.at(-1).end, fb.chart.bars.at(-1).running], [now, true]);
});

test("AC21: an active job whose last line waits on the owner has a wait bar to now", () => {
  const now = at("12:00");
  const events = [ev("09:00 [build] builder: a"), ev("10:00 [build] foreman: waiting for /factory approve 406")];
  for (const analytics_ of [null, analytics([step("build", "09:00", 60)])]) {
    const r = run({ analytics: analytics_, events, active: true, now });
    assert.deepEqual(r.chart.bars.filter((b) => b.lane === "waiting").map((b) => [b.start, b.end]), [[at("10:00"), now]]);
  }
});

test("AC24: each bar carries its lane name, span, duration, six events, the rest counted, and its agents", () => {
  const rows = [
    { id: "a", parent: null, name: "factory-builder", model: "opus", tokens: tok(2000), cost_usd: 0.5 },
    { id: "b", parent: "a", name: null, model: null, tokens: null, cost_usd: null },
  ];
  const events = ["09:05 [spec] spec: s", "10:00 [build] builder: 1", "10:01 [build] builder: 2", "10:02 [build] builder: 3", "10:03 [build] builder: 4", "10:04 [build] builder: 5", "10:05 [build] builder: 6", "10:06 [build] builder: 7", "10:07 [build] gate: 8"].map(ev);
  const r = run({ analytics: analytics([step("spec", "09:00", 60), step("build", "10:00", 10, { agent_rows: rows })]), events });
  const b = r.chart.bars[1];
  assert.deepEqual([b.name, b.span, b.duration, b.more], ["Build", "10:00 to 10:10", "10 min", 2]);
  assert.deepEqual(b.events[0], { time: "10:00", actor: "builder", what: "1" });
  assert.equal(b.events.length, 6);
  assert.deepEqual(b.agents, [
    { name: "factory-builder", model: "opus", tokens: "2k", cost: "$0.50" },
    { name: "unnamed", model: NM, tokens: NM, cost: NM },
  ]);
  // A step starting mid-minute (10:00:30) still owns the line written at 10:00.
  const mid = run({ analytics: analytics([step("spec", "09:00", 60), { ...step("build", "10:00", 10), start: `${D}T10:00:30` }]), events });
  assert.equal(mid.chart.bars[1].events[0].what, "1");
  assert.deepEqual(r.chart.bars[0].events.map((e) => e.what), ["s"]);
});

test("AC25: the last PR/Merge bar carries the foreman, and no other bar", () => {
  const steps = [step("pr", "09:00", 5), step("build", "09:05", 5), step("pr", "09:10", 5)];
  const r = run({ analytics: analytics(steps) });
  assert.deepEqual(r.chart.bars.map((b) => b.foreman), [null, null, { name: "Foreman", model: "opus", tokens: "500", cost: "$1.21" }]);
  const none = run({ analytics: analytics(steps, { foreman: null }) });
  assert.deepEqual(none.chart.bars.at(-1).foreman, { name: "Foreman", model: NM, tokens: NM, cost: NM });
});

test("AC28: one stop marker per stopped run, gate failure and used-up rounds", () => {
  const events = ["09:00 [build] builder: start", "09:10 [apply] foreman: apply Stopped on a network TIMEOUT", "09:20 [build] gate: gate fail: clippy", "09:30 [build] builder: Gate failed: tests", "09:40 [trial] trial: rounds exhausted", "09:45 [trial] foreman: waiting: rounds-exhausted", "09:50 [pr] foreman: end"].map(ev);
  const r = run({ events });
  assert.deepEqual(r.chart.markers.map((m) => [m.kind, m.time]), [["stopped", "09:10"], ["gate", "09:20"], ["gate", "09:30"], ["rounds", "09:40"], ["rounds", "09:45"]]);
  assert.equal(r.chart.markers[0].what, "apply Stopped on a network TIMEOUT");
  assert.equal(r.chart.markers[0].t, at("09:10"));
});

test("AC29: lines that look close give no marker", () => {
  const events = ["09:00 [spec] foreman: spec passed; stopped before build at the user's request", "09:10 [build] builder: gate pass", "09:20 [pr] foreman: main passed the gate at d9852c9", "09:30 [build] builder: stopped on a timeout"].map(ev);
  assert.deepEqual(run({ events }).chart.markers, []);
});

test("AC31: one table row per stage bar, in order, named with the round", () => {
  const r = run({ analytics: analytics(SIX), events: [ev("09:00 [spec] foreman: waiting on Q1"), ev("09:30 [spec] user: a")] });
  assert.deepEqual(r.rows.map((x) => x.step), ["Spec", "Enrich", "Build r1", "Trial r1", "Build r2", "PR/Merge", "Foreman"]);
  assert.deepEqual(Object.keys(r.rows[0]).sort(), ["agents", "cost", "lane", "lines", "run", "share", "step", "tokens"]);
});

test("AC32: an unmeasured step's row has its run time and not measured; every fallback row is one", () => {
  const r = run({ analytics: analytics([step("build", "09:00", 16, { agents: null, tokens: null, cost_usd: null })]) });
  assert.deepEqual([r.rows[0].run, r.rows[0].agents, r.rows[0].tokens, r.rows[0].cost], ["16 min", NM, NM, NM]);
  const fb = run({ events: [ev("09:00 [spec] spec: a"), ev("09:10 [build] builder: b"), ev("09:30 [pr] foreman: c")] });
  assert.deepEqual(fb.rows.slice(0, -1).map((x) => [x.step, x.run, x.agents, x.tokens, x.cost]), [["Build", "10 min", NM, NM, NM], ["PR/Merge", "20 min", NM, NM, NM]]);
});

test("AC33: the inline bar's share is against the largest total, the foreman's included", () => {
  const r = run({ analytics: analytics([step("spec", "09:00", 5, { tokens: tok(1000) }), step("build", "09:05", 5, { tokens: null })], { foreman: { model: "opus", tokens: tok(4000), cost_usd: 1 } }) });
  assert.deepEqual(r.rows.map((x) => x.share), [0.25, null, 1]);
});

test("AC34: a row opens to one line per agent, in order", () => {
  const rows = [
    { id: "a", parent: null, name: "b", model: "sonnet", tokens: tok(840), cost_usd: 0.81 },
    { id: "c", parent: null, name: null, model: null, tokens: null, cost_usd: null },
  ];
  const r = run({ analytics: analytics([step("build", "09:00", 5, { agent_rows: rows })]) });
  assert.deepEqual(r.rows[0].lines, [
    { name: "b", model: "sonnet", tokens: "840", cost: "$0.81" },
    { name: "unnamed", model: NM, tokens: NM, cost: NM },
  ]);
});

test("AC35: the foreman's row is last, with model, tokens and cost and no run time", () => {
  const r = run({ analytics: analytics(SIX) });
  const f = r.rows.at(-1);
  assert.deepEqual([f.step, f.run, f.agents, f.tokens, f.cost, f.lines], ["Foreman", "", "", "500", "$1.21", [{ name: "Foreman", model: "opus", tokens: "500", cost: "$1.21" }]]);
  const none = run({ analytics: analytics(SIX, { foreman: null }) }).rows.at(-1);
  assert.deepEqual([none.tokens, none.cost], [NM, NM]);
});

test("AC37: raw events by day, newest day first, oldest event first inside a day", () => {
  const r = run({ events: [ev("2026-12-05 09:00 [spec] spec: a"), ev("2026-12-05 10:00 [spec] spec: b"), ev("09:00 [build] builder: c"), ev("09:30 [build] builder: d")] });
  assert.deepEqual(r.days.map((d) => [d.date, d.rows.map((x) => x.what)]), [["2026-12-06", ["c", "d"]], ["2026-12-05", ["a", "b"]]]);
});

test("AC38: each row has time, time since the event before it across days, actor and text", () => {
  const r = run({ events: [ev("2026-12-05 23:50 [spec] spec: a"), ev("00:02 [spec] router: b"), ev("01:07 [enrich] enrich: c")] });
  assert.deepEqual(r.days[0].rows.map((x) => [x.time, x.since, x.actor, x.what]), [["00:02", "+12 min", "router", "b"], ["01:07", "+1 h 5 min", "enrich", "c"]]);
  assert.equal(r.days[1].rows[0].since, "");
});

test("AC39: a gap of 30 minutes or more is a long gap; 29 is not", () => {
  const r = run({ events: [ev("09:00 [spec] spec: a"), ev("09:29 [spec] spec: b"), ev("09:59 [spec] spec: c")] });
  assert.deepEqual(r.days[0].rows.map((x) => x.long), [false, false, true]);
});

test("Formats: durations and tokens", () => {
  assert.deepEqual([30000, 36 * 60000, 150 * 60000, 180 * 60000, 3599000].map(duration), ["<1 min", "36 min", "2 h 30 min", "3 h", "1 h"]);
  assert.deepEqual([840, 212000, 999600, 1234567, null].map(tokens), ["840", "212k", "1.00M", "1.23M", NM]);
});

test("#522: proof steps and prover events go to the Proof lane, between Enrich and Build", () => {
  const events = ["09:00 [spec] spec: a", "09:10 [enrich] enrich: b", "09:20 [proof] prover: c", "09:30 [build] builder: d"].map((l) => ev(`2026-12-05 ${l}`));
  assert.deepEqual(lanes(run({ analytics: analytics([step("spec", "09:00", 10), step("enrich", "09:10", 10), step("proof", "09:20", 10), step("build", "09:30", 10, { round: 1 })]), events })).slice(0, 4), ["Spec", "Enrich", "Proof", "Build"]);
});

test("#523: tests steps and test-writer events go to the Tests lane, between Proof and Build", () => {
  const events = ["09:00 [proof] prover: a", "09:10 [tests] test-writer: b", "09:20 [build] builder: c"].map((l) => ev(`2026-12-05 ${l}`));
  assert.deepEqual(lanes(run({ analytics: analytics([step("proof", "09:00", 10), step("tests", "09:10", 10), step("build", "09:20", 10, { round: 1 })]), events })).slice(0, 3), ["Proof", "Tests", "Build"]);
});
