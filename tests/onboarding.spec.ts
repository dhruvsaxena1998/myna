import { expect, test } from "./coverage";
import { fakeTauri, MODELS } from "./tauri";

// Setup (story 02) up to the voice typing key step: the recorder there is built as Listen's is (#505).
async function toKey(page: import("@playwright/test").Page, more = "") {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: false, audio: "allowed", input: false }));
  await fakeTauri(page, `{ models_list: () => ${MODELS}, voice_set: () => {}, meeting_set: () => {}, voice_pause: () => {}, ${more} }`);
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
  await expect(page.getByRole("button", { name: "Dictate shortcut: Left Control Left Option" })).toHaveText("⌃L⌥L");
  await expect(page.getByText("Add ⌘, ⌥ or ⌃, so the key still types normally.")).toHaveCount(0);
  const sets = await page.evaluate(() => (window as any).__calls.filter((x: any) => x[0] === "voice_set").map((x: any) => x[1].voice.key));
  expect(sets.at(-1)).toBe("LCtrl+LAlt");
});

test("AC91: the last step shows right ⌥ with its R (Q51)", async ({ page }) => {
  await toKey(page, `voice_get: () => ({ on: true, key: "RAlt", clean: null, mode: "hold", paste: "clipboard" })`);
  const done = page.getByRole("heading", { name: "You’re set" });
  for (let i = 0; i < 6 && !(await done.isVisible()); i++) await page.getByRole("button", { name: "Continue" }).click();
  const line = page.locator(".desc", { hasText: "Click into any text field, hold" });
  await expect(line.locator("kbd")).toHaveText(["⌥R"]);
  expect(await line.ariaSnapshot()).toContain("Click into any text field, hold Right Option and talk."); // C610: the name inline, as text
});

test("Trial 5 C411: a stored Tap mode gets the Hold wording, since every key is held now (Q45)", async ({ page }) => {
  await toKey(page, `voice_get: () => ({ on: true, key: "Alt", clean: null, mode: "tap", paste: "clipboard" })`);
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("heading", { name: "Your voice typing key" })).toBeVisible();
  await expect(page.getByText(/^Click the box, hold your key, say “.+”, then let go\.$/)).toBeVisible();
  await expect(page.getByText(/press it again/)).toHaveCount(0);
  const done = page.getByRole("heading", { name: "You’re set" });
  for (let i = 0; i < 3 && !(await done.isVisible()); i++) await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByText(/^Click into any text field, hold .+ and talk\.$/)).toBeVisible();
});

// #517 AC56: the pill's rebuild keeps the `dictation` event the key test listens for.
test("a listening event marks the key test as heard", async ({ page }) => {
  await toKey(page);
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("heading", { name: "Your voice typing key" })).toBeVisible();
  await expect(page.getByText("Waiting for your key…")).toBeVisible();
  await page.evaluate(() => (window as any).__emit("dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 }));
  await expect(page.getByText("Myna heard your key.")).toBeVisible();
});
