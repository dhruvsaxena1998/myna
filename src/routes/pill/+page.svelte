<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Pill from "$lib/Pill.svelte";
  import { WAVE, shown, style, words, type Look, type Shown, type Video } from "$lib/pillState";
  import { rect, reporter, type Frame } from "$lib/pillFrame";
  import { spoken } from "$lib/shortcut";
  import { left as secsTo, type SttAsk } from "$lib/meetings"; // `left` is the dictation pill's

  type Dictation = Extract<Shown, { state: "listening" | "writing" | "cleaning" | "added" | "fallback" | "error" }>;

  let look = $state<Look>({ style: "capsule", place: "bottom" });
  let seen = $state(false); // a look has come from Rust; until then the page draws no card, since it can't know the switch (#579)
  let spot: HTMLElement;
  // What the dictation last said, and whether it shows; kept after it goes so the text doesn't vanish before the fade.
  let dict = $state<Dictation>({ state: "listening", hold: true, key: "Alt+Space", left: null });
  let on = $state(false);
  let wave = $state<number[]>(Array(WAVE).fill(0));
  let started = 0;
  let secs = $state(0);
  // A meeting recording: its start time, or null. Its pill shares the dictation pill's place, so it steps aside while dictation shows.
  let meetStarted = $state<number | null>(null);
  let meetSecs = $state(0);
  let meetWords = $state(""); // how the mic is, in words, while a meeting records
  let muted = $state(false); // the call's mute, mirrored by the browser add-on
  let meetWave = $state<number[]>(Array(WAVE).fill(0)); // the recording's last mic levels, about 8 times a second
  let mini = $state(false); // the recording pill hidden down to the glyph; a click brings it back
  let paused = $state(false); // the recording is paused (Pause on the pill)
  // A finished meeting's notes: being written up, saved, or failed. Shown in the same place once the recording is over.
  let notes = $state<{ id: number; state: "transcribing" | "done" | "failed"; progress: number; error: string | null; unread_pick?: boolean } | null>(null);
  let notesHide: ReturnType<typeof setTimeout> | undefined;
  // A detected call (calls.rs): the offer to record it, or the countdown to a stop after it ended.
  // A detected call (calls.rs): the offer to record it, the countdown to a stop after it ended, the question when its app
  // is in a call again, or a new call while the user kept recording ("fresh").
  let call = $state<{ state: "offer" | "fresh"; title: string; label: string; saved?: boolean } | { state: "ending" | "back"; at: number } | null>(null);
  let now = $state(Date.now());
  let showPill = $state(true); // Settings › Meeting notes › Show the recording pill
  // A meeting just stopped: Local or the saved Endpoint (#478). The backend counts down and ends it; shown whatever showPill says.
  let choice = $state<SttAsk | null>(null);
  let stopAsk = $state(false);
  let video = $state<Video | null>(null); // the recording's window video
  // Ask how it went: the thumbs for the dictation just added, then "Fix it" after a thumbs down.
  let ask = $state<{ trace: number; rated: "up" | "down" | null } | null>(null);

  // Tap mode counts down its last 30 s; the backend stops it at the limit.
  const tapLeft = $derived(dict.state === "listening" && dict.limit && !dict.hold && dict.limit - secs <= 30 ? Math.max(0, dict.limit - secs) : null);
  const dictation = $derived<Shown | null>(on ? (dict.state === "listening" ? { ...dict, left: tapLeft } : dict) : null);
  // The state to draw: shown() picks it (src/lib/pillState.ts).
  const cur = $derived(shown({ dictation, ask: ask && { rated: ask.rated }, meeting: meetStarted !== null ? { started: meetStarted, words: meetWords, muted } : null, call, choice, notes, showPill, mini, paused, stopAsk, video }));
  // While the pill goes, the last state stays drawn, with no button: a going pill takes no click, so a button there would take none.
  let last: Shown = { state: "listening", hold: true, key: "Alt+Space", left: null };
  const draw = $derived.by(() => ((last = cur ?? last), last));
  const meeting = $derived(cur !== null && !on);

  type LiveLines = { id: number; lines: string[]; more: boolean };
  // The last lines of the dictation that shows (the `dictation-lines` event), kept also while the switch is off so that
  // switching it on shows them at once. The card shows only for the Listening of the dictation they belong to.
  let live = $state<LiveLines | null>(null);
  const card = $derived(seen && look.live_text !== false && cur?.state === "listening" && live !== null && live.id === cur.id && live.lines.length > 0 ? live : null);

  // Dragging the recording pill (or the notes being written, a detected call) moves the whole pill window, until the next dictation or recording puts it back in its place.
  let press: { x: number; y: number } | null = null;
  function down(e: PointerEvent) {
    if (meeting && !(e.target as Element).closest("button")) press = { x: e.screenX, y: e.screenY };
  }
  function drag(e: PointerEvent) {
    if (!press || e.buttons !== 1 || Math.hypot(e.screenX - press.x, e.screenY - press.y) < 4) return;
    press = null;
    getCurrentWindow().startDragging().catch(() => {});
  }
  function up() {
    if (press && mini) mini = false; // a click, not a drag: the glyph opens back up
    press = null;
  }
  // Pause and Resume: the pill changes at once; the backend's "meeting" event confirms it.
  function pause() {
    paused = !paused;
    if (!paused) meetWords = ""; // the held words say "Paused" until the backend answers
    invoke("meeting_pause", { paused }).catch(() => (paused = !paused));
  }
  // Stop asks once: a stray click on a floating pill would end the meeting, and a stopped recording can't be resumed.
  let stopTimer: ReturnType<typeof setTimeout> | undefined;
  function stop() {
    clearTimeout(stopTimer);
    if (stopAsk) return void ((stopAsk = false), invoke("call_stop").catch(() => {}));
    stopAsk = true;
    stopTimer = setTimeout(() => (stopAsk = false), 3000);
  }
  const dismiss = () => (clearTimeout(notesHide), (notes = null));
  // The call's buttons: what the backend does, then the pill drops it at once.
  const callDo = (cmd: "call_start" | "call_dismiss" | "call_keep" | "call_stop" | "call_resume" | "call_new") => ((call = null), invoke(cmd).catch(() => {}));
  // A pick: the backend writes the meeting up with it; refused only once the countdown already started the default.
  function choose(endpoint: boolean) {
    if (!choice) return;
    const id = choice.id;
    choice = null;
    invoke("meeting_stt_choose", { id, endpoint }).catch(() => {}); // refused: the default is writing it up, and "meeting-notes" shows that
  }
  // Skip: the meeting is kept, not written up; its page offers Write up.
  function skip() {
    if (!choice) return;
    const asked = choice;
    choice = null;
    // Refused because the countdown already started the write-up: "meeting-notes" shows that. Any other refusal (the
    // Skip couldn't be saved) leaves the question up in the backend, so it comes back here to try again.
    invoke("meeting_stt_skip", { id: asked.id }).catch((e) => void (!String(e).includes("already being written up") && choice === null && (choice = asked)));
  }
  function openNotes() {
    if (notes) invoke("meeting_open", { id: notes.id }); // the main window shows it (05.4)
    dismiss();
  }
  async function retry() {
    if (!notes) return;
    const id = notes.id;
    await invoke("meeting_retry", { id }).catch((e) => (notes = { id, state: "failed", progress: 0, error: String(e) }));
  }
  let hide: ReturnType<typeof setTimeout> | undefined;
  const close = (after: number) => (clearTimeout(hide), (hide = setTimeout(() => ((on = false), (ask = null)), after)));
  async function rate(rating: "up" | "down") {
    if (!ask) return;
    const trace = ask.trace;
    ask = { trace, rated: rating };
    await invoke("feedback_set", { trace, rating, corrected: null }).catch(() => {});
    close(rating === "up" ? 1200 : 4000);
  }
  function fix() {
    if (ask) invoke("dictation_fix", { trace: ask.trace });
    close(0);
  }
  // A button of the pill.
  function act(name: string) {
    if (name === "up" || name === "down") rate(name);
    else if (name === "fix") fix();
    else if (name === "hide") mini = true;
    else if (name === "pause") pause();
    else if (name === "stop") stop();
    else if (name === "video") invoke("video_change").catch(() => {});
    else if (name === "start") callDo("call_start");
    else if (name === "keep") callDo("call_keep");
    else if (name === "stop-now") callDo("call_stop");
    else if (name === "resume") callDo("call_resume");
    else if (name === "new") callDo("call_new");
    else if (name === "close") (cur?.state === "detected" ? callDo("call_dismiss") : dismiss());
    else if (name === "now" || name === "local") choose(false);
    else if (name === "provider") choose(true);
    else if (name === "skip") skip();
    else if (name === "open") openNotes();
    else if (name === "retry") retry();
  }

  $effect(() => {
    invoke<Look>("pill_look_get").then((l) => ((look = { ...l, style: style(l.style) }), (seen = true)), () => {}); // the default look and no card until it answers
    invoke<{ show_pill?: boolean } | null>("meeting_get").then((n) => (showPill = n?.show_pill !== false), () => {}); // missing: shown
    const tick = setInterval(() => {
      if (dict.state === "listening") secs = Math.floor((Date.now() - started) / 1000);
      if (call?.state === "ending" || call?.state === "back" || choice) now = Date.now();
      if (meetStarted !== null) meetSecs = Math.max(0, Math.floor((Date.now() - meetStarted) / 1000));
    }, 100);
    const un = [
      listen<Dictation | { state: "idle" }>("dictation", ({ payload }) => {
        clearTimeout(hide);
        ask = null;
        on = payload.state !== "idle";
        if (payload.state !== "listening" || payload.id !== live?.id) live = null; // a new dictation starts with no lines
        if (payload.state === "idle") return;
        if (payload.state === "listening") (wave = Array(WAVE).fill(0)), (started = Date.now()), (secs = 0);
        dict = payload;
        // Results go away by themselves: long enough to read, a fallback and its reason longer, errors longest.
        if (payload.state === "added") hide = setTimeout(() => (on = false), 1600);
        if (payload.state === "fallback") hide = setTimeout(() => (on = false), 2600);
        if (payload.state === "error") hide = setTimeout(() => (on = false), 4000);
      }),
      listen<{ started: number | null; mic: string | null; words: string | null }>("meeting", ({ payload }) => {
        mini &&= payload.started !== null;
        paused = payload.mic === "paused";
        muted = payload.mic === "muted";
        if (payload.started !== meetStarted) meetWave = Array(WAVE).fill(0); // a new recording starts with a flat trace
        meetStarted = payload.started;
        meetWords = payload.words ?? "";
        meetSecs = payload.started === null ? 0 : Math.max(0, Math.floor((Date.now() - payload.started) / 1000));
        if (payload.started !== null) choice = null; // a new recording: the earlier meeting's question doesn't come back
      }),
      listen<SttAsk | null>("meeting-stt-ask", ({ payload }) => ((now = Date.now()), (choice = payload))),
      listen<NonNullable<typeof notes>>("meeting-notes", ({ payload }) => {
        if (payload.id === choice?.id) choice = null; // another meeting's progress leaves the question showing
        clearTimeout(notesHide);
        notes = payload;
        if (payload.state === "done") notesHide = setTimeout(() => (notes = null), 8000); // a failure stays until it's dealt with
      }),
      listen<NonNullable<typeof call> | { state: "none" }>("call", ({ payload }) => (call = payload.state === "none" ? null : payload)),
      listen<Video | { state: "none" }>("window-video", ({ payload }) => (video = payload.state === "none" ? null : payload)),
      listen<number>("dictation-ask", ({ payload }) => ((ask = { trace: payload, rated: null }), (on = true), close(4000))),
      // Over the buttons (pill.rs tells us; the page can't see the pointer leave): up to 8 s, then 1.5 s after leaving. Never for good.
      listen<boolean>("pill-hover", ({ payload }) => ask && ask.rated !== "up" && close(payload ? 8000 : 1500)),
      listen<number>("dictation-level", ({ payload }) => (wave = [...wave.slice(1), payload])),
      listen<number>("meeting-level", ({ payload }) => (meetWave = [...meetWave.slice(1), payload])),
      listen<LiveLines>("dictation-lines", ({ payload }) => void (cur?.state === "listening" && cur.id === payload.id && (live = payload))),
      listen<Look>("pill-look", ({ payload }) => ((look = { ...payload, style: style(payload.style) }), (seen = true))),
      listen<boolean>("meeting-show", ({ payload }) => (showPill = payload)),
    ];
    return () => (clearInterval(tick), un.forEach((p) => p.then((f) => f())));
  });

  // The trace rolls while Myna writes, in Waveform: the page owns the timer, the pill only draws.
  let wt = $state(0);
  $effect(() => {
    if (look.style !== "wave" || (cur?.state !== "writing" && cur?.state !== "cleaning")) return;
    const t0 = performance.now();
    let raf = requestAnimationFrame(function tick(t) {
      wt = (t - t0) / 1000;
      raf = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(raf);
  });

  // What Rust gets, in one message (pill.rs `pill_frame`): the rects that take clicks (the whole meeting pill, to drag it; the buttons of the
  // Ask; the rest stays click-through) and no glass rects: the pill has no Liquid Glass until #587.
  function measure(): Frame {
    const hud = spot.querySelector<HTMLElement>(".hud"), buttons = spot.querySelector<HTMLElement>('[data-slot="buttons"]');
    return { hits: !cur || !hud ? [] : meeting ? [rect(hud)] : cur.state === "ask" && buttons ? [rect(buttons)] : [], glass: [] };
  }
  const report = reporter(measure, (frame) => void invoke("pill_frame", { hits: frame.hits, glass: frame.glass }).catch(() => {})); // a failed call is dropped; the next change sends a new frame
  $effect(() => {
    void [cur?.state, ask?.rated, meeting, look.place, look.style]; // what moves or shows the pill without resizing it
    report.request();
  });
  $effect(() => {
    const ro = new ResizeObserver(() => report.request()); // a new digit on the clock, Stop?, a provider's name
    for (const el of [spot.querySelector(".hud"), spot.querySelector('[data-slot="buttons"]')]) if (el) ro.observe(el);
    return () => ro.disconnect();
  });
</script>

<!-- The window sits against the same screen edges (pill.rs `place`), so the pill keeps clear of the menubar and Dock. -->
<!-- svelte-ignore a11y_no_static_element_interactions (dragging is pointer-only; the window never takes keyboard focus) -->
<div class="spot {look.place}" class:on={cur !== null} class:drag={meeting} bind:this={spot} onpointerdown={down} onpointermove={drag} onpointerup={up}>
  <Pill style={look.style} state={draw} levels={draw.state === "recording" ? meetWave : wave} secs={draw.state === "recording" ? meetSecs : secs} {now} {wt} gone={cur === null} lines={card?.lines ?? []} more={card?.more ?? false} below={look.place === "top" || look.place === "top-right"} onact={act} />
</div>
<!-- The state's words, once, for VoiceOver: nothing else of the pill is a live region, so the clock and the countdowns are never read. -->
<span class="sr-only" role="status">{words(cur, cur?.state === "listening" ? spoken(cur.key) : "")}</span>

<style>
  /* A press to drag the pill must not select its words. */
  .spot { -webkit-user-select: none; user-select: none; }
  .drag :global(.hud) { cursor: grab; }
  .spot { position: fixed; z-index: var(--z-hud); display: flex;
    opacity: 0; visibility: hidden; translate: 0 8px;
    transition: opacity var(--dur-fast) var(--ease-in), translate var(--dur-fast) var(--ease-in), visibility 0s var(--dur-fast); }
  .spot.on { opacity: 1; visibility: visible; translate: 0 0; transition: opacity var(--dur) var(--ease-out), translate var(--dur) var(--ease-out); }
  /* 8px is the window's margin (MARGIN in src-tauri/src/pill.rs): Rust places the window so the gaps to the screen hold. */
  .bottom, .bottom-right { bottom: 8px; }
  .top, .top-right { top: 8px; }
  .top, .top-right { translate: 0 -8px; }
  .bottom, .top { left: 0; right: 0; justify-content: center; }
  .bottom-right, .top-right { right: 8px; }
</style>
