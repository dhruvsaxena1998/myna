<script lang="ts">
  import { tick } from "svelte";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Tabs from "$lib/components/ui/tabs";
  import { Button } from "$lib/components/ui/button";
  import { api, type Job, type PackTab } from "./api";

  let { job, version, onclose }: { job: Job | null; version: number; onclose: () => void } = $props();

  let tabs = $state<PackTab[] | null>(null);
  let error = $state("");
  let current = $state("");
  let shownJob: Job["id"] | null = null;
  let request = 0; // only the newest request's answer is used
  // The owner's open/folded choice per fold id; kept across live updates, cleared when another job opens.
  const opened = new Map<string, boolean>();

  // Reload whenever the job changes or the server reports a file change.
  $effect(() => {
    const j = job;
    void version;
    if (!j) return void (shownJob = null); // reopening starts fresh too
    if (j.id !== shownJob) {
      shownJob = j.id;
      opened.clear();
      tabs = null;
      error = "";
      current = "";
    }
    const n = ++request;
    api.view(j.id).then(
      (r) => {
        if (n !== request) return;
        tabs = r.tabs;
        error = "";
        if (!r.tabs.some((t) => t.key === current)) current = r.tabs[0]?.key ?? "";
      },
      (e) => n === request && (error = String(e.message ?? e)), // a failed refresh keeps the view shown (Q15)
    );
  });
  const tab = $derived(tabs?.find((t) => t.key === current));

  /** Reapplies the owner's folds after each render of a tab's html, and records every toggle. */
  function folds(node: HTMLElement, _html: string) {
    const apply = () =>
      node.querySelectorAll<HTMLDetailsElement>("details[data-fold]").forEach((d) => {
        const o = opened.get(d.id);
        if (o !== undefined) d.open = o;
      });
    const record = (e: Event) => {
      const d = e.target as HTMLDetailsElement;
      if (d.dataset?.fold !== undefined) opened.set(d.id, d.open);
    };
    node.addEventListener("toggle", record, true); // toggle doesn't bubble
    apply();
    return { update: () => tick().then(apply), destroy: () => node.removeEventListener("toggle", record, true) };
  }

  const setAll = (key: string, open: boolean) =>
    document.querySelectorAll<HTMLDetailsElement>(`[data-tab="${key}"] details[data-fold]`).forEach((d) => (d.open = open));

  /** Opens every folded part around the target, then scrolls it into view. */
  function go(id: string) {
    const el = document.getElementById(id);
    for (let d = el?.closest("details"); d; d = d.parentElement?.closest("details")) d.open = true;
    el?.scrollIntoView({ behavior: "smooth", block: "start" });
  }
</script>

<Sheet.Root open={!!job} onOpenChange={(o) => !o && onclose()}>
  <Sheet.Content class="overflow-y-auto data-[side=right]:w-full data-[side=right]:sm:max-w-5xl">
    {#if job}
      <Sheet.Header>
        <Sheet.Title>#{job.id} {job.title ?? job.slug}</Sheet.Title>
        <Sheet.Description>{job.stage}{job.waiting ? ` · waiting: ${job.waiting}` : ""}{job.risk ? ` · ${job.risk} risk` : ""}</Sheet.Description>
      </Sheet.Header>
      <div class="px-4 pb-6">
        <p class="text-sm text-destructive {error ? 'mb-2' : ''}" role="status" aria-live="polite">
          {#if error}{tabs ? `Couldn't refresh the pack (${error}). Showing the last copy; it retries on the next file change.` : `Couldn't load the pack: ${error}`}{/if}
        </p>
        {#if !tabs}
          {#if !error}<p class="text-sm text-muted-foreground">Loading the pack…</p>{/if}
        {:else if !tabs.length}
          <p class="text-sm text-muted-foreground">Nothing in this pack yet.</p>
        {:else}
          <Tabs.Root bind:value={current}>
            <Tabs.List class="h-auto flex-wrap">
              {#each tabs as t (t.key)}<Tabs.Trigger value={t.key}>{t.label}</Tabs.Trigger>{/each}
            </Tabs.List>
            {#each tabs as t (t.key)}
              <Tabs.Content value={t.key} data-tab={t.key}>
                {#if t.html !== undefined}
                  <div class="grid gap-6 pt-2 {t.nav?.length ? 'sm:grid-cols-[13rem_minmax(0,1fr)]' : ''}">
                    {#if t.nav?.length}
                      <nav class="sticky top-0 self-start text-xs">
                        {#each t.nav as n (n.id)}
                          <button
                            class="block w-full truncate py-1 text-left hover:text-foreground {n.depth ? 'pl-3 text-muted-foreground' : 'font-medium'}"
                            title={n.title}
                            onclick={() => go(n.id)}>{n.title}</button
                          >
                        {/each}
                      </nav>
                    {/if}
                    <div class="min-w-0 space-y-3">
                      {#if t.foldable}
                        <div class="flex justify-end gap-1">
                          <Button variant="outline" size="xs" onclick={() => setAll(t.key, true)}>Expand all</Button>
                          <Button variant="outline" size="xs" onclick={() => setAll(t.key, false)}>Collapse all</Button>
                        </div>
                      {/if}
                      <!-- Rendered by markdown-it with html: false, so raw HTML in the pack is escaped. -->
                      <div class="md" use:folds={t.html}>{@html t.html}</div>
                    </div>
                  </div>
                {:else if t.images}
                  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    {#each t.images as f (f)}
                      <a href={api.image(job.id, f)} target="_blank" rel="noreferrer" class="space-y-1">
                        <img src={api.image(job.id, f)} alt={f} class="rounded-md border" loading="lazy" />
                        <span class="font-mono text-xs text-muted-foreground">{f.replace("exhibits/", "")}</span>
                      </a>
                    {/each}
                  </div>
                {:else}
                  <ol class="space-y-1 font-mono text-xs">
                    {#each [...(t.events ?? [])].reverse() as e}
                      <li><span class="text-muted-foreground">{e.time}</span> <b>{e.actor}</b> {e.what}</li>
                    {/each}
                  </ol>
                {/if}
              </Tabs.Content>
            {/each}
          </Tabs.Root>
        {/if}
      </div>
    {/if}
  </Sheet.Content>
</Sheet.Root>
