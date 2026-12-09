<!-- A shortcut's keycaps, named for screen readers: every place that shows a key draws it with this, so a sided
     modifier shows its small L or R everywhere (Q49, Q51). -->
<script lang="ts">
  import { keycaps, sided, spoken } from "./shortcut";

  let { accel }: { accel: string } = $props();
</script>

<span class="keys" role="img" aria-label={spoken(accel)}>{#each accel.split("+") as k}<kbd>{keycaps(k)[0]}{#if sided(k)[0]}<small class="side">{k[0]}</small>{/if}</kbd>{/each}</span>

<style>
  kbd:has(.side) { grid-auto-flow: column; gap: 1px; }
  .side { align-self: end; margin-bottom: 2px; font-size: var(--fs-caption); line-height: 1; color: var(--text-2); }
</style>
