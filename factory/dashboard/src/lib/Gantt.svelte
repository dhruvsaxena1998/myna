<script lang="ts">
  // The Timeline tab's chart: one lane per phase on a time axis (#398 prototype, Gantt lanes; #406). Logic: timeline.ts.
  import type { PackTab } from "./api";
  import { PHASES, isStop, ms, spend, stretches, type Stretch } from "./timeline";

  let { events, byMinute }: { events: NonNullable<PackTab["events"]>; byMinute?: [number, number | null, number | null][] } = $props();

  const W = 1000, L = 130, H = 26;
  const segs = $derived(stretches(events));
  const t0 = $derived(Math.min(...events.map((e) => ms(e.time))));
  const t1 = $derived(Math.max(...events.map((e) => ms(e.time))));
  const lanes = $derived(PHASES.filter((p) => segs.some((s) => s.phase === p)));
  const x = (t: number) => L + ((t - t0) / (t1 - t0 || 1)) * (W - L - 10);
  // Hourly ticks; a long job takes every n-th hour so the labels don't run into each other.
  const ticks = $derived.by(() => {
    const step = Math.max(1, Math.ceil((t1 - t0) / 3.6e6 / 14)) * 3.6e6;
    const first = new Date(t0);
    first.setMinutes(0, 0, 0);
    const out: number[] = [];
    for (let t = first.getTime() + (first.getTime() < t0 ? 3.6e6 : 0); t <= t1; t += step) out.push(t);
    return out;
  });
  const stops = $derived(events.filter(isStop));

  const hm = (t: number) => new Date(t).toTimeString().slice(0, 5);
  const dur = (m: number) => (m >= 60 ? `${Math.floor(m / 60)} h ${Math.round(m % 60)} min` : `${Math.round(m)} min`);
  const color = (p: string) => `var(--s${PHASES.indexOf(p as Stretch["phase"]) + 1})`;

  let tip = $state<{ x: number; y: number; title: string; lines: string[] } | null>(null);
  const k = (n: number) => (n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : `${Math.round(n / 1000)}k`);
  const spent = (s: Stretch) => {
    if (!byMinute) return "";
    const { tokens, cost_usd } = spend(s, byMinute);
    return tokens === null ? " · no usage recorded" : ` · ${k(tokens)} tokens${cost_usd === null ? "" : ` · $${cost_usd.toFixed(2)}`}`;
  };
  const segTip = (s: Stretch) => ({
    title: `${s.phase} · ${hm(s.from)}–${hm(s.to)} · ${dur((s.to - s.from) / 6e4)}${spent(s)}`,
    lines: [...s.events.slice(0, 6).map((e) => `${e.time.slice(11)} ${e.actor}: ${e.what.slice(0, 110)}`), ...(s.events.length > 6 ? [`+${s.events.length - 6} more`] : [])],
  });
  const show = (e: MouseEvent | FocusEvent, t: { title: string; lines: string[] }) => {
    const r = e instanceof MouseEvent ? { x: e.clientX, y: e.clientY } : (e.target as Element).getBoundingClientRect();
    tip = { x: Math.min(r.x + 14, innerWidth - 350), y: r.y + 14, ...t };
  };
</script>

<div class="rounded-lg border bg-card px-5 py-4">
  <div class="mb-2 text-[12px] text-muted-foreground">Where the time went · {dur((t1 - t0) / 6e4)} · hover a bar for its events{byMinute ? ", tokens and cost" : ""}</div>
  <svg viewBox="0 0 {W} {lanes.length * H + 34}" class="block h-auto w-full" role="img" aria-label="Time per phase">
    {#each ticks as t}
      <line x1={x(t)} x2={x(t)} y1="0" y2={lanes.length * H} class="stroke-border" />
      <text x={x(t)} y={lanes.length * H + 16} text-anchor="middle" class="fill-muted-foreground text-[11px]">{hm(t)}</text>
    {/each}
    {#each lanes as p, i}
      <text x={L - 8} y={i * H + 17} text-anchor="end" class="fill-foreground text-[12px]">{p}</text>
      {#each segs.filter((s) => s.phase === p) as s}
        {@const t = segTip(s)}
        <rect
          x={x(s.from)} y={i * H + 5} width={Math.max(3, x(s.to) - x(s.from))} height={H - 10} rx="4" style="fill: {color(p)}"
          role="button" tabindex="0" aria-label="{t.title}" class="outline-none focus:stroke-foreground"
          onmousemove={(e) => show(e, t)} onmouseleave={() => (tip = null)} onfocus={(e) => show(e, t)} onblur={() => (tip = null)}
        />
      {/each}
    {/each}
    {#each stops as e}
      {@const X = x(ms(e.time))}
      {@const t = { title: `⚠ ${e.time.slice(11)}`, lines: [e.what] }}
      <g role="img" aria-label="Stopped run: {e.what}" onmousemove={(ev) => show(ev, t)} onmouseleave={() => (tip = null)}>
        <line x1={X} x2={X} y1="0" y2={lanes.length * H} class="stroke-amber-600 [stroke-dasharray:3_3] dark:stroke-amber-400" />
        <text x={X + 3} y="10" class="fill-amber-600 text-[10px] dark:fill-amber-400">⚠ stop</text>
      </g>
    {/each}
  </svg>
</div>
{#if tip}
  <div class="pointer-events-none fixed z-50 max-w-[330px] rounded-lg border bg-popover px-2.5 py-2 text-[12px] shadow-lg" style="left: {tip.x}px; top: {tip.y}px">
    <b>{tip.title}</b>
    {#each tip.lines as l}<div class="mt-0.5 text-muted-foreground">{l}</div>{/each}
  </div>
{/if}
