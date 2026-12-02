<script lang="ts">
  import * as Card from "$lib/components/ui/card";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import CopyIcon from "@lucide/svelte/icons/copy";
  import { CHIPS, since, type Job } from "./api";

  let { job, onopen }: { job: Job; onopen: () => void } = $props();

  const risk = { low: "secondary", medium: "outline", high: "destructive" } as const;
  const chip = {
    pass: "bg-emerald-500/15 text-emerald-700 dark:text-emerald-400",
    fail: "bg-red-500/15 text-red-700 dark:text-red-400",
    running: "bg-sky-500/15 text-sky-700 dark:text-sky-400 animate-pulse",
    off: "text-muted-foreground/40 line-through",
  };

  let copied = $state(false);
  async function copy(e: MouseEvent) {
    e.stopPropagation();
    await navigator.clipboard.writeText(`/factory ${job.id}`);
    copied = true;
    setTimeout(() => (copied = false), 1200);
  }
</script>

<Card.Root
  class="cursor-pointer gap-2 py-3 transition-colors hover:bg-muted/50"
  role="button"
  tabindex={0}
  onclick={onopen}
  onkeydown={(e: KeyboardEvent) => e.key === "Enter" && onopen()}
>
  <Card.Header class="px-3">
    <div class="flex items-center gap-2 text-xs text-muted-foreground">
      <span
        class="size-2 rounded-full {job.stalled ? 'bg-muted-foreground/40' : 'bg-emerald-500'}"
        title={job.stalled ? "Stalled: no heartbeat for a while" : "Alive"}
      ></span>
      <span class="font-mono">#{job.id}</span>
      {#if job.risk}<Badge variant={risk[job.risk]}>{job.risk}</Badge>{/if}
      {#if job.waiting}<Badge variant="destructive">{job.waiting}</Badge>{/if}
      <span class="ml-auto">{since(job.stage_since)}</span>
    </div>
    <Card.Title class="text-sm leading-snug">{job.title ?? job.slug}</Card.Title>
  </Card.Header>
  <Card.Content class="space-y-2 px-3 text-xs">
    {#if job.reviews || job.verify}
      <div class="flex flex-wrap gap-1">
        {#if job.verify}<span class="rounded px-1.5 py-0.5 font-mono {chip[job.verify.split('/')[0] === job.verify.split('/')[1] ? 'pass' : 'running']}">verify {job.verify}</span>{/if}
        {#each CHIPS as [label, key]}
          {@const state = job.reviews?.[key] ?? "off"}
          <span class="rounded px-1.5 py-0.5 font-mono {chip[state]}" title="{key}: {state}">{label}</span>
        {/each}
      </div>
    {/if}
    <div class="flex flex-wrap items-center gap-1.5 text-muted-foreground">
      {#if job.round}<span>round {job.round}/3</span>{/if}
      {#if job.open_questions}<Badge variant="outline">{job.open_questions} open</Badge>{/if}
      {#each Object.entries(job.models ?? {}) as [stage, m]}
        <span class="rounded bg-muted px-1 font-mono" title={m.reason}>{stage}:{m.model}{m.effort ? `·${m.effort}` : ""}</span>
      {/each}
    </div>
    {#if job.lastEvent}<p class="truncate text-muted-foreground" title={job.lastEvent.what}>{job.lastEvent.actor}: {job.lastEvent.what}</p>{/if}
    <div class="flex items-center gap-2">
      {#if job.pr}<a class="text-primary underline-offset-4 hover:underline" href={job.pr} target="_blank" rel="noreferrer" onclick={(e) => e.stopPropagation()}>PR</a>{/if}
      <Button variant="ghost" size="xs" class="ml-auto" onclick={copy} aria-label="Copy /factory {job.id}">
        <CopyIcon />{copied ? "copied" : `/factory ${job.id}`}
      </Button>
    </div>
  </Card.Content>
</Card.Root>
