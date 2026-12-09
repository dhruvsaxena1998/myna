import { expect, test } from "./coverage";
import { fakeTauri, MODELS } from "./tauri";

// Setup (story 02) up to the voice typing key step: the recorder there is built as Listen's is (#505).
async function toKey(page: import("@playwright/test").Page) {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: false, audio: "allowed", input: false }));
  await fakeTauri(page, `{ models_list: () => ${MODELS}, voice_set: () => {}, meeting_set: () => {}, voice_pause: () => {} }`);
  await page.goto("/onboarding");
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("heading", { name: "Allow access" })).toBeVisible();
}

test("AC81: Allow access asks for Accessibility and Input Monitoring when voice typing or meeting notes is chosen", async ({ page }) => {
  await toKey(page);
  for (const name of ["Accessibility", "Input Monitoring"]) await expect(page.getByRole("listitem").filter({ hasText: name })).toHaveCount(1);
  await expect(page.getByText("For Accessibility and Input Monitoring, switch Myna on in System Settings, then come back.")).toBeVisible(); // trial 2 C163
  // No warning here, so the row keeps its own button (Q41).
  await expect(page.getByText("Input Monitoring is required so Myna can hear your shortcut.")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Open System Settings for Input Monitoring" })).toBeVisible();
});

test("AC60: a modifier-only pick saves and clears the error a refused pick left (trial 1 C61)", async ({ page }) => {
  await toKey(page);
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("heading", { name: "Your voice typing key" })).toBeVisible();
  await page.getByRole("button", { name: /^Dictate shortcut: / }).click();
  await page.keyboard.press("KeyA");
  await expect(page.getByText("Add ⌘, ⌥ or ⌃, so the key still types normally.")).toBeVisible();
  await page.keyboard.down("Control");
  await page.keyboard.down("Alt");
  await page.keyboard.up("Alt");
  await page.keyboard.up("Control");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Left Control Left Option" })).toHaveText("⌃⌥");
  await expect(page.getByText("Add ⌘, ⌥ or ⌃, so the key still types normally.")).toHaveCount(0);
  const sets = await page.evaluate(() => (window as any).__calls.filter((x: any) => x[0] === "voice_set").map((x: any) => x[1].voice.key));
  expect(sets.at(-1)).toBe("LCtrl+LAlt");
});
