<!-- Whether text (or audio) goes off this Mac, for an AI provider (AI providers, Write's Cleanup model row, meeting speech-to-text). `off` is the backend's `off_device`.
     An icon only, like macOS's mic dot: a cloud when it leaves the Mac, a laptop when it stays; the words are its tooltip and label, and AI providers says what each means. -->
<script lang="ts">
  let { off, what = "text" }: { off: boolean; what?: "text" | "audio" } = $props();
  const label = $derived(off ? `Sends ${what} off this Mac` : "Stays on this Mac");
</script>

<span class="pill only" class:caution={off} role="img" aria-label={label} title={label}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    {#if off}<path d="M7 18.5a4.5 4.5 0 0 1-.5-8.97 6 6 0 0 1 11.4 1.5A3.75 3.75 0 0 1 17.25 18.5z" />{:else}<path d="M5 6.5h14v9H5zM3 18.5h18" />{/if}
  </svg>
</span>

<style>
  /* Beats the chip's padding in Settings and on the HUD: a round chip just big enough for the icon. */
  span.pill.only { width: 20px; padding: 0; justify-content: center; flex: none; }
  svg { width: 14px; height: 14px; stroke: currentColor; fill: none; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
</style>
