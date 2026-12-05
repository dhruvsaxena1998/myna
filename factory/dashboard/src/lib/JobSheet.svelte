<script lang="ts">
  // The job sheet. It renders the pack view (/api/jobs/<id>/view); markup and shape: factory/dashboard/CONTRACT.md.
  import { tick } from "svelte";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Tabs from "$lib/components/ui/tabs";
  import { Button } from "$lib/components/ui/button";
  import StageBar from "./StageBar.svelte";
  import Overview from "./Overview.svelte";
  import Gantt from "./Gantt.svelte";
  import Analytics from "./Analytics.svelte";
  import { api, stored, type Job, type PackView, type Usage } from "./api";
  import { packLink, readStored, rulingChip } from "./list";

  let { job, version, onclose }: { job: Job | null; version: number; onclose: () => void } = $props();

  let view = $state<PackView | null>(null);
  let usage = $state<Usage | null>(null); // the Timeline chart's usage table shows only when this is measured
  let chart = $state(stored.get("factory.timeline") !== "raw"); // the Timeline tab: Gantt chart or raw events
  let error = $state("");
  let current = $state("overview");
  let scroller = $state<HTMLElement | null>(null);
  let shownJob: Job["id"] | null = null;
  let request = 0; // only the newest request's answer is used
  // The owner's open/folded choice per fold id; kept across live updates, cleared when another job opens.
  const opened = new Map<string, boolean>();

  // Width: remembered after a drag; CSS min-width (520px) and max-width (window - 48px) keep it in bounds.
  const MIN = 520;
  const KEY = "factory.sheetWidth";
  let width = $state<number | null>(readStored(stored.get, KEY, (raw) => (/^\d+$/.test(raw) && Number(raw) >= MIN ? Number(raw) : undefined), null));
  let dragging = $state(false);
  const clamp = (w: number) => Math.max(MIN, Math.min(window.innerWidth - 48, w));
  function grab(e: PointerEvent) {
    const grip = e.currentTarget as HTMLElement;
    grip.setPointerCapture(e.pointerId);
    dragging = true;
  }
  const drag = (e: PointerEvent) => dragging && (width = clamp(window.innerWidth - e.clientX));
  function drop() {
    if (!dragging) return;
    dragging = false;
    if (width !== null) stored.set(KEY, String(Math.round(width)));
  }
  function reset() {
    width = null;
    stored.set(KEY, null);
  }

  // Reload whenever the job changes or the server reports a file change.
  $effect(() => {
    const j = job;
    void version;
    if (!j) return void (shownJob = null); // reopening starts fresh too
    if (j.id !== shownJob) {
      shownJob = j.id;
      opened.clear();
      view = null;
      usage = null;
      error = "";
      current = "overview";
    }
    const n = ++request;
    api.usage(j.id).then((u) => n === request && (usage = u), () => {}); // no usage only means no usage table
    api.view(j.id).then(
      async (r) => {
        if (n !== request) return;
        const top = scroller?.scrollTop ?? 0;
        view = r;
        error = "";
        if (!r.tabs.some((t) => t.key === current)) current = "overview";
        await tick();
        if (scroller) scroller.scrollTop = top; // a live update keeps the reading position
      },
      (e) => n === request && (error = String(e.message ?? e)), // a failed refresh keeps the view shown
    );
  });

  /** Reapplies the owner's folds after each render of an html block, and records every toggle. */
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
    if (el instanceof HTMLDetailsElement) el.open = true;
    for (let d = el?.parentElement?.closest("details"); d; d = d.parentElement?.closest("details")) d.open = true;
    el?.scrollIntoView({ behavior: "smooth", block: "start" });
  }
  /** A tab the owner picks opens at its top; a live update keeps the scroll (AC26) since it doesn't change `current`. */
  function show(tab: string) {
    current = tab;
    if (scroller) scroller.scrollTop = 0;
  }

  /** Trial 1 C50: a link in the pack's html must not navigate the sheet away. A pack file opens its tab at the anchor; any other link opens in a new tab. */
  function follow(e: MouseEvent) {
    const a = (e.target as Element).closest?.("a[href]");
    const href = a?.getAttribute("href") ?? "";
    if (!a || a.hasAttribute("target") || href.startsWith("#")) return; // own new-tab links and in-page anchors behave as usual
    e.preventDefault();
    const to = view && packLink(href, view.tabs.map((t) => t.key));
    if (!to) return void window.open((a as HTMLAnchorElement).href, "_blank", "noopener");
    show(to.tab);
    if (to.id) tick().then(() => go(to.id!));
  }

  const prUrl = $derived(job?.pr && /^https?:\/\//i.test(job.pr) ? job.pr : null);
  const riskTone = { low: "", medium: "chip-amber", high: "chip-red" } as const;
  const tabs = $derived(view?.tabs ?? []);
  const setChart = (on: boolean) => (chart = on, stored.set("factory.timeline", on ? null : "raw"));
  const firstMore = $derived(tabs.findIndex((t) => t.more));
</script>

<svelte:window onpointermove={drag} onpointerup={drop} />

<Sheet.Root open={!!job} onOpenChange={(o) => !o && onclose()}>
  <Sheet.Content
    class="gap-0 p-0 data-[side=right]:w-auto data-[side=right]:sm:max-w-none {dragging ? 'transition-none select-none' : ''}"
    style="width: {width === null ? 'min(1440px, 92vw)' : `${width}px`}; min-width: {MIN}px; max-width: calc(100vw - 48px);"
  >
    <div
      class="group absolute inset-y-0 -left-1 z-10 w-2 cursor-col-resize"
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize"
      title="Drag to resize · double-click to reset"
      onpointerdown={grab}
      ondblclick={reset}
    >
      <span class="absolute top-1/2 left-[3px] h-10 w-0.5 -translate-y-1/2 rounded bg-border transition-all group-hover:h-20 group-hover:bg-blue-500 {dragging ? 'h-20 bg-blue-500' : ''}"></span>
    </div>
    {#if job}
      <div class="flex min-h-0 flex-1 flex-col">
        <Sheet.Header class="gap-2 px-9 pt-8 pb-0">
          <div class="flex flex-wrap items-center gap-2 text-[12.5px] text-muted-foreground">
            <span class="font-mono">#{job.id}</span>
            <StageBar {job} />
            {#if job.risk}<span class="chip {riskTone[job.risk]}">{job.risk} risk</span>{/if}
            {#if prUrl}<a class="text-blue-600 underline underline-offset-4 dark:text-blue-400" href={prUrl} target="_blank" rel="noreferrer">PR #{prUrl.split("/").pop()}</a>{/if}
            {#if view?.overview.issue}<a class="text-blue-600 underline underline-offset-4 dark:text-blue-400" href={view.overview.issue} target="_blank" rel="noreferrer">issue</a>{/if}
          </div>
          <Sheet.Title class="pr-10 text-[21px] leading-snug font-semibold">{job.title ?? job.slug}</Sheet.Title>
          <Sheet.Description class="sr-only">Job {job.id}, {job.stage}</Sheet.Description>
        </Sheet.Header>
        <p class="px-9 text-sm text-destructive {error ? 'pt-2' : ''}" role="status" aria-live="polite">
          {#if error}{view ? `Couldn't refresh the pack (${error}). Showing the last copy; it retries on the next file change.` : `Couldn't load the pack: ${error}`}{/if}
        </p>
        {#if !view}
          {#if !error}<p class="px-9 pt-4 text-sm text-muted-foreground">Loading the pack…</p>{/if}
        {:else}
          <Tabs.Root bind:value={current} onValueChange={() => scroller && (scroller.scrollTop = 0)} class="flex min-h-0 flex-1 flex-col gap-0">
            <Tabs.List class="h-auto group-data-horizontal/tabs:h-auto w-full items-end justify-start gap-6 overflow-x-auto overflow-y-hidden rounded-none border-b bg-transparent px-9 pt-6 pb-0">
              {#each tabs as t, i (t.key)}
                {#if i === firstMore && i > 0}<span class="h-4 w-px flex-none bg-muted-foreground/35" aria-hidden="true"></span>{/if}
                <Tabs.Trigger
                  value={t.key}
                  class="h-auto flex-none gap-1.5 rounded-none after:hidden border-0 border-b-2 border-transparent px-0 pt-2 pb-2.5 text-[13.5px] text-muted-foreground shadow-none data-[state=active]:border-foreground data-[state=active]:bg-transparent data-[state=active]:font-medium data-[state=active]:text-foreground data-[state=active]:shadow-none dark:data-[state=active]:border-foreground dark:data-[state=active]:bg-transparent"
                >
                  {t.label}{#if t.count}<span class="rounded-full px-1.5 text-[11px] {t.countTone === 'red' ? 'bg-destructive text-white' : 'bg-muted text-muted-foreground'}">{t.count}</span>{/if}
                </Tabs.Trigger>
              {/each}
            </Tabs.List>
            <!-- Delegated clicks on the links inside; Enter on a link fires click, so keyboard use is covered. -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div class="min-h-0 flex-1 overflow-y-auto [container-type:inline-size]" bind:this={scroller} onclick={follow}>
              {#each tabs as t (t.key)}
                <Tabs.Content value={t.key} data-tab={t.key}>
                  {#if t.key === "overview"}
                    <Overview {job} overview={view.overview} {tabs} ontab={show} />
                  {:else if t.cards}
                    <div class="px-9 pt-7 pb-16">
                      {#each t.cards as c (c.n)}
                        <div class="tcard">
                          <div class="mb-2 flex flex-wrap items-center gap-2.5">
                            <b class="text-[15px]">Trial {c.n}</b>
                            {#if c.tier}<span class="chip">{c.tier} tier</span>{/if}
                            {#if c.blocking === null}<span class="chip {c.verdict === null ? 'chip-amber' : ''}">{c.verdict === null ? "in progress" : "not recorded"}</span>
                            {:else if c.blocking}<span class="chip chip-red">{c.blocking} blocking</span>
                            {:else}<span class="chip chip-green">no blocking charges</span>{/if}
                            {#if c.latest}<span class="chip chip-blue">latest</span>{/if}
                          </div>
                          {#if c.verdict !== null}<p class="mb-2.5 text-[14.5px] leading-relaxed text-foreground/80">{c.verdict}</p>{/if}
                          {#if c.charges.length}
                            <table class="charges">
                              <tbody>
                                {#each c.charges as ch}
                                  <tr>
                                    <td>{ch.id}</td>
                                    <td>{ch.title}</td>
                                    <td><span class="chip {rulingChip(ch.ruling)}">{ch.ruling}</span></td>
                                  </tr>
                                {/each}
                              </tbody>
                            </table>
                          {:else if c.summary}
                            <p class="text-[13px] text-muted-foreground">{c.summary}</p>
                          {/if}
                          <!-- HTML field: markdown-it with raw HTML off (CONTRACT.md). -->
                          <div class="md mt-2.5" use:folds={c.html}>{@html c.html}</div>
                        </div>
                      {/each}
                    </div>
                  {:else if t.html !== undefined}
                    {@const toc = (t.nav?.length ?? 0) > 2}
                    <div class="grid gap-9 px-9 pt-4 pb-24 {toc ? 'grid-cols-[180px_minmax(0,1fr)]' : ''}">
                      {#if toc}
                        <nav class="sticky top-4 max-h-[calc(100vh-14rem)] self-start overflow-y-auto pt-1 text-[12.5px]" aria-label="Contents">
                          <div class="mb-4 flex gap-1.5">
                            <Button variant="outline" size="xs" onclick={() => setAll(t.key, true)}>Open all</Button>
                            <Button variant="outline" size="xs" onclick={() => setAll(t.key, false)}>Fold all</Button>
                          </div>
                          {#each t.nav ?? [] as n (n.id)}
                            <button
                              class="block w-full border-l-2 py-1 pl-3 text-left leading-snug text-muted-foreground hover:border-muted-foreground hover:text-foreground {['', 'pl-6', 'pl-9 text-[12px]'][n.depth] ?? 'pl-9'}"
                              title={n.title}
                              onclick={() => go(n.id)}>{n.title}</button
                            >
                          {/each}
                        </nav>
                      {/if}
                      <!-- HTML field: markdown-it with raw HTML off (CONTRACT.md). -->
                      <div class="md min-w-0" use:folds={t.html}>{@html t.html}</div>
                    </div>
                  {:else if t.images}
                    <div class="grid grid-cols-1 gap-4 px-9 pt-7 pb-16 sm:grid-cols-2">
                      {#each t.images as f (f)}
                        <a href={api.image(job.id, f)} target="_blank" rel="noreferrer" class="space-y-1">
                          <img src={api.image(job.id, f)} alt={f} class="rounded-md border" loading="lazy" />
                          <span class="font-mono text-xs text-muted-foreground">{f.replace("exhibits/", "")}</span>
                        </a>
                      {/each}
                    </div>
                  {:else}
                    {@const canChart = (t.events?.length ?? 0) > 1}
                    {#if canChart}
                      <div class="flex px-9 pt-6" role="group" aria-label="Timeline view">
                        <Button variant={chart ? "secondary" : "ghost"} size="xs" aria-pressed={chart} onclick={() => setChart(true)}>Chart</Button>
                        <Button variant={chart ? "ghost" : "secondary"} size="xs" aria-pressed={!chart} onclick={() => setChart(false)}>Raw</Button>
                      </div>
                    {/if}
                    {#if t.note}<p class="px-9 pt-5 text-[13px] text-muted-foreground">{t.note}</p>{/if}
                    {#if canChart && chart}
                      <div class="space-y-7 px-9 pt-4 pb-16">
                        {#if usage?.measured}<Analytics {usage} part="head" />{/if}
                        <Gantt events={t.events ?? []} byMinute={usage?.measured ? usage.by_minute : undefined} />
                        {#if usage?.measured}<Analytics {usage} part="table" />{/if}
                      </div>
                    {:else}
                      <ol class="space-y-1 px-9 pt-5 pb-16 font-mono text-xs">
                        {#each [...(t.events ?? [])].reverse() as e}
                          <li><span class="text-muted-foreground">{e.time}</span> <b>{e.actor}</b> {e.what}</li>
                        {/each}
                      </ol>
                    {/if}
                  {/if}
                </Tabs.Content>
              {/each}
            </div>
          </Tabs.Root>
        {/if}
      </div>
    {/if}
  </Sheet.Content>
</Sheet.Root>

<style>
  /* The reference categorical palette in fixed order, one slot per Timeline phase (#398); Analytics groups reuse it. */
  :global(:root) { --s1: #257de0; --s2: #f47230; --s3: #00b894; --s4: #f2a600; --s5: #ee7fac; --s6: #008a17; --s7: #6a4ce2; }
  :global(.dark) { --s1: #338ced; --s2: #e76624; --s3: #00a888; --s4: #d28e05; --s5: #e24d8b; --s6: #0aac23; --s7: #9887ef; }
</style>
