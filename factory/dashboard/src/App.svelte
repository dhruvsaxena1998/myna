<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import BellIcon from "@lucide/svelte/icons/bell";
  import MoonIcon from "@lucide/svelte/icons/moon";
  import SunIcon from "@lucide/svelte/icons/sun";
  import InboxIcon from "@lucide/svelte/icons/inbox";
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import JobRow from "$lib/JobRow.svelte";
  import JobSheet from "$lib/JobSheet.svelte";
  import Backlog from "$lib/Backlog.svelte";
  import { api, stored, type Job } from "$lib/api";
  import { SECTIONS, group, readStored } from "$lib/list";

  type Density = "compact" | "detailed";
  const DENSITIES: Density[] = ["compact", "detailed"];
  type Folds = Record<(typeof SECTIONS)[number]["key"], boolean>;
  const FOLDS: Folds = { "needs-you": false, "in-progress": false, done: true };

  let jobs = $state<Job[]>([]);
  let main = $state<{ broken?: boolean; issue?: string }>({});
  let error = $state("");
  let version = $state(0);
  let query = $state("");
  let showAll = $state(false);
  let openId = $state<Job["id"] | null>(null);
  let backlogOpen = $state(false);
  let toast = $state("");
  let dark = $state(document.documentElement.classList.contains("dark"));
  let notify = $state(typeof Notification !== "undefined" && Notification.permission === "granted");
  let seenWaiting = new Set<string>();
  // Remembered in the browser; anything the dashboard doesn't write reads as the default.
  let density = $state<Density>(readStored(stored.get, "factory.density", (v) => DENSITIES.find((d) => d === v), "detailed")); // an older "comfortable" or "relaxed" reads as detailed
  let folded = $state<Folds>(
    readStored(
      stored.get,
      "factory.folds",
      (raw) => {
        const o = JSON.parse(raw);
        if (!o || typeof o !== "object" || Array.isArray(o)) return undefined;
        return Object.fromEntries(Object.entries(FOLDS).map(([k, d]) => [k, typeof o[k] === "boolean" ? o[k] : d])) as Folds;
      },
      { ...FOLDS },
    ),
  );

  async function load() {
    try {
      const r = await api.jobs();
      const asking = r.jobs.filter((j) => j.column === "needs-you"); // a done job's leftover waiting value asks nothing
      if (notify) {
        for (const j of asking) if (!seenWaiting.has(`${j.id}:${j.waiting}`)) new Notification(`#${j.id} ${j.title ?? j.slug}`, { body: `Needs you: ${j.waiting}` });
      }
      seenWaiting = new Set(asking.map((j) => `${j.id}:${j.waiting}`));
      ({ jobs, main } = r);
      error = "";
      version++;
    } catch (e) {
      error = (e as Error).message;
    }
  }

  $effect(() => {
    load();
    const es = new EventSource("/api/events");
    es.addEventListener("change", load);
    es.onerror = () => (error = "Lost the server. Is pnpm factory:dash still running?");
    es.onopen = () => (error = "");
    return () => es.close();
  });

  const shown = $derived(group(jobs, query, showAll));
  const counts = $derived(Object.fromEntries(SECTIONS.map(({ key }) => [key, jobs.filter((j) => j.column === key).length])));
  const openJob = $derived(jobs.find((j) => j.id === openId) ?? null);

  function setDensity(d: Density) {
    density = d;
    stored.set("factory.density", d);
  }
  function toggleSection(key: keyof Folds) {
    folded[key] = !folded[key];
    stored.set("factory.folds", JSON.stringify(folded));
  }
  function toggleTheme() {
    dark = !dark;
    document.documentElement.classList.toggle("dark", dark);
    localStorage.theme = dark ? "dark" : "light";
  }
  async function enableNotify() {
    notify = (await Notification.requestPermission()) === "granted";
  }
  async function start(id: string) {
    const r = await api.start(id);
    if (r.opened) toast = `Opened Terminal: ${r.command}`;
    else if (r.command) {
      await navigator.clipboard.writeText(r.command);
      toast = `Couldn't open Terminal (${r.error ?? "unknown"}). Copied: ${r.command}`;
    } else toast = r.error ?? "Couldn't start";
    backlogOpen = false;
    setTimeout(() => (toast = ""), 6000);
  }
</script>

<div class="flex h-screen flex-col bg-background text-foreground">
  <header class="flex flex-wrap items-center gap-4 border-b bg-card px-7 py-3">
    <h1 class="text-[15px] font-semibold">Factory</h1>
    <div class="flex gap-4 text-[13px] text-muted-foreground">
      <span><b class="font-semibold text-foreground">{counts["needs-you"]}</b> need you</span>
      <span><b class="font-semibold text-foreground">{counts["in-progress"]}</b> in progress</span>
      <span><b class="font-semibold text-foreground">{counts.done}</b> done</span>
    </div>
    <div class="ml-auto flex flex-wrap items-center gap-2">
      <Input placeholder="Filter by id or title" bind:value={query} class="h-8 w-60" />
      <div class="flex overflow-hidden rounded-md border text-[12.5px]" role="group" aria-label="Density">
        {#each DENSITIES as d, i}
          <button
            class="px-2.5 py-1 {i ? 'border-l' : ''} {density === d ? 'bg-muted font-medium text-foreground' : 'text-muted-foreground hover:text-foreground'}"
            aria-pressed={density === d}
            onclick={() => setDensity(d)}>{d[0].toUpperCase() + d.slice(1)}</button
          >
        {/each}
      </div>
      <Button size="sm" variant="outline" onclick={() => (backlogOpen = true)}><InboxIcon />Backlog</Button>
      {#if !notify && typeof Notification !== "undefined"}
        <Button size="icon-sm" variant="ghost" onclick={enableNotify} aria-label="Turn on notifications"><BellIcon /></Button>
      {/if}
      <Button size="icon-sm" variant="ghost" onclick={toggleTheme} aria-label="Toggle theme">
        {#if dark}<SunIcon />{:else}<MoonIcon />{/if}
      </Button>
    </div>
  </header>

  {#if main.broken}
    <div class="bg-destructive px-4 py-1.5 text-sm text-white">
      main is broken after the last merge. {#if main.issue}<a class="underline" href={main.issue} target="_blank" rel="noreferrer">See the issue</a>{/if}
    </div>
  {/if}
  {#if error}<div class="bg-destructive/10 px-4 py-1.5 text-sm text-destructive">{error}</div>{/if}

  <main class="min-h-0 flex-1 overflow-y-auto">
    <div class="mx-auto max-w-[1200px] px-7 pt-5 pb-20 {density === 'compact' ? 'space-y-3.5' : 'space-y-5'}">
      {#each SECTIONS as s (s.key)}
        {@const list = shown.lists[s.key]}
        {@const n = s.key === "done" ? shown.doneTotal : list.length}
        {#if s.key !== "needs-you" || list.length}
          <section
            aria-label={s.label}
            ondragover={(e) => s.key === "in-progress" && e.dataTransfer?.types.includes("text/factory-issue") && e.preventDefault()}
            ondrop={(e) => {
              const id = e.dataTransfer?.getData("text/factory-issue");
              if (s.key === "in-progress" && id) (e.preventDefault(), start(id));
            }}
          >
            <button
              class="flex items-center gap-2 px-1 py-1.5 text-[13px] font-semibold {s.key === 'needs-you' ? 'text-destructive' : 'text-foreground/80'}"
              aria-expanded={!folded[s.key]}
              onclick={() => toggleSection(s.key)}
            >
              <ChevronDownIcon class="size-3.5 text-muted-foreground transition-transform {folded[s.key] ? '-rotate-90' : ''}" />
              {s.label}<span class="rounded-full bg-muted px-1.5 text-[11.5px] font-medium text-muted-foreground">{n}</span>
            </button>
            {#if !folded[s.key]}
              <div class="@container overflow-hidden rounded-lg border bg-card">
                {#each list as job (job.id)}
                  <JobRow {job} {density} onopen={() => (openId = job.id)} />
                {:else}
                  <div class="px-4 py-2.5 text-sm text-muted-foreground">Nothing here</div>
                {/each}
                {#if s.key === "done" && shown.cut}
                  <button class="w-full border-t px-4 py-2 text-left text-sm text-muted-foreground hover:bg-muted/50 hover:text-foreground" onclick={() => (showAll = true)}>
                    Show all {shown.doneTotal}
                  </button>
                {/if}
              </div>
            {/if}
          </section>
        {/if}
      {/each}
    </div>
  </main>
</div>

{#if toast}<div class="fixed right-4 bottom-4 rounded-md border bg-popover px-3 py-2 text-sm shadow-lg">{toast}</div>{/if}

<JobSheet job={openJob} {version} onclose={() => (openId = null)} />
<Backlog bind:open={backlogOpen} {jobs} onstart={start} />
