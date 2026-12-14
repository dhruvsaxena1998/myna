import type { Locator, Page } from "@playwright/test";

/** What the pill page sends Rust in one `pill_frame` call (#517): click rects as [x, y, w, h], and the glass list. */
export type Glass = { x: number; y: number; w: number; h: number; radius: number; shown: boolean };
export type Frame = { hits: number[][]; glass: Glass[] };
type Box = { x: number; y: number; width: number; height: number };

export const frames = (page: Page): Promise<Frame[]> => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "pill_frame").map((c: any) => c[1]));
export const lastFrame = async (page: Page) => (await frames(page)).at(-1);

/** An element's box in the page, or null while it isn't drawn. */
export const box = (loc: Locator): Promise<Box | null> => loc.boundingBox().catch(() => null);

/** The click rect is the box, within `tol` points on every side. */
export const rectIs = (r: number[] | undefined, b: Box | null, tol = 1) =>
  !!r && !!b && Math.abs(r[0] - b.x) <= tol && Math.abs(r[1] - b.y) <= tol && Math.abs(r[2] - b.width) <= tol && Math.abs(r[3] - b.height) <= tol;
/** The click rect holds the whole box, within `tol` points. */
export const rectHolds = (r: number[] | undefined, b: Box | null, tol = 1) =>
  !!r && !!b && r[0] <= b.x + tol && r[1] <= b.y + tol && r[0] + r[2] >= b.x + b.width - tol && r[1] + r[3] >= b.y + b.height - tol;
/** The glass rect is the box, within 0.25 points (a glass rect keeps the box's fractions). */
export const glassIs = (g: Glass | undefined, b: Box | null, tol = 0.25) =>
  !!g && !!b && Math.abs(g.x - b.x) <= tol && Math.abs(g.y - b.y) <= tol && Math.abs(g.w - b.width) <= tol && Math.abs(g.h - b.height) <= tol;

/** The three elements a frame is about: the dictation pill, the thumbs segment and the meeting pill. */
export const dictationPill = (page: Page) => page.locator(".spot").first().locator(".hud");
export const thumbs = (page: Page) => page.locator(".ask");
export const meetingPill = (page: Page) => page.locator(".spot").nth(1).locator(".hud");
