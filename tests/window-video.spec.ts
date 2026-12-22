import { expect, test } from "./coverage";
import { fakeTauri } from "./tauri";
import { buttonNames, calls, emit, hud, norm, openPill, slot } from "./pill-fixture";

const PIC = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
const recording = { started: Date.now(), mic: null, words: "mic live" };

test("the picker shows a picture and a title for each window, and records the one clicked", async ({ page }) => {
  await page.setViewportSize({ width: 496, height: 340 });
  await fakeTauri(page, `{ video_pick: () => null, video_later: () => null }`);
  await page.goto("/picker");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.some((c: any) => c[0] === "plugin:event|listen" && c[1].event === "window-pick"))).toBe(true);
  const windows = Array.from({ length: 12 }, (_, i) => ({ id: i + 1, title: i < 2 ? "Arc" : `A very long window title that does not fit in its card ${i}`, preview: i === 2 ? null : PIC }));
  await emit(page, "window-pick", windows);
  await expect(page.getByRole("button", { name: /^Arc$/ })).toHaveCount(2);
  await expect(page.locator("img")).toHaveCount(11);
  await expect(page.getByText("No preview: minimised or hidden")).toHaveCount(1);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(496);
  await page.getByRole("button", { name: /card 11$/ }).click(); // the last one can be reached
  expect(await calls(page, "video_pick")).toEqual([{ window: 12 }]);
  await page.getByRole("button", { name: "No video" }).click();
  expect((await calls(page, "video_pick")).at(-1)).toEqual({ window: null });
  await page.getByRole("button", { name: "Close" }).click();
  expect(await calls(page, "video_later")).toHaveLength(1);
});

for (const hidden of [false, true]) {
  test(`an unanswered picker ${hidden ? "stays while the pill is hidden" : "goes after 30 seconds"}`, async ({ page }) => {
    await page.clock.install();
    await fakeTauri(page, `{ video_later: () => null, meeting_get: () => ({ on: true, key: "", show_pill: ${!hidden} }) }`);
    await page.goto("/picker");
    await expect.poll(() => page.evaluate(() => (window as any).__calls.some((c: any) => c[0] === "plugin:event|listen" && c[1].event === "window-pick"))).toBe(true);
    await emit(page, "window-pick", [{ id: 1, title: "Arc", preview: null }]);
    await expect.poll(() => calls(page, "meeting_get").then((c) => c.length)).toBeGreaterThan(0);
    await page.clock.runFor(31_000);
    expect(await calls(page, "video_later")).toHaveLength(hidden ? 0 : 1);
  });
}

test("the pill says when the video waits, pauses or can't run, and its window button brings the picker back", async ({ page }) => {
  await openPill(page, { more: "video_change: () => null," });
  await emit(page, "meeting", recording);
  await expect(hud(page)).toBeVisible();
  expect(await buttonNames(page)).not.toContain("Choose the window to record");
  const detail = async () => norm(await slot(page, "detail").textContent());
  for (const [video, says, button] of [
    [{ state: "pick" }, "Pick a window for video", true],
    [{ state: "recording" }, "mic live", true],
    [{ state: "paused" }, "Video paused: window hidden", true],
    [{ state: "denied" }, "Video needs Screen Recording", false],
    [{ state: "failed", error: "The disk is almost full." }, "Video stopped: The disk is almost full.", false],
  ] as const) {
    await emit(page, "window-video", video);
    await expect.poll(detail).toBe(says);
    expect((await buttonNames(page)).includes("Choose the window to record")).toBe(button);
  }
  await emit(page, "window-video", { state: "paused" });
  await emit(page, "meeting", { ...recording, mic: "muted", words: "Muted" });
  await expect.poll(detail).toBe("Muted · Video paused: window hidden");
  await page.getByRole("button", { name: "Choose the window to record" }).click();
  expect(await calls(page, "video_change")).toHaveLength(1);
  await emit(page, "window-video", { state: "none" });
  await expect.poll(detail).toBe("Muted");
});

test("turning the video on saves it and asks for Screen Recording, whose row then shows", async ({ page }) => {
  await fakeTauri(page, `{ storage_status: () => "/tmp/Myna", models_list: () => [], meeting_get: () => ({ on: true, key: "" }), meeting_set: () => null }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Meeting notes" }).click();
  await expect(page.getByText("Screen Recording", { exact: true })).toBeHidden();
  const sw = page.getByRole("switch", { name: "Record the call’s window" });
  await expect(sw).not.toBeChecked();
  await sw.click();
  await expect.poll(() => calls(page, "permission_ask")).toEqual([{ kind: "screen" }]);
  expect((await calls(page, "meeting_set")).at(-1).notes.video).toBe(true);
  await expect(page.getByText("Screen Recording", { exact: true })).toBeVisible();
  await expect(page.getByText("Switch Myna on in System Settings, then quit and reopen Myna.")).toBeVisible();
});
