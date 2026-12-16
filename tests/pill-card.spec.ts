import { expect, test } from "./coverage";
import type { Locator, Page } from "@playwright/test";
import { emit, frames, lastFrame, load, norm, openPill, PLACES, readSlot, settle, STYLES, type StyleName } from "./pill-fixture";

// #579 slice 4: the live card. The pill window is 496 x 186 points with an 8-point margin; the page runs in a viewport of that size.
test.beforeEach(({ page }) => page.setViewportSize({ width: 496, height: 186 }));

type Fire = () => Promise<unknown>;
type Open = NonNullable<Parameters<typeof openPill>[1]>;
const DICT = (o: object = {}) => ({ state: "listening", hold: true, key: "Alt+Space", limit: 300, id: 7, ...o });
const THREE = ["First thing I said.", "Then the second thing.", "And the newest line."];
const words = (n: number) => Array.from({ length: n }, (_, i) => `w${String(i + 1).padStart(2, "0")}`).join(" ");
const LONG = words(60); // more than four rows at 368 points
const lines = (page: Page, ls: string[], more = false, id = 7) => emit(page, "dictation-lines", { id, lines: ls, more });
const tick = (page: Page) => page.waitForTimeout(150);
/** The pill page in `o`, with the dictation `dict` playing and settled. */
async function listening(page: Page, o: Open & { dict?: object } = {}) {
  await openPill(page, o);
  await emit(page, "dictation", DICT(o.dict));
  await settle(page);
}
const hud = (page: Page) => page.locator(".spot .hud");
const cardLines = (page: Page) => page.locator(".spot .hud .card p");
const dots = (page: Page) => page.locator(".spot .hud .card .dots i");
const rect = async (loc: Locator) => (await loc.boundingBox())!;
const size = async (page: Page) => {
  const b = await rect(hud(page));
  return { w: b.width, h: b.height };
};
type Box = { x: number; y: number; width: number; height: number };
const inside = (inner: Box, outer: Box, tol = 1) => inner.x >= outer.x - tol && inner.y >= outer.y - tol && inner.x + inner.width <= outer.x + outer.width + tol && inner.y + inner.height <= outer.y + outer.height + tol;
/** The box of `needle` inside the text of a line (its first occurrence, or its last). */
const wordBox = (line: Locator, needle: string, last = false) =>
  line.evaluate(
    (p, [needle, last]) => {
      const node = p.querySelector("span")!.firstChild as Text;
      const i = last ? node.data.lastIndexOf(needle as string) : node.data.indexOf(needle as string);
      const range = document.createRange();
      range.setStart(node, i);
      range.setEnd(node, i + (needle as string).length);
      const b = range.getBoundingClientRect();
      return { x: b.left, y: b.top, width: b.width, height: b.height };
    },
    [needle, last] as const,
  );
const texts = (page: Page) => cardLines(page).evaluateAll((ps) => ps.map((p) => (p.querySelector("span")!.firstChild as Text).data));

// AC1
test("the card shows one, two and three lines and the row is as wide as the card", async ({ page, context }) => {
  for (const style of STYLES) {
    const p = style === "capsule" ? page : await context.newPage();
    await p.setViewportSize({ width: 496, height: 186 });
    await listening(p, { style });
    const before = await rect(p.locator(".spot.on .hud"));
    const timeBefore = await rect(p.locator('.spot.on .hud [data-slot="time"]'));
    const gap = before.x + before.width - (timeBefore.x + timeBefore.width);
    for (let n = 1; n <= 3; n++) {
      await lines(p, THREE.slice(0, n));
      await expect(cardLines(p), `${style} ${n}`).toHaveCount(n);
      expect(await texts(p)).toEqual(THREE.slice(0, n));
      await settle(p);
      const h = await rect(p.locator(".spot.on .hud"));
      const strip = await rect(p.locator(".spot.on .hud .strip"));
      expect(Math.abs(h.width - 400), `${style} ${n} width`).toBeLessThanOrEqual(1);
      expect(Math.abs(strip.width - h.width), `${style} ${n} row width`).toBeLessThanOrEqual(1);
      const lastLine = await rect(cardLines(p).last());
      expect(lastLine.y + lastLine.height, "the card is above the row").toBeLessThanOrEqual(strip.y + 1);
      const time = await rect(p.locator('.spot.on .hud [data-slot="time"]'));
      expect(Math.abs(h.x + h.width - (time.x + time.width) - gap), `${style} ${n} time distance`).toBeLessThanOrEqual(1);
      if (style === "wave") {
        const badge = await rect(p.locator('.spot.on .hud [data-slot="indicator"]'));
        const grow = await rect(p.locator(".spot.on .hud .grow"));
        expect(grow.x, "the trace starts at the badge").toBeGreaterThanOrEqual(badge.x + badge.width - 1);
        expect(grow.x - (badge.x + badge.width), "no gap before the trace").toBeLessThanOrEqual(24);
        expect(grow.x + grow.width, "the trace ends at the time").toBeLessThanOrEqual(time.x + 1);
        expect(time.x - (grow.x + grow.width), "no gap after the trace").toBeLessThanOrEqual(24);
      }
    }
  }
});

// AC2
test("at a top Position the card is below the row, and the pill keeps its edge", async ({ page, context }) => {
  let n = 0;
  for (const style of STYLES) {
    for (const place of PLACES) {
      const p = n++ === 0 ? page : await context.newPage();
      await p.setViewportSize({ width: 496, height: 186 });
      await listening(p, { style, place });
      const before = await rect(p.locator(".spot.on .hud"));
      await lines(p, THREE);
      await expect(cardLines(p), `${style} ${place}`).toHaveCount(3);
      await settle(p);
      const h = await rect(p.locator(".spot.on .hud"));
      const strip = await rect(p.locator(".spot.on .hud .strip"));
      const top = await rect(cardLines(p).first());
      const bottom = await rect(cardLines(p).last());
      if (place.startsWith("top")) {
        expect(top.y, `${style} ${place}: below the row`).toBeGreaterThanOrEqual(strip.y + strip.height - 1);
        expect(Math.abs(h.y - 8), `${style} ${place}: 8 points from the top`).toBeLessThanOrEqual(1);
      } else expect(bottom.y + bottom.height, `${style} ${place}: above the row`).toBeLessThanOrEqual(strip.y + 1);
      if (place.endsWith("right")) {
        expect(Math.abs(h.x + h.width - (before.x + before.width)), `${style} ${place}: right edge`).toBeLessThanOrEqual(1);
        expect(Math.abs(h.x + h.width - 488)).toBeLessThanOrEqual(1);
      } else expect(Math.abs(h.x + h.width / 2 - 248), `${style} ${place}: centre`).toBeLessThanOrEqual(1);
    }
  }
});

// AC3, Must never happen 6
test("three lines of two rows each stay inside the window at each Position", async ({ page, context }) => {
  const long = [LONG, LONG, LONG];
  const window_ = { x: 8, y: 8, width: 480, height: 170 };
  let n = 0;
  for (const place of PLACES) {
    const p = n++ === 0 ? page : await context.newPage();
    await p.setViewportSize({ width: 496, height: 186 });
    await listening(p, { style: "wave", place });
    await lines(p, long, true);
    await expect(cardLines(p)).toHaveCount(3);
    await settle(p);
    const h = await rect(p.locator(".spot.on .hud"));
    expect(Math.abs(h.height - 170), `${place} height`).toBeLessThanOrEqual(1);
    expect(inside(h, window_, 0.5), `${place}: the pill is inside the window`).toBe(true);
    for (let i = 0; i < 3; i++) expect(inside(await rect(cardLines(p).nth(i)), h), `${place}: line ${i}`).toBe(true);
    await expect(dots(p)).toHaveCount(3);
    for (let i = 0; i < 3; i++) expect(inside(await rect(dots(p).nth(i)), h), `${place}: dot ${i}`).toBe(true);
  }
  // Capsule, a menu dictation with the longest Shortcut: the row is wider than the card.
  const c = await context.newPage();
  await c.setViewportSize({ width: 496, height: 186 });
  await listening(c, { style: "capsule", dict: { hold: false, key: "LCtrl+RAlt+LShift+Space" } });
  await lines(c, long, true);
  await expect(cardLines(c)).toHaveCount(3);
  await settle(c);
  const h = await rect(c.locator(".spot.on .hud"));
  expect(h.width).toBeGreaterThan(400);
  expect(h.width).toBeLessThanOrEqual(480);
  const block = await rect(c.locator(".spot.on .hud .card"));
  expect(Math.abs(block.width - 400)).toBeLessThanOrEqual(1);
  expect(Math.abs(block.x + block.width / 2 - (h.x + h.width / 2))).toBeLessThanOrEqual(1);
});

// AC4
test("the newest line is bright, older lines are dim, and the dots end the last line while more is coming", async ({ page }) => {
  await listening(page);
  await lines(page, THREE, true);
  await expect(cardLines(page)).toHaveCount(3);
  const colours = await cardLines(page).evaluateAll((ps) => ps.map((p) => getComputedStyle(p).color));
  expect(colours).toEqual(["rgba(245, 245, 247, 0.42)", "rgba(245, 245, 247, 0.42)", "rgb(245, 245, 247)"]);
  await expect(dots(page)).toHaveCount(3);
  const last = await rect(cardLines(page).last());
  for (let i = 0; i < 3; i++) {
    const d = await rect(dots(page).nth(i));
    expect([d.width, d.height]).toEqual([4, 4]);
    expect(inside(d, last), `dot ${i} is in the last line`).toBe(true);
  }
  expect(await page.locator(".spot .hud .card p:not(:last-child) .dots").count()).toBe(0);
  await lines(page, THREE, false);
  await expect(dots(page)).toHaveCount(0);
  await expect(cardLines(page)).toHaveCount(3);
});

// AC5, Must never happen 6
test("a line longer than two rows shows its last two rows", async ({ page }) => {
  await listening(page);
  await lines(page, [LONG], true);
  await expect(cardLines(page)).toHaveCount(1);
  const line = cardLines(page).first();
  let box = await rect(line);
  expect(Math.abs(box.height - 36)).toBeLessThanOrEqual(0.5);
  expect(inside(await wordBox(line, "w60", true), box), "the last word").toBe(true);
  for (let i = 0; i < 3; i++) expect(inside(await rect(dots(page).nth(i)), box), `dot ${i}`).toBe(true);
  expect(inside(await wordBox(line, "w01"), box, 0.5), "the first word is cut").toBe(false);
  expect(await line.textContent()).not.toContain("…");
  const word = `X${"a".repeat(198)}Z`;
  await lines(page, [word], true);
  await expect.poll(async () => (await texts(page))[0]).toBe(word);
  box = await rect(line);
  expect(Math.abs(box.height - 36)).toBeLessThanOrEqual(0.5);
  expect(inside(await wordBox(line, "Z"), box), "the last letter").toBe(true);
  for (let i = 0; i < 3; i++) expect(inside(await rect(dots(page).nth(i)), box), `dot ${i}`).toBe(true);
  expect(inside(await wordBox(line, "X"), box, 0.5), "the first letter is cut").toBe(false);
  expect(await line.textContent()).not.toContain("…");
});

// AC6, Must never happen 1
test("a lines event with another id, outside Listening or with no line draws nothing", async ({ page }) => {
  await listening(page);
  const same = async (why: string, event: Fire) => {
    const before = await size(page);
    await event();
    await tick(page);
    expect(await page.locator(".spot .hud .card").count(), why).toBe(0);
    const after = await size(page);
    expect([Math.round(after.w), Math.round(after.h)], why).toEqual([Math.round(before.w), Math.round(before.h)]);
  };
  await same("id 8 during dictation 7", () => lines(page, THREE, false, 8));
  await same("no line, more", () => lines(page, [], true, 7));
  await emit(page, "dictation", { state: "writing" });
  await same("Writing", () => lines(page, THREE));
  await emit(page, "dictation", { state: "added" });
  await same("Added", () => lines(page, THREE));
  await emit(page, "dictation", { state: "idle" });
  await same("idle", () => lines(page, THREE));
  await emit(page, "meeting", { started: Date.now() - 5000, mic: null, words: "Mic live" });
  await same("a meeting's Recording pill", () => lines(page, THREE));
  // Not vacuous: the same event with the right id, during Listening, draws the card.
  await emit(page, "dictation", DICT());
  await lines(page, THREE);
  await expect(cardLines(page)).toHaveCount(3);
});

// AC7
test("the card closes when the pill leaves Listening, and a new dictation starts with none", async ({ page }) => {
  for (const style of STYLES as StyleName[]) {
    await listening(page, { style });
    for (const next of [{ state: "writing" }, { state: "error", title: "Needs the Microphone", hint: "Allow it" }, { state: "idle" }]) {
      await emit(page, "dictation", DICT());
      await lines(page, THREE);
      await expect(cardLines(page), `${style}`).toHaveCount(3);
      await emit(page, "dictation", next);
      await expect(page.locator(".spot .hud .card"), `${style} ${next.state}`).toHaveCount(0);
      const h = await rect(hud(page));
      const strip = await rect(page.locator(".spot .hud .strip"));
      expect(Math.abs(h.height - strip.height), `${style} ${next.state}: the height of the row`).toBeLessThanOrEqual(1);
      expect(Math.abs(h.height - (style === "wave" ? 44 : 40))).toBeLessThanOrEqual(1);
    }
    await emit(page, "dictation", DICT({ id: 9 }));
    await tick(page);
    await expect(page.locator(".spot .hud .card")).toHaveCount(0);
    await lines(page, ["Only this one."], false, 9);
    await expect.poll(() => texts(page)).toEqual(["Only this one."]);
  }
});

// AC8
test("the card opens, grows and closes within one frame", async ({ page, context }) => {
  const frame = (p: Page, e: string, payload: unknown) =>
    p.evaluate(
      async ([e, payload]) => {
        (window as any).__emit(e, payload);
        await new Promise((r) => requestAnimationFrame(() => r(null)));
        const b = document.querySelector(".spot .hud")!.getBoundingClientRect();
        return { w: b.width, h: b.height };
      },
      [e, payload] as const,
    );
  const near = (a: { w: number; h: number }, b: { w: number; h: number }, why: string) => {
    expect(Math.abs(a.w - b.w), `${why} width`).toBeLessThanOrEqual(0.5);
    expect(Math.abs(a.h - b.h), `${why} height`).toBeLessThanOrEqual(0.5);
  };
  let n = 0;
  for (const motion of ["reduce", "no-preference"] as const) {
    const p = n++ === 0 ? page : await context.newPage();
    await p.setViewportSize({ width: 496, height: 186 });
    await listening(p, { motion });
    const row = await size(p);
    let first = await frame(p, "dictation-lines", { id: 7, lines: THREE.slice(0, 1), more: false });
    await p.waitForTimeout(300);
    let last = await size(p);
    near(first, last, `${motion} opens`);
    expect(last.w, `${motion}: the card opened`).toBeGreaterThan(row.w);
    expect(Math.abs(last.w - 400)).toBeLessThanOrEqual(1);
    const one = last;
    first = await frame(p, "dictation-lines", { id: 7, lines: THREE, more: false });
    await p.waitForTimeout(300);
    last = await size(p);
    near(first, last, `${motion} grows`);
    expect(last.h, `${motion}: the card grew`).toBeGreaterThan(one.h);
    const three = last;
    first = await frame(p, "dictation", { state: "writing" });
    await p.waitForTimeout(300);
    last = await size(p);
    near(first, last, `${motion} closes`);
    expect(last.h, `${motion}: the card closed`).toBeLessThan(three.h);
  }
});

// AC9
test("Reduce Motion stops the dots, also when it changes while the pill shows", async ({ page }) => {
  await listening(page, { motion: "reduce" });
  await lines(page, THREE, true);
  await expect(dots(page)).toHaveCount(3);
  const names = () => dots(page).evaluateAll((is) => is.map((i) => getComputedStyle(i).animationName));
  const visible = () => dots(page).evaluateAll((is) => is.every((i) => i.getBoundingClientRect().width > 0 && getComputedStyle(i).opacity !== "0" && getComputedStyle(i).visibility === "visible"));
  await expect.poll(names).toEqual(["none", "none", "none"]);
  expect(await visible()).toBe(true);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect.poll(async () => (await names()).every((x) => x !== "none")).toBe(true);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(names).toEqual(["none", "none", "none"]);
  expect(await visible()).toBe(true);
});

// AC10
test("the card is hidden from VoiceOver and the status words stay", async ({ page }) => {
  await listening(page);
  await lines(page, THREE);
  await expect(cardLines(page)).toHaveCount(3);
  expect(await page.locator(".spot .hud .card").evaluate((c) => !!c.closest('[aria-hidden="true"]'))).toBe(true);
  const snap = await page.locator("body").ariaSnapshot();
  for (const w of ["First thing", "second thing", "newest line"]) expect(snap).not.toContain(w);
  expect(norm(await page.getByRole("status").textContent())).toBe("Listening Release Option Space to paste");
});

// AC11, Must never happen 5
test("a dictation pill with a card takes no click", async ({ page, context }) => {
  let n = 0;
  for (const style of STYLES) {
    const p = n++ === 0 ? page : await context.newPage();
    await p.setViewportSize({ width: 496, height: 186 });
    await listening(p, { style });
    await lines(p, THREE);
    await expect(cardLines(p), style).toHaveCount(3);
    await tick(p);
    await expect.poll(async () => (await lastFrame(p)) !== null, { message: "a frame was sent" }).toBe(true);
    const f = (await lastFrame(p))!;
    expect(f.hits, style).toEqual([]);
    expect(f.glass, style).toEqual([]);
  }
});

// AC12, Must never happen 2
test("with the switch off the pill draws no card, and it follows the switch during a dictation", async ({ page, context }) => {
  const off = await context.newPage();
  await off.setViewportSize({ width: 496, height: 186 });
  await listening(off, { more: `pill_look_get: () => ({ style: "capsule", place: "bottom", live_text: false }),` });
  await lines(off, THREE);
  await tick(off);
  await expect(off.locator(".spot .hud .card")).toHaveCount(0);
  await emit(off, "pill-look", { style: "capsule", place: "bottom", live_text: true });
  await expect(cardLines(off), "switched on in the dictation").toHaveCount(3);

  await listening(page); // a look with no live_text field draws the card
  await lines(page, THREE);
  await expect(cardLines(page)).toHaveCount(3);
  await emit(page, "pill-look", { style: "capsule", place: "bottom", live_text: false });
  await expect(page.locator(".spot .hud .card")).toHaveCount(0);
  await emit(page, "pill-look", { style: "capsule", place: "bottom", live_text: true });
  await expect(cardLines(page)).toHaveCount(3);
  expect(await texts(page)).toEqual(THREE);
});

// AC23, Must never happen 2
test("a pill that can't read its look draws no card", async ({ page }) => {
  await listening(page, { more: `pill_look_get: () => { throw "Couldn't read the pill's look: disk full"; },` });
  await expect(page.locator(".spot.bottom")).toHaveCount(1);
  await expect(page.locator(".spot .hud.capsule")).toHaveCount(1);
  await lines(page, THREE);
  await tick(page);
  await expect(page.locator(".spot .hud .card")).toHaveCount(0);
  await emit(page, "pill-look", { style: "capsule", place: "bottom", live_text: true });
  await expect(cardLines(page)).toHaveCount(3);
  expect(await texts(page)).toEqual(THREE);
});

// AC24, Must never happen 5
test("the card shows in the last 30 s and for a dictation during a meeting", async ({ page }) => {
  await listening(page, { dict: { hold: false, limit: 20 } });
  await lines(page, THREE);
  await expect(cardLines(page)).toHaveCount(3);
  expect(await texts(page)).toEqual(THREE);
  expect((await readSlot(page, "detail")).text).toContain("Adding in");

  await load(page);
  await emit(page, "meeting", { started: Date.now() - 5000, mic: null, words: "Mic live" });
  await expect(page.locator(".spot.on .hud")).toBeVisible();
  await emit(page, "dictation", DICT());
  await lines(page, THREE);
  await expect(cardLines(page)).toHaveCount(3);
  expect(await texts(page)).toEqual(THREE);
  await tick(page);
  await expect.poll(async () => (await frames(page)).length > 0).toBe(true);
  expect((await lastFrame(page))!.hits).toEqual([]);
});
