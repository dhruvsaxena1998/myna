<!-- A shortcut's keycaps inside one button: it shows the key and changes it (docs/settings.html, recorder). Recorder behaviour: recorder.svelte.ts. -->
<script lang="ts">
  import { keycaps, sided, spoken } from "./shortcut";

  // `name`: what it's for, e.g. "Dictate shortcut". The id is how the recorder returns focus to it.
  let { id, name, key, recording, onclick }: { id: string; name: string; key: string | null | undefined; recording: boolean; onclick: () => void } = $props();
</script>

<!-- A sided keycap shows a small L or R, and the title its full name on hover, so the side recorded can be seen (Q49). -->
<button class="btn" class:rec={recording} {id} aria-live={recording ? "polite" : undefined} {onclick}
  aria-label={recording ? undefined : key ? `${name}: ${spoken(key)}` : `Set the ${name}`} title={!recording && key ? spoken(key) : undefined}>
  {#if recording}Press keys…
  {:else if key}<span class="keys">{#each key.split("+") as k}<kbd>{keycaps(k)[0]}{#if sided(k)[0]}<small class="side">{k[0]}</small>{/if}</kbd>{/each}</span>
  {:else}Set key{/if}
</button>

<style>
  /* Recording: the focus ring sits inside the button, so it never changes its size. */
  /* Wide enough for "Press keys…", so starting to record never changes the button's width. */
  .btn { min-width: 88px; }
  kbd:has(.side) { grid-auto-flow: column; gap: 1px; }
  .side { align-self: end; font-size: 9px; line-height: 1; color: var(--text-2); }
  .btn.rec { box-shadow: inset 0 0 0 2px var(--focus-ring); color: var(--text-2); font-size: var(--fs-footnote); padding: 0 var(--sp-2); }
</style>
