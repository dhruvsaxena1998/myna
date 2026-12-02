<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Badge } from "$lib/components/ui/badge";
  import BellIcon from "@lucide/svelte/icons/bell";
  import MoonIcon from "@lucide/svelte/icons/moon";
  import SunIcon from "@lucide/svelte/icons/sun";
  import InboxIcon from "@lucide/svelte/icons/inbox";
  import JobCard from "$lib/JobCard.svelte";
  import JobSheet from "$lib/JobSheet.svelte";
  import Backlog from "$lib/Backlog.svelte";
  import { api, COLUMNS, type Job, type Event } from "$lib/api";

  let jobs = $state<Job[]>([]);
  let feed = $state<Event[]>([]);
  let main = $state<{ broken?: boolean; issue?: string }>({});
  let error = $state("");
  let version = $state(0);
  let query = $state("");
  let openId = $state<Job["id"] | null>(null);
  let backlogOpen = $state(false);
  let toast = $state("");
  let dark = $state(document.documentElement.classList.contains("dark"));
  let notify = $state(typeof Notification !== "undefined" && Notification.permission === "granted");
  let seenWaiting = new Set<string>();

  async function load() {
    try {
      const r = await api.jobs();
      if (notify) {
        for (const j of r.jobs)
          if (j.waiting && !seenWaiting.has(`${j.id}:${j.waiting}`)) new Notification(`#${j.id} ${j.title ?? j.slug}`, { body: `Needs you: ${j.waiting}` });
      }
      seenWaiting = new Set(r.jobs.filter((j) => j.waiting).map((j) => `${j.id}:${j.waiting}`));
      ({ jobs, feed, main } = r);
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

  const match = (j: Job) => !query || `${j.id} ${j.title ?? j.slug}`.toLowerCase().includes(query.toLowerCase());
  const byColumn = $derived(
    Object.fromEntries(
      COLUMNS.map(({ key }) => {
        let list = jobs.filter((j) => j.column === key && match(j));
        if (key === "done") list = list.sort((a, b) => (b.stage_since ?? "").localeCompare(a.stage_since ?? "")).slice(0, query ? undefined : 10);
        return [key, list];
      }),
    ),
  );
  const weekAgo = Date.now() - 7 * 86_400_000;
  const stats = $derived({
    running: jobs.filter((j) => !["done", "needs-you"].includes(j.column)).length,
    waiting: jobs.filter((j) => j.column === "needs-you").length,
    merged: jobs.filter((j) => j.column === "done" && Date.parse(j.stage_since ?? "") > weekAgo).length,
  });
  const openJob = $derived(jobs.find((j) => j.id === openId) ?? null);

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
  <header class="flex flex-wrap items-center gap-3 border-b px-4 py-2">
    <h1 class="font-semibold">Factory</h1>
    <div class="flex gap-2 text-sm text-muted-foreground">
      <span><b class="text-foreground">{stats.running}</b> in progress</span>·
      <span><b class="text-foreground">{stats.waiting}</b> waiting on you</span>·
      <span><b class="text-foreground">{stats.merged}</b> merged this week</span>
    </div>
    <div class="ml-auto flex items-center gap-2">
      <Input placeholder="Filter by id or title" bind:value={query} class="h-8 w-56" />
      <Button size="sm" onclick={() => (backlogOpen = true)}><InboxIcon />Backlog</Button>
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

  <main class="grid min-h-0 flex-1 auto-cols-[minmax(13rem,1fr)] grid-flow-col gap-3 overflow-x-auto p-3">
    {#each COLUMNS as col}
      <section
        class="flex min-h-0 flex-col gap-2 rounded-xl p-2 {col.key === 'needs-you' ? 'bg-destructive/5 ring-1 ring-destructive/30' : 'bg-muted/40'}"
        aria-label={col.label}
        ondragover={(e) => col.key === "spec" && e.preventDefault()}
        ondrop={(e) => {
          const id = e.dataTransfer?.getData("text/factory-issue");
          if (col.key === "spec" && id) start(id);
        }}
      >
        <h2 class="flex items-center gap-2 px-1 text-sm font-medium">
          {col.label}<Badge variant="secondary">{byColumn[col.key].length}</Badge>
        </h2>
        <div class="flex min-h-0 flex-col gap-2 overflow-y-auto">
          {#each byColumn[col.key] as job (job.id)}
            <JobCard {job} onopen={() => (openId = job.id)} />
          {/each}
        </div>
      </section>
    {/each}
  </main>

  <footer class="flex gap-6 overflow-x-auto border-t px-4 py-1.5 font-mono text-xs whitespace-nowrap text-muted-foreground">
    {#each feed.slice(0, 8) as e}
      <span>{e.time.slice(11)} #{e.job} <b class="text-foreground">{e.actor}</b> {e.what}</span>
    {:else}
      <span>No activity yet. Start a job with /factory or from the Backlog.</span>
    {/each}
  </footer>
</div>

{#if toast}<div class="fixed right-4 bottom-12 rounded-md border bg-popover px-3 py-2 text-sm shadow-lg">{toast}</div>{/if}

<JobSheet job={openJob} {version} onclose={() => (openId = null)} />
<Backlog bind:open={backlogOpen} {jobs} onstart={start} />
