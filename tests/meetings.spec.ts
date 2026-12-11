import { expect, test, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// Meetings on this fake day: two today, one yesterday, one three days ago, and one whose notes failed.
const MEETINGS = `(() => {
  const at = (days, h, m) => { const d = new Date(); d.setDate(d.getDate() - days); d.setHours(h, m, 0, 0); return d.getTime(); };
  return [
    { id: 5, title: "Untitled meeting", started: at(0, 11, 0), duration_ms: 42 * 60000, source_app: "Google Meet", state: "done", failure: null, note: null },
    { id: 4, title: "Untitled meeting", started: at(0, 9, 30), duration_ms: 5 * 60000, source_app: null, state: "failed", failure: "The model fell over.", note: null },
    { id: 3, title: "Untitled meeting", started: at(1, 15, 30), duration_ms: 35 * 60000, source_app: "Microsoft Teams", state: "done", failure: null, note: null },
    { id: 2, title: "Untitled meeting", started: at(3, 10, 0), duration_ms: 28 * 60000, source_app: "Google Meet", state: "done", failure: null, note: null },
  ];
})()`;
const line = (id: number, speaker: string, start_ms: number, text: string, flags = {}) => ({ id, speaker, start_ms, text, muted: false, included: false, hidden: false, ...flags });
const SEGMENTS = JSON.stringify([line(1, "Me", 12000, "Okay, let's start."), line(2, "Them", 75000, "Launch is still the 18th.")]);

async function open(page: Page, extra = "", meetings = MEETINGS, on = true) {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", meetings_list: () => ${meetings}, meeting_get: () => ({ on: ${on}, key: "Ctrl+Alt+KeyM" }),
    meeting_page: ({ id }) => ({ ...${MEETINGS}.find((m) => m.id === id), segments: id === 5 ? ${SEGMENTS} : [] }),
    text_copy: () => {}, meeting_text: () => "Me 00:12\\nOkay, let's start.\\n\\nThem 01:15\\nLaunch is still the 18th.", meeting_toggle: () => {}, meeting_retry: () => {}, meeting_set: () => {}, summary_get: () => ({ versions: [], showing: null }), ${extra}
  }`);
  await page.goto("/main");
  await expect(page.getByRole("heading", { name: "All meetings" })).toBeVisible();
}
const calls = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);
const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);
const nav = (page: Page) => page.getByRole("navigation", { name: "Sidebar" });

test("Meetings is the first view, with a count, and lists meetings by day", async ({ page }) => {
  await open(page);
  await expect(nav(page).getByRole("button").first()).toHaveText("All meetings4");
  await expect(nav(page).getByRole("button").first()).toHaveAttribute("aria-current", "true");
  const today = page.getByRole("region", { name: /^Today/ });
  await expect(today.getByRole("listitem")).toHaveCount(2);
  await expect(today.getByRole("listitem").first()).toContainText("11:00 · 42 min · Google Meet");
  await expect(page.getByRole("region", { name: /^Yesterday/ }).getByRole("listitem")).toContainText("15:30 · 35 min · Microsoft Teams");
  await expect(page.getByRole("button", { name: "Start notes" })).toBeEnabled();
});

test("a failed meeting says why and Try again retries it", async ({ page }) => {
  await open(page);
  const row = page.getByRole("listitem").filter({ hasText: "The model fell over." });
  await row.getByRole("button", { name: "Try again" }).click();
  expect(await calls(page, "meeting_retry")).toEqual([{ id: 4 }]);
});

test("a meeting an Endpoint left incomplete offers Transcribe locally beside Try again; others don't", async ({ page }) => {
  const incomplete = MEETINGS.replace(`failure: "The model fell over.", note: null }`, `failure: "Transcription incomplete (3 of 5): HTTP 500", note: null, incomplete: true }`);
  await open(page, "meeting_local: () => {},", incomplete);
  const row = page.getByRole("listitem").filter({ hasText: "Transcription incomplete (3 of 5)" });
  await row.getByRole("button", { name: "Transcribe locally" }).click();
  expect(await calls(page, "meeting_local")).toEqual([{ id: 4 }]);
  await expect(row.getByRole("button", { name: "Try again" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Transcribe locally" })).toHaveCount(1);
});

test("Rename names a meeting, Delete asks first, and Clear all deletes every meeting", async ({ page }) => {
  await open(page, "meeting_rename: () => {}, meeting_delete: () => {},");
  const row = page.getByRole("listitem").filter({ hasText: "11:00" });
  await row.hover();
  await row.getByRole("button", { name: "Rename" }).click();
  await row.getByRole("textbox", { name: "Meeting name" }).fill("Launch sync");
  await row.getByRole("textbox", { name: "Meeting name" }).press("Enter");
  expect(await calls(page, "meeting_rename")).toEqual([{ id: 5, title: "Launch sync" }]);
  await row.getByRole("button", { name: "Rename" }).click();
  await row.getByRole("textbox", { name: "Meeting name" }).press("Escape");
  expect(await calls(page, "meeting_rename")).toHaveLength(1);

  await row.getByRole("button", { name: "Delete" }).click();
  await expect(row.getByRole("button", { name: "Cancel" })).toBeFocused(); // focus moves to the confirm
  await page.keyboard.press("Escape");
  await expect(row.getByText("Delete this meeting and its audio?")).toBeHidden();
  await row.getByRole("button", { name: "Delete" }).click();
  await row.getByRole("button", { name: "Cancel" }).click();
  expect(await calls(page, "meeting_delete")).toEqual([]);
  await row.getByRole("button", { name: "Delete" }).click();
  await row.getByRole("button", { name: "Delete" }).click();
  expect(await calls(page, "meeting_delete")).toEqual([{ id: 5 }]);

  await page.getByRole("button", { name: "Clear all" }).click();
  await page.getByRole("button", { name: "Delete all" }).click();
  expect(await calls(page, "meeting_delete")).toEqual([{ id: 5 }, { id: null }]);
});

test("a meeting's page deletes it: Delete asks first, Esc and Cancel keep it, and Delete goes back to a list without it", async ({ page }) => {
  await open(page, `meeting_delete: ({ id }) => { if (window.__locked) throw "database is locked"; window.__gone = id; },
    meetings_list: () => ${MEETINGS}.filter((m) => m.id !== window.__gone),`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  const del = page.getByRole("button", { name: "Delete meeting" });
  await del.click();
  await expect(page.getByRole("button", { name: "Cancel" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByText("Delete this meeting and its audio?")).toBeHidden();
  await expect(page.getByRole("button", { name: "Back to meetings" })).toBeVisible(); // Esc closed the ask, not the page
  await del.click();
  await page.getByRole("button", { name: "Cancel" }).click();
  expect(await calls(page, "meeting_delete")).toEqual([]);
  await page.evaluate(() => ((window as any).__locked = true));
  await del.click();
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(page.getByText("database is locked")).toBeVisible(); // a failure stays on the page, saying why
  await page.evaluate(() => ((window as any).__locked = false));
  await del.click();
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  expect((await calls(page, "meeting_delete")).at(-1)).toEqual({ id: 5 });
  await expect(page.getByRole("heading", { name: "All meetings" })).toBeVisible();
  await expect(page.getByRole("listitem")).toHaveCount(3);
});

test("search lists the meetings the backend matched, keeps them while a meeting is open, and clears", async ({ page }) => {
  await open(page, `meetings_search: ({ q }) => (q === "budget" ? [5, 2] : [])`);
  await page.keyboard.press("/");
  const box = page.getByRole("searchbox", { name: "Search meetings" });
  await expect(box).toBeFocused();
  await box.fill("  budget ");
  expect((await calls(page, "meetings_search")).at(-1)).toEqual({ q: "budget" });
  await expect(page.getByRole("listitem")).toHaveCount(2);
  await expect(page.getByRole("button", { name: "Clear all" })).toBeHidden(); // it would delete more than the matches
  await page.getByRole("listitem").first().getByRole("button", { name: "Untitled meeting" }).click();
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await expect(box).toHaveValue("  budget ");
  await expect(page.getByRole("listitem")).toHaveCount(2);
  await box.fill("zebra");
  await expect(page.getByText("No matches")).toBeVisible();
  await page.getByRole("button", { name: "Clear search" }).click();
  await expect(box).toBeFocused();
  await expect(page.getByRole("listitem")).toHaveCount(4);
  await box.fill("budget");
  await box.press("Escape");
  await expect(box).toHaveValue("");
  await expect(page.getByRole("button", { name: "Clear all" })).toBeVisible();
  await box.blur();
  await page.keyboard.press("Meta+f");
  await expect(box).toBeFocused();
});

test("Start notes starts, the live card shows the recording, and Stop ends it", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Start notes" }).click();
  expect(await calls(page, "meeting_toggle")).toHaveLength(1);
  await emit(page, "meeting-running", { id: 6, started: Date.now() - 65_000, source: "Google Meet", mic: null, words: "Mic live" });
  const card = page.getByRole("region", { name: "Meeting recording in progress" });
  await expect(card).toContainText("Recording · Google Meet");
  await expect(card).toContainText("Mic live");
  await expect(card.getByText(/^01:0\d$/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Start notes" })).toBeHidden();
  await card.getByRole("button", { name: "Stop" }).click();
  expect(await calls(page, "meeting_toggle")).toHaveLength(2);
});

test("after Stop the card says it is writing up the notes, then the meeting joins the list in place", async ({ page }) => {
  let fresh = `{ id: 6, title: "Untitled meeting", started: Date.now(), duration_ms: 60000, source_app: null, state: "recorded", failure: null, note: null }`;
  await open(page, `meetings_list: () => ${MEETINGS}.concat(window.__fresh ? [window.__fresh] : []).sort((a, b) => b.started - a.started)`);
  await page.evaluate((f) => ((window as any).__fresh = new Function(`return (${f})`)()), fresh);
  await emit(page, "meeting-notes", { id: 6, state: "transcribing", progress: 0, error: null });
  const card = page.getByRole("status").filter({ hasText: "Writing up your notes…" });
  await expect(card).toBeVisible();
  await expect(page.getByRole("button", { name: "Start notes" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Start notes" })).toHaveAttribute("title", "Wait until the last meeting’s notes are written up");
  await emit(page, "meeting-notes", { id: 6, state: "transcribing", progress: 0.4, error: null });
  await expect(card).toContainText("40%");
  const before = await page.getByRole("region", { name: /^Yesterday/ }).boundingBox();
  await page.evaluate(() => ((window as any).__fresh.state = "done"));
  await emit(page, "meeting-notes", { id: 6, state: "done", progress: 1, error: null });
  await expect(card).toBeHidden();
  await expect(page.getByRole("region", { name: /^Today/ }).getByRole("listitem")).toHaveCount(3);
  // The card is replaced by a row of the same height: what's below doesn't move.
  const after = await page.getByRole("region", { name: /^Yesterday/ }).boundingBox();
  expect(Math.abs(after!.y - before!.y)).toBeLessThanOrEqual(1);
});

test("while the pill asks Local or the Endpoint, the list and the page say it's waiting, counting down, then a pick that wasn't saved shows on the page while the write-up runs", async ({ page }) => {
  // AC62, AC64, AC69 (#478); C27 of trial 2: the seconds stay out of the live region. C35 of trial 3: the clock is paused, so a
  // wrong number can't tick down to the right one while an assertion retries.
  await page.clock.install();
  const fresh = `{ id: 6, title: "Untitled meeting", started: Date.now(), duration_ms: 60000, source_app: null, state: "recorded", failure: null, note: null }`;
  await open(page, `meetings_list: () => ${MEETINGS}.concat(window.__fresh ? [window.__fresh] : []).sort((a, b) => b.started - a.started),
    meeting_page: ({ id }) => ({ ...(id === 6 ? window.__fresh : ${MEETINGS}.find((m) => m.id === id)), segments: [], stt: null, cleanup: null }),`);
  await page.evaluate((f) => ((window as any).__fresh = new Function(`return (${f})`)()), fresh);
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 1_000));
  const now = await page.evaluate(() => Date.now());
  await emit(page, "meeting-stt-ask", { id: 6, at: now + 10_000, default: "local", name: "Whisper", off: true });
  const card = page.getByRole("status").filter({ hasText: "Waiting for your pick on the pill" });
  await expect(card).toHaveText("Waiting for your pick on the pill · 10 s");
  await page.clock.runFor(3_000);
  await expect(card).toHaveText("Waiting for your pick on the pill · 7 s");
  await expect(card.getByText(/^· 7 s$/)).toHaveAttribute("aria-hidden", "true");
  await expect(page.getByText("Writing up your notes…")).toBeHidden();
  await page.screenshot({ path: "test-results/main-stt-waiting.png" });
  await emit(page, "meeting-open", 6);
  const say = page.getByRole("status").filter({ hasText: "Waiting for your pick on the pill" });
  await expect(say).toContainText("· 7 s");
  await page.clock.runFor(2_000);
  await expect(say).toContainText("· 5 s");
  await expect(say.getByText(/^· 5 s$/)).toHaveAttribute("aria-hidden", "true");
  await expect(page.getByText(/Writing up your notes|%/)).toBeHidden();
  await expect(page.getByRole("progressbar")).toHaveCount(0);
  await page.screenshot({ path: "test-results/meeting-stt-waiting.png" });
  // The pick: the question ends, the write-up starts, and a pick that couldn't be saved says so on the page.
  await emit(page, "meeting-stt-ask", null);
  const why = "Your pick (Local) couldn’t be saved: disk full. Myna still uses it for this meeting.";
  await emit(page, "meeting-stt-unsaved", { id: 6, error: why });
  await emit(page, "meeting-notes", { id: 6, state: "transcribing", progress: 0, error: null });
  await expect(page.getByText("Writing up your notes… 0%")).toBeVisible();
  await expect(page.getByText(why, { exact: true })).toBeVisible();
  await expect(page.getByText("Waiting for your pick on the pill")).toBeHidden();
  // The write-up ends: the note goes.
  await emit(page, "meeting-notes", { id: 6, state: "done", progress: 1, error: null });
  await expect(page.getByText(why)).toBeHidden();
});

test("a note a launch said before the main window listened shows on the meeting's page when it opens", async ({ page }) => {
  // AC75 (C37, C46 of trial 3): the page reads the notes of the write-ups running when it loads.
  const why = "Your pick (Cloud) couldn’t be saved: disk full. Myna still uses it for this meeting.";
  const writing = MEETINGS.replace(`state: "failed", failure: "The model fell over."`, `state: "transcribing", failure: null`);
  await open(page, `meeting_stt_unsaved: () => ({ 4: ${JSON.stringify(why)} }),
    meeting_page: ({ id }) => ({ ...${writing}.find((m) => m.id === id), segments: [], stt: null, cleanup: null }),`, writing);
  await emit(page, "meeting-open", 4);
  await expect(page.getByText(why, { exact: true })).toBeVisible();
  await emit(page, "meeting-notes", { id: 4, state: "done", progress: 1, error: null });
  await expect(page.getByText(why)).toBeHidden();
});

// A meeting whose pick beside the recording can't be read, as the backend fails it (C59 of trial 4: with the reason).
const UNREAD = "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up. The file is damaged.";
const UNREADABLE = MEETINGS.replace(`failure: "The model fell over.", note: null }`, `failure: ${JSON.stringify(UNREAD)}, note: null, unread_pick: true }`);
const openUnreadable = (page: Page) => open(page, `meeting_page: ({ id }) => ({ ...${UNREADABLE}.find((m) => m.id === id), segments: [], stt: null, cleanup: null }), ai_get: () => ({ providers: [], main: null, fast: null }), models_list: () => [],`, UNREADABLE);

test("the main window asks for the launch notes only once it listens, so a note said meanwhile isn't lost", async ({ page }) => {
  // C50 of trial 4 (AC75): the backend says a note just after it answers the getter with none.
  const why = "Your pick (Cloud) couldn’t be saved: disk full. Myna still uses it for this meeting.";
  const writing = MEETINGS.replace(`state: "failed", failure: "The model fell over."`, `state: "transcribing", failure: null`);
  await open(page, `meeting_stt_unsaved: () => (window.__emit("meeting-stt-unsaved", { id: 4, error: ${JSON.stringify(why)} }), {}),
    meeting_page: ({ id }) => ({ ...${writing}.find((m) => m.id === id), segments: [], stt: null, cleanup: null }),`, writing);
  await emit(page, "meeting-open", 4);
  await expect(page.getByText(why, { exact: true })).toBeVisible();
});

test("a meeting whose pick can't be read says to use Transcribe again, and offers it where Try again was", async ({ page }) => {
  // AC71 (C36 of trial 3, Q26)
  const unread = UNREAD;
  await openUnreadable(page);
  const row = page.getByRole("listitem").filter({ hasText: unread });
  await expect(row.getByRole("button", { name: "Try again" })).toHaveCount(0);
  await emit(page, "meeting-open", 4);
  const article = page.locator("article");
  await expect(article.getByText(unread, { exact: true })).toBeVisible();
  await expect(article.getByRole("button", { name: "Try again" })).toHaveCount(0);
  await page.screenshot({ path: "test-results/meeting-stt-unreadable.png" });
  await article.getByRole("button", { name: "Transcribe again" }).click();
  await expect(page.getByRole("dialog", { name: "Transcribe again" })).toBeVisible();
  expect(await calls(page, "meeting_retry")).toEqual([]);
});

test("on the Meetings list, a meeting whose pick can't be read offers Transcribe again, which opens its page with the dialog open", async ({ page }) => {
  // AC77 (C53, C54 of trial 4, Q30)
  await openUnreadable(page);
  const row = page.getByRole("listitem").filter({ hasText: UNREAD });
  await expect(row.getByRole("button", { name: "Try again" })).toHaveCount(0);
  await page.screenshot({ path: "test-results/main-stt-unreadable-row.png" });
  await row.getByRole("button", { name: "Transcribe again" }).click();
  await expect(page.getByRole("dialog", { name: "Transcribe again" })).toBeVisible();
  await expect(page.locator("article").getByText(UNREAD, { exact: true })).toBeAttached();
  // Opened from its title, the page doesn't open the dialog.
  await page.getByRole("dialog", { name: "Transcribe again" }).getByRole("button", { name: "Cancel" }).click();
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await page.getByRole("listitem").filter({ hasText: UNREAD }).getByRole("button", { name: "Untitled meeting" }).click();
  await expect(page.locator("article").getByText(UNREAD, { exact: true })).toBeVisible();
  await expect(page.getByRole("dialog", { name: "Transcribe again" })).toBeHidden();
  expect(await calls(page, "meeting_retry")).toEqual([]);
});

test("Transcribe again opened from the Meetings list gives focus to the page's Transcribe again when it closes", async ({ page }) => {
  // C73, C77 of trial 5: the row's button is gone by then, so focus would fall to the body (or stay on the dialog).
  for (const close of ["Escape", "Cancel by keyboard", "Cancel by mouse"]) {
    await openUnreadable(page);
    await page.getByRole("listitem").filter({ hasText: UNREAD }).getByRole("button", { name: "Transcribe again" }).press("Enter");
    const dialog = page.getByRole("dialog", { name: "Transcribe again" });
    await expect(dialog).toBeVisible();
    if (close === "Escape") await page.keyboard.press("Escape");
    else if (close === "Cancel by keyboard") await dialog.getByRole("button", { name: "Cancel" }).press("Enter");
    else await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toBeHidden();
    await expect(page.locator("article").getByRole("button", { name: "Transcribe again" }), close).toBeFocused();
  }
});

test("meeting notes off: says so and Turn on meeting notes turns them on", async ({ page }) => {
  await open(page, "", "[]", false);
  await expect(page.getByRole("heading", { name: "Meeting notes are off" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Start notes" })).toBeHidden();
  await page.getByRole("button", { name: "Turn on meeting notes" }).click();
  expect(await calls(page, "meeting_set")).toEqual([{ notes: { on: true, key: "Ctrl+Alt+KeyM" } }]);
  await expect(page.getByRole("heading", { name: "No meetings yet" })).toBeVisible();
});

test("nothing recorded yet", async ({ page }) => {
  await open(page, "", "[]");
  await expect(page.getByRole("heading", { name: "No meetings yet" })).toBeVisible();
  await expect(nav(page).getByRole("button").first()).toHaveText("All meetings0");
});

test("a meeting opens as a page with its transcript, Copy, and a way back", async ({ page }) => {
  await open(page);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.getByRole("heading", { name: "Untitled meeting", level: 1 })).toBeVisible();
  await expect(page.getByText("11:00 · 42 min · Google Meet")).toBeVisible();
  await expect(page.getByText("Okay, let's start.")).toBeVisible();
  await expect(page.locator(".seg").nth(1)).toContainText("Them01:15");
  await page.getByRole("button", { name: "Copy" }).click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  expect(await calls(page, "text_copy")).toEqual([{ text: "Me 00:12\nOkay, let's start.\n\nThem 01:15\nLaunch is still the 18th." }]);
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await expect(page.getByRole("heading", { name: "All meetings" })).toBeVisible();
});

// Two muted lines in a row, one said and kept, and a line between that was never muted.
const MUTED = JSON.stringify([
  line(1, "Me", 12000, "Okay, let's start."),
  line(2, "Me", 20000, "", { muted: true, hidden: true }),
  line(3, "Me", 25000, "", { muted: true, hidden: true }),
  line(4, "Them", 30000, "Go on."),
  line(5, "Me", 40000, "I said this muted but keep it.", { muted: true, included: true }),
]);

test("Play loads the meeting's audio once, a paragraph's time plays from there, and the paragraph being said is highlighted", async ({ page }) => {
  const segs = JSON.stringify([
    { ...line(1, "Me", 1000, "Okay,"), end_ms: 1800 }, { ...line(2, "Me", 2000, "let's start."), end_ms: 3000 },
    { ...line(3, "Them", 75000, "Launch is still the 18th."), end_ms: 78000 },
  ]);
  await page.addInitScript(() => {
    // No real audio in the test: play and the playhead are driven by hand.
    HTMLMediaElement.prototype.play = function () { this.dispatchEvent(new Event("play")); return Promise.resolve(); };
    HTMLMediaElement.prototype.pause = function () { this.dispatchEvent(new Event("pause")); };
    Object.defineProperty(HTMLMediaElement.prototype, "currentTime", { get() { return this._t ?? 0; }, set(v) { this._t = v; this.dispatchEvent(new Event("timeupdate")); } });
  });
  await open(page, `meeting_audio: () => "/data/meetings/5/mix.wav", meeting_page: ({ id }) => ({ ...${MEETINGS}.find((m) => m.id === id), segments: ${segs} }),`);
  await page.getByRole("listitem").filter({ hasText: "11:00" }).getByRole("button").first().click();
  const player = page.getByRole("group", { name: "Meeting audio" });
  await expect(player).toContainText("42:00");
  expect(await calls(page, "meeting_audio")).toEqual([]);

  await player.getByRole("button", { name: "Play" }).click();
  expect(await calls(page, "meeting_audio")).toEqual([{ id: 5 }]);
  await expect(page.locator("audio")).toHaveAttribute("src", "asset://localhost5"); // the meeting scheme streams it by the meeting's id, not its path
  await player.getByRole("button", { name: "Pause" }).click();

  const rows = page.locator(".seg");
  await expect(rows).toHaveCount(2); // "Okay," and "let's start." are one paragraph
  await expect(rows.first()).toContainText("Okay, let's start.");
  await page.getByRole("button", { name: "Play from 01:15" }).click();
  await expect(player).toContainText("01:15");
  await expect(rows.nth(1)).toHaveClass(/playing/);
  await expect(rows.first()).not.toHaveClass(/playing/);
  expect(await calls(page, "meeting_audio")).toHaveLength(1);
});

test("on a meeting's page Space plays and pauses, and Esc closes what's open, then goes back", async ({ page }) => {
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = function () { this.dispatchEvent(new Event("play")); return Promise.resolve(); };
    HTMLMediaElement.prototype.pause = function () { this.dispatchEvent(new Event("pause")); };
  });
  await open(page, `meeting_audio: () => "/data/meetings/5/mix.wav",`);
  await page.getByRole("listitem").filter({ hasText: "11:00" }).getByRole("button").first().click();
  const player = page.getByRole("group", { name: "Meeting audio" });
  await page.locator("article h1").click();
  await page.keyboard.press(" ");
  await expect(player.getByRole("button", { name: "Pause" })).toBeVisible();
  await page.keyboard.press(" ");
  await expect(player.getByRole("button", { name: "Play" })).toBeVisible();
  const transcript = page.getByRole("button", { name: "Transcript", exact: true });
  const was = await transcript.getAttribute("aria-pressed");
  await transcript.focus(); // Space on a focused button presses it, not Play
  await page.keyboard.press(" ");
  await expect(transcript).not.toHaveAttribute("aria-pressed", was!);
  await expect(player.getByRole("button", { name: "Play" })).toBeVisible();
  await page.locator("article h1").click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("heading", { name: "All meetings" })).toBeVisible();
});

test("a meeting whose audio is gone says so when Play is pressed", async ({ page }) => {
  await open(page, `meeting_audio: () => { throw "This meeting's audio isn't on this Mac anymore."; },`);
  await page.getByRole("listitem").filter({ hasText: "11:00" }).getByRole("button").first().click();
  await page.getByRole("group", { name: "Meeting audio" }).getByRole("button", { name: "Play" }).click();
  await expect(page.getByText("This meeting's audio isn't on this Mac anymore.")).toBeVisible();
});

test("lines said while muted collapse into one row, Include keeps them with a marker, and Copy asks the backend", async ({ page }) => {
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], segments: window.__lines ?? ${MUTED} }),
    segments_include: ({ ids }) => { window.__lines = ${MUTED}.map((l) => ids.includes(l.id) ? { ...l, hidden: false, included: true, text: "Said muted, kept." } : l); }`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  const row = page.locator(".seg").filter({ hasText: "Said while muted · left out" });
  await expect(row).toHaveCount(1);
  await expect(row).toContainText("Me00:20");
  await expect(page.locator(".seg")).toHaveCount(4);
  await expect(page.locator(".seg").filter({ hasText: "I said this muted but keep it." })).toContainText("Said while muted");
  await row.getByRole("button", { name: "Include" }).click();
  expect(await calls(page, "segments_include")).toEqual([{ ids: [2, 3] }]);
  await expect(page.getByText("Said muted, kept.")).toHaveCount(2);
  await expect(page.getByText("Said while muted · left out")).toBeHidden();
  await page.getByRole("button", { name: "Copy" }).click();
  expect(await calls(page, "meeting_text")).toEqual([{ id: 5, original: false }]);
});

test("echo lines leave the transcript for one Include line at its top, apart from muted ones, and Include brings them back without a muted marker", async ({ page }) => {
  const lines = JSON.stringify([
    line(1, "Me", 12000, "Okay, let's start."),
    line(2, "Me", 20000, "", { muted: true, hidden: true }),
    line(3, "Me", 21000, "", { echo: true, hidden: true }), line(4, "Me", 22000, "", { echo: true, hidden: true }),
    line(5, "Speaker 2", 30000, "Go on."),
  ]);
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], note: "Your speakers played the call into the mic: 2 lines that repeated it are left out.", segments: window.__lines ?? ${lines} }),
    segments_include: ({ ids }) => { window.__lines = ${lines}.map((l) => ids.includes(l.id) ? { ...l, hidden: false, included: true, text: "Go on, heard again." } : l); }`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.locator(".note")).toHaveText("Your speakers played the call into the mic: 2 lines that repeated it are left out.");
  await expect(page.locator(".seg")).toHaveCount(3); // the muted line is a row; the echo lines are not
  const echo = page.locator(".tmeta").filter({ hasText: "2 lines heard from your speakers left out" });
  await expect(echo).toHaveCount(1);
  await expect(page.locator(".seg").filter({ hasText: "Said while muted · left out" })).toHaveCount(1);
  await echo.getByRole("button", { name: "Include" }).click();
  expect(await calls(page, "segments_include")).toEqual([{ ids: [3, 4] }]);
  await expect(page.getByText("Go on, heard again.")).toHaveCount(2);
  await expect(page.getByText("Said while muted", { exact: true })).toHaveCount(0);
});

test("meeting-echo, from checking a meeting recorded before echo handling, reloads the open page", async ({ page }) => {
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], note: window.__note ?? null, segments: ${SEGMENTS} })`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.locator(".note")).toHaveCount(0);
  await page.evaluate(() => ((window as any).__note = "Your speakers played the call into the mic: 3 lines that repeated it are left out."));
  await emit(page, "meeting-echo", 5);
  await expect(page.locator(".note")).toHaveText("Your speakers played the call into the mic: 3 lines that repeated it are left out.");
});

test("what fails on a meeting's page says why there: Include, Try again, and a reload, which keeps the page", async ({ page }) => {
  await open(page, `meeting_page: ({ id }) => { if (window.__gone) throw "That meeting isn't there anymore."; return { ...${MEETINGS}.find((m) => m.id === id), segments: id === 5 ? ${MUTED} : [] }; },
    segments_include: () => { throw "database is locked"; }, meeting_retry: () => { throw "Another meeting is being written up."; }`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await page.locator(".seg").filter({ hasText: "Said while muted · left out" }).getByRole("button", { name: "Include" }).click();
  await expect(page.locator("article .err").last()).toHaveText("database is locked");
  await page.evaluate(() => ((window as any).__gone = true));
  await emit(page, "meeting-echo", 5);
  await expect(page.locator("article .err").last()).toHaveText("That meeting isn't there anymore.");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Untitled meeting"); // still on the page
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await expect(page.getByText("That meeting isn't there anymore.")).toHaveCount(0); // not carried to the list
  await page.evaluate(() => ((window as any).__gone = false));
  await page.getByRole("listitem").filter({ hasText: "The model fell over." }).getByRole("button").first().click();
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.locator("article .err").last()).toHaveText("Another meeting is being written up.");
});

test("cleanup shows its progress, then the cleaned lines with changed words marked; Show original shows what was heard, and Copy follows", async ({ page }) => {
  const clean = JSON.stringify([line(1, "Me", 12000, "so um we ship on friday", { clean: "So we ship on Friday." }), line(2, "Them", 75000, "Launch is still the 18th.")]);
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], ...(window.__clean ? { segments: ${clean}, cleanup: { provider: "OpenRouter", model: "small", cost: { kind: "free" } } } : { segments: ${SEGMENTS}, cleanup: null }) })`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.locator(".seg")).toHaveCount(2);
  await expect(page.getByRole("button", { name: "Show original" })).toHaveCount(0);
  await emit(page, "meeting-cleanup", { id: 5, state: "reading", n: 1, of: 2 });
  await expect(page.getByText("Cleaning up the transcript: part 1 of 2…")).toBeVisible();
  await page.evaluate(() => ((window as any).__clean = true));
  await emit(page, "meeting-cleanup", { id: 5, state: "done", cost: { kind: "free" } });
  await expect(page.getByText("Cleaned up by small · Free. Point at an underlined word to see what Myna heard.")).toBeVisible();
  await expect(page.locator(".seg").first()).toContainText("So we ship on Friday.");
  const marks = page.locator("mark.chg");
  await expect(marks).toHaveText(["So", "Friday."]);
  // The app's WKWebView shows no title tooltips: pointing at a word shows Myna's own.
  await marks.first().hover();
  await expect(page.getByRole("tooltip")).toHaveText("Heard “so um”");
  await page.getByRole("heading", { name: "Transcript" }).hover();
  await expect(page.getByRole("tooltip")).toHaveCount(0);
  await page.getByRole("button", { name: "Copy" }).click();
  await page.getByRole("button", { name: "Show original" }).click();
  await expect(page.getByRole("button", { name: "Show cleaned" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByText("What Myna heard, before cleanup.")).toBeVisible();
  await expect(page.locator(".seg").first()).toContainText("so um we ship on friday");
  await expect(marks).toHaveCount(0);
  await page.getByRole("button", { name: /^Cop/ }).click();
  expect(await calls(page, "meeting_text")).toEqual([{ id: 5, original: false }, { id: 5, original: true }]);
});

test("the live card says how the mic is while the add-on mirrors it", async ({ page }) => {
  await open(page);
  await emit(page, "meeting-running", { id: 6, started: Date.now(), source: "Microsoft Teams", mic: "live", words: "Mic live · mirrored from Teams" });
  const card = page.getByRole("region", { name: "Meeting recording in progress" });
  await expect(card).toContainText("Mic live · mirrored from Teams");
  await emit(page, "meeting-running", { id: 6, started: Date.now(), source: "Microsoft Teams", mic: "muted", words: "Muted · mirrored from Teams" });
  await expect(card).toContainText("Muted · mirrored from Teams");
});

test("Pause on the live card pauses the recording, and the card says Paused with Resume", async ({ page }) => {
  await open(page, "meeting_pause: () => {},");
  const started = Date.now();
  await emit(page, "meeting-running", { id: 6, started, source: null, mic: null, words: "Mic live" });
  await page.getByRole("region", { name: "Meeting recording in progress" }).getByRole("button", { name: "Pause" }).click();
  expect(await calls(page, "meeting_pause")).toEqual([{ paused: true }]);
  await emit(page, "meeting-running", { id: 6, started, source: null, mic: "paused", words: "Paused" });
  const card = page.getByRole("region", { name: "Meeting recording paused" });
  await expect(card).toContainText("Paused");
  await card.getByRole("button", { name: "Resume" }).click();
  expect(await calls(page, "meeting_pause")).toEqual([{ paused: true }, { paused: false }]);
});

test("meeting-open, from the pill or the menubar, goes to that meeting from any view", async ({ page }) => {
  await open(page);
  await nav(page).getByRole("button", { name: "Your dictation" }).click();
  await emit(page, "meeting-open", 5);
  await expect(page.getByText("Launch is still the 18th.")).toBeVisible();
  expect(await calls(page, "meeting_page")).toEqual([{ id: 5 }]);
});

test("the other side's lines show their speaker names, and a note says why voices weren't told apart", async ({ page }) => {
  const named = JSON.stringify([line(1, "Me", 12000, "Okay, let's start."), line(2, "Ana Ruiz", 30000, "Go on."), line(3, "Speaker 3", 40000, "Launch is the 18th.")]);
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], note: window.__note ?? null, segments: ${named} })`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.locator(".seg").nth(1)).toContainText("Ana Ruiz00:30");
  await expect(page.locator(".seg").nth(2)).toContainText("Speaker 300:40");
  await expect(page.locator(".note")).toHaveCount(0);
  await page.evaluate(() => ((window as any).__note = "Couldn't tell voices apart: Download Sortformer in Settings › Speech models"));
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.locator(".note")).toHaveText("Couldn't tell voices apart: Download Sortformer in Settings › Speech models");
});

// Story 09: a speaker's name opens a popover to rename them in the whole meeting. The fake relabels like the backend.
const SPEAKERS = JSON.stringify([
  { ...line(1, "Me", 1000, "Okay, let's start."), end_ms: 3000 }, { ...line(2, "Speaker 2", 10000, "Hi all."), end_ms: 12000 },
  { ...line(3, "Speaker 3", 20000, "Launch is the 18th."), end_ms: 29000 }, { ...line(4, "Speaker 2", 40000, "Agreed, the 18th it is."), end_ms: 46000 },
]);
async function speakers(page: Page, extra = "") {
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], segments: window.__segs ??= ${SPEAKERS} }),
    speaker_rename: ({ from, to }) => { if (to.trim().toLowerCase() === "me") throw "Me is you. Pick another name."; window.__segs = window.__segs.map((l) => l.speaker === from ? { ...l, speaker: to.trim() } : l); }, ${extra}`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
}

test("a speaker renamed once is renamed on every line; Me isn't a button, and a refused name says why", async ({ page }) => {
  await speakers(page);
  const segs = page.locator(".seg");
  await expect(segs.first().getByRole("button", { name: "Me" })).toHaveCount(0);
  await segs.nth(1).getByRole("button", { name: "Speaker 2" }).click();
  const pop = page.getByRole("dialog", { name: "Speaker Speaker 2" });
  await expect(pop.getByRole("textbox", { name: "Name" })).toBeFocused();
  await pop.getByRole("textbox", { name: "Name" }).fill("me");
  await pop.getByRole("button", { name: "Rename" }).click();
  await expect(pop.getByText("Me is you. Pick another name.")).toBeVisible();
  await pop.getByRole("textbox", { name: "Name" }).fill("Ana Ruiz");
  await page.keyboard.press("Enter");
  await expect(pop).toBeHidden();
  expect((await calls(page, "speaker_rename")).at(-1)).toEqual({ id: 5, from: "Speaker 2", to: "Ana Ruiz" });
  await expect(segs.nth(1)).toContainText("Ana Ruiz00:10");
  await expect(segs.nth(3)).toContainText("Ana Ruiz00:40");
  await expect(segs.nth(2)).toContainText("Speaker 300:20");
  await segs.nth(2).getByRole("button", { name: "Speaker 3" }).click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByRole("heading", { name: "All meetings" })).toHaveCount(0); // Esc closed the popover, not the page
  expect(await calls(page, "speaker_rename")).toHaveLength(2);
});

test("a speaker's popover plays their three longest paragraphs, each stopping at its end", async ({ page }) => {
  await page.addInitScript(() => {
    HTMLMediaElement.prototype.play = function () { this.dispatchEvent(new Event("play")); return Promise.resolve(); };
    HTMLMediaElement.prototype.pause = function () { this.dispatchEvent(new Event("pause")); };
    Object.defineProperty(HTMLMediaElement.prototype, "currentTime", { get() { return this._t ?? 0; }, set(v) { this._t = v; this.dispatchEvent(new Event("timeupdate")); } });
  });
  await speakers(page, `meeting_audio: () => "/data/meetings/5/mix.wav",`);
  await page.locator(".seg").nth(1).getByRole("button", { name: "Speaker 2" }).click();
  const hear = page.getByRole("group", { name: "Hear Speaker 2" });
  await expect(hear.getByRole("button")).toHaveText(["00:40 · 6 s", "00:10 · 2 s"]);
  await hear.getByRole("button", { name: "Play Speaker 2 at 00:40" }).click();
  expect(await calls(page, "meeting_audio")).toEqual([{ id: 5 }]);
  const player = page.getByRole("group", { name: "Meeting audio" });
  await expect(player).toContainText("00:40");
  await expect(player.getByRole("button", { name: "Pause" })).toBeVisible();
  await page.evaluate(() => { document.querySelector("audio")!.currentTime = 45; });
  await expect(player.getByRole("button", { name: "Pause" })).toBeVisible(); // still inside the clip
  await page.evaluate(() => { document.querySelector("audio")!.currentTime = 46.2; });
  await expect(player.getByRole("button", { name: "Play" })).toBeVisible();
});

test("Merge into asks first, then the two speakers are one; renaming onto another's name asks the same", async ({ page }) => {
  await speakers(page);
  const segs = page.locator(".seg");
  await segs.nth(2).getByRole("button", { name: "Speaker 3" }).click();
  const pop = page.getByRole("dialog", { name: "Speaker Speaker 3" });
  const into = pop.getByRole("combobox", { name: "Merge into" });
  await expect(into.locator("option:not([disabled])")).toHaveText(["Speaker 2"]); // never Me, never themselves
  await into.selectOption("Speaker 2");
  await expect(pop).toContainText("Merge Speaker 3 into Speaker 2? Their lines can’t be told apart again.");
  await pop.getByRole("button", { name: "Cancel" }).click();
  expect(await calls(page, "speaker_rename")).toEqual([]);
  await pop.getByRole("textbox", { name: "Name" }).fill("speaker 2");
  await page.keyboard.press("Enter");
  await expect(pop).toContainText("Merge Speaker 3 into Speaker 2?");
  await pop.getByRole("button", { name: "Merge" }).click();
  await expect(pop).toBeHidden();
  expect(await calls(page, "speaker_rename")).toEqual([{ id: 5, from: "Speaker 3", to: "Speaker 2" }]);
  await expect(segs.nth(2)).toContainText("Speaker 200:20");
  await segs.nth(1).getByRole("button", { name: "Speaker 2" }).click();
  await expect(page.getByRole("dialog").getByRole("combobox", { name: "Merge into" })).toHaveCount(0); // nobody left to merge with
});

// Story 16: the Summary is the document; the transcript opens beside it.
const version = (id: number, template: string, text: string, more = {}) => ({ id, template, prompt: "p", provider: "OpenRouter", model: "big", created: Date.now(), parts: 2, cost: { kind: "usd", usd: 0.012 }, text, edited: false, ...more });
const AI = JSON.stringify({ providers: [{ id: 1, kind: "openrouter", name: "OpenRouter", url: "https://openrouter.ai/api/v1", has_key: true, off_device: true }], main: { provider: 1, model: "big", gone: false }, fast: null });
async function summary(page: Page, versions: unknown[], extra = "") {
  const sum = JSON.stringify({ versions, showing: (versions[0] as { id: number } | undefined)?.id ?? null });
  await open(page, `ai_get: () => (${AI}), summary_model: () => ({ provider: 1, model: "big" }), summary_get: () => (window.__sum ??= ${sum}), settings_open: () => {}, ai_set: () => {},
    summary_templates_get: () => [{ id: "recap", name: "Recap", text: "Write a Recap." }, { id: "actions", name: "Action items", text: "List them." }],
    ai_models: () => [{ id: "big", input_per_m: 3, output_per_m: 15, context: null, images: null }, { id: "small", input_per_m: null, output_per_m: null, context: null, images: null }],
    summary_estimate: ({ model }) => (model === "big" ? 1.4 : null), summary_run: () => {},
    summary_pick: ({ version }) => { window.__sum.showing = version; },
    summary_delete: ({ version }) => { window.__sum = { versions: window.__sum.versions.filter((v) => v.id !== version), showing: null }; window.__sum.showing = window.__sum.versions[0].id; },
    summary_edit: ({ text }) => { const v = { ...window.__sum.versions[0], id: 99, text, edited: true, cost: { kind: "free" } }; window.__sum = { versions: [v, ...window.__sum.versions], showing: 99 }; },
    ${extra}`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
}

test("a Summary is the document: Markdown with links as text, a cost line, its timestamps open the transcript at that line, and Copy copies it", async ({ page }) => {
  const text = "## Decisions\n- Launch stays on the 18th [00:01:10]\n- See [the plan](https://x.com) <b>now</b>";
  await summary(page, [version(9, "Recap", text)]);
  await expect(page.getByRole("heading", { name: "Decisions", level: 2 })).toBeVisible();
  await expect(page.getByText("See [the plan](https://x.com) <b>now</b>")).toBeVisible();
  await expect(page.locator(".sum a, .sum b")).toHaveCount(0);
  await expect(page.locator(".sum-cost")).toHaveText("$0.012 · Recap · big · Summarized in 2 parts");
  await expect(page.locator(".seg")).toHaveCount(0);
  await page.getByRole("button", { name: "Show 00:01:10 in the transcript" }).click();
  await expect(page.locator(".seg.hit")).toContainText("Launch is still the 18th.");
  await page.getByRole("button", { name: "Copy" }).first().click();
  expect(await calls(page, "text_copy")).toEqual([{ text }]);
  await page.getByRole("button", { name: "Close transcript" }).click();
  await expect(page.locator(".seg")).toHaveCount(0);
});

test("versions: pick one, delete never the last, and Edit › Save adds an Edited version", async ({ page }) => {
  await summary(page, [version(9, "Action items", "# Actions"), version(8, "Recap", "# Recap")]);
  await page.getByRole("button", { name: "2 versions" }).click();
  await expect(page.getByRole("menu", { name: "Versions" })).not.toHaveCSS("display", "flex"); // the versions stack, one per row
  await page.getByRole("menuitemradio", { name: /Recap · big/ }).click();
  expect(await calls(page, "summary_pick")).toEqual([{ id: 5, version: 8 }]);
  await expect(page.getByRole("heading", { name: "Recap", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "2 versions" }).click();
  await page.getByRole("button", { name: /Delete the Action items version/ }).click();
  const menu = page.getByRole("menu", { name: "Versions" });
  await expect(menu).toContainText("Delete this version?"); // asks first: there's no undo
  await menu.getByRole("button", { name: "Cancel" }).click();
  await expect(menu.getByRole("menuitemradio")).toHaveCount(2);
  await page.getByRole("button", { name: /Delete the Action items version/ }).click();
  expect(await calls(page, "summary_delete")).toEqual([]);
  await menu.getByRole("button", { name: "Delete", exact: true }).click();
  expect(await calls(page, "summary_delete")).toEqual([{ id: 5, version: 9 }]);
  await expect(page.getByRole("button", { name: "2 versions" })).toBeHidden();
  await page.getByRole("button", { name: "Edit" }).click();
  const box = page.getByRole("textbox", { name: "Summary text, in Markdown" });
  await expect(box).toHaveValue("# Recap");
  await page.getByRole("button", { name: "Cancel" }).click();
  await expect(box).toBeHidden();
  await page.getByRole("button", { name: "Edit" }).click();
  await box.fill("# My recap");
  await page.getByRole("button", { name: "Save" }).click();
  expect(await calls(page, "summary_edit")).toEqual([{ id: 5, text: "# My recap" }]);
  await expect(page.getByRole("heading", { name: "My recap", level: 1 })).toBeVisible();
  await expect(page.locator(".sum-cost")).toHaveText("Edited · Recap · big · Summarized in 2 parts");
  await page.getByRole("button", { name: "2 versions" }).click();
  await expect(page.getByRole("menuitemradio", { name: /Edited/ })).toHaveCount(1);
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Edit" }).click();
  await box.fill("# Dropped");
  await box.press("Escape");
  await expect(box).toBeHidden();
  await expect(page.getByRole("heading", { name: "My recap", level: 1 })).toBeVisible(); // Esc left the page where it was
  await page.getByRole("button", { name: "Edit" }).click();
  await box.fill("# Kept");
  await box.press("Meta+Enter");
  expect((await calls(page, "summary_edit")).at(-1)).toEqual({ id: 5, text: "# Kept" });
  await expect(page.getByRole("heading", { name: "Kept", level: 1 })).toBeVisible();
});

test("Regenerate: template, prompt and model for this run only, the estimate above $1, then progress, failure and Try again with the same ask", async ({ page }) => {
  await summary(page, [version(9, "Recap", "# Recap")]);
  await page.getByRole("button", { name: "Regenerate" }).click();
  const pop = page.getByRole("dialog", { name: "Regenerate the summary" });
  await expect(pop.getByRole("combobox", { name: "Template" })).toHaveValue("recap");
  await expect(pop.getByRole("textbox", { name: "Instructions" })).toHaveValue("Write a Recap.");
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("1|big");
  await expect(pop.getByText("About $1.40 for this meeting.")).toBeVisible();
  await expect(pop.getByRole("img", { name: "Sends text off this Mac" })).toBeVisible();
  // A modal: Regenerate has focus, and Cancel or Esc closes it without running.
  await expect(pop.getByRole("button", { name: "Regenerate" })).toBeFocused();
  await pop.getByRole("button", { name: "Cancel" }).click();
  await expect(pop).toBeHidden();
  await page.getByRole("button", { name: "Regenerate" }).click();
  await page.keyboard.press("Escape");
  await expect(pop).toBeHidden();
  await expect(page.getByRole("heading", { name: "Recap", level: 1 })).toBeVisible(); // Esc closed it, not the page
  await page.getByRole("button", { name: "Regenerate" }).click();
  await pop.getByRole("combobox", { name: "Template" }).selectOption("actions");
  await expect(pop.getByRole("textbox", { name: "Instructions" })).toHaveValue("List them.");
  await pop.getByRole("textbox", { name: "Instructions" }).fill("Only Priya's items.");
  await pop.getByRole("combobox", { name: "Model" }).selectOption("1|small");
  await expect(pop.getByText(/About \$/)).toBeHidden();
  await pop.getByRole("button", { name: "Regenerate" }).click();
  const ask = { id: 5, template: "Action items", prompt: "Only Priya's items.", provider: 1, model: "small" };
  expect(await calls(page, "summary_run")).toEqual([ask]);
  expect(await calls(page, "ai_set")).toEqual([]);
  await emit(page, "meeting-summary", { id: 5, state: "reading", n: 2, of: 6 });
  await expect(page.getByText("Reading part 2 of 6…")).toBeVisible();
  await expect(page.getByRole("button", { name: "Regenerate" })).toBeDisabled();
  await emit(page, "meeting-summary", { id: 5, state: "merging" });
  await expect(page.getByText("Writing the Action items…")).toBeVisible();
  await emit(page, "meeting-summary", { id: 5, state: "failed", error: "The model is down." });
  await expect(page.getByText("Couldn’t summarize: The model is down.")).toBeVisible();
  await page.getByRole("button", { name: "Try again" }).click();
  expect(await calls(page, "summary_run")).toEqual([ask, ask]);
  // The Summary shows as the model writes it, in place of the one showing, then the kept version takes its place.
  await emit(page, "meeting-summary", { id: 5, state: "writing", text: "# Act" });
  await expect(page.getByRole("heading", { name: "Act", exact: true })).toBeVisible();
  await emit(page, "meeting-summary", { id: 5, state: "writing", text: "# Actions\n\n- Priya: ship" });
  await expect(page.getByText("Priya: ship")).toBeVisible();
  await expect(page.locator(".sum")).toHaveCount(1);
  const before = (await calls(page, "summary_get")).length;
  await emit(page, "meeting-summary", { id: 5, state: "done", version: version(10, "Action items", "# Actions") });
  await expect.poll(async () => (await calls(page, "summary_get")).length).toBe(before + 1);
});

test("no Summary yet: the transcript shows, Main Not set offers AI providers, and with Main set Summarize opens the pop-up", async ({ page }) => {
  await summary(page, [], `ai_get: () => (window.__ai ?? { providers: [], main: null, fast: null }), summary_model: () => { if (!window.__ai) throw "Main model: Not set"; return { provider: 1, model: "big" }; },`);
  await expect(page.locator(".seg")).toHaveCount(2);
  await expect(page.getByText("Set a Main model to summarize")).toBeVisible();
  await page.getByRole("button", { name: "Set up" }).click();
  expect(await calls(page, "settings_open")).toEqual([{ page: "ai" }]);
  await page.evaluate((ai) => ((window as any).__ai = JSON.parse(ai)), AI);
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.getByText("No summary yet")).toBeVisible();
  await page.getByRole("button", { name: "Summarize" }).click();
  const pop = page.getByRole("dialog", { name: "Summarize this meeting" });
  await expect(pop.getByRole("button", { name: "Summarize" })).toBeFocused();
  await page.keyboard.press("Enter"); // the defaults, in one key
  await expect(pop).toBeHidden();
  expect(await calls(page, "summary_run")).toEqual([{ id: 5, template: "Recap", prompt: "Write a Recap.", provider: 1, model: "big" }]);
});

test("no Summary and the AI providers can't be read: it says why instead of showing nothing", async ({ page }) => {
  await open(page, `ai_get: () => { throw "database is locked"; }`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.getByText("Couldn’t read your AI providers: database is locked")).toBeVisible();
});

test("the Summary model, not Main, is Regenerate's default; Not set says to set it and Set up opens Meeting notes", async ({ page }) => {
  await summary(page, [version(9, "Recap", "# Recap")], `summary_model: () => { if (window.__none) throw "Summary model: Not set"; return { provider: 1, model: "small" }; },`);
  await page.getByRole("button", { name: "Regenerate" }).click();
  const pop = page.getByRole("dialog", { name: "Regenerate the summary" });
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("1|small");
  await expect(pop.getByText("Picking a model here doesn’t change your Summary model.")).toBeVisible();
  await page.keyboard.press("Escape");
  await page.evaluate(() => { (window as any).__none = true; (window as any).__sum = { versions: [], showing: null }; });
  await page.getByRole("button", { name: "Back to meetings" }).click();
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.getByText("Set a Summary model to summarize")).toBeVisible();
  await page.getByRole("button", { name: "Set up" }).click();
  expect(await calls(page, "settings_open")).toEqual([{ page: "meetings" }]);
});

test("Regenerate: the Template and Model dropdowns open the app's menu inside the dialog, and a click picks", async ({ page }) => {
  await summary(page, [version(9, "Recap", "# Recap")]);
  await page.getByRole("button", { name: "Regenerate" }).click();
  const pop = page.getByRole("dialog", { name: "Regenerate the summary" });
  await pop.getByRole("combobox", { name: "Template" }).click();
  await page.getByRole("listbox", { name: "Template" }).getByRole("option", { name: "Action items" }).click();
  await expect(pop.getByRole("combobox", { name: "Template" })).toHaveValue("actions");
  await expect(pop.getByRole("textbox", { name: "Instructions" })).toHaveValue("List them.");
  await pop.getByRole("combobox", { name: "Model" }).click();
  await page.getByRole("listbox", { name: "Model" }).getByRole("option", { name: "small" }).click();
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("1|small");
  // Esc shuts the menu, not the dialog.
  await pop.getByRole("combobox", { name: "Model" }).click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("listbox", { name: "Model" })).toBeHidden();
  await expect(pop).toBeVisible();
});

test("Regenerate: a long Model list has a search box that finds a model by a loose match, and Enter picks it", async ({ page }) => {
  const many = Array.from({ length: 20 }, (_, i) => `{ id: "vendor/model-${i}", input_per_m: null, output_per_m: null, context: null, images: null }`).join(",");
  await summary(page, [version(9, "Recap", "# Recap")], `ai_models: () => [${many}, { id: "anthropic/claude-sonnet", input_per_m: null, output_per_m: null, context: null, images: null }],`);
  await page.getByRole("button", { name: "Regenerate" }).click();
  const pop = page.getByRole("dialog", { name: "Regenerate the summary" });
  await pop.getByRole("combobox", { name: "Model" }).click();
  const menu = page.getByRole("listbox", { name: "Model" });
  await page.getByRole("searchbox", { name: "Search" }).fill("clade sonet");
  await expect(menu.getByRole("option")).toHaveText(["anthropic/claude-sonnet"]);
  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("1|anthropic/claude-sonnet");
  await expect(pop).toBeVisible();
});

test("Transcribe again: from the saved audio, through the Local model, another downloaded one or an Endpoint model, for this meeting only", async ({ page }) => {
  const model = (id: string, name: string, installed: boolean) => ({ id, name, installed });
  await open(page, `ai_get: () => (${AI}), meeting_stt_get: () => ({ kind: "local" }), meeting_again: () => {},
    models_list: () => [{ id: "meeting_stt", active: "a", models: ${JSON.stringify([model("a", "Parakeet", true), model("b", "Whisper turbo", true), model("c", "Not here", false)])} }],
    meeting_stt_models: () => [{ id: "openai/whisper-1", input_per_m: null, output_per_m: null, context: null, images: null }],`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await page.getByRole("button", { name: "Transcribe again" }).click();
  const pop = page.getByRole("dialog", { name: "Transcribe again" });
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("l:");
  await pop.getByRole("combobox", { name: "Model" }).click();
  const list = page.getByRole("listbox", { name: "Model" });
  await expect(list.getByRole("option")).toHaveText(["Local model", "Whisper turbo", "openai/whisper-1"]); // meeting notes' own and what isn't downloaded aren't listed twice
  await list.getByRole("option", { name: "Whisper turbo" }).click();
  await pop.getByRole("button", { name: "Transcribe", exact: true }).click();
  expect(await calls(page, "meeting_again")).toEqual([{ id: 5, stt: { kind: "local", model: "b" } }]);
  await expect(pop).toBeHidden();
  await page.getByRole("button", { name: "Transcribe again" }).click();
  await expect(pop.getByRole("combobox", { name: "Model" })).toHaveValue("l:");
  await pop.getByRole("button", { name: "Cancel" }).click();
  await expect(pop).toBeHidden();
  await page.getByRole("button", { name: "Transcribe again" }).click();
  await pop.getByRole("combobox", { name: "Model" }).click();
  await page.getByRole("listbox", { name: "Model" }).getByRole("option", { name: "openai/whisper-1" }).click();
  await expect(pop.getByRole("img", { name: "Sends audio off this Mac" })).toBeVisible();
  await pop.getByRole("button", { name: "Transcribe", exact: true }).click();
  expect((await calls(page, "meeting_again"))[1]).toEqual({ id: 5, stt: { kind: "endpoint", provider: 1, model: "openai/whisper-1" } });
  await expect(pop).toBeHidden();
});

test("Ask is a chat: the thread with what it looked up, a question shows its lookups as they happen, and only the bar's buttons switch the panel", async ({ page }) => {
  const past = [
    { id: 1, role: "user", text: "What was decided?", passages: [], fallback: false, steps: [], model: null, cost: null, created: 1 },
    { id: 2, role: "assistant", text: "Launch stays on the 18th [00:01:15].", passages: [75000], fallback: false, steps: ["Searched “launch”"], model: "opus", cost: { kind: "usd", usd: 0.004 }, created: 1 },
  ];
  const next = { id: 4, role: "assistant", text: "Nobody said.", passages: [], fallback: false, steps: ["Searched “budget”"], model: "opus", cost: { kind: "free" }, created: 2 };
  await summary(page, [], `chat_get: () => (${JSON.stringify(past)}), chat_model: () => ({ provider: 1, model: "opus", off: true }), chat_ask: () => new Promise((r) => (window.__answer = () => r(${JSON.stringify(next)}))),`);
  await page.getByRole("button", { name: "Ask", exact: true }).click();
  const ask = page.getByRole("complementary", { name: "Ask" });
  await expect(ask.getByRole("tab")).toHaveCount(0); // no second set of tabs: Ask and Transcript in the bar choose
  await expect(ask.locator(".q")).toHaveText("What was decided?");
  await expect(ask.locator(".a")).toContainText("Searched “launch”");
  await expect(ask.locator(".a .meta")).toContainText("Looked up 1 passage · opus · $0.0040");
  await ask.getByLabel("Ask about this meeting").fill("What about the budget?");
  await ask.getByLabel("Ask about this meeting").press("Enter");
  await expect(ask.locator(".q").last()).toHaveText("What about the budget?");
  await expect(ask.getByRole("status", { name: "Looking it up" })).toBeVisible();
  await emit(page, "chat-step", { id: 5, text: "Searched “budget”" });
  await expect(ask.locator(".a[aria-busy] .steps")).toHaveText("Searched “budget”");
  // The transcript shows meanwhile; coming back, the question is still being answered.
  await page.getByRole("button", { name: "Transcript", exact: true }).click();
  await expect(page.locator(".seg")).toHaveCount(2);
  await page.getByRole("button", { name: "Ask", exact: true }).click();
  await expect(ask.locator(".a[aria-busy]")).toBeVisible();
  await page.evaluate(() => (window as any).__answer());
  await expect(ask.locator(".a").last()).toContainText("Nobody said.");
  expect(await calls(page, "chat_ask")).toEqual([{ id: 5, question: "What about the budget?" }]);
});

// Folders (story 11): meeting 3 is filed in Acme; meeting 2 has a suggested folder, meeting 5 a failed suggestion.
const FOLDERS = `window.__folders ??= { folders: [{ id: 1, name: "Acme", count: 1 }, { id: 2, name: "1:1s", count: 0 }], suggest: true }`;
const FILED = `${MEETINGS}.map((m) => ({ ...m, folder: m.id === 3 ? 1 : null, hint: m.id === 2 ? { folder: 2 } : m.id === 5 ? { error: "Couldn't reach x" } : null }))`;
const folderFakes = `folders_list: () => (${FOLDERS}), meeting_move: () => {}, folder_hint_dismiss: () => {}, folder_suggest: () => {}, folder_rename: () => {}, folder_delete: ({ id }) => { const f = ${FOLDERS}; f.folders = f.folders.filter((x) => x.id !== id); },
  folder_create: ({ name }) => { (${FOLDERS}).folders.push({ id: 3, name, count: 0 }); return 3; },`;

test("folders sit in the sidebar with an Inbox; picking one lists its meetings, and Clear all stays on All meetings", async ({ page }) => {
  await open(page, folderFakes, FILED);
  const side = page.getByRole("group", { name: "Folders" });
  await expect(side.getByRole("button", { name: /Inbox/ })).toHaveText("Inbox3");
  await expect(side.getByRole("button", { name: /Acme/ })).toHaveText("Acme1");
  await expect(page.getByRole("button", { name: "Clear all" })).toBeVisible();
  await side.getByRole("button", { name: /Acme/ }).click();
  await expect(page.getByRole("heading", { name: "Acme", level: 1 })).toBeVisible();
  await expect(page.getByRole("listitem")).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Clear all" })).toHaveCount(0);
  await side.getByRole("button", { name: /1:1s/ }).click();
  await expect(page.getByRole("heading", { name: "Nothing in 1:1s yet" })).toBeVisible();
  // Rename and delete are in the folder's own header.
  await page.getByRole("button", { name: "Rename folder" }).click();
  await page.getByLabel("Folder name").fill("One on ones");
  await page.getByLabel("Folder name").press("Enter");
  expect(await calls(page, "folder_rename")).toEqual([{ id: 2, name: "One on ones" }]);
  await page.getByRole("button", { name: "Delete folder" }).click();
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  expect(await calls(page, "folder_delete")).toEqual([{ id: 2 }]);
  await expect(page.getByRole("heading", { name: "All meetings", level: 1 })).toBeVisible(); // the folder showing is gone: back to every meeting
  await expect(page.getByRole("listitem")).toHaveCount(4);
  // New folder: typed in the sidebar, and it opens.
  await side.getByRole("button", { name: "New folder" }).click();
  await side.getByLabel("Folder name").fill("Hiring");
  await side.getByLabel("Folder name").press("Enter");
  expect(await calls(page, "folder_create")).toEqual([{ name: "Hiring" }]);
  await expect(page.getByRole("heading", { name: "Hiring", level: 1 })).toBeVisible();
});

test("a meeting moves by Move to, by a drag onto a folder, and by taking its suggestion; a failed suggestion offers Retry", async ({ page }) => {
  await open(page, folderFakes + ` meeting_page: ({ id }) => ({ ...${FILED}.find((m) => m.id === id), segments: [] }),`, FILED);
  const row = (n: number) => page.getByRole("listitem").nth(n); // 5, 4 (failed), 3, 2
  await expect(row(2)).toContainText("Microsoft Teams · Acme"); // All meetings says where each is filed
  await row(0).hover();
  await row(0).getByLabel("Move to").click();
  await page.getByRole("listbox", { name: "Move to" }).getByRole("option", { name: "Acme" }).click();
  expect(await calls(page, "meeting_move")).toEqual([{ id: 5, folder: 1 }]);
  // The suggestion chip: Move takes it, × dismisses it.
  await expect(row(3).locator(".hint")).toContainText("Suggested folder: 1:1s");
  await row(3).getByRole("button", { name: "Move", exact: true }).click();
  expect((await calls(page, "meeting_move")).at(-1)).toEqual({ id: 2, folder: 2 });
  await row(0).locator(".hint").getByRole("button", { name: "Retry" }).click();
  expect(await calls(page, "folder_suggest")).toEqual([{ id: 5 }]);
  await row(0).getByRole("button", { name: "Dismiss the suggestion" }).click();
  expect(await calls(page, "folder_hint_dismiss")).toEqual([{ id: 5 }]);
  // A drag from the row onto the Inbox takes meeting 3 out of Acme, and doesn't open it.
  const from = (await row(2).locator(".meta").boundingBox())!, to = (await page.getByRole("group", { name: "Folders" }).getByRole("button", { name: /Inbox/ }).boundingBox())!;
  await page.mouse.move(from.x + 10, from.y + 4);
  await page.mouse.down();
  await page.mouse.move(to.x + 20, to.y + 10, { steps: 6 });
  await expect(page.locator(".ghost")).toHaveText("Untitled meeting");
  await page.mouse.up();
  expect((await calls(page, "meeting_move")).at(-1)).toEqual({ id: 3, folder: null });
  await expect(page.getByRole("heading", { name: "All meetings", level: 1 })).toBeVisible();
  // On the meeting's own page: the folder picker in the bar.
  await row(2).getByRole("button", { name: "Untitled meeting" }).click();
  await expect(page.getByRole("combobox", { name: "Folder" })).toHaveValue("1");
});

test("a meeting is renamed from its own page: Enter saves, Esc keeps the name and stays on the page", async ({ page }) => {
  await open(page, `meeting_rename: () => {},`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await page.getByRole("button", { name: "Untitled meeting, rename" }).click();
  await page.getByLabel("Meeting name").fill("Launch review");
  await page.getByLabel("Meeting name").press("Escape");
  await expect(page.getByRole("heading", { name: /Untitled meeting/, level: 1 })).toBeVisible(); // still on the page, name unchanged
  expect(await calls(page, "meeting_rename")).toEqual([]);
  await page.getByRole("button", { name: "Untitled meeting, rename" }).click();
  await page.getByLabel("Meeting name").fill("Launch review");
  await page.getByLabel("Meeting name").press("Enter");
  expect(await calls(page, "meeting_rename")).toEqual([{ id: 5, title: "Launch review" }]); // once: the blur after Enter doesn't save again
});

// #463: the minutes of audio an Endpoint got, out of both tracks.
const STT = { provider: "OpenRouter", model: "whisper-large-v3", off: true, cost: { kind: "usd", usd: 0.12 } };
async function sttPage(page: Page, stt: unknown, theme = "auto") {
  await open(page, `meeting_page: () => ({ ...${MEETINGS}[0], duration_ms: 7190000, segments: ${SEGMENTS}, stt: ${JSON.stringify(stt)} }), look_get: () => ({ theme: "${theme}", accent: "blue", glass: "clear", liquid: null, experimental: false, nerds: false, agents: false, ailog: false, frost: 50 }), look_set: () => {},`);
  await page.getByRole("button", { name: "Untitled meeting" }).first().click();
  await expect(page.getByText("Okay, let's start.")).toBeVisible();
}
const transcribedBy = (page: Page) => page.locator(".tmeta", { hasText: "Transcribed by" });

test("a meeting an Endpoint transcribed before the minutes were kept shows the line as before (AC29)", async ({ page }) => {
  await sttPage(page, STT);
  await expect(transcribedBy(page)).toHaveText(/^Transcribed by whisper-large-v3 · OpenRouter · \S+$/);
  await expect(transcribedBy(page)).not.toContainText("min");
});

test("a meeting the Local model transcribed alone has no Transcribed by line (AC31)", async ({ page }) => {
  await sttPage(page, null);
  await expect(transcribedBy(page)).toHaveCount(0);
});

for (const theme of ["light", "dark"]) {
  test(`the minutes sent sit between the provider and the cost, in ${theme} (AC30)`, async ({ page }) => {
    await sttPage(page, { ...STT, sent_ms: 2050000 }, theme);
    await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
    await expect(transcribedBy(page)).toContainText("Transcribed by whisper-large-v3 · OpenRouter · 34 of 240 min sent · ");
    await page.screenshot({ path: `test-results/meeting-stt-sent-${theme}.png` });
  });

  test(`at the narrowest window the line breaks only between its parts, in ${theme} (trial-1 C80, C102)`, async ({ page }) => {
    await page.setViewportSize({ width: 720, height: 800 });
    await sttPage(page, { ...STT, model: "openai/gpt-4o-mini-transcribe", sent_ms: 2050000 }, theme);
    const sent = transcribedBy(page).locator(".part", { hasText: "34 of 240 min sent" });
    expect(await sent.evaluate((e) => e.getClientRects().length)).toBe(1);
    await page.screenshot({ path: `test-results/meeting-stt-sent-720-${theme}.png` });
  });
}

test("after Skip on the pill, the open meeting and the list say it was skipped and offer Write up, with no reload", async ({ page }) => {
  await page.clock.install();
  const fresh = `{ id: 6, title: "Untitled meeting", started: Date.now(), duration_ms: 60000, source_app: null, state: "recorded", failure: null, note: null }`;
  await open(page, `meetings_list: () => ${MEETINGS}.concat(window.__fresh ? [window.__fresh] : []).sort((a, b) => b.started - a.started),
    meeting_page: ({ id }) => ({ ...(id === 6 ? window.__fresh : ${MEETINGS}.find((m) => m.id === id)), segments: [], stt: null, cleanup: null }),`);
  await page.evaluate((f) => ((window as any).__fresh = new Function(`return (${f})`)()), fresh);
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 1_000));
  const now = await page.evaluate(() => Date.now());
  await emit(page, "meeting-stt-ask", { id: 6, at: now + 10_000, default: "local", name: "Whisper", off: true, skip: true });
  await emit(page, "meeting-open", 6);
  await expect(page.getByText("Waiting for your pick on the pill")).toBeVisible();
  // Skip: the backend marks it failed with the skip text and ends the question; no "meeting-notes" follows.
  await page.evaluate(() => Object.assign((window as any).__fresh, { state: "failed", failure: "You skipped the write-up.", skipped: true }));
  await emit(page, "meeting-stt-ask", null);
  await expect(page.getByText("You skipped the write-up.")).toBeVisible();
  await expect(page.getByText(/Writing up your notes/)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Write up" })).toBeVisible();
  await expect(page.getByText("You skipped the write-up.")).not.toHaveClass(/fail/);
});
