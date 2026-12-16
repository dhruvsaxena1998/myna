<!-- Voice typing › Pill: which style, where on the screen, and whether the pill shows your words as you talk, with a preview of the choice. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Pill from "./Pill.svelte";
  import { PLACES, STYLES, WAVE, style as styleOf, type Look, type Shown } from "./pillState";

  // `showLive`: the row "Show your words as you talk" is in the page, because "Transcribe while you talk" is on and the model can do it.
  // `saved(look)`: the look was saved, so the Settings page can keep it for the next time this opens.
  let { initial, listening, showLive = false, saved = () => {} }: { initial: Look; listening: Shown; showLive?: boolean; saved?: (look: Look) => void } = $props();
  let look = $derived<Look>({ ...initial, style: styleOf(initial.style) }); // assignable: a failed save reverts it; an older build stored orb or card, which reads as Capsule
  let error = $state("");
  // A still frame of someone talking, for the preview.
  const wave = Array.from({ length: WAVE }, (_, i) => Math.max(0.05, 0.5 + 0.4 * Math.sin(i * 0.9) * Math.sin(i * 0.23)));

  // Always sends the switch as the look holds it, shown or not, so a change of Style never stores the default (#579).
  async function save(change: Partial<Look>) {
    const was = look;
    const next = { ...look, ...change, live_text: (change.live_text ?? look.live_text) !== false };
    look = next;
    error = "";
    try {
      const { style, place } = next;
      const liveText = next.live_text;
      await invoke("pill_look_set", { style, place, liveText });
      saved(next);
    } catch (err) {
      look = was;
      error = String(err);
    }
  }
</script>

<section aria-labelledby="pill-h">
  <h2 id="pill-h">Pill</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="pill-style">Style</label><span class="desc" title="Shows while you talk, then what happened.">Shows while you talk, then what happened.</span></span>
      <select id="pill-style" class="select" value={look.style} onchange={(e) => save({ style: styleOf(e.currentTarget.value) })}>
        {#each STYLES as [v, label]}<option value={v}>{label}</option>{/each}
      </select>
    </li>
    <li class="row">
      <span><label class="name" for="pill-place">Position</label><span class="desc" title="On the screen you’re typing on.">On the screen you’re typing on.</span></span>
      <select id="pill-place" class="select" value={look.place} onchange={(e) => save({ place: e.currentTarget.value as Look["place"] })}>
        {#each PLACES as [v, label]}<option value={v}>{label}</option>{/each}
      </select>
    </li>
    {#if showLive}
      <li class="row">
        <span><label class="name" for="pill-live">Show your words as you talk</label><span class="desc" title="Shows the last lines in the pill while you hold the keys.">Shows the last lines in the pill while you hold the keys.</span></span>
        <input id="pill-live" type="checkbox" role="switch" class="switch" checked={look.live_text !== false} onchange={(e) => save({ live_text: e.currentTarget.checked })} />
      </li>
    {/if}
    <!-- A neutral desk with the pill where it will show; fixed height so switching styles never moves the page. -->
    <li class="stage {look.place}" aria-label="Preview: {STYLES.find(([v]) => v === look.style)?.[1]} pill, {PLACES.find(([v]) => v === look.place)?.[1]}" role="img">
      <span class="at" aria-hidden="true"><Pill style={look.style} state={listening} levels={wave} secs={4} still /></span>
    </li>
  </ul>
  <p class="err" role="status">{error}</p>
</section>

<style>
  /* The desk is inset in the list, like docs/settings.html's .stage-row; the divider above it comes from the list. */
  .stage { position: relative; height: 128px; margin: 0 var(--sp-3) var(--sp-3); border-radius: var(--r-md); background: var(--fill-field); box-shadow: inset 0 0 0 .5px var(--line); overflow: hidden; }
  .at { position: absolute; }
  .bottom .at { bottom: var(--sp-3); left: 50%; translate: -50% 0; }
  .top .at { top: var(--sp-3); left: 50%; translate: -50% 0; }
  .bottom-right .at { bottom: var(--sp-3); right: var(--sp-3); }
  .top-right .at { top: var(--sp-3); right: var(--sp-3); }
</style>
