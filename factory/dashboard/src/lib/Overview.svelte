<script lang="ts">
  // The Overview tab. Its data is the pack view's `overview` (factory/dashboard/CONTRACT.md); only `problem` is HTML.
  import { Button } from "$lib/components/ui/button";
  import type { Job, Overview, PackTab } from "./api";
  import { need } from "./list";

  let { job, overview, tabs, ontab, onjump }: { job: Job; overview: Overview; tabs: PackTab[]; ontab: (key: string) => void; onjump: (id: string) => void } = $props();

  const ask = $derived(job.column === "needs-you" ? need(job.waiting ?? "", job.id) : null);
  const askLine = $derived(job.waiting === "questions" && overview.open.length ? overview.open.join(" · ") : "The job is paused until you act.");
  const has = (key: string) => tabs.some((t) => t.key === key);
  let copied = $state<"" | "Copied" | "Couldn't copy">("");
  async function copy() {
    copied = await navigator.clipboard.writeText(ask!.command).then(() => "Copied" as const, () => "Couldn't copy" as const); // AC27, Q6
    setTimeout(() => (copied = ""), copied === "Copied" ? 1500 : 4000);
  }
</script>

<div class="ov">
  {#if ask}
    <div class="ask">
      <div class="min-w-0 flex-1">
        <b class="block text-destructive">{ask.phrase}</b>
        <span class="text-[13px] text-foreground/80">{askLine}</span>
      </div>
      <code class="rounded-md border bg-card px-2 py-1 font-mono text-[12.5px]">{ask.command}</code>
      <Button size="sm" onclick={copy}>{copied || "Copy"}</Button>
    </div>
  {/if}
  {#if overview.empty}
    <p class="text-muted-foreground">Nothing in this pack yet. The spec appears here once it's written.</p>
  {:else}
    <div class="ov-l">
      {#if overview.problem}
        <h3>The problem</h3>
        <!-- HTML field: markdown-it with raw HTML off (CONTRACT.md). -->
        <div class="lead">{@html overview.problem}</div>
      {/if}
      {#if overview.changes.length}
        <h3>What changes</h3>
        <ul class="changes">
          {#each overview.changes as c}
            <li>
              {#if c.id}<button class="text-left hover:text-blue-600 dark:hover:text-blue-400" onclick={() => onjump(c.id!)}>{c.text}</button>{:else}{c.text}{/if}
            </li>
          {/each}
        </ul>
      {/if}
      {#if overview.latest.length}
        <h3>Latest</h3>
        <div class="evs">
          {#each overview.latest as e}
            <div><span class="font-mono text-xs text-muted-foreground">{e.when}</span><span class="font-medium text-foreground/80">{e.actor}</span><span>{e.what}</span></div>
          {/each}
          {#if has("timeline")}
            <div><span></span><span></span><button class="text-left text-blue-600 hover:underline dark:text-blue-400" onclick={() => ontab("timeline")}>Full timeline →</button></div>
          {/if}
        </div>
      {/if}
    </div>
    <div class="ov-r">
      <h3>Where it stands</h3>
      <div class="status">
        {#each overview.stands as s}
          <button disabled={!has(s.key)} onclick={() => ontab(s.key)}>
            <small>{s.label}</small>
            <b>{#if s.tone}<span class="chip chip-{s.tone}">{s.value}</span>{:else}{s.value}{/if}</b>
            <p>{s.line}</p>
          </button>
        {/each}
      </div>
      {#if overview.more.length}
        <h3>Read more</h3>
        <div class="more">
          {#each overview.more as m}
            <button onclick={() => ontab(m.key)}><b>{m.label}</b><span>{m.text}</span></button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
