<!-- Meeting notes › Folders: whether a new meeting gets a suggested folder (story 11). The Decision model picks it,
     else the Fast model; the pill says where the meeting's title and opening lines go. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Ai } from "./AiProviders.svelte";
  import HostPill from "./HostPill.svelte";

  let { ai }: { ai: Ai | null } = $props();
  let on = $state(true);
  let error = $state("");
  invoke<{ suggest: boolean }>("folders_list").then((r) => (on = r.suggest), (e) => (error = String(e)));

  // The provider that decides: the Decision model's, or the Fast model's while that is "fast".
  const provider = $derived.by(() => {
    const d = ai?.decide ?? "fast";
    const id = d === "none" ? null : d === "fast" ? ai?.fast?.provider : +d.split("|")[0];
    return ai?.providers.find((p) => p.id === id);
  });
  async function set(next: boolean) {
    error = "";
    try {
      await invoke("folder_suggest_set", { on: next });
      on = next;
    } catch (e) {
      error = String(e);
    }
  }
</script>

<section aria-labelledby="fs-h">
  <h2 id="fs-h">Folders</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="fs-on">Suggest a folder for new meetings</label><span class="desc">{provider
        ? "Once you have folders, a new meeting shows the one it seems to belong in, for you to accept or dismiss. The meeting's name and how it starts go to your Decision model, or the Fast model."
        : "Needs a Fast model or a Decision model, set in AI providers."}</span></span>
      <span class="end">{#if provider}<HostPill off={provider.off_device} />{/if}<input id="fs-on" type="checkbox" role="switch" class="switch" checked={on} onchange={(e) => set(e.currentTarget.checked)} /></span>
    </li>
  </ul>
  <p class="err" role="status">{error}</p>
</section>
