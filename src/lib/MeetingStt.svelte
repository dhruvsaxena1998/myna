<!-- Meeting notes › Models: Transcribe with (#45), the default for new meetings, and the saved Endpoint the pill offers after each meeting (#478). An Endpoint is saved only once its model passes Test. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { isAgent, type Ai, type Model } from "./AiProviders.svelte";
  import HostPill from "./HostPill.svelte";
  import type { Cost, SttPick } from "./meetings";

  import type { Snippet } from "svelte";

  // `local`: the Speech-to-text model row, shown only while the Local model transcribes. `localName`: that model, which
  // still takes the possibly-muted stretches when an Endpoint does the rest.
  let { ai, local, localName = "" }: { ai: Ai | null; local?: Snippet; localName?: string } = $props();
  type Check = { ms: number; segments: number; cost: Cost };
  let value = $state<SttPick>({ kind: "local" }); // the default for new meetings
  let kept = $state<{ provider: number; model: string } | null>(null); // the saved Endpoint, kept also while the default is Local
  let endpoint = $state(false); // Transcribe with says Endpoint: the default, Not set, or picked here and not tested yet
  let pid = $state<number | null>(null);
  let model = $state("");
  let list = $state<string[]>([]);
  let listing = $state(false); // OpenRouter's list is on its way: its menu shows, disabled, so nothing swaps in later
  let test = $state<{ st: "run" } | { st: "err"; msg: string } | { st: "ok"; c: Check; asDefault: boolean } | null>(null);
  let error = $state("");

  // Agents take no audio: neither CLI has an audio input.
  const providers = $derived((ai?.providers ?? []).filter((p) => !isAgent(p.kind)));
  const saved = $derived(value.kind === "endpoint" ? value : null);
  const savedProv = $derived(saved ? providers.find((p) => p.id === saved.provider) : undefined);
  const keptProv = $derived(kept ? providers.find((p) => p.id === kept!.provider) : undefined);
  const keptName = $derived(keptProv?.name ?? "Unknown provider");
  const prov = $derived(providers.find((p) => p.id === pid));
  const usd = (n: number) => "$" + (n >= 0.01 ? n.toFixed(2) : n.toPrecision(2));
  const price = (c: Cost) => (c.kind === "usd" ? usd(c.usd) : c.kind === "free" ? "Free" : "Cost unknown");
  const desc = $derived(
    value.kind === "not_set" ? "Not set: its provider was removed. New meetings wait until you pick a model again or choose Local model."
      : saved ? `New meetings: ${saved.model} · ${savedProv?.name ?? "Unknown provider"}, after the meeting. The pill asks first. What you say while muted stays on this Mac${localName ? `, with ${localName}` : ""}.`
      : endpoint ? "Still the Local model until a model passes Test."
      : kept ? `New meetings: the Local model. After each one, the pill offers ${keptName} for 10 s.`
      : "New meetings: the Local model, after the meeting. Nothing leaves this Mac.",
  );

  // Read again whenever the providers change: removing one makes it Not set.
  $effect(() => {
    void ai;
    Promise.all([invoke<SttPick>("meeting_stt_get"), invoke<SttPick | null>("meeting_stt_endpoint_get")]).then(([v, k]) => {
      value = v;
      endpoint = v.kind !== "local";
      kept = k?.kind === "endpoint" ? { provider: k.provider, model: k.model } : null;
      if (kept) [pid, model] = [kept.provider, kept.model];
    }, (e) => (error = String(e)));
  });
  // OpenRouter lists its transcription models; any other provider's model id is typed in.
  $effect(() => {
    const p = prov;
    list = [];
    listing = p?.kind === "openrouter";
    if (p?.kind === "openrouter") invoke<Model[]>("meeting_stt_models", { id: p.id }).then((l) => { if (prov?.id === p.id) list = l.map((m) => m.id); }, () => {})
      .finally(() => { if (prov?.id === p.id) listing = false; });
  });

  async function via(v: string) {
    error = "";
    test = null;
    try {
      if (v === "endpoint") {
        endpoint = true;
        pid ??= providers[0]?.id ?? null;
        if (!kept) return; // stays the Local model until a model passes Test
        await invoke("meeting_stt_endpoint"); // the saved one, with no new Test
        value = { kind: "endpoint", ...kept };
        return;
      }
      await invoke("meeting_stt_local");
      (value = { kind: "local" }), (endpoint = false);
    } catch (e) {
      error = String(e);
    }
  }
  // Remove: no confirmation, one Test brings it back.
  async function remove() {
    error = "";
    test = null;
    try {
      await invoke("meeting_stt_remove");
      (value = { kind: "local" }), (endpoint = false), (kept = null), (pid = null), (model = "");
    } catch (e) {
      error = String(e);
    }
  }
  async function run() {
    if (!prov) return;
    test = { st: "run" };
    try {
      const asDefault = endpoint; // Transcribe with on Local model: saved for the pill only
      const c = await invoke<Check>("meeting_stt_test", { provider: prov.id, model: model.trim(), asDefault });
      test = { st: "ok", c, asDefault };
      kept = { provider: prov.id, model: model.trim() };
      if (asDefault) value = { kind: "endpoint", ...kept };
    } catch (e) {
      test = { st: "err", msg: String(e) };
    }
  }
</script>

<!-- DESIGN.md › Field: an error line starts with an alert icon. -->
{#snippet alert()}<svg class="ic alert" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M12 8v5M12 16.5v.01" /></svg>{/snippet}

<li class="row wide">
  <span><label class="name" for="stt-via">Transcribe with</label><span class="desc" title={desc}>{desc}</span></span>
  <span class="end">
    {#if !endpoint}<HostPill off={false} />{:else if savedProv}<HostPill off={savedProv.off_device} what="audio" />{/if}
    <select id="stt-via" class="select" value={endpoint ? "endpoint" : "local"} onchange={(e) => via(e.currentTarget.value)}>
      <option value="local">Local model</option>
      <option value="endpoint" disabled={!providers.length}>Endpoint</option>
    </select>
  </span>
</li>
{#if !endpoint}{@render local?.()}{/if}
{#if providers.length}
  {@const msg = test?.st === "err" ? test.msg : ""}
  <li class="row wide ep">
    <span><span class="name">Endpoint</span>
      <span class="desc test" class:bad={msg} aria-live="polite" title={msg || undefined}>
        {#if !test}{kept ? `Saved: ${kept.model} · ${keptName}.` : "Test sends a 5 s clip. The model is used only if its reply has timestamps."}
        {:else if test.st === "run"}Checking…
        {:else if test.st === "err"}{@render alert()}{msg}
        {:else}Works · {test.c.segments} segment{test.c.segments === 1 ? "" : "s"} · {(test.c.ms / 1000).toFixed(1)} s · {price(test.c.cost)}. {test.asDefault ? "New meetings use it." : "The pill offers it after each meeting."}{/if}
      </span></span>
    <span class="end">
      {#if keptProv}<HostPill off={keptProv.off_device} what="audio" />{/if}
      <select class="select" aria-label="Provider" value={pid ?? ""} onchange={(e) => ((pid = +e.currentTarget.value), (model = ""), (test = null))}>
        {#if pid === null}<option value="" disabled>Choose a provider</option>{/if}
        {#each providers as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
      </select>
      {#if prov?.kind === "openrouter" && (listing || list.length)}
        <select class="select" aria-label="Transcription model" bind:value={model} disabled={listing && !list.length} onchange={() => (test = null)}>
          {#if !model}<option value="" disabled>{listing && !list.length ? "Loading models…" : "Choose a model"}</option>{/if}
          {#each [...new Set([...list, ...(model ? [model] : [])])] as m (m)}<option value={m}>{m}</option>{/each}
        </select>
      {:else}
        <input class="input" aria-label="Transcription model" placeholder="Model id" spellcheck="false" autocomplete="off" bind:value={model} oninput={() => (test = null)} />
      {/if}
      <button class="btn" disabled={!prov || !model.trim() || test?.st === "run"} onclick={run}>Test</button>
      {#if kept}<button class="btn quiet sm" aria-label="Remove the saved Endpoint" onclick={remove}>Remove</button>{/if}
    </span>
  </li>
{/if}
{#if error}<li class="row"><span class="desc bad">{@render alert()}{error}</span></li>{/if}

<style>
  .desc.test { color: var(--text-3); font-variant-numeric: tabular-nums; }
  /* Provider, model and Test wrap instead of running off a narrow window. */
  .ep .end { flex-wrap: wrap; justify-content: flex-end; }
  /* One width for the menu and the typed id, so the row never shifts when the list arrives or the provider changes. */
  .ep .end > :is(.select, .input) { width: 220px; min-width: 0; max-width: 100%; }
  /* A Test's reason is what the user acts on, so it wraps instead of truncating. */
  .desc.bad, .desc.test.bad { color: var(--danger-text); white-space: normal; }
  .alert { width: var(--ic-sm); height: var(--ic-sm); margin: 1px var(--sp-1) 0 0; vertical-align: top; }
</style>
