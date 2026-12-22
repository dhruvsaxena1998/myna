<!-- The window picker: which of the call app's windows a meeting's video records, with a picture of each. A small window beside the
     pill, which is one row and has no room for pictures. It's kept out of screen shares (contentProtected in tauri.conf.json). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";

  type Win = { id: number; title: string; preview: string | null };
  let windows = $state<Win[]>([]);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const LATER = 30_000; // unanswered this long, it goes; the pill's window button brings it back

  const later = () => (clearTimeout(timer), void invoke("video_later").catch(() => {}));
  const pick = (window: number | null) => (clearTimeout(timer), void invoke("video_pick", { window }).catch(() => {})); // the pill says how the video goes

  $effect(() => {
    const un = listen<Win[]>("window-pick", async ({ payload }) => {
      windows = payload;
      clearTimeout(timer);
      // With the pill hidden there is no button to bring it back, so it stays.
      const notes = await invoke<{ show_pill?: boolean } | null>("meeting_get").catch(() => null);
      if (notes?.show_pill !== false) timer = setTimeout(later, LATER);
    });
    return () => (clearTimeout(timer), void un.then((f) => f()));
  });
</script>

<main aria-labelledby="pick-h">
  <header>
    <h1 id="pick-h">Which window is the meeting in?</h1>
    <button class="btn quiet icon" aria-label="Close" title="Close" onclick={later}><svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 7l10 10M17 7 7 17" /></svg></button>
  </header>
  <ul>
    {#each windows as w (w.id)}
      <li>
        <button class="win" title={w.title} onclick={() => pick(w.id)}>
          <span class="pic">{#if w.preview}<img src={w.preview} alt="" />{:else}<span>No preview: minimised or hidden</span>{/if}</span>
          <span class="title">{w.title || "Untitled window"}</span>
        </button>
      </li>
    {/each}
  </ul>
  <footer><span>Only the window you pick is recorded.</span><button class="btn" onclick={() => pick(null)}>No video</button></footer>
</main>

<style>
  main { box-sizing: border-box; height: 100vh; display: flex; flex-direction: column; gap: var(--sp-3); padding: var(--sp-4);
    background: var(--bg-raised); color: var(--text); border: 1px solid var(--line-strong); border-radius: var(--r-lg); overflow: hidden; }
  header, footer { display: flex; align-items: center; justify-content: space-between; gap: var(--sp-3); }
  h1 { margin: 0; font-size: var(--fs-title3); font-weight: var(--fw-medium); }
  footer { font-size: var(--fs-caption); color: var(--text-2); }
  ul { --pic: 116px; flex: 1; min-height: 0; margin: 0; padding: 2px; list-style: none; overflow-y: auto; display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-3); align-content: start; }
  li { min-width: 0; }
  .win { box-sizing: border-box; width: 100%; padding: var(--sp-2); display: grid; gap: var(--sp-2); text-align: left; font: inherit; color: inherit;
    background: transparent; border: 1px solid var(--line-strong); border-radius: var(--r-md); }
  .win:hover { border-color: var(--accent); }
  .win:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 1px; }
  .pic { height: var(--pic); display: grid; place-items: center; overflow: hidden; border-radius: var(--r-sm); background: var(--bg-inset); font-size: var(--fs-caption); color: var(--text-2); }
  img { width: 100%; height: var(--pic); object-fit: contain; }
  .title { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-size: var(--fs-caption); }
</style>
