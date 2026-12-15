import { invoke } from "@tauri-apps/api/core";

/** `liquid`: Liquid Glass's own switch; null below macOS 26, where there's none.
 *  `experimental`: Experimental features' master switch (travels with the look for now, see look.rs).
 *  `nerds`: Stats for nerds' own switch.
 *  `agents`: Agents' own switch (Claude Code, Codex as AI providers).
 *  `ailog`: AI log's own switch.
 *  `frost`: Liquid Glass opacity, 0 clear to 100 most frosted. */
export type Look = { theme: "auto" | "light" | "dark"; accent: string; glass: "clear" | "tinted"; liquid: boolean | null; experimental: boolean; nerds: boolean; agents: boolean; ailog: boolean; frost: number };
export const DEFAULT_LOOK: Look = { theme: "auto", accent: "blue", glass: "clear", liquid: null, experimental: false, nerds: false, agents: false, ailog: false, frost: 50 };

/** Liquid Glass shows only while both it and experimental features are on (look.rs `glass_on`). */
export const glassOn = (l: Look) => l.experimental && l.liquid === true;

/** design/tokens.css restyles everything from these attributes; data-liquid thins the Settings window's fills so the glass shows through. */
export function applyLook(l: Look) {
  const { theme, accent, glass } = l;
  Object.assign(document.documentElement.dataset, { theme, accent, glass });
  document.documentElement.toggleAttribute("data-liquid", glassOn(l));
  document.documentElement.style.setProperty("--frost", String((l.frost ?? 50) / 100)); // ?? covers older fixtures
}

/** Liquid Glass: one sheet of macOS's glass for the whole window in place of its vibrancy; the panels
 *  turn into light frosted fills on it (tokens.css). The backend pins it to the window, so a live resize follows. */
export function syncGlass(l: Look | null) {
  invoke("glass_set", { glass: l && glassOn(l) ? [{ x: 0, y: 0, w: innerWidth, h: innerHeight, radius: 0, shown: true, grow: true }] : [] });
}

/** Applies `next` at once and saves it whole (the backend's "look" event tells the other windows).
 *  Returns what to show if that failed, naming `what` the user changed; then `was` is applied again. */
export async function saveLook(was: Look, next: Look, what: string): Promise<string> {
  applyLook(next);
  try {
    await invoke("look_set", { look: next });
    return "";
  } catch (err) {
    applyLook(was);
    return `Couldn't save ${what}: ${err}`;
  }
}
