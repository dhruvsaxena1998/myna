import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// The pill's side of call detection (#214): the backend's watcher sends `call`; the buttons answer with commands.
async function open(page: Page, more = "") {
  await fakeTauri(page, `{ pill_look_get: () => ({ style: "capsule", place: "bottom" }), meeting_stt_skip: () => null, ${more} }`);
  await page.clock.install();
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
}
const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);
const called = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).length, cmd);

test("a detected call offers Start notes, which starts it", async ({ page }) => {
  await open(page);
  await emit(page, "call", { state: "offer", title: "Huddle detected", label: "Slack" });
  const pill = page.locator(".spot.on");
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
  const pill = page.locator(".spot.on");
  await expect(pill).toContainText("Call ended");
  await expect(pill.locator("[data-slot=detail]")).toContainText("Stopping in");
  await expect(pill.locator("[data-slot=time]")).toContainText("30 s");
  await page.clock.runFor(5_000);
  await expect(pill.locator("[data-slot=time]")).toContainText("25 s");
  await page.screenshot({ path: "test-results/call-ending.png" });
  await page.getByRole("button", { name: "Keep recording" }).click();
  expect(await called(page, "call_keep")).toBe(1);
  await expect(pill).toContainText("Recording");
  await emit(page, "call", { state: "ending", at: now + 30_000 });
  await page.getByRole("button", { name: "Stop now" }).click();
  expect(await called(page, "call_stop")).toBe(1);
});

test("back in a call after one ended: nothing goes on until Resume or New recording", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await emit(page, "meeting", { started: now - 60_000, mic: "muted", words: "Call ended · not recording" });
  await emit(page, "call", { state: "back", at: now + 30_000 });
  const pill = page.locator(".spot.on");
  await expect(pill).toContainText("Back in a call");
  await expect(pill.locator("[data-slot=detail]")).toContainText("Not recording. Ending in");
  await expect(pill.locator("[data-slot=time]")).toContainText("30 s");
  await page.clock.runFor(5_000);
  await expect(pill.locator("[data-slot=time]")).toContainText("25 s");
  await page.screenshot({ path: "test-results/call-back.png" });
  await page.getByRole("button", { name: "Resume" }).click();
  expect(await called(page, "call_resume")).toBe(1);
  await emit(page, "call", { state: "back", at: now + 30_000 });
  await page.getByRole("button", { name: "New recording" }).click();
  expect(await called(page, "call_new")).toBe(1);
});

test("a new call after Keep recording offers New recording over the recording, and Dismiss leaves it going", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await emit(page, "meeting", { started: now - 60_000, mic: "live", words: "Call ended · mic live" });
  await emit(page, "call", { state: "fresh", title: "Meeting detected", label: "Gather" });
  const pill = page.locator(".spot.on");
  await expect(pill).toContainText("Gather");
  await page.getByRole("button", { name: "Dismiss" }).click();
  expect(await called(page, "call_dismiss")).toBe(1);
  await expect(pill).toContainText("Recording");
  await emit(page, "call", { state: "fresh", title: "Meeting detected", label: "Gather" });
  await page.getByRole("button", { name: "New recording" }).click();
  expect(await called(page, "call_new")).toBe(1);
});

test("the offer of a call that ended the last recording says it's saved", async ({ page }) => {
  await open(page);
  await emit(page, "call", { state: "offer", title: "Meeting detected", label: "Gather", saved: true });
  await expect(page.locator(".spot.on")).toContainText("Gather · last recording saved");
  await page.screenshot({ path: "test-results/call-saved.png" });
  await page.getByRole("button", { name: "Start notes" }).click();
  expect(await called(page, "call_start")).toBe(1);
});

// After a stop (#478): the pill asks Local or the saved Endpoint; the backend counts down and starts the default.
const ask = (page: Page, at: number, more: object = {}) => emit(page, "meeting-stt-ask", { id: 12, at, default: "local", name: "Whisper", off: true, ...more });
const args = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);

test("the question after a stop: Transcribe, Local, the provider and 10 s, the default highlighted", async ({ page }) => {
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  const pill = page.locator(".spot.on");
  // AC1, AC2, AC4
  await expect(pill).toContainText("Transcribe");
  await expect(pill.locator("[data-slot=time]")).toContainText("10 s");
  await expect(pill).not.toContainText("Writing up notes");
  const local = page.getByRole("button", { name: "Local, default" });
  const whisper = page.getByRole("button", { name: "Whisper Sends audio off this Mac", exact: true }); // Q24: the chip is part of its name
  await expect(local).toHaveClass(/primary/);
  await expect(whisper).not.toHaveClass(/primary/);
  await expect(pill.getByRole("img", { name: "Sends audio off this Mac" })).toBeVisible();
  await page.screenshot({ path: "test-results/pill-stt-choice-local-dark.png" });
  // AC5: whole seconds left, never below 0, and nothing starts from the page's own timer.
  await page.clock.runFor(3_000);
  await expect(pill.locator("[data-slot=time]")).toContainText("7 s");
  await page.clock.runFor(9_000);
  await expect(pill.locator("[data-slot=time]")).toContainText("0 s");
  expect(await called(page, "meeting_stt_choose")).toBe(0);
  await emit(page, "meeting-stt-ask", null);
  await expect(page.getByRole("button", { name: "Local, default" })).toBeHidden();
});

test("the default on the Endpoint highlights the provider, and one on this Mac stays on this Mac", async ({ page }) => {
  // AC3, AC4
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000, { default: "endpoint" });
  await expect(page.getByRole("button", { name: "Whisper, default Sends audio off this Mac", exact: true })).toHaveClass(/primary/);
  await expect(page.getByRole("button", { name: "Local", exact: true })).not.toHaveClass(/primary/);
  await page.screenshot({ path: "test-results/pill-stt-choice-endpoint-dark.png" });
  await ask(page, now + 10_000, { default: "endpoint", off: false });
  await expect(page.getByRole("button", { name: "Whisper, default", exact: true })).toBeVisible(); // Q8: no chip for an Endpoint on this Mac
  await expect(page.locator(".spot.on").getByRole("img")).toHaveCount(0);
});

test("a pick calls the backend once with the meeting and the choice, and the question goes at once", async ({ page }) => {
  // AC6, AC7
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  await page.getByRole("button", { name: "Local, default" }).click();
  await expect(page.getByRole("button", { name: "Local, default" })).toBeHidden();
  await ask(page, now + 10_000, { id: 13 });
  await page.getByRole("button", { name: "Whisper Sends audio off this Mac", exact: true }).click();
  await expect(page.getByRole("button", { name: "Whisper Sends audio off this Mac", exact: true })).toBeHidden();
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
  await expect(page.getByRole("button", { name: "Whisper Sends audio off this Mac", exact: true })).toBeVisible();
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
  const named = page.getByRole("button", { name: `${name} Sends audio off this Mac`, exact: true });
  await expect(named).toBeVisible();
  await expect(page.getByRole("button", { name: "Local, default" })).toBeVisible();
  await expect(page.locator(".spot.on [data-slot=time] [data-kind=left]")).toBeVisible();
  const cut = await named.evaluate((b) => { const p = [b, ...b.querySelectorAll("*")].find((e) => getComputedStyle(e).textOverflow === "ellipsis") as HTMLElement; return { cut: p.scrollWidth > p.clientWidth, width: p.getBoundingClientRect().width }; });
  expect(cut.cut).toBe(true);
  expect(cut.width).toBeLessThanOrEqual(110.5);
  const hud = (await page.locator(".spot.on .hud").boundingBox())!;
  const vp = page.viewportSize()!;
  expect(hud.x).toBeGreaterThanOrEqual(0);
  expect(hud.x + hud.width).toBeLessThanOrEqual(vp.width);
  expect(hud.width).toBeLessThanOrEqual(480.5);
});

test("another meeting's progress leaves the question showing; its own, or a new recording, ends it", async ({ page }) => {
  // AC42, AC43
  await open(page);
  const now = await page.evaluate(() => Date.now());
  await ask(page, now + 10_000);
  await emit(page, "meeting-notes", { id: 11, state: "transcribing", progress: 0.4, error: null });
  const pill = page.locator(".spot.on");
  await expect(pill).toContainText("Transcribe");
  await expect(pill).not.toContainText("Writing up notes");
  await emit(page, "meeting-notes", { id: 12, state: "transcribing", progress: 0, error: null });
  await expect(pill).toContainText("Writing up notes");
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

// Q8, Q29: the off-device icon shows only when the Endpoint is off-device, and sits level with the buttons beside it.
for (const off of [true, false])
test(`the Off Mac chip ${off ? "shows" : "does not show"} for an Endpoint that is ${off ? "off this Mac" : "on this Mac"}`, async ({ page }) => {
  await open(page);
  await ask(page, (await page.evaluate(() => Date.now())) + 10_000, { off });
  const chip = page.locator('.spot.on .hud [role="img"][aria-label="Sends audio off this Mac"]'); // Q29: the icon, in place of the Off Mac chip
  if (!off) return void (await expect(chip).toHaveCount(0), await expect(page.locator(".spot.on").getByRole("img")).toHaveCount(0));
  await expect(chip).toBeVisible();
  await expect(chip).toHaveAttribute("aria-label", "Sends audio off this Mac");
  await expect(chip).toHaveAttribute("role", "img");
  const mid = (el: Element) => { const r = el.getBoundingClientRect(); return r.top + r.height / 2; };
  for (const name of ["Local, default", "Whisper Sends audio off this Mac"]) {
    const [b, a] = [await chip.evaluate(mid), await page.getByRole("button", { name, exact: true }).evaluate(mid)];
    expect(Math.abs(b - a), name).toBeLessThan(1);
  }
});
