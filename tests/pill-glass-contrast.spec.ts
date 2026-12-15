import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// #506: with Liquid Glass on, every pill state's words and icons must read over a white desktop (AC1-AC9).
// Main words (--hud-fg straight on the pill's fill) are held to 4.5:1, every other word and icon to 3:1, button words
// included (Q5); dots are logged, not held. The pill's fill is the tint floor: 0.63 dark at frost 0, up to 0.9 at 100.
// What this can't see: the native NSGlassEffectView (Clear, DarkAqua) behind the page. It is modelled as letting the
// desktop through unchanged, the worst case; the real glass may darken it a little, never measured here.
async function open(page: Page, frost: number, liquid = true, style = "capsule") {
  await fakeTauri(page, `{ pill_look_get: () => ({ style: "${style}", place: "bottom" }), pill_frame: () => null, look_get: () => (${JSON.stringify({ theme: "auto", accent: "blue", glass: "clear", liquid, experimental: true, frost })}) }`);
  await page.clock.install();
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  await expect(page.locator("html[data-liquid]")).toHaveCount(liquid ? 1 : 0);
}
const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);

// Each pill state, shown from a fresh page.
const STATES: [string, (page: Page, now: number) => Promise<unknown>][] = [
  ["Listening", (p) => emit(p, "dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 })],
  ["Recording", (p, now) => emit(p, "meeting", { started: now - 60_000, mic: null, words: "Mic live" })],
  ["Call detected", (p) => emit(p, "call", { state: "offer", title: "Meeting detected", label: "Call in Chrome" })],
  ["Call ended", async (p, now) => (await emit(p, "meeting", { started: now - 60_000, mic: null, words: "Mic live" }), emit(p, "call", { state: "ending", at: now + 30_000 }))],
  ["Notes saved", (p) => emit(p, "meeting-notes", { id: 1, state: "done", progress: 1, error: null })],
  ["Transcribe", (p, now) => emit(p, "meeting-stt-ask", { id: 1, at: now + 10_000, default: "local", name: "OpenAI", off: true, skip: true })],
  ["Transcribe, provider first", (p, now) => emit(p, "meeting-stt-ask", { id: 1, at: now + 10_000, default: "endpoint", name: "OpenAI", off: true, skip: true })],
  ["Ask", async (p) => (await emit(p, "dictation", { state: "added" }), emit(p, "dictation-ask", 7))],
];

// Contrast of the shown pill's words, icons and dots, composited over a white desktop.
const worst = (page: Page) => page.evaluate(() => {
  const rgba = (c: string) => (c.match(/[\d.]+/g) ?? []).map(Number).concat(1).slice(0, 4);
  const over = (f: number[], b: number[]) => f.slice(0, 3).map((v, i) => v * f[3] + b[i] * (1 - f[3]));
  const lum = (c: number[]) => c.map((v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
  const ratio = (a: number[], b: number[]) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  // Main words get 4.5:1 when no element from the word's own up to the pill has a fill of its own (Q9); a button's or
  // key's words, grey words and icons get 3:1, the floor the CSS HUD clears. Dots are reported, not held: they never
  // stand alone (tokens.css), and the HUD's own red dot is 2.12:1.
  const out: { what: string; ratio: number; need: number; fill: string }[] = [];
  for (const box of document.querySelectorAll<HTMLElement>(".spot.on .hud")) {
    for (const el of [box, ...box.querySelectorAll<HTMLElement>("*")]) {
      if (el.closest(".sr-only") || !el.getClientRects().length) continue;
      const dot = el.matches(".dot"), icon = el.matches("svg");
      const words = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim());
      if (!dot && !icon && !words) continue;
      // The desktop, then every fill from the pill down to this element.
      let back = [255, 255, 255];
      const chain: HTMLElement[] = [];
      for (let e: HTMLElement | null = dot ? el.parentElement : el; e && box.contains(e); e = e.parentElement) chain.unshift(e);
      for (const e of chain) back = over(rgba(getComputedStyle(e).backgroundColor), back);
      const fg = rgba(getComputedStyle(el)[dot ? "backgroundColor" : "color"]);
      const main = !dot && !icon && getComputedStyle(el).color === "rgb(245, 245, 247)" && chain.slice(1).every((e) => rgba(getComputedStyle(e).backgroundColor)[3] === 0);
      const what = dot ? `.${el.className.split(" ")[0]} dot` : icon ? `icon in ${el.parentElement!.getAttribute("aria-label") ?? "pill"}` : el.textContent!.trim().slice(0, 24);
      out.push({ what, ratio: +ratio(over(fg, back), back).toFixed(2), need: dot ? 0 : main ? 4.5 : 3, fill: getComputedStyle(box).backgroundColor });
    }
  }
  return out;
});

// Control: the same states with Liquid Glass off (the CSS HUD the issue says reads), then the glass at clear, default and most frosted.
for (const style of ["capsule", "wave"])
for (const [frost, liquid] of [[50, false], [0, true], [50, true], [100, true]] as const)
  for (const [name, show] of STATES)
    test(`${style}, ${liquid ? `Liquid Glass at frost ${frost}` : "control, Liquid Glass off"}: the ${name} pill reads over a white desktop`, async ({ page }) => {
      await open(page, frost, liquid, style);
      await show(page, await page.evaluate(() => Date.now()));
      await expect(page.locator(".spot.on .hud").first()).toBeVisible();
      const all = await worst(page);
      console.log(`[506] ${liquid ? `frost ${frost}` : "off"} ${name}: ${all.map((r) => `${r.what}=${r.ratio}`).join(", ")} (fill ${all[0]?.fill})`);
      expect(all.length).toBeGreaterThan(0);
      expect(all.filter((r) => r.ratio < r.need)).toEqual([]);
      // AC4, AC8: the fill of every shown pill and ask bar; with Liquid Glass off too, the same flat tint (no blur or shadow).
      const fills = await page.locator(".spot.on .hud").evaluateAll((els) => els.map((e) => getComputedStyle(e).backgroundColor));
      expect(fills.length).toBeGreaterThan(0);
      for (const fill of fills) {
        const [r, g, b, a] = fill.match(/[\d.]+/g)!.map(Number);
        expect([r, g, b]).toEqual([28, 28, 30]);
        expect(a, "one fill whatever the Glass opacity says (Q12)").toBeCloseTo(0.765, 3);
      }
      // AC6: the transcribe question shows both choices and the off-device badge.
      if (name.startsWith("Transcribe"))
        {
          for (const words of ["Local", "OpenAI"]) await expect(page.locator(".spot.on .hud").getByText(words)).toBeVisible();
          await expect(page.locator(".spot.on .hud").getByRole("img", { name: "Sends audio off this Mac" })).toBeVisible();
          expect((await worst(page)).filter((r) => r.what === "icon in Sends audio off this Mac").map((r) => r.need), "the off-device icon is held to 3:1 (Q29)").toEqual([3]);
        }
      // AC57: the dictation key's letters are light with Liquid Glass on or off.
      if (name === "Listening" && style === "capsule") await expect(page.locator(".spot.on .hud kbd").first()).toHaveCSS("color", "rgb(245, 245, 247)");
    });

// #581 AC75: Liquid Glass and Glass opacity don't change the pill: one fill, no backdrop filter, one colour for the keycaps, one slide.
for (const style of ["capsule", "wave"])
  test(`${style}: the pill draws the same with Liquid Glass on or off`, async ({ page }) => {
    const seen: { bg: string; filter: string; keys: string[]; translate: string }[] = [];
    for (const [frost, liquid] of [[50, false], [0, true], [50, true], [100, true]] as const) {
      await open(page, frost, liquid, style);
      const idle = await page.locator(".spot").first().evaluate((el) => getComputedStyle(el).translate); // no pill shows: the slide's start
      await emit(page, "dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 });
      const hud = page.locator(".spot.on .hud");
      await expect(hud).toBeVisible();
      seen.push(await hud.evaluate((h, translate) => ({
        bg: getComputedStyle(h).backgroundColor,
        filter: `${getComputedStyle(h).backdropFilter}|${getComputedStyle(h).getPropertyValue("-webkit-backdrop-filter")}`,
        keys: [...h.querySelectorAll("kbd")].map((k) => getComputedStyle(k).color),
        translate,
      }), idle));
    }
    for (const s of seen) {
      expect(s.bg).toBe("rgba(28, 28, 30, 0.765)");
      expect(s.filter, "no backdrop-filter").not.toMatch(/\(/);
      if (style === "capsule") expect(new Set(s.keys).size, "the keycaps' letters have one colour").toBe(1);
    }
    expect(new Set(seen.map((s) => s.translate)).size, "the slide is the same").toBe(1);
    // A look event that moves Glass opacity from 50 to 0 leaves the fill as it was.
    await open(page, 50, true, style);
    await emit(page, "dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 });
    await expect(page.locator(".spot.on .hud")).toBeVisible();
    await emit(page, "look", { theme: "auto", accent: "blue", glass: "clear", liquid: true, experimental: true, frost: 0 });
    await page.waitForTimeout(200);
    await expect(page.locator(".spot.on .hud")).toHaveCSS("background-color", "rgba(28, 28, 30, 0.765)");
  });
