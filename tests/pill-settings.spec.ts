import { expect, test } from "./coverage";
import type { Page } from "@playwright/test";
import { fakeTauri, MODELS } from "./tauri";
import { emit, openPill, settle, STYLES } from "./pill-fixture";

async function open(page: import("@playwright/test").Page, setFails = false, look = { style: "capsule", place: "top" }) {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => [],
    pill_look_get: () => (${JSON.stringify(look)}),
    pill_look_set: () => { if (${setFails}) throw "Couldn't save the pill's look: disk full"; },
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Listen" }).click();
}

// AC4
test("the Style menu offers Capsule and Waveform", async ({ page }) => {
  await open(page);
  await expect(page.getByLabel("Style").locator("option")).toHaveText(["Capsule", "Waveform"]);
  await expect(page.getByLabel("Style").locator("option")).toHaveCount(2);
});

test("shows the saved style and position, with a preview", async ({ page }) => {
  await open(page, false, { style: "wave", place: "top" });
  await expect(page.getByLabel("Style")).toHaveValue("wave");
  await expect(page.getByLabel("Position")).toHaveValue("top");
  await expect(page.getByRole("img", { name: "Preview: Waveform pill, Top centre" })).toBeVisible();
});

test("saves a new choice and the preview follows, without moving the page", async ({ page }) => {
  await open(page);
  const desk = page.getByRole("img", { name: /^Preview/ });
  const before = [await desk.boundingBox(), await page.getByLabel("Position").boundingBox()];
  expect(before[0]!.height).toBe(128); // a fixed height, whatever the style (the stage keeps its height, whatever the style)
  await page.getByLabel("Style").selectOption("wave");
  await page.getByLabel("Position").selectOption("bottom-right");
  await expect(page.getByRole("img", { name: "Preview: Waveform pill, Bottom right" })).toBeVisible();
  const sets = await page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "pill_look_set").map((c: any) => c[1]));
  expect(sets).toEqual([{ style: "wave", place: "top", liveText: true }, { style: "wave", place: "bottom-right", liveText: true }]);
  expect([await desk.boundingBox(), await page.getByLabel("Position").boundingBox()]).toEqual(before);
});

test("the pill's rows each take one line", async ({ page }) => {
  await open(page);
  for (const label of ["Style", "Position"]) await expect(page.getByRole("listitem").filter({ has: page.getByLabel(label) })).toHaveCSS("height", "60px");
  await expect(page.getByText("Shows while you talk, then what happened.")).toBeVisible();
  await expect(page.getByText("On the screen you’re typing on.")).toBeVisible();
});

test("a failed save puts the old choice back and says why", async ({ page }) => {
  await open(page, true);
  await page.getByLabel("Style").selectOption("wave");
  await expect(page.getByText("Couldn't save the pill's look: disk full")).toBeVisible();
  await expect(page.getByLabel("Style")).toHaveValue("capsule");
});

// AC51: the preview is the pill's own component with the pill's material.
test("the preview draws the same as the pill", async ({ page, context }) => {
  const same = async (style: "capsule" | "wave") => {
    const read = (el: Element) => {
      const h = el.getBoundingClientRect(), css = getComputedStyle(el);
      const slots = [...el.querySelectorAll<HTMLElement>("[data-slot]")].filter((s) => s.getBoundingClientRect().width > 0.5).map((s) => s.dataset.slot);
      return { w: h.width, h: h.height, radius: css.borderTopLeftRadius, bg: css.backgroundColor, font: getComputedStyle(el.querySelector("[data-slot=label], [data-slot=detail]") ?? el).fontSize, slots };
    };
    await open(page, false, { style, place: "bottom" });
    const preview = page.locator(".stage .hud");
    await expect(preview).toBeVisible();
    await page.waitForTimeout(500);
    const a = await preview.evaluate(read);
    const real = await context.newPage();
    await openPill(real, { style });
    await emit(real, "dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 });
    await settle(real);
    const b = await real.locator(".spot.on .hud").evaluate(read);
    await real.close();
    expect(Math.abs(a.w - b.w), `${style} width`).toBeLessThanOrEqual(1);
    expect(Math.abs(a.h - b.h), `${style} height`).toBeLessThanOrEqual(1);
    expect(a.radius).toBe(b.radius);
    expect(a.bg).toBe(b.bg);
    expect(a.font).toBe(b.font);
    expect(a.slots).toEqual(b.slots);
  };
  for (const style of STYLES) await same(style);
});

// AC52 (Q5)
test("the Waveform preview shows a still sample trace", async ({ page }) => {
  await open(page, false, { style: "wave", place: "bottom" });
  const bars = () => page.locator(".stage .hud .trace i").evaluateAll((b) => b.map((x) => Math.round(x.getBoundingClientRect().height * 10) / 10));
  await expect(page.locator(".stage .hud .trace i").first()).toBeVisible();
  await page.waitForTimeout(500);
  const first = await bars();
  expect(first.length).toBeGreaterThan(5);
  expect(new Set(first).size, "the bars are not all one height").toBeGreaterThan(1);
  await page.waitForTimeout(1000);
  expect(await bars(), "the same one second later").toEqual(first);
});

// #579 slice 4: the switch "Show your words as you talk". It shows only while "Transcribe while you talk" is on and the voice typing
// model can do it; it keeps its stored value while it is hidden.
type Setup = { look?: object; live?: boolean | null; model?: "live" | "dead" | "none" | "empty"; fails?: boolean };
async function openS(page: Page, o: Setup = {}) {
  const list = (live: boolean, active: string | null) => {
    const all = JSON.parse(MODELS);
    all[0].active = active;
    for (const m of all[0].models) m.live = live;
    return JSON.stringify(all);
  };
  const models = o.model === "dead" ? list(false, "p") : o.model === "none" ? list(true, null) : o.model === "empty" ? "[]" : list(true, "p");
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => (${models}),
    voice_get: () => ({ on: true, key: "Alt+Space", clean: null, mode: "hold", paste: "clipboard"${o.live === undefined || o.live === null ? "" : `, live: ${o.live}`} }),
    voice_set: () => {},
    pill_look_get: () => (${JSON.stringify(o.look ?? { style: "capsule", place: "top" })}),
    pill_look_set: () => { if (window.__fail || ${!!o.fails}) throw "Couldn't save the pill's look: disk full"; },
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Listen" }).click();
}
const go = (page: Page, name: "Listen" | "Understand") => page.getByRole("option", { name }).click();
const NAME = "Show your words as you talk";
const live = (page: Page) => page.getByRole("switch", { name: NAME });
const talk = (page: Page) => page.getByRole("switch", { name: "Transcribe while you talk" });
const sets = (page: Page) => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "pill_look_set").map((c: any) => c[1]));
const voiceSets = (page: Page) => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "voice_set").length);

// AC13
test("Show your words as you talk is on at first and saves with the look", async ({ page, context }) => {
  await openS(page);
  await expect(live(page)).toBeVisible();
  await expect(live(page)).toBeChecked();
  const position = await page.getByLabel("Position").boundingBox();
  expect((await live(page).boundingBox())!.y, "after Position").toBeGreaterThan(position!.y);
  await live(page).click();
  await expect(live(page)).not.toBeChecked();
  expect(await sets(page)).toEqual([{ style: "capsule", place: "top", liveText: false }]);
  await page.getByLabel("Style").selectOption("wave");
  await expect.poll(async () => (await sets(page)).length).toBe(2);
  expect((await sets(page))[1]).toEqual({ style: "wave", place: "top", liveText: false });

  const fresh = await context.newPage();
  await openS(fresh);
  await fresh.getByLabel("Style").selectOption("wave");
  await expect.poll(async () => (await sets(fresh)).length).toBe(1);
  expect((await sets(fresh))[0]).toEqual({ style: "wave", place: "top", liveText: true });
});

// AC14, Must never happen 2
test("a failed save of the switch puts it back and says why", async ({ page }) => {
  await openS(page, { fails: true });
  await expect(live(page)).toBeChecked();
  await live(page).click();
  await expect(page.getByText("Couldn't save the pill's look: disk full")).toBeVisible();
  await expect(live(page)).toBeChecked();
});

// AC15
test("the switch is hidden while Transcribe while you talk is off", async ({ page }) => {
  await openS(page, { live: false });
  await expect(page.getByLabel("Style")).toBeVisible();
  await expect(page.getByLabel("Position")).toBeVisible();
  await expect(live(page)).toHaveCount(0);
  await expect(page.getByText(NAME)).toHaveCount(0);
  await go(page, "Understand");
  await talk(page).click();
  await expect(talk(page)).toBeChecked();
  await go(page, "Listen");
  await expect(live(page)).toBeVisible();
  await expect(live(page)).toBeEnabled();
  await expect(page.getByRole("listitem").filter({ has: live(page) })).toContainText("Shows the last lines in the pill while you hold the keys.");
  const position = await page.getByLabel("Position").boundingBox();
  expect((await live(page).boundingBox())!.y).toBeGreaterThan(position!.y);
  await go(page, "Understand");
  await talk(page).click();
  await expect(talk(page)).not.toBeChecked();
  await go(page, "Listen");
  await expect(page.getByLabel("Position")).toBeVisible();
  await expect(live(page)).toHaveCount(0);
});

// AC16
test("the preview keeps its height and draws no card", async ({ page }) => {
  for (const style of ["capsule", "wave"]) {
    await openS(page, { look: { style, place: "bottom", live_text: true } });
    await expect(page.locator(".stage .hud")).toBeVisible();
    expect((await page.getByRole("img", { name: /^Preview/ }).boundingBox())!.height).toBe(128);
    await expect(page.locator(".stage .card")).toHaveCount(0);
    await expect(page.locator(".stage .hud .card p")).toHaveCount(0);
  }
});

// AC20, Must never happen 2
test("a hidden switch keeps its stored value", async ({ page, context }) => {
  for (const stored of [false, true]) {
    const p = stored ? await context.newPage() : page;
    await openS(p, { live: false, look: { style: "capsule", place: "top", live_text: stored } });
    await expect(live(p)).toHaveCount(0);
    await p.getByLabel("Style").selectOption("wave");
    await expect.poll(async () => (await sets(p)).length).toBe(1);
    expect((await sets(p))[0], `stored ${stored}`).toEqual({ style: "wave", place: "top", liveText: stored });
    await go(p, "Understand");
    await talk(p).click();
    await go(p, "Listen");
    await expect(live(p)).toBeVisible();
    if (stored) await expect(live(p)).toBeChecked();
    else await expect(live(p)).not.toBeChecked();
  }
});

// AC21, Must never happen 2
test("the switch is hidden for a model that can't transcribe while you talk", async ({ page, context }) => {
  let n = 0;
  for (const model of ["dead", "none", "empty"] as const) {
    const p = n++ === 0 ? page : await context.newPage();
    await openS(p, { model, look: { style: "capsule", place: "top", live_text: false } });
    await expect(p.getByLabel("Style"), model).toBeVisible();
    await expect(p.getByLabel("Position"), model).toBeVisible();
    await expect(live(p), model).toHaveCount(0);
    await expect(p.getByText(NAME), model).toHaveCount(0);
    await expect(p.getByText("Not available for this model"), model).toHaveCount(0);
    await p.getByLabel("Position").selectOption("bottom");
    await expect.poll(async () => (await sets(p)).length, model).toBe(1);
    expect((await sets(p))[0], model).toEqual({ style: "capsule", place: "bottom", liveText: false });
  }
});

// AC22, Must never happen 2
test("a saved look is still shown after leaving Listen and coming back", async ({ page, context }) => {
  await openS(page);
  await live(page).click();
  await expect(live(page)).not.toBeChecked();
  await page.getByLabel("Style").selectOption("wave");
  await expect.poll(async () => (await sets(page)).length).toBe(2);
  await go(page, "Understand");
  await go(page, "Listen");
  await expect(live(page)).not.toBeChecked();
  await expect(page.getByLabel("Style")).toHaveValue("wave");
  await page.getByLabel("Position").selectOption("bottom");
  await expect.poll(async () => (await sets(page)).length).toBe(3);
  expect((await sets(page))[2]).toEqual({ style: "wave", place: "bottom", liveText: false });

  const failing = await context.newPage();
  await openS(failing);
  await failing.evaluate(() => ((window as any).__fail = true));
  await live(failing).click();
  await expect(failing.getByText("Couldn't save the pill's look: disk full")).toBeVisible();
  await go(failing, "Understand");
  await go(failing, "Listen");
  await expect(live(failing)).toBeChecked();
});
