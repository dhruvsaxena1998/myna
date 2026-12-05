<script lang="ts">
  // Under the Timeline chart: what a job cost, per step and per agent (#399 prototype, picked: table; #411).
  // Group colours are the Timeline's phase colours: Spec = Spec, Build = Build, Review = Trial, Foreman = Foreman.
  import type { Usage, UsageStep } from "./api";

  // part: "head" is the headline numbers (above the chart), "table" the step rows (below it).
  let { usage, part }: { usage: Usage; part: "head" | "table" } = $props();

  const NA = "not measured";
  const dur = (ms: number | null) => (ms === null ? NA : ms < 60_000 ? `${Math.round(ms / 1000)} s` : ms < 3.6e6 ? `${Math.round(ms / 6e4)} min` : `${Math.floor(ms / 3.6e6)} h ${Math.round((ms % 3.6e6) / 6e4)} min`);
  const k = (n: number | null | undefined) => (n == null ? NA : n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : `${Math.round(n / 1000)}k`);
  const usd = (n: number | null | undefined) => (n == null ? NA : n > 0 && n < 0.01 ? "<$0.01" : `$${n.toFixed(2)}`);
  const GROUP: Record<string, [string, number]> = { spec: ["Spec", 1], enrich: ["Spec", 1], build: ["Build", 3], review: ["Review", 4] };
  const group = (stage: string) => GROUP[stage] ?? ["Foreman", 7]; // pr: the foreman's own step
  const label = (s: UsageStep) => `${s.stage === "pr" ? "PR" : s.stage[0].toUpperCase() + s.stage.slice(1)}${s.round ? ` round ${s.round}` : ""}`;
  const fore = $derived(usage.steps.filter((s) => s.foreman));
  const max = $derived(Math.max(1, usage.foreman?.tokens?.total ?? 0, ...usage.steps.map((s) => s.tokens?.total ?? 0)));
  const w = (n: number | null | undefined) => `${((n ?? 0) / max) * 100}%`;
</script>

{#if part === "head"}
  <div class="flex flex-wrap gap-7">
    {#each [[dur(usage.wall_ms), "wall time"], [k(usage.tokens?.total), "total tokens"], [usage.subagents ?? NA, "subagents"], [k(usage.foreman?.tokens?.total), "foreman tokens"], [usd(usage.cost_usd), "cost"]] as [v, l]}
      <div class="text-[12px] text-muted-foreground"><b class="block text-[22px] text-foreground {v === NA ? 'text-[16px] text-muted-foreground' : ''}">{v}</b>{l}</div>
    {/each}
  </div>
  {#if usage.shared_with.length}
    <p class="mt-3 text-[12.5px] text-muted-foreground">The foreman session also ran job {usage.shared_with.map((j) => `#${j}`).join(", ")} in this time; only records inside this job's steps count here.</p>
  {/if}
{:else}
<div>
  <div class="arow-grid border-b py-1.5 text-[12px] text-muted-foreground">
    <span>Step</span><span>Group</span><span>Run time</span><span>Agents</span><span class="text-right">Tokens</span><span></span><span class="text-right">Cost</span>
  </div>
  {#each usage.steps as s, i (i)}
    {@const [g, slot] = group(s.stage)}
    <details class="border-b">
      <summary class="arow-grid cursor-pointer list-none py-1.5 hover:bg-muted/40">
        <span class="font-medium">{label(s)}</span><span class="text-[12px] text-muted-foreground">{g}</span><span>{dur(s.run_ms)}</span>
        <span>{s.agents ? `${s.agents} agent${s.agents > 1 ? "s" : ""}` : "—"}</span>
        <span class="text-right tabular-nums">{k(s.tokens?.total)}</span>
        <span><span class="block h-2 rounded-r" style="width: {w(s.tokens?.total)}; background: var(--s{slot})"></span></span>
        <span class="text-right tabular-nums">{usd(s.cost_usd)}</span>
      </summary>
      {#each s.agent_rows as a (a.id)}
        <div class="arow-grid py-1 text-muted-foreground">
          <span class="truncate pl-3.5">{a.parent ? "↳ " : ""}{a.name ?? a.id}</span><span class="col-span-3 truncate font-mono text-[11.5px]">{a.model ?? NA}</span>
          <span class="text-right tabular-nums">{k(a.tokens?.total)}</span>
          <span><span class="block h-2 rounded-r opacity-60" style="width: {w(a.tokens?.total)}; background: var(--s{slot})"></span></span>
          <span class="text-right tabular-nums">{usd(a.cost_usd)}</span>
        </div>
      {:else}
        <div class="py-1 pl-3.5 text-muted-foreground">No subagent ran in this step.</div>
      {/each}
    </details>
  {/each}
  <details class="border-b">
    <summary class="arow-grid cursor-pointer list-none py-1.5 hover:bg-muted/40">
      <span class="font-medium">Foreman</span><span class="text-[12px] text-muted-foreground">Foreman</span><span>{dur(usage.wall_ms)}</span>
      <span class="truncate font-mono text-[11.5px] text-muted-foreground" title={usage.foreman?.model ?? NA}>{usage.foreman?.model ?? NA}</span>
      <span class="text-right tabular-nums">{k(usage.foreman?.tokens?.total)}</span>
      <span><span class="block h-2 rounded-r" style="width: {w(usage.foreman?.tokens?.total)}; background: var(--s7)"></span></span>
      <span class="text-right tabular-nums">{usd(usage.foreman?.cost_usd)}</span>
    </summary>
    {#each fore as s, i (i)}
      <div class="arow-grid py-1 text-muted-foreground">
        <span class="pl-3.5">in {label(s)}</span><span class="col-span-3 truncate font-mono text-[11.5px]">{s.foreman?.model ?? NA}</span>
        <span class="text-right tabular-nums">{k(s.foreman?.tokens?.total)}</span>
        <span><span class="block h-2 rounded-r opacity-60" style="width: {w(s.foreman?.tokens?.total)}; background: var(--s7)"></span></span>
        <span class="text-right tabular-nums">{usd(s.foreman?.cost_usd)}</span>
      </div>
    {:else}
      <div class="py-1 pl-3.5 text-muted-foreground">Not measured.</div>
    {/each}
  </details>
</div>
{/if}

<style>
  .arow-grid { display: grid; grid-template-columns: 170px 70px 80px 120px 100px minmax(0, 1fr) 100px; gap: 8px; align-items: center; font-size: 13px; }
</style>
