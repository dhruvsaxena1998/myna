<!-- Settings › Meeting notes › Save as Markdown (#251): each finished meeting as a .md file in a folder the user picks. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let md = $state<{ on: boolean; dir: string | null; earlier: number }>({ on: false, dir: null, earlier: 0 });
  let error = $state("");
  let saving = $state(false); // Also save… was pressed: it goes in the background

  const load = () => invoke<typeof md>("markdown_get").then((r) => (md = r), (e) => (error = String(e)));
  load();

  async function run(f: () => Promise<unknown>) {
    error = "";
    try {
      await f();
      await load();
    } catch (e) {
      error = String(e);
    }
  }
  // On with no folder yet: the folder comes first, and a cancel leaves it off.
  const toggle = (on: boolean) => run(() => (on && !md.dir ? invoke("markdown_pick") : invoke("markdown_set", { on })));
  const pick = () => run(async () => ((saving = false), await invoke("markdown_pick")));
  const backfill = () => run(async () => ((saving = true), await invoke("markdown_backfill")));
  const folderName = $derived(md.dir?.split("/").filter(Boolean).pop() ?? "");
</script>

<section aria-labelledby="md-h">
  <h2 id="md-h">Save as Markdown</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="md-on">Save each meeting as Markdown</label><span class="desc">Each finished meeting is written to a folder, like an Obsidian vault, with its summary and transcript, and kept up to date. A file you edit is left alone. Lines left out of your notes stay out.</span></span>
      <input id="md-on" type="checkbox" role="switch" class="switch" checked={md.on} onchange={(e) => toggle(e.currentTarget.checked)} />
    </li>
    {#if md.on && md.dir}
      <li class="row">
        <span><span class="name">Folder</span><span class="desc path" title={md.dir}>{md.dir}</span></span>
        <span class="end"><button class="btn" onclick={() => run(() => invoke("markdown_reveal"))}>Show in Finder</button><button class="btn" onclick={pick}>Change…</button></span>
      </li>
      {#if md.earlier && !saving}
        <li class="row">
          <span><span class="name">Earlier meetings</span><span class="desc">{md.earlier} meeting{md.earlier === 1 ? "" : "s"} recorded before aren’t in {folderName} yet.</span></span>
          <span class="end"><button class="btn" onclick={backfill}>Also save {md.earlier === 1 ? "it" : `all ${md.earlier}`}</button></span>
        </li>
      {/if}
    {/if}
  </ul>
  <p class="err" role="status">{error}</p>
</section>

<style>
  .path { overflow-wrap: anywhere; user-select: text; }
</style>
