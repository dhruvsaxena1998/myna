<!-- The main window (docs/index.html `app()`): only what's built so far. Chat and Tags join the sidebar with their stories. -->
<script lang="ts">
  let { data } = $props();
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import ErrorState from "$lib/ErrorState.svelte";
  import History from "$lib/History.svelte";
  import Meeting from "$lib/Meeting.svelte";
  import Meetings from "$lib/Meetings.svelte";
  import type { Notes } from "$lib/MeetingNotes.svelte";
  import { writing, type Folder, type Pick, type Meeting as Row_, type Page, type Progress, type Running, type SttAsk, type SummaryRun, type CleanupRun } from "$lib/meetings";
  import AiLog from "$lib/AiLog.svelte";
  import Traces from "$lib/Traces.svelte";
  import Yours from "$lib/Yours.svelte";
  import { glassOn, syncGlass, type Look } from "$lib/look";
  import type { Row, Trace } from "$lib/trace";
  import type { Rules } from "$lib/Words.svelte";

  // svelte-ignore state_referenced_locally
  let look = $state<Look | null>(data.appearance.ok ? data.appearance.look : null);
  // svelte-ignore state_referenced_locally
  let rows = $state<Row[]>(data.traces?.ok ? data.traces.rows : []);
  // svelte-ignore state_referenced_locally
  let all = $state<Trace[]>(data.all?.ok ? data.all.traces : []);
  // svelte-ignore state_referenced_locally
  let words = $state(data.words);
  // svelte-ignore state_referenced_locally
  let meetings = $state<Row_[]>(data.meetings?.ok ? data.meetings.rows : []);
  // svelte-ignore state_referenced_locally
  let notes = $state<Notes>(data.notes);
  // svelte-ignore state_referenced_locally
  let running = $state<Running>(data.running);
  let progress = $state<Record<number, Progress>>({});
  let asking = $state<SttAsk | null>(null); // the pill asks Local or the saved Endpoint for a stopped meeting (#478)
  let unsaved = $state<Record<number, string>>({}); // why a meeting's pick on the pill wasn't kept, while its write-up runs (Q25)
  let summaries = $state<Record<number, SummaryRun>>({}); // kept here, so a run's progress survives leaving its page
  let cleanups = $state<Record<number, CleanupRun>>({}); // the same, for transcript cleanup
  let page = $state<Page | null>(null); // the open meeting, loaded before the view swaps so it never pops in
  let redoing = $state<number | null>(null); // the meeting whose page opens with Transcribe again's dialog open (Q30)
  let meetingError = $state("");
  let current = $state<"meetings" | "history" | "yours" | "nerds" | "ailog">("meetings");
  let fix = $state<number | null>(null);
  // Fix it on the pill: the dictation it rated 👎, with its "What did you mean?" open. The backend holds it until
  // taken, so a "fix" event missed while the page reloaded or slept still lands on load or on focus.
  async function takeFix() {
    const id = await invoke<number | null>("fix_take").catch(() => null);
    if (id === null) return;
    rows = await invoke<Row[]>("traces_list").catch(() => rows);
    (current = "history"), (fix = id);
  }
  $effect(() => {
    takeFix();
    const un = listen<number>("fix", takeFix);
    return () => void un.then((f) => f());
  });
  // Folders: the Inbox and each folder list their meetings; none picked is All meetings.
  let folders = $state<Folder[]>([]);
  let folder = $state<Pick>(null);
  let adding = $state(false); // New folder's name is being typed
  let folderName = $state("");
  const loadFolders = () => invoke<{ folders: Folder[] }>("folders_list").then((r) => (folders = r.folders ?? []), () => {});
  loadFolders();
  const refresh = () => (loadFolders(), invoke<Row_[]>("meetings_list").then((r) => (meetings = r), () => {}));
  const filed = (m: Row_) => folders.some((f) => f.id === m.folder);
  async function addFolder() {
    if (!adding) return; // Enter saves and the blur that follows must not save again
    adding = false;
    const name = folderName.trim();
    if (!name) return;
    meetingError = "";
    try {
      const id = await invoke<number>("folder_create", { name });
      await loadFolders(); // before it's picked: the list drops a pick it doesn't know
      (folder = id), (current = "meetings"), (page = null);
    } catch (err) {
      meetingError = String(err);
    }
  }
  const focusNow = (el: HTMLInputElement) => el.focus();
  async function include(ids: number[]) {
    meetingError = "";
    try {
      await invoke("segments_include", { ids });
      if (page) await openMeeting(page.id); // reload: the included lines' words come from the backend
    } catch (err) {
      meetingError = String(err);
    }
  }
  // `show`: switch to Meetings; a reload in the background leaves the user where they are. `redo`: open its
  // Transcribe again dialog too.
  async function openMeeting(id: number, show = true, redo = false) {
    if (show) redoing = redo ? id : null;
    try {
      page = await invoke<Page>("meeting_page", { id });
      meetingError = "";
    } catch (err) {
      if (page?.id !== id) page = null; // a reload that fails keeps the page open, saying why
      meetingError = String(err);
    }
    if (show) current = "meetings";
  }
  async function enable() {
    try {
      await invoke("meeting_set", { notes: { ...notes, on: true } });
      notes = { ...notes, on: true };
    } catch (err) {
      meetingError = String(err);
    }
  }
  async function retry(id: number, local = false) {
    meetingError = "";
    try {
      await invoke(local ? "meeting_local" : "meeting_retry", { id });
    } catch (err) {
      meetingError = String(err);
    }
  }
  const local = (id: number) => retry(id, true);
  $effect(() => {
    const un = [
      // The pill's Open and the menubar's Recent.
      listen<number>("meeting-open", ({ payload }) => openMeeting(payload)),
      listen<Running>("meeting-running", ({ payload }) => (running = payload)),
      listen<Progress>("meeting-notes", ({ payload }) => {
        const was = progress[payload.id]?.state;
        progress[payload.id] = payload;
        if (payload.state !== "transcribing") delete unsaved[payload.id]; // the notes are written, or failed: nothing left to warn about
        if (was === payload.state && payload.state === "transcribing") return;
        refresh().then(() => void (page?.id === payload.id && openMeeting(payload.id, false)));
      }),
      // A meeting recorded before echo handling was checked, and lines the speakers played into the mic were left out.
      listen<number>("meeting-echo", ({ payload }) => void refresh().then(() => void (page?.id === payload && openMeeting(payload, false)))),
      // A folder was suggested for a meeting, or suggesting failed.
      listen<number>("meeting-folder", ({ payload }) => void refresh().then(() => void (page?.id === payload && openMeeting(payload, false)))),
      // The Title model named a meeting.
      listen<number>("meeting-title", ({ payload }) => void refresh().then(() => void (page?.id === payload && openMeeting(payload, false)))),
      // A stopped meeting waits for a pick: it shows in the list, saying so, until the write-up's "meeting-notes". The
      // question's end reloads too: a Skip sends no "meeting-notes", and its meeting is now waiting for Write up.
      listen<SttAsk | null>("meeting-stt-ask", ({ payload }) => {
        const was = asking?.id;
        asking = payload;
        void refresh().then(() => void (payload === null && was !== undefined && page?.id === was && openMeeting(was, false)));
      }),
      listen<{ id: number; error: string }>("meeting-stt-unsaved", ({ payload }) => void (unsaved[payload.id] = payload.error)),
      listen<SummaryRun>("meeting-summary", ({ payload }) => { summaries[payload.id] = payload; }),
      listen<CleanupRun>("meeting-cleanup", ({ payload }) => {
        cleanups[payload.id] = payload;
        if (payload.state !== "reading" && page?.id === payload.id) openMeeting(payload.id, false); // the cleaned lines come from the backend
      }),
    ];
    // A note said before the listener above was in place (a launch's write-up) is read once it is (AC75). One for a
    // write-up that ended meanwhile isn't taken.
    Promise.all(un).then(() => invoke<Record<number, string>>("meeting_stt_unsaved")).then((notes) => {
      for (const [id, why] of Object.entries(notes)) if ((progress[+id]?.state ?? "transcribing") === "transcribing") unsaved[+id] ??= why;
    }, () => {}); // no notes: nothing to show
    return () => un.forEach((u) => void u.then((f) => f()));
  });
  // The meeting's source shows once Myna hears the call.
  $effect(() => {
    if (!running) return;
    const t = setInterval(() => invoke<Running>("meeting_running").then((r) => r && r.id === running?.id && (r.source !== running.source || r.mic !== running.mic) && (running = r), () => {}), 2000);
    return () => clearInterval(t);
  });

  // Stats for nerds is experimental: its entry shows only while it and Experimental features are on.
  const nerds = $derived(!!look?.experimental && look.nerds);
  const ailog = $derived(!!look?.experimental && look.ailog); // the AI log, the same way
  const view = $derived((current === "nerds" && !nerds) || (current === "ailog" && !ailog) ? "history" : current);
  // History lists what was said; a dictation that left no text has only its trace in Stats for nerds.
  const said = $derived(rows.filter((r) => r.text));

  // Settings changes the look while this window is open: follow it.
  $effect(() => {
    const un = listen<Look>("look", ({ payload }) => (look = payload));
    return () => void un.then((f) => f());
  });
  $effect(() => {
    void [look && glassOn(look), look?.glass, look?.accent]; // the backend picks the tint
    syncGlass(look);
  });

  // The window stays loaded while hidden: coming back to it picks up dictations made since.
  $effect(() => {
    const off = getCurrentWindow().onFocusChanged(({ payload }) => {
      if (!payload) return;
      takeFix();
      if (data.traces?.ok) invoke<Row[]>("traces_list").then((r) => (rows = r), () => {});
      if (data.all?.ok) invoke<Trace[]>("traces_all").then((r) => (all = r), () => {});
      refresh();
      invoke<Notes>("meeting_get").then((n) => (notes = n), () => {});
      invoke<Rules>("rules_get").then((r) => (words = r.settings.words), () => {});
    });
    return () => void off.then((f) => f());
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.metaKey && e.key === ",") {
      e.preventDefault();
      invoke("settings_open");
    }
  }
</script>

<svelte:window {onkeydown} />

{#snippet icon(d: string)}<svg class="ic" viewBox="0 0 24 24" aria-hidden="true">{@html d}</svg>{/snippet}

<div class="window">
  <nav class="sidebar" aria-label="Sidebar">
    <div class="titlebar" data-tauri-drag-region></div>
    <button class="nav" aria-current={view === "meetings" && folder === null} onclick={() => ((current = "meetings"), (page = null), (folder = null))}>
      {@render icon('<rect x="4" y="5" width="16" height="15" rx="2.5"/><path d="M4 10h16M9 3.5v3M15 3.5v3"/>')}<span class="label">All meetings</span><span class="count">{meetings.filter((m) => !writing(m)).length}</span>
    </button>
    <button class="nav" aria-current={view === "history"} onclick={() => (current = "history")}>
      {@render icon('<rect x="5" y="5" width="14" height="16" rx="2"/><path d="M9 5V3.5h6V5M9 11h6M9 15h4"/>')}<span class="label">Voice typing history</span><span class="count">{said.length}</span>
    </button>
    <button class="nav" aria-current={view === "yours"} onclick={() => (current = "yours")}>
      {@render icon('<path d="M3 17l5-5 4 4 8-9"/><path d="M15 7h5v5"/>')}<span class="label">Your dictation</span>
    </button>
    {#if nerds}
      <button class="nav" aria-current={view === "nerds"} onclick={() => (current = "nerds")}>
        {@render icon('<path d="M5 20V11M12 20V5M19 20v-6"/>')}<span class="label">Stats for nerds</span>
      </button>
    {/if}
    {#if ailog}
      <button class="nav" aria-current={view === "ailog"} onclick={() => (current = "ailog")}>
        {@render icon('<path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01"/>')}<span class="label">AI log</span>
      </button>
    {/if}
    {#if data.meetings?.ok && notes.on}
      <!-- Folders (story 11). A meeting dragged from the list drops on a row here: `data-folder` is where it goes. -->
      <div class="group" role="group" aria-labelledby="fold-h">
        <div class="ghead"><span id="fold-h">Folders</span>
          <button class="add" aria-label="New folder" title="New folder" onclick={() => ((folderName = ""), (adding = true))}>{@render icon('<path d="M12 6v12M6 12h12"/>')}</button>
        </div>
        <button class="nav" data-folder="inbox" aria-current={view === "meetings" && folder === "inbox"} onclick={() => ((current = "meetings"), (page = null), (folder = "inbox"))}>
          {@render icon('<path d="M4 13l2.5-7h11L20 13v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-5z"/><path d="M4 13h4.5a3.5 3.5 0 0 0 7 0H20"/>')}<span class="label">Inbox</span><span class="count">{meetings.filter((m) => !writing(m) && !filed(m)).length}</span>
        </button>
        {#each folders as f (f.id)}
          <button class="nav" data-folder={f.id} aria-current={view === "meetings" && folder === f.id} onclick={() => ((current = "meetings"), (page = null), (folder = f.id))}>
            {@render icon('<path d="M4 7.5A1.5 1.5 0 0 1 5.5 6h4l2 2h7A1.5 1.5 0 0 1 20 9.5v7A1.5 1.5 0 0 1 18.500 18h-13A1.5 1.5 0 0 1 4 16.500v-9z"/>')}<span class="label">{f.name}</span><span class="count">{f.count}</span>
          </button>
        {/each}
        {#if adding}
          <input class="fname" aria-label="Folder name" placeholder="Folder name" maxlength="60" bind:value={folderName} use:focusNow onblur={addFolder}
            onkeydown={(e) => { if (e.key === "Enter") addFolder(); else if (e.key === "Escape") adding = false; }} />
        {/if}
      </div>
    {/if}
    <div class="foot">
      <button class="nav" onclick={() => invoke("settings_open")}>
        {@render icon('<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>')}<span class="label">Settings</span><kbd>⌘,</kbd>
      </button>
    </div>
  </nav>

  <main>
    {#if !data.storage.ok}
      <header data-tauri-drag-region><h1>Myna</h1></header>
      <div class="content"><ErrorState title="Myna couldn't open its data folder" message={data.storage.error} /></div>
    {:else if view === "ailog"}
      <AiLog />
    {:else if view === "meetings" && data.meetings?.ok === false}
      <header data-tauri-drag-region><h1>All meetings</h1></header>
      <div class="content"><ErrorState title="Myna couldn't read your meetings" message={data.meetings.error} /></div>
    {:else if view === "meetings" && page}
      {#key page.id}<Meeting {page} {folders} onmoved={() => refresh().then(() => page && openMeeting(page.id, false))} progress={progress[page.id]} {asking} unsaved={unsaved[page.id]} redoFirst={redoing === page.id} summary={summaries[page.id]} cleanup={cleanups[page.id]} error={meetingError} onback={() => ((page = null), (meetingError = ""))} onretry={retry} onlocal={local} oninclude={include} onreload={() => openMeeting(page!.id)} ondelete={() => ((page = null), refresh())} />{/key}
    {:else if view === "meetings"}
      <Meetings {meetings} {folders} {folder} onpick={(f) => (folder = f)} {running} {progress} {asking} on={notes.on} error={meetingError} onenable={enable} onopen={openMeeting} onredo={(id) => openMeeting(id, true, true)} onretry={retry} onlocal={local} onchange={refresh}
        onstart={() => invoke("meeting_toggle")} onstop={() => invoke("meeting_toggle")} />
    {:else if !data.traces?.ok || ((view === "nerds" || view === "yours") && !data.all?.ok)}
      {@const failed = !data.traces?.ok ? data.traces : data.all}
      <header data-tauri-drag-region><h1>{view === "nerds" ? "Stats for nerds" : view === "yours" ? "Your dictation" : "Voice typing history"}</h1></header>
      <div class="content"><ErrorState title="Myna couldn't read your dictations" message={failed?.ok === false ? failed.error : ""} /></div>
    {:else if view === "yours"}
      <Yours traces={all} />
    {:else if view === "nerds"}
      <Traces bind:traces={all} {words} onclear={() => (rows = [])} />
    {:else}
      <History bind:rows {said} bind:fix onclear={() => (all = [])} />
    {/if}
  </main>
</div>

<style>
  /* Same frame as the Settings window: native vibrancy behind a tinted sidebar panel and a content panel. */
  .window { display: grid; grid-template-columns: var(--w-sidebar) minmax(0, 1fr); gap: var(--win-inset);
    height: 100vh; box-sizing: border-box; padding: var(--win-inset); }
  .sidebar { display: flex; flex-direction: column; gap: 2px; padding: 0 var(--sp-2) var(--sp-2); border-radius: var(--r-xl); background: var(--mat-sidebar); box-shadow: inset 0 0 0 .5px var(--edge); }
  :global(html[data-liquid]) main { box-shadow: inset 0 0 0 .5px var(--edge); }
  .titlebar { height: var(--h-titlebar); flex: none; }
  .nav { display: flex; align-items: center; gap: var(--sp-2); width: 100%; height: var(--h-row); padding: 0 var(--sp-2); border: 0; border-radius: var(--r-md);
    background: none; color: inherit; font: inherit; text-align: left; }
  .nav:hover { background: var(--fill-hover); }
  .nav:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: -2px; }
  /* As the Settings sidebar: stronger than --accent-soft-strong on see-through material, solid on Liquid Glass. */
  .nav[aria-current="true"] { background: color-mix(in srgb, var(--accent) 28%, transparent); }
  .nav[aria-current="true"] .ic { color: var(--accent-text); }
  :global(html[data-liquid]) .nav[aria-current="true"] { background: var(--accent); color: var(--on-accent); }
  :global(html[data-liquid]) .nav[aria-current="true"] .ic, :global(html[data-liquid]) .nav[aria-current="true"] .count { color: var(--on-accent); }
  .ic { width: 16px; height: 16px; flex: none; stroke: currentColor; fill: none; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; color: var(--text-2); }
  .label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .count, kbd { color: var(--text-3); font: inherit; font-size: var(--fs-footnote); font-variant-numeric: tabular-nums; }
  .foot { margin-top: auto; }
  .group { display: flex; flex-direction: column; gap: 2px; margin-top: var(--sp-3); min-height: 0; overflow: hidden auto; scrollbar-width: none; }
  .ghead { display: flex; align-items: center; height: 24px; padding: 0 var(--sp-1) 0 var(--sp-2); color: var(--text-3); font-size: var(--fs-footnote); font-weight: var(--fw-semibold); }
  .ghead span { flex: 1; }
  .add { display: grid; place-items: center; width: 22px; height: 22px; padding: 0; border: 0; border-radius: var(--r-sm); background: none; color: inherit; }
  .add:hover { background: var(--fill-hover); }
  .add:focus-visible, .fname:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: -2px; }
  .fname { box-sizing: border-box; width: 100%; height: var(--h-row); padding: 0 var(--sp-2); border: 0; border-radius: var(--r-md); background: var(--bg-raised); box-shadow: inset 0 0 0 .5px var(--line-strong); color: var(--text); font: inherit; }
  /* A meeting is being dragged over this row (set by the list while it drags). */
  .nav:global([data-drop]) { background: color-mix(in srgb, var(--accent) 28%, transparent); box-shadow: inset 0 0 0 1.5px var(--accent); }
  main { display: grid; grid-template-rows: auto minmax(0, 1fr); min-height: 0; border-radius: var(--r-xl); background: var(--bg-content); box-shadow: var(--shadow-panel); overflow: hidden; }
  main > :global(header) { height: var(--h-toolbar); display: flex; align-items: center; gap: var(--sp-2); padding: 0 var(--sp-5); }
  main > :global(header h1) { pointer-events: none; margin: 0; white-space: nowrap; font-size: var(--fs-title2); line-height: var(--lh-title2); font-weight: var(--fw-semibold); }
  main > :global(.content) { position: relative; padding: 0 var(--sp-5) var(--sp-5); overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-strong) transparent; }
</style>
