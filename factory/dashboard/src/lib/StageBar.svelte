<script lang="ts">
  import { STAGES, stageBar } from "./list";
  import type { Job } from "./api";

  let { job }: { job: Pick<Job, "stage" | "round"> } = $props();
  const bar = $derived(stageBar(job));
</script>

<span class="flex items-center gap-2 text-xs whitespace-nowrap text-muted-foreground">
  <span class="flex gap-0.5" aria-hidden="true">
    {#each bar.steps as s, k}
      <b
        class="h-1 w-3.5 rounded-sm {s === 'on' ? (job.stage === 'done' ? 'bg-emerald-500' : 'bg-blue-600 dark:bg-blue-400') : s === 'now' ? 'bg-blue-600/45 dark:bg-blue-400/45' : 'bg-border'}"
        title={STAGES[k]}
      ></b>
    {/each}
  </span>
  {bar.label}
</span>
