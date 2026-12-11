<!-- Meetings (docs/index.html `meetingsList()`): recorded meetings by day, with the live card while one records or is written up. -->
<script lang="ts" module>
  // The search outlives the list, so opening a meeting it found and coming back keeps it.
  let q = $state("");
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import ClearAll from "./ClearAll.svelte";
  import ErrorState from "./ErrorState.svelte";
  import { clock, dayHead, left, meta, writing, type Folder, type Meeting, type Pick, type Progress, type Running, type SttAsk } from "./meetings";

  // `onchange`: a meeting was renamed or deleted, so the list reloads. `onredo`: Transcribe again on a meeting whose pick
  // can't be read, which opens its page with that dialog open (#478, Q30).
  // `folder`: the sidebar's pick (none is every meeting), `onpick` changes it.
  let { meetings, folders = [], folder = null, onpick = () => {}, running, progress, asking = null, on, error, onstart, onstop, onenable, onopen, onredo, onretry, onlocal, onchange }: {
    meetings: Meeting[]; folders?: Folder[]; folder?: Pick; onpick?: (f: Pick) => void; running: Running; progress: Record<number, Progress>; asking?: SttAsk | null; on: boolean; error: string;
    onstart: () => void; onstop: () => void; onenable: () => void; onopen: (id: number) => void; onredo: (id: number) => void; onretry: (id: number) => void; onlocal: (id: number) => void; onchange: () => void;
  } = $props();

  let editing = $state<number | null>(null); // the row whose name is being typed
  let name = $state("");
  let deleting = $state<number | null>(null); // the row asking "Delete this meeting?"
  let failed = $state("");
  async function act(cmd: string, args: Record<string, unknown>) {
    failed = "";
    try {
      await invoke(cmd, args);
      onchange();
    } catch (err) {
      failed = String(err);
    }
  }
  function rename(m: Meeting) {
    if (editing !== m.id) return; // Enter saves and the blur that follows must not save again
    editing = null;
    if (name.trim() && name.trim() !== m.title) act("meeting_rename", { id: m.id, title: name });
  }
  const focus = (el: HTMLInputElement) => (el.focus(), el.select());

  // Folders (story 11). A folder that's gone counts as the Inbox, as the backend has it.
  const here = $derived(typeof folder === "number" ? folders.find((f) => f.id === folder) : undefined);
  $effect(() => { if (typeof folder === "number" && !here) onpick(null); }); // the folder showing was deleted, the last one too
  const filed = (m: Meeting) => folders.find((f) => f.id === m.folder);
  const heading = $derived(folder === null ? "All meetings" : folder === "inbox" ? "Inbox" : (here?.name ?? "All meetings"));
  const move = (id: number, to: number | null) => act("meeting_move", { id, folder: to });
  let naming = $state(false); // the folder's name is being typed
  let fname = $state("");
  let removing = $state(false); // "Delete this folder?"
  function renameFolder() {
    if (!naming) return;
    naming = false;
    if (here && fname.trim() && fname.trim() !== here.name) act("folder_rename", { id: here.id, name: fname });
  }
  $effect(() => { void folder; (naming = false), (removing = false); });

  // Dragging a row onto a folder in the sidebar (its rows carry `data-folder`). Pointer events, as the providers'
  // reorder grip: the WebView's own drag and drop is taken by the window for dropped files.
  let drag = $state<{ id: number; title: string; x: number; y: number; over: Element | null; moved: boolean } | null>(null);
  let dragged = false; // the click that ends a drag mustn't open the meeting
  function dragStart(e: PointerEvent, m: Meeting) {
    if (e.button !== 0 || !folders.length || (e.target as Element).closest("input, select, .acts, .btn, .hint button")) return;
    drag = { id: m.id, title: m.title, x: e.clientX, y: e.clientY, over: null, moved: false };
  }
  function dragMove(e: PointerEvent) {
    if (!drag) return;
    if (!drag.moved && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 6) return;
    const over = document.elementFromPoint(e.clientX, e.clientY)?.closest("[data-folder]") ?? null;
    if (over !== drag.over) (drag.over?.removeAttribute("data-drop"), over?.setAttribute("data-drop", ""));
    drag = { ...drag, x: e.clientX, y: e.clientY, over, moved: true };
  }
  function dragEnd() {
    if (!drag) return;
    const { id, over, moved } = drag;
    over?.removeAttribute("data-drop");
    drag = null;
    if (!moved) return;
    dragged = true;
    setTimeout(() => (dragged = false));
    const to = over?.getAttribute("data-folder");
    if (to) move(id, to === "inbox" ? null : +to);
  }
  const focusOn = (el: HTMLElement) => el.focus();

  // One tick a second drives the recording's timer, and the countdown of the pill's question after a stop (#478).
  let now = $state(Date.now());
  $effect(() => {
    if (!running && !asking) return;
    now = Date.now();
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });

  // A meeting being written up shows as its card, not a row, so finishing swaps one block for one of the same height.
  const busy = $derived(meetings.filter(writing));
  // Search: the backend matches titles, transcripts, speakers and summaries; null shows every meeting.
  let found = $state<Set<number> | null>(null);
  let search = $state<HTMLInputElement>();
  $effect(() => {
    const query = q.trim();
    void meetings; // a meeting written up or deleted while searching
    if (!query) return void (found = null);
    invoke<number[]>("meetings_search", { q: query }).then((ids) => q.trim() === query && (found = new Set(ids)), (err) => (failed = String(err)));
  });
  const all = $derived(meetings.filter((m) => !writing(m) && (folder === null || (folder === "inbox" ? !filed(m) : m.folder === folder))));
  const listed = $derived(found ? all.filter((m) => found!.has(m.id)) : all);
  const groups = $derived.by(() => {
    const out: { head: string; sub: string; items: Meeting[] }[] = [];
    for (const m of listed) {
      const [head, sub] = dayHead(m.started);
      const g = out.at(-1);
      g && g.head === head && g.sub === sub ? g.items.push(m) : out.push({ head, sub, items: [m] });
    }
    return out;
  });
  // "/" and ⌘F focus the search, as in History.
  function onkeydown(e: KeyboardEvent) {
    const typing = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;
    if (search && ((e.key === "/" && !typing && !e.metaKey && !e.ctrlKey) || (e.key === "f" && e.metaKey && !e.shiftKey && !e.altKey))) {
      e.preventDefault();
      search.focus();
      search.select();
    }
  }
  const percent = (id: number) => Math.round((progress[id]?.progress ?? 0) * 100);
</script>

<svelte:window {onkeydown} onpointermove={dragMove} onpointerup={dragEnd} onpointercancel={dragEnd} />

{#if drag?.moved}<div class="ghost" style:left="{drag.x + 12}px" style:top="{drag.y + 8}px" aria-hidden="true">{drag.title}</div>{/if}

{#snippet icon(d: string)}<svg class="ic" viewBox="0 0 24 24" aria-hidden="true">{@html d}</svg>{/snippet}

<header data-tauri-drag-region>
  {#if naming && here}
    <input class="name hname" aria-label="Folder name" maxlength="60" bind:value={fname} use:focus onblur={renameFolder}
      onkeydown={(e) => { if (e.key === "Enter") renameFolder(); else if (e.key === "Escape") naming = false; }} />
  {:else}
    <h1>{heading}</h1>
  {/if}
  {#if here && !naming}
    {#if removing}
      <span class="ask">Delete this folder? Its meetings go back to the Inbox.</span>
      <button class="btn" use:focusOn onclick={() => (removing = false)} onkeydown={(e) => e.key === "Escape" && (removing = false)}>Cancel</button>
      <button class="btn danger" onclick={() => ((removing = false), act("folder_delete", { id: here.id }))} onkeydown={(e) => e.key === "Escape" && (removing = false)}>Delete</button>
    {:else}
      <button class="icon" aria-label="Rename folder" title="Rename folder" onclick={() => ((fname = here.name), (naming = true))}>{@render icon('<path d="M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4"/>')}</button>
      <button class="icon" aria-label="Delete folder" title="Delete folder" onclick={() => (removing = true)}>{@render icon('<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>')}</button>
    {/if}
  {/if}
  <span class="grow"></span>
  {#if on && all.length}
    <label class="search">
      {@render icon('<circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/>')}
      <input bind:this={search} bind:value={q} type="search" placeholder="Search meetings" aria-label="Search meetings" autocomplete="off" spellcheck="false"
        onkeydown={(e) => { if (e.key === "Escape" && q) { e.preventDefault(); q = ""; } }} />
      <kbd aria-hidden="true">/</kbd>
    </label>
  {/if}
  {#if on && all.length && !q.trim() && folder === null}
    <ClearAll count={all.length} onclear={onchange} ask="Delete every meeting, with its transcript, summaries and audio? This can’t be undone." clear={() => invoke("meeting_delete", { id: null })} />
  {/if}
  {#if on && !running}
    <button class="btn primary" aria-label="Start notes" disabled={busy.length > 0} title={busy.length ? "Wait until the last meeting’s notes are written up" : undefined} onclick={onstart}>
      {@render icon('<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>')}Start notes
    </button>
  {/if}
</header>
<div class="content">
  {#if error}<ErrorState title="Myna couldn't open that meeting" message={error} />{/if}
  {#if failed}<p class="err" role="status">{failed}</p>{/if}
  {#if !on}
    <div class="empty">
      <h2>Meeting notes are off</h2>
      <p>Turn them on to record your calls and get notes, a summary and answers to your questions. Myna will ask for permission to hear your calls first.</p>
      <button class="btn primary" onclick={onenable}>Turn on meeting notes</button>
    </div>
  {:else}
    {#if running}
      {@const paused = running.mic === "paused"}
      <section class="card rec" class:paused aria-label={paused ? "Meeting recording paused" : "Meeting recording in progress"}>
        <div class="main"><span class="label"><span class="dot" aria-hidden="true"></span>{paused ? "Paused" : "Recording"}{running.source ? ` · ${running.source}` : ""}</span><span class="time">{clock(now - running.started)}</span></div>
        <span class="lvl" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></span>
        <span class="mic">{@render icon('<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>')}{running.words}</span>
        <span class="grow"></span>
        <button class="btn" onclick={() => act("meeting_pause", { paused: !paused })}>
          {@render icon(paused ? '<path d="M8 5.5v13l10.5-6.5z"/>' : '<path d="M9 6v12M15 6v12"/>')}{paused ? "Resume" : "Pause"}
        </button>
        <button class="btn danger" onclick={onstop}>{@render icon('<rect x="7" y="7" width="10" height="10" rx="2"/>')}Stop</button>
      </section>
    {/if}
    {#each busy as m (m.id)}
      <section class="card" role="status">
        {#if asking?.id === m.id}
          <span class="dot idle" aria-hidden="true"></span><span class="strong">Waiting for your pick on the pill <span aria-hidden="true">· {left(asking.at, now)} s</span></span>
        {:else}
          <span class="dot idle" aria-hidden="true"></span><span class="strong">Writing up your notes…</span>
          <span class="sub">{percent(m.id)}%</span>
        {/if}
      </section>
    {/each}
    {#if groups.length}
      {#each groups as g, i}
        <section aria-labelledby="dg-{i}">
          <h2 id="dg-{i}"><span>{g.head}</span>{#if g.sub}<span class="dsub">{g.sub}</span>{/if}</h2>
          <ul>
            {#each g.items as m (m.id)}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions (dragging onto a folder; Move to does the same from the keyboard) -->
              <li onpointerdown={(e) => dragStart(e, m)} class:lifted={drag?.moved && drag.id === m.id}>
                <div class="body">
                  {#if editing === m.id}
                    <input class="name" aria-label="Meeting name" maxlength="200" bind:value={name} use:focus onblur={() => rename(m)}
                      onkeydown={(e) => { if (e.key === "Enter") rename(m); else if (e.key === "Escape") editing = null; }} />
                  {:else}
                    <button class="title" onclick={() => !dragged && onopen(m.id)}>{m.title}</button>
                  {/if}
                  {#if m.state === "failed"}
                    <span class="meta" class:fail={!m.skipped}>{m.failure ?? "Myna couldn't write up this meeting."}</span>
                  {:else}
                    <span class="meta">{meta(m)}{folder === null && filed(m) ? ` · ${filed(m)!.name}` : ""}</span>
                  {/if}
                  {#if !filed(m) && m.hint?.folder && folders.some((f) => f.id === m.hint!.folder)}
                    {@const to = folders.find((f) => f.id === m.hint!.folder)!}
                    <span class="hint">Suggested folder: <b>{to.name}</b>
                      <button onclick={() => move(m.id, to.id)}>Move</button>
                      <button aria-label="Dismiss the suggestion" title="Dismiss" onclick={() => act("folder_hint_dismiss", { id: m.id })}>{@render icon('<path d="M7 7l10 10M17 7L7 17"/>')}</button>
                    </span>
                  {:else if !filed(m) && m.hint?.error}
                    <span class="hint fail" title={m.hint.error}>Couldn’t suggest a folder
                      <button onclick={() => act("folder_suggest", { id: m.id })}>Retry</button>
                      <button aria-label="Dismiss the suggestion" title="Dismiss" onclick={() => act("folder_hint_dismiss", { id: m.id })}>{@render icon('<path d="M7 7l10 10M17 7L7 17"/>')}</button>
                    </span>
                  {/if}
                </div>
                {#if m.incomplete}<button class="btn" onclick={() => onlocal(m.id)}>Transcribe locally</button>{/if}
                {#if m.state === "failed" && m.unread_pick}<button class="btn" aria-haspopup="dialog" onclick={() => onredo(m.id)}>Transcribe again</button>
                {:else if m.state === "failed"}<button class="btn" onclick={() => onretry(m.id)}>{m.skipped ? "Write up" : "Try again"}</button>{/if}
                {#if deleting === m.id}
                  <span class="ask">Delete this meeting and its audio?</span>
                  <!-- Takes focus from the Delete icon it replaced; Esc cancels, like Clear all. -->
                  <button class="btn" use:focusOn onclick={() => (deleting = null)} onkeydown={(e) => e.key === "Escape" && (deleting = null)}>Cancel</button>
                  <button class="btn danger" onclick={() => ((deleting = null), act("meeting_delete", { id: m.id }))} onkeydown={(e) => e.key === "Escape" && (deleting = null)}>Delete</button>
                {:else if editing !== m.id}
                  <span class="acts">
                    {#if folders.length}
                      <select class="select" aria-label="Move to" title="Move to" value={String(filed(m)?.id ?? "")} onchange={(e) => move(m.id, e.currentTarget.value ? +e.currentTarget.value : null)}>
                        <option value="">Inbox</option>
                        {#each folders as f (f.id)}<option value={String(f.id)}>{f.name}</option>{/each}
                      </select>
                    {/if}
                    <button class="icon" aria-label="Rename" title="Rename" onclick={() => ((name = m.title), (editing = m.id))}>{@render icon('<path d="M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4"/>')}</button>
                    <button class="icon" aria-label="Delete" title="Delete" onclick={() => (deleting = m.id)}>{@render icon('<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>')}</button>
                  </span>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    {:else if q.trim() && found}
      <div class="empty">
        <h2>No matches</h2>
        <p>Search looks in titles, what was said, speakers’ names and summaries.</p>
        <button class="btn" onclick={() => { q = ""; search?.focus(); }}>Clear search</button>
      </div>
    {:else if folder !== null && !q.trim()}
      <div class="empty">
        <h2>{folder === "inbox" ? "Nothing in the Inbox" : `Nothing in ${heading} yet`}</h2>
        <p>{folder === "inbox" ? "Every meeting is filed in a folder." : "Drag a meeting onto this folder in the sidebar, or use Move to on its row."}</p>
      </div>
    {:else if !running && !busy.length && !q.trim()}
      <div class="empty">
        <h2>No meetings yet</h2>
        <p>Press Start notes, or use your shortcut from any app, and Myna writes up the call when it ends. The audio stays on this Mac.</p>
      </div>
    {/if}
  {/if}
</div>

<style>
  .grow { flex: 1; }
  .search { flex: 0 1 220px; min-width: 120px; }
  .search kbd { position: absolute; right: 8px; padding: 1px 6px; border-radius: 5px; font: 500 11px/1.4 var(--font); color: var(--text-3); box-shadow: inset 0 0 0 .5px var(--line-strong); pointer-events: none; }
  .search input:focus + kbd, .search input:not(:placeholder-shown) + kbd { display: none; }
  .ic { width: 16px; height: 16px; flex: none; stroke: currentColor; fill: none; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .btn { display: inline-flex; align-items: center; justify-content: center; gap: var(--sp-1h); height: var(--h-ctl); padding: 0 14px; border: 0; border-radius: var(--r-full); flex: none;
    background: var(--fill-control); box-shadow: inset 0 0 0 .5px var(--line-strong); color: var(--text); font: inherit; }
  .btn:hover:not(:disabled) { background: color-mix(in srgb, var(--fill-control) 85%, var(--text)); }
  .btn:disabled { color: var(--text-disabled); }
  .btn:focus-visible, .title:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .btn.primary { background: var(--accent); color: var(--on-accent); box-shadow: var(--shadow-solid); }
  .btn.primary:hover:not(:disabled) { background: color-mix(in srgb, var(--accent) 88%, black); }
  .btn.primary:disabled { background: var(--fill-control); color: var(--text-disabled); box-shadow: inset 0 0 0 .5px var(--line-strong); }
  .btn.danger { background: var(--danger); color: var(--on-solid); box-shadow: var(--shadow-solid); }
  .btn.danger:hover { background: color-mix(in srgb, var(--danger) 88%, black); }

  h2 { display: flex; align-items: baseline; gap: var(--sp-2); margin: var(--sp-4) 0 var(--sp-2); font-size: var(--fs-body); line-height: var(--lh-body); font-weight: var(--fw-semibold); }
  .dsub { font-weight: var(--fw-regular); font-size: var(--fs-footnote); color: var(--text-3); }
  ul { list-style: none; margin: 0; padding: 0; border-radius: var(--r-xl); background: var(--bg-inset); box-shadow: inset 0 0 0 .5px var(--line); overflow: hidden; }
  li { position: relative; display: flex; align-items: center; gap: var(--sp-3); min-height: 52px; padding: var(--sp-3) var(--sp-4); box-sizing: border-box; }
  li + li::before { content: ""; position: absolute; top: 0; left: var(--sp-4); right: 0; height: 1px; transform: scaleY(.5); transform-origin: top; background: var(--line); }
  li:hover { background: var(--fill-hover); }
  .body { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .title { justify-self: start; max-width: 100%; padding: 0; border: 0; background: none; color: inherit; font: inherit; font-weight: var(--fw-semibold); text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  /* The whole row opens the meeting; the button is its keyboard and screen reader target. */
  .title::after { content: ""; position: absolute; inset: 0; }
  li .btn, .acts, .name { position: relative; z-index: 1; }
  .name { width: 100%; box-sizing: border-box; height: var(--h-ctl); padding: 0 var(--sp-2); margin-left: calc(-1 * var(--sp-2)); border: 0; border-radius: var(--r-md);
    background: var(--bg-raised); box-shadow: inset 0 0 0 .5px var(--line-strong); color: var(--text); font: inherit; font-weight: var(--fw-semibold); }
  .name:focus-visible, .icon:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  /* Space is kept while hidden, so a row never reflows on hover (as in Voice typing history). */
  .acts { display: flex; gap: 2px; flex: none; opacity: 0; transition: opacity var(--dur) var(--ease-out); }
  li:hover .acts, li:focus-within .acts { opacity: 1; }
  .icon { width: var(--h-ctl); height: var(--h-ctl); display: grid; place-items: center; border: 0; border-radius: var(--r-md); background: none; color: var(--text-2); }
  .icon:hover { background: var(--fill-hover); }
  .ask { color: var(--text-2); font-size: var(--fs-footnote); }
  .err { margin: var(--sp-2) 0 0; color: var(--danger-text); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .meta { color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); font-variant-numeric: tabular-nums; }
  .meta.fail { color: var(--danger-text); user-select: text; }

  .card { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-3) var(--sp-4); min-height: 52px; box-sizing: border-box; margin-top: var(--sp-2); padding: var(--sp-3) var(--sp-4); border-radius: var(--r-xl);
    background: var(--bg-inset); box-shadow: inset 0 0 0 .5px var(--line); }
  .card.rec { padding: var(--sp-4) var(--sp-5); background: color-mix(in srgb, var(--rec) 9%, var(--bg-content)); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--rec) 30%, transparent); }
  .strong { font-weight: var(--fw-semibold); }
  .sub { color: var(--text-3); font-size: var(--fs-footnote); font-variant-numeric: tabular-nums; }
  .main { display: grid; gap: 2px; }
  .label { display: flex; align-items: center; gap: var(--sp-2); font-weight: var(--fw-semibold); }
  .time { font-size: var(--fs-title2); line-height: 1.15; font-weight: var(--fw-semibold); font-variant-numeric: tabular-nums; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--rec); flex: none; animation: pulse 1.6s ease-in-out infinite; }
  .dot.idle, .paused .dot { background: var(--text-3); animation: none; }
  .paused .lvl { color: var(--text-3); }
  .paused .lvl i { animation: none; transform: scaleY(.3); }
  .lvl { display: flex; align-items: center; gap: 2px; height: 22px; color: var(--rec); }
  .lvl i { width: 3px; height: 22px; border-radius: 2px; background: currentColor; animation: lvl .9s ease-in-out infinite; }
  .lvl i:nth-child(2) { animation-delay: .15s; } .lvl i:nth-child(3) { animation-delay: .3s; } .lvl i:nth-child(4) { animation-delay: .45s; } .lvl i:nth-child(5) { animation-delay: .6s; }
  .mic { display: inline-flex; align-items: center; gap: 6px; color: var(--text-2); }
  @keyframes lvl { 0%, 100% { transform: scaleY(.3); } 50% { transform: scaleY(1); } }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: .4; } }

  .hname { width: 260px; margin-left: 0; }
  header .icon { flex: none; }
  .acts { align-items: center; }
  .acts .select { max-width: 150px; }
  li.lifted { opacity: .5; }
  .ghost { position: fixed; z-index: var(--z-menu, 50); max-width: 260px; padding: 4px 10px; border-radius: var(--r-md); background: var(--accent); color: var(--on-accent); font-weight: var(--fw-semibold);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis; box-shadow: var(--shadow-menu); pointer-events: none; }
  /* DESIGN.md › Colour: a suggestion wears --accent-soft. Above the row's click target, like its buttons. */
  .hint { position: relative; z-index: 1; justify-self: start; display: inline-flex; align-items: center; gap: var(--sp-1h); margin-top: 2px; padding: 2px 4px 2px 10px; border-radius: var(--r-full);
    background: var(--accent-soft); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .hint.fail { background: var(--fill-field); color: var(--text-2); }
  .hint button { display: inline-grid; place-items: center; height: 20px; min-width: 20px; padding: 0 8px; border: 0; border-radius: var(--r-full); background: none; color: var(--accent-text); font: inherit; font-weight: var(--fw-semibold); }
  .hint button:hover { background: var(--fill-hover); }
  .hint button:focus-visible { outline: 2px solid var(--focus-ring); }
  .hint button[aria-label] { padding: 0; color: var(--text-2); }
  .hint .ic { width: 12px; height: 12px; }

  .empty { padding: var(--sp-6) var(--sp-4); text-align: center; }
  .empty h2 { display: block; margin: 0 0 var(--sp-1); font-size: var(--fs-title3); line-height: var(--lh-title3); }
  .empty p { margin: 0 auto var(--sp-3); max-width: 42ch; color: var(--text-2); font-size: var(--fs-body); }
</style>
