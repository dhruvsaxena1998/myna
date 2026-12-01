<!-- Ask this meeting (#252): the meeting page's Ask tab. A thread kept with the meeting; each answer streams in,
     says how many passages it looked up, and its [hh:mm:ss] open the transcript there (the page's `answer` snippet). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { Snippet } from "svelte";
  import { tick } from "svelte";
  import HostPill from "./HostPill.svelte";
  import type { Cost } from "./meetings";

  type Msg = { id: number; role: "user" | "assistant"; text: string; passages: number[]; fallback: boolean; model: string | null; cost: Cost | null; created: number };
  // `hidden` rather than unmounting, so a question asked keeps going while another tab shows.
  let { id, answer, hidden = false }: { id: number; answer: Snippet<[string]>; hidden?: boolean } = $props();

  let msgs = $state<Msg[]>([]);
  let model = $state<{ model: string; off: boolean } | null>(null);
  let noModel = $state(""); // why there's no Chat model: "Chat model: Not set", or Main's
  let q = $state("");
  let busy = $state(false);
  let streaming = $state(""); // the answer so far
  let error = $state("");
  let copied = $state<number | null>(null);
  let list = $state<HTMLElement>();
  let timer: ReturnType<typeof setTimeout>;
  let shown = 0; // which meeting's thread is showing, bumped when `id` changes: an answer for the last one is dropped

  // Chat's own pick is Not set: Meeting notes, where its row is; else Main is missing: AI providers.
  const onsetup = () => invoke("settings_open", { page: noModel.startsWith("Chat model") ? "meetings" : "ai" });
  const usd = (n: number) => "$" + (n >= 1 ? n.toFixed(2) : n.toPrecision(2));
  const price = (c: Cost | null) => (!c ? "" : c.kind === "usd" ? usd(c.usd) : c.kind === "free" ? "Free" : "Cost unknown");
  const loadModel = () =>
    invoke<{ model: string; off: boolean }>("chat_model").then((m) => ((model = m), (noModel = "")), (e) => ((model = null), (noModel = String(e))));

  $effect(() => {
    const m = id;
    shown++, (busy = false), (streaming = ""), (error = ""), (q = "");
    invoke<Msg[]>("chat_get", { id: m }).then((r) => ((msgs = r), bottom()), (e) => (error = String(e)));
    loadModel();
    const offStream = listen<{ id: number; text: string }>("chat-stream", ({ payload }) => {
      if (payload.id === m && busy) (streaming = payload.text), bottom();
    });
    // A model set in Settings shows here on coming back.
    const offFocus = getCurrentWindow().onFocusChanged(({ payload }) => payload && loadModel());
    return () => void [offStream, offFocus].forEach((o) => o.then((f) => f()));
  });

  // The side panel scrolls, not the thread: bring the newest message into view.
  async function bottom() {
    await tick();
    list?.lastElementChild?.scrollIntoView({ block: "end" });
  }

  async function ask() {
    const question = q.trim();
    if (!question || busy) return;
    (error = ""), (busy = true), (streaming = ""), (q = "");
    const asked = shown;
    const mine: Msg = { id: -1, role: "user", text: question, passages: [], fallback: false, model: null, cost: null, created: Date.now() };
    msgs = [...msgs, mine];
    bottom();
    try {
      const a = await invoke<Msg>("chat_ask", { id, question });
      if (asked !== shown) return; // kept with its meeting; shows when that thread loads
      msgs = [...msgs, a];
    } catch (e) {
      if (asked !== shown) return;
      msgs = msgs.filter((m) => m !== mine);
      (q = question), (error = String(e));
    }
    (busy = false), (streaming = "");
    bottom();
  }

  async function clear() {
    error = "";
    try {
      await invoke("chat_clear", { id });
      msgs = [];
    } catch (e) {
      error = String(e);
    }
  }

  async function copy(m: Msg) {
    try {
      await invoke("text_copy", { text: m.text });
      copied = m.id;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = null), 1500);
    } catch (e) {
      error = String(e);
    }
  }

  const looked = (m: Msg) => {
    const n = m.passages.length;
    if (!n) return m.fallback ? "Found nothing to look up" : "Answered from the summary";
    return `${m.fallback ? "Answered from" : "Looked up"} ${n} passage${n === 1 ? "" : "s"}`;
  };
</script>

<div class="ask" {hidden}>
  {#if !model && !msgs.length}
    <div class="empty">
      <p class="name">Set a {noModel.startsWith("Chat model") ? "Chat" : "Main"} model to ask questions</p>
      <p class="help">Answers come from an AI model you choose. It reads only the parts of the meeting it looks up.</p>
      <button class="btn" onclick={onsetup}>Set up</button>
    </div>
  {:else}
    <div class="thread" bind:this={list} aria-live="polite">
      {#if !msgs.length && !busy}
        <p class="help">Ask anything about this meeting. Answers cite times you can click.</p>
      {/if}
      {#each msgs as m (m.id + ":" + m.created)}
        {#if m.role === "user"}
          <p class="q">{m.text}</p>
        {:else}
          <div class="a">
            {@render answer(m.text)}
            <p class="meta">
              <span>{looked(m)}{m.model ? ` · ${m.model}` : ""}{m.cost ? ` · ${price(m.cost)}` : ""}</span>
              <button class="btn small" onclick={() => copy(m)}>{copied === m.id ? "Copied" : "Copy"}</button>
            </p>
          </div>
        {/if}
      {/each}
      {#if busy}
        <div class="a" aria-busy="true">
          {#if streaming}{@render answer(streaming)}{:else}<p class="help">Looking it up…</p>{/if}
        </div>
      {/if}
    </div>
    <form class="box" onsubmit={(e) => (e.preventDefault(), ask())}>
      <textarea rows="2" placeholder="Ask about this meeting" aria-label="Ask about this meeting" bind:value={q} disabled={!model}
        onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && (e.preventDefault(), ask())}></textarea>
      <div class="end">
        {#if model}<HostPill off={model.off} />{:else}<button type="button" class="btn small" onclick={onsetup}>Set up a model</button>{/if}
        <span class="grow"></span>
        {#if msgs.length}<button type="button" class="btn small" disabled={busy} onclick={clear}>Clear</button>{/if}
        <button class="btn small primary" disabled={busy || !q.trim() || !model}>Ask</button>
      </div>
    </form>
  {/if}
  {#if error}<p class="err" role="status">{error}</p>{/if}
</div>

<style>
  .ask[hidden] { display: none; }
  .ask { display: flex; flex-direction: column; gap: var(--sp-3); min-height: 100%; }
  .thread { display: grid; gap: var(--sp-3); }
  .q { justify-self: end; max-width: 85%; margin: 0; padding: var(--sp-2) var(--sp-3); border-radius: var(--r-lg); background: var(--bg-raised, var(--bg-window)); overflow-wrap: break-word; user-select: text; }
  .a { user-select: text; }
  .meta { display: flex; align-items: center; gap: var(--sp-2); margin: var(--sp-1) 0 0; color: var(--text-3); font-size: var(--fs-footnote); }
  .meta span { flex: 1; }
  .box { position: sticky; bottom: 0; display: grid; gap: var(--sp-2); margin-top: auto; padding: var(--sp-2) 0 0; background: var(--bg-inset); }
  .box textarea { width: 100%; resize: vertical; min-height: 44px; }
  .end { display: flex; align-items: center; gap: var(--sp-2); }
  .grow { flex: 1; }
  .empty { display: grid; justify-items: start; gap: var(--sp-2); padding: var(--sp-4) 0; }
  .name { margin: 0; font-weight: var(--fw-semibold); }
  .help { margin: 0; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .err { margin: 0; color: var(--danger-text); font-size: var(--fs-footnote); }
</style>
