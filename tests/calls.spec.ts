import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// The pill's side of call detection (#214): the backend's watcher sends `call`; the buttons answer with commands.
async function open(page: Page, more = "") {
  await fakeTauri(page, `{ pill_look_get: () => ({ style: "capsule", place: "bottom" }), meeting_stt_skip: () => null, ${more} }`);
  await page.clock.install();
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBe(13);
}
const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);
const called = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).length, cmd);

test("a detected call offers Start notes, which starts it", async ({ page }) => {
  await open(page);
  await emit(page, "call", { state: "offer", title: "Huddle detected", label: "Slack" });
  const pill = page.getByRole("status").last();
  await expect(pill).toContainText("Huddle detected");
  await expect(pill).toContainText("Slack");
  await page.screenshot({ path: "test-results/call-offer.png" });
  await page.getByRole("button", { name: "Start notes" }).click();
  expect(await called(page, "call_start")).toBe(1);
  await expect(page.getByRole("button", { name: "Start notes" })).toBeHidden();
});

test("dismissing the offer tells the backend, and Withdraw takes it away", async ({ page }) => {
  await open(page);
  await emit(page, "call", { state: "offer", title: "Meeting detected", label: "Microsoft Teams" });
  await page.getByRole("button", { name: "Dismiss" }).click();
  expect(await called(page, "call_dismiss")).toBe(1);
  await emit(page, "call", { state: "offer", title: "Meeting detected", label: "Microsoft Teams" });
  await emit(page, "call", { state: "none" });
  await expect(page.getByRole("button", { name: "Start notes" })).toBeHidden();
});

test("the call ending counts down over the recording, with Keep recording and Stop now", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await emit(page, "meeting", { started: now - 60_000, mic: null, words: "Mic live" });
  await emit(page, "call", { state: "ending", at: now + 30_000 });
  const pill = page.getByRole("status").last();
  await expect(pill).toContainText("Call ended");
  await expect(pill).toContainText("Stopping in 30 s");
  await page.clock.runFor(5_000);
  await expect(pill).toContainText("Stopping in 25 s");
  await page.screenshot({ path: "test-results/call-ending.png" });
  await page.getByRole("button", { name: "Keep recording" }).click();
  expect(await called(page, "call_keep")).toBe(1);
  await expect(pill).toContainText("Recording");
  await emit(page, "call", { state: "ending", at: now + 30_000 });
  await page.getByRole("button", { name: "Stop now" }).click();
  expect(await called(page, "call_stop")).toBe(1);
});

// After a stop (#478): the pill asks Local or the saved Endpoint; the backend counts down and starts the default.
const ask = (page: Page, at: number, more: object = {}) => emit(page, "meeting-stt-ask", { id: 12, at, default: "local", name: "Whisper", off: true, ...more });
const args = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);

test("the question after a stop: Transcribe, Local, the provider and 10 s, the default highlighted", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  const pill = page.getByRole("status").last();
  // AC1, AC2, AC4
  await expect(pill).toContainText("Transcribe:");
  await expect(pill).toContainText("10 s");
  await expect(pill).not.toContainText("Writing up your notes…");
  const local = page.getByRole("button", { name: "Local, default" });
  const whisper = page.getByRole("button", { name: "Whisper", exact: true });
  await expect(local).toHaveClass(/primary/);
  await expect(whisper).not.toHaveClass(/primary/);
  await expect(pill.getByRole("img", { name: "Sends audio off this Mac" })).toBeVisible();
  await page.screenshot({ path: "test-results/pill-stt-choice-local-dark.png" });
  // AC5: whole seconds left, never below 0, and nothing starts from the page's own timer.
  await page.clock.runFor(3_000);
  await expect(pill).toContainText("7 s");
  await page.clock.runFor(9_000);
  await expect(pill).toContainText("0 s");
  expect(await called(page, "meeting_stt_choose")).toBe(0);
  await emit(page, "meeting-stt-ask", null);
  await expect(page.getByRole("button", { name: "Local, default" })).toBeHidden();
});

test("the default on the Endpoint highlights the provider, and one on this Mac stays on this Mac", async ({ page }) => {
  // AC3, AC4
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000, { default: "endpoint" });
  await expect(page.getByRole("button", { name: "Whisper, default" })).toHaveClass(/primary/);
  await expect(page.getByRole("button", { name: "Local", exact: true })).not.toHaveClass(/primary/);
  await page.screenshot({ path: "test-results/pill-stt-choice-endpoint-dark.png" });
  await ask(page, now + 10_000, { off: false });
  await expect(page.getByRole("status").last().getByRole("img", { name: "Stays on this Mac" })).toBeVisible();
});

test("a pick calls the backend once with the meeting and the choice, and the question goes at once", async ({ page }) => {
  // AC6, AC7
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  await page.getByRole("button", { name: "Local, default" }).click();
  await expect(page.getByRole("button", { name: "Local, default" })).toBeHidden();
  await ask(page, now + 10_000, { id: 13 });
  await page.getByRole("button", { name: "Whisper", exact: true }).click();
  await expect(page.getByRole("button", { name: "Whisper", exact: true })).toBeHidden();
  expect(await args(page, "meeting_stt_choose")).toEqual([{ id: 12, endpoint: false }, { id: 13, endpoint: true }]);
});

test("Ask before writing up: with no Endpoint the pill offers Now and Skip, with one it adds Skip; Skip calls the backend", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000, { name: null, off: null, skip: true });
  await expect(page.getByRole("button", { name: "Transcribe now, default" })).toHaveClass(/primary/);
  await expect(page.getByRole("img", { name: /this Mac/ })).toHaveCount(0);
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.getByRole("button", { name: "Skip" })).toBeHidden();
  await ask(page, now + 10_000, { id: 13 });
  await expect(page.getByRole("button", { name: "Skip" })).toHaveCount(0);
  await ask(page, now + 10_000, { id: 14, skip: true });
  await expect(page.getByRole("button", { name: "Whisper", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Skip" }).click();
  expect(await args(page, "meeting_stt_skip")).toEqual([{ id: 12 }, { id: 14 }]);
});

test("a Skip the backend couldn't save brings the question back; one the countdown beat stays gone", async ({ page }) => {
  await open(page, `meeting_stt_skip: ({ id }) => { if (id === 12) throw "Couldn't save the meeting: disk full"; throw "That meeting is already being written up."; },`);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000, { skip: true });
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.getByRole("button", { name: "Skip" })).toBeVisible();
  await ask(page, now + 10_000, { id: 13, skip: true });
  await page.getByRole("button", { name: "Skip" }).click();
  await expect(page.getByRole("button", { name: "Skip" })).toBeHidden();
});

test("the recording pill has Pause, Stop and Hide, and no Dismiss that would do nothing", async ({ page }) => {
  await open(page);
  await emit(page, "meeting", { started: (await page.evaluate(() => Date.now())) - 60_000, mic: null, words: "Mic live" });
  await expect(page.getByRole("button", { name: "Hide recording pill" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Dismiss" })).toHaveCount(0);
});

test("the question shows with Show the recording pill off, and a long name is cut inside the window", async ({ page }) => {
  // AC8, AC9
  await page.setViewportSize({ width: 720, height: 100 }); // the pill window's size (tauri.conf.json)
  await open(page);
  await emit(page, "meeting-show", false);
  const now = await page.evaluate(() => Date.now());
  const name = "A provider with a forty character name!!";
  expect(name.length).toBe(40);
  await ask(page, now + 10_000, { name });
  const named = page.getByRole("button", { name, exact: true });
  await expect(named).toBeVisible();
  await expect(page.getByRole("button", { name: "Local, default" })).toBeVisible();
  await expect(page.getByRole("status").last().locator("time")).toBeVisible();
  expect(await named.evaluate((b) => b.scrollWidth > b.clientWidth)).toBe(true);
  await expect(named).toHaveCSS("text-overflow", "ellipsis");
  await expect(named).toHaveAttribute("title", name);
  const hud = (await page.getByRole("status").last().locator(".hud").boundingBox())!;
  const vp = page.viewportSize()!;
  expect(hud.x).toBeGreaterThanOrEqual(0);
  expect(hud.x + hud.width).toBeLessThanOrEqual(vp.width);
});

test("another meeting's progress leaves the question showing; its own, or a new recording, ends it", async ({ page }) => {
  // AC42, AC43
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  await emit(page, "meeting-notes", { id: 11, state: "transcribing", progress: 0.4, error: null });
  const pill = page.getByRole("status").last();
  await expect(pill).toContainText("Transcribe:");
  await expect(pill).not.toContainText("Writing up your notes…");
  await emit(page, "meeting-notes", { id: 12, state: "transcribing", progress: 0, error: null });
  await expect(pill).toContainText("Writing up your notes…");
  await ask(page, now + 10_000);
  await emit(page, "meeting", { started: now, mic: null, words: "Mic live" });
  await expect(pill).toContainText("Recording");
  await emit(page, "meeting", { started: null, mic: null, words: null });
  await expect(page.getByRole("button", { name: "Local, default" })).toHaveCount(0);
});

test("a call detected while the question shows wins: Start notes shows at once", async ({ page }) => {
  // AC63: the backend ends the question with the default too; the pill doesn't wait for that.
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  await page.clock.runFor(3_000);
  await emit(page, "call", { state: "offer", title: "Huddle detected", label: "Slack" });
  await expect(page.getByRole("button", { name: "Start notes" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Local, default" })).toBeHidden();
  await emit(page, "meeting-stt-ask", null);
  await expect(page.getByRole("button", { name: "Start notes" })).toBeVisible();
});

for (const [off, words] of [[true, "Sends audio off this Mac"], [false, "Stays on this Mac"]] as const)
test(`the badge "${words}" on the pill is an icon named so and reads at 4.5:1 over a white or a black desktop`, async ({ page }) => {
  // C12 of trial 1, C25 of trial 2: the HUD is translucent, so it is lightest over a white desktop.
  await open(page);
  await ask(page, (await page.evaluate(() => Date.now())) + 10_000, { off });
  const badge = page.locator(".host .pill");
  await expect(badge).toHaveAttribute("aria-label", words);
  // C39 of trial 3: the neutral badge has no fill, so it doesn't look like the pill's grey buttons.
  if (!off) await expect(badge).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  const worst = await badge.evaluate((el) => {
    const rgba = (c: string) => (c.match(/[\d.]+/g) ?? []).map(Number).concat(1).slice(0, 4);
    const over = (f: number[], b: number[]) => f.slice(0, 3).map((v, i) => v * f[3] + b[i] * (1 - f[3]));
    const lum = (c: number[]) => c.map((v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
    const ratio = (a: number[], b: number[]) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
    const hud = rgba(getComputedStyle(el.closest(".hud")!).backgroundColor), soft = rgba(getComputedStyle(el).backgroundColor), text = rgba(getComputedStyle(el).color);
    return Math.min(...[[255, 255, 255], [0, 0, 0]].map((desk) => ratio(over(text, over(soft, over(hud, desk))), over(soft, over(hud, desk)))));
  });
  expect(worst).toBeGreaterThanOrEqual(4.5);
  // C52, C56 of trial 4: the badge sits level with the buttons beside it.
  const mid = (el: Element) => { const r = el.getBoundingClientRect(); return r.top + r.height / 2; };
  for (const name of ["Local, default", "Whisper"]) {
    const [b, a] = [await badge.evaluate(mid), await page.getByRole("button", { name }).evaluate(mid)];
    expect(Math.abs(b - a), name).toBeLessThan(1);
  }
  await page.screenshot({ path: `test-results/pill-stt-badge${off ? "" : "-onmac"}.png` });
});
