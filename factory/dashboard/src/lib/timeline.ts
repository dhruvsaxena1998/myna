// The Timeline tab's model (#406): headline numbers, the Gantt chart, the per-step table and the raw events, from a
// job's events and its analytics. Shared by Timeline.svelte and timeline.test.mjs (Node runs this file by stripping
// its types, so keep it to erasable TypeScript: no enums, no imports other than `import type`).
import type { Analytics, AgentRow, Step } from "./api";

export type Ev = { time: string; stage?: string; actor: string; what: string };
export type Line = { name: string; model: string; tokens: string; cost: string };
export type Lane = { key: string; name: string };
export type Bar = {
  lane: string;
  name: string;
  start: number;
  end: number;
  running: boolean;
  label: string;
  span: string;
  duration: string;
  events: { time: string; actor: string; what: string }[];
  more: number;
  agents: Line[];
  foreman: Line | null;
};
export type Marker = { kind: "stopped" | "gate" | "rounds"; t: number; time: string; what: string };
export type Row = { step: string; lane: string; run: string; agents: string; tokens: string; share: number | null; cost: string; lines: Line[] };
export type Chart = { from: number; to: number; ticks: { t: number; label: string }[]; lanes: Lane[]; bars: Bar[]; markers: Marker[] };
export type Day = { date: string; rows: { time: string; since: string; long: boolean; actor: string; what: string }[] };

export const LANES: Lane[] = [
  { key: "spec", name: "Spec" },
  { key: "enrich", name: "Enrich" },
  { key: "proof", name: "Proof" },
  { key: "tests", name: "Tests" },
  { key: "build", name: "Build" },
  { key: "trial", name: "Trial" },
  { key: "pr", name: "PR/Merge" },
  { key: "waiting", name: "Waiting on owner" },
  { key: "apply", name: "Apply" },
];
const NAME: Record<string, string> = Object.fromEntries(LANES.map((l) => [l.key, l.name]));
const TAG: Record<string, string> = { spec: "spec", enrich: "enrich", proof: "proof", tests: "tests", build: "build", trial: "trial", review: "trial", pr: "pr", apply: "apply" };
const ACTOR: Record<string, string> = { router: "spec", spec: "spec", research: "spec", enrich: "enrich", prover: "proof", "test-writer": "tests", builder: "build", gate: "build", trial: "trial" };
const OTHER = new Set(["waiting", "apply"]); // the lanes that are not stages
const WAIT = /waiting (on|for)\b/i;
const MIN = 60_000;
const FOLD = 2 * MIN;
const LONG = 30 * MIN;

// Formats (design.md, Formats): one function per value, used for every cell.
export const NM = "not measured";
export function duration(ms: number) {
  if (ms < MIN) return "<1 min";
  const m = Math.round(ms / MIN);
  if (m < 60) return `${m} min`;
  return m % 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m / 60} h`;
}
export const since = (ms: number) => `+${duration(ms)}`;
export const cost = (usd: number | null | undefined) => (usd == null ? NM : `$${usd.toFixed(2)}`);
export function tokens(n: number | null | undefined) {
  if (n == null) return NM;
  if (n < 1000) return String(n);
  return n < 999_500 ? `${Math.round(n / 1000)}k` : `${(n / 1e6).toFixed(2)}M`; // 999.5k would round to "1000k"
}
export const agents = (n: number | null | undefined) => (n == null ? NM : `${n} agent${n === 1 ? "" : "s"}`);
const pad = (n: number) => String(n).padStart(2, "0");
export const hhmm = (t: number) => `${pad(new Date(t).getHours())}:${pad(new Date(t).getMinutes())}`;
const mmdd = (t: number) => `${pad(new Date(t).getMonth() + 1)}-${pad(new Date(t).getDate())}`;
const day = (t: number) => `${new Date(t).getFullYear()}-${mmdd(t)}`;
export const span = (a: number, b: number) => `${hhmm(a)} to ${day(a) === day(b) ? "" : `${mmdd(b)} `}${hhmm(b)}`;

/** A time with no offset is local time, as server.mjs reads `steps`. */
const parse = (time: string) => Date.parse(time.replace(" ", "T"));
const floorMin = (t: number) => Math.floor(t / MIN) * MIN;

type L = Ev & { t: number };
type Stretch = { lane: string; a: number; b: number; ev: L[] };

function laneOf(a: L, b: L, prev: string | undefined) {
  if (b.actor === "user" || /approved by (the )?owner/i.test(b.what) || (a.actor === "foreman" && WAIT.test(a.what))) return "waiting";
  return TAG[b.stage ?? ""] ?? ACTOR[b.actor] ?? prev ?? "spec";
}

function join(list: Stretch[]) {
  const out: Stretch[] = [];
  for (const s of list) {
    const p = out.at(-1);
    if (p && p.lane === s.lane) (p.b = s.b), p.ev.push(...s.ev);
    else out.push(s);
  }
  return out;
}

/** design.md, Stretches from events: the time between consecutive lines, by lane, joined and folded. */
function stretches(lines: L[], active: boolean, now: number) {
  const list: Stretch[] = [];
  let carry: L[] = lines.slice(0, 1); // the first line has no stretch of its own; it opens the first one
  for (let i = 1; i < lines.length; i++) {
    const a = lines[i - 1];
    const b = lines[i];
    if (b.t === a.t) {
      // A stretch of zero length: its line goes to the stretch before it.
      const p = list.at(-1);
      if (p) p.ev.push(b);
      else carry.push(b);
      continue;
    }
    list.push({ lane: laneOf(a, b, list.at(-1)?.lane), a: a.t, b: b.t, ev: [...carry, b] });
    carry = [];
  }
  const folded: Stretch[] = [];
  for (const s of join(list)) {
    const p = folded.at(-1);
    if (p && s.lane === "waiting" && s.b - s.a < FOLD) (p.b = s.b), p.ev.push(...s.ev);
    else folded.push(s);
  }
  const out = join(folded);
  const last = lines.at(-1);
  if (active && last && last.actor === "foreman" && WAIT.test(last.what) && now > last.t) out.push({ lane: "waiting", a: last.t, b: now, ev: [] });
  return out;
}

const line = (r: AgentRow): Line => ({ name: r.name ?? "unnamed", model: r.model ?? NM, tokens: tokens(r.tokens?.total), cost: cost(r.cost_usd) });

function bar(lane: string, start: number, end: number, ev: L[], o: Partial<Bar> = {}): Bar {
  const d = duration(end - start);
  return {
    lane,
    name: NAME[lane],
    start,
    end,
    running: false,
    label: d,
    span: span(start, end),
    duration: d,
    events: ev.slice(0, 6).map((e) => ({ time: hhmm(e.t), actor: e.actor, what: e.what })),
    more: Math.max(0, ev.length - 6),
    agents: [],
    foreman: null,
    ...o,
  };
}

/** design.md, Ticks: whole local hours, a step of 1 h up to 12 h, else the smallest that gives at most 12 ticks. */
function ticks(from: number, to: number) {
  const hours: number[] = [];
  const d = new Date(from);
  d.setMinutes(0, 0, 0);
  if (d.getTime() < from) d.setHours(d.getHours() + 1);
  for (; d.getTime() <= to; d.setHours(d.getHours() + 1)) hours.push(d.getTime());
  const on = (step: number) => hours.filter((t) => new Date(t).getHours() % step === 0);
  const step = to - from <= 12 * 60 * MIN ? 1 : ([2, 3, 6, 12].find((s) => on(s).length <= 12) ?? 24);
  return on(step).map((t) => ({ t, label: hhmm(t) === "00:00" ? `${mmdd(t)} 00:00` : hhmm(t) }));
}

function markerOf(e: L): Marker["kind"] | null {
  if (e.actor === "foreman" && /stopped\b.*\btimeout/i.test(e.what)) return "stopped";
  if (/\bgate fail/i.test(e.what)) return "gate";
  if (/rounds[ -]exhausted/i.test(e.what)) return "rounds";
  return null;
}

/** Everything the Timeline tab shows (design.md, The model). Reads no clock: the caller passes `now`. */
export function timeline(input: { events: Ev[]; older: Ev[]; analytics: Analytics | null; active: boolean; now: number }) {
  const { analytics: a, active, now } = input;
  const events: L[] = input.events.map((e) => ({ ...e, t: parse(e.time) }));
  const steps: Step[] = a?.steps ?? [];
  const f = a?.foreman;
  const foreman: Line = { name: "Foreman", model: f ? (f.model ?? NM) : NM, tokens: tokens(f?.tokens?.total), cost: cost(f?.cost_usd) };
  const stage: Bar[] = [];
  let other: Bar[] = [];
  let rows: Row[];
  let lines: L[]; // the lines the markers come from
  let wall: string;

  if (steps.length) {
    lines = events;
    const known = steps.filter((s) => TAG[s.stage]); // a stage word added after #406 gets no bar and no row
    const owner = (t: number) => Math.max(0, known.findLastIndex((s) => floorMin(parse(s.start)) <= t));
    for (const [i, s] of known.entries()) {
      const start = parse(s.start);
      const running = active && i === known.length - 1;
      const end = running ? now : start + s.run_ms;
      const run = duration(end - start);
      const label = s.agents == null || s.cost_usd == null ? `${run} · ${NM}` : `${run} · ${agents(s.agents)} · ${cost(s.cost_usd)}`;
      stage.push(bar(TAG[s.stage], start, end, events.filter((e) => owner(e.t) === i), { running, label, agents: s.agent_rows.map(line) }));
    }
    rows = known.map((s, i) => ({
      step: NAME[TAG[s.stage]] + (s.round != null && ["build", "trial"].includes(TAG[s.stage]) ? ` r${s.round}` : ""),
      lane: TAG[s.stage],
      run: stage[i].duration,
      agents: agents(s.agents),
      tokens: tokens(s.tokens?.total),
      share: s.tokens?.total ?? null, // the token total; turned into a share below
      cost: cost(s.cost_usd),
      lines: s.agent_rows.map(line),
    }));
    wall = a?.wall_ms != null ? duration(a.wall_ms) : NM;
    if (stage.length) {
      const from = stage[0].start;
      const to = stage.at(-1)!.end;
      other = stretches(events, active, now)
        .filter((s) => OTHER.has(s.lane) && s.b > from && s.a < to)
        .map((s) => bar(s.lane, Math.max(s.a, from), Math.min(s.b, to), s.ev));
    }
  } else {
    // The fallback: tagged and older lines in time order, file order kept inside a minute (sort is stable).
    lines = [...events, ...input.older.map((e) => ({ ...e, t: parse(e.time) }))].sort((x, y) => x.t - y.t);
    const all = stretches(lines, active, now);
    const lastStage = all.findLastIndex((s) => !OTHER.has(s.lane));
    for (const [i, s] of all.entries()) {
      if (OTHER.has(s.lane)) {
        other.push(bar(s.lane, s.a, s.b, s.ev));
        continue;
      }
      const running = active && i === lastStage;
      const end = running ? now : s.b;
      stage.push(bar(s.lane, s.a, end, s.ev, { running, label: `${duration(end - s.a)} · ${NM}` }));
    }
    rows = stage.map((b) => ({ step: b.name, lane: b.lane, run: b.duration, agents: NM, tokens: NM, share: null, cost: NM, lines: [] }));
    wall = lines.length ? duration(lines.at(-1)!.t - lines[0].t) : NM;
  }

  const lastPr = stage.findLastIndex((b) => b.lane === "pr");
  if (lastPr >= 0) stage[lastPr].foreman = foreman;
  rows.push({ step: "Foreman", lane: "foreman", run: "", agents: "", tokens: foreman.tokens, share: f?.tokens?.total ?? null, cost: foreman.cost, lines: [foreman] });
  const max = Math.max(0, ...rows.map((r) => r.share ?? 0));
  for (const r of rows) r.share = r.share == null ? null : max ? r.share / max : 0;

  const bars = [...stage, ...other];
  let chart: Chart | null = null;
  if (bars.length) {
    const from = steps.length ? stage[0].start : lines[0].t;
    const to = steps.length ? stage.at(-1)!.end : Math.max(...bars.map((b) => b.end));
    // A line inside the step's first minute still marks the chart, at its left edge.
    const markers = lines.flatMap((e) => {
      const kind = markerOf(e);
      return kind && e.t + MIN > from && e.t <= to ? [{ kind, t: Math.max(e.t, from), time: hhmm(e.t), what: e.what }] : [];
    });
    chart = { from, to, ticks: ticks(from, to), lanes: LANES.filter((l) => bars.some((b) => b.lane === l.key)), bars, markers };
  }

  // The raw events: tagged lines only (Q12), by day, newest day first, file order inside a day.
  const days: Day[] = [];
  events.forEach((e, i) => {
    const gap = i ? e.t - events[i - 1].t : null;
    const row = { time: hhmm(e.t), since: gap == null ? "" : since(gap), long: gap != null && gap >= LONG, actor: e.actor, what: e.what };
    const d = days.find((x) => x.date === day(e.t));
    if (d) d.rows.push(row);
    else days.push({ date: day(e.t), rows: [row] });
  });
  days.sort((x, y) => y.date.localeCompare(x.date));

  const headline = [
    { label: "Wall time", value: wall },
    { label: "Cost", value: cost(a?.cost_usd) },
    { label: "Tokens", value: tokens(a?.tokens?.total) },
    { label: "Subagents", value: a?.subagents == null ? NM : String(a.subagents) },
    { label: "Foreman cost", value: cost(f?.cost_usd) },
  ];
  return { headline, chart, rows, days };
}
