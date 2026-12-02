<script lang="ts">
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Tabs from "$lib/components/ui/tabs";
  import { api, type Job, type Event } from "./api";

  let { job, version, onclose }: { job: Job | null; version: number; onclose: () => void } = $props();

  const TABS = [
    { key: "spec", label: "Spec", match: (f: string) => ["spec.md", "context.md", "questions.md", "prototype.md"].includes(f) },
    { key: "research", label: "Research", match: (f: string) => f.startsWith("research/") },
    { key: "build", label: "Build", match: (f: string) => f === "build.md" || f === "verify.md" },
    { key: "trials", label: "Trials", match: (f: string) => /^trial-\d+\.md$/.test(f) },
  ];

  let files = $state<string[]>([]);
  let events = $state<Event[]>([]);
  let html = $state<Record<string, string>>({});

  // Reload whenever the job changes or the server reports a file change.
  $effect(() => {
    const j = job;
    void version;
    if (!j) return;
    api.files(j.id).then(async (r) => {
      files = r.files;
      events = r.events;
      const md = r.files.filter((f) => f.endsWith(".md") && f !== "events.md");
      html = Object.fromEntries(await Promise.all(md.map(async (f) => [f, (await api.file(j.id, f)).html] as const)));
    });
  });
  const exhibits = $derived(files.filter((f) => f.endsWith(".png")));
</script>

<Sheet.Root open={!!job} onOpenChange={(o) => !o && onclose()}>
  <Sheet.Content class="w-full overflow-y-auto sm:max-w-2xl">
    {#if job}
      <Sheet.Header>
        <Sheet.Title>#{job.id} {job.title ?? job.slug}</Sheet.Title>
        <Sheet.Description>{job.stage}{job.waiting ? ` · waiting: ${job.waiting}` : ""}{job.risk ? ` · ${job.risk} risk` : ""}</Sheet.Description>
      </Sheet.Header>
      <Tabs.Root value="spec" class="px-4 pb-6">
        <Tabs.List class="flex-wrap">
          {#each TABS as t}<Tabs.Trigger value={t.key}>{t.label}</Tabs.Trigger>{/each}
          <Tabs.Trigger value="exhibits">Exhibits ({exhibits.length})</Tabs.Trigger>
          <Tabs.Trigger value="timeline">Timeline</Tabs.Trigger>
        </Tabs.List>
        {#each TABS as t}
          <Tabs.Content value={t.key} class="space-y-6">
            {#each files.filter(t.match) as f}
              <section>
                <h3 class="mb-2 font-mono text-xs text-muted-foreground">{f}</h3>
                <!-- Rendered by markdown-it with html: false, so raw HTML in the pack is escaped. -->
                <div class="md">{@html html[f] ?? ""}</div>
              </section>
            {:else}
              <p class="text-sm text-muted-foreground">Nothing here yet.</p>
            {/each}
          </Tabs.Content>
        {/each}
        <Tabs.Content value="exhibits" class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          {#each exhibits as f}
            <a href={api.image(job.id, f)} target="_blank" rel="noreferrer" class="space-y-1">
              <img src={api.image(job.id, f)} alt={f} class="rounded-md border" loading="lazy" />
              <span class="font-mono text-xs text-muted-foreground">{f.replace("exhibits/", "")}</span>
            </a>
          {:else}
            <p class="text-sm text-muted-foreground">No screenshots yet.</p>
          {/each}
        </Tabs.Content>
        <Tabs.Content value="timeline">
          <ol class="space-y-1 font-mono text-xs">
            {#each [...events].reverse() as e}
              <li><span class="text-muted-foreground">{e.time}</span> <b>{e.actor}</b> {e.what}</li>
            {:else}
              <li class="text-muted-foreground">No events yet.</li>
            {/each}
          </ol>
        </Tabs.Content>
      </Tabs.Root>
    {/if}
  </Sheet.Content>
</Sheet.Root>
