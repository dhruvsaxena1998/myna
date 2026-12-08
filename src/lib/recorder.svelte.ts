// The keycap recorder's behaviour, shared by Listen and Meeting notes: one recorder at a time, the old shortcuts
// paused while it listens (so they reach the page), Esc cancels, and leaving the window ends it. A pick is saved
// and the backend says if the key is taken; the old key stays until the save works. The button itself is ShortcutButton.svelte.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { onMount, tick } from "svelte";
import { fromKey } from "./shortcut";

export const PRESS = "Press the key or keys you want to use. Esc cancels.";

type Options<W extends string> = {
  /** Saves the pick; resolves when it's done (or has said why not). */
  save: (which: W, key: string) => Promise<unknown>;
  /** fn alone is a voice typing key, but can't be a global shortcut. */
  fn: boolean;
  /** Two or more modifiers held alone are a voice typing key; meeting notes refuses them. */
  mods: boolean;
};

export class Recorder<W extends string> {
  recording = $state<W | null>(null);
  /** The recorder's own errors; the page writes its save errors here too, so one line shows either. */
  error = $state("");
  #o: Options<W>;
  /** The largest set of modifiers held since the first went down, in the stored order. */
  #most: string[] = [];

  constructor(o: Options<W>) {
    this.#o = o;
    // The browser never sees fn; the backend tells us when it's let go while recording.
    onMount(() => {
      const off = listen("voice-fn", () => this.recording && this.#pick("Fn"));
      return () => void off.then((f) => f());
    });
  }

  #focus = (which: W | null) => void tick().then(() => document.getElementById(`rec-${which}`)?.focus());

  async record(which: W | null) {
    if (this.recording === which) return;
    const was = this.recording;
    this.recording = which;
    this.error = "";
    this.#most = [];
    await tick();
    document.getElementById(`rec-${which ?? was}`)?.focus();
    // While recording, the old shortcuts must reach this page instead of firing.
    if ((was === null) !== (which === null)) await invoke("voice_pause", { paused: which !== null }).catch((err) => (this.error = String(err)));
  }

  onkeydown = (e: KeyboardEvent) => {
    if (!this.recording) return;
    e.preventDefault();
    if (e.key === "Escape") return void this.record(null);
    const key = fromKey(e);
    if (key === null) {
      const held = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.metaKey && "Super", e.shiftKey && "Shift"].filter((m): m is string => !!m);
      if (held.length > this.#most.length) this.#most = held;
      return;
    }
    this.#most = [];
    if (typeof key === "object") return void (this.error = key.error);
    this.#pick(key);
  };

  /** The last modifier let go: two or more held alone are the pick; one alone isn't a key. */
  onkeyup = (e: KeyboardEvent) => {
    if (!this.recording || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    const most = this.#most;
    this.#most = [];
    if (most.length > 1) this.#pick(most.join("+"));
    else if (most.length === 1 && this.#o.mods) this.error = "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key.";
  };

  #pick(key: string) {
    const which = this.recording!;
    this.recording = null;
    const no = key === "Fn" ? !this.#o.fn && "fn alone can’t start meeting notes. Add another key with it."
      : key.split("+").every((k) => ["Ctrl", "Alt", "Super", "Shift"].includes(k)) && !this.#o.mods && "Modifiers alone can’t start meeting notes. Add another key with them.";
    if (no) {
      this.error = no;
      invoke("voice_pause", { paused: false }).catch(() => {});
      return this.#focus(which);
    }
    this.#o.save(which, key).then(() => this.#focus(which));
  }
}
