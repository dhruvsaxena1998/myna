// What the pill shows, and in which slots: pure, so Node runs it in `pnpm test:unit` (#581). Erasable types only, no Svelte
// import and no value imported from another file (a Node import of a relative `.ts` needs its ending). It reads no clock:
// the page turns the times into seconds.
export type Style = "capsule" | "wave";
export type Place = "bottom" | "top" | "bottom-right" | "top-right";
/** `live_text`: the card of the last lines shows while you talk (#579); a look that comes without it reads as on. */
export type Look = { style: Style; place: Place; live_text?: boolean };

/** A meeting's window video (window_video.rs); none when nothing is said of it. `pick`: no window is picked yet. */
export type Video = { state: "pick" | "recording" | "paused" | "denied" } | { state: "failed"; error: string };

export type Shown =
  /** `left`: seconds until a dictation from the menu bar stops by itself, once 30 or fewer are left of its `limit`; else null.
   *  `id`: the dictation's, which the lines event carries (#579); the Settings preview has none. */
  | { state: "listening"; hold: boolean; key: string; limit?: number; left: number | null; id?: number }
  | { state: "writing" | "cleaning" | "added" }
  /** Added as the rules left it: `reason` says why the cleanup didn't count. */
  | { state: "fallback"; reason: string }
  | { state: "error"; title: string; hint: string }
  /** The thumbs question after a dictation; `reason` is the fallback's, when it follows Added without cleanup. */
  | { state: "ask"; rated: "up" | "down" | null; reason?: string }
  /** A meeting records. `mini`: hidden down to the glyph. `muted`: the add-on mirrors the call's mute. `stopAsk`: Stop? shows. `video`: how its window video goes. */
  | { state: "recording"; words?: string; mini?: boolean; paused?: boolean; muted?: boolean; stopAsk?: boolean; video?: Video | null }
  /** A finished meeting: being written up (`progress` 0 to 1), saved, or failed with `reason` (`pick`: its pick can't be read). */
  | { state: "notes"; progress: number }
  | { state: "notes-saved" }
  | { state: "notes-failed"; reason: string; pick?: boolean }
  /** A call app holds the mic: the offer to record it. */
  | { state: "detected"; title: string; label: string; saved?: boolean; fresh?: boolean }
  /** The recorded call's app left: the stop comes at `at` (unix ms) unless the user keeps recording. */
  | { state: "ending"; at: number }
  /** The app whose call ended is in a call again: nothing is recorded until the user says which meeting it is; the stop comes at `at`. */
  | { state: "back"; at: number }
  /** A meeting just stopped: Local or the saved Endpoint `name`, else the default at `at` (unix ms). */
  | { state: "stt-ask"; at: number; name: string | null; default: "local" | "endpoint"; off: boolean | null; skip: boolean };

export const STYLES: [Style, string][] = [["capsule", "Capsule"], ["wave", "Waveform"]];
export const PLACES: [Place, string][] = [["bottom", "Bottom centre"], ["top", "Top centre"], ["bottom-right", "Bottom right"], ["top-right", "Top right"]];
/** Bars in the waveform; the pill window keeps this many recent levels. Enough to fill the widest row (480 points, 4.5 a bar);
 *  a narrower row shows the newest ones. */
export const WAVE = 96;

/** A look's style as drawn: Capsule for anything but `wave` (an older build stored `orb` and `card`). */
export const style = (value: unknown): Style => (value === "wave" ? "wave" : "capsule");

type Input = {
  dictation: Shown | null; // the dictation state while it shows, else null
  ask: { rated: "up" | "down" | null } | null;
  meeting: { started: number; words: string; muted: boolean } | null;
  call: { state: "offer" | "fresh"; title: string; label: string; saved?: boolean } | { state: "ending" | "back"; at: number } | null;
  choice: { at: number; name: string | null; default: "local" | "endpoint"; off: boolean | null; skip: boolean } | null;
  notes: { state: "transcribing" | "done" | "failed"; progress: number; error: string | null; unread_pick?: boolean } | null;
  showPill: boolean;
  mini: boolean;
  paused: boolean;
  stopAsk: boolean;
  video?: Video | null;
};

/** The state to draw. A dictation state or the Ask wins over every meeting state; then, in this order: the call
 *  ending, the recording, the offer, the question, the notes. */
export function shown(input: Record<string, unknown>): Shown | null {
  const { dictation, ask, meeting, call, choice, notes, showPill, mini, paused, stopAsk, video } = input as Input;
  if (ask) return { state: "ask", rated: ask.rated, ...(dictation?.state === "fallback" ? { reason: dictation.reason } : {}) };
  if (dictation) return dictation;
  if (meeting && call && (call.state === "ending" || call.state === "back")) return { state: call.state, at: call.at };
  if (meeting && call?.state === "fresh") return { state: "detected", title: call.title, label: call.label, saved: call.saved, fresh: true };
  if (meeting) return showPill ? { state: "recording", words: meeting.words, mini, paused, muted: meeting.muted, stopAsk, ...(video ? { video } : {}) } : null;
  if (call?.state === "offer") return { state: "detected", title: call.title, label: call.label, saved: call.saved }; // a new call wins over the question
  if (choice) return { state: "stt-ask", at: choice.at, name: choice.name, default: choice.default, off: choice.off, skip: choice.skip };
  if (!notes) return null;
  if (notes.state === "transcribing") return { state: "notes", progress: notes.progress };
  if (notes.state === "done") return { state: "notes-saved" };
  return { state: "notes-failed", reason: notes.error ?? "Something went wrong.", pick: !!notes.unread_pick };
}

export type Lead = "bars" | "spin" | "check" | "warn" | "rec" | "still" | "live" | "glyph" | "glyph-still" | "trace";
export type Time = "" | "clock" | "left" | "pct";
/** How the Waveform's trace moves: with the voice, rolling while Myna works, or flat. */
export type Trace = "" | "listen" | "rec" | "paused" | "muted" | "think";
export type Slots = {
  lead: Lead;
  label: string;
  /** The detail's text; "" when `keys` or nothing shows there. */
  sub: string;
  /** The Listening detail with the Shortcut's keycaps: "hold" (Release … to paste) or "tap" (Press … again to paste). */
  keys: "" | "hold" | "tap";
  time: Time;
  /** Which buttons: a key, "" for none. */
  acts: string;
  trace: Trace;
};

// Every state's slots as Capsule draws them; `quiet`: Waveform needs no words there, its trace says it; `waveSub`: what it keeps.
type Row = Slots & { quiet?: boolean; waveSub?: string };
const row = (r: Partial<Row> & Pick<Row, "lead">): Row => ({ label: "", sub: "", keys: "", time: "", acts: "", trace: "", ...r });

/** What the pill says of the video, and in Waveform's narrower detail: only what the user may want to act on. */
function videoNote(v: Video | null | undefined): [string, string] {
  if (v?.state === "pick") return ["Pick a window for video", "Pick window"];
  if (v?.state === "paused") return ["Video paused: window hidden", "No picture"];
  if (v?.state === "denied") return ["Video needs Screen Recording", "No video"];
  return v?.state === "failed" ? [`Video stopped: ${v.error}`, "No video"] : ["", ""];
}

function capsule(s: Shown): Row {
  switch (s.state) {
    case "listening": {
      const last = s.left !== null && s.left !== undefined;
      return row({ lead: "bars", label: "Listening", keys: last ? "" : s.hold ? "hold" : "tap", sub: last ? "Adding in" : "", time: last ? "left" : "clock", quiet: true });
    }
    case "writing": return row({ lead: "spin", label: "Writing…", quiet: true });
    case "cleaning": return row({ lead: "spin", label: "Cleaning up…", quiet: true });
    case "added": return row({ lead: "check", label: "Added", quiet: true });
    case "fallback": return row({ lead: "warn", label: "Added without cleanup", sub: s.reason });
    case "error": return row({ lead: "warn", label: s.title, sub: s.hint });
    case "ask": {
      const acts = s.rated === "up" ? "up" : s.rated === "down" ? "fix" : "rate";
      return s.reason !== undefined ? row({ lead: "warn", label: "Added without cleanup", sub: s.reason, acts }) : row({ lead: "check", label: "Added", acts });
    }
    case "detected": return row({ lead: "live", label: s.title, sub: s.saved ? `${s.label} · last recording saved` : s.label, acts: s.fresh ? "fresh" : "call" });
    case "recording": {
      if (s.mini) return row({ lead: s.paused ? "glyph-still" : "glyph", quiet: true });
      const picks = s.video && s.video.state !== "denied" && s.video.state !== "failed";
      const acts = (s.paused ? "paused" : "rec") + (picks ? "-video" : "") + (s.stopAsk ? "-stop" : "");
      if (s.paused) return row({ lead: "still", label: "Paused", time: "clock", acts, quiet: true });
      // Muted shows as "Muted" in Waveform and as the mic words in Capsule; Paused wins over muted (#517 Q22).
      // The video's note takes the mic words' place, but never hides that the user is muted.
      const [note, short] = videoNote(s.video);
      const sub = [note && !s.muted ? "" : s.words, note].filter(Boolean).join(" · ");
      const waveSub = s.muted ? "Muted" : short;
      return row({ lead: "rec", label: "Recording", sub, time: "clock", acts, quiet: true, ...(waveSub ? { waveSub } : {}) });
    }
    case "ending": return row({ lead: "rec", label: "Call ended", sub: "Stopping in", time: "left", acts: "ending" });
    case "back": return row({ lead: "rec", label: "Back in a call", sub: "Not recording. Ending in", time: "left", acts: "back" });
    case "stt-ask": return row({ lead: "live", label: "Transcribe", time: "left", acts: `stt-${s.name === null ? "now" : s.default === "local" ? "local" : "endpoint"}${s.skip ? "-skip" : ""}` });
    case "notes": return row({ lead: "spin", label: "Writing up notes", time: "pct" });
    case "notes-saved": return row({ lead: "check", label: "Notes saved", acts: "open" });
    case "notes-failed": return row({ lead: "warn", label: "Couldn’t write up notes", sub: s.reason, acts: s.pick ? "open" : "retry" });
  }
}

/** The key of each slot in `style`, and the trace's mode. Waveform's states about the voice show the badge and the trace
 *  in place of the indicator, with no label and no detail (but "Muted", and the last 30 s's time). */
export function slots(state: Shown, style: Style): Slots {
  const { quiet, waveSub, ...r } = capsule(state);
  if (style !== "wave" || !quiet) return r;
  const muted = state.state === "recording" && !state.paused && !state.mini && !!state.muted;
  const trace: Trace = muted ? "muted" : r.lead === "bars" ? "listen" : r.lead === "rec" ? "rec" : r.lead === "still" ? "paused" : r.lead === "spin" ? "think" : "";
  if (!trace) return r;
  return { ...r, lead: "trace", trace, label: trace === "think" ? r.label : "", sub: waveSub ?? "", keys: "" };
}

/** What the status element says: the label and the detail, the same in both styles, with no clock and no countdown. `keys`:
 *  the Shortcut as it is said ("Option Space"), which the page gets from `spoken()`. */
export function words(state: Shown | null, keys = ""): string {
  if (!state) return "";
  if (state.state === "recording" && state.mini) return state.paused ? "Recording paused" : "Recording";
  const r = capsule(state);
  const sub = state.state === "listening" ? (r.keys === "hold" ? `Release ${keys} to paste` : r.keys === "tap" ? `Press ${keys} again to paste` : "") : state.state === "ending" || state.state === "back" ? "" : r.sub;
  return [r.label, sub].filter(Boolean).join(" ");
}
