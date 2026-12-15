import { expect, test, type Page } from "./coverage";
import { box, emit, fresh, instrument, lastFrame, openPill, PLACES, rows, settle, STYLES, type StyleName } from "./pill-fixture";
import { rectIs } from "./pill-frame";

// #577 slice 2a: the viewport stands for the pill's window, 496 x 186 points, with an 8-point margin all round.
const W = 496;
const H = 186;
const M = 8;
test.use({ viewport: { width: W, height: H } });

const row = (name: string, o: Parameters<typeof rows>[0] = {}) => rows(o).find((r) => r.name === name)!;
const right = (place: string) => place.endsWith("right");
const top = (place: string) => place.startsWith("top");

// AC4
test("the pill sits 8 points inside the window at each Position", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) {
    for (const place of PLACES) {
      await fresh(page, style, place);
      await row("Listening, hold").play(page);
      await settle(page);
      const b = await box(page);
      const where = `${style} at ${place}`;
      if (top(place)) expect(b.y, `${where}: top edge`).toBeCloseTo(M, 0);
      else expect(H - (b.y + b.height), `${where}: bottom edge`).toBeCloseTo(M, 0);
      if (right(place)) expect(W - (b.x + b.width), `${where}: right edge`).toBeCloseTo(M, 0);
      else expect(Math.abs(b.x + b.width / 2 - W / 2), `${where}: centre`).toBeLessThanOrEqual(1);
    }
  }
});

// AC5
test("every state is inside the window's inner area", async ({ page }) => {
  test.setTimeout(480_000); // 224 pages, one after another
  await openPill(page);
  for (const style of STYLES) {
    for (const place of PLACES) {
      for (const r of rows({ worst: true })) {
        await fresh(page, style, place);
        await r.play(page);
        await settle(page);
        const b = await box(page);
        const where = `${style} at ${place}, row "${r.name}"`;
        expect(b.x, `${where}: left`).toBeGreaterThanOrEqual(M - 0.5);
        expect(b.x + b.width, `${where}: right`).toBeLessThanOrEqual(W - M + 0.5);
        expect(b.y, `${where}: top`).toBeGreaterThanOrEqual(M - 0.5);
        expect(b.y + b.height, `${where}: bottom`).toBeLessThanOrEqual(H - M + 0.5);
      }
    }
  }
});

/** Recording, then Call ended: the box before and after. The default rows: the worst-case Recording is the wider one. */
async function widen(page: Page, style: StyleName, place: string) {
  await fresh(page, style, place);
  await row("Recording").play(page);
  await settle(page);
  const before = await box(page);
  await emit(page, "call", { state: "ending", at: (await page.evaluate(() => Date.now())) + 30_000 });
  await settle(page);
  const after = await box(page);
  expect(after.width, `${style} at ${place}: Call ended is wider`).toBeGreaterThan(before.width + 1);
  return { before, after };
}

// AC6
test("a wider pill keeps its right edge at the right Positions", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) {
    for (const place of ["bottom-right", "top-right"]) {
      const { before, after } = await widen(page, style, place);
      expect(Math.abs(after.x + after.width - (before.x + before.width)), `${style} at ${place}`).toBeLessThanOrEqual(1);
    }
  }
});

// AC7
test("a wider pill keeps its centre at the centred Positions", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) {
    for (const place of ["bottom", "top"]) {
      const { before, after } = await widen(page, style, place);
      expect(Math.abs(after.x + after.width / 2 - (before.x + before.width / 2)), `${style} at ${place}`).toBeLessThanOrEqual(1);
    }
  }
});

// AC8
test("the meeting pill's click rect is its box at each Position", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) {
    for (const place of PLACES) {
      await fresh(page, style, place);
      await instrument(page);
      await row("Recording").play(page);
      await settle(page);
      await expect
        .poll(async () => {
          const f = await lastFrame(page);
          return f?.hits.length === 1 && rectIs(f.hits[0], await box(page));
        }, { message: `${style} at ${place}` })
        .toBe(true);
    }
  }
});

// AC9
test("the thumbs buttons are inside the click rects at each Position", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) {
    for (const place of PLACES) {
      await fresh(page, style, place);
      await instrument(page);
      await row("Ask").play(page);
      await settle(page);
      for (const name of ["Good dictation", "Bad dictation"]) {
        const b = (await page.getByRole("button", { name, exact: true }).boundingBox())!;
        const where = `${style} at ${place}, ${name}`;
        expect(b.x, `${where}: in the window`).toBeGreaterThanOrEqual(0);
        expect(b.y, `${where}: in the window`).toBeGreaterThanOrEqual(0);
        expect(b.x + b.width, `${where}: in the window`).toBeLessThanOrEqual(W);
        expect(b.y + b.height, `${where}: in the window`).toBeLessThanOrEqual(H);
        await expect
          .poll(async () => {
            const f = await lastFrame(page);
            return !!f && f.hits.some((r) => r[0] <= b.x + 1 && r[1] <= b.y + 1 && r[0] + r[2] >= b.x + b.width - 1 && r[1] + r[3] >= b.y + b.height - 1);
          }, { message: where })
          .toBe(true);
      }
    }
  }
});
