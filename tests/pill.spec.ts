import { expect, test, type Page } from "./coverage";
import { box, calls, emit, fresh, frames, glassLook, hud, instrument, lastFrame, norm, openPill, PLACES, readSlot, rows, settle, squash, STYLES } from "./pill-fixture";

// The pill page (#517): which look it draws, when it goes, and where its click and glass rects are.
const clock = (page: Page, o: Parameters<typeof openPill>[1] = {}) => page.clock.install().then(() => openPill(page, o));
const say = (page: Page, state: string, hold = true) => emit(page, "dictation", state === "listening" ? { state, hold, key: "Alt+Space", limit: 300 } : { state });
const fallback = (page: Page, reason: string) => emit(page, "dictation", { state: "fallback", reason });
const fail = (page: Page, title: string, hint: string) => emit(page, "dictation", { state: "error", title, hint });
const shows = (page: Page) => page.locator(".spot.on");
const label = async (page: Page) => norm((await readSlot(page, "label")).text);
const detail = async (page: Page) => squash((await readSlot(page, "detail")).text);
type Show = () => Promise<unknown>;
const near = (r: number[], b: { x: number; y: number; width: number; height: number }, tol = 1) => [b.x, b.y, b.width, b.height].every((v, i) => Math.abs(r[i] - v) <= tol);

test("hidden until dictation starts", async ({ page }) => {
  await openPill(page);
  await expect(shows(page)).toHaveCount(0);
});

// AC5
test("a look of orb or card draws as Capsule", async ({ page }) => {
  await openPill(page, { style: "orb" as any }); // pill_look_get answers the old style
  await say(page, "listening");
  await settle(page);
  await expect(page.locator(".hud.capsule"), "pill_look_get answers orb").toHaveCount(1);
  expect((await box(page)).height).toBeCloseTo(40, 0);
  for (const old of ["card", "orb"]) {
    await emit(page, "pill-look", { style: old, place: "top" });
    await settle(page);
    await expect(page.locator(".hud.capsule"), `a pill-look event with ${old}`).toHaveCount(1);
    await expect(page.locator(".hud.orb, .hud.card")).toHaveCount(0);
    expect((await box(page)).height).toBeCloseTo(40, 0);
  }
});

test("Listening: level bars follow the mic, with Release to paste", async ({ page }) => {
  await openPill(page);
  await say(page, "listening");
  await settle(page);
  await expect(hud(page)).toContainText("Listening");
  expect(await detail(page)).toBe(squash("Release ⌥Space to paste"));
  const middle = hud(page).locator(".lvl i").nth(2);
  await emit(page, "dictation-level", 1);
  await expect(middle).toHaveAttribute("style", /scaleY\(1\)/);
});

test("AC91: right ⌥ shows its R on the pill, and a key with no side none (Q51)", async ({ page }) => {
  await openPill(page);
  await emit(page, "dictation", { state: "listening", hold: true, key: "RAlt", limit: 300 });
  await expect(hud(page).locator("kbd")).toHaveText(["⌥R"]);
  await say(page, "listening");
  await expect(hud(page).locator("kbd")).toHaveText(["⌥", "Space"]);
});

test("Writing, then Added, then it goes away", async ({ page }) => {
  await clock(page);
  await say(page, "listening");
  await say(page, "writing");
  await expect(hud(page)).toContainText("Writing…");
  await say(page, "added");
  await expect(hud(page).locator("[data-slot=label]")).toHaveText("Added");
  await page.clock.runFor(1500);
  await expect(shows(page)).toHaveCount(1);
  await page.clock.runFor(500);
  await expect(shows(page)).toHaveCount(0);
});

for (const [title, hint] of [["No speech model", "Download Parakeet v3 in Settings › Speech models"], ["Needs the Microphone", "Allow it in Settings › Voice typing"], ["Didn’t hear anything", "Hold the keys while you talk"]]) {
  test(`error: ${title}`, async ({ page }) => {
    await clock(page);
    await fail(page, title, hint);
    await settle(page);
    expect(await label(page)).toBe(title);
    expect(norm((await readSlot(page, "detail")).text)).toBe(hint);
    await page.clock.runFor(4200);
    await expect(shows(page)).toHaveCount(0);
  });
}

test("AC83: the pill says Needs Input Monitoring, light and dark", async ({ page }) => {
  for (const scheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await clock(page);
    await fail(page, "Needs Input Monitoring", "Allow it in Settings › Voice typing");
    await settle(page);
    expect(await label(page)).toBe("Needs Input Monitoring");
    expect(norm((await readSlot(page, "detail")).text)).toBe("Allow it in Settings › Voice typing");
    await page.screenshot({ path: `test-results/pill-needs-input-${scheme}.png` });
  }
});

test("Cleaning up…, then Added; a fallback says why and stays up longer than Added", async ({ page }) => {
  await clock(page);
  await say(page, "cleaning");
  await expect(hud(page)).toContainText("Cleaning up…");
  await say(page, "added");
  await expect(hud(page).locator("[data-slot=label]")).toHaveText("Added");
  await fallback(page, "AI took too long");
  await settle(page);
  expect(await label(page)).toBe("Added without cleanup");
  expect(norm((await readSlot(page, "detail")).text)).toBe("AI took too long");
  await page.clock.runFor(2300); // settle() above takes about 212 ms: 2.5 s since the event, under AC26's 2.6 s
  await expect(shows(page)).toHaveCount(1);
  await page.clock.runFor(200);
  await expect(shows(page)).toHaveCount(0);
});

test("a new dictation keeps the pill up past an earlier result's timer", async ({ page }) => {
  await clock(page);
  await say(page, "added");
  await page.clock.runFor(1000);
  await say(page, "listening");
  await page.clock.runFor(1000);
  await settle(page);
  expect(await label(page)).toBe("Listening");
});

test("a tap hides the pill at once", async ({ page }) => {
  await clock(page);
  await say(page, "listening");
  await say(page, "idle");
  await page.clock.runFor(300);
  await expect(shows(page)).toHaveCount(0);
});

// Both styles say every state in words, at one height per style.
for (const style of STYLES) {
  test(`${style}: words for every state, one height throughout`, async ({ page }) => {
    await openPill(page, { style });
    const heights = new Set<number>();
    for (const [state, words] of [["listening", "Listening"], ["writing", "Writing…"], ["cleaning", "Cleaning up…"], ["added", "Added"]] as const) {
      await say(page, state);
      await settle(page);
      await expect(page.locator('[role="status"]')).toContainText(words.replace("…", ""));
      heights.add((await box(page)).height);
    }
    await fail(page, "Needs Accessibility", "Allow it in Settings › Voice typing");
    await settle(page);
    expect(await label(page)).toBe("Needs Accessibility");
    heights.add((await box(page)).height);
    await fallback(page, "AI took too long");
    await settle(page);
    expect(await label(page)).toBe("Added without cleanup");
    heights.add((await box(page)).height);
    expect([...heights].map(Math.round)).toEqual([style === "capsule" ? 40 : 44]);
  });
}

test("Waveform scrolls the mic level and counts the seconds", async ({ page }) => {
  await clock(page, { style: "wave" });
  await say(page, "listening");
  await settle(page);
  const bars = page.locator(".spot.on .hud .trace i");
  await emit(page, "dictation-level", 1);
  await expect.poll(() => bars.last().evaluate((b) => b.getBoundingClientRect().height)).toBeCloseTo(24, 0);
  expect(await bars.first().evaluate((b) => b.getBoundingClientRect().height)).toBeCloseTo(3, 0);
  await page.clock.runFor(4100);
  await expect(hud(page).locator("[data-kind=clock]")).toHaveText("0:04");
});

// AC54
test("sits against the edges of its position, in both styles", async ({ page }) => {
  await openPill(page);
  await say(page, "listening");
  const vp = page.viewportSize()!;
  for (const style of STYLES)
    for (const place of PLACES) {
      await emit(page, "pill-look", { style, place });
      await settle(page);
      const b = await box(page);
      if (place.startsWith("top")) expect(b.y, `${style} ${place}`).toBeCloseTo(12, 0);
      else expect(vp.height - b.y - b.height, `${style} ${place}`).toBeCloseTo(24, 0);
      if (place.endsWith("right")) expect(vp.width - b.x - b.width, `${style} ${place}`).toBeCloseTo(24, 0);
      else expect(Math.abs(b.x + b.width / 2 - vp.width / 2), `${style} ${place}`).toBeLessThan(1);
    }
});

test("tap mode: Press again to paste", async ({ page }) => {
  await openPill(page, { style: "wave" });
  await say(page, "listening", false);
  await settle(page);
  expect(await label(page)).toBe(""); // Waveform's Listening has no words in the row; the status element has them
  await expect(page.locator('[role="status"]')).toHaveText("Listening Press Option Space again to paste");
  await say(page, "listening", true);
  await expect(page.locator('[role="status"]')).toHaveText("Listening Release Option Space to paste");
});

// Both styles say how long is left in tap mode's last 30 s.
for (const style of STYLES) {
  test(`${style}: tap mode counts down its last 30 s`, async ({ page }) => {
    await clock(page, { style });
    await say(page, "listening", false);
    await page.clock.runFor(269_000);
    expect(await detail(page)).not.toContain("Adding");
    await page.clock.runFor(1_000);
    await settle(page);
    expect(squash((await readSlot(page, "time")).text)).toBe("30s");
    expect((await readSlot(page, "time")).kind).toBe("left");
    if (style === "capsule") expect(await detail(page)).toBe("Addingin");
  });
}

test("hold mode never counts down", async ({ page }) => {
  await clock(page);
  await say(page, "listening", true);
  await page.clock.runFor(290_000);
  expect((await readSlot(page, "time")).kind).toBe("clock");
  expect(await detail(page)).toBe(squash("Release ⌥Space to paste"));
});

// AC26
test("the pill hides after the same times as today", async ({ page }) => {
  await clock(page);
  const lasts = async (name: string, show: Show, ms: number) => {
    await fresh(page, "capsule");
    await show();
    await expect(shows(page), name).toHaveCount(1);
    await page.clock.runFor(ms - 150);
    await expect(shows(page), `${name} still up at ${ms - 150}`).toHaveCount(1);
    await page.clock.runFor(300);
    await expect(shows(page), `${name} gone after ${ms}`).toHaveCount(0);
  };
  const ask = async () => (await say(page, "added"), await emit(page, "dictation-ask", 7));
  await lasts("Added", () => say(page, "added"), 1600);
  await lasts("Added without cleanup", () => fallback(page, "Timed out"), 2600);
  await lasts("an error", () => fail(page, "No speech model", "Download one"), 4000);
  await lasts("Ask", ask, 4000);
  await lasts("thumbs up", async () => (await ask(), await page.getByRole("button", { name: "Good dictation" }).click()), 1200);
  await lasts("thumbs down", async () => (await ask(), await page.getByRole("button", { name: "Bad dictation" }).click()), 4000);
  await lasts("the pointer over the buttons", async () => (await ask(), await emit(page, "pill-hover", true)), 8000);
  await lasts("the pointer leaving", async () => (await ask(), await emit(page, "pill-hover", true), await emit(page, "pill-hover", false)), 1500);
  await lasts("Notes saved", () => emit(page, "meeting-notes", { id: 7, state: "done", progress: 1, error: null }), 8000);
});

// ---- Ask how it went

test("Ask how it went: 👍 says thanks, 👎 offers Fix it", async ({ page }) => {
  await clock(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await settle(page);
  await page.getByRole("button", { name: "Good dictation" }).click();
  expect(await calls(page, "feedback_set")).toEqual([{ trace: 7, rating: "up", corrected: null }]);
  await expect(page.getByRole("button", { name: "Good dictation" })).toHaveAttribute("aria-pressed", "true");
  await page.clock.runFor(1300);
  await expect(shows(page)).toHaveCount(0);
  await say(page, "added");
  await emit(page, "dictation-ask", 8);
  await page.getByRole("button", { name: "Bad dictation" }).click();
  await page.getByRole("button", { name: "Fix it" }).click();
  expect((await calls(page, "feedback_set")).at(-1)).toEqual({ trace: 8, rating: "down", corrected: null });
  expect(await calls(page, "dictation_fix")).toEqual([{ trace: 8 }]);
});

test("a new dictation clears the question", async ({ page }) => {
  await openPill(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await expect(page.getByRole("button", { name: "Good dictation" })).toBeVisible();
  await say(page, "listening");
  await expect(page.getByRole("button", { name: "Good dictation" })).toHaveCount(0);
});

test("the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go", async ({ page }) => {
  await clock(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await page.clock.runFor(4100);
  await expect(shows(page)).toHaveCount(0); // nobody touched it
  await say(page, "added");
  await emit(page, "dictation-ask", 8);
  await emit(page, "pill-hover", true); // pill.rs: the pointer is over the buttons
  await page.clock.runFor(6000);
  await expect(shows(page)).toHaveCount(1);
  await page.clock.runFor(2100);
  await expect(shows(page)).toHaveCount(0); // a cursor parked there doesn't keep it for good
  await say(page, "added");
  await emit(page, "dictation-ask", 9);
  await emit(page, "pill-hover", true);
  await emit(page, "pill-hover", false);
  await page.clock.runFor(1600);
  await expect(shows(page)).toHaveCount(0);
});

// ---- AC30 to AC38, AC62 to AC64: the click rects and the glass

test("no click rect when the pill has no buttons or has gone", async ({ page }) => {
  await openPill(page);
  await instrument(page);
  const noButtons = rows().filter((r) => !r.meeting && !r.buttons.length);
  expect(noButtons.length).toBeGreaterThan(5);
  for (const r of noButtons) {
    await fresh(page, "capsule");
    await instrument(page);
    await say(page, "added");
    await emit(page, "dictation-ask", 7); // buttons first, so a rect is out there to clear
    await expect.poll(async () => (await lastFrame(page))?.hits.length, `${r.name}: the Ask has a rect`).toBeGreaterThan(0);
    await r.play(page);
    await settle(page);
    await expect.poll(async () => (await lastFrame(page))!.hits, r.name).toEqual([]);
  }
  await fresh(page, "capsule");
  await instrument(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await expect.poll(async () => (await lastFrame(page))?.hits.length).toBeGreaterThan(0);
  await emit(page, "dictation", { state: "idle" });
  await expect(shows(page)).toHaveCount(0);
  await expect.poll(async () => (await lastFrame(page))!.hits, "the pill has gone").toEqual([]);
});

// #581 AC36: the page sends no glass rect, with Liquid Glass on.
test("Liquid Glass: the pill page sends no glass rects", async ({ page }) => {
  await openPill(page, { glass: true });
  await expect.poll(async () => (await frames(page)).length, "the first frame").toBeGreaterThan(0);
  await say(page, "listening");
  await settle(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await settle(page);
  await emit(page, "dictation", { state: "idle" });
  await expect(shows(page)).toHaveCount(0);
  await rows().find((r) => r.name === "Recording")!.play(page);
  await settle(page);
  await emit(page, "look", glassLook({ experimental: false }));
  await emit(page, "look", glassLook({ accent: "pink" })); // Liquid Glass turned on while Recording shows
  await page.waitForTimeout(300);
  const fs = await frames(page);
  expect(fs.length).toBeGreaterThan(3);
  for (const f of fs) expect(f.glass, "the glass of every pill_frame is empty").toEqual([]);
  expect((await lastFrame(page))!.hits.length, "the click rect is still sent").toBe(1);
});

test("the pill page reports only pill_frame", async ({ page }) => {
  await openPill(page, { glass: true });
  await say(page, "listening");
  await settle(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await settle(page);
  await emit(page, "pill-look", { style: "wave", place: "top" });
  await emit(page, "look", glassLook({ accent: "pink" }));
  await emit(page, "dictation", { state: "idle" });
  await rows().find((r) => r.name === "Recording")!.play(page);
  await settle(page);
  expect((await calls(page, "pill_frame")).length, "the page does send pill_frame").toBeGreaterThan(0);
  expect(await calls(page, "pill_hit")).toEqual([]);
  expect(await calls(page, "glass_set")).toEqual([]);
});

// #581 AC30: in each style the thumbs buttons, and after thumbs down the pressed button and Fix it, are inside the click rects.
// Also for the Ask after Added without cleanup with the worst-case reason, where each is inside the window too.
test("the thumbs buttons are inside the click rects", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 });
  await openPill(page);
  const worstRows = rows({ worst: true });
  for (const style of STYLES)
    for (const rowName of ["Ask", "Ask, after Added without cleanup"]) {
    await fresh(page, style);
    await instrument(page);
    await worstRows.find((r) => r.name === rowName)!.play(page);
    await settle(page);
    const check = async (names: string[]) => {
      for (const name of names) {
        const b = (await page.getByRole("button", { name, exact: true }).boundingBox())!;
        expect(b.x >= 0 && b.x + b.width <= 720 && b.y >= 0 && b.y + b.height <= 100, `${style} ${name} is inside the window`).toBe(true);
        await expect.poll(async () => (await lastFrame(page))!.hits.some((r) => r[0] <= b.x + 1 && r[1] <= b.y + 1 && r[0] + r[2] >= b.x + b.width - 1 && r[1] + r[3] >= b.y + b.height - 1), `${style} ${name}`).toBe(true);
      }
    };
    await check(["Good dictation", "Bad dictation"]);
    await page.getByRole("button", { name: "Bad dictation", exact: true }).click();
    await settle(page);
    await check(["Bad dictation", "Fix it"]);
  }
});

// #581 AC62: the rects follow a new Position and a new style.
test("the rects follow a new Position and a new style", async ({ page }) => {
  await openPill(page);
  await instrument(page);
  await rows().find((r) => r.name === "Recording")!.play(page);
  await settle(page);
  await expect.poll(async () => (await lastFrame(page))?.hits.length).toBe(1);
  const was = await box(page);
  await emit(page, "pill-look", { style: "capsule", place: "top-right" });
  await expect.poll(async () => { const f = await lastFrame(page); const b = await box(page); return f?.hits.length === 1 && b.y !== was.y && near(f.hits[0], b); }).toBe(true);
  expect((await box(page)).y).toBeLessThan(30);

  await fresh(page, "capsule", "top");
  await instrument(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await settle(page);
  await emit(page, "pill-look", { style: "wave", place: "top" });
  await settle(page);
  const [up, down] = [page.getByRole("button", { name: "Good dictation" }), page.getByRole("button", { name: "Bad dictation" })];
  await expect(page.locator(".hud.wave")).toHaveCount(1);
  await expect
    .poll(async () => {
      const f = await lastFrame(page);
      const [a, b] = [(await up.boundingBox())!, (await down.boundingBox())!];
      const holds = (r: number[], x: typeof a) => r[0] <= x.x + 1 && r[1] <= x.y + 1 && r[0] + r[2] >= x.x + x.width - 1 && r[1] + r[3] >= x.y + x.height - 1;
      return !!f && f.hits.some((r) => holds(r, a)) && f.hits.some((r) => holds(r, b));
    })
    .toBe(true);
});

// #581 AC70: states 50 ms apart end with the Ask's slots only, and its buttons inside the click rects.
test("a quick run of states ends with the thumbs buttons inside the click rects", async ({ page }) => {
  await openPill(page);
  await instrument(page);
  await say(page, "listening");
  await page.waitForTimeout(50);
  await say(page, "writing");
  await page.waitForTimeout(50);
  await say(page, "added");
  await page.waitForTimeout(50);
  await emit(page, "dictation-ask", 7);
  await settle(page);
  const ask = rows().find((r) => r.name === "Ask")!;
  expect(await label(page)).toBe(ask.label);
  expect((await readSlot(page, "indicator")).kind).toBe(ask.indicator);
  expect((await readSlot(page, "detail")).width).toBeLessThan(0.5);
  expect((await readSlot(page, "time")).width).toBeLessThan(0.5);
  expect(norm(await hud(page).innerText())).not.toMatch(/Listening|Writing/);
  const [up, down] = [page.getByRole("button", { name: "Good dictation" }), page.getByRole("button", { name: "Bad dictation" })];
  await expect
    .poll(async () => {
      const f = await lastFrame(page);
      const [a, b] = [(await up.boundingBox())!, (await down.boundingBox())!];
      const holds = (r: number[], x: typeof a) => r[0] <= x.x + 1 && r[1] <= x.y + 1 && r[0] + r[2] >= x.x + x.width - 1 && r[1] + r[3] >= x.y + x.height - 1;
      return !!f && f.hits.some((r) => holds(r, a)) && f.hits.some((r) => holds(r, b));
    })
    .toBe(true);
});

// #581: after thumbs up the row loses a button and the pill gets narrower, but its centre stays put (bottom Position).
test("thumbs up narrows the pill around the same centre", async ({ page }) => {
  await openPill(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await settle(page);
  const centre = async () => { const b = await box(page); return b.x + b.width / 2; };
  const [before, wBefore] = [await centre(), (await box(page)).width];
  await page.getByRole("button", { name: "Good dictation" }).click();
  await settle(page);
  expect((await box(page)).width).toBeLessThan(wBefore);
  expect(Math.abs((await centre()) - before)).toBeLessThanOrEqual(1);
});
