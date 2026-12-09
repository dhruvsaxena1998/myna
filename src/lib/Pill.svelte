<!-- The dictation pill, in one of four styles. Draws only; the pill window and the Settings preview feed it. -->
<script lang="ts" module>
  export type Style = "capsule" | "orb" | "wave" | "card";
  export type Place = "bottom" | "top" | "bottom-right" | "top-right";
  export type Look = { style: Style; place: Place };
  export type Shown =
    | { state: "listening"; hold: boolean; key: string; limit?: number }
    | { state: "writing" | "cleaning" | "added" }
    /** A meeting is recording (capsule only); `secs` is how long. `mini`: hidden down to an upright bubble with the Myna glyph. */
    | { state: "recording"; words?: string; mini?: boolean; paused?: boolean }
    /** A finished meeting: being written up (`progress` 0 to 1), saved, or failed with `reason` (capsule only). */
    | { state: "notes"; progress: number }
    | { state: "notes-saved" }
    | { state: "notes-failed"; reason: string }
    /** A call app holds the mic: "Meeting detected" (or "Huddle detected") and what it is, e.g. "Call in Chrome" (capsule only). */
    | { state: "detected"; title: string; label: string }
    /** The recorded call's app left: the stop comes in `left` seconds unless the user keeps recording (capsule only). */
    | { state: "ending"; left: number }
    /** A meeting just stopped: Local or the saved Endpoint (the page's `actions`), else the default in `left` seconds (capsule only). */
    | { state: "stt-ask"; left: number }
    /** Added as the rules left it: `reason` says why the cleanup didn't count. */
    | { state: "fallback"; reason: string }
    | { state: "error"; title: string; hint: string };
  export const STYLES: [Style, string][] = [["capsule", "Capsule"], ["orb", "Orb"], ["wave", "Waveform"], ["card", "Card"]];
  export const PLACES: [Place, string][] = [["bottom", "Bottom centre"], ["top", "Top centre"], ["bottom-right", "Bottom right"], ["top-right", "Top right"]];
  /** Bars in the waveform; the pill window keeps this many recent levels. */
  export const WAVE = 48;
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import Keys from "./Keys.svelte";
  // `wave` is the recent mic levels, 0 to 1, oldest first; its last one drives the bars and the ring.
  // `left`: seconds until tap mode stops by itself, during the last 30; otherwise null.
  // `actions`: buttons at the end of the capsule (the meeting notes' Open, Try again and dismiss).
  let { style, pill, wave, secs, left = null, actions }: { style: Style; pill: Shown; wave: number[]; secs: number; left?: number | null; actions?: Snippet } = $props();
  const level = $derived(wave.at(-1) ?? 0);
  const WEIGHTS = [0.5, 0.8, 1, 0.75, 0.45]; // the middle bars move most
  // The menu bar glyph's wave (tray.svg, scripts/tray-icons.mjs): flat in silence, up to 3.7 high at full voice.
  const crest = $derived(pill.state === "recording" && pill.paused ? 0 : 3.7 * Math.min(1, level));
  // What needs words even on the orb: an error, or a fallback.
  const note = $derived(pill.state === "error" ? { title: pill.title, hint: pill.hint } : pill.state === "fallback" ? { title: "Added without cleanup", hint: pill.reason } : null);
  // Orb says nothing while things go well, so screen readers still get words.
  const quiet = $derived(style === "orb" && !note);
  const fmt = (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  const clock = $derived(fmt(secs));
  // What ends it: letting go, or pressing again; near the limit, how long until it adds your words anyway.
  const hint = $derived(pill.state !== "listening" ? "" : left !== null ? `Adding in ${left} s` : pill.hold ? "Release to paste" : "Press again to paste");
</script>

{#snippet icon(kind: "check" | "warn" | "mic" | "x")}
  <svg class="ic" viewBox="0 0 24 24" aria-hidden="true">
    {#if kind === "check"}<path d="M5 12.5l4.5 4.5L19 7.5" />
    {:else if kind === "x"}<path d="M6 6l12 12M18 6 6 18" />
    {:else if kind === "warn"}<path d="M12 4 2.5 20h19zM12 10v4.5M12 17.2v.1" />
    {:else}<rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21" />{/if}
  </svg>
{/snippet}
<!-- What ends it, with the shortcut's keycaps: the same words on every style that has words. -->
{#snippet ends(hold: boolean)}{hold ? "Release" : "Press"} {#if pill.state === "listening"}<Keys accel={pill.key} />{/if} {hold ? "to paste" : "again to paste"}{/snippet}
{#snippet bars()}
  <span class="lvl" aria-hidden="true">{#each WEIGHTS as w}<i style:transform="scaleY({0.2 + 0.8 * level * w})"></i>{/each}</span>
{/snippet}

<div class="hud {style}" class:quiet class:mini={pill.state === "recording" && pill.mini} class:paused={pill.state === "recording" && pill.paused}>
  {#if style === "card"}
    <span class="ring" class:live={pill.state === "listening"} style:--s={0.85 + 0.3 * level} style:--o={0.35 + 0.65 * level}>
      {#if pill.state === "listening"}{@render icon("mic")}{:else if pill.state === "writing" || pill.state === "cleaning"}<span class="spin"></span>{:else if pill.state === "added"}{@render icon("check")}{:else}{@render icon("warn")}{/if}
    </span>
    <span class="lines">
      {#if pill.state === "listening"}<span class="t">Listening</span>
        <span class="sub">{#if left !== null}{hint}{:else}{@render ends(pill.hold)}{/if}</span>
      {:else if pill.state === "writing"}<span class="t">Writing…</span><span class="sub">On this Mac</span>
      {:else if pill.state === "cleaning"}<span class="t">Cleaning up…</span><span class="sub">With your Fast model</span>
      {:else if pill.state === "added"}<span class="t">Added</span><span class="sub">Where you were typing</span>
      {:else if note}<span class="t">{note.title}</span><span class="sub">{note.hint}</span>{/if}
    </span>
  {:else if pill.state === "recording"}
    {#if pill.mini}<svg class="glyph" viewBox="0 0 18 18" aria-hidden="true"><path class="wv" d="M3 5q1.5-{crest} 3 0t3 0 3 0 3 0" /><path d="M3 9.5h12M3 14h5.5M11.5 12.25v3.5" /></svg><span class="sr-only">{pill.paused ? "Recording paused" : "Recording"}</span>
    {:else if pill.paused}<span class="recdot" aria-hidden="true"></span><span>Paused</span><time>{clock}</time>{@render actions?.()}
    {:else}<span class="recdot" aria-hidden="true"></span><span>Recording</span><time>{clock}</time><span class="sub">{pill.words}</span>{@render actions?.()}{/if}
  {:else if pill.state === "notes"}
    <span>Writing up your notes…</span><span class="bar" aria-hidden="true"><i style:width="{Math.round(pill.progress * 100)}%"></i></span><time>{Math.round(pill.progress * 100)}%</time>
  {:else if pill.state === "notes-saved"}
    {@render icon("check")}<span>Notes saved</span>{@render actions?.()}
  {:else if pill.state === "notes-failed"}
    {@render icon("warn")}<span>Couldn’t write up your notes</span><span class="sub">{pill.reason}</span>{@render actions?.()}
  {:else if pill.state === "detected"}
    <span class="live" aria-hidden="true"></span><span class="t">{pill.title}</span><span class="sub">{pill.label}</span>{@render actions?.()}
  {:else if pill.state === "stt-ask"}
    <span class="t">Transcribe:</span>{@render actions?.()}<span class="sub">· <time>{pill.left} s</time></span>
  {:else if pill.state === "ending"}
    <span class="recdot" aria-hidden="true"></span><span class="t">Call ended</span><span class="sub">Stopping in <time>{pill.left}</time> s</span>{@render actions?.()}
  {:else if note}
    {@render icon("warn")}<span>{note.title}</span><span class="sub">{note.hint}</span>
  {:else if pill.state === "listening"}
    {#if style === "wave"}
      <span class="mic">{@render icon("mic")}</span>
      <span class="trace" aria-hidden="true">{#each wave as l}<i style:height="{3 + 21 * l}px"></i>{/each}</span>
      <span class="sr-only">Listening</span>{#if left !== null}<time class="end">{fmt(left)} left</time>{:else}<time>{clock}</time>{/if}
    {:else}
      {@render bars()}
      {#if quiet}<span class="sr-only">Listening</span>{#if left !== null}<span class="end" aria-label={hint}>{left}</span>{/if}
      {:else}<span>Listening</span><span class="sub" class:end={left !== null}>{#if left !== null}{hint}{:else}{@render ends(pill.hold)}{/if}</span>{/if}
    {/if}
  {:else if pill.state === "writing" || pill.state === "cleaning"}
    {#if style !== "capsule"}<span class="spin" aria-hidden="true"></span>{/if}<span class:sr-only={quiet}>{pill.state === "writing" ? "Writing…" : "Cleaning up…"}</span>
  {:else}
    {@render icon("check")}<span class:sr-only={quiet}>Added where you were typing</span>
  {/if}
</div>

<style>
  /* Dark in both themes, like system HUDs. */
  .hud { display: inline-flex; align-items: center; gap: 10px; box-sizing: border-box; background: var(--hud-bg); color: var(--hud-fg); white-space: nowrap;
    -webkit-backdrop-filter: blur(24px) saturate(180%); backdrop-filter: blur(24px) saturate(180%); box-shadow: inset 0 0 0 0.5px var(--hud-edge), var(--shadow-hud); }
  .sub { color: var(--hud-2); }
  .ic { width: var(--ic); height: var(--ic); flex: none; stroke: currentColor; fill: none; stroke-width: var(--ic-stroke); stroke-linecap: round; stroke-linejoin: round; }
  .spin { width: 14px; height: 14px; flex: none; box-sizing: border-box; border-radius: 50%; border: 2px solid var(--hud-fill); border-top-color: var(--hud-fg); animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .lvl { display: flex; align-items: center; gap: 2px; height: 16px; }
  .lvl i { width: 3px; height: 16px; border-radius: 2px; background: currentColor; transition: transform 80ms linear; }

  /* Hidden recording pill: a small upright bubble with the menu bar's Myna glyph, its wave in Myna orange moving with the mic. */
  .hud.mini { width: 34px; height: 54px; padding: 0; justify-content: center; border-radius: var(--r-full); }
  .glyph { width: 22px; height: 22px; fill: none; stroke: var(--hud-fg); stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .glyph .wv { stroke: #E8572A; } /* ORANGE in scripts/tray-icons.mjs */
  .paused .glyph .wv { stroke: var(--hud-2); }
  /* Paused: the dot and bars go grey and still. */
  .paused .recdot { background: var(--hud-2); animation: none; }
  .paused .lvl { color: var(--hud-2); }
  .recdot { width: 8px; height: 8px; border-radius: 50%; background: var(--rec); flex: none; animation: pulse 1.6s ease-in-out infinite; }
  .live { width: 8px; height: 8px; border-radius: 50%; background: #30d158; flex: none; } /* the mockup's live-dot */
  .t { font-weight: var(--fw-medium); }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: .35; } }
  @media (prefers-reduced-motion: reduce) { .recdot { animation: none; } }
  time { font-variant-numeric: tabular-nums; }
  /* Writing up the notes: a thin bar that fills. */
  .bar { width: 64px; height: 3px; flex: none; border-radius: 2px; overflow: hidden; background: var(--hud-fill); }
  .bar i { display: block; height: 100%; background: var(--hud-fg); transition: width var(--dur) var(--ease-out); }
  /* Capsule: 40px, bars and words. */
  .capsule { height: var(--h-hud); padding: 0 var(--sp-4); border-radius: var(--r-full); }
  /* Orb: a 32px blob with no words while things go well; errors grow it into a capsule. */
  .orb { height: 32px; min-width: 56px; padding: 0 var(--sp-3); justify-content: center; border-radius: var(--r-full); }
  .orb .lvl { height: 14px; } .orb .lvl i { width: 2.5px; height: 14px; }
  /* Waveform: the recent mic level scrolling by, and how long you've talked. */
  .wave { height: 44px; min-width: 300px; padding: 0 var(--sp-4); gap: var(--sp-3); border-radius: var(--r-lg); }
  .trace { display: flex; flex: 1; align-items: center; gap: 2px; height: 24px; min-width: 0; overflow: hidden; }
  .trace i { flex: none; width: 2px; border-radius: 1px; background: currentColor; }
  .wave time { font-variant-numeric: tabular-nums; color: var(--hud-2); }
  /* The last 30 s of tap mode. */
  .hud .end { color: var(--hud-fg); font-variant-numeric: tabular-nums; font-weight: var(--fw-semibold); }
  .mic { width: 22px; height: 22px; flex: none; display: grid; place-items: center; border-radius: 50%; background: var(--rec); }
  .mic .ic { width: 12px; height: 12px; stroke: #fff; }
  /* Card: two lines, a mic ring that swells with your voice. */
  .card { min-width: 280px; min-height: 56px; padding: 10px var(--sp-4) 10px 10px; gap: var(--sp-3); border-radius: var(--r-xl); }
  .ring { position: relative; width: 36px; height: 36px; flex: none; display: grid; place-items: center; border-radius: 50%; background: var(--hud-fill); }
  .ring.live::before { content: ""; position: absolute; inset: -4px; border-radius: 50%; border: 2px solid var(--rec);
    transform: scale(var(--s)); opacity: var(--o); transition: transform 80ms linear, opacity 80ms linear; }
  .lines { display: grid; }
  .t { font-weight: var(--fw-semibold); }
  .lines .sub { font-size: var(--fs-footnote); line-height: var(--lh-footnote); }
  .hud :global(kbd) { font: inherit; padding: 0 4px; border-radius: var(--r-xs); background: var(--hud-fill); }
  .hud :global(kbd .side) { color: inherit; } /* the mark takes the keycap's colour on the HUD, and sits on the baseline (DESIGN.md Keycap) */
</style>
