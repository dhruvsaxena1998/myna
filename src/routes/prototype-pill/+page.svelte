<!-- PROTOTYPE, throwaway (branch prototype/pill-motion). Question: how should the pill look and move in every state,
     with only two styles (Capsule, Waveform), before the pill rework is built? Run `pnpm dev`, open /prototype-pill.
     Every state is the same row of five slots: indicator, label, detail, time, buttons. A state change moves only the
     slots that change, each on a spring, so one state flows into the next. Live text grows a card above the row.
     Keys: ←/→ state, S style, P position, Space plays, M slow motion, R reduced motion. -->
<script lang="ts">
  import { Spring } from "svelte/motion";
  import { onMount } from "svelte";
  import Morph, { type Motion } from "./Morph.svelte";

  type Style = "capsule" | "wave";
  type Lead = "bars" | "spin" | "check" | "warn" | "rec" | "still" | "live" | "glyph" | "glyphStill";
  type Time = "" | "clock" | "meet" | "left30" | "left10" | "pct";
  type Acts = "" | "rate" | "up" | "fix" | "rec" | "stop" | "paused" | "call" | "ending" | "stt" | "sttProvider" | "sttNow" | "open" | "retry" | "openFailed";
  type S = { lead: Lead; label?: string; short?: string; sub?: string; waveSub?: string; time?: Time; acts?: Acts; lines?: number; quiet?: boolean; muted?: boolean };

  // Every state in one table: what each slot shows. `quiet`: the waveform needs no words here, its trace says it.
  const T = {
    listening: { lead: "bars", label: "Listening", sub: "keys", time: "clock", quiet: true },
    tap: { lead: "bars", label: "Listening", sub: "keysTap", time: "clock", quiet: true },
    locked: { lead: "bars", label: "Listening", sub: "Adding in", time: "left30", quiet: true },
    lines1: { lead: "bars", label: "Listening", sub: "keys", time: "clock", lines: 1, quiet: true },
    lines2: { lead: "bars", label: "Listening", sub: "keys", time: "clock", lines: 2, quiet: true },
    lines3: { lead: "bars", label: "Listening", sub: "keys", time: "clock", lines: 3, quiet: true },
    writing: { lead: "spin", label: "Writing…", quiet: true },
    cleaning: { lead: "spin", label: "Cleaning up…", quiet: true },
    added: { lead: "check", label: "Added", quiet: true },
    fallback: { lead: "warn", label: "Added without cleanup", sub: "Timed out" },
    error: { lead: "warn", label: "Didn’t hear anything", sub: "Hold the keys while you talk" },
    ask: { lead: "check", label: "Added", acts: "rate" },
    askUp: { lead: "check", label: "Added", acts: "up" },
    askFix: { lead: "check", label: "Added", acts: "fix" },
    detected: { lead: "live", label: "Meeting detected", sub: "Chrome", acts: "call" },
    recording: { lead: "rec", label: "Recording", time: "meet", acts: "rec", quiet: true },
    muted: { lead: "rec", label: "Recording", sub: "Muted · mirrored from Google Meet", waveSub: "Muted", time: "meet", acts: "rec", quiet: true, muted: true },
    stopAsk: { lead: "rec", label: "Recording", time: "meet", acts: "stop", quiet: true },
    paused: { lead: "still", label: "Paused", time: "meet", acts: "paused", quiet: true },
    mini: { lead: "glyph", quiet: true },
    miniPaused: { lead: "glyphStill", quiet: true },
    ending: { lead: "rec", label: "Call ended", sub: "Stopping in", time: "left10", acts: "ending" },
    sttAsk: { lead: "live", label: "Transcribe", time: "left10", acts: "stt" },
    sttProvider: { lead: "live", label: "Transcribe", time: "left10", acts: "sttProvider" },
    sttNow: { lead: "live", label: "Transcribe", time: "left10", acts: "sttNow" },
    notes: { lead: "spin", label: "Writing up notes", time: "pct" },
    saved: { lead: "check", label: "Notes saved", acts: "open" },
    failed: { lead: "warn", label: "Couldn’t write up notes", sub: "Model stopped", acts: "retry" },
    failedOpen: { lead: "warn", label: "Couldn’t write up notes", sub: "Pick a model", acts: "openFailed" },
    idle: { lead: "check" },
  } satisfies Record<string, S>;
  type Id = keyof typeof T;
  const STATES: [string, [Id, string][]][] = [
    ["Dictation", [["listening", "Listening"], ["tap", "Listening, tap"], ["locked", "Locked, last 30 s"], ["lines1", "Live text, 1 line"], ["lines2", "Live text, 2 lines"], ["lines3", "Live text, 3 lines"],
      ["writing", "Writing"], ["cleaning", "Cleaning up"], ["added", "Added"], ["fallback", "Without cleanup"], ["error", "Error"], ["ask", "Ask how it went"], ["askUp", "After 👍"], ["askFix", "After 👎"]]],
    ["Meeting", [["detected", "Call detected"], ["recording", "Recording"], ["muted", "Recording, muted"], ["stopAsk", "Stop?"], ["paused", "Paused"], ["mini", "Hidden"], ["miniPaused", "Hidden, paused"], ["ending", "Call ended"],
      ["sttAsk", "Transcribe with"], ["sttProvider", "Transcribe, provider first"], ["sttNow", "Transcribe now"], ["notes", "Writing up notes"], ["saved", "Notes saved"], ["failed", "Notes failed"], ["failedOpen", "Notes failed, pick"]]],
  ];
  const ORDER = STATES.flatMap(([, s]) => s.map(([id]) => id));
  const LINES = [
    "Last Tuesday morning, I walked into the office at around 9:15,",
    "carrying a cold coffee and a laptop with only twelve percent battery left.",
    "The plan for the day was simple on paper: finish the quarterly report and review three pull requests.",
  ];
  const SCENARIOS: Record<string, [Id, number][]> = {
    "Dictation": [["listening", 1300], ["lines1", 1700], ["lines2", 1700], ["lines3", 1500], ["writing", 500], ["added", 1300], ["ask", 2000], ["askFix", 1500], ["idle", 900]],
    "Short dictation": [["listening", 1500], ["writing", 450], ["added", 1400], ["idle", 900]],
    "Cleanup": [["listening", 1500], ["writing", 450], ["cleaning", 1100], ["added", 1400], ["idle", 900]],
    "Error": [["listening", 1300], ["writing", 600], ["error", 2400], ["idle", 900]],
    "Meeting": [["detected", 1800], ["recording", 2400], ["mini", 1500], ["recording", 1300], ["stopAsk", 1300], ["sttAsk", 2000], ["notes", 2400], ["saved", 1700], ["idle", 900]],
  };

  let style = $state<Style>("capsule");
  let place = $state<"bottom" | "top">("bottom");
  let id = $state<Id>("listening");
  let slow = $state(false);
  let reduced = $state(false);
  let stiffness = $state(0.11);
  let damping = $state(0.86);
  let playing = $state<string | null>(null);
  let since = $state(performance.now());
  let now = $state(performance.now());
  let level = $state(0.3);
  let hist = $state<number[]>(Array(100).fill(0)); // recent levels, oldest first, for the waveform
  let wt = $state(0); // seconds, for the waveform's thinking motion
  let fps = $state(0);
  let worst = $state(0);

  const motion = $derived<Motion>({ stiffness: stiffness * (slow ? 0.12 : 1), damping, dur: slow ? 1300 : 170, instant: reduced });
  const s = $derived<S>(T[id]);
  // Waveform: the trace is the indicator, so listening and recording need no words.
  const TRACE: Record<string, string> = { bars: "listen", rec: "rec", still: "paused", spin: "think" };
  // Only the states about the voice get the trace; a question or a result keeps the small indicator, so it stays narrow.
  const traceMode = $derived(style === "wave" && s.quiet ? (s.muted ? "muted" : (TRACE[s.lead] ?? "")) : "");
  const quiet = $derived(style === "wave" && !!s.quiet && ["listen", "rec", "paused", "muted"].includes(traceMode));
  const secs = $derived(Math.floor((now - since) / 1000));
  const clock = (n: number) => `${Math.floor(n / 60)}:${String(n % 60).padStart(2, "0")}`;
  const pct = $derived(Math.min(1, (now - since) / 2400));
  const lines = $derived(LINES.slice(0, s.lines ?? 0));
  const rowH = $derived(style === "capsule" ? 40 : 44);

  // The keys the slots morph on: a slot cross-fades only when its key changes.
  // One key for every trace mode, so Listening → Writing → Recording keeps the same trace and only changes how it moves.
  const kLead = $derived(traceMode ? "trace" : s.lead);
  const kLabel = $derived(quiet ? "" : (s.label ?? ""));
  const kSub = $derived(quiet ? (s.waveSub ?? "") : (s.sub ?? ""));
  const kTime = $derived(s.time ?? "");
  const kActs = $derived(s.acts ?? "");

  // The card above the row, and the shell's height and corners, on springs.
  const lh = new Spring(0), lw = new Spring(0), h = new Spring(40), r = new Spring(20), show = new Spring(1);
  let linesEl = $state<HTMLElement>();
  $effect(() => {
    for (const sp of [lh, lw, h, r, show]) (sp.stiffness = motion.stiffness), (sp.damping = motion.damping);
  });
  $effect(() => void h.set(rowH, { instant: reduced }));
  $effect(() => void r.set(style === "capsule" ? rowH / 2 : 14, { instant: reduced }));
  $effect(() => void lw.set(lines.length ? 400 : 0, { instant: reduced }));
  $effect(() => {
    if (!linesEl) return;
    const el = linesEl;
    const ro = new ResizeObserver(() => lh.set(lines.length ? el.offsetHeight : 0, { instant: reduced }));
    ro.observe(el);
    void lines.length;
    lh.set(lines.length ? el.offsetHeight : 0, { instant: reduced });
    return () => ro.disconnect();
  });
  // With live text the waveform's trace grows to fill the card's width, and the row stretches to it in both styles.
  const total = $derived(h.current + lh.current);
  const radius = $derived(Math.min(r.current, h.current / 2));

  // Dragging a meeting pill: held, it tracks the pointer 1:1 and lifts; let go, it stays where it was dropped.
  // Dropped partly off screen (the rubber band past an edge), it springs back inside.
  // A click without a drag on the hidden pill opens it. A dictation sends a dragged pill home on the same spring.
  const MEETING = new Set<Id>(STATES[1][1].map(([sid]) => sid));
  const EDGE = 16; // the least gap to the screen's edges
  const OMEGA = (2 * Math.PI) / 0.3; // the spring back inside, and home: response 0.3 s, damping ratio 1

  let pos = $state({ x: 0, y: 0 }); // the pill's offset from its home
  let dock: { x: number; y: number } | null = null; // where it rests while not held: its offset from home
  // One spring per axis, from (x0, v0) at t0 toward T: x(t) = T + (a + b·t)·e^(−ωt), a = x0 − T, b = v0 + ω·a.
  type Axis = { T: number; a: number; b: number; t0: number; done: boolean };
  let sx: Axis | null = null, sy: Axis | null = null;
  const lift = new Spring(0, { stiffness: 0.3, damping: 0.85 });
  let held: { x: number; y: number; ox: number; oy: number; moved: boolean; wasMoving: boolean } | null = null;
  let dragging = $state(false);

  function startAxis(x0: number, v0: number, T: number, t0: number): Axis {
    const a = x0 - T;
    return { T, a, b: v0 + OMEGA * a, t0, done: false };
  }
  function at(s: Axis, now: number): [number, number] {
    const t = Math.max(0, (now - s.t0) / 1000), e = Math.exp(-OMEGA * t);
    return [s.T + (s.a + s.b * t) * e, (s.b - OMEGA * (s.a + s.b * t)) * e];
  }

  // The screen the pill lives on: the page, minus the controls panel.
  function screen() {
    const panel = document.querySelector(".panel")?.getBoundingClientRect();
    return { l: 0, t: 0, r: panel ? panel.left - 12 : innerWidth, b: innerHeight };
  }
  // The offset range that keeps the pill EDGE from the screen's edges. The anchor is the pill at home, unscaled
  // (the drag's translate and the lift's scale sit on elements inside it), so the bounds ignore both.
  function bounds() {
    const h = document.querySelector(".anchor")!.getBoundingClientRect(), sc = screen();
    return { x0: sc.l + EDGE - h.left, x1: sc.r - EDGE - h.right, y0: sc.t + EDGE - h.top, y1: sc.b - EDGE - h.bottom };
  }
  // Where it was dropped, kept on screen (the pill can change width while it rests).
  function target(): [number, number] {
    if (!dock) return [0, 0];
    const b = bounds();
    return [Math.max(b.x0, Math.min(b.x1, dock.x)), Math.max(b.y0, Math.min(b.y1, dock.y))];
  }
  const band = (v: number, lo: number, hi: number) => {
    const rb = (d: number) => (1 - 1 / ((d * 0.55) / 120 + 1)) * 120;
    return v < lo ? lo - rb(lo - v) : v > hi ? hi + rb(v - hi) : v;
  };

  function down(e: PointerEvent) {
    if (!MEETING.has(id) || (e.target as Element).closest("button")) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    const wasMoving = !!(sx && !sx.done) || !!(sy && !sy.done);
    sx = sy = null; // grabbed: stop where it is
    held = { x: e.clientX, y: e.clientY, ox: pos.x, oy: pos.y, moved: false, wasMoving };
  }
  function move(e: PointerEvent) {
    if (!held) return;
    const h = held;
    const pts = e.getCoalescedEvents?.().length ? e.getCoalescedEvents() : [e];
    for (const p of pts) {
      const [mx, my] = [p.clientX - h.x, p.clientY - h.y];
      if (!h.moved && Math.hypot(mx, my) < 4) continue; // a click, not yet a drag
      if (!h.moved) ((h.moved = true), (dragging = true), lift.set(reduced ? 0 : 1, { instant: reduced }));
      const b = bounds();
      pos = { x: band(h.ox + mx, b.x0, b.x1), y: band(h.oy + my, b.y0, b.y1) };
    }
  }
  function up() {
    if (!held) return;
    const h = held;
    held = null;
    dragging = false;
    lift.set(0, { instant: reduced });
    if (!h.moved) {
      if (id === "mini") go("recording");
      else if (h.wasMoving) launch(0, 0); // a tap mid-flight: finish the move from rest
      return;
    }
    dock = { x: pos.x, y: pos.y };
    launch(0, 0);
  }
  function launch(vx: number, vy: number) {
    const [tx, ty] = target();
    if (reduced) return void ((pos = { x: tx, y: ty }), (sx = sy = null));
    const now = performance.now();
    sx = startAxis(pos.x, vx, tx, now);
    sy = startAxis(pos.y, vy, ty, now);
  }
  // Each frame: evaluate the springs at this frame's time. If the target moved (the pill changed width while
  // docked), restart from the current position and velocity, so the motion stays continuous.
  function physics(now: number) {
    if (held || !dock) return;
    const [tx, ty] = target();
    if (reduced) return void (pos.x !== tx || pos.y !== ty ? (pos = { x: tx, y: ty }) : 0);
    const out = { x: pos.x, y: pos.y };
    for (const [k, T] of [["x", tx], ["y", ty]] as const) {
      let s = k === "x" ? sx : sy;
      if (!s) {
        if (Math.abs(out[k] - T) < 0.5) continue;
        s = startAxis(out[k], 0, T, now);
      } else if (Math.abs(s.T - T) > 0.5) {
        const [x, v] = at(s, now);
        s = startAxis(x, v, T, now);
      }
      const [x, v] = at(s, now);
      s.done = Math.abs(x - T) < 0.5 && Math.abs(v) < 10;
      out[k] = s.done ? T : x;
      if (k === "x") sx = s.done ? null : s;
      else sy = s.done ? null : s;
    }
    if (out.x !== pos.x || out.y !== pos.y) pos = out;
  }

  function go(next: Id) {
    if (!MEETING.has(next) && next !== "idle" && dock) ((dock = { x: 0, y: 0 }), launch(0, 0));
    if (next === id) return;
    const [a, b] = [T[id] as S, T[next] as S];
    const keepClock = a.time === b.time && ["clock", "meet"].includes(b.time ?? "");
    if (!keepClock) since = performance.now();
    show.set(next === "idle" ? 0 : 1, { instant: reduced });
    if (next !== "idle") id = next;
  }
  function markIn(_: Element) {
    return { duration: reduced ? 0 : slow ? 1200 : 200, css: (t: number) => `opacity:${t};transform:scale(${0.6 + 0.4 * t})` };
  }
  function lineIn(_: Element) {
    return { duration: reduced ? 0 : slow ? 1800 : 300, css: (t: number) => `opacity:${t};filter:blur(${(1 - t) * 3}px);transform:translateY(${(1 - t) * 5}px)` };
  }

  let timers: ReturnType<typeof setTimeout>[] = [];
  function stopPlay() {
    timers.forEach(clearTimeout);
    timers = [];
    playing = null;
  }
  function play(name: string) {
    stopPlay();
    playing = name;
    let at = 0;
    for (const [st, ms] of SCENARIOS[name]) {
      timers.push(setTimeout(() => go(st), at));
      at += ms * (slow ? 4 : 1);
    }
    timers.push(setTimeout(() => ((playing = null), go(SCENARIOS[name][0][0])), at));
  }
  function stepState(d: number) {
    stopPlay();
    go(ORDER[(ORDER.indexOf(id) + d + ORDER.length) % ORDER.length]);
  }

  onMount(() => {
    let raf = 0, last = performance.now(), frames = 0, mark = last, t = 0, worstNow = 0, pushed = 0;
    const tick = (ts: number) => {
      const dt = ts - last;
      last = ts;
      frames++;
      worstNow = Math.max(worstNow, dt);
      if (ts - mark >= 1000) ((fps = Math.round((frames * 1000) / (ts - mark))), (worst = Math.round(worstNow)), (frames = 0), (mark = ts), (worstNow = 0));
      now = ts;
      physics(ts);
      t += dt / 1000;
      const talk = Math.sin(t * 0.9) > -0.3 ? 1 : 0.15;
      level += ((0.25 + 0.6 * Math.abs(Math.sin(t * 7.3) * Math.sin(t * 2.1))) * talk - level) * 0.25;
      wt = t;
      if (ts - pushed > 60) ((pushed = ts), (hist = [...hist.slice(1), level]));
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    const keys = (e: KeyboardEvent) => {
      if (e.key === "ArrowRight") stepState(1);
      else if (e.key === "ArrowLeft") stepState(-1);
      else if (e.key === "s" || e.key === "S") style = style === "capsule" ? "wave" : "capsule";
      else if (e.key === "p" || e.key === "P") place = place === "bottom" ? "top" : "bottom";
      else if (e.key === " ") (e.preventDefault(), play(playing ?? "Dictation"));
      else if (e.key === "m" || e.key === "M") slow = !slow;
      else if (e.key === "r" || e.key === "R") reduced = !reduced;
    };
    addEventListener("keydown", keys);
    return () => (cancelAnimationFrame(raf), removeEventListener("keydown", keys), stopPlay());
  });
  const W = [0.5, 0.8, 1, 0.75, 0.45];
</script>

{#snippet icon(kind: string)}
  <svg class="ic" viewBox="0 0 24 24" aria-hidden="true">
    {#if kind === "check"}<path d="M5 12.5l4.5 4.5L19 7.5" />{:else if kind === "warn"}<path d="M12 4 2.5 20h19zM12 10v4.5M12 17.2v.1" />
    {:else if kind === "up"}<path d="M4 11h3v9H4zM7 11l3.5-7a2 2 0 0 1 2 2v3.5h5.2a2 2 0 0 1 2 2.3l-1.1 6a2 2 0 0 1-2 1.7H7" />
    {:else if kind === "down"}<g transform="rotate(180 12 12)"><path d="M4 11h3v9H4zM7 11l3.5-7a2 2 0 0 1 2 2v3.5h5.2a2 2 0 0 1 2 2.3l-1.1 6a2 2 0 0 1-2 1.7H7" /></g>
    {:else if kind === "pause"}<path d="M9 6v12M15 6v12" />{:else if kind === "play"}<path class="fill" d="M8 5.5v13l10.5-6.5z" />
    {:else if kind === "stop"}<rect class="fill" x="7" y="7" width="10" height="10" rx="1.5" />{:else if kind === "min"}<path d="M6 12h12" />{:else if kind === "x"}<path d="M7 7l10 10M17 7 7 17" />{/if}
  </svg>
{/snippet}
{#snippet btn(label: string, kind = "", aria = "")}
  {#if kind.startsWith("icon:")}<button class="b icon" aria-label={aria}>{@render icon(kind.slice(5))}</button>
  {:else}<button class="b {kind}">{label}</button>{/if}
{/snippet}

<!-- The five slots. Each one's content depends only on its key, so the outgoing content fades out unchanged. -->
{#snippet lead(k: string)}
  {#if k === "trace"}
    <!-- The badge; its bars live in the row's flexible space, so they always run up to the clock. -->
    <span class="trace">
      <!-- The badge stays put across modes; only its colour and mark change: mic while dictating, a dot while a meeting records. -->
      <span class="badge m-{traceMode}">
        {#key traceMode}<span class="mark" in:markIn>
          {#if traceMode === "listen"}<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21" /></svg>
          {:else if traceMode === "rec"}<i class="recmark"></i>
          {:else if traceMode === "paused"}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 7v10M15 7v10" /></svg>
          {:else if traceMode === "muted"}<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M4 4l16 16" /></svg>
          {:else}<i class="ring"></i>{/if}
        </span>{/key}
      </span>
    </span>
  {:else}
  <span class="lead">
    {#if k === "bars"}<span class="lvl">{#each W as w}<i style:transform="scaleY({0.18 + 0.82 * level * w})"></i>{/each}</span>
    {:else if k === "spin"}<span class="spin"></span>
    {:else if k === "check"}<span class="ok">{@render icon("check")}</span>
    {:else if k === "warn"}<span class="warn">{@render icon("warn")}</span>
    {:else if k === "rec" || k === "still"}<span class="dot rec" class:still={k === "still"}></span>
    {:else if k === "live"}<span class="dot live"></span>
    {:else if k === "glyph" || k === "glyphStill"}<svg class="glyph" class:still={k === "glyphStill"} viewBox="0 0 18 18" aria-hidden="true"><path class="wv" d="M3 5q1.5-{3.7 * level} 3 0t3 0 3 0 3 0" /><path d="M3 9.5h12M3 14h5.5M11.5 12.25v3.5" /></svg>{/if}
  </span>
  {/if}
{/snippet}
{#snippet label(k: string)}<span class="label">{k}</span>{/snippet}
{#snippet sub(k: string)}<span class="sub">{#if k === "keys"}Release <kbd>⌥</kbd><kbd>Space</kbd> to paste{:else if k === "keysTap"}Press <kbd>⌥</kbd><kbd>Space</kbd> again to paste{:else if k === "provider"}<span class="prov">OpenRouter Whisper Large v3</span><span class="chip">Off your Mac</span>{:else}{k}{/if}</span>{/snippet}
{#snippet time(k: string)}
  <span class="time" class:strong={k === "left30"}>
    {#if k === "clock"}{clock(secs)}{:else if k === "meet"}{clock(secs + 597)}{:else if k === "left30"}{Math.max(0, 30 - secs)} s
    {:else if k === "left10"}{Math.max(0, 10 - secs)} s{:else if k === "pct"}<span class="bar"><i style:transform="scaleX({pct})"></i></span>{Math.round(pct * 100)}%{/if}
  </span>
{/snippet}
{#snippet acts(k: string)}
  <span class="acts">
    {#if k === "rate"}{@render btn("", "icon:up", "Good dictation")}{@render btn("", "icon:down", "Bad dictation")}
    {:else if k === "up"}<button class="b icon on" aria-label="Good dictation" aria-pressed="true">{@render icon("up")}</button>
    {:else if k === "fix"}<button class="b icon on" aria-label="Bad dictation" aria-pressed="true">{@render icon("down")}</button>{@render btn("Fix it", "primary")}
    {:else if k === "rec" || k === "paused"}{@render btn("", "icon:min", "Hide")}{@render btn("", k === "paused" ? "icon:play" : "icon:pause", "Pause")}{@render btn("", "icon:stop", "Stop")}
    {:else if k === "stop"}{@render btn("", "icon:min", "Hide")}{@render btn("", "icon:pause", "Pause")}{@render btn("Stop?", "danger")}
    {:else if k === "call"}{@render btn("Start notes", "primary")}{@render btn("", "icon:x", "Dismiss")}
    {:else if k === "ending"}{@render btn("Keep recording", "primary")}{@render btn("Stop now")}
    {:else if k === "stt"}{@render btn("Local", "primary")}{@render btn("OpenRouter")}{@render btn("Skip")}
    {:else if k === "sttProvider"}<button class="b primary"><span class="prov">OpenRouter Whisper Large v3</span><span class="chip">Off Mac</span></button>{@render btn("Local")}{@render btn("Skip")}
    {:else if k === "sttNow"}{@render btn("Now", "primary")}
    {:else if k === "open"}{@render btn("Open", "primary")}{@render btn("", "icon:x", "Dismiss")}
    {:else if k === "retry"}{@render btn("Try again", "primary")}{@render btn("", "icon:x", "Dismiss")}
    {:else if k === "openFailed"}{@render btn("Open", "primary")}{@render btn("", "icon:x", "Dismiss")}{/if}
  </span>
{/snippet}

<div class="desk">
  <div class="note"><h3>Notes</h3><p>Pick a state on the right, or press Space to play a scenario.</p></div>

  <div class="anchor {place}" style:--show={show.current}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="lift" class:can={MEETING.has(id)} class:held={dragging} style:transform="translate3d({pos.x}px, {pos.y}px, 0)"
      onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}>
    <!-- The lift: a scale only (no shadow: the real window can't draw one without a haze). -->
    <div class="grab" style:scale={1 + 0.04 * lift.current} style:--lift={lift.current} style:--r="{radius}px">
    <div class="shell {style}" class:mini={id === "mini"} style:height="{total}px" style:border-radius="{radius}px" role="status">
      <div class="card" style:width="{lw.current}px" style:height="{lh.current}px">
        <div class="lines" bind:this={linesEl}>
          {#each lines as l, i (l)}<p class:old={i < lines.length - 1} in:lineIn>{l}{#if i === lines.length - 1}<span class="dots"><i></i><i></i><i></i></span>{/if}</p>{/each}
        </div>
      </div>
      <div class="row" style:height="{h.current}px" style:min-width="{lw.current}px">
        <Morph k={kLead} {motion}>{#snippet children(k)}{@render lead(k)}{/snippet}</Morph>
        <Morph k={kLabel} {motion} pad={8}>{#snippet children(k)}{@render label(k)}{/snippet}</Morph>
        <Morph k={kSub} {motion} pad={6}>{#snippet children(k)}{@render sub(k)}{/snippet}</Morph>
        <!-- The flexible space. In the waveform it holds the trace: at least 32 bars, and as many more as the width allows,
             newest on the right, so the bars always run right up to the clock. They follow the voice, rest flat when
             paused, and roll while Myna works. -->
        <span class="grow" class:wavebars={style === "wave"} class:shown={!!traceMode}>
          {#if style === "wave"}<span class="barsin">{#each hist as v, i}<i style:height="{traceMode === "paused" || traceMode === "muted" || !traceMode ? 3 : traceMode === "think" ? 4 + 7 * (0.5 + 0.5 * Math.sin(wt * 6 - i * 0.42)) : 3 + 21 * v}px" class:dim={traceMode === "think" || traceMode === "paused" || traceMode === "muted"}></i>{/each}</span>{/if}
        </span>
        <Morph k={kTime} {motion} pad={8}>{#snippet children(k)}{@render time(k)}{/snippet}</Morph>
        <Morph k={kActs} {motion} pad={10}>{#snippet children(k)}{@render acts(k)}{/snippet}</Morph>
        <Morph k={kActs ? "" : "end"} {motion}>{#snippet children()}<span class="end"></span>{/snippet}</Morph>
      </div>
    </div>
    </div>
    </div>
  </div>

  <aside class="panel">
    <div class="seg"><button class:on={style === "capsule"} onclick={() => (style = "capsule")}>Capsule</button><button class:on={style === "wave"} onclick={() => (style = "wave")}>Waveform</button></div>
    <div class="seg"><button class:on={place === "bottom"} onclick={() => (place = "bottom")}>Bottom</button><button class:on={place === "top"} onclick={() => (place = "top")}>Top</button></div>
    <h4>Play</h4>
    <div class="wrapbtns">{#each Object.keys(SCENARIOS) as sc}<button class:on={playing === sc} onclick={() => play(sc)}>{sc}</button>{/each}</div>
    {#each STATES as [group, list]}
      <h4>{group}</h4>
      <div class="wrapbtns">{#each list as [sid, name]}<button class:on={id === sid} onclick={() => (stopPlay(), go(sid))}>{name}</button>{/each}</div>
    {/each}
    <h4>Motion</h4>
    <label>Stiffness <input type="range" min="0.04" max="0.4" step="0.01" bind:value={stiffness} /> <code>{stiffness.toFixed(2)}</code></label>
    <label>Damping <input type="range" min="0.3" max="1" step="0.01" bind:value={damping} /> <code>{damping.toFixed(2)}</code></label>
    <label><input type="checkbox" bind:checked={slow} /> Slow motion (M)</label>
    <label><input type="checkbox" bind:checked={reduced} /> Reduced motion (R)</label>
    <p class="fps" class:bad={fps < 55}>{fps} fps · worst frame {worst} ms</p>
  </aside>
</div>

<style>
  .desk { position: fixed; inset: 0; background: linear-gradient(160deg, #0f1a2e, #2d2440 55%, #4a3550); font: 13px/18px var(--font); -webkit-font-smoothing: antialiased; }
  .note { position: absolute; top: 80px; left: calc(50% - 160px); transform: translateX(-50%); width: 480px; padding: 24px 28px; border-radius: 12px; background: #2a2a2c; color: #f5f5f7; box-shadow: 0 20px 60px rgba(0,0,0,.3); }
  .note h3 { margin: 0 0 6px; font-size: 15px; } .note p { margin: 0; color: rgba(245,245,247,.6); }

  .anchor { position: fixed; left: calc(50% - 160px); translate: -50% calc((1 - var(--show)) * 8px); opacity: var(--show); scale: calc(.94 + .06 * var(--show)); }
  .anchor.bottom { bottom: 64px; transform-origin: 50% 100%; }
  .lift { touch-action: none; user-select: none; -webkit-user-select: none; }
  .lift.can { cursor: grab; } .lift.held { cursor: grabbing; }
  .lift { will-change: transform; }
  .grab { position: relative; }
  .anchor.top { top: 40px; transform-origin: 50% 0; translate: -50% calc((1 - var(--show)) * -8px); }

  /* One shell: material, corners, and a column of the card and the row. Its width is the sum of its slots. */
  .shell { display: flex; flex-direction: column; align-items: center; overflow: hidden; color: #f5f5f7; background: rgba(28,28,30,.76);
    /* The real pill's material (#506): a flat tint, no CSS blur or shadow, which drew a haze in the transparent window. */
    box-shadow: inset 0 0 0 .5px rgba(255,255,255,.2); }
  .top .shell { flex-direction: column-reverse; }
  /* Right padding: 6 + the end spacer when text ends the pill; 6 alone when a 28px button does, so it sits concentric in the 40px curve. */
  .row { display: flex; align-items: center; padding: 0 6px 0 12px; flex: none; box-sizing: border-box; }
  .grow { flex: 1; }
  .grow.wavebars.shown { margin-left: 8px; }
  /* The bars sit in an absolute layer, so they add nothing to the pill's width: the space is its min-width, or what the card leaves. */
  .grow.wavebars { position: relative; align-self: stretch; overflow: hidden; min-width: 0; opacity: 0;
    -webkit-mask-image: linear-gradient(90deg, transparent, #000 12px); mask-image: linear-gradient(90deg, transparent, #000 12px);
    transition: min-width .32s cubic-bezier(.28,0,.22,1), opacity .2s; }
  .grow.wavebars.shown { min-width: 142px; opacity: 1; }
  .barsin { position: absolute; right: 0; top: 0; bottom: 0; display: flex; align-items: center; gap: 2px; }
  .grow.wavebars i { flex: none; width: 2.5px; border-radius: 2px; background: #f5f5f7; transition: height 90ms linear, opacity .3s; }
  .grow.wavebars i.dim { opacity: .55; transition: height 140ms ease, opacity .3s; }
  .wave .row { padding: 0 7px 0 14px; }
  .card { flex: none; overflow: hidden; display: flex; justify-content: center; align-items: flex-end; }
  .top .card { align-items: flex-start; }
  .lines { flex: none; width: 400px; padding: 12px 16px 0; box-sizing: border-box; display: flex; flex-direction: column; gap: 3px; }
  .top .lines { padding: 0 16px 12px; } 
  .lines p { margin: 0; color: #f5f5f7; transition: color .4s ease; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .lines p.old { color: rgba(245,245,247,.42); }
  .dots { display: inline-flex; gap: 3px; margin-left: 5px; vertical-align: middle; }
  .dots i { width: 4px; height: 4px; border-radius: 50%; background: rgba(245,245,247,.5); animation: dot 1s ease-in-out infinite; }
  .dots i:nth-child(2) { animation-delay: .15s; } .dots i:nth-child(3) { animation-delay: .3s; }
  @keyframes dot { 50% { opacity: .25; } }

  /* One type scale: the label medium, everything else regular at the same size. */
  .label { font-weight: 500; white-space: nowrap; max-width: 160px; overflow: hidden; text-overflow: ellipsis; }
  .sub { color: rgba(245,245,247,.62); white-space: nowrap; max-width: 200px; overflow: hidden; text-overflow: ellipsis; }
  .time { color: rgba(245,245,247,.62); font-variant-numeric: tabular-nums; white-space: nowrap; display: inline-flex; align-items: center; gap: 8px; }
  .time.strong { color: #f5f5f7; font-weight: 500; }
  kbd { font: inherit; padding: 0 4px; border-radius: 4px; background: rgba(255,255,255,.12); margin: 0 1px; color: #f5f5f7; }

  /* One indicator box, the same size in every state. */
  .lead { width: 18px; height: 18px; display: grid; place-items: center; }
  .lvl { display: flex; align-items: center; gap: 2px; height: 14px; }
  .lvl i { width: 2.5px; height: 14px; border-radius: 2px; background: currentColor; }
  .ic { width: 16px; height: 16px; stroke: currentColor; fill: none; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; display: block; }
  .ic .fill { fill: currentColor; stroke: none; }
  .ok { color: #30d158; display: grid; } .warn { color: #ffd60a; display: grid; }
  .spin { width: 14px; height: 14px; box-sizing: border-box; border-radius: 50%; border: 2px solid rgba(255,255,255,.16); border-top-color: #f5f5f7; animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .dot { width: 8px; height: 8px; border-radius: 50%; }
  .rec { background: #ff453a; animation: pulse 1.6s ease-in-out infinite; } .rec.still { background: rgba(245,245,247,.5); animation: none; }
  .live { background: #30d158; animation: ring 1.8s infinite; }
  @keyframes pulse { 50% { opacity: .4; } }
  @keyframes ring { 0% { box-shadow: 0 0 0 0 rgba(48,209,88,.55); } 70%, 100% { box-shadow: 0 0 0 6px rgba(48,209,88,0); } }
  .glyph { width: 18px; height: 18px; fill: none; stroke: #f5f5f7; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .glyph .wv { stroke: #E8572A; } .glyph.still .wv { stroke: rgba(245,245,247,.45); }
  .trace { display: inline-flex; align-items: center; gap: 2px; height: 26px; }
  .trace i { flex: none; width: 2.5px; border-radius: 2px; background: #f5f5f7; transition: height 90ms linear, opacity .3s; }
  .trace i.dim { opacity: .55; transition: height 140ms ease, opacity .3s; }
  .prov { display: inline-block; max-width: 110px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; vertical-align: bottom; }
  .chip { margin-left: 6px; padding: 1px 6px; border-radius: 6px; font-size: 11px; font-weight: 400; background: rgba(255,255,255,.18); color: rgba(255,255,255,.85); }
  .b.icon.on { background: rgba(255,255,255,.22); }
  .badge { flex: none; width: 24px; height: 24px; margin-right: 8px; border-radius: 50%; display: grid; place-items: center; background: #ff453a; transition: background .25s ease; }
  .badge.m-paused, .badge.m-think, .badge.m-muted { background: rgba(255,255,255,.14); }
  .mark { grid-area: 1 / 1; display: grid; place-items: center; }
  .mark svg { width: 13px; height: 13px; fill: none; stroke: #fff; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .recmark { width: 8px; height: 8px; border-radius: 50%; background: #fff; animation: pulse 1.6s ease-in-out infinite; }
  .ring { width: 11px; height: 11px; box-sizing: border-box; border-radius: 50%; border: 2px solid rgba(255,255,255,.2); border-top-color: #fff; animation: spin .8s linear infinite; }
  .bar { width: 64px; height: 3px; border-radius: 2px; overflow: hidden; background: rgba(255,255,255,.14); }
  .bar i { display: block; height: 100%; background: #f5f5f7; transform-origin: 0 50%; }

  /* One button: the same height, radius and weight everywhere; the waveform squares them to its corners. */
  .acts { display: inline-flex; gap: 4px; }
  .end { width: 6px; } .wave .end { width: 7px; }
  .b { font: inherit; font-weight: 500; color: #f5f5f7; background: rgba(255,255,255,.12); border: 0; height: 28px; padding: 0 12px; border-radius: 999px; cursor: pointer; transition: background .12s; white-space: nowrap; }
  /* Waveform buttons: 30px with 8px corners, inset 7px, so they follow the 14px corners of the shell. */
  .wave .b { height: 30px; padding: 0 12px; border-radius: 8px; }
  .b:hover { background: rgba(255,255,255,.2); }
  .b.icon { width: 28px; padding: 0; display: grid; place-items: center; background: transparent; }
  .wave .b.icon { width: 30px; }
  .b.icon:hover { background: rgba(255,255,255,.12); }
  .b.primary { background: #0A84FF; } .b.primary:hover { background: #2a95ff; }
  .b.danger { background: #ff453a; }

  .panel { position: fixed; top: 12px; right: 12px; bottom: 12px; width: 300px; overflow: auto; padding: 14px; box-sizing: border-box; border-radius: 14px; background: rgba(20,20,22,.82); color: #eee;
    font-size: 12px; display: flex; flex-direction: column; gap: 8px; }
  .panel h4 { margin: 8px 0 0; font-size: 11px; text-transform: uppercase; letter-spacing: .04em; color: #999; }
  .panel button { font: inherit; color: inherit; background: rgba(255,255,255,.08); border: 0; padding: 4px 9px; border-radius: 999px; cursor: pointer; }
  .panel button.on { background: #0A84FF; color: #fff; }
  .seg { display: flex; gap: 4px; } .wrapbtns { display: flex; flex-wrap: wrap; gap: 4px; }
  .panel label { display: flex; align-items: center; gap: 6px; } .panel input[type="range"] { flex: 1; }
  .fps { margin: 8px 0 0; font: 11px ui-monospace, Menlo, monospace; color: #30d158; } .fps.bad { color: #ff453a; }
</style>
