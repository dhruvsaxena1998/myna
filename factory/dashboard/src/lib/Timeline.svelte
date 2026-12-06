<!-- The job sheet's Timeline tab (#406): headline numbers, the Gantt chart, the per-step table and the raw events per day. It only places what timeline() in timeline.ts returns. -->
<script lang="ts">
  import { api, type Analytics, type Job, type PackTab } from "./api";
  import { NM, timeline, type Bar, type Chart, type Marker } from "./timeline";

  let { job, tab, version }: { job: Job; tab: PackTab; version: number } = $props();

  let analytics = $state<Analytics | null>(null);
  let error = $state("");
  let now = $state(Date.now());
  let shownJob: Job["id"] | null = null;
  let request = 0; // only the newest request's answer is used
  const active = $derived(job.stage !== "done" && job.stage !== "abandoned");

  function load(id: Job["id"]) {
    const n = ++request;
    api.analytics(id).then(
      (r) => {
        if (n !== request) return;
        analytics = r;
        error = "";
        now = Date.now();
      },
      (e) => {
        if (n !== request) return;
        error = String(e.message ?? e); // the last analytics stay shown
        now = Date.now();
      },
    );
  }

  // Load when the job changes and each time the server reports a file change.
  $effect(() => {
    const id = job.id;
    void version;
    if (id !== shownJob) {
      shownJob = id;
      analytics = null;
      error = "";
    }
    load(id);
  });
  // And every 30 s while the job is active (Q16); the cleanup stops it on close, on another job, and once it ends.
  $effect(() => {
    if (!active) return;
    const id = job.id;
    const timer = setInterval(() => load(id), 30_000);
    return () => clearInterval(timer);
  });

  const m = $derived(timeline({ events: tab.events ?? [], older: tab.older ?? [], analytics, active, now }));

  // Chart geometry, in viewBox units: lane names in the left 130, 26 per lane, 34 for the axis, room on the right for "running".
  const W = 1000;
  const L = 130;
  const R = 940;
  const TOP = 30; // two rows of marker words above the lanes
  const H = 26;
  const CH = 6.2; // estimated width of one character
  const x = (c: Chart, t: number) => L + ((t - c.from) / Math.max(1, c.to - c.from)) * (R - L);
  const row = (c: Chart, lane: string) => TOP + c.lanes.findIndex((l) => l.key === lane) * H;

  /** Where a bar's label goes: inside when it fits, else after the bar when the room up to the next bar of its lane fits, else nowhere. */
  function place(c: Chart, b: Bar) {
    const x1 = x(c, b.start);
    const x2 = Math.max(x1 + 3, x(c, b.end));
    const run = b.running ? "running".length * CH + 8 : 0;
    const need = b.label.length * CH + 8;
    const next = Math.min(R + 50, ...c.bars.filter((o) => o.lane === b.lane && o.start >= b.end && o !== b).map((o) => x(c, o.start)));
    const label = x2 - x1 - run >= need ? { x: x1 + 4, inside: true } : !b.running && next - x2 >= need ? { x: x2 + 4, inside: false } : null;
    const running = b.running ? (W - x2 >= run ? { x: x2 + 4, inside: false } : { x: x2 - run + 4, inside: true }) : null;
    return { x1, w: x2 - x1, label, running };
  }

  const GLYPH: Record<Marker["kind"], string> = { stopped: "⚠ stop", gate: "✕ gate", rounds: "■ rounds" };
  const WORD: Record<Marker["kind"], string> = { stopped: "stop", gate: "gate", rounds: "rounds" };
  /** The text row of each marker's word: the first row, or the second when the word before it is still in the way. */
  function wordRows(c: Chart) {
    const ends = [-Infinity, -Infinity];
    return c.markers.map((mk) => {
      const mx = x(c, mk.t);
      const r = mx >= ends[0] ? 0 : mx >= ends[1] ? 1 : ends[0] <= ends[1] ? 0 : 1;
      ends[r] = mx + 3 + GLYPH[mk.kind].length * 6 + 4;
      return r;
    });
  }

  // The hover panel: one element in the chart's wrapper, set by pointer and focus, cleared by leave, blur and Escape.
  let wrap = $state<HTMLElement | null>(null);
  let hover = $state<{ bar?: Bar; marker?: Marker; left: number; top: number } | null>(null);
  const PANEL = 340;
  function at(e: PointerEvent, item: { bar?: Bar; marker?: Marker }) {
    const r = wrap!.getBoundingClientRect();
    hover = { ...item, left: Math.max(0, Math.min(r.width - PANEL, e.clientX - r.left + 14)), top: e.clientY - r.top + 14 };
  }
  function under(e: FocusEvent, item: { bar?: Bar; marker?: Marker }) {
    const r = wrap!.getBoundingClientRect();
    const t = (e.currentTarget as Element).getBoundingClientRect();
    hover = { ...item, left: Math.max(0, Math.min(r.width - PANEL, t.left - r.left)), top: t.bottom - r.top + 6 };
  }
  const esc = (e: KeyboardEvent) => e.key === "Escape" && (hover = null);
  const muted = (v: string) => (v === NM ? "text-muted-foreground" : "");
  const GRID = "grid grid-cols-[150px_90px_100px_90px_minmax(80px,1fr)_100px] items-center gap-3";
</script>

<div class="space-y-9 px-9 pt-7 pb-16">
  {#if error}<p class="text-sm text-destructive" role="status" aria-live="polite">Couldn't load usage ({error}).</p>{/if}

  <div class="flex flex-wrap gap-x-10 gap-y-4">
    {#each m.headline as h (h.label)}
      <div>
        <div class="leading-tight tabular-nums {h.value === NM ? 'pb-1 pt-1.5 text-[15px] text-muted-foreground' : 'text-[22px] font-semibold'}">{h.value}</div>
        <div class="text-[12px] text-muted-foreground">{h.label}</div>
      </div>
    {/each}
  </div>

  {#if !m.chart}
    <p class="text-[13px] text-muted-foreground">Not enough events to draw a chart.</p>
  {:else}
    {@const c = m.chart}
    {@const bottom = TOP + c.lanes.length * H}
    {@const rows = wordRows(c)}
    <div class="relative" bind:this={wrap}>
      <div class="overflow-x-auto">
        <svg viewBox="0 0 {W} {bottom + 34}" class="block h-auto w-full min-w-[720px]" role="group" aria-label="Where the time went">
          {#each c.ticks as t (t.t)}
            <line x1={x(c, t.t)} x2={x(c, t.t)} y1={TOP} y2={bottom} stroke="var(--border)" />
            <text x={x(c, t.t)} y={bottom + 16} text-anchor="middle" font-size="11" fill="var(--muted-foreground)">{t.label}</text>
          {/each}
          {#each c.lanes as lane, i (lane.key)}
            <text x={L - 8} y={TOP + i * H + 17} text-anchor="end" font-size="12" fill="var(--foreground)">{lane.name}</text>
          {/each}
          {#each c.bars as b, i (i)}
            {@const p = place(c, b)}
            {@const y = row(c, b.lane)}
            <!-- Focus opens the hover panel (AC27), so a bar or marker that is only an image still takes focus. -->
            <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
            <rect
              x={p.x1}
              y={y + 5}
              width={p.w}
              height={H - 10}
              rx="4"
              fill="var(--lane-{b.lane})"
              class="outline-none hover:stroke-foreground focus-visible:stroke-foreground"
              stroke-width="1.5"
              tabindex="0"
              role="img"
              aria-label="{b.name}, {b.span}, {b.label}"
              onpointerenter={(e) => at(e, { bar: b })}
              onpointermove={(e) => at(e, { bar: b })}
              onpointerleave={() => (hover = null)}
              onfocus={(e) => under(e, { bar: b })}
              onblur={() => (hover = null)}
              onkeydown={esc}
            />
            {#if p.label}
              <text x={p.label.x} y={y + 17} font-size="11" pointer-events="none" fill={p.label.inside ? `var(--lane-${b.lane}-ink)` : "var(--foreground)"}>{b.label}</text>
            {/if}
            {#if p.running}
              <text x={p.running.x} y={y + 17} font-size="11" font-weight="600" pointer-events="none" fill={p.running.inside ? `var(--lane-${b.lane}-ink)` : "var(--foreground)"}>running</text>
            {/if}
          {/each}
          {#each c.markers as mk, i (i)}
            {@const mx = x(c, mk.t)}
            <!-- Focus opens the hover panel (AC27), so a bar or marker that is only an image still takes focus. -->
            <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
            <g
              tabindex="0"
              role="img"
              aria-label="{WORD[mk.kind]} at {mk.time}: {mk.what}"
              class="group outline-none"
              onpointerenter={(e) => at(e, { marker: mk })}
              onpointermove={(e) => at(e, { marker: mk })}
              onpointerleave={() => (hover = null)}
              onfocus={(e) => under(e, { marker: mk })}
              onblur={() => (hover = null)}
              onkeydown={esc}
            >
              <!-- Only the word and the stub above the lanes take the pointer, so the bars keep their hover across their full width (trial 1, C1). -->
              <line x1={mx} x2={mx} y1={TOP - 4} y2={bottom} stroke="var(--destructive)" stroke-width="1.5" stroke-dasharray="3 3" pointer-events="none" class="group-focus-visible:stroke-foreground" />
              <line x1={mx} x2={mx} y1={TOP - 4} y2={TOP} stroke="transparent" stroke-width="8" />
              <text x={mx + 3} y={11 + rows[i] * 13} font-size="10" fill="var(--destructive)" class="group-focus-visible:fill-foreground group-focus-visible:font-semibold">{GLYPH[mk.kind]}</text>
            </g>
          {/each}
        </svg>
      </div>
      {#if hover}
        <div class="pointer-events-none absolute z-20 w-[340px] rounded-lg border bg-popover p-3 text-[12px] text-popover-foreground shadow-lg" style="left: {hover.left}px; top: {hover.top}px;">
          {#if hover.bar}
            {@const b = hover.bar}
            <div><b>{b.name}</b> · {b.span} · {b.duration}{#if b.running} · running{/if}</div>
            {#each b.events as e, i (i)}
              <div class="mt-1 text-muted-foreground">{e.time} {e.actor}: {e.what}</div>
            {/each}
            {#if b.more}<div class="mt-1 text-muted-foreground">+{b.more} more</div>{/if}
            {#each [...b.agents, ...(b.foreman ? [b.foreman] : [])] as a, i (i)}
              <div class="mt-1 {i === 0 ? 'border-t pt-1.5' : ''}">{a.name} · <span class={muted(a.model)}>{a.model}</span> · <span class={muted(a.tokens)}>{a.tokens}</span> tokens · <span class={muted(a.cost)}>{a.cost}</span></div>
            {/each}
          {:else if hover.marker}
            {@const mk = hover.marker}
            <div><b class="text-destructive">{WORD[mk.kind]}</b> · {mk.time}</div>
            <div class="mt-1 text-muted-foreground">{mk.what}</div>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  <div class="text-[13px]">
    <div class="{GRID} border-b pb-1.5 text-[12px] text-muted-foreground">
      <span>Step</span><span>Run time</span><span>Agents</span><span>Tokens</span><span></span><span>Cost</span>
    </div>
    {#each m.rows as r, i (i)}
      {#snippet cells(open: boolean)}
        <span class="relative font-medium">
          <!-- The house chevron (app.css, .md details), left of the name so names stay aligned (trial 1, C3). -->
          {#if open}<span data-chevron class="absolute top-1/2 -left-3.5 -mt-1 size-1.5 -rotate-45 border-r-[1.5px] border-b-[1.5px] border-muted-foreground/60 transition-transform group-open:rotate-45"></span>{/if}
          {r.step}
        </span>
        <span class="tabular-nums">{r.run}</span>
        <span class={muted(r.agents)}>{r.agents}</span>
        <span class="tabular-nums {muted(r.tokens)}">{r.tokens}</span>
        <span class="h-2">{#if r.share !== null}<span class="block h-2 rounded-sm" style="width: {r.share * 100}%; background: {r.lane === 'foreman' ? 'var(--muted-foreground)' : `var(--lane-${r.lane})`};"></span>{/if}</span>
        <span class="tabular-nums {muted(r.cost)}">{r.cost}</span>
      {/snippet}
      {#if r.lines.length}
        <details class="group border-b">
          <summary class="{GRID} cursor-pointer py-1.5">{@render cells(true)}</summary>
          {#each r.lines as a, j (j)}
            <div class="{GRID} pb-1.5 text-[12.5px]">
              <span class="pl-4">{a.name}</span>
              <span class="col-span-2 truncate {muted(a.model)}">{a.model}</span>
              <span class="tabular-nums {muted(a.tokens)}">{a.tokens}</span>
              <span></span>
              <span class="tabular-nums {muted(a.cost)}">{a.cost}</span>
            </div>
          {/each}
        </details>
      {:else}
        <div class="{GRID} border-b py-1.5">{@render cells(false)}</div>
      {/if}
    {/each}
  </div>

  <div class="space-y-6">
    {#if tab.note}<p class="text-[13px] text-muted-foreground">{tab.note}</p>{/if}
    {#each m.days as d (d.date)}
      <table class="w-full border-collapse text-[12.5px]">
        <caption class="pb-1.5 text-left text-[13px] font-semibold">{d.date}</caption>
        <thead>
          <tr class="border-b text-left text-[12px] text-muted-foreground">
            <th class="w-16 py-1 pr-3 font-normal">Time</th>
            <th class="w-28 py-1 pr-3 font-normal">Since</th>
            <th class="w-24 py-1 pr-3 font-normal">Actor</th>
            <th class="py-1 font-normal">Event</th>
          </tr>
        </thead>
        <tbody>
          {#each d.rows as e, i (i)}
            <tr class="border-b align-top">
              <td class="py-1 pr-3 font-mono text-muted-foreground">{e.time}</td>
              <td class="py-1 pr-3 whitespace-nowrap">
                {#if e.long}<span class="chip chip-amber font-semibold">▲ {e.since}</span>{:else}<span class="text-muted-foreground">{e.since}</span>{/if}
              </td>
              <td class="py-1 pr-3 font-medium">{e.actor}</td>
              <td class="py-1">{e.what}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/each}
  </div>
</div>
