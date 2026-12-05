// The Timeline tab's Gantt lanes (#398 prototype, picked: Gantt lanes; #406). Plain TypeScript that Node runs by
// stripping its types, so list.test.mjs tests this copy.

export const PHASES = ["Spec", "Enrich", "Build", "Trial", "Waiting on owner", "Apply", "Foreman"] as const;
export type Phase = (typeof PHASES)[number];
type Ev = { time: string; stage?: string; actor: string; what: string };
export type Stretch = { phase: Phase; from: number; to: number; events: Ev[] };

const BY_STAGE: Record<string, Phase> = { spec: "Spec", enrich: "Enrich", build: "Build", trial: "Trial", review: "Trial", apply: "Apply" };
const BY_ACTOR: Record<string, Phase> = { router: "Spec", spec: "Spec", research: "Spec", enrich: "Enrich", builder: "Build", gate: "Build", trial: "Trial" };

/** The phase an event line closes: the owner's own lines first, then its `[<stage>]` tag, then (older lines) its actor. */
export function phaseOf(e: Ev): Phase {
  if (e.actor === "user" || /approved by owner/.test(e.what)) return "Waiting on owner";
  if (e.stage) return BY_STAGE[e.stage] ?? "Foreman";
  if (/apply/.test(e.what) && e.actor === "foreman") return "Apply";
  return BY_ACTOR[e.actor] ?? "Foreman";
}

/** Tokens and cost of every request made inside a stretch, from per-minute buckets `[minute ms, tokens, cost]`; null when none. */
export function spend(s: { from: number; to: number }, byMinute: [number, number | null, number | null][]) {
  const inside = byMinute.filter(([m]) => m >= s.from && m < s.to);
  const total = (i: 1 | 2) => (inside.some((b) => b[i] !== null) ? inside.reduce((n, b) => n + (b[i] ?? 0), 0) : null);
  return { tokens: total(1), cost_usd: total(2) };
}

/** `YYYY-MM-DD HH:MM`, local time, as ms. */
export const ms = (time: string) => Date.parse(time.replace(" ", "T"));

/** A foreman line that reports a run stopped by a failure, marked "⚠ stop" on the axis. */
export const isStop = (e: Ev) => e.actor === "foreman" && /\bstopped\b.*\b(timeout|timed out|fail|error|crash)/i.test(e.what);

/**
 * The time between two events belongs to the phase of the later one. Neighbours of one phase merge, and an owner or
 * foreman stretch under 2 minutes folds into the stretch before it, so quick answers and hand-offs add no noise.
 */
export function stretches(events: Ev[]): Stretch[] {
  const ev = [...events].sort((a, b) => ms(a.time) - ms(b.time));
  const out: Stretch[] = [];
  for (let i = 1; i < ev.length; i++) {
    const s: Stretch = { phase: phaseOf(ev[i]), from: ms(ev[i - 1].time), to: ms(ev[i].time), events: [ev[i]] };
    const p = out.at(-1);
    if (p && (p.phase === s.phase || (s.to - s.from < 120_000 && (s.phase === "Waiting on owner" || s.phase === "Foreman")))) {
      p.to = s.to;
      p.events.push(ev[i]);
    } else out.push(s);
  }
  return out;
}
