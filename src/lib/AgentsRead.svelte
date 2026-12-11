<!-- Settings › General › Your coding agents (#250, #475): the switch that lets `myna mcp` and the `myna` command answer,
     and the button that puts `myna` on the PATH. How to add Myna to an agent lives in the docs on GitHub, not here
     (meetings-mcp issue 07). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import HostPill from "$lib/HostPill.svelte";

  const GUIDE = "https://github.com/dhruvsaxena1998/myna/blob/main/docs/connect-your-agent.md";
  let on = $state(false);
  let installed = $state(false);
  let error = $state("");

  invoke<{ on: boolean }>("agents_read_get").then((r) => (on = r.on), (e) => (error = String(e)));
  const check = () => invoke<{ installed: boolean }>("cli_get").then((r) => (installed = r.installed));
  check().catch((e) => (error = String(e)));

  async function run(f: () => Promise<unknown>) {
    error = "";
    try {
      await f();
    } catch (e) {
      error = String(e);
    }
  }
  // What's on disk after it, even when it fails: the row never says Installed for a link that isn't there.
  const install = () => run(() => invoke("cli_install").finally(() => check().catch(() => {})));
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
      <!-- shortcut: doesn't check that ~/.local/bin is on the user's shell PATH (a GUI app can't see it reliably); the guide says how to add it. -->
      <span><span class="name">Command-line tool</span><span class="desc">{installed ? "Installed: run myna in Terminal. Run myna skill setup to teach your agents the command." : "Puts the myna command in ~/.local/bin, for you and your agents in Terminal. No admin password."}</span></span>
      <span class="end"><button class="btn" onclick={install}>{installed ? "Install again" : "Install command-line tool"}</button></span>
    </li>
    <li class="row">
      <span><span class="name">Connect an agent</span><span class="desc">The steps for Claude Code, Codex and other agents, on GitHub.</span></span>
      <span class="end"><button class="btn" onclick={() => run(() => invoke("open_link", { url: GUIDE }))}>How to connect</button></span>
    </li>
  </ul>
  <p class="err" role="status">{error}</p>
</section>
