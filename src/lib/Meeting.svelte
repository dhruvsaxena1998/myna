<!-- One meeting (docs/index.html `detail()`, `summaryDoc()`, `regenPop()`): the Summary is the document; the transcript opens beside it. -->
<script lang="ts" module>
  import MarkdownIt from "markdown-it";

  type Ask = { template: string; prompt: string; provider: number; model: string };
  type Template = { id: string; name: string; text: string };
  // Each meeting's last run, for Try again: kept when the page is left.
  const asks = new Map<number, Ask>();

  // The model writes the Markdown: html: false escapes raw HTML, and links and images stay the text it wrote.
  const md = new MarkdownIt({ html: false }).disable(["link", "autolink", "image", "reference"]);
  const text = md.renderer.rules.text!;
  md.renderer.rules.text = (...a) =>
    text(...a).replace(/\[(\d{2}):(\d{2}):(\d{2})\]/g, (t, h, m, s) => `<button type="button" class="ts" data-ms="${((+h * 60 + +m) * 60 + +s) * 1000}" aria-label="Show ${t.slice(1, -1)} in the transcript">${t.slice(1, -1)}</button>`);
  /** The Summary as HTML, each `[hh:mm:ss]` a button that opens the transcript there. */
  const render = (src: string) => md.render(src);
</script>

<script lang="ts">
  import { convertFileSrc, invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { tick, untrack } from "svelte";
  import type { Ai, Model } from "./AiProviders.svelte";
  import AskPanel from "./AskPanel.svelte";
  import HostPill from "./HostPill.svelte";
  import { press } from "./press";
  import type { Model as LocalModel, Task } from "./models";
  import { changes, clips, clock, dayHead, groups, hm, left, meta, sentText, writing, type CleanupRun, type Cost, type Folder, type Page, type Progress, type SttAsk, type SttPick, type SummaryRun, type Version } from "./meetings";

  // `onreload`: the page's lines changed in the backend (a speaker renamed), so it reads them again.
  // `error`: why something the main window did for this page (Include, Try again, a reload) failed.
  // `ondelete`: the meeting is gone, so the page closes.
  // `folders` and `onmoved`: Move to in the bar, and the suggested folder under the title (story 11).
  // `asking`: the pill's question after a stop, when it is about this meeting; `unsaved`: why its pick there wasn't kept (#478).
  // `redoFirst`: the page opens with Transcribe again's dialog open (the Meetings list's Transcribe again, Q30).
  let { page, folders = [], onmoved = () => {}, progress, asking = null, unsaved = "", redoFirst = false, summary, cleanup, error: failed = "", onback, onretry, onlocal, oninclude, onreload, ondelete }: {
    page: Page; folders?: Folder[]; onmoved?: () => void; progress?: Progress; asking?: SttAsk | null; unsaved?: string; redoFirst?: boolean; summary?: SummaryRun; cleanup?: CleanupRun; error?: string; onback: () => void; onretry: (id: number) => void; onlocal: (id: number) => void; oninclude: (ids: number[]) => void; onreload: () => Promise<void>; ondelete: () => void;
  } = $props();
  let copied = $state<"" | "doc" | "panel">("");
  let error = $state("");
  let timer: ReturnType<typeof setTimeout>;
  let sum = $state<{ versions: Version[]; showing: number | null } | null>(null);
  let ai = $state<Ai | null>(null);
  let panel = $state(false);
  let tab = $state<"transcript" | "ask">("transcript"); // which the side panel shows
  let orig = $state(false); // Show original: the transcript as Myna heard it, before cleanup
  let hit = $state<number | null>(null);
  let pop = $state<"" | "vers" | "regen" | "redo">("");
  let deleting = $state(false); // Delete was pressed: asking before the meeting goes
  let doomed = $state<number | null>(null); // the version whose × was pressed, asking before it goes
  let draft = $state<string | null>(null); // the Markdown being edited
  let sumEl = $state<HTMLElement>();
  let editH = $state(0); // the Summary's height when Edit was pressed
  let templates = $state<Template[]>([]);
  let models = $state<Record<number, Model[]>>({});
  let form = $state({ tpl: "", prompt: "", pick: "" }); // pick: "provider id|model"
  let est = $state<number | null>(null);
  // The seconds left on the pill's question, while it is about this meeting.
  let now = $state(Date.now());
  $effect(() => {
    if (asking?.id !== page.id) return;
    now = Date.now();
    const t = setInterval(() => (now = Date.now()), 1000); // as the Meetings list
    return () => clearInterval(t);
  });

  // Play: the meeting's audio, both sides mixed, loaded the first time Play is pressed.
  let audio = $state<HTMLAudioElement>();
  let src = $state("");
  let paused = $state(true);
  let at = $state(0); // where it's playing, ms
  // svelte-ignore state_referenced_locally
  let length = $state(page.duration_ms ?? 0); // the page is remade for each meeting
  let audioErr = $state("");
  let until: number | null = null; // a speaker's clip stops here, ms
  // The window video, muted: the audio leads and the picture follows it, so a video that ends early never cuts the sound.
  let stage = $state<HTMLElement>();
  let video = $state<HTMLVideoElement>();
  let videoGone = $state(false); // its file can't be played
  function follow(slack = 0) {
    if (!video || !isFinite(video.duration)) return;
    const to = Math.min(at / 1000, video.duration);
    if (Math.abs(video.currentTime - to) > slack) video.currentTime = to;
  }
  async function play(from?: number, to?: number) {
    if (!audio) return;
    (audioErr = ""), (until = to ?? null);
    if (!src) {
      try {
        await invoke("meeting_audio", { id: page.id });
        src = convertFileSrc(String(page.id), "meeting");
      } catch (err) {
        return void (audioErr = String(err));
      }
      await tick();
      from ??= at; // dragged before the audio loaded
    }
    if (from !== undefined) audio.currentTime = from / 1000;
    audio.play().catch((err) => (audioErr = `Couldn't play the audio: ${err}`));
  }
  // The row being said: the last one starting at or before the playhead, once it has played.
  const playing = $derived.by(() => {
    if (paused && !at) return null;
    const row = rows.findLast((g) => ("left" in g ? g.left : g.lines)[0].start_ms <= at);
    return row ? ("left" in row ? row.left : row.lines)[0].id : null;
  });
  $effect(() => {
    if (panel && playing !== null && !paused) document.getElementById(`seg-${playing}`)?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  });

  const date = $derived(dayHead(page.started));
  const echoed = $derived(page.segments.filter((l) => l.hidden && l.echo)); // heard from the speakers: one Include for all, not a row each
  const rows = $derived(groups(page.segments.filter((l) => !(l.hidden && l.echo))));
  const cleaned = $derived(page.segments.some((l) => l.clean));
  const shown = $derived(sum?.versions.find((v) => v.id === sum!.showing));
  const busy = $derived(summary?.state === "reading" || summary?.state === "merging" || summary?.state === "writing");
  let sumModel = $state<{ provider: number; model: string } | null>(null); // the Summary model (summary::model), Main's unless the user picked one
  let sumErr = $state(""); // why there's none: "Summary model: Not set", or Main's
  let aiErr = $state(""); // the AI providers couldn't be read, so the Summary area can't offer anything
  const done = $derived(summary?.state === "done" ? summary : null);
  const split = (pick: string) => [+pick.slice(0, pick.indexOf("|")), pick.slice(pick.indexOf("|") + 1)] as const;
  const chosen = $derived(ai?.providers.find((p) => p.id === split(form.pick)[0]));
  // The cached list, plus the Summary model in case its list was never fetched.
  const ids = (p: Ai["providers"][number]) => [...new Set([...(models[p.id] ?? []).map((m) => m.id), ...(sumModel?.provider === p.id ? [sumModel.model] : [])])];
  const usd = (n: number) => "$" + (n >= 1 ? n.toFixed(2) : n.toPrecision(2));
  const price = (c: Cost) => (c.kind === "usd" ? usd(c.usd) : c.kind === "free" ? "Free" : "Cost unknown");
  const cost = (v: Version) => (v.edited ? "Edited" : price(v.cost));
  const when = (ms: number) => `${dayHead(ms)[0]} ${hm(ms)}`;

  async function load() {
    try {
      const r = await invoke<{ versions: Version[]; showing: number | null }>("summary_get", { id: page.id });
      if (!sum && !r.versions.length) panel = true; // no Summary yet: the transcript shows from the start
      sum = r;
    } catch (err) {
      error = String(err);
    }
  }
  const loadAi = () =>
    Promise.all([
      invoke<{ provider: number; model: string }>("summary_model").then((m) => ((sumModel = m), (sumErr = "")), (err) => ((sumModel = null), (sumErr = String(err)))),
      invoke<Ai>("ai_get").then((a) => ((ai = a), (aiErr = "")), (err) => (aiErr = String(err))),
    ]);
  const own = $derived(sumErr.startsWith("Summary model")); // the user's own pick is Not set, not Main
  // On open, and when a run finishes: the newest version shows.
  $effect(() => {
    // The new version shows at once, so the streamed text never gives way to the old one while the list loads.
    const v = done?.version;
    untrack(() => {
      if (v && sum) sum = { versions: [v, ...sum.versions.filter((x) => x.id !== v.id)], showing: v.id };
      load();
    });
  });
  // Save as Markdown: why this meeting's file wasn't saved, or was left alone because the user edited it.
  let mdNote = $state<string | null>(null);
  $effect(() => {
    const id = page.id;
    const read = () => invoke<string | null>("markdown_note", { id }).then((n) => (mdNote = n), () => (mdNote = null));
    read();
    const off = listen<number>("meeting-markdown", ({ payload }) => payload === id && read());
    return () => void off.then((f) => f());
  });
  // A model set in Settings shows here on coming back.
  $effect(() => {
    loadAi();
    const off = getCurrentWindow().onFocusChanged(({ payload }) => payload && loadAi());
    return () => void off.then((f) => f());
  });

  async function copy(what: "doc" | "panel") {
    error = "";
    try {
      // The backend decides what leaves the meeting: lines said while muted stay out.
      await invoke("text_copy", { text: what === "doc" ? shown!.text : await invoke("meeting_text", { id: page.id, original: orig }) });
      copied = what;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = ""), 1500);
    } catch (err) {
      error = String(err);
    }
  }
  /** Runs `f`, then shows the Summary as it is now. False when it failed. */
  async function act(f: () => Promise<unknown>) {
    error = "";
    try {
      await f();
      await load();
      return true;
    } catch (err) {
      error = String(err);
      return false;
    }
  }

  const filed = $derived(folders.find((f) => f.id === page.folder));
  const hinted = $derived(!filed && page.hint?.folder ? folders.find((f) => f.id === page.hint!.folder) : undefined);
  async function folderAct(cmd: string, args: Record<string, unknown>) {
    error = "";
    try {
      await invoke(cmd, args);
      onmoved();
    } catch (e) {
      error = String(e);
    }
  }

  // Rename on the page: Enter or leaving the field saves, Esc keeps the old name.
  let titling = $state(false);
  let tname = $state("");
  const focusAll = (el: HTMLInputElement) => (el.focus(), el.select());
  async function retitle() {
    if (!titling) return; // Enter saves and the blur that follows must not save again
    titling = false;
    const title = tname.trim();
    if (!title || title === page.title) return;
    error = "";
    try {
      await invoke("meeting_rename", { id: page.id, title });
      await onreload();
      onmoved(); // the list and the sidebar read it again
    } catch (e) {
      error = String(e);
    }
  }

  // Transcript and Ask in the bar: open the panel on that tab, or close it if it's already showing.
  const open = (t: typeof tab) => (panel && tab === t ? (panel = false) : ((panel = true), (tab = t)));

  // A [hh:mm:ss] in the Summary: the transcript opens at the first line starting at or after it.
  async function jump(e: MouseEvent) {
    const ms = (e.target as Element).closest<HTMLElement>("[data-ms]")?.dataset.ms;
    if (ms === undefined) return;
    const all = (g: (typeof rows)[number]) => ("left" in g ? g.left : g.lines);
    const first = (g: (typeof rows)[number]) => all(g)[0];
    const row = rows.find((g) => all(g).at(-1)!.start_ms >= +ms) ?? rows.at(-1); // the row holding the first line at or after it
    if (!row) return;
    (panel = true), (tab = "transcript"), (hit = first(row).id);
    await tick();
    const el = document.getElementById(`seg-${hit}`);
    el?.scrollIntoView({ block: "center" });
    el?.focus({ preventScroll: true });
  }

  async function openRegen() {
    if (pop === "regen") return (pop = "");
    (error = ""), (est = null);
    await loadAi();
    templates = await invoke<Template[]>("summary_templates_get").catch((err) => ((error = String(err)), []));
    const t = templates.find((t) => t.name === shown?.template) ?? templates[0];
    form = { tpl: t?.id ?? "", prompt: t?.text ?? "", pick: sumModel ? `${sumModel.provider}|${sumModel.model}` : "" };
    pop = "regen"; // opens filled in, so its primary button can take focus
    await Promise.all((ai?.providers ?? []).map((p) => invoke<Model[]>("ai_models", { id: p.id, fresh: false }).then((l) => { models[p.id] = l; }, () => {})));
  }
  // Regenerate is a modal dialog: in the top layer, nothing in the page can clip it.
  let dlg = $state<HTMLDialogElement>();
  $effect(() => {
    if (pop === "regen") dlg?.showModal();
    else dlg?.close();
  });

  // Transcribe again: the saved audio through the Local model or an Endpoint model, for this meeting only.
  let redo = $state<{ key: string; saved: SttPick; err: string }>({ key: "l:", saved: { kind: "local" }, err: "" });
  let sttModels = $state<Record<number, string[]>>({});
  let localModels = $state<LocalModel[]>([]); // downloaded speech models besides meeting notes' own
  let redoDlg = $state<HTMLDialogElement>();
  $effect(() => {
    if (pop === "redo") redoDlg?.showModal();
    else redoDlg?.close();
  });
  // OpenRouter lists its transcription models; another provider offers the one typed into Settings, if it's that one.
  const sttIds = (p: Ai["providers"][number]) => [...new Set([...(sttModels[p.id] ?? []), ...(redo.saved.kind === "endpoint" && redo.saved.provider === p.id ? [redo.saved.model] : [])])];
  // The select's option values are only keys; the backend gets the pick.
  const sttKey = (s: SttPick) => (s.kind === "endpoint" ? `e${s.provider}:${s.model}` : s.kind === "local" ? `l:${s.model ?? ""}` : "");
  const redoPicks = $derived(new Map<string, SttPick>([{ kind: "local" } as SttPick, ...localModels.map((m): SttPick => ({ kind: "local", model: m.id })),
    ...(ai?.providers ?? []).flatMap((p) => sttIds(p).map((model): SttPick => ({ kind: "endpoint", provider: p.id, model })))].map((s) => [sttKey(s), s])));
  const redoPick = $derived(redoPicks.get(redo.key));
  const redoProv = $derived(redoPick?.kind === "endpoint" ? ai?.providers.find((p) => p.id === redoPick.provider) : null);
  // Opened from the list, the button that opened it is gone: on close, focus goes to the page's own (C73).
  let fromList = false;
  let redoBtn = $state<HTMLButtonElement>();
  function redoClosed() {
    if (pop === "redo") pop = "";
    if (fromList) redoBtn?.focus();
    fromList = false;
  }
  // Once, as the page opens.
  $effect(() => untrack(() => { if (redoFirst) { fromList = true; void openRedo(); } }));
  async function openRedo() {
    await loadAi();
    const saved = await invoke<SttPick>("meeting_stt_get").catch((): SttPick => ({ kind: "local" }));
    redo = { key: sttKey(saved.kind === "endpoint" ? saved : { kind: "local" }), saved, err: "" };
    pop = "redo";
    invoke<Task[]>("models_list").then((ts) => {
      const t = ts.find((t) => t.id === "meeting_stt");
      localModels = t?.models.filter((m) => m.installed && m.id !== t.active) ?? [];
    }, () => {});
    for (const p of ai?.providers ?? []) if (p.kind === "openrouter") invoke<Model[]>("meeting_stt_models", { id: p.id }).then((l) => { sttModels[p.id] = l.map((m) => m.id); }, () => {});
  }
  async function transcribe(e: SubmitEvent) {
    e.preventDefault();
    redo.err = "";
    try {
      await invoke("meeting_again", { id: page.id, stt: redoPick });
      pop = "";
    } catch (err) {
      redo.err = String(err);
    }
  }
  // The estimate shows only above $1; a price that isn't known shows nothing.
  $effect(() => {
    const pick = form.pick;
    if (pop !== "regen" || !pick) return;
    est = null;
    const [provider, model] = split(pick);
    invoke<number | null>("summary_estimate", { id: page.id, provider, model }).then((u) => form.pick === pick && (est = u), () => {});
  });
  function start(a: Ask) {
    asks.set(page.id, a);
    pop = "";
    error = "";
    invoke("summary_run", { id: page.id, ...a }).catch(() => {}); // how it goes, failing included, comes as `meeting-summary`
  }
  function submit(e: SubmitEvent) {
    e.preventDefault();
    const [provider, model] = split(form.pick);
    start({ template: templates.find((t) => t.id === form.tpl)?.name ?? "", prompt: form.prompt.trim(), provider, model });
  }
  // Try again: the same template, prompt and model. A run this page didn't start (the automatic one) asks again.
  function again() {
    const a = asks.get(page.id);
    if (a) start(a);
    else openRegen();
  }
  async function remove() {
    deleting = false;
    if (await act(() => invoke("meeting_delete", { id: page.id }))) ondelete();
  }
  const setup = () => invoke("settings_open", { page: own ? "meetings" : "ai" });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (await act(() => invoke("summary_edit", { id: page.id, text: draft }))) draft = null;
  }
  // A speaker's popover: `row` is the paragraph whose name was clicked, `from` the name it has now, `merge` the
  // speaker it is about to be merged into, waiting for the user to confirm.
  let spk = $state<{ row: number; from: string; name: string; err: string; merge: string | null } | null>(null);
  const focus = (el: HTMLInputElement) => (el.focus(), el.select());
  const focusOn = (el: HTMLElement) => el.focus();
  const speakers = $derived([...new Set(page.segments.filter((l) => !l.hidden && l.speaker !== "Me").map((l) => l.speaker))]);
  function renameSpeaker(e: SubmitEvent) {
    e.preventDefault();
    if (!spk) return;
    const to = spk.name.trim();
    if (to === spk.from) return void (spk = null);
    // Another speaker's name, in any case, is a merge into them: ask first.
    const other = speakers.find((n) => n !== spk!.from && n.toLowerCase() === to.toLowerCase());
    if (other) spk.merge = other;
    else relabel(to);
  }
  async function relabel(to: string) {
    if (!spk) return;
    try {
      await invoke("speaker_rename", { id: page.id, from: spk.from, to });
      spk = null;
      await Promise.all([onreload(), load()]); // the backend renamed them in the Summary too
    } catch (err) {
      if (spk) spk.err = String(err);
    }
  }

  // What Myna heard, under a cleaned-up word. WKWebView never shows a title tooltip, so this is Myna's own.
  let tip = $state<{ text: string; x: number; y: number } | null>(null);
  function heard(e: PointerEvent) {
    const m = (e.target as Element).closest<HTMLElement>("mark.chg");
    const r = m?.getBoundingClientRect();
    tip = m && r ? { text: m.dataset.heard!, x: r.left, y: r.bottom + 6 } : null;
  }

  function outside(e: PointerEvent) {
    if ((pop || spk) && !(e.target as Element).closest("[data-pop], [popover]")) (pop = ""), (spk = null);
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape" && !e.defaultPrevented && (pop || spk || deleting)) return void (e.preventDefault(), (pop = ""), (spk = null), (deleting = false));
    // Esc goes back and Space plays, unless something else wants the key: a field, an open menu, a modifier.
    const t = e.target as Element;
    if (e.key === "Escape" && document.fullscreenElement) return; // it leaves full screen, not the meeting
    if (e.defaultPrevented || pop || e.metaKey || e.ctrlKey || e.altKey || t.closest("input, textarea, select, [contenteditable]") || document.querySelector(":popover-open")) return;
    if (e.key === "Escape" && draft === null) (e.preventDefault(), onback());
    else if (e.key === " " && !t.closest("button, a, [role^=menuitem]") && !writing(page)) (e.preventDefault(), paused ? play() : audio?.pause());
  }
</script>

<svelte:window onpointerdown={outside} onkeydown={keys} />

{#snippet answer(text: string)}<div class="sum ans" role="presentation" onclick={jump}>{@html render(text)}</div>{/snippet}
{#snippet icon(d: string)}<svg class="ic" viewBox="0 0 24 24" aria-hidden="true">{@html d}</svg>{/snippet}
{#snippet copyIcon(done: boolean)}{@render icon(done ? '<path d="M5 12.5l4.5 4.5L19 7.5"/>' : '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5.5A1.5 1.5 0 0 0 14.5 4h-9A1.5 1.5 0 0 0 4 5.5v9A1.5 1.5 0 0 0 5.5 16H8"/>')}{/snippet}

<!-- No whitespace around the name: the row reads "Ana 00:10". -->
{#snippet who(l: (typeof page.segments)[number])}{#if l.speaker === "Me"}<b>Me</b>{:else}<span class="pop-wrap" data-pop><button class="name" aria-haspopup="dialog" aria-expanded={spk?.row === l.id}
  {...press(() => (spk = spk?.row === l.id ? null : { row: l.id, from: l.speaker, name: l.speaker, err: "", merge: null }))}>{l.speaker}</button>{#if spk?.row === l.id}{@render speaker(spk)}{/if}</span>{/if}{/snippet}

{#snippet speaker(s: NonNullable<typeof spk>)}
  <div class="pop spk left" role="dialog" aria-label="Speaker {s.from}">{#if s.merge}
    <p>Merge {s.from} into {s.merge}? Their lines can’t be told apart again.</p>
    {#if s.err}<p class="err" role="status">{s.err}</p>{/if}
    <div class="end"><span class="grow"></span><button class="btn" onclick={() => (s.merge = null)}>Cancel</button><button class="btn primary" onclick={() => relabel(s.merge!)}>Merge</button></div>
  {:else}<form onsubmit={renameSpeaker}>
    <label class="field"><span class="label">Name</span>
      <input class="input" maxlength="100" bind:value={s.name} use:focus aria-describedby="spk-h" /></label>
    <span class="help" id="spk-h">Renames every line of {s.from} in this meeting.</span>
    {#if !writing(page)}
      <div class="clips" role="group" aria-label="Hear {s.from}">
        {#each clips(page.segments, s.from) as c (c.start_ms)}
          <button type="button" class="btn small" aria-label="Play {s.from} at {clock(c.start_ms)}" onclick={() => play(c.start_ms, c.end_ms)}>
            {@render icon('<path d="M8 5.5v13l10.5-6.5z"/>')}{clock(c.start_ms)} · {Math.max(1, Math.round((c.end_ms - c.start_ms) / 1000))} s</button>
        {/each}
      </div>
    {/if}
    {#if s.err}<p class="err" role="status">{s.err}</p>{/if}
    <div class="end"><span class="grow"></span><button class="btn primary" disabled={!s.name.trim()}>Rename</button></div>
    {#if speakers.length > 1}
      <label class="field"><span class="label">Merge into</span>
        <select class="select" value="" aria-describedby="spk-mh" onchange={(e) => (s.merge = e.currentTarget.value)}>
          <option value="" disabled>Choose a speaker</option>
          {#each speakers.filter((n) => n !== s.from) as n (n)}<option value={n}>{n}</option>{/each}
        </select></label>
      <span class="help" id="spk-mh">For one person Myna heard as two.</span>
    {/if}
  </form>{/if}</div>
{/snippet}

<!-- svelte-ignore a11y_autofocus -->
<dialog class="regen" data-pop aria-labelledby="rg-h" aria-describedby="rg-d" bind:this={dlg} onclose={() => pop === "regen" && (pop = "")}><form onsubmit={submit}>
    <h3 id="rg-h">{shown ? "Regenerate the summary" : "Summarize this meeting"}</h3>
    <p class="help" id="rg-d">{shown ? "Writes a new version. The one showing now is kept." : "Writes a summary from the transcript."}</p>
    {#if !ai?.providers.length}
      <p class="help">Add an AI provider to summarize. Myna runs no AI itself.</p>
      <div class="end"><button type="button" class="btn" onclick={() => (pop = "")}>Cancel</button><button type="button" class="btn primary" autofocus onclick={setup}>Set up</button></div>
    {:else}
      <label class="field"><span class="label">Template</span>
        <select class="select" value={form.tpl} onchange={(e) => { form.tpl = e.currentTarget.value; form.prompt = templates.find((t) => t.id === form.tpl)?.text ?? ""; }}>
          {#each templates as t (t.id)}<option value={t.id}>{t.name}</option>{/each}
        </select></label>
      <label class="field"><span class="label">Instructions</span>
        <textarea class="input" rows="5" bind:value={form.prompt} aria-describedby="rg-ph"></textarea>
        <span class="help" id="rg-ph">Changes here are for this version only.</span></label>
      <label class="field"><span class="label">Model</span>
        <select class="select" bind:value={form.pick} aria-describedby="rg-mh">
          {#if !form.pick}<option value="" disabled>Choose a model</option>{/if}
          {#each ai.providers as p (p.id)}<optgroup label={p.name}>{#each ids(p) as m (m)}<option value="{p.id}|{m}">{models[p.id]?.find((x) => x.id === m)?.name ?? m}</option>{/each}</optgroup>{/each}
        </select>
        <span class="help" id="rg-mh">Picking a model here doesn’t change your Summary model.</span></label>
      {#if est !== null && est > 1}<p class="est" role="status">About {usd(est)} for this meeting.</p>{/if}
      <div class="end">{#if chosen}<HostPill off={chosen.off_device} />{/if}<span class="grow"></span>
        <button type="button" class="btn" onclick={() => (pop = "")}>Cancel</button>
        <button class="btn primary" autofocus disabled={!form.pick || !form.prompt.trim()}>{shown ? "Regenerate" : "Summarize"}</button></div>
    {/if}
  </form></dialog>

{#if tip}<div class="tip" role="tooltip" style:left="{tip.x}px" style:top="{tip.y}px">{tip.text}</div>{/if}

<!-- svelte-ignore a11y_autofocus -->
<dialog class="regen" data-pop aria-labelledby="ta-h" aria-describedby="ta-d" bind:this={redoDlg} onclose={redoClosed}><form onsubmit={transcribe}>
    <h3 id="ta-h">Transcribe again</h3>
    <p class="help" id="ta-d">Writes the transcript again from the saved audio. Speaker names and cleanup are redone; summaries are kept.</p>
    <label class="field"><span class="label">Model</span>
      <select class="select" bind:value={redo.key} aria-describedby="ta-mh">
        <optgroup label="On this Mac"><option value={sttKey({ kind: "local" })}>Local model</option>{#each localModels as m (m.id)}<option value={sttKey({ kind: "local", model: m.id })}>{m.name}</option>{/each}</optgroup>
        {#each ai?.providers ?? [] as p (p.id)}{@const l = sttIds(p)}{#if l.length}<optgroup label={p.name}>{#each l as m (m)}<option value={sttKey({ kind: "endpoint", provider: p.id, model: m })}>{m}</option>{/each}</optgroup>{/if}{/each}
      </select>
      <span class="help" id="ta-mh">For this meeting only. New meetings keep the model in Settings.</span></label>
    {#if redo.err}<p class="help fail" role="status">{redo.err}</p>{/if}
    <div class="end"><HostPill off={redoProv?.off_device ?? false} what="audio" /><span class="grow"></span>
      <button type="button" class="btn" onclick={() => (pop = "")}>Cancel</button>
      <button class="btn primary" autofocus>Transcribe</button></div>
  </form></dialog>

<header data-tauri-drag-region>
  <button class="btn plain" aria-label="Back to meetings" onclick={onback}>{@render icon('<path d="M15 5l-7 7 7 7"/>')}Meetings</button>
  <span class="grow"></span>
  {#if folders.length}
    <select class="select" aria-label="Folder" title="Move to" value={String(filed?.id ?? "")} onchange={(e) => folderAct("meeting_move", { id: page.id, folder: e.currentTarget.value ? +e.currentTarget.value : null })}>
      <option value="">Inbox</option>
      {#each folders as f (f.id)}<option value={String(f.id)}>{f.name}</option>{/each}
    </select>
  {/if}
  {#if page.segments.length}
    {#if page.state === "done"}
      <button class="btn" aria-pressed={panel && tab === "ask"} onclick={() => open("ask")}>{@render icon('<path d="M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12z"/>')}Ask</button>
    {/if}
    <button class="btn" aria-pressed={panel && tab === "transcript"} onclick={() => open("transcript")}>{@render icon('<path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01"/>')}Transcript</button>
  {/if}
  {#if deleting}
    <span class="del-ask">Delete this meeting and its {page.video ? "audio and video" : "audio"}?</span>
    <button class="btn" use:focusOn onclick={() => (deleting = false)}>Cancel</button>
    <button class="btn danger" onclick={remove}>Delete</button>
  {:else if !writing(page) && !busy}
    <button class="btn icon" aria-label="Delete meeting" title="Delete meeting" onclick={() => (deleting = true)}>{@render icon('<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>')}</button>
  {/if}
</header>
<div class="content" class:split={panel}>
  <div class="doc">
    <article aria-labelledby="mt">
      {#if titling}
        <input class="tname" aria-label="Meeting name" maxlength="200" bind:value={tname} use:focusAll onblur={retitle}
          onkeydown={(e) => { if (e.key === "Enter") retitle(); else if (e.key === "Escape") (e.preventDefault(), (titling = false)); }} />
      {:else}
        <!-- The name is its own Rename: click it, or the pencil that shows beside it (qol 13). -->
        <h1 id="mt"><button class="tbtn" title="Rename" aria-label="{page.title}, rename" onclick={() => ((tname = page.title), (titling = true))}>{page.title}{@render icon('<path d="M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4"/>')}</button></h1>
      {/if}
      <p class="meta">{date[1] ? `${date[1]} · ` : `${date[0]} · `}{meta(page)}</p>
      {#if hinted}
        <p class="hint">Suggested folder: <b>{hinted.name}</b>
          <button class="btn small" onclick={() => folderAct("meeting_move", { id: page.id, folder: hinted.id })}>Move</button>
          <button class="btn small plain" onclick={() => folderAct("folder_hint_dismiss", { id: page.id })}>Dismiss</button>
        </p>
      {:else if !filed && page.hint?.error}
        <p class="hint" title={page.hint.error}>Couldn’t suggest a folder
          <button class="btn small" onclick={() => folderAct("folder_suggest", { id: page.id })}>Retry</button>
          <button class="btn small plain" onclick={() => folderAct("folder_hint_dismiss", { id: page.id })}>Dismiss</button>
        </p>
      {/if}
      {#if page.note}<p class="note">{page.note}</p>{/if}
      {#if unsaved}<p class="note">{unsaved}</p>{/if}
      {#if mdNote}<p class="note">{mdNote}</p>{/if}
      {#if !writing(page)}
        <div class="stage" class:film={page.video && !videoGone} bind:this={stage}>
        {#if page.video && !videoGone}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Play is the button under it) -->
          <video bind:this={video} src={convertFileSrc(`video-${page.id}`, "meeting")} muted playsinline preload="metadata" aria-label="Video of the call’s window"
            onclick={() => (paused ? play() : audio?.pause())} onloadedmetadata={() => follow()} onerror={() => (videoGone = true)}></video>
        {/if}
        <div class="player" role="group" aria-label={page.video && !videoGone ? "Meeting video" : "Meeting audio"}>
          <!-- svelte-ignore a11y_media_has_caption -->
          <audio bind:this={audio} {src} preload="metadata" onplay={() => ((paused = false), follow(), video?.play().catch(() => {}))} onpause={() => ((paused = true), video?.pause())} onended={() => ((paused = true), video?.pause())} onseeked={() => ((at = audio!.currentTime * 1000), follow())}
            ontimeupdate={() => { at = audio!.currentTime * 1000; follow(0.25); if (until !== null && at >= until) (until = null), audio!.pause(); }} onloadedmetadata={() => isFinite(audio!.duration) && (length = audio!.duration * 1000)}></audio>
          <button class="btn icon" aria-label={paused ? "Play" : "Pause"} onclick={() => (paused ? play() : audio?.pause())}>
            {@render icon(paused ? '<path d="M8 5.5v13l10.5-6.5z"/>' : '<path d="M8 5v14M16 5v14"/>')}
          </button>
          <span class="ptime">{clock(at)}</span>
          <input type="range" aria-label="Position" min="0" max={Math.max(1, length)} step="1000" value={at}
            oninput={(e) => { at = +e.currentTarget.value; if (src && audio) audio.currentTime = at / 1000; else follow(); }} />
          <span class="ptime">{clock(length)}</span>
          {#if page.video && !videoGone}
            <button class="btn icon" aria-label="Full screen" title="Full screen" onclick={() => (document.fullscreenElement ? document.exitFullscreen() : stage?.requestFullscreen())?.catch(() => {})}>
              {@render icon('<path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5"/>')}
            </button>
          {/if}
        </div>
        </div>
        {#if videoGone}<p class="note">The video couldn’t be played.</p>{/if}
        {#if audioErr}<p class="err" role="status">{audioErr}</p>{/if}
      {/if}
      <p class="err" role="status">{error || failed}</p>
      {#if page.segments.length}
        <section class="sumdoc" aria-label="Summary">
          {#if sum?.versions.length}
            <div class="sum-bar">
              {#if sum.versions.length > 1}
                <div class="pop-wrap" data-pop>
                  <button class="btn plain" aria-haspopup="menu" aria-expanded={pop === "vers"} {...press(() => (pop = pop === "vers" ? "" : "vers"))}>{sum.versions.length} versions{@render icon('<path d="M7 10l5 5 5-5"/>')}</button>
                  {#if pop === "vers"}
                    <div class="pop vmenu left" role="menu" aria-label="Versions">
                      {#each sum.versions as v (v.id)}
                        <div class="vrow">
                          {#if doomed === v.id}
                            <span class="ask">Delete this {v.edited ? "edited " : ""}version?</span>
                            <button class="btn small" onclick={() => (doomed = null)}>Cancel</button>
                            <button class="btn small danger" onclick={() => ((doomed = null), act(() => invoke("summary_delete", { id: page.id, version: v.id })))}>Delete</button>
                          {:else}
                          <button class="pk" role="menuitemradio" aria-checked={v.id === sum.showing} onclick={() => ((pop = ""), act(() => invoke("summary_pick", { id: page.id, version: v.id })))}>
                            <span class="pk-t"><span class="trunc">{v.template} · {v.model}</span>{#if v.id === sum.showing}{@render icon('<path d="M5 12.5l4.5 4.5L19 7.5"/>')}{/if}</span>
                            <span class="pk-m">{when(v.created)}{v.edited ? " · Edited" : ""}</span>
                          </button>
                          <button class="btn icon plain" aria-label="Delete the {v.template} version from {when(v.created)}" disabled={sum.versions.length === 1}
                            onclick={() => (doomed = v.id)}>{@render icon('<path d="M7 7l10 10M17 7L7 17"/>')}</button>
                          {/if}
                        </div>
                      {/each}
                    </div>
                  {/if}
                </div>
              {/if}
              <span class="grow"></span>
              {#if shown}<button class="btn" onclick={() => copy("doc")}>{@render copyIcon(copied === "doc")}{copied === "doc" ? "Copied" : "Copy"}</button>{/if}
              <button class="btn" disabled={busy || draft !== null} onclick={() => ((editH = sumEl?.offsetHeight ?? 0), (draft = shown?.text ?? ""))}>Edit</button>
              <button class="btn" aria-haspopup="dialog" disabled={busy || draft !== null} onclick={openRegen}>Regenerate</button>
            </div>
          {/if}
          {#if summary?.state === "writing"}
            <p class="sum-prog" role="status">Writing the {asks.get(page.id)?.template ?? "Summary"}…</p>
            <div class="sum" aria-busy="true">{@html render(summary.text)}</div>
          {:else if busy}
            <p class="sum-prog" role="status">{summary?.state === "reading" ? `Reading part ${summary.n} of ${summary.of}…` : `Writing the ${asks.get(page.id)?.template ?? "Summary"}…`}</p>
          {:else if summary?.state === "failed"}
            <p class="sum-prog" role="status"><span class="fail">Couldn’t summarize: {summary.error}</span> <button class="btn small" onclick={again}>Try again</button></p>
          {/if}
          {#if draft !== null}
            <form class="sum-edit" onsubmit={save}>
              <textarea class="input" style:height="{Math.max(300, editH)}px" aria-label="Summary text, in Markdown" aria-describedby="se-h" bind:value={draft}
                onkeydown={(e) => { if (e.key === "Enter" && e.metaKey) (e.preventDefault(), e.currentTarget.form?.requestSubmit()); else if (e.key === "Escape") (e.preventDefault(), (draft = null)); }}></textarea>
              <div class="end"><span class="help grow" id="se-h">Saving adds an Edited version. Regenerate never overwrites it. ⌘↩ saves, esc cancels.</span>
                <button type="button" class="btn" onclick={() => (draft = null)}>Cancel</button><button class="btn primary">Save</button></div>
            </form>
          {:else if shown && summary?.state !== "writing"}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (the timestamps are buttons; this only hears their clicks) -->
            <div class="sum" bind:this={sumEl} onclick={jump}>{@html render(shown.text)}</div>
            <p class="sum-cost">{[cost(shown), shown.template, shown.model, `Summarized in ${shown.parts} part${shown.parts === 1 ? "" : "s"}`].join(" · ")}</p>
          {:else if aiErr && !ai && !busy}
            <p class="sum-prog fail" role="status">Couldn’t read your AI providers: {aiErr}</p>
          {:else if sum && ai && !busy}
            <div class="sum-empty">
              {#if sumModel}
                <h2>No summary yet</h2>
                <button class="btn primary" aria-haspopup="dialog" onclick={openRegen}>Summarize</button>
              {:else}
                <h2>Set a {own ? "Summary" : "Main"} model to summarize</h2>
                <p class="help">Summaries are written by an AI model you choose. Myna runs none itself.</p>
                <button class="btn" onclick={setup}>Set up</button>
              {/if}
            </div>
          {/if}
        </section>
      {:else if page.state === "failed"}
        <p class="say" class:fail={!page.skipped}>{page.failure ?? "Myna couldn't write up this meeting."}</p>
        {#if page.unread_pick}<button class="btn" aria-haspopup="dialog" bind:this={redoBtn} onclick={openRedo}>Transcribe again</button>
        {:else}<button class="btn" onclick={() => onretry(page.id)}>{page.skipped ? "Write up" : "Try again"}</button>{/if}
        {#if page.incomplete}<button class="btn" onclick={() => onlocal(page.id)}>Transcribe locally</button>{/if}
      {:else if writing(page) && asking?.id === page.id}
        <p class="say" role="status">Waiting for your pick on the pill <span aria-hidden="true">· {left(asking.at, now)} s</span></p>
      {:else if writing(page)}
        <p class="say" role="status">Writing up your notes… {Math.round((progress?.progress ?? 0) * 100)}%{#if page.stt} · {page.stt.model} on {page.stt.provider} <HostPill off={page.stt.off} what="audio" />{/if}</p>
      {:else}
        <p class="say">Nobody said anything Myna could hear in this meeting.</p>
      {/if}
    </article>
  </div>
  <!-- A done meeting keeps the panel, hidden when closed, so a question asked survives closing it or switching tabs. -->
  {#if panel || page.state === "done"}
    <aside class="panel" hidden={!panel} aria-label={tab === "ask" ? "Ask" : "Transcript"} onpointerover={heard} onpointerleave={() => (tip = null)} onscroll={() => (tip = null)}>
      <div class="panel-head">
        <!-- The bar's Ask and Transcript buttons choose what shows here; no second set of tabs. -->
        <h2>{tab === "ask" && page.state === "done" ? "Ask" : "Transcript"}</h2>
        <span class="grow"></span>
        <button class="btn icon plain" aria-label={tab === "ask" && page.state === "done" ? "Close Ask" : "Close transcript"} onclick={() => (panel = false)}>{@render icon('<path d="M7 7l10 10M17 7L7 17"/>')}</button>
        {#if tab === "transcript"}<div class="panel-acts">
          <button class="btn small" onclick={() => copy("panel")}>{@render copyIcon(copied === "panel")}{copied === "panel" ? "Copied" : "Copy"}</button>
          {#if cleaned}<button class="btn small" aria-pressed={orig} onclick={() => (orig = !orig)}>{orig ? "Show cleaned" : "Show original"}</button>{/if}
          <button class="btn small" aria-haspopup="dialog" disabled={writing(page)} onclick={openRedo}>Transcribe again</button>
        </div>{/if}
      </div>
      {#if page.state === "done"}<AskPanel id={page.id} {answer} hidden={tab !== "ask"} />{/if}
      {#if panel && (tab !== "ask" || page.state !== "done")}
      <div class="transcript">
        {#if cleanup?.state === "reading"}<p class="tmeta" role="status">Cleaning up the transcript: part {cleanup.n} of {cleanup.of}…</p>
        {:else if cleanup?.state === "failed"}<p class="tmeta fail" role="status">Couldn’t clean up the transcript: {cleanup.error}</p>{/if}
        {#if page.stt?.cost}<p class="tmeta">Transcribed by {#each [page.stt.model, page.stt.provider, sentText(page.stt.sent_ms, page.duration_ms), price(page.stt.cost)].filter(Boolean) as part, i}{i ? " · " : ""}<span class="part">{part}</span>{/each}</p>{/if}
        {#if echoed.length}<p class="tmeta left"><span>{echoed.length} line{echoed.length === 1 ? "" : "s"} heard from your speakers left out</span><button class="btn small" onclick={() => oninclude(echoed.map((l) => l.id))}>Include</button></p>{/if}
        {#if cleaned}<p class="tmeta">{orig ? "What Myna heard, before cleanup." : `Cleaned up by ${page.cleanup?.model ?? "AI"}${page.cleanup ? ` · ${price(page.cleanup.cost)}` : ""}. Point at an underlined word to see what Myna heard.`}</p>{/if}
        {#each rows as g}
          {#if "left" in g}
            <div class="seg" class:hit={hit === g.left[0].id} class:playing={playing === g.left[0].id} id="seg-{g.left[0].id}" tabindex="-1"><div class="who"><b>Me</b><button class="at" aria-label="Play from {clock(g.left[0].start_ms)}" onclick={() => play(g.left[0].start_ms)}><time>{clock(g.left[0].start_ms)}</time></button></div>
              <p class="left"><span>Said while muted · left out</span><button class="btn small" onclick={() => oninclude(g.left.map((l) => l.id))}>Include</button></p></div>
          {:else}
            {@const l = g.lines[0]}
            <div class="seg" class:hit={hit === l.id} class:playing={playing === l.id} id="seg-{l.id}" tabindex="-1"><div class="who">{@render who(l)}<button class="at" aria-label="Play from {clock(l.start_ms)}" onclick={() => play(l.start_ms)}><time>{clock(l.start_ms)}</time></button></div>
              <p>{#each g.lines as line, n}{n ? " " : ""}{#if line.clean && !orig}{#each changes(line.text, line.clean) as c, i}{i ? " " : ""}{#if c.heard === undefined}{c.text}{:else}<mark class="chg" data-heard={c.heard ? `Heard “${c.heard}”` : "Added in cleanup"}>{c.text}</mark>{/if}{/each}{:else}{line.text}{/if}{/each}{#if l.included && l.muted}<span class="mark">Said while muted</span>{/if}</p></div>
          {/if}
        {/each}
      </div>
      {/if}
    </aside>
  {/if}
</div>

<style>
  .grow { flex: 1; }
  .ic { width: 16px; height: 16px; flex: none; stroke: currentColor; fill: none; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .btn { display: inline-flex; align-items: center; justify-content: center; gap: var(--sp-1h); height: var(--h-ctl); padding: 0 14px; border: 0; border-radius: var(--r-full);
    background: var(--fill-control); box-shadow: inset 0 0 0 .5px var(--line-strong); color: var(--text); font: inherit; }
  .btn:hover:not(:disabled) { background: color-mix(in srgb, var(--fill-control) 85%, var(--text)); }
  .btn:disabled { color: var(--text-disabled); }
  .btn.plain { background: none; box-shadow: none; padding: 0 var(--sp-2); }
  .btn.plain:hover:not(:disabled) { background: var(--fill-hover); }
  .btn.icon { width: var(--h-ctl); padding: 0; }
  .btn.primary { background: var(--accent); color: var(--on-accent); font-weight: var(--fw-medium); box-shadow: var(--shadow-solid); }
  .btn.primary:hover:not(:disabled) { background: var(--accent-hover); }
  .btn.primary:disabled { background: var(--fill-control); color: var(--text-disabled); box-shadow: inset 0 0 0 .5px var(--line-strong); }
  .btn[aria-pressed="true"] { background: var(--accent-soft-strong); }
  .btn:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  /* The transcript beside the document: each scrolls on its own. */
  .content.split { display: grid; grid-template-columns: minmax(0, 1fr) minmax(280px, 400px); grid-template-rows: minmax(0, 1fr); gap: var(--sp-4); overflow: hidden; }
  .split .doc { min-height: 0; overflow: auto; scrollbar-width: thin; }
  .panel { min-height: 0; overflow: hidden auto; scrollbar-width: thin; padding: 0 var(--sp-4) var(--sp-4); border-radius: var(--r-xl); background: var(--bg-inset); box-shadow: inset 0 0 0 .5px var(--line); user-select: text; }
  .panel-head { position: sticky; top: 0; z-index: 1; display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2); padding: var(--sp-3) 0 var(--sp-2); background: var(--bg-inset); }
  .panel-head h2 { margin: 0; font-size: var(--fs-body); font-weight: var(--fw-semibold); }
  .ans { margin-top: 0; font-size: var(--fs-body); line-height: 1.5; }
  .hint { display: inline-flex; align-items: center; gap: var(--sp-2); margin: var(--sp-2) 0 0; padding: 3px 4px 3px 12px; border-radius: var(--r-full); background: var(--accent-soft); font-size: var(--fs-footnote); }
  .panel-acts { flex-basis: 100%; display: flex; flex-wrap: wrap; gap: var(--sp-2); } /* own row under the title, so the × stays put */
  article { max-width: var(--w-doc, 920px); margin: 0 auto; user-select: text; }
  h1 { margin: 0; font-size: var(--fs-title1); line-height: 1.2; font-weight: var(--fw-bold, 700); }
  .tbtn { display: inline-flex; align-items: center; gap: var(--sp-2); max-width: 100%; margin: 0 calc(-1 * var(--sp-2)); padding: 0 var(--sp-2); border: 0; border-radius: var(--r-md); background: none; color: inherit; font: inherit; text-align: left; user-select: text; }
  .tbtn :global(.ic) { flex: none; color: var(--text-3); opacity: 0; transition: opacity var(--dur) var(--ease-out); }
  .tbtn:hover { background: var(--fill-hover); }
  .tbtn:hover :global(.ic), .tbtn:focus-visible :global(.ic) { opacity: 1; }
  .tbtn:focus-visible, .tname:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 2px; }
  .tname { display: block; box-sizing: border-box; width: calc(100% + 2 * var(--sp-2)); margin: 0 calc(-1 * var(--sp-2)); padding: 0 var(--sp-2); border: 0; border-radius: var(--r-md); background: var(--bg-inset); box-shadow: inset 0 0 0 .5px var(--line-strong);
    color: var(--text); font: inherit; font-size: var(--fs-title1); line-height: 1.2; font-weight: var(--fw-bold, 700); }
  .meta { margin: var(--sp-1) 0 0; color: var(--text-3); font-variant-numeric: tabular-nums; }
  .note { margin: var(--sp-1) 0 0; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .err { margin: var(--sp-1) 0; min-height: var(--lh-footnote); color: var(--danger-text); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .help { margin: 0; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .seg { display: grid; grid-template-columns: minmax(0, 1fr); gap: 2px; padding: var(--sp-2) 0; }
  .seg.hit { margin: 0 calc(-1 * var(--sp-2)); padding-left: var(--sp-2); padding-right: var(--sp-2); border-radius: var(--r-md); background: var(--accent-soft); }
  .seg:focus { outline: none; }
  .who { display: flex; align-items: baseline; gap: var(--sp-2); }
  .who b { font-weight: var(--fw-semibold); }
  .name { padding: 0 var(--sp-1); margin: 0 calc(-1 * var(--sp-1)); border: 0; border-radius: var(--r-sm); background: none; color: var(--text); font: inherit; font-weight: var(--fw-semibold); }
  .name:hover, .name[aria-expanded="true"] { background: var(--fill-hover); }
  .name:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 1px; }
  .spk { width: 260px; padding: var(--sp-3); font-weight: normal; }
  .spk form { display: grid; gap: var(--sp-2); }
  .spk > p { margin: 0 0 var(--sp-2); }
  .spk .input { width: 100%; box-sizing: border-box; }
  .clips { display: flex; flex-wrap: wrap; gap: var(--sp-1); }
  .clips .btn { padding-left: 8px; font-variant-numeric: tabular-nums; }
  .who time { color: var(--text-3); font-size: var(--fs-footnote); font-variant-numeric: tabular-nums; }
  .at { padding: 0 var(--sp-1); margin: 0 calc(-1 * var(--sp-1)); border: 0; border-radius: var(--r-sm); background: none; font: inherit; }
  .at:hover { background: var(--fill-hover); }
  .at:hover time { color: var(--accent-text); }
  .at:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 1px; }
  .seg.playing { margin: 0 calc(-1 * var(--sp-2)); padding-left: var(--sp-2); padding-right: var(--sp-2); border-radius: var(--r-md); background: var(--fill-hover); box-shadow: inset 2px 0 0 var(--accent); }
  .stage.film { max-width: 720px; margin-top: var(--sp-3); }
  .stage video { display: block; width: 100%; aspect-ratio: 16 / 9; background: black; border-radius: var(--r-md); }
  .stage.film .player { max-width: none; }
  .stage:fullscreen { max-width: none; margin: 0; display: flex; flex-direction: column; padding: var(--sp-4); background: var(--bg-content); box-sizing: border-box; }
  .stage:fullscreen video { flex: 1; min-height: 0; aspect-ratio: auto; object-fit: contain; }
  .player { display: flex; align-items: center; gap: var(--sp-2); margin-top: var(--sp-3); max-width: 520px; }
  .player input { flex: 1; min-width: 0; accent-color: var(--accent); }
  .ptime { color: var(--text-3); font-size: var(--fs-footnote); font-variant-numeric: tabular-nums; }
  .seg p { margin: 0; font-size: var(--fs-reading); line-height: var(--lh-reading); overflow-wrap: anywhere; }
  p.left { display: flex; align-items: center; gap: var(--sp-2); color: var(--text-3); font-size: var(--fs-footnote); }
  .btn.small { height: 24px; padding: 0 10px; font-size: var(--fs-footnote); }
  .tmeta { margin: 0 0 var(--sp-2); color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .tmeta .part { white-space: nowrap; } /* "34 of 240 min sent" never breaks after the number */
  .chg { background: none; color: inherit; text-decoration: underline dotted var(--accent-text); text-decoration-thickness: 1.5px; text-underline-offset: 3px; cursor: help; }
  .mark { display: block; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .say { margin: var(--sp-4) 0 var(--sp-3); color: var(--text-2); }
  .say.fail, .fail { color: var(--danger-text); }
  .sumdoc { margin-top: var(--sp-3); }
  .sum-bar, .end { display: flex; align-items: center; gap: var(--sp-2); }
  .sum-prog { margin: var(--sp-4) 0 0; color: var(--text-2); font-size: var(--fs-footnote); }
  .sum { margin-top: var(--sp-3); font-size: var(--fs-reading); line-height: var(--lh-reading); overflow-wrap: break-word; }
  /* break-word, not anywhere: anywhere lets a table squeeze a time or a number down to one character per line. */
  .sum :global(table) { width: 100%; margin: 0 0 var(--sp-4); border-collapse: collapse; font-size: var(--fs-body); line-height: 1.45; }
  .sum :global(:is(th, td)) { padding: var(--sp-2) var(--sp-3) var(--sp-2) 0; text-align: left; vertical-align: top; border-bottom: .5px solid var(--line); }
  .sum :global(th) { color: var(--text-3); font-size: var(--fs-footnote); font-weight: var(--fw-semibold); }
  .sum :global(:is(th, td):last-child) { padding-right: 0; }
  .sum :global(:is(h1, h2, h3, h4)) { margin: var(--sp-5) 0 var(--sp-2); font-size: var(--fs-body); font-weight: var(--fw-semibold); }
  .sum :global(p) { margin: 0 0 var(--sp-2); }
  .sum :global(:is(ul, ol)) { margin: 0 0 var(--sp-2); padding-left: 20px; }
  .sum :global(.ts) { padding: 0 2px; border: 0; border-radius: var(--r-xs); background: none; color: var(--accent-text); font: inherit; font-size: .88em; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .sum :global(.ts:hover) { text-decoration: underline; }
  .sum-cost { margin: var(--sp-5) 0 0; padding-top: var(--sp-2); border-top: .5px solid var(--line); color: var(--text-3); font-size: var(--fs-footnote); font-variant-numeric: tabular-nums; }
  .sum-edit { margin-top: var(--sp-4); display: grid; gap: var(--sp-2); }
  .sum-edit textarea { min-height: 300px; font: 13px/1.55 var(--font-mono); resize: vertical; }
  .sum-empty { margin-top: var(--sp-4); padding: var(--sp-5); border-radius: var(--r-xl); background: var(--bg-inset); display: grid; gap: var(--sp-2); justify-items: start; }
  .sum-empty h2 { margin: 0; font-size: var(--fs-body); font-weight: var(--fw-semibold); }
  .pop-wrap { position: relative; }
  .pop { position: absolute; z-index: 10; right: 0; top: calc(100% + var(--sp-1)); box-sizing: border-box; padding: 5px; border-radius: var(--r-lg); background: var(--mat-menu);
    -webkit-backdrop-filter: var(--blur); backdrop-filter: var(--blur); box-shadow: inset 0 0 0 .5px var(--edge), var(--shadow-menu); animation: rise var(--dur) var(--ease-out); user-select: none; }
  .tip { position: fixed; z-index: 20; max-width: 280px; padding: 4px 8px; border-radius: var(--r-sm); background: var(--mat-menu); -webkit-backdrop-filter: var(--blur); backdrop-filter: var(--blur);
    box-shadow: inset 0 0 0 .5px var(--edge), var(--shadow-menu); color: var(--text); font-size: var(--fs-caption); line-height: var(--lh-caption); pointer-events: none; }
  .pop.left { left: 0; right: auto; }
  /* DESIGN.md › Motion: popovers enter with an 8px rise and a fade. */
  @keyframes rise { from { opacity: 0; transform: translateY(8px); } }
  @media (prefers-reduced-motion: reduce) { .pop { animation: none; } }
  .regen { width: min(520px, calc(100vw - 48px)); max-height: calc(100vh - 48px); overflow: auto; box-sizing: border-box; margin: auto; padding: var(--sp-5); border: 0;
    border-radius: var(--r-xl); background: var(--bg-raised); color: var(--text);
    box-shadow: inset 0 0 0 .5px var(--edge), var(--shadow-window); }
  .regen[open] { display: grid; gap: var(--sp-3); animation: rise var(--dur) var(--ease-out); }
  .regen::backdrop { background: rgba(0, 0, 0, .35); }
  @media (prefers-reduced-motion: reduce) { .regen[open] { animation: none; } }
  .regen form { display: contents; }
  .regen h3 { margin: 0; font-size: var(--fs-title3); font-weight: var(--fw-semibold); }
  .regen textarea { min-height: 120px; }
  .field { display: grid; gap: var(--sp-1); }
  .label { font-weight: var(--fw-medium); }
  .field textarea { resize: vertical; }
  .est { margin: 0; color: var(--caution-text); font-size: var(--fs-footnote); }
  .vmenu { width: 340px; }
  .vrow { display: flex; align-items: center; gap: 2px; }
  .ask { flex: 1; padding: 8px 10px; }
  .del-ask { color: var(--text-2); }
  .btn.danger { color: var(--danger-text); }
  .pk { flex: 1; min-width: 0; display: flex; flex-direction: column; align-items: stretch; padding: 4px 10px; border: 0; border-radius: var(--r-sm); background: none; color: var(--text); font: inherit; text-align: left; }
  .pk:hover, .pk:focus-visible { background: var(--accent); color: var(--on-accent); outline: none; }
  .pk:hover .pk-m, .pk:focus-visible .pk-m { color: inherit; }
  .pk-t { display: flex; align-items: center; justify-content: space-between; gap: var(--sp-2); }
  .trunc { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pk-m { font-size: var(--fs-footnote); line-height: var(--lh-footnote); color: var(--text-3); font-variant-numeric: tabular-nums; }
</style>
