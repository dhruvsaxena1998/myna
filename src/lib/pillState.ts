// STUB (tests first, #517): the build fills this in. Types are erasable and nothing imports Svelte, so Node runs it.
export type Style = "capsule" | "wave";
export type Place = "bottom" | "top" | "bottom-right" | "top-right";
export type Look = { style: Style; place: Place };
export type Shown = { state: string; [field: string]: unknown };

export const STYLES: [Style, string][] = [["capsule", "Capsule"], ["wave", "Waveform"]];
export const PLACES: [Place, string][] = [["bottom", "Bottom centre"], ["top", "Top centre"], ["bottom-right", "Bottom right"], ["top-right", "Top right"]];
export const WAVE = 48;

export const style = (_value: unknown): Style => {
  throw new Error("not built");
};
export const shown = (_input: Record<string, unknown>): Shown | null => {
  throw new Error("not built");
};
export const slots = (_state: Shown, _style: Style): unknown => {
  throw new Error("not built");
};
export const words = (_state: Shown | null): string => {
  throw new Error("not built");
};
