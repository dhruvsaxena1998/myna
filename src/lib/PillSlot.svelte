<!-- One slot of the pill's row (#581). It draws its content at the content's own width, and is 0 points wide while its key is empty.
     #586 gives it the spring on its width and the cross-fade of a new key; `Pill.svelte` stays as it is. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  // `name`: the slot's place in the row. `k`: what it holds, "" for nothing; `children` draws it. `shrink`: the slot that gives way when the row is too wide.
  let { name, k, pad = 0, shrink = false, children }: { name: string; k: string; pad?: number; shrink?: boolean; children: Snippet<[string]> } = $props();
</script>

<span class="slot" class:shrink data-slot={name}>{#if k}<span class="in" style:padding-left="{pad}px">{@render children(k)}</span>{/if}</span>

<style>
  .slot { display: inline-flex; flex: none; height: 100%; align-items: center; overflow: hidden; }
  .slot.shrink { flex: 0 1 auto; min-width: 0; }
  .in { height: 100%; display: inline-flex; align-items: center; gap: 4px; min-width: 0; }
</style>
