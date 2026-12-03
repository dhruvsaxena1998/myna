<script lang="ts">
  import StageBar from "./StageBar.svelte";
  import { CHIPS, since, type Job } from "./api";
  import { secondLine } from "./list";

  let { job, density, onopen }: { job: Job; density: "compact" | "comfortable" | "relaxed"; onopen: () => void } = $props();

  const line = $derived(secondLine(job));
  const risk = { low: "", medium: "chip-amber", high: "chip-red" } as const;
  const review = {
    pass: "chip-green",
    fail: "chip-red",
    running: "chip-blue animate-pulse",
    off: "opacity-40 line-through",
  };
  const compact = $derived(density === "compact");
  const relaxed = $derived(density === "relaxed");
</script>

<div
  class="grid cursor-pointer grid-cols-[62px_minmax(0,1fr)_190px_72px_64px_44px] gap-3.5 @max-[640px]:grid-cols-[62px_minmax(0,1fr)_190px_72px] border-t border-border/60 px-4 first:border-t-0 hover:bg-muted/50 focus-visible:bg-muted/50 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring
    {compact ? 'items-center py-1.5' : relaxed ? 'items-start py-4' : 'items-center py-2.5'}"
  role="button"
  tabindex={0}
  onclick={onopen}
  onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), onopen())}
>
  <span class="flex items-center gap-1.5 font-mono text-xs text-muted-foreground">
    #{job.id}
    {#if job.stalled && job.stage !== "done"}<span class="size-1.5 rounded-full bg-amber-500" title="stalled"><span class="sr-only">stalled</span></span>{/if}
  </span>
  <div class="min-w-0 {compact ? 'flex items-baseline gap-2.5' : ''}">
    <div class="truncate {compact ? 'text-[13.5px]' : relaxed ? 'text-[15px] font-medium' : 'font-medium'}" title={job.title ?? job.slug}>{job.title ?? job.slug}</div>
    {#if compact}
      {#if line.phrase}<span class="shrink-0 text-xs font-medium text-destructive">{line.phrase}</span>{/if}
    {:else if line.phrase || line.text}
      <div class="mt-0.5 text-[12.5px] text-muted-foreground {relaxed ? 'text-[13px] leading-snug whitespace-normal' : 'truncate'}" title={(line.phrase ?? "") + (line.text ?? "")}>
        {#if line.phrase}<span class="font-medium text-destructive">{line.phrase}</span>{/if}{line.text}
      </div>
    {/if}
    {#if !compact && job.stage === "review" && job.reviews}
      <div class="mt-1.5 flex flex-wrap gap-1">
        {#each CHIPS as [label, key]}
          {@const state = job.reviews?.[key] ?? "off"}
          <span class="chip {review[state]}" title="{key}: {state}">{label}</span>
        {/each}
      </div>
    {/if}
    {#if relaxed}
      {@const chips = [
        job.pr ? { t: `PR #${job.pr.split("/").pop()}`, c: "chip-blue" } : null,
        job.round ? { t: `round ${job.round}`, c: "" } : null,
        job.open_questions ? { t: `${job.open_questions} open questions`, c: "chip-red" } : null,
        job.models?.spec ? { t: `spec: ${job.models.spec.model}`, c: "" } : null,
        job.models?.builder ? { t: `builder: ${job.models.builder.model}`, c: "" } : null,
      ].filter((x) => x !== null)}
      {#if chips.length}
        <div class="mt-2 flex flex-wrap gap-1.5">
          {#each chips as x}<span class="chip {x.c}">{x.t}</span>{/each}
        </div>
      {/if}
    {/if}
  </div>
  <StageBar {job} />
  <span>{#if job.risk}<span class="chip {risk[job.risk]}">{job.risk}</span>{/if}</span>
  <span class="font-mono text-xs text-muted-foreground @max-[640px]:hidden">{job.verify ?? ""}</span>
  <span class="text-right text-xs text-muted-foreground @max-[640px]:hidden">{since(job.stage_since)}</span>
</div>
