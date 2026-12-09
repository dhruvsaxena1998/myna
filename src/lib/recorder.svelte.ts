// The keycap recorder's behaviour, shared by Listen, Meeting notes and setup: one recorder at a time, the old shortcuts
// paused while it listens (so they reach the page), Esc cancels, and leaving the window ends it. A pick is saved
// and the backend says if the key is taken; the old key stays until the save works. The button itself is ShortcutButton.svelte.
// As Hex records a hotkey (#505): modifiers held and all let go are the pick, every modifier held since it opened, each
// with the side of the key pressed (Q43).
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { onMount, tick } from "svelte";
import { fromKey, sided } from "./shortcut";

export const PRESS = "Press the key or keys you want to use. Esc cancels.";

/** The stored order of a modifier-only key's names. */
const ORDER = ["Fn", "Ctrl", "Alt", "Super", "Shift"];

type Options<W extends string> = {
  /** Saves the pick; resolves when it's done (or has said why not). */
  save: (which: W, key: string) => Promise<unknown>;
  /** fn alone is a voice typing key, but can't be a global shortcut. */
  fn: boolean;
  /** Modifiers held alone are a voice typing key; meeting notes refuses them. */
  mods: boolean;
};

/** A modifier key's side, from the key pressed: "AltRight" → "RAlt". */
const SIDED: Record<string, string> = {
  ControlLeft: "LCtrl", ControlRight: "RCtrl", AltLeft: "LAlt", AltRight: "RAlt",
  MetaLeft: "LSuper", MetaRight: "RSuper", ShiftLeft: "LShift", ShiftRight: "RShift",
};

const held = (e: KeyboardEvent) => [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.metaKey && "Super", e.shiftKey && "Shift"].filter((m): m is string => !!m);

export class Recorder<W extends string> {
  recording = $state<W | null>(null);
  /** The recorder's own errors; the page writes its save errors here too, so one line shows either. */
  error = $state("");
  #o: Options<W>;
  /** Every modifier held since the recorder opened or a key was pressed: its kind, and its name with the side first
   * pressed, or none when the page never saw its key go down (held before the recorder opened). */
  #seen = new Map<string, string>();
  /** Modifiers down now, from the last key event, and fn from the backend. */
  #down: string[] = [];
  #fn = false;

  constructor(o: Options<W>) {
    this.#o = o;
    // The browser never sees fn; the backend says when it goes down (true) and up (false).
    onMount(() => {
      const off = listen<boolean>("voice-fn", ({ payload }) => {
        if (!this.recording) return;
        this.#fn = payload !== false;
        if (this.#fn) this.#seen.set("Fn", "Fn");
        else this.#released();
      });
      return () => void off.then((f) => f());
    });
  }

  #focus = (which: W | null) => void tick().then(() => document.getElementById(`rec-${which}`)?.focus());

  async record(which: W | null) {
    if (this.recording === which) return;
    const was = this.recording;
    this.recording = which;
    this.error = "";
    this.#seen.clear();
    this.#down = [];
    this.#fn = false;
    await tick();
    document.getElementById(`rec-${which ?? was}`)?.focus();
    // While recording, the old shortcuts must reach this page instead of firing.
    if ((was === null) !== (which === null)) await invoke("voice_pause", { paused: which !== null }).catch((err) => (this.error = String(err)));
  }

  onkeydown = (e: KeyboardEvent) => {
    if (!this.recording) return;
    e.preventDefault();
    if (e.key === "Escape") return void this.record(null);
    this.#down = held(e);
    const key = fromKey(e);
    if (key === null) {
      const side = SIDED[e.code];
      if (side && !this.#seen.has(sided(side)[1])) this.#seen.set(sided(side)[1], side);
      return void this.#down.forEach((m) => this.#seen.has(m) || this.#seen.set(m, m));
    }
    this.#seen.clear();
    if (typeof key === "object") return void (this.error = key.error);
    this.#pick(this.#fn ? `Fn+${key}` : key);
  };

  onkeyup = (e: KeyboardEvent) => {
    if (!this.recording) return;
    this.#down = held(e);
    this.#released();
  };

  /** Everything let go: the modifiers seen are the pick. */
  #released() {
    if (this.#down.length || this.#fn || !this.#seen.size) return;
    const key = ORDER.filter((m) => this.#seen.has(m)).map((m) => this.#seen.get(m)!);
    this.#seen.clear();
    // Meeting notes: one of ⌃ ⌥ ⌘ ⇧ alone may be the start of a combination, so it keeps listening (Q18).
    if (!this.#o.mods && key.length === 1 && key[0] !== "Fn") return;
    this.#pick(key.join("+"));
  }

  #pick(key: string) {
    const which = this.recording!;
    this.recording = null;
    const alone = key.split("+").every((k) => ORDER.includes(sided(k)[1]));
    const no = key === "Fn" ? !this.#o.fn && "fn alone can’t start meeting notes. Add another key with it."
      : alone && !this.#o.mods && "Modifiers alone can’t start meeting notes. Add another key with them.";
    if (no) {
      this.error = no;
      invoke("voice_pause", { paused: false }).catch(() => {}); // a failure shows at the next pick
      return this.#focus(which);
    }
    this.error = "";
    this.#o.save(which, key).then(() => this.#focus(which));
  }
}
