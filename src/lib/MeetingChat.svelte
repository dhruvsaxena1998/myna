<!-- Meeting notes › Ask: the Chat model that answers questions on a meeting's Ask tab (Main unless picked). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Ai } from "./AiProviders.svelte";
  import ModelRow from "./ModelRow.svelte";

  type Prefs = { model: string; gone: boolean };
  let { ai }: { ai: Ai | null } = $props();
  let prefs = $state<Prefs | null>(null);
  let error = $state("");
  let rev = $state(0);

  // Read again whenever the providers change: removing one makes it Not set.
  $effect(() => {
    void ai;
    invoke<Prefs>("chat_prefs_get").then((p) => (prefs = p), (e) => (error = String(e)));
  });
  async function pick(model: string) {
    const was = prefs;
    error = "";
    prefs = { model, gone: model === was?.model && !!was?.gone };
    try {
      await invoke("chat_prefs_set", { model });
    } catch (err) {
      prefs = was;
      error = String(err);
    }
    rev++;
  }
</script>

<section aria-labelledby="mc-h">
  <h2 id="mc-h">Ask</h2>
  <p class="help">Ask questions on a meeting's page. The model looks up the parts it needs; lines left out of your notes stay out.</p>
  {#if prefs}
    <ul class="list">
      <ModelRow id="mc-model" name="Chat model" base="main" value={prefs.model} gone={prefs.gone} {ai} {rev} onpick={pick} />
    </ul>
  {/if}
  <p class="err" role="status">{error}</p>
</section>
