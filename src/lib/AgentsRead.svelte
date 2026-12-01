<!-- Settings › Meeting notes › Your coding agents (#250): the switch that lets `myna mcp` answer. How to add Myna to an
     agent lives in the docs on GitHub, not here (meetings-mcp issue 07). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import HostPill from "$lib/HostPill.svelte";

  const GUIDE = "https://github.com/dhruvsaxena1998/myna/blob/main/docs/connect-your-agent.md";
  let on = $state(false);
  let error = $state("");

  invoke<{ on: boolean }>("agents_read_get").then((r) => (on = r.on), (e) => (error = String(e)));

  async function run(f: () => Promise<unknown>) {
    error = "";
    try {
      await f();
    } catch (e) {
      error = String(e);
    }
  }
  const set = (next: boolean) => run(async () => (await invoke("agents_read_set", { on: next }), (on = next)));
</script>

<section aria-labelledby="agents-h">
  <h2 id="agents-h">Your coding agents</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="agents-read">Let your coding agents read your meetings</label><span class="desc">Claude Code, Codex and other agents can list, search and read your meetings, even with Myna closed. What they read goes to their AI provider. Lines left out of your notes stay out.</span></span>
      <span class="end"><HostPill off={true} /><input id="agents-read" type="checkbox" role="switch" class="switch" checked={on} onchange={(e) => set(e.currentTarget.checked)} /></span>
    </li>
    <li class="row">
      <span><span class="name">Connect an agent</span><span class="desc">The steps for Claude Code, Codex and other agents, on GitHub.</span></span>
      <span class="end"><button class="btn" onclick={() => run(() => invoke("open_link", { url: GUIDE }))}>How to connect</button></span>
    </li>
  </ul>
  <p class="err" role="status">{error}</p>
</section>
