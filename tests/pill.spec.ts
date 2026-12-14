import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";
import { box, dictationPill, frames, glassIs, lastFrame, meetingPill, rectHolds, rectIs, thumbs } from "./pill-frame";

const STYLES = ["capsule", "orb", "wave", "card"];
const PLACES = ["bottom", "top", "bottom-right", "top-right"];

async function open(page: Page, look = { style: "capsule", place: "bottom" }) {
  await fakeTauri(page, `{ pill_look_get: () => (${JSON.stringify(look)}) }`);
  await page.clock.install();
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBe(13); // the layout's and the page's "look" too
}
const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);
const say = (page: Page, state: string, hold = true) => emit(page, "dictation", state === "listening" ? { state, hold, key: "Alt+Space", limit: 300 } : { state });
const fallback = (page: Page, reason: string) => emit(page, "dictation", { state: "fallback", reason });
const fail = (page: Page, title: string, hint: string) => emit(page, "dictation", { state: "error", title, hint });

test("hidden until dictation starts", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("status")).toBeHidden();
});

test("Listening: level bars follow the mic, with Release to paste", async ({ page }) => {
  await open(page);
  await say(page, "listening");
  const pill = page.getByRole("status");
  await expect(pill).toHaveText("ListeningRelease ⌥SpaceOption Space to paste"); // the keycaps, then their name for a screen reader (C610)
  const middle = pill.locator(".lvl i").nth(2);
  await expect(middle).toHaveCSS("transform", "matrix(1, 0, 0, 0.2, 0, 0)");
  await emit(page, "dictation-level", 1);
  await expect(middle).toHaveAttribute("style", /scaleY\(1\)/);
});

test("AC91: right ⌥ shows its R on the pill, and a key with no side none (Q51)", async ({ page }) => {
  await open(page);
  await emit(page, "dictation", { state: "listening", hold: true, key: "RAlt", limit: 300 });
  await expect(page.getByRole("status").locator("kbd")).toHaveText(["⌥R"]);
  // C602, C610: a screen reader reads the key's name inline, as text, not as an image.
  expect(await page.getByRole("status").ariaSnapshot()).toContain("Release Right Option to paste");
  await say(page, "listening");
  await expect(page.getByRole("status")).toHaveText("ListeningRelease ⌥SpaceOption Space to paste");
});

test("Writing, then Added where you were typing, then it goes away", async ({ page }) => {
  await open(page);
  const pill = page.getByRole("status");
  await say(page, "listening");
  await say(page, "writing");
  await expect(pill).toHaveText("Writing…");
  await say(page, "added");
  await expect(pill).toHaveText("Added where you were typing");
  await page.clock.runFor(1500);
  await expect(pill).toBeVisible();
  await page.clock.runFor(500);
  await expect(pill).toBeHidden();
});

for (const [title, hint] of [["No speech model", "Download Parakeet v3 in Settings › Speech models"], ["Needs the Microphone", "Allow it in Settings › Voice typing"], ["Didn’t hear anything", "Hold the keys while you talk"]]) {
  test(`error: ${title}`, async ({ page }) => {
    await open(page);
    await fail(page, title, hint);
    await expect(page.getByRole("status")).toHaveText(title + hint);
    await page.clock.runFor(4200);
    await expect(page.getByRole("status")).toBeHidden();
  });
}

test("AC83: the pill says Needs Input Monitoring, light and dark", async ({ page }) => {
  for (const scheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await open(page);
    await fail(page, "Needs Input Monitoring", "Allow it in Settings › Voice typing");
    await expect(page.getByRole("status")).toHaveText("Needs Input MonitoringAllow it in Settings › Voice typing");
    await page.clock.runFor(400);
    await page.screenshot({ path: `test-results/pill-needs-input-${scheme}.png` });
  }
});

test("Cleaning up…, then Added; a fallback says why and stays up longer than Added", async ({ page }) => {
  await open(page);
  const pill = page.getByRole("status");
  await say(page, "cleaning");
  await expect(pill).toHaveText("Cleaning up…");
  await say(page, "added");
  await expect(pill).toHaveText("Added where you were typing");
  await fallback(page, "AI took too long");
  await expect(pill).toHaveText("Added without cleanupAI took too long");
  await page.clock.runFor(2500);
  await expect(pill).toBeVisible();
  await page.clock.runFor(200);
  await expect(pill).toBeHidden();
});

test("a new dictation keeps the pill up past an earlier result's timer", async ({ page }) => {
  await open(page);
  await say(page, "added");
  await page.clock.runFor(1000);
  await say(page, "listening");
  await page.clock.runFor(1000);
  await expect(page.getByRole("status")).toHaveText("ListeningRelease ⌥SpaceOption Space to paste");
});

test("a tap hides the pill at once", async ({ page }) => {
  await open(page);
  await say(page, "listening");
  await say(page, "idle");
  await page.clock.runFor(300);
  await expect(page.getByRole("status")).toBeHidden();
});

// Every style says every state in words (Orb only to screen readers while things go well), at one height per style.
for (const style of STYLES) {
  test(`${style}: words for every state, one height throughout`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" }); // no enter transition, so boxes are final
    await open(page, { style, place: "bottom" });
    const pill = page.getByRole("status");
    const heights = new Set<number>();
    for (const [state, words] of [["listening", /Listening/], ["writing", /Writing…/], ["cleaning", /Cleaning up…/], ["added", /Added/]] as const) {
      await say(page, state);
      await expect(pill).toContainText(words);
      heights.add((await pill.locator(".hud").boundingBox())!.height);
    }
    await fail(page, "Needs Accessibility", "Allow it in Settings › Voice typing");
    await expect(pill).toContainText("Needs AccessibilityAllow it in Settings › Voice typing");
    if (style !== "orb") heights.add((await pill.locator(".hud").boundingBox())!.height); // Orb grows into a capsule to say it
    await fallback(page, "AI took too long");
    await expect(pill).toContainText("Added without cleanupAI took too long");
    if (style !== "orb") heights.add((await pill.locator(".hud").boundingBox())!.height);
    expect([...heights]).toEqual([{ capsule: 40, orb: 32, wave: 44, card: 56 }[style]]);
  });
}

test("Waveform scrolls the mic level and counts the seconds", async ({ page }) => {
  await open(page, { style: "wave", place: "bottom" });
  await say(page, "listening");
  const bars = page.locator(".trace i");
  await expect(bars).toHaveCount(48);
  await emit(page, "dictation-level", 1);
  await expect(bars.last()).toHaveAttribute("style", "height: 24px;");
  await expect(bars.first()).toHaveAttribute("style", "height: 3px;");
  await page.clock.runFor(4100);
  await expect(page.locator("time")).toHaveText("0:04");
});

test("sits against the edges of its position, and moves when the setting changes", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await open(page);
  await say(page, "listening");
  const vp = page.viewportSize()!;
  const at = async () => (await page.locator(".hud").boundingBox())!;
  for (const place of PLACES) {
    await emit(page, "pill-look", { style: "capsule", place });
    const b = await at();
    if (place.startsWith("top")) expect(b.y).toBe(12); else expect(vp.height - b.y - b.height).toBe(24);
    if (place.endsWith("right")) expect(vp.width - b.x - b.width).toBe(24); else expect(Math.abs(b.x + b.width / 2 - vp.width / 2)).toBeLessThan(1);
  }
  await emit(page, "pill-look", { style: "card", place: "bottom" });
  await expect(page.locator(".hud.card")).toBeVisible();
});

test("tap mode: Press again to paste, and the shortcut on the card", async ({ page }) => {
  await open(page, { style: "card", place: "bottom" });
  await say(page, "listening", false);
  await expect(page.getByRole("status")).toHaveText("Listening Press ⌥SpaceOption Space again to paste");
  await say(page, "listening", true);
  await expect(page.getByRole("status")).toHaveText("Listening Release ⌥SpaceOption Space to paste");
});

// Every style says how long is left in tap mode's last 30 s.
for (const [style, words] of [["capsule", "ListeningAdding in 30 s"], ["orb", "Listening30"], ["wave", "Listening4:30 left"], ["card", "Listening Adding in 30 s"]]) {
  test(`${style}: tap mode counts down its last 30 s`, async ({ page }) => {
    await open(page, { style, place: "bottom" });
    await say(page, "listening", false);
    await page.clock.runFor(269_000);
    await expect(page.getByRole("status")).not.toContainText(/Adding in|left|30$/);
    await page.clock.runFor(1_000);
    await expect(page.getByRole("status")).toHaveText(words.replace("4:30", "0:30"));
  });
}

test("hold mode never counts down", async ({ page }) => {
  await open(page);
  await say(page, "listening", true);
  await page.clock.runFor(290_000);
  await expect(page.getByRole("status")).toHaveText("ListeningRelease ⌥SpaceOption Space to paste");
});

// Liquid Glass: the backend puts macOS's glass where the page says the pill is.
async function openGlass(page: Page, look: object, pillLook = { style: "capsule", place: "bottom" }) {
  await fakeTauri(page, `{ pill_look_get: () => (${JSON.stringify(pillLook)}), look_get: () => (${JSON.stringify({ theme: "auto", accent: "green", glass: "clear", liquid: true, experimental: true, ...look })}) }`);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBe(13);
}
const RADIUS: Record<string, number> = { capsule: 20, orb: 16, wave: 14, card: 18 };
const glassOf = async (page: Page, i: number) => (await lastFrame(page))?.glass[i];

// #517 AC36: with Liquid Glass on, the glass list is three rects, for the dictation pill, the thumbs segment and the meeting pill.
test("Liquid Glass: the glass rects are the pill, the thumbs segment and the meeting pill", async ({ page }) => {
  await openGlass(page, {});
  await expect.poll(async () => (await lastFrame(page))?.glass.map((g) => g.shown)).toEqual([false, false, false]);
  for (const style of STYLES) {
    await emit(page, "pill-look", { style, place: "bottom" });
    await say(page, "listening");
    await expect.poll(async () => {
      const g = (await lastFrame(page))?.glass;
      return g?.length === 3 && glassIs(g[0], await box(dictationPill(page))) && g[0].radius === RADIUS[style] && g[0].shown && !g[1].shown && !g[2].shown;
    }, { message: `${style}: the dictation pill` }).toBe(true);
    await say(page, "added");
    await emit(page, "dictation-ask", 7);
    await expect(thumbs(page)).toBeVisible();
    await expect.poll(async () => {
      const g = (await lastFrame(page))?.glass;
      const b = await box(thumbs(page));
      if (g?.length !== 3 || !b) return false;
      const corner = await thumbs(page).evaluate((el) => parseFloat(getComputedStyle(el).borderTopLeftRadius));
      return glassIs(g[1], b) && g[1].radius === Math.min(corner, b.width / 2, b.height / 2) && g[1].shown && g[0].shown && glassIs(g[0], await box(dictationPill(page)));
    }, { message: `${style}: the thumbs segment` }).toBe(true);
  }
  await say(page, "idle");
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await expect.poll(async () => {
    const g = (await lastFrame(page))?.glass;
    return g?.length === 3 && glassIs(g[2], await box(meetingPill(page))) && g[2].radius === 20 && g[2].shown && !g[0].shown && !g[1].shown;
  }, { message: "the meeting pill" }).toBe(true);
  await page.locator(".spot").nth(1).getByRole("button", { name: "Hide recording pill" }).click();
  await expect.poll(async () => {
    const g = (await lastFrame(page))?.glass;
    return g?.length === 3 && glassIs(g[2], await box(meetingPill(page))) && g[2].radius === 17 && g[2].shown;
  }, { message: "the hidden recording pill" }).toBe(true);

  // With Liquid Glass off the glass is empty in every frame.
  const off = await page.context().newPage();
  await openGlass(off, { experimental: false });
  await say(off, "listening");
  await expect.poll(async () => (await frames(off)).length).toBeGreaterThan(0);
  await expect(off.locator(".hud")).toBeVisible();
  await off.waitForTimeout(300);
  expect((await frames(off)).every((f) => f.glass.length === 0)).toBe(true);
  await off.close();
});

// #517 AC37: the glass behind the pill stays put when the thumbs buttons appear.
test("Liquid Glass: the pill's glass rect stays when the thumbs buttons appear", async ({ page }) => {
  await openGlass(page, {});
  await say(page, "added");
  await expect.poll(async () => (await glassOf(page, 0))?.shown).toBe(true);
  const before = (await frames(page)).length;
  const first = (await glassOf(page, 0))!;
  await emit(page, "dictation-ask", 7);
  await expect.poll(async () => (await glassOf(page, 1))?.shown).toBe(true);
  await page.waitForTimeout(300);
  const run = (await frames(page)).slice(before - 1);
  expect(run.length).toBeGreaterThan(1);
  for (const f of run) {
    expect(f.glass).toHaveLength(3);
    expect(f.glass[0].shown).toBe(true);
    expect(glassIs(f.glass[0], { x: first.x, y: first.y, width: first.w, height: first.h })).toBe(true);
  }
});

// #517 AC63: a new tint sends one more frame, and turning Liquid Glass off sends an empty glass.
test("Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away", async ({ page }) => {
  await openGlass(page, { glass: "tinted" });
  await say(page, "listening");
  await expect.poll(async () => (await glassOf(page, 0))?.shown).toBe(true);
  await page.waitForTimeout(300);
  const sends = async () => (await frames(page)).length;
  const before = await sends();
  await emit(page, "look", { theme: "auto", accent: "pink", glass: "tinted", liquid: true, experimental: true });
  await expect.poll(sends).toBe(before + 1);
  await page.waitForTimeout(300);
  expect(await sends()).toBe(before + 1);
  await emit(page, "look", { theme: "auto", accent: "pink", glass: "tinted", liquid: true, experimental: false });
  await expect.poll(async () => (await lastFrame(page))?.glass).toEqual([]); // the master switch alone takes it away
  await expect(page.locator(".hud")).not.toHaveCSS("background-color", "rgba(0, 0, 0, 0)"); // today's pill again
});

// #517 AC62: the click rects and the glass follow a new Position and a new style.
test("the rects follow a new Position and a new style", async ({ page }) => {
  await openGlass(page, {});
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await expect.poll(async () => rectIs((await lastFrame(page))?.hits[0], await box(meetingPill(page)))).toBe(true);
  const was = (await box(meetingPill(page)))!;
  await emit(page, "pill-look", { style: "capsule", place: "top" });
  await expect.poll(async () => { const b = await box(meetingPill(page)); return b!.y !== was.y && rectIs((await lastFrame(page))?.hits[0], b) && (await lastFrame(page))!.hits.length === 1; }).toBe(true);

  await emit(page, "meeting", { started: null });
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await expect(thumbs(page)).toBeVisible();
  await emit(page, "pill-look", { style: "card", place: "top" });
  const [up, down] = [page.getByRole("button", { name: "Good dictation" }), page.getByRole("button", { name: "Bad dictation" })];
  await expect.poll(async () => {
    const f = await lastFrame(page);
    if (!f || f.glass.length !== 3) return false;
    return (await box(up).then((b) => f.hits.some((r) => rectHolds(r, b)))) && (await box(down).then((b) => f.hits.some((r) => rectHolds(r, b))))
      && glassIs(f.glass[0], await box(dictationPill(page))) && f.glass[0].radius === 18
      && glassIs(f.glass[1], await box(thumbs(page))) && f.glass[1].radius === 18;
  }).toBe(true);
});

// #517 AC38
test("the pill page reports only pill_frame", async ({ page }) => {
  await openGlass(page, {});
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await emit(page, "look", { theme: "auto", accent: "pink", glass: "clear", liquid: true, experimental: true });
  await expect.poll(async () => (await frames(page)).length).toBeGreaterThan(0);
  await page.waitForTimeout(300);
  const calls = await page.evaluate(() => (window as any).__calls.map((c: any) => c[0]));
  expect(calls).not.toContain("pill_hit");
  expect(calls).not.toContain("glass_set");
});

test("Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse", async ({ page }) => {
  await open(page);
  const calls = (cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  const pill = page.getByRole("status");
  const across = async () => { const b = (await pill.locator(".hud").boundingBox())!; return [b.x, b.width]; };
  const box = await across();
  await page.getByRole("button", { name: "Good dictation" }).click();
  expect(await calls("feedback_set")).toEqual([{ trace: 7, rating: "up", corrected: null }]);
  await expect(page.getByRole("button", { name: "Good dictation" })).toHaveAttribute("aria-pressed", "true");
  expect(await across()).toEqual(box); // the pill didn't move sideways
  await expect.poll(async () => (await frames(page)).some((f) => f.hits.length === 1)).toBe(true); // where the buttons are
  await page.clock.runFor(1300);
  await expect(pill).toBeHidden();
  await expect.poll(async () => (await lastFrame(page))?.hits).toEqual([]);

  await say(page, "added");
  await emit(page, "dictation-ask", 8);
  await page.getByRole("button", { name: "Bad dictation" }).click();
  await page.getByRole("button", { name: "Fix it" }).click();
  expect((await calls("feedback_set")).at(-1)).toEqual({ trace: 8, rating: "down", corrected: null });
  expect(await calls("dictation_fix")).toEqual([{ trace: 8 }]);
});

test("a new dictation clears the question", async ({ page }) => {
  await open(page);
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await expect(page.getByRole("button", { name: "Good dictation" })).toBeVisible();
  await say(page, "listening");
  await expect(page.getByRole("button", { name: "Good dictation" })).toHaveCount(0);
});

test("the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go", async ({ page }) => {
  await open(page);
  const pill = page.getByRole("status");
  await say(page, "added");
  await emit(page, "dictation-ask", 7);
  await page.clock.runFor(4100);
  await expect(pill).toBeHidden(); // nobody touched it

  await say(page, "added");
  await emit(page, "dictation-ask", 8);
  await emit(page, "pill-hover", true); // pill.rs: the pointer is over the buttons
  await page.clock.runFor(6000);
  await expect(pill).toBeVisible();
  await page.clock.runFor(2100);
  await expect(pill).toBeHidden(); // a cursor parked there doesn't keep it for good

  await say(page, "added");
  await emit(page, "dictation-ask", 9);
  await emit(page, "pill-hover", true);
  await emit(page, "pill-hover", false);
  await page.clock.runFor(1600);
  await expect(pill).toBeHidden();
});

// #517 AC30: every thumbs button is inside the click rects, in each style.
test("the thumbs buttons are inside the click rects", async ({ page }) => {
  await open(page);
  const [up, down, fix] = [page.getByRole("button", { name: "Good dictation" }), page.getByRole("button", { name: "Bad dictation" }), page.getByRole("button", { name: "Fix it" })];
  const inside = async (...buttons: typeof up[]) => {
    const f = await lastFrame(page);
    const boxes = await Promise.all(buttons.map(box));
    return !!f && boxes.every((b) => f.hits.some((r) => rectHolds(r, b)));
  };
  for (const style of STYLES) {
    await emit(page, "pill-look", { style, place: "bottom" });
    await say(page, "added");
    await emit(page, "dictation-ask", 7);
    await expect(up).toBeVisible();
    await expect.poll(() => inside(up, down), { message: `${style}: the Ask` }).toBe(true);
    await down.click();
    await expect(fix).toBeVisible();
    await expect.poll(() => inside(down, fix), { message: `${style}: after thumbs down` }).toBe(true);
  }
});

// #517 AC33: no click rect once the pill has gone, nor while a state with no buttons shows.
test("no click rect when the pill has no buttons or has gone", async ({ page }) => {
  await open(page);
  await expect.poll(async () => (await lastFrame(page))?.hits).toEqual([]); // nothing shows yet
  for (const style of STYLES) {
    await emit(page, "pill-look", { style, place: "bottom" });
    for (const show of [() => say(page, "listening"), () => say(page, "writing"), () => say(page, "cleaning"), () => say(page, "added"), () => fallback(page, "AI took too long"), () => fail(page, "Needs Accessibility", "Allow it in Settings")]) {
      await say(page, "added");
      await emit(page, "dictation-ask", 7); // the buttons showed a moment ago, so a stale rect would still be there
      await expect(page.getByRole("button", { name: "Good dictation" })).toBeVisible();
      await expect.poll(async () => (await lastFrame(page))?.hits.length).toBe(1);
      await show();
      await expect(page.getByRole("button", { name: "Good dictation" })).toHaveCount(0);
      await expect.poll(async () => (await lastFrame(page))?.hits, { message: style }).toEqual([]);
    }
  }
  await say(page, "added");
  await emit(page, "dictation-ask", 8);
  await expect.poll(async () => (await lastFrame(page))?.hits.length).toBe(1);
  await page.clock.runFor(4100);
  await expect(page.locator(".spot.on")).toHaveCount(0);
  await expect.poll(async () => (await lastFrame(page))?.hits).toEqual([]);
});

// #517 AC70: states 50 ms apart still end with the thumbs buttons inside the click rects.
test("a quick run of states ends with the thumbs buttons inside the click rects", async ({ page }) => {
  await open(page);
  await say(page, "listening");
  await page.waitForTimeout(50);
  await say(page, "writing");
  await page.waitForTimeout(50);
  await say(page, "added");
  await page.waitForTimeout(50);
  await emit(page, "dictation-ask", 7);
  const [up, down] = [page.getByRole("button", { name: "Good dictation" }), page.getByRole("button", { name: "Bad dictation" })];
  await expect(up).toBeVisible();
  await expect.poll(async () => {
    const f = await lastFrame(page);
    const [a, b] = [await box(up), await box(down)];
    return !!f && f.hits.some((r) => rectHolds(r, a)) && f.hits.some((r) => rectHolds(r, b));
  }).toBe(true);
});
