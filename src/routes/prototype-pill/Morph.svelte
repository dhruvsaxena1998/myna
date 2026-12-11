<!-- PROTOTYPE. One slot of the pill: its width follows its content on a spring, and a new `k` cross-fades in place.
     Each item keeps the `k` it was made with, so the outgoing content stays as it was while it fades. -->
<script lang="ts">
  import { Spring } from "svelte/motion";
  import { untrack, type Snippet } from "svelte";

  export type Motion = { stiffness: number; damping: number; dur: number; instant: boolean };
  let { k, motion, pad = 0, end = false, children }: { k: string; motion: Motion; pad?: number; end?: boolean; children: Snippet<[string]> } = $props();

  const w = new Spring(0);
  let n = 0;
  let items = $state([{ id: 0, k: untrack(() => k) }]);
  $effect.pre(() => {
    const next = k;
    if (untrack(() => items.at(-1)!.k) !== next) items = [{ id: ++n, k: next }];
  });
  $effect(() => {
    w.stiffness = motion.stiffness;
    w.damping = motion.damping;
  });
  function measure(node: HTMLElement, id: number) {
    const ro = new ResizeObserver(() => id === items.at(-1)!.id && w.set(node.offsetWidth, { instant: motion.instant }));
    ro.observe(node);
    return { destroy: () => ro.disconnect() };
  }
  function fade(_: Element) {
    return { duration: motion.instant ? 0 : motion.dur, css: (t: number) => `opacity:${t};filter:blur(${(1 - t) * 2}px);transform:scale(${0.9 + 0.1 * t})` };
  }
</script>

<span class="slot" style:width="{w.current}px">
  {#each items as it (it.id)}
    <span class="in" style:justify-self={end ? "end" : "start"} style:padding-left="{it.k ? pad : 0}px" use:measure={it.id} in:fade out:fade>{#if it.k}{@render children(it.k)}{/if}</span>
  {/each}
</span>

<style>
  .slot { display: inline-grid; flex: none; height: 100%; align-items: center; overflow: hidden; }
  .in { grid-area: 1 / 1; width: max-content; height: 100%; display: inline-flex; align-items: center; gap: 4px; transform-origin: 0 50%; }
</style>
