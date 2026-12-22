<!-- The pill, in one of two styles: one row of five slots (indicator, label, detail, time, buttons), and above or below it the card of
     the last lines of a dictation (#579). Draws only; the pill window and the Settings preview feed it. The look is the prototype's
     (branch prototype/pill-motion); a state change is instant (#586 adds the motion). -->
<script lang="ts">
  import HostPill from "./HostPill.svelte";
  import Keys from "./Keys.svelte";
  import PillSlot from "./PillSlot.svelte";
  import { slots, type Shown, type Style } from "./pillState";

  // `levels`: the last mic levels, 0 to 1, oldest first; the newest drives the bars and the glyph's wave. `secs`: the clock.
  // `now`: unix ms, for the countdowns. `wt`: seconds, for the trace rolling while Myna works. `still`: the preview, no moving trace.
  // `gone`: the pill is going, so it draws no button. `onact(name)`: a button was pressed.
  // `lines`: the card's lines, oldest first, none for no card. `more`: dots end the last line. `below`: the card is under the row.
  let { style, state, levels, secs, now = 0, wt = 0, still = false, gone = false, lines = [], more = false, below = false, onact = () => {} }: {
    style: Style; state: Shown; levels: number[]; secs: number; now?: number; wt?: number; still?: boolean; gone?: boolean; lines?: string[]; more?: boolean; below?: boolean; onact?: (name: string) => void;
  } = $props();

  const s = $derived(gone ? { ...slots(state, style), acts: "" } : slots(state, style));
  const level = $derived(levels.at(-1) ?? 0);
  const WEIGHTS = [0.5, 0.8, 1, 0.75, 0.45]; // the middle bars move most
  const fmt = (n: number) => `${Math.floor(n / 60)}:${String(n % 60).padStart(2, "0")}`;
  const countdown = $derived(state.state === "listening" ? (state.left ?? 0) : state.state === "ending" || state.state === "back" || state.state === "stt-ask" ? Math.max(0, Math.ceil((state.at - now) / 1000)) : 0);
  const stt = $derived(state.state === "stt-ask" ? state : null);
  // The trace: flat when paused or muted, rolling while Myna works, else the levels.
  const flat = $derived(s.trace === "paused" || s.trace === "muted");
  const bar = (v: number, i: number) => (flat ? 3 : s.trace === "think" ? 4 + 7 * (0.5 + 0.5 * Math.sin(wt * 6 - i * 0.42)) : 3 + 21 * v);
</script>

{#snippet icon(kind: string)}
  <svg class="ic" viewBox="0 0 24 24" aria-hidden="true">
    {#if kind === "check"}<path d="M5 12.5l4.5 4.5L19 7.5" />
    {:else if kind === "warn"}<path d="M12 4 2.5 20h19zM12 10v4.5M12 17.2v.1" />
    {:else if kind === "up"}<path d="M4 11h3v9H4zM7 11l3.5-7a2 2 0 0 1 2 2v3.5h5.2a2 2 0 0 1 2 2.3l-1.1 6a2 2 0 0 1-2 1.7H7" />
    {:else if kind === "down"}<g transform="rotate(180 12 12)"><path d="M4 11h3v9H4zM7 11l3.5-7a2 2 0 0 1 2 2v3.5h5.2a2 2 0 0 1 2 2.3l-1.1 6a2 2 0 0 1-2 1.7H7" /></g>
    {:else if kind === "pause"}<path d="M9 6v12M15 6v12" />
    {:else if kind === "play"}<path class="fill" d="M8 5.5v13l10.5-6.5z" />
    {:else if kind === "stop"}<rect class="fill" x="7" y="7" width="10" height="10" rx="1.5" />
    {:else if kind === "min"}<path d="M6 12h12" />
    {:else if kind === "window"}<rect x="3.5" y="5" width="17" height="14" rx="2" /><path d="M3.5 9.5h17" />
    {:else if kind === "x"}<path d="M7 7l10 10M17 7 7 17" />{/if}
  </svg>
{/snippet}
<!-- An icon button, named by `name`, with `title` where today's button has a tooltip. `on`: pressed, and so disabled. -->
{#snippet ib(name: string, kind: string, act: string, title?: string, on?: boolean)}
  <button class="b icon" class:on aria-label={name} {title} aria-pressed={on} disabled={on} onclick={() => onact(act)}>{@render icon(kind)}</button>
{/snippet}
{#snippet tb(text: string, act: string, kind = "", name?: string)}
  <button class="b {kind}" aria-label={name} onclick={() => onact(act)}>{text}</button>
{/snippet}
<!-- The Transcribe question's buttons: the default's comes first and is the primary one (#517 Q14). Its ", default" is hidden text inside the button. -->
{#snippet local(def: boolean)}
  <button class="b" class:primary={def} onclick={() => onact("local")}>Local{#if def}<span class="dflt">, default</span>{/if}</button>
{/snippet}
{#snippet provider(def: boolean)}
  {#if stt}
    <button class="b" class:primary={def} title={stt.name} onclick={() => onact("provider")}><span class="prov">{stt.name}{#if def}<span class="dflt">, default</span>{/if}</span>{#if stt.off}<span class="off"><HostPill off what="audio" /></span>{/if}</button>
  {/if}
{/snippet}

{#snippet leadSlot(k: string)}
  <span class="lead" data-kind={k}>
    {#if k === "trace"}
      <!-- Waveform's badge: it stays across the voice states; only its colour and mark change. -->
      <span class="badge m-{s.trace}">
        {#if s.trace === "listen"}<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21" /></svg>
        {:else if s.trace === "rec"}<i class="recmark"></i>
        {:else if s.trace === "paused"}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 7v10M15 7v10" /></svg>
        {:else if s.trace === "muted"}<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M4 4l16 16" /></svg>
        {:else}<i class="ring"></i>{/if}
      </span>
    {:else if k === "bars"}<span class="lvl" aria-hidden="true">{#each WEIGHTS as w}<i style:transform="scaleY({0.18 + 0.82 * level * w})"></i>{/each}</span>
    {:else if k === "spin"}<span class="spin" aria-hidden="true"></span>
    {:else if k === "check"}<span class="ok">{@render icon("check")}</span>
    {:else if k === "warn"}<span class="warn">{@render icon("warn")}</span>
    {:else if k === "rec" || k === "still"}<span class="dot rec" class:still={k === "still"}></span>
    {:else if k === "live"}<span class="dot live"></span>
    {:else if k === "glyph" || k === "glyph-still"}
      <!-- The menu bar glyph (tray.svg): its wave in Myna orange moves with the mic. -->
      <svg class="glyph" class:still={k === "glyph-still"} viewBox="0 0 18 18" aria-hidden="true"><path class="wv" d="M3 5q1.5-{k === "glyph" ? 3.7 * level : 0} 3 0t3 0 3 0 3 0" /><path d="M3 9.5h12M3 14h5.5M11.5 12.25v3.5" /></svg>
    {/if}
  </span>
{/snippet}
{#snippet labelSlot(k: string)}<span class="label">{k}</span>{/snippet}
{#snippet detailSlot()}
  {#if s.keys && state.state === "listening"}
    <span class="sub hint">{s.keys === "hold" ? "Release" : "Press"} <Keys accel={state.key} named={false} /> {s.keys === "hold" ? "to paste" : "again to paste"}</span>
  {:else}<span class="sub">{s.sub}</span>{/if}
{/snippet}
{#snippet timeSlot(k: string)}
  <span class="time" class:strong={state.state === "listening" && k === "left"} data-kind={k}>
    {#if k === "clock"}{fmt(secs)}{:else if k === "left"}{countdown} s
    {:else if k === "pct" && state.state === "notes"}<span class="progress" aria-hidden="true"><i style:transform="scaleX({state.progress})"></i></span>{Math.round(state.progress * 100)}%{/if}
  </span>
{/snippet}
{#snippet actsSlot(k: string)}
  <span class="acts">
    {#if k === "rate"}{@render ib("Good dictation", "up", "up", "Good dictation")}{@render ib("Bad dictation", "down", "down", "Bad dictation")}
    {:else if k === "up"}{@render ib("Good dictation", "up", "up", "Good dictation", true)}
    {:else if k === "fix"}{@render ib("Bad dictation", "down", "down", "Bad dictation", true)}{@render tb("Fix it", "fix", "primary")}
    {:else if k.startsWith("rec") || k.startsWith("paused")}
      {@render ib("Hide recording pill", "min", "hide", "Hide (click it to bring it back)")}
      {#if k.includes("-video")}{@render ib("Choose the window to record", "window", "video", "Choose the window to record")}{/if}
      {#if k.startsWith("paused")}{@render ib("Resume recording", "play", "pause", "Resume")}{:else}{@render ib("Pause recording", "pause", "pause", "Pause")}{/if}
      {#if k.endsWith("-stop")}{@render tb("Stop?", "stop", "danger", "Stop recording now")}{:else}{@render ib("Stop recording", "stop", "stop", "Stop")}{/if}
    {:else if k === "call"}{@render tb("Start notes", "start", "primary")}{@render ib("Dismiss", "x", "close")}
    {:else if k === "ending"}{@render tb("Keep recording", "keep", "primary")}{@render tb("Stop now", "stop-now")}
    {:else if k === "back"}{@render tb("Resume", "resume", "primary")}{@render tb("New recording", "new")}
    {:else if k === "fresh"}{@render tb("New recording", "new", "primary")}{@render ib("Dismiss", "x", "close")}
    {:else if k.startsWith("stt-")}
      {#if k.startsWith("stt-now")}{@render tb("Now", "now", "primary", "Transcribe now, default")}
      {:else if k.startsWith("stt-local")}{@render local(true)}{@render provider(false)}
      {:else}{@render provider(true)}{@render local(false)}{/if}
      {#if k.endsWith("-skip")}{@render tb("Skip", "skip")}{/if}
    {:else if k === "open"}{@render tb("Open", "open", "primary")}{@render ib("Dismiss", "x", "close")}
    {:else if k === "retry"}{@render tb("Try again", "retry", "primary")}{@render ib("Dismiss", "x", "close")}{/if}
  </span>
{/snippet}

<!-- No role and no aria-live: the page's status element says the state's words once (#517 Q9). -->
<div class="hud {style}" class:still class:below class:carded={lines.length > 0}>
  {#if lines.length}
    <div class="card" aria-hidden="true">
      {#each lines as l, i}
        <p class:old={i < lines.length - 1}><span>{l}{#if more && i === lines.length - 1}<span class="dots"><i></i><i></i><i></i></span>{/if}</span></p>
      {/each}
    </div>
  {/if}
  <div class="strip">
  <PillSlot name="indicator" k={s.lead}>{#snippet children(k)}{@render leadSlot(k)}{/snippet}</PillSlot>
  <PillSlot name="label" k={s.label} pad={8}>{#snippet children(k)}{@render labelSlot(k)}{/snippet}</PillSlot>
  <PillSlot name="detail" k={s.keys ? `keys:${s.keys}` : s.sub} pad={6} shrink>{#snippet children()}{@render detailSlot()}{/snippet}</PillSlot>
  <!-- The flexible space. In Waveform's states about the voice it holds the trace: newest on the right, up to the time. -->
  {#if style === "wave" && s.trace}
    <span class="grow"><span class="trace">{#each levels as v, i}<i class:dim={flat || s.trace === "think"} style:height="{bar(v, i)}px"></i>{/each}</span></span>
  {:else if lines.length}<span class="fill"></span>{/if}
  <PillSlot name="time" k={s.time} pad={8}>{#snippet children(k)}{@render timeSlot(k)}{/snippet}</PillSlot>
  <PillSlot name="buttons" k={s.acts} pad={10}>{#snippet children(k)}{@render actsSlot(k)}{/snippet}</PillSlot>
  {#if !s.acts}<span class="end"></span>{/if}
  </div>
</div>

<style>
  /* One fill, whatever Liquid Glass says (#581 Q12): today's tint at the default Glass opacity, flat, with no blur and no outer shadow
     (WebKit's blur and drop shadow in this transparent window drew a haze). Dark in both themes, like system HUDs. */
  .hud { --card-w: 400px; display: flex; flex-direction: column; align-items: center; box-sizing: border-box; max-width: 480px; overflow: hidden; color: var(--hud-fg);
    background: rgba(28, 28, 30, 0.765); box-shadow: inset 0 0 0 0.5px var(--hud-edge); font: 13px/18px var(--font); }
  .hud.below { flex-direction: column-reverse; }
  .hud.carded { min-width: var(--card-w); }
  .capsule { border-radius: 20px; }
  .wave { border-radius: 14px; }
  /* The row: the five slots. It is not called "row": Settings has a global rule for that class. */
  .strip { display: flex; align-items: center; align-self: stretch; box-sizing: border-box; padding: 0 6px 0 12px; white-space: nowrap; }
  .capsule .strip { height: 40px; }
  .wave .strip { height: 44px; padding: 0 7px 0 14px; }
  .fill { flex: 1; }

  /* The card (#579): the last lines, oldest first, the newest bright. It has the row's flat fill and no motion but the dots. A line shows
     its last two rows: the box is two rows high and its text is aligned to the bottom, so the start is cut. */
  .card { flex: none; width: var(--card-w); box-sizing: border-box; display: flex; flex-direction: column; gap: 3px; padding: 12px 16px 0; white-space: normal; }
  .below .card { padding: 0 16px 12px; }
  .card p { margin: 0; max-height: 36px; overflow: hidden; display: flex; flex-direction: column; justify-content: flex-end; color: var(--hud-fg); }
  .card p span { flex: none; overflow-wrap: anywhere; }
  .card p.old { color: rgba(245, 245, 247, 0.42); }
  .dots { display: inline-flex; gap: 3px; margin-left: 5px; vertical-align: middle; }
  .dots i { width: 4px; height: 4px; border-radius: 50%; background: rgba(245, 245, 247, 0.5); animation: dot 1s ease-in-out infinite; }
  .dots i:nth-child(2) { animation-delay: 0.15s; }
  .dots i:nth-child(3) { animation-delay: 0.3s; }
  @keyframes dot { 50% { opacity: 0.25; } }
  @media (prefers-reduced-motion: reduce) { .dots i { animation: none; } }
  .end { flex: none; width: 6px; }
  .wave .end { width: 7px; }

  /* One type scale: the label medium, everything else regular at the same size. */
  .label { font-weight: 500; max-width: 160px; overflow: hidden; text-overflow: ellipsis; }
  .sub { min-width: 0; max-width: 200px; overflow: hidden; text-overflow: ellipsis; color: var(--hud-2); }
  .sub.hint { max-width: none; text-overflow: clip; } /* the Shortcut's keycaps: no maximum, but it gives way at 480 points like any detail */
  .time { display: inline-flex; align-items: center; gap: 8px; color: var(--hud-2); font-variant-numeric: tabular-nums; }
  .time.strong { color: var(--hud-fg); }
  /* Settings styles its own keycaps (`.prefs kbd`, `.prefs .keys`); the preview must draw them as the pill does. */
  .hud :global(.keys) { display: inline; gap: 0; }
  .hud :global(kbd) { display: inline; min-width: 0; height: auto; box-sizing: content-box; font: inherit; padding: 0 4px; margin: 0 1px; border-radius: 4px; background: rgba(255, 255, 255, 0.12); color: var(--hud-fg); }
  .hud :global(kbd .side) { color: inherit; } /* the mark takes the keycap's colour on the HUD, and sits on the baseline (DESIGN.md Keycap) */

  /* One indicator box, the same size in every state. */
  /* `place-content`: Waveform's 24-point badge is taller than the box, and must overflow it evenly, not downward. */
  .lead { display: grid; place-items: center; place-content: center; min-width: 18px; height: 18px; }
  .lvl { display: flex; align-items: center; gap: 2px; height: 14px; }
  .lvl i { width: 2.5px; height: 14px; border-radius: 2px; background: currentColor; transition: transform 80ms linear; }
  .still .lvl i { transition: none; }
  .ic { width: 16px; height: 16px; display: block; stroke: currentColor; fill: none; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .ic .fill { fill: currentColor; stroke: none; }
  .ok { color: #30d158; display: grid; }
  .warn { color: #ffd60a; display: grid; }
  .spin { width: 14px; height: 14px; box-sizing: border-box; border-radius: 50%; border: 2px solid rgba(255, 255, 255, 0.16); border-top-color: var(--hud-fg); animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .dot { width: 8px; height: 8px; border-radius: 50%; }
  .dot.rec { background: #ff453a; animation: pulse 1.6s ease-in-out infinite; }
  .dot.rec.still { background: rgba(245, 245, 247, 0.5); animation: none; }
  .dot.live { background: #30d158; animation: ring 1.8s infinite; }
  @keyframes pulse { 50% { opacity: 0.4; } }
  @keyframes ring { 0% { box-shadow: 0 0 0 0 rgba(48, 209, 88, 0.55); } 70%, 100% { box-shadow: 0 0 0 6px rgba(48, 209, 88, 0); } }
  .glyph { width: 18px; height: 18px; fill: none; stroke: var(--hud-fg); stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .glyph .wv { stroke: #e8572a; } /* ORANGE in scripts/tray-icons.mjs */
  .glyph.still .wv { stroke: rgba(245, 245, 247, 0.45); }

  /* Waveform's badge, and its trace in the row's flexible space: at least 142 points, newest bars on the right, up to the time. */
  .badge { flex: none; width: 24px; height: 24px; margin-right: 8px; border-radius: 50%; display: grid; place-items: center; background: #ff453a; transition: background 0.25s ease; }
  .badge.m-paused, .badge.m-think, .badge.m-muted { background: rgba(255, 255, 255, 0.14); }
  .badge svg { width: 13px; height: 13px; fill: none; stroke: #fff; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .recmark { width: 8px; height: 8px; border-radius: 50%; background: #fff; animation: pulse 1.6s ease-in-out infinite; }
  .ring { width: 11px; height: 11px; box-sizing: border-box; border-radius: 50%; border: 2px solid rgba(255, 255, 255, 0.2); border-top-color: #fff; animation: spin 0.8s linear infinite; }
  .grow { position: relative; flex: 1; align-self: stretch; overflow: hidden; min-width: 142px; margin-left: 8px;
    -webkit-mask-image: linear-gradient(90deg, transparent, #000 12px); mask-image: linear-gradient(90deg, transparent, #000 12px); }
  .trace { position: absolute; right: 0; top: 0; bottom: 0; display: flex; align-items: center; gap: 2px; }
  .trace i { flex: none; width: 2.5px; border-radius: 2px; background: var(--hud-fg); transition: height 90ms linear, opacity 0.3s; }
  .trace i.dim { opacity: 0.55; transition: height 140ms ease, opacity 0.3s; }
  .still .trace i { transition: none; }

  /* Writing up the notes: a thin bar that fills. */
  .progress { width: 64px; height: 3px; flex: none; border-radius: 2px; overflow: hidden; background: rgba(255, 255, 255, 0.14); }
  .progress i { display: block; height: 100%; background: var(--hud-fg); transform-origin: 0 50%; transition: transform var(--dur) var(--ease-out); }

  /* One button: the same height, radius and weight everywhere; Waveform squares them to its corners (30 points, 8-point corners). */
  .acts { display: inline-flex; gap: 4px; }
  .b { flex: none; height: 28px; padding: 0 12px; border: 0; border-radius: 999px; background: rgba(255, 255, 255, 0.12); color: var(--hud-fg); font: inherit; font-weight: 500; white-space: nowrap; cursor: default; transition: background 0.12s; }
  .wave .b { height: 30px; border-radius: 8px; }
  .b:hover:not(:disabled) { background: rgba(255, 255, 255, 0.2); }
  .b:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: -2px; }
  .b.icon { width: 28px; padding: 0; display: grid; place-items: center; background: transparent; }
  .wave .b.icon { width: 30px; }
  .b.icon:hover:not(:disabled) { background: rgba(255, 255, 255, 0.12); }
  .b.icon.on { background: rgba(255, 255, 255, 0.22); }
  .b.primary { background: #0a84ff; }
  .b.primary:hover:not(:disabled) { background: #2a95ff; }
  .b.danger, .b.danger:hover:not(:disabled) { background: #ff453a; }
  /* The provider's name is cut at 110 points, never the icon: the full name is the button's title. */
  .prov { display: inline-block; max-width: 110px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; vertical-align: top; }
  /* Hidden text that stays in the name's flow: an absolutely placed one adds a space before the comma. */
  .dflt { font-size: 0; line-height: 0; }
  /* The cloud icon of HostPill, as the rest of the app shows it: one text line high, so it is centred in the button beside the name. */
  .off { display: inline-flex; align-items: center; height: 1lh; margin-left: 6px; vertical-align: top; }
  .off :global(span.pill.only) { display: inline-flex; align-items: center; justify-content: center; height: 14px; width: 14px; }
  /* On the pill the cloud is solid (Q31); HostPill's line cloud stays as it is elsewhere. */
  .off :global(svg) { fill: currentColor; }
</style>
