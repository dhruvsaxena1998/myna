<!-- A shortcut's keycaps, named for screen readers: every place that shows a key draws it with this, so a sided
     modifier shows its small L or R everywhere (#505, Q49, Q51). The name reads inline as text, not as an image (C610). -->
<script lang="ts">
  import { keycaps, sided, spoken } from "./shortcut";

  let { accel, named = true }: { accel: string; named?: boolean } = $props(); // named: false inside a control that names itself
</script>

<span class="keys">{#each accel.split("+") as k}<kbd aria-hidden="true">{keycaps(k)[0]}{#if sided(k)[0]}<small class="side">{k[0]}</small>{/if}</kbd>{/each}{#if named}<span class="sr-only">{spoken(accel)}</span>{/if}</span>

<style>
  kbd:has(.side) { grid-auto-flow: column; gap: 1px; }
  .side { align-self: end; margin-bottom: 2px; font-size: var(--fs-caption); line-height: 1; color: var(--text-2); }
</style>
