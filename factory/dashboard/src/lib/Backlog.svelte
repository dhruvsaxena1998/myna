<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Badge } from "$lib/components/ui/badge";
  import { api, type Issue, type Job } from "./api";

  let { open = $bindable(false), jobs, onstart }: { open: boolean; jobs: Job[]; onstart: (id: string) => void } = $props();

  const ROLES = ["ready-for-agent", "needs-triage", "needs-info", "ready-for-human"];
  let issues = $state<Issue[]>([]);
  let error = $state("");
  let query = $state("");
  let role = $state<string | null>(null);

  $effect(() => {
    if (open) api.backlog().then((r) => ((issues = r.issues), (error = "")), (e) => (error = e.message));
  });

  const inJob = $derived(new Map(jobs.map((j) => [String(j.id), j])));
  const shown = $derived(
    issues
      .filter((i) => !i.labels.includes("wontfix"))
      .filter((i) => !role || i.labels.includes(role))
      .filter((i) => !query || `${i.id} ${i.title}`.toLowerCase().includes(query.toLowerCase()))
      .sort((a, b) => Number(b.labels.includes("ready-for-agent")) - Number(a.labels.includes("ready-for-agent"))),
  );
  const groups = $derived(
    Object.entries(Object.groupBy(shown, (i) => i.group)).sort(([a], [b]) => Number(a === "No milestone") - Number(b === "No milestone") || a.localeCompare(b)),
  );
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="max-h-[85vh] overflow-y-auto sm:max-w-3xl">
    <Dialog.Header>
      <Dialog.Title>Backlog</Dialog.Title>
      <Dialog.Description>Start opens Terminal with <code>claude "/factory &lt;issue&gt;"</code>. You can also drag an issue onto the In progress section.</Dialog.Description>
    </Dialog.Header>
    <div class="flex flex-wrap items-center gap-2">
      <Input placeholder="Search issues" bind:value={query} class="max-w-xs" />
      {#each ROLES as r}
        <Button size="xs" variant={role === r ? "default" : "outline"} onclick={() => (role = role === r ? null : r)}>{r}</Button>
      {/each}
    </div>
    {#if error}<p class="text-sm text-destructive">{error}</p>{/if}
    {#each groups as [group, list]}
      <section class="space-y-1">
        <h3 class="pt-2 text-xs font-medium text-muted-foreground">{group}</h3>
        {#each list ?? [] as issue}
          {@const job = inJob.get(issue.id)}
          <div
            class="flex items-center gap-2 rounded-md border px-2 py-1.5 text-sm"
            draggable={!job}
            role="listitem"
            ondragstart={(e) => {
              e.dataTransfer?.setData("text/factory-issue", issue.id);
              setTimeout(() => (open = false)); // the modal's overlay would take the drop (AC16, Q6); closing inside dragstart cancels the drag
            }}
          >
            <span class="font-mono text-xs text-muted-foreground">#{issue.id}</span>
            <span class="truncate">{issue.title}</span>
            {#each issue.labels.filter((l) => ROLES.includes(l)) as l}<Badge variant="outline">{l}</Badge>{/each}
            <span class="ml-auto"></span>
            {#if job}
              <Badge variant="secondary">{job.waiting ? "needs you" : job.stage}</Badge>
            {:else}
              <Button size="xs" onclick={() => onstart(issue.id)}>Start</Button>
            {/if}
          </div>
        {/each}
      </section>
    {:else}
      {#if !error}<p class="text-sm text-muted-foreground">No open issues match.</p>{/if}
    {/each}
  </Dialog.Content>
</Dialog.Root>
