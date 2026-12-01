<!-- Settings › Meeting notes › Your coding agents (#250): the switch that lets `myna mcp` answer, and the lines that add it to an agent. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import HostPill from "$lib/HostPill.svelte";

  let on = $state(false);
  let exe = $state(""); // this Myna's own binary, which the agent starts as `<exe> mcp`
  let error = $state("");
  let copied = $state("");
  let timer: ReturnType<typeof setTimeout>;

  invoke<{ on: boolean; exe: string }>("agents_read_get").then((r) => ({ on, exe } = r), (e) => (error = String(e)));

  async function set(next: boolean) {
    error = "";
    try {
      await invoke("agents_read_set", { on: next });
      on = next;
    } catch (e) {
      error = String(e);
    }
  }
  const q = (s: string) => (/^[\w./-]+$/.test(s) ? s : `"${s.replace(/(["\\$`])/g, "\\$1")}"`);
  const lines = $derived([
    { id: "claude", name: "Claude Code", desc: "Run this in Terminal.", text: `claude mcp add myna -- ${q(exe)} mcp` },
    { id: "codex", name: "Codex", desc: "Add this to ~/.codex/config.toml.", text: `[mcp_servers.myna]\ncommand = ${JSON.stringify(exe)}\nargs = ["mcp"]` },
    { id: "other", name: "Other agents", desc: "An MCP server over stdio: this command, with the argument mcp.", text: exe },
  ]);
  async function copy(id: string, text: string) {
    error = "";
    try {
      await invoke("text_copy", { text });
      copied = id;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = ""), 1500);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<section aria-labelledby="agents-h">
  <h2 id="agents-h">Your coding agents</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="agents-read">Let your coding agents read your meetings</label><span class="desc">Claude Code, Codex and other agents can list, search and read your meetings, even with Myna closed. What they read goes to their AI provider. Lines left out of your notes stay out.</span></span>
      <span class="end"><HostPill off={true} /><input id="agents-read" type="checkbox" role="switch" class="switch" checked={on} onchange={(e) => set(e.currentTarget.checked)} /></span>
    </li>
    {#if on && exe}
      {#each lines as l (l.id)}
        <li class="row">
          <span><span class="name">{l.name}</span><span class="desc">{l.desc}</span><code class="mono cmd">{l.text}</code></span>
          <span class="end"><button class="btn" style="min-width: 72px" onclick={() => copy(l.id, l.text)}>{copied === l.id ? "Copied" : "Copy"}</button></span>
        </li>
      {/each}
    {/if}
  </ul>
  <p class="err" role="status">{error}</p>
</section>

<style>
  /* A command to copy, not a label: it wraps rather than widening the row. */
  .cmd { display: block; margin-top: var(--sp-1); color: var(--text-2); font-size: var(--fs-footnote); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
</style>
