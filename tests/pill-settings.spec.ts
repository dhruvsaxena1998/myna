import { expect, test } from "./coverage";
import { fakeTauri } from "./tauri";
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
  expect(before[0]!.height).toBe(128); // a fixed height, whatever the style (the stage keeps its height, #579 grows it)
  await page.getByLabel("Style").selectOption("wave");
  await page.getByLabel("Position").selectOption("bottom-right");
  await expect(page.getByRole("img", { name: "Preview: Waveform pill, Bottom right" })).toBeVisible();
  const sets = await page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "pill_look_set").map((c: any) => c[1]));
  expect(sets).toEqual([{ style: "wave", place: "top" }, { style: "wave", place: "bottom-right" }]);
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
