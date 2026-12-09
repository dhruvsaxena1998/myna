// Shortcuts are stored as accelerators like "Alt+Space" or "Ctrl+Shift+KeyD": the form the global
// shortcut and the menubar menu both read. These turn them into keycaps and back from a key press.
// "Fn" is fn, which the backend watches for and tells the recorder about ("voice-fn"). A modifier-only key may name a
// side: "LAlt" is left Option, "RAlt" right Option (#505).

const MODS: Record<string, string> = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘", Fn: "fn" };
const WORDS: Record<string, string> = { Ctrl: "Control", Alt: "Option", Shift: "Shift", Super: "Command", Fn: "fn" };
const SIDES: Record<string, string> = { L: "Left", R: "Right" };

/** "LAlt" → ["Left", "Alt"]; "Alt" → [null, "Alt"]. */
export const sided = (k: string): [string | null, string] => (/^[LR](Ctrl|Alt|Super|Shift)$/.test(k) ? [SIDES[k[0]], k.slice(1)] : [null, k]);
const PUNCT: Record<string, string> = {
  Comma: ",", Period: ".", Slash: "/", Semicolon: ";", Quote: "'", BracketLeft: "[", BracketRight: "]",
  Backslash: "\\", Minus: "-", Equal: "=", Backquote: "`", Enter: "Return", ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→",
};

// Keys that don't type, named as on the keycap; not in PUNCT, which marks keys that type.
const NAMES: Record<string, string> = { PageUp: "Page Up", PageDown: "Page Down" };

/** "Ctrl+Shift+KeyD" → ["⌃", "⇧", "D"]. */
export const keycaps = (accel: string) =>
  accel.split("+").map((k) => MODS[sided(k)[1]] ?? PUNCT[k] ?? NAMES[k] ?? k.replace(/^(Key|Digit)/, ""));

/** Words for screen readers: "Control Shift D", "Control Left Option". */
export const spoken = (accel: string) =>
  accel.split("+").map((k) => { const [side, m] = sided(k); return [side, WORDS[m] ?? keycaps(k)[0]].filter(Boolean).join(" "); }).join(" ");

/** Whether `accel` is modifiers alone, fn included. */
export const modsOnly = (accel: string) => accel.split("+").every((k) => sided(k)[1] in MODS);

/**
 * The accelerator for a key press, `null` while only modifiers are down (wait for the rest),
 * or an error when the key would stop typing its character everywhere.
 */
export function fromKey(e: KeyboardEvent): string | null | { error: string } {
  if (["Shift", "Control", "Alt", "Meta", "Fn"].includes(e.key)) return null;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
  // Shift alone still types: ⇧A is just "A".
  const types = /^(Key|Digit)|^(Space|Tab|Backspace)$/.test(e.code) || e.code in PUNCT;
  if (types && mods.every((m) => m === "Shift")) return { error: "Add ⌘, ⌥ or ⌃, so the key still types normally." };
  return [...mods, e.code].join("+");
}
