import { expect, test, type Locator, type Page } from "./coverage";
import { fakeTauri } from "./tauri";
import { rectHolds } from "./pill-frame";
import { box, frames, hud, instrument, lastFrame, openPill } from "./pill-fixture";

// `meeting_set` fails for Ctrl+Alt+N, like a save that couldn't be written, for a key with fn, and for a key a voice typing shortcut has (the backend's message). Asking for System Audio allows it.
// `extra` adds or replaces handlers; `addon_get` can answer late, to show the page waits for it.
async function open(page: Page, notes: { on: boolean; key: string; keep_teams?: boolean; keep_meet?: boolean } = { on: false, key: "Ctrl+Alt+KeyM" }, audio = "allowed", addon = { connected: false, code: "MYNA-4F7Q-K2" }, extra = "", late = 0) {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => [],
    meeting_get: () => (${JSON.stringify(notes)}),
    addon_get: () => new Promise((ok) => setTimeout(() => ok(${JSON.stringify(addon)}), ${late})),
    addon_disconnect: () => "MYNA-NEW1-23", addon_folder: () => {}, text_copy: () => {}, voice_pause: () => {},
    meeting_set: ({ notes }) => {
      if (notes.key === "Ctrl+Alt+KeyN") throw "Couldn't save meeting notes' settings: disk full";
      if (notes.key.startsWith("Fn+")) throw notes.key + " can't be a shortcut.";
      if (notes.key === "Alt+Space") throw "Option Space is already the Dictate shortcut. Pick another key.";
      if (notes.key === "Ctrl+Shift+KeyC") throw "Control Shift C is already the Dictate with cleanup shortcut. Pick another key.";
    },
    permissions_state: () => ({ ...(window.__perms ??= { mic: "allowed", ax: true, audio: ${JSON.stringify(audio)}, input: true }) }),
    permission_ask: ({ kind }) => { if (kind === "audio" && window.__perms.audio === "ask") window.__perms.audio = "allowed"; },
    ${extra}
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Meeting notes" }).click();
}
const calls = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);
const shortcut = (page: Page) => page.getByRole("button", { name: /^Recording shortcut: / });
const heights = (loc: Locator) => loc.evaluateAll((els) => els.map((e) => e.getBoundingClientRect().height));

test("off by default: just the switch, and turning it on saves and shows the shortcut", async ({ page }) => {
  await open(page);
  const sw = page.getByRole("switch", { name: "Use meeting notes" });
  await expect(sw).not.toBeChecked();
  await expect(page.getByText("Recording shortcut")).toBeHidden();
  await expect(page.getByRole("heading", { level: 2 }).filter({ hasNotText: "Meeting notes" })).toHaveCount(0);
  await sw.click();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  expect(await calls(page, "meeting_set")).toEqual([{ notes: { on: true, key: "Ctrl+Alt+KeyM" } }]);
  await expect(page.getByText("Works from any app, even when the window is closed.")).toBeVisible();
});

test("Keep my voice when muted: the Teams switch is off and disabled until the add-on is connected, then it saves with the other settings", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM", keep_teams: true });
  await expect(page.getByText("What you say while muted is left out of the notes, unless you turn on the app here.")).toBeVisible();
  const keep = page.getByRole("switch", { name: "Keep my voice when muted in Microsoft Teams on the web" });
  await expect(keep).toBeDisabled();
  await expect(keep).not.toBeChecked(); // saved on, but it can't work yet
  await expect(page.getByText("Needs the browser add-on. Connect it below.")).toHaveCount(2);
  await emit(page, "addon-status", true);
  await expect(keep).toBeEnabled();
  await expect(keep).toBeChecked();
  await expect(page.getByText("Myna sees your mute button through the browser add-on.")).toHaveCount(2);
  await keep.click();
  await expect(keep).not.toBeChecked();
  expect((await calls(page, "meeting_set")).at(-1)).toEqual({ notes: { on: true, key: "Ctrl+Alt+KeyM", keep_teams: false } });
});

test("Keep my voice when muted: the Meet switch has its own setting, off and disabled until the add-on is connected", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM", keep_teams: true, keep_meet: false }, "allowed", { connected: true, code: "C" });
  const meet = page.getByRole("switch", { name: "Keep my voice when muted in Google Meet" });
  await expect(meet).toBeEnabled();
  await expect(meet).not.toBeChecked();
  await meet.click();
  await expect(meet).toBeChecked();
  expect((await calls(page, "meeting_set")).at(-1)).toEqual({ notes: { on: true, key: "Ctrl+Alt+KeyM", keep_teams: true, keep_meet: true } });
  await emit(page, "addon-status", false);
  await expect(meet).toBeDisabled();
  await expect(meet).not.toBeChecked();
});

test("a failed save of the Teams switch shows under its own group", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM", keep_teams: false }, "allowed", { connected: true, code: "C" }, `meeting_set: () => { throw "Couldn’t save meeting notes: database is locked"; }`);
  const keep = page.getByRole("switch", { name: "Keep my voice when muted in Microsoft Teams on the web" });
  await keep.click();
  const group = page.getByRole("region", { name: "Keep my voice when muted" });
  await expect(group.getByText("Couldn’t save meeting notes: database is locked")).toBeVisible();
  await expect(keep).not.toBeChecked();
  await expect(page.getByRole("region", { name: "Meeting notes" }).getByText("database is locked")).toHaveCount(0);
});

test("the recorder: click, press keys, and the shortcut is saved; Esc cancels; the shortcuts are paused meanwhile", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeFocused();
  await expect(page.getByText("Press the key or keys you want to use. Esc cancels.")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  expect(await calls(page, "voice_pause")).toEqual([{ paused: true }, { paused: false }]);
  expect(await calls(page, "meeting_set")).toEqual([]);
  await shortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyK");
  await expect(page.getByRole("button", { name: "Recording shortcut: Control Option K" })).toHaveText("⌃⌥K");
  expect((await calls(page, "meeting_set")).at(-1)).toEqual({ notes: { on: true, key: "Ctrl+Alt+KeyK" } });
});

test("the shortcut can be removed, and No shortcut means an empty key", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  const x = page.getByRole("button", { name: "Remove the Recording shortcut" });
  const row = page.getByRole("listitem").filter({ hasText: "Recording shortcut" });
  const before = (await heights(row))[0];
  await x.click();
  expect((await calls(page, "meeting_set")).at(-1)).toEqual({ notes: { on: true, key: "" } });
  await expect(page.getByRole("button", { name: "Set the Recording shortcut" })).toHaveText("Set key");
  await expect(x).toBeHidden();
  expect((await heights(row))[0]).toBe(before);
});

test("a save that fails says so and the old key stays", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyN");
  await expect(page.getByText("Couldn't save meeting notes' settings: disk full")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
});

test("a key a voice typing shortcut uses is refused with the backend’s message, and the old key stays", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await page.keyboard.press("Alt+Space");
  await expect(page.getByText("Option Space is already the Dictate shortcut. Pick another key.")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  await expect(shortcut(page)).toBeFocused();
  await shortcut(page).click();
  await page.keyboard.press("Control+Shift+KeyC");
  await expect(page.getByText("Control Shift C is already the Dictate with cleanup shortcut. Pick another key.")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
});

test("fn alone is refused with a clear message", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await emit(page, "voice-fn", true);
  await emit(page, "voice-fn", false);
  await expect(page.getByText("fn alone can’t start meeting notes. Add another key with it.")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  expect(await calls(page, "meeting_set")).toEqual([]);
});

test("AC57: modifiers alone are refused with a clear message; one modifier alone does nothing", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await page.keyboard.press("Control");
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeVisible();
  await expect(page.getByText(/Hold two or more|Modifiers alone/)).toHaveCount(0);
  await page.keyboard.down("Control");
  await page.keyboard.down("Alt");
  await page.keyboard.up("Alt");
  await page.keyboard.up("Control");
  await expect(page.getByText("Modifiers alone can’t start meeting notes. Add another key with them.")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  expect(await calls(page, "meeting_set")).toEqual([]);
  expect(await calls(page, "voice_pause")).toEqual([{ paused: true }, { paused: false }]);
});

test("AC57: fn with a modifier is refused as modifiers alone, and a key pressed with fn is refused by the save", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await shortcut(page).click();
  await emit(page, "voice-fn", true);
  await page.keyboard.press("Control");
  await emit(page, "voice-fn", false);
  await expect(page.getByText("Modifiers alone can’t start meeting notes. Add another key with them.")).toBeVisible();
  await shortcut(page).click();
  await emit(page, "voice-fn", true);
  await page.keyboard.press("Alt+KeyM");
  await expect(page.getByText("Fn+Alt+KeyM can't be a shortcut.")).toBeVisible();
  await expect(shortcut(page)).toHaveText("⌃⌥M");
  expect(await calls(page, "meeting_set")).toEqual([{ notes: { on: true, key: "Fn+Alt+KeyM" } }]);
});

test("System Audio shows on the page once notes are on, and Allow asks macOS", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "ask");
  const row = page.getByRole("listitem").filter({ hasText: "Screen & System Audio Recording" });
  await expect(row).toContainText("So Myna can hear the other people on a call.");
  await row.getByRole("button", { name: "Allow Screen & System Audio Recording" }).click();
  await expect(row).toContainText("Allowed");
  expect(await calls(page, "permission_ask")).toEqual([{ kind: "audio" }]);
});

test("System Audio says plainly when Myna can't check it, in its one description, and offers System Settings", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "unknown");
  const row = page.getByRole("listitem").filter({ hasText: "Screen & System Audio Recording" });
  await expect(row).toContainText("Myna can’t check this one. Your Mac asks the first time you record a meeting.");
  await expect(row).not.toContainText("So Myna can hear the other people on a call.");
  await expect(row).not.toContainText("Allowed");
  await expect(row.getByRole("button", { name: "Open System Settings for Screen & System Audio Recording" })).toBeVisible();
});

test("AC81: with a key, Accessibility and Input Monitoring join Microphone and System Audio; without one, they don't", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: false, audio: "allowed", input: false }));
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  const group = page.getByRole("region", { name: "Permissions" });
  for (const name of ["Microphone", "Accessibility", "Input Monitoring", "Screen & System Audio Recording"]) await expect(group.getByRole("listitem").filter({ hasText: name, hasNotText: "is required" })).toHaveCount(1);
  await expect(group.getByRole("listitem").filter({ hasText: "Input Monitoring", hasNotText: "is required" }).getByRole("button")).toHaveCount(0); // Q41
  await expect(group.getByText("Input Monitoring is required so Myna can hear your shortcut.")).toBeVisible(); // Q38
  await group.getByRole("button", { name: "Open Input Monitoring Settings" }).click();
  expect(await calls(page, "permission_ask")).toEqual([{ kind: "input" }]);
  await open(page, { on: true, key: "" });
  await expect(page.getByRole("region", { name: "Permissions" }).getByRole("listitem")).toHaveCount(2);
});

test("AC89: with a key, Accessibility's reason is the shortcut, not the paste (Q40)", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  await expect(page.getByRole("region", { name: "Permissions" }).getByRole("listitem").filter({ hasText: /^Accessibility/ })).toContainText("So Myna can hear your shortcut.");
});

test("Permissions: each one description on one 60px row, and no help line", async ({ page }) => {
  for (const audio of ["allowed", "ask", "unknown"]) {
    await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, audio);
    const group = page.getByRole("region", { name: "Permissions" });
    const rows = group.getByRole("listitem");
    await expect(rows).toHaveCount(4);
    await expect(group.locator(".desc")).toHaveCount(4);
    expect(await heights(rows)).toEqual([60, 60, 60, 60]);
    await expect(group.locator(".help")).toHaveCount(0);
    await page.goto("about:blank");
  }
});

test("no permission rows while notes are off", async ({ page }) => {
  await open(page, { on: false, key: "Ctrl+Alt+KeyM" }, "denied");
  await expect(page.getByText("Screen & System Audio Recording")).toBeHidden();
});

const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);

test("the recording pill says Muted or Mic live, mirrored from Teams, only while mirroring", async ({ page }) => {
  await fakeTauri(page, `{}`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting", { started: Date.now(), mic: "live", words: "Mic live · mirrored from Teams" });
  await expect(pill).toContainText("Mic live · mirrored from Teams");
  await emit(page, "meeting", { started: Date.now(), mic: "muted", words: "Muted · mirrored from Teams" });
  await expect(pill).toContainText("Muted · mirrored from Teams");
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await expect(pill).toHaveText(/Recording\s*Mic live\s*\d+:\d+/);
});

test("the recording pill shows Recording, the timer and Mic live, and goes when it stops", async ({ page }) => {
  await fakeTauri(page, `{}`);
  await page.clock.install({ time: 100_000 });
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await expect(pill).toBeHidden();
  await emit(page, "meeting", { started: 100_000 - 65_000, mic: null, words: "Mic live" });
  await expect(pill).toHaveText(/Recording\s*Mic live\s*1:05/);
  await page.clock.runFor(1000);
  await expect(pill).toHaveText(/Recording\s*Mic live\s*1:06/);
  await emit(page, "meeting", { started: null });
  await expect(pill).toBeHidden();
});

test("the hidden pill is a row-height pill with the glyph, and a click opens it", async ({ page }) => {
  await fakeTauri(page, `{}`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await pill.getByRole("button", { name: "Hide recording pill" }).click();
  await expect(pill.locator("[data-slot=indicator] [data-kind=glyph]")).toBeVisible(); // only the glyph shows
  await expect(pill.getByRole("button")).toHaveCount(0);
  await expect(pill).not.toContainText("Recording"); // the word is for screen readers, in the status element
  expect((await pill.boundingBox())!.height).toBeCloseTo(40, 0); // today's upright bubble is gone
  await pill.click();
  await expect(pill).toContainText("Mic live");
  await expect(pill).toContainText("Recording");
});

test("a drag on a meeting pill moves the window as today", async ({ page }) => {
  await fakeTauri(page, `{ pill_frame: () => null }`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live" });
  await expect(pill).toContainText("Recording");
  const box = (await pill.boundingBox())!;
  await page.mouse.move(box.x + 20, box.y + 10);
  await page.mouse.down();
  await page.mouse.move(box.x + 60, box.y + 10);
  await page.mouse.up();
  expect(await calls(page, "plugin:window|start_dragging")).toHaveLength(1);
  expect(await calls(page, "pill_drag")).toEqual([]);
});

test("while the notes are being written the pill takes the mouse and a drag moves it", async ({ page }) => {
  await fakeTauri(page, `{}`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting-notes", { id: 7, state: "transcribing", progress: 0.3, error: null });
  await expect(pill).toContainText("Writing up notes");
  // pill.rs makes the window click-through outside these rects: none would let every press fall through to the app below.
  await expect.poll(async () => (await lastFrame(page))?.hits.length).toBe(1);
  const box = (await pill.boundingBox())!;
  await page.mouse.move(box.x + 20, box.y + 10);
  await page.mouse.down();
  await page.mouse.move(box.x + 60, box.y + 10);
  await page.mouse.up();
  expect(await calls(page, "plugin:window|start_dragging")).toHaveLength(1);
});

test("Stop on the recording pill asks once, so a stray click can't end the meeting, then stops it", async ({ page }) => {
  await fakeTauri(page, `{ call_stop: () => {} }`);
  await page.clock.install({ time: 100_000 });
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting", { started: 100_000, mic: null, words: "Mic live" });
  await pill.getByRole("button", { name: "Stop recording" }).click();
  expect(await calls(page, "call_stop")).toEqual([]);
  await expect(pill.getByRole("button", { name: "Stop recording now" })).toHaveText("Stop?");
  await page.clock.runFor(3500); // not confirmed: it goes back
  await expect(pill.getByRole("button", { name: "Stop recording", exact: true })).toBeVisible();
  await pill.getByRole("button", { name: "Stop recording", exact: true }).click();
  await pill.getByRole("button", { name: "Stop recording now" }).click();
  expect(await calls(page, "call_stop")).toHaveLength(1);
});

test("Pause on the recording pill pauses it, says Paused, and Resume picks it back up", async ({ page }) => {
  await fakeTauri(page, `{ meeting_pause: () => {} }`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  const started = Date.now();
  await emit(page, "meeting", { started, mic: null, words: "Mic live" });
  await pill.getByRole("button", { name: "Pause recording" }).click();
  expect(await calls(page, "meeting_pause")).toEqual([{ paused: true }]);
  await expect(pill).toHaveText(/Paused\s*\d+:\d+/);
  await emit(page, "meeting", { started, mic: "paused", words: "Paused" }); // the backend confirms
  await pill.getByRole("button", { name: "Resume recording" }).click();
  expect(await calls(page, "meeting_pause")).toEqual([{ paused: true }, { paused: false }]);
  await expect(pill).toContainText("Recording");
});

test("after Stop the pill shows the notes being written with progress, then Notes saved, which goes away", async ({ page }) => {
  await fakeTauri(page, `{}`);
  await page.clock.install({ time: 100_000 });
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting-notes", { id: 7, state: "transcribing", progress: 0, error: null });
  await expect(pill).toHaveText(/Writing up notes\s*0%/);
  await emit(page, "meeting-notes", { id: 7, state: "transcribing", progress: 0.42, error: null });
  await expect(pill).toHaveText(/Writing up notes\s*42%/);
  await emit(page, "meeting-notes", { id: 7, state: "done", progress: 1, error: null });
  await expect(pill).toContainText("Notes saved");
  await page.clock.runFor(7500);
  await expect(pill).toBeVisible();
  await page.clock.runFor(1000);
  await expect(pill).toBeHidden();
});

test("Open on Notes saved opens the meeting, and the dismiss button just closes it", async ({ page }) => {
  await fakeTauri(page, `{ meeting_open: () => {} }`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  await emit(page, "meeting-notes", { id: 7, state: "done", progress: 1, error: null });
  await page.getByRole("button", { name: "Open" }).click();
  expect(await calls(page, "meeting_open")).toEqual([{ id: 7 }]);
  await expect(page.locator(".spot.on .hud")).toBeHidden();
  await emit(page, "meeting-notes", { id: 8, state: "done", progress: 1, error: null });
  await page.getByRole("button", { name: "Dismiss" }).click();
  await expect(page.locator(".spot.on .hud")).toBeHidden();
  expect(await calls(page, "meeting_open")).toHaveLength(1);
});

test("a failure says why and stays; Try again asks the backend and the pill follows its progress", async ({ page }) => {
  await fakeTauri(page, `{ meeting_retry: () => {} }`);
  await page.clock.install({ time: 100_000 });
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  await emit(page, "meeting-notes", { id: 7, state: "failed", progress: 0, error: "Download Parakeet v3 in Settings › Speech models" });
  await expect(pill).toContainText("Couldn’t write up notes");
  await expect(pill).toContainText("Download Parakeet v3 in Settings › Speech models");
  await expect(pill.getByRole("button", { name: "Try again" })).toBeVisible();
  await page.clock.runFor(60_000);
  await expect(pill).toBeVisible();
  await pill.getByRole("button", { name: "Try again" }).click();
  expect(await calls(page, "meeting_retry")).toEqual([{ id: 7 }]);
  await emit(page, "meeting-notes", { id: 7, state: "transcribing", progress: 0, error: null });
  await expect(pill).toHaveText(/Writing up notes\s*0%/);
});

test("a failure because the pick can't be read offers Open, not Try again (AC84)", async ({ page }) => {
  await fakeTauri(page, `{ meeting_open: () => {}, meeting_retry: () => {} }`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  const pill = page.locator(".spot.on .hud");
  const error = "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up. The file is damaged.";
  await emit(page, "meeting-notes", { id: 7, state: "failed", progress: 0, error, unread_pick: true });
  await expect(pill).toContainText(error);
  await expect(pill.getByRole("button", { name: "Try again" })).toHaveCount(0);
  await pill.getByRole("button", { name: "Open" }).click();
  expect(await calls(page, "meeting_open")).toEqual([{ id: 7 }]);
  expect(await calls(page, "meeting_retry")).toEqual([]);
});

test("a retry the backend refuses shows its reason", async ({ page }) => {
  await fakeTauri(page, `{ meeting_retry: () => { throw "That meeting isn't waiting to be tried again."; } }`);
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
  await emit(page, "meeting-notes", { id: 7, state: "failed", progress: 0, error: "x" });
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.locator(".spot.on .hud")).toContainText("That meeting isn't waiting to be tried again.");
});


test("Browser add-on: not connected shows the steps, connected flips live, Disconnect gives a new code", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  const group = page.getByRole("region", { name: "Browser add-on" });
  const status = group.getByRole("listitem").first();
  await expect(status).toContainText("Not connected");
  await expect(status).toContainText("Add it to Chrome to keep your voice when muted in Teams or Meet.");
  await expect(group).toContainText("MYNA-4F7Q-K2");
  const connect = group.getByRole("button", { name: "Connect" });
  await expect(connect).toHaveAttribute("aria-expanded", "false");
  const before = await status.boundingBox();
  const connectWidth = (await connect.boundingBox())!.width;
  await connect.click();
  await expect(connect).toHaveAttribute("aria-expanded", "true");
  await expect(group).toContainText("Load unpacked");
  await group.getByRole("button", { name: "Show folder" }).click();
  expect(await calls(page, "addon_folder")).toHaveLength(1);

  await emit(page, "addon-status", true);
  await expect(status).toContainText("Connected");
  await expect(status).not.toContainText("Not connected");
  await expect(status).toContainText("Sees when you’re muted in Teams or Meet, and who is talking.");
  await expect(group).not.toContainText("Load unpacked");
  // Connect and Disconnect swap words, not the row's height or the button's width.
  expect((await status.boundingBox())!.height).toBe(before!.height);
  expect((await group.getByRole("button", { name: "Disconnect" }).boundingBox())!.width).toBe(connectWidth);
  await group.getByRole("button", { name: "Disconnect" }).click();
  await expect(status).toContainText("Not connected");
  await expect(group).toContainText("MYNA-NEW1-23");
  expect(await calls(page, "addon_disconnect")).toHaveLength(1);
});

test("Browser add-on: the state is there on the first frame, read before the page paints", async ({ page }) => {
  // The add-on answers 600ms late; the Meeting notes page must not show until it has.
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "allowed", { connected: true, code: "MYNA-4F7Q-K2" }, "", 600);
  const group = page.getByRole("region", { name: "Browser add-on" });
  await expect(group.getByRole("listitem").first()).toContainText("Connected");
  await expect(group.locator(".mono")).toHaveText("MYNA-4F7Q-K2");
  expect(await calls(page, "addon_get")).toHaveLength(1);
  // Going away and back doesn't ask again and shows the state the page kept.
  await emit(page, "addon-status", false);
  await page.getByRole("option", { name: "Listen" }).click();
  await emit(page, "addon-status", true);
  await page.getByRole("option", { name: "Meeting notes" }).click();
  await expect(group.getByRole("listitem").first()).toContainText("Connected");
  expect(await calls(page, "addon_get")).toHaveLength(1);
});

test("Browser add-on: Status is one 60px row, connected or not, and has no selector version", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  const group = page.getByRole("region", { name: "Browser add-on" });
  const status = group.getByRole("listitem").first();
  expect(await heights(status)).toEqual([60]);
  await emit(page, "addon-status", true);
  await expect(status).toContainText("Connected");
  expect(await heights(status)).toEqual([60]);
  await expect(group).not.toContainText("selectors");
});

test("Browser add-on: Copy puts the code on the clipboard, and Copied doesn't move the row", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" });
  const group = page.getByRole("region", { name: "Browser add-on" });
  const row = group.getByRole("listitem").filter({ hasText: "Pairing code" });
  await expect(row).toContainText("Paste this into the add-on.");
  const box = (l: Locator) => l.evaluate((e) => JSON.stringify(e.getBoundingClientRect()));
  const copy = group.getByRole("button", { name: "Copy" });
  await row.scrollIntoViewIfNeeded(); // so the click doesn't scroll it
  const [rowBefore, btnBefore, codeBefore] = [await box(row), await box(copy), await box(group.locator(".mono"))];
  await copy.click();
  const copied = group.getByRole("button", { name: "Copied" });
  await expect(copied).toBeVisible();
  expect([await box(row), await box(copied), await box(group.locator(".mono"))]).toEqual([rowBefore, btnBefore, codeBefore]);
  expect(await calls(page, "text_copy")).toEqual([{ text: "MYNA-4F7Q-K2" }]);
});

test("Browser add-on: a failed read says why on the group's own line, and Copy has nothing to copy", async ({ page }) => {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "allowed", { connected: false, code: "" }, `addon_get: () => { throw "The add-on's folder is missing."; }`);
  const group = page.getByRole("region", { name: "Browser add-on" });
  await expect(group.getByText("The add-on's folder is missing.")).toBeVisible();
  await expect(group.getByRole("button", { name: "Copy" })).toBeDisabled();
});

test("Browser add-on: hidden while meeting notes are off", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("region", { name: "Browser add-on" })).toBeHidden();
});

test("Models: the speech-to-text model and Speaker diarization, with its model's name beside the title", async ({ page }) => {
  const model = (id: string, name: string, installed: boolean) => ({ id, name, vendor: "V", desc: "d", acc: 4, spd: 4, default: true, size: 500_000_000, min_macos: 0, repo: "r", revision: "x", files: [{}], system: false, runtime: false, installed, needs: null });
  const tasks = JSON.stringify([
    { id: "stt", active: "p", models: [model("p", "Model P", true)] },
    { id: "meeting_stt", active: "p", models: [model("p", "Model P", true)] },
    { id: "diar", active: "d", models: [model("d", "Model D", false)] },
  ]);
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "allowed", { connected: false, code: "C" }, `models_list: () => (${tasks})`);
  const group = page.getByRole("region", { name: "Models" });
  await expect(group.getByRole("listitem").filter({ hasText: "Speech-to-text model" })).toContainText("Model P · Installed · 500 MB");
  const diar = group.getByRole("listitem").filter({ hasText: "Speaker diarization" });
  await expect(diar).toContainText("Model D");
  await expect(diar).toContainText("Not downloaded · 500 MB");
  await expect(group.getByRole("listitem").filter({ hasText: "Transcribe with" })).toContainText("Nothing leaves this Mac.");
  expect(await heights(group.getByRole("listitem"))).toEqual([60, 60, 60, 60]); // the Endpoint row shows beside the Local model (#478 AC59)
  await diar.getByRole("button", { name: "All models" }).click();
  await expect(page.getByRole("heading", { name: "Speaker diarization", level: 1 })).toBeVisible();
});

// Story 16: the Summary group and its templates drill-in.
const OR = { id: 1, kind: "openrouter", name: "OpenRouter", url: "https://openrouter.ai/api/v1", has_key: true, off_device: true };
const SHIPPED = [{ id: "recap", name: "Recap", text: "Write a Recap.", shipped: "Write a Recap.", newer: false }, { id: "actions", name: "Action items", text: "My list.", shipped: "List them.", newer: true }];
async function summary(page: Page, prefs: object = {}) {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "allowed", undefined, `
    ai_get: () => ({ providers: [${JSON.stringify(OR)}], main: { provider: 1, model: "big", gone: false }, fast: null }),
    ai_models: () => [{ id: "big" }, { id: "small" }],
    summary_prefs_get: () => (${JSON.stringify({ auto: true, model: "main", gone: false, template: "recap", ...prefs })}),
    summary_prefs_set: () => {},
    summary_templates_get: () => (${JSON.stringify(SHIPPED)}),
    summary_templates_set: ({ templates }) => templates.map((t) => ({ ...t, shipped: t.id === "recap" ? "Write a Recap." : t.id === "actions" ? "List them." : null, newer: false })),`);
}

test("Summary: auto-run is on, the model uses Main with where text goes, and each change saves the whole group", async ({ page }) => {
  await summary(page);
  const group = page.getByRole("region", { name: "Summary" });
  const auto = group.getByRole("switch", { name: "Summarize when a meeting finishes" });
  await expect(auto).toBeChecked();
  await expect(group.getByText("Uses the Main model: big · OpenRouter")).toBeVisible();
  await expect(group.getByRole("img", { name: "Sends text off this Mac" })).toBeVisible();
  await auto.click();
  await group.getByRole("combobox", { name: "Summary model" }).selectOption("1|small");
  await expect(group.getByText("Uses the Main model")).toHaveCount(0);
  await group.getByRole("combobox", { name: "Template for new summaries" }).selectOption("actions");
  expect(await calls(page, "summary_prefs_set")).toEqual([
    { prefs: { auto: false, model: "main", gone: false, template: "recap" } },
    { prefs: { auto: false, model: "1|small", gone: false, template: "recap" } },
    { prefs: { auto: false, model: "1|small", gone: false, template: "actions" } },
  ]);
  await expect(group.getByText("Recap, Action items")).toBeVisible();
  await expect(group.getByText("Newer default")).toBeVisible();
});

test("Summary model: Not set after its provider went, never Main, and a gone model says so", async ({ page }) => {
  await summary(page, { model: "none" });
  const group = page.getByRole("region", { name: "Summary" });
  await expect(group.getByText("Not set: its provider was removed.")).toBeVisible();
  await expect(group.getByRole("combobox", { name: "Summary model" })).toHaveValue("none");
  await summary(page, { model: "1|old", gone: true });
  await expect(page.getByRole("region", { name: "Summary" }).getByText("No longer offered")).toBeVisible();
  await expect(page.getByRole("combobox", { name: "Summary model" })).toHaveValue("1|old");
});

test("Summary templates: a shipped one resets and offers its newer default; your own can be added, renamed and deleted", async ({ page }) => {
  await summary(page);
  await page.getByRole("button", { name: "Summary templates" }).click();
  await expect(page.getByRole("heading", { name: "Summary templates", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Edit Action items" }).click();
  await expect(page.getByText("A newer default is available")).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Name" })).toBeDisabled();
  await page.getByRole("button", { name: "Reset to default" }).click();
  await expect(page.getByRole("textbox", { name: "Instructions" })).toHaveValue("List them.");
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeDisabled();
  await page.getByRole("button", { name: "Summary templates" }).click(); // the breadcrumb
  await page.getByRole("button", { name: "Add template" }).click();
  await expect(page.getByRole("heading", { name: "New template", level: 1 })).toBeVisible();
  await page.getByRole("textbox", { name: "Name" }).fill("Hiring");
  await page.getByRole("textbox", { name: "Name" }).blur();
  await expect(page.getByRole("heading", { name: "Hiring", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Delete template" }).click();
  await expect(page.getByRole("heading", { name: "Summary templates", level: 1 })).toBeVisible();
  const saved = await calls(page, "summary_templates_set");
  expect(saved.at(-1).templates.map((t: { id: string }) => t.id)).toEqual(["recap", "actions"]);
  expect(saved[1].templates[2]).toMatchObject({ name: "New template", text: "Write a Recap." });
});

// Story 16: the Transcript cleanup group and its Cleanup instructions drill-in. The fake keeps what was saved, as the backend does.
async function cleanup(page: Page, prefs: object = {}) {
  await open(page, { on: true, key: "Ctrl+Alt+KeyM" }, "allowed", undefined, `
    ai_get: () => ({ providers: [${JSON.stringify(OR)}], main: { provider: 1, model: "big", gone: false }, fast: { provider: 1, model: "small", gone: false } }),
    ai_models: () => [{ id: "big" }, { id: "small" }],
    transcript_prefs_get: () => ({ ...(window.__tcl ??= ${JSON.stringify({ on: false, model: "fast", gone: false, prompt: "Fix it.", shipped: "Fix it.", newer: false, ...prefs })}) }),
    transcript_prefs_set: ({ prefs }) => { const p = prefs.prompt.trim() || prefs.shipped; window.__tcl = { ...prefs, prompt: p, newer: prefs.newer && p !== prefs.shipped }; },`);
}

test("Transcript cleanup: off by default; on shows the model, Uses Fast with where text goes, and the instructions row", async ({ page }) => {
  await cleanup(page);
  const group = page.getByRole("region", { name: "Transcript cleanup" });
  await expect(group.getByText("Transcripts stay exactly as Myna heard them.")).toBeVisible();
  await expect(group.getByRole("combobox", { name: "Cleanup model" })).toHaveCount(0);
  await group.getByRole("switch", { name: "Clean up transcripts with AI" }).click();
  await expect(group.getByText("The transcript has Show original.")).toBeVisible();
  await expect(group.getByText("Uses the Fast model: small · OpenRouter")).toBeVisible();
  await expect(group.getByRole("img", { name: "Sends text off this Mac" })).toBeVisible();
  await expect(group.getByText("The default.")).toBeVisible();
  await group.getByRole("combobox", { name: "Cleanup model" }).selectOption("1|big");
  await expect(group.getByText("Uses the Fast model")).toHaveCount(0);
  expect((await calls(page, "transcript_prefs_set")).map((c: any) => [c.prefs.on, c.prefs.model])).toEqual([[true, "fast"], [true, "1|big"]]);
});

test("Cleanup instructions: an edit is kept, a newer default is offered, and Reset goes back to the default", async ({ page }) => {
  await cleanup(page, { on: true, prompt: "Mine.", newer: true });
  const group = page.getByRole("region", { name: "Transcript cleanup" });
  await expect(group.getByText("Edited.")).toBeVisible();
  await expect(group.getByText("Newer default")).toBeVisible();
  await group.getByRole("button", { name: "Cleanup instructions" }).click();
  await expect(page.getByRole("heading", { name: "Cleanup instructions", level: 1 })).toBeVisible();
  await expect(page.getByText("A newer default is available")).toBeVisible();
  const text = page.getByRole("textbox", { name: "Instructions" });
  await expect(text).toHaveValue("Mine.");
  await page.getByRole("button", { name: "Reset to default" }).click();
  await expect(text).toHaveValue("Fix it.");
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeDisabled();
  await expect(page.getByText("A newer default is available")).toHaveCount(0);
  await text.fill("Only punctuation.");
  await text.blur();
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeEnabled();
  expect((await calls(page, "transcript_prefs_set")).at(-1).prefs.prompt).toBe("Only punctuation.");
});

// The pill page of the tests below: openPill, the fixture's helpers, with the pill window's page and its 12 listeners up.
const recording = (page: Page, v: object = {}) => emit(page, "meeting", { started: Date.now(), mic: null, words: "Mic live", ...v });
const near = (r: number[] | undefined, b: { x: number; y: number; width: number; height: number }, tol = 1) => !!r && [b.x, b.y, b.width, b.height].every((v, i) => Math.abs(r[i] - v) <= tol);

// #581 AC32: the clock gets a new digit and the pill gets wider; a later frame has the wider rect, with the Stop button inside it.
test("the click rect follows the clock from 9:59 to 10:00", async ({ page }) => {
  await page.clock.install({ time: 1_000_000 });
  await openPill(page);
  await instrument(page);
  await emit(page, "meeting", { started: 1_000_000 - 598_500, mic: null, words: "Mic live" }); // 9:58
  const clockEl = hud(page).locator("[data-kind=clock]");
  await expect(clockEl).toHaveText(/^9:\d\d$/);
  await expect.poll(async () => near((await lastFrame(page))?.hits[0], await box(page))).toBe(true);
  const narrow = (await lastFrame(page))!.hits[0][2];
  await page.clock.runFor(2500); // 10:00
  await expect(clockEl).toHaveText(/^10:0\d$/);
  const stop = page.getByRole("button", { name: "Stop recording", exact: true });
  await expect
    .poll(async () => {
      const r = (await lastFrame(page))?.hits[0];
      return !!r && r[2] > narrow && near(r, await box(page)) && rectHolds(r, (await stop.boundingBox())!);
    })
    .toBe(true);
});

// #581 AC34: while the pill slides in, the click rect has the settled pill's y and height, with Liquid Glass off and on.
for (const glass of [false, true]) {
  test(`the rects are layout coordinates, not moved by the slide, Liquid Glass ${glass ? "on" : "off"}`, async ({ page }) => {
    await openPill(page, { motion: "no-preference", glass, more: `pill_frame: () => { (window.__slides ??= []).push(document.querySelector(".spot.on")?.getAnimations().length > 0); },` });
    const before = (await frames(page)).length;
    await recording(page);
    await expect(page.locator(".spot.on .hud")).toHaveCount(1);
    await page.locator(".spot.on").evaluate((el) => Promise.all(el.getAnimations().map((a) => a.finished)));
    await page.waitForTimeout(150);
    const settled = await box(page);
    const sent = (await frames(page)).slice(before);
    const slides: boolean[] = await page.evaluate(() => ((window as any).__slides ?? []).slice());
    const withRect = sent.map((f, i) => ({ f, slid: slides[before + i] })).filter((x) => x.f.hits.length > 0);
    expect(withRect.length).toBeGreaterThan(0);
    expect(withRect.some((x) => x.slid), "at least one went out while the slide ran").toBe(true);
    for (const { f } of withRect) {
      expect(Math.abs(f.hits[0][1] - settled.y)).toBeLessThanOrEqual(1);
      expect(Math.abs(f.hits[0][3] - settled.height)).toBeLessThanOrEqual(1);
    }
  });
}

// #581 AC35: at most one pill_frame per animation frame, and the last one is right.
test("one pill_frame per animation frame at most", async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__raf = 0;
    const loop = () => ((window as any).__raf++, requestAnimationFrame(loop));
    requestAnimationFrame(loop);
  });
  await openPill(page, { more: `pill_frame: () => { (window.__perFrame ??= []).push(window.__raf); },` });
  await recording(page);
  await expect(page.locator(".spot.on .hud")).toHaveCount(1);
  await page.waitForTimeout(300);
  const n0 = (await frames(page)).length;
  await page.evaluate(() => {
    // one task
    const e = (window as any).__emit;
    e("meeting", { started: Date.now(), mic: "muted", words: "Muted · mirrored from Teams" });
    e("pill-look", { style: "capsule", place: "top" });
  });
  await page.waitForTimeout(300);
  const perFrame: number[] = await page.evaluate(() => ((window as any).__perFrame ?? []).slice());
  expect((await frames(page)).length).toBeGreaterThan(n0);
  expect(new Set(perFrame).size).toBe(perFrame.length); // no two calls in one animation frame
  const last = await lastFrame(page);
  expect(last?.hits).toHaveLength(1);
  expect(near(last?.hits[0], await box(page))).toBe(true);
});

// #581 AC71: a dictation over a recording takes the click rect away, and gives it back when it has gone.
test("a dictation over a recording takes the click rect away and gives it back", async ({ page }) => {
  await openPill(page);
  await instrument(page);
  await recording(page);
  await expect.poll(async () => near((await lastFrame(page))?.hits[0], await box(page))).toBe(true);
  await emit(page, "dictation", { state: "listening", hold: true, key: "Alt+Space", limit: 300 });
  await expect(hud(page).locator("[data-slot=label]")).toHaveText("Listening");
  await expect.poll(async () => (await lastFrame(page))?.hits).toEqual([]);
  await emit(page, "dictation", { state: "idle" });
  await expect(hud(page).locator("[data-slot=label]")).toHaveText("Recording");
  await expect.poll(async () => { const f = await lastFrame(page); return f?.hits.length === 1 && near(f.hits[0], await box(page)); }).toBe(true);
});
