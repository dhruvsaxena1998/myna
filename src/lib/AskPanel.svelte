<!-- Ask this meeting (#252): the meeting page's Ask panel, a chat. A thread kept with the meeting; each answer shows what
     it looks up as it goes, streams in, and its [hh:mm:ss] open the transcript there (the page's `answer` snippet). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { Snippet } from "svelte";
  import { tick } from "svelte";
  import HostPill from "./HostPill.svelte";
  import type { Cost } from "./meetings";

  type Msg = { id: number; role: "user" | "assistant"; text: string; passages: number[]; fallback: boolean; steps: string[]; model: string | null; cost: Cost | null; created: number };
  // `hidden` rather than unmounting, so a question asked keeps going while another tab shows.
  let { id, answer, hidden = false }: { id: number; answer: Snippet<[string]>; hidden?: boolean } = $props();

  let msgs = $state<Msg[]>([]);
  let model = $state<{ model: string; off: boolean } | null>(null);
  let noModel = $state(""); // why there's no Chat model: "Chat model: Not set", or Main's
  let q = $state("");
  let busy = $state(false);
  let streaming = $state(""); // the answer so far
  let steps = $state<string[]>([]); // what it has looked up so far for the question being answered
  let error = $state("");
  let copied = $state<number | null>(null);
  let list = $state<HTMLElement>();
  let timer: ReturnType<typeof setTimeout>;
  let shown = 0; // which meeting's thread is showing, bumped when `id` changes: an answer for the last one is dropped

  const SUGGEST = ["What was decided?", "What did I agree to do?", "What happens next?"];

  // Chat's own pick is Not set: Meeting notes, where its row is; else Main is missing: AI providers.
  const onsetup = () => invoke("settings_open", { page: noModel.startsWith("Chat model") ? "meetings" : "ai" });
  const usd = (n: number) => "$" + (n >= 1 ? n.toFixed(2) : n.toPrecision(2));
  const price = (c: Cost | null) => (!c ? "" : c.kind === "usd" ? usd(c.usd) : c.kind === "free" ? "Free" : "Cost unknown");
  const loadModel = () =>
    invoke<{ model: string; off: boolean }>("chat_model").then((m) => ((model = m), (noModel = "")), (e) => ((model = null), (noModel = String(e))));

  $effect(() => {
    const m = id;
    shown++, (busy = false), (streaming = ""), (steps = []), (error = ""), (q = "");
    invoke<Msg[]>("chat_get", { id: m }).then((r) => ((msgs = r), bottom()), (e) => (error = String(e)));
    loadModel();
    const offStream = listen<{ id: number; text: string }>("chat-stream", ({ payload }) => {
      if (payload.id === m && busy) (streaming = payload.text), bottom();
    });
    const offStep = listen<{ id: number; text: string }>("chat-step", ({ payload }) => {
      if (payload.id === m && busy) (steps = [...steps, payload.text]), (streaming = ""), bottom(); // what it said before looking isn't the answer
    });
    // A model set in Settings shows here on coming back.
    const offFocus = getCurrentWindow().onFocusChanged(({ payload }) => payload && loadModel());
    return () => void [offStream, offStep, offFocus].forEach((o) => o.then((f) => f()));
  });

  // The side panel scrolls, not the thread: bring the newest message into view.
  async function bottom() {
    await tick();
    list?.lastElementChild?.scrollIntoView({ block: "end" });
  }

  async function ask() {
    const question = q.trim();
    if (!question || busy) return;
    (error = ""), (busy = true), (streaming = ""), (steps = []), (q = "");
    const asked = shown;
    const mine: Msg = { id: -1, role: "user", text: question, passages: [], fallback: false, steps: [], model: null, cost: null, created: Date.now() };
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

{#snippet did(list: string[], going: boolean)}
  {#if list.length}
    <ul class="steps">
      {#each list as st, i (i)}
        <li><svg viewBox="0 0 24 24" aria-hidden="true">{#if going && i === list.length - 1}<circle cx="11" cy="11" r="6" /><path d="M20 20l-4-4" />{:else}<path d="M5 12.5l4.5 4.5L19 7.5" />{/if}</svg>{st}</li>
      {/each}
    </ul>
  {/if}
{/snippet}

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
        <div class="hello">
          <p class="name">Ask about this meeting</p>
          <p class="help">Answers come from the transcript and cite times you can click.</p>
          <div class="chips">{#each SUGGEST as s (s)}<button class="chip" disabled={!model} onclick={() => ((q = s), ask())}>{s}</button>{/each}</div>
        </div>
      {/if}
      {#each msgs as m (m.id + ":" + m.created)}
        {#if m.role === "user"}
          <p class="q">{m.text}</p>
        {:else}
          <div class="a">
            {@render did(m.steps, false)}
            <div class="bub">{@render answer(m.text)}</div>
            <p class="meta">
              <span>{looked(m)}{m.model ? ` · ${m.model}` : ""}{m.cost ? ` · ${price(m.cost)}` : ""}</span>
              <button class="link" onclick={() => copy(m)}>{copied === m.id ? "Copied" : "Copy"}</button>
            </p>
          </div>
        {/if}
      {/each}
      {#if busy}
        <div class="a" aria-busy="true">
          {@render did(steps, !streaming)}
          <div class="bub">{#if streaming}{@render answer(streaming)}{:else}<span class="dots" role="status" aria-label="Looking it up"><i></i><i></i><i></i></span>{/if}</div>
        </div>
      {/if}
    </div>
    <form class="box" onsubmit={(e) => (e.preventDefault(), ask())}>
      <div class="compose">
        <textarea rows="1" placeholder="Ask about this meeting" aria-label="Ask about this meeting" bind:value={q} disabled={!model}
          onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && (e.preventDefault(), ask())}></textarea>
        <div class="end">
          {#if model}<HostPill off={model.off} />{:else}<button type="button" class="btn small" onclick={onsetup}>Set up a model</button>{/if}
          <span class="grow"></span>
          {#if msgs.length}<button type="button" class="link" disabled={busy} onclick={clear}>Clear</button>{/if}
          <button class="send" aria-label="Ask" disabled={busy || !q.trim() || !model}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V6M6 12l6-6 6 6" /></svg></button>
        </div>
      </div>
      {#if error}<p class="err" role="status">{error}</p>{/if}
    </form>
  {/if}
</div>

<style>
  .ask[hidden] { display: none; }
  .ask { display: flex; flex-direction: column; gap: var(--sp-3); min-height: calc(100% - 52px); } /* the panel's height less its sticky head, so the box sits at the bottom */
  .thread { display: flex; flex-direction: column; gap: var(--sp-3); }
  /* DESIGN.md › Chat: the user's message is an accent bubble, right-aligned, radius 18 with the bottom-right corner 6. */
  .q { align-self: flex-end; max-width: 85%; margin: 0; padding: 7px 12px; border-radius: 18px 18px 6px 18px; background: var(--accent); color: var(--on-accent, #fff); overflow-wrap: break-word; user-select: text; }
  .a { align-self: flex-start; max-width: 94%; min-width: 0; user-select: text; }
  .bub { padding: 9px 12px; border-radius: 6px 18px 18px 18px; background: var(--bg-raised); box-shadow: 0 0 0 .5px var(--line); overflow-wrap: break-word; }
  /* The answer is the page's Summary markup: its own outer margins would pad the bubble twice. */
  .bub :global(.sum), .bub :global(.sum > :first-child) { margin-top: 0; }
  .bub :global(.sum), .bub :global(.sum > :last-child) { margin-bottom: 0; }
  .q, .a { animation: rise var(--dur) var(--ease-out); }
  @keyframes rise { from { opacity: 0; transform: translateY(6px); } }
  .steps { display: grid; gap: 2px; margin: 0 0 6px 2px; padding: 0; list-style: none; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .steps li { display: flex; align-items: center; gap: 6px; }
  svg { width: 13px; height: 13px; flex: none; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  /* The details stay out of the way: on the newest answer, and on any answer under the pointer or holding focus. */
  .meta { display: flex; align-items: center; gap: var(--sp-2); margin: 4px 2px 0; color: var(--text-3); font-size: var(--fs-caption); opacity: 0; transition: opacity var(--dur-fast); }
  .a:hover .meta, .a:focus-within .meta, .a:last-child .meta { opacity: 1; }
  .link { padding: 0; border: 0; background: none; color: var(--text-2); font: inherit; text-decoration: underline; }
  .link:disabled { color: var(--text-disabled); }
  .dots { display: inline-flex; gap: 3px; padding: 5px 0; color: var(--text-3); }
  .dots i { width: 5px; height: 5px; border-radius: 50%; background: currentColor; animation: blink 1s infinite; }
  .dots i:nth-child(2) { animation-delay: .15s; }
  .dots i:nth-child(3) { animation-delay: .3s; }
  @keyframes blink { 0%, 60%, 100% { opacity: .25; } 30% { opacity: 1; } }
  .hello { display: grid; justify-items: center; gap: var(--sp-2); padding: var(--sp-5) var(--sp-3); text-align: center; }
  .chips { display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin-top: var(--sp-1); }
  .chip { height: var(--h-ctl-sm); padding: 0 12px; border: 0; border-radius: var(--r-full); background: var(--accent-soft); color: var(--accent-text, var(--accent)); font: inherit; font-size: var(--fs-footnote); }
  .chip:disabled { color: var(--text-disabled); background: var(--fill-field); }
  .box { position: sticky; bottom: 0; display: grid; gap: var(--sp-2); margin-top: auto; padding: var(--sp-2) 0 0; background: var(--bg-inset); }
  .compose { padding: 8px 8px 6px 12px; border-radius: var(--r-lg); background: var(--bg-raised); box-shadow: 0 0 0 .5px var(--line-strong); }
  .compose:focus-within { box-shadow: 0 0 0 2px var(--accent); }
  .compose textarea { display: block; width: 100%; min-height: 20px; max-height: 120px; padding: 0; border: 0; border-radius: 0; background: none; box-shadow: none; outline: none; resize: none; field-sizing: content; color: var(--text); font: inherit; line-height: 20px; }
  .end { display: flex; align-items: center; gap: var(--sp-2); margin-top: 4px; font-size: var(--fs-caption); }
  .grow { flex: 1; }
  .send { display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 50%; background: var(--accent); color: var(--on-accent, #fff); }
  .send:disabled { background: var(--fill-field); color: var(--text-disabled); }
  .empty { display: grid; justify-items: start; gap: var(--sp-2); padding: var(--sp-4) 0; }
  .name { margin: 0; font-weight: var(--fw-semibold); }
  .help { margin: 0; color: var(--text-3); font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .err { margin: 0; color: var(--danger-text); font-size: var(--fs-footnote); }
  @media (prefers-reduced-motion: reduce) { .q, .a, .dots i { animation: none; } }
</style>
