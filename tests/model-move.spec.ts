import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// #491: after the move to GGUF Parakeet v3, the speech-to-text lists of Settings offer to delete the older ONNX files.
const model = (id: string, extra = {}) => ({
  id, name: id, vendor: "NVIDIA", desc: `${id} description`, acc: 4, spd: 4, default: false,
  size: 670_479_942, min_macos: 0, repo: "r", revision: "x".repeat(40), files: [{}], system: false, runtime: false, installed: true, needs: null, ...extra,
});
const cat = JSON.stringify([model("onnx-v3", { name: "Parakeet TDT v3 (ONNX)", runtime: true }), model("gguf-v3", { name: "Parakeet TDT v3", default: true, size: 739_508_576 })]);
const LINE = "Parakeet v3 now runs on the faster engine. Delete the older version to free 710 MB?";

// `offer`: what model_moves answers (null: it fails); `extra` handlers replace the defaults.
async function fake(page: Page, offer: { open: boolean } | null, extra = "") {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna",
    meeting_get: () => ({ on: true, key: "Ctrl+Alt+KeyM", keep_teams: false }),
    models_list: () => { const c = ${cat}; return [{ id: "stt", active: "gguf-v3", models: c }, { id: "diar", active: null, models: [] }, { id: "meeting_stt", active: "gguf-v3", models: c }]; },
    model_select: () => null,
    model_moves: () => { if (window.__offer === undefined) window.__offer = ${JSON.stringify(offer)}; if (window.__offer === null) throw "Couldn't read the move: locked"; return window.__offer.gone ? [] : [{ from: "onnx-v3", to: "gguf-v3", name: "Parakeet v3", open: window.__offer.open, frees: 709825110 }]; },
    model_move_keep: () => { window.__offer.open = false; },
    model_delete: () => { window.__offer.gone = true; return "gguf-v3"; },
    ${extra}
  }`);
}

async function voiceTyping(page: Page, offer: { open: boolean } | null, extra = "") {
  await fake(page, offer, extra);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Understand" }).click();
  await page.getByRole("button", { name: "All models" }).click();
}

const row = (page: Page, name: string) => page.getByRole("listitem").filter({ has: page.getByRole("radio", { name: `Use ${name}` }) });
const line = (page: Page) => page.locator(".move");
const calls = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);

// AC18
test("the voice typing and meeting notes lists each show the line, with Delete and Keep", async ({ page }) => {
  await voiceTyping(page, { open: true });
  await expect(line(page)).toHaveText(new RegExp(`^${LINE.replace("?", "\\?")}\\s*Delete\\s*Keep$`));
  await expect(line(page).getByRole("button", { name: "Delete" })).toBeVisible();
  await expect(line(page).getByRole("button", { name: "Keep" })).toBeVisible();
  await page.getByRole("option", { name: "Meeting notes" }).click();
  await page.locator(".row", { hasText: "Speech-to-text model" }).getByRole("button", { name: "All models" }).click();
  await expect(page.getByRole("radiogroup", { name: "Meeting notes speech-to-text model" })).toBeVisible();
  await expect(line(page)).toContainText(LINE);
});

// AC18
test("with no offer, or when the offer can't be read, the list shows no line and reads as before", async ({ page }) => {
  for (const offer of [{ gone: true, open: false }, null]) {
    await voiceTyping(page, offer);
    await expect(page.getByRole("radio", { name: "Use Parakeet TDT v3 (ONNX)" })).toBeVisible();
    await expect(line(page)).toHaveCount(0);
    await expect(row(page, "Parakeet TDT v3 (ONNX)")).toContainText("NVIDIA · 670 MB");
    await expect(row(page, "Parakeet TDT v3 (ONNX)").getByRole("button", { name: "Remove Parakeet TDT v3 (ONNX)" })).toBeVisible();
  }
});

// AC18: onboarding's list never asks for the offer.
test("the speech-to-text list of onboarding shows no line and reads as before", async ({ page }) => {
  await fake(page, { open: true }, "voice_set: () => null, meeting_set: () => null");
  await page.goto("/onboarding");
  for (let i = 0; i < 2 && !(await page.getByRole("heading", { name: "Speech models" }).isVisible()); i++) {
    await page.getByRole("button", { name: /^(Continue|Next)$/ }).click();
  }
  await expect(page.getByRole("heading", { name: "Speech models" })).toBeVisible();
  await expect(row(page, "Parakeet TDT v3 (ONNX)")).toContainText("NVIDIA · 670 MB");
  await expect(line(page)).toHaveCount(0);
  expect(await calls(page, "model_moves")).toEqual([]);
});

// AC19
test("Keep closes the line and keeps the older row", async ({ page }) => {
  await voiceTyping(page, { open: true });
  await line(page).getByRole("button", { name: "Keep" }).click();
  expect(await calls(page, "model_move_keep")).toEqual([{ from: "onnx-v3" }]);
  await expect(line(page)).toHaveCount(0);
  await expect(row(page, "Parakeet TDT v3 (ONNX)")).toContainText("Older version · 670 MB");
  expect(await calls(page, "model_delete")).toEqual([]);
});

// AC20 (the UI part)
test("Delete on the line deletes the older model at once and closes the line", async ({ page }) => {
  await voiceTyping(page, { open: true });
  await line(page).getByRole("button", { name: "Delete" }).click();
  expect(await calls(page, "model_delete")).toEqual([{ id: "onnx-v3", task: "stt" }]);
  await expect(line(page)).toHaveCount(0);
});

// AC21
test("a Delete on the line that fails keeps the line and shows why", async ({ page }) => {
  await voiceTyping(page, { open: true }, `model_delete: () => { throw "Couldn't remove Parakeet TDT v3 (ONNX): Permission denied" }`);
  await line(page).getByRole("button", { name: "Delete" }).click();
  await expect(line(page)).toContainText(LINE);
  await expect(line(page)).toContainText("Couldn't remove Parakeet TDT v3 (ONNX): Permission denied");
});

// AC22
test("after the move the older row reads Older version, can be picked, and its Delete asks first and closes the line", async ({ page }) => {
  await voiceTyping(page, { open: true });
  const older = row(page, "Parakeet TDT v3 (ONNX)");
  await expect(older).toContainText("Older version · 670 MB");
  await expect(older.getByRole("radio")).toBeEnabled();
  await older.getByRole("button", { name: "Delete Parakeet TDT v3 (ONNX)" }).click();
  expect(await calls(page, "model_delete")).toEqual([]);
  await older.getByRole("button", { name: /^Delete Parakeet TDT v3 \(ONNX\), 670 MB/ }).click();
  expect(await calls(page, "model_delete")).toEqual([{ id: "onnx-v3", task: "stt" }]);
  await expect(line(page)).toHaveCount(0);
});

// AC22: the row is marked while the files are on disk, also once the line is closed.
test("once the line is closed the older row still reads Older version", async ({ page }) => {
  await voiceTyping(page, { open: false });
  await expect(row(page, "Parakeet TDT v3 (ONNX)")).toContainText("Older version · 670 MB");
  await expect(line(page)).toHaveCount(0);
});
