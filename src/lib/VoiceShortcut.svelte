<!-- Listen's rows: the switch, Microphone, and Shortcuts (docs/settings.html, VIEWS.listen). -->
<script lang="ts" module>
  /** `key2` and `clean2`: an optional second key for each action, e.g. one on another keyboard. */
  /** `min_key_ms`, `double_tap_lock` and `double_tap_only`: Hold mode's settings (#505). */
  export type Voice = {
    on: boolean; key: string; clean: string | null; key2?: string | null; clean2?: string | null; rate?: boolean; sounds?: boolean; mode: "hold" | "tap"; paste: "clipboard" | "type";
    min_key_ms?: number; double_tap_lock?: boolean; double_tap_only?: boolean;
  };
  /** Which shortcut the recorder is changing. */
  type Which = "key" | "key2" | "clean" | "clean2";
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import Permissions, { type Perms } from "./Permissions.svelte";
  import type { Ai } from "./AiProviders.svelte";
  import { PRESS, Recorder } from "./recorder.svelte";
  import ShortcutButton from "./ShortcutButton.svelte";
  import { modsOnly, sided, spoken } from "./shortcut";

  // `globe`: the 🌐 key is set to Do Nothing, so fn only starts voice typing.
  // `ai`: the Fast model, which Dictate with cleanup needs; `setup` opens the AI providers page.
  let { voice = $bindable(), globe: initial, ai, perms, setup }: { voice: Voice; globe: boolean; ai: Ai | null; perms: Perms; setup: () => void } = $props();
  const fast = $derived(!!ai?.fast && !ai.fast.gone);
  const LABEL: Record<Which, string> = { key: "Dictate", key2: "Dictate", clean: "Dictate with cleanup", clean2: "Dictate with cleanup" };
  const WHICH: Which[] = ["key", "key2", "clean", "clean2"];
  let globe = $derived(initial); // assignable: refreshed on focus
  onMount(() => {
    // Changed in System Settings, then back to Myna.
    const offFocus = getCurrentWindow().onFocusChanged(async ({ payload }) => payload && (globe = await invoke<boolean>("globe_ok")));
    return () => void offFocus.then((f) => f());
  });
  const rec = new Recorder<Which>({
    fn: true,
    mods: true,
    save: (which, key) => save({ ...voice, [which]: key }, true),
  });
  const recording = $derived(rec.recording);

  /** `wait`: a recorder's pick, shown once the save works, so a refused key never shows. */
  async function save(next: Voice, wait = false) {
    const was = voice;
    if (!wait) voice = next;
    rec.error = "";
    try {
      await invoke("voice_set", { voice: next });
      voice = next;
    } catch (err) {
      voice = was;
      rec.error = String(err);
    }
  }

  // The × removes the last key, so the first is always the one set.
  const remove = (which: Which) => save({ ...voice, [which]: null });

  /** The kinds of a modifier-only key that take a side (fn has none), or none for a keyed shortcut. */
  const sideKinds = (key: string | null | undefined) => (key && modsOnly(key) ? key.split("+").map((k) => sided(k)[1]).filter((k) => k !== "Fn") : []);
  const SIDE_NAMES = [["", "Either"], ["L", "Left"], ["R", "Right"]] as const;
  /** Rewrites `kind`'s name in `which`'s key for the side picked: "" either, "L" left, "R" right. */
  const setSide = (which: Which, kind: string, side: string) =>
    save({ ...voice, [which]: voice[which]!.split("+").map((k) => (sided(k)[1] === kind ? side + kind : k)).join("+") });
  const sideOf = (which: Which, kind: string) => voice[which]!.split("+").find((k) => sided(k)[1] === kind)!.slice(0, -kind.length);
  const SECONDS = Array.from({ length: 21 }, (_, i) => i * 100);
  const lock = $derived(voice.double_tap_lock ?? true);
</script>

<!-- Leaving the window ends recording, so the shortcut never stays switched off. -->
<svelte:window onkeydown={rec.onkeydown} onkeyup={rec.onkeyup} onblur={() => rec.record(null)} />

<section aria-labelledby="voice-h">
  <h2 id="voice-h" class="sr-only">Voice typing</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="voice-on">Use voice typing</label>{@render desc("Hold a key, talk, and let go. Your words appear wherever you’re typing.")}</span>
      <input id="voice-on" type="checkbox" role="switch" class="switch" checked={voice.on} onchange={(e) => save({ ...voice, on: e.currentTarget.checked })} />
    </li>
    {#if voice.on}<Permissions initial={perms} kinds={["mic", "ax", "input"]} rows shortcut />{/if}
  </ul>
  {#if !voice.on}<p class="err" role="status">{rec.error}</p>{/if}
</section>

{#if voice.on}
  <section aria-labelledby="hk-h">
    <h2 id="hk-h">Shortcuts</h2>
    <ul class="list">
      <li class="row wide">
        <span><span class="name">Dictate</span>{@render desc(recording === "key" || recording === "key2" ? PRESS : "Adds what you said. Works in any app.")}</span>
        <span class="end">{@render keys("key", "key2")}</span>
      </li>
      {@render sides("key")}{@render sides("key2")}
      <li class="row" class:wide={fast}>
        <span><span class="name">Dictate with cleanup</span>
          {@render desc(recording === "clean" || recording === "clean2" ? PRESS : fast ? "Fixes punctuation, grammar slips and self-corrections." : "Fixes punctuation, grammar slips and self-corrections. Needs a Fast model.")}</span>
        {#if fast}
          <span class="end">{@render keys("clean", "clean2")}</span>
        {:else}<span class="end"><button class="btn" onclick={setup}>Set up</button></span>{/if}
      </li>
      {#if fast}{@render sides("clean")}{@render sides("clean2")}{/if}
      {#if WHICH.some((w) => voice[w] === "Fn") && !globe}
        <li class="row">
          <span><span class="name">Set <kbd>fn</kbd> to Do Nothing</span>{@render desc("In Keyboard settings, set Press 🌐 key to Do Nothing.")}</span>
          <span class="end"><button class="btn" onclick={() => invoke("globe_open")}>Open Keyboard Settings</button></span>
        </li>
      {/if}
      <li class="row">
        <span><span class="name" id="mode-l">Activation</span>{@render desc(voice.mode === "hold" ? "Hold while you talk, let go to add. Esc cancels." : "Press to start, again to stop. Stops after 5 minutes. Esc cancels.")}</span>
        <fieldset class="seg" aria-labelledby="mode-l">
          {#each [["hold", "Hold"], ["tap", "Tap"]] as [v, label]}
            <label><input type="radio" name="mode" value={v} checked={voice.mode === v} onchange={() => save({ ...voice, mode: v as Voice["mode"] })} /><span>{label}</span></label>
          {/each}
        </fieldset>
      </li>
      {#if voice.mode === "hold"}
        <li class="row">
          <span><label class="name" for="voice-lock">Double-tap to lock</label>{@render desc("Tap twice to keep recording, tap again to stop.")}</span>
          <input id="voice-lock" type="checkbox" role="switch" class="switch" checked={lock}
            onchange={(e) => save({ ...voice, double_tap_lock: e.currentTarget.checked, double_tap_only: e.currentTarget.checked && !!voice.double_tap_only })} />
        </li>
        <li class="row">
          <span><label class="name" for="voice-only">Double-tap only</label>{@render desc("For shortcuts with a key: hold does nothing, two taps start.")}</span>
          <input id="voice-only" type="checkbox" role="switch" class="switch" disabled={!lock} checked={lock && !!voice.double_tap_only}
            onchange={(e) => save({ ...voice, double_tap_only: e.currentTarget.checked })} />
        </li>
      {/if}
      <!-- In both modes: Tap mode ignores a quicker press too (Q29, Q39). -->
      <li class="row">
          <span><label class="name" for="voice-min">Ignore presses shorter than</label>{@render desc("A quicker press does nothing, so a slip doesn’t start voice typing.")}</span>
          <select id="voice-min" class="select" value={voice.min_key_ms ?? 200} onchange={(e) => save({ ...voice, min_key_ms: Number(e.currentTarget.value) })}>
            {#each SECONDS as ms}<option value={ms}>{(ms / 1000).toFixed(1)} s</option>{/each}
          </select>
        </li>
      <li class="row">
        <span><label class="name" for="voice-sounds">Start and stop sounds</label>{@render desc("Plays a sound when Myna starts and stops listening.")}</span>
        <input id="voice-sounds" type="checkbox" role="switch" class="switch" checked={voice.sounds ?? true} onchange={(e) => save({ ...voice, sounds: e.currentTarget.checked })} />
      </li>
    </ul>
    <p class="err" role="status">{rec.error}</p>
  </section>
{/if}

<!-- Under a modifier-only key: Either, Left or Right for each of its ⌃ ⌥ ⌘ ⇧, as Hex's ModifierSideControls. One row
     each, so four fit the window (trial 2 C150). They stay while the recorder listens, so the rows below don't jump (C151). -->
{#snippet sides(which: Which)}
  {#each sideKinds(voice[which]) as kind, i (kind)}
    <li class="row">
      <!-- The description once per key: it says the same for each modifier (trial 3 C230). -->
      <span><span class="name">{which.endsWith("2") ? "Second key’s " : ""}{spoken(kind)} side</span>{#if i === 0}{@render desc("Pick which side’s key counts.")}{/if}</span>
      <fieldset class="seg" disabled={recording !== null} aria-label="{spoken(kind)} side for the {which.endsWith("2") ? "second " : ""}{LABEL[which]} shortcut">
        {#each SIDE_NAMES as [side, label]}
          <label><input type="radio" name="side-{which}-{kind}" checked={sideOf(which, kind) === side} onchange={() => setSide(which, kind, side)} /><span>{label}</span></label>
        {/each}
      </fieldset>
    </li>
  {/each}
{/snippet}

{#snippet desc(text: string)}<span class="desc" title={text}>{text}</span>{/snippet}
{#snippet x()}<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 7l10 10M17 7L7 17" /></svg>{/snippet}

<!-- The keycaps sit inside the button, so one control shows the key and changes it. -->
{#snippet recorder(which: Which)}
  <ShortcutButton id="rec-{which}" name="{which.endsWith("2") ? "second " : ""}{LABEL[which]} shortcut" key={voice[which]} recording={recording === which} onclick={() => rec.record(recording === which ? null : which)} />
{/snippet}

<!-- Every shortcut row reads the same: the key, then the second key or a quiet + to add one, then one quiet × that removes the last key.
     Dictate always keeps its first key, so its × only shows for a second one; its slot is kept so the keys line up with the row below. -->
{#snippet keys(first: "key" | "clean", which: "key2" | "clean2")}
  {@render recorder(first)}
  {#if voice[which] || recording === which}{@render recorder(which)}
  {:else}
    <button class="btn quiet icon" title="Add another key" aria-label="Add another key" disabled={!voice[first]} onclick={() => rec.record(which)}>
      <svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
    </button>
  {/if}
  {#if voice[which] || recording === which}
    <button class="btn quiet icon" title="Remove" aria-label={voice[which] ? `Remove the second ${LABEL[which]} shortcut` : "Cancel"} onclick={() => (voice[which] ? remove(which) : rec.record(null))}>{@render x()}</button>
  {:else if first === "clean" && voice.clean}
    <button class="btn quiet icon" title="Remove" aria-label="Remove the Dictate with cleanup shortcut" onclick={() => remove("clean")}>{@render x()}</button>
  {:else}<span class="slot" aria-hidden="true"></span>{/if}
{/snippet}

<style>
  .slot { width: var(--h-ctl); flex: none; }
</style>
