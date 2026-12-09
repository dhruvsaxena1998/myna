<!-- A shortcut's keycaps inside one button: it shows the key and changes it (docs/settings.html, recorder). Recorder behaviour: recorder.svelte.ts. -->
<script lang="ts">
  import Keys from "./Keys.svelte";
  import { spoken } from "./shortcut";

  // `name`: what it's for, e.g. "Dictate shortcut". The id is how the recorder returns focus to it.
  let { id, name, key, recording, onclick }: { id: string; name: string; key: string | null | undefined; recording: boolean; onclick: () => void } = $props();
</script>

<!-- The title gives a sided key its full name on hover, so the side recorded can be read (Q49). -->
<button class="btn" class:rec={recording} {id} aria-live={recording ? "polite" : undefined} {onclick}
  aria-label={recording ? undefined : key ? `${name}: ${spoken(key)}` : `Set the ${name}`} title={!recording && key ? spoken(key) : undefined}>
  {#if recording}Press keys…
  {:else if key}<Keys accel={key} named={false} />
  {:else}Set key{/if}
</button>

<style>
  /* Recording: the focus ring sits inside the button, so it never changes its size. */
  /* Wide enough for "Press keys…", so starting to record never changes the button's width. */
  .btn { min-width: 88px; }
  .btn.rec { box-shadow: inset 0 0 0 2px var(--focus-ring); color: var(--text-2); font-size: var(--fs-footnote); padding: 0 var(--sp-2); }
</style>
