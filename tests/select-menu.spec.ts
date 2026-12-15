import { expect, test } from "./coverage";
import { fakeTauri } from "./tauri";

// Every <select class="select"> opens the app's own menu (src/lib/SelectMenu.svelte), not the native one.
test.beforeEach(async ({ page }) => {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => [],
    pill_look_get: () => ({ style: "capsule", place: "top" }), pill_look_set: () => {},
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Listen" }).click();
});

test("clicking a dropdown opens the app's menu, with the current choice ticked", async ({ page }) => {
  await page.getByLabel("Style").click();
  const menu = page.getByRole("listbox", { name: "Style" });
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("option", { selected: true })).toHaveText("Capsule");
  await menu.getByRole("option", { name: "Waveform" }).click();
  await expect(menu).toBeHidden();
  await expect(page.getByLabel("Style")).toHaveValue("wave");
  await expect(page.getByRole("img", { name: /^Preview: Waveform pill/ })).toBeVisible();
});

test("the menu works from the keyboard and Escape keeps the old choice", async ({ page }) => {
  const style = page.getByLabel("Style");
  await style.focus();
  await page.keyboard.press("ArrowDown");
  const menu = page.getByRole("listbox", { name: "Style" });
  await expect(menu).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(style).toBeFocused();
  await expect(style).toHaveValue("capsule");
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(style).not.toHaveValue("capsule");
});

test("pressing the dropdown again only closes its menu, and press, drag, let go picks a row", async ({ page }) => {
  const style = page.getByRole("combobox", { name: "Style" }), menu = page.getByRole("listbox", { name: "Style" });
  await style.click();
  await expect(menu).toBeVisible();
  const opens = page.evaluate(() => new Promise<number>((done) => { let n = 0; document.querySelector(".menu")!.addEventListener("toggle", (e: any) => e.newState === "open" && n++); setTimeout(() => done(n), 400); }));
  await style.dispatchEvent("mousedown", { button: 0 }); // a second press on the select itself, wherever the menu sits
  await expect(menu).toBeHidden();
  expect(await opens).toBe(0); // it didn't shut and open again in the one press
  const box = (await style.boundingBox())!;
  await page.mouse.move(box.x + 10, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(...(await menu.getByRole("option", { name: "Waveform" }).boundingBox().then((b) => [b!.x + 20, b!.y + b!.height / 2] as const)), { steps: 4 });
  await page.mouse.up();
  await expect(menu).toBeHidden();
  await expect(style).toHaveValue("wave");
});
