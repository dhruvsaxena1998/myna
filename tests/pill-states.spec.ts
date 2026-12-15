import { expect, test, type Page } from "./coverage";
import { box, buttonNames, calls, eachRow, emit, fresh, hud, instrument, lastFrame, norm, openPill, readSlot, rows, settle, slot, squash, STYLES, type Row } from "./pill-fixture";

// #517: the pill's states, slot by slot (spec.md, the state table). Reduce Motion is on unless a test turns it off (A6).
test.setTimeout(240_000);
const byName = (name: string, o: Parameters<typeof rows>[0] = {}) => rows(o).find((r) => r.name === name)!;
const contains = (outer: number[], b: { x: number; y: number; width: number; height: number }, tol = 1) =>
  outer[0] <= b.x + tol && outer[1] <= b.y + tol && outer[0] + outer[2] >= b.x + b.width - tol && outer[1] + outer[3] >= b.y + b.height - tol;

// ---- AC7, AC8, AC9: the slots of each row

async function expectSlots(page: Page, r: Row) {
  const [indicator, label, detail, time] = await Promise.all(["indicator", "label", "detail", "time"].map((s) => readSlot(page, s)));
  expect(indicator.kind, "indicator").toBe(r.indicator);
  expect(norm(label.text), "label").toBe(r.label);
  expect(squash(detail.text), "detail").toBe(squash(r.detail));
  expect(time.kind, "time").toBe(r.time);
  if (!r.label) expect(label.width, "an empty label slot is 0 wide").toBeLessThan(0.5);
  if (!r.detail) expect(detail.width, "an empty detail slot is 0 wide").toBeLessThan(0.5);
  if (!r.time) expect(time.width, "an empty time slot is 0 wide").toBeLessThan(0.5);
  if (!r.buttons.length) expect((await readSlot(page, "buttons")).width, "an empty buttons slot is 0 wide").toBeLessThan(0.5);
  expect(await buttonNames(page), "buttons").toEqual(r.buttons);
}

test("capsule: each state shows the table's slots", async ({ page }) => {
  await openPill(page);
  await eachRow(page, "capsule", {}, (r) => expectSlots(page, r));
});

test("wave: the other states show the table's slots", async ({ page }) => {
  await openPill(page, { style: "wave" });
  await eachRow(page, "wave", {}, async (r) => {
    if (r.voice) return;
    await expectSlots(page, r);
    expect(await page.locator(".spot.on .hud .badge, .spot.on .hud .trace").count(), "no badge and no trace").toBe(0);
  });
});

test("wave: the voice states show the badge and the trace", async ({ page }) => {
  await openPill(page, { style: "wave" });
  const voice = ["Listening, hold", "Listening, menu", "Listening, last 30 s", "Recording", "Stop?", "Paused", "Paused, Stop?", "Writing", "Cleaning up"];
  await eachRow(page, "wave", {}, async (r) => {
    if (!voice.includes(r.name)) return;
    await expect(hud(page).locator(".badge")).toHaveCount(1);
    await expect(hud(page).locator(".trace")).toHaveCount(1);
    const writing = r.name === "Writing" || r.name === "Cleaning up";
    expect(norm((await readSlot(page, "label")).text), "label").toBe(writing ? r.label : "");
    expect((await readSlot(page, "label")).width > 0.5, "label slot").toBe(writing);
    expect((await readSlot(page, "detail")).width, "detail slot is empty").toBeLessThan(0.5);
    if (r.name === "Listening, last 30 s") expect((await readSlot(page, "time")).kind).toBe("left");
  });
  // Mic words don't show in Waveform: "Mic live" is on the status element only.
  await fresh(page, "wave");
  await byName("Recording").play(page);
  await settle(page);
  await expect(hud(page)).not.toContainText("Mic live");
  const liveBadge = await page.locator(".spot.on .hud .badge").evaluate((b) => getComputedStyle(b).backgroundColor);
  // A muted recording: "Muted" as the detail, a grey badge and a flat trace, also while Stop? shows.
  const muted = async () => emit(page, "meeting", { started: (await page.evaluate(() => Date.now())) - 5000, mic: "muted", words: "Muted" });
  await fresh(page, "wave");
  await muted();
  await settle(page);
  expect(norm((await readSlot(page, "detail")).text)).toBe("Muted");
  expect(await page.locator(".spot.on .hud .badge").evaluate((b) => getComputedStyle(b).backgroundColor)).not.toBe(liveBadge);
  const flat = () => page.locator(".spot.on .hud .trace i").evaluateAll((bars) => bars.map((b) => Math.round(b.getBoundingClientRect().height * 10) / 10));
  expect((await flat()).length).toBeGreaterThan(0);
  expect((await flat()).every((h) => h === 3), "every bar 3 points high").toBe(true);
  await page.getByRole("button", { name: "Stop recording", exact: true }).click();
  await settle(page);
  expect(norm((await readSlot(page, "detail")).text)).toBe("Muted");
  expect((await flat()).every((h) => h === 3)).toBe(true);
  // A press on pause: drawn as Paused, with no detail, before the backend answers (Q22).
  await page.getByRole("button", { name: "Pause recording" }).click();
  await settle(page);
  expect(norm((await readSlot(page, "label")).text) || "").toBe("");
  expect((await readSlot(page, "detail")).width).toBeLessThan(0.5);
  await expect(page.getByRole("button", { name: "Resume recording" })).toBeVisible();
  expect(await calls(page, "meeting_pause")).toEqual([{ paused: true }]);
});

test("wave: the trace stays in place from Listening to Writing", async ({ page }) => {
  await openPill(page, { style: "wave" });
  await byName("Listening, hold").play(page);
  await settle(page);
  await expect(hud(page).locator(".trace")).toHaveCount(1);
  await page.evaluate(() => ((document.querySelector(".spot .hud .trace") as any).__same = true));
  for (const state of ["writing", "cleaning"]) {
    await emit(page, "dictation", { state });
    await settle(page);
    await expect(hud(page).locator(".trace")).toHaveCount(1);
    expect(await page.evaluate(() => (document.querySelector(".spot .hud .trace") as any)?.__same === true), `the trace in ${state}`).toBe(true);
  }
});

// ---- AC11 to AC16: sizes

const inside = (page: Page) =>
  page.evaluate(() => {
    const h = document.querySelector(".spot.on .hud")!.getBoundingClientRect();
    const bad: string[] = [];
    const clipped = (el: Element) => {
      let r = el.getBoundingClientRect();
      for (let a = el.parentElement; a && a !== document.querySelector(".spot.on .hud")!.parentElement; a = a.parentElement) {
        const o = getComputedStyle(a).overflowX;
        if (o === "hidden" || o === "clip") {
          const c = a.getBoundingClientRect();
          r = new DOMRect(Math.max(r.left, c.left), r.top, Math.max(0, Math.min(r.right, c.right) - Math.max(r.left, c.left)), r.height);
        }
      }
      return r;
    };
    const check = (el: Element, what: string, r: DOMRect, inset: number) => {
      if (r.left < h.left + inset - 0.5 || r.right > h.right - inset + 0.5) bad.push(`${what} ${el.textContent?.trim().slice(0, 20) ?? ""} at ${r.left.toFixed(1)}..${r.right.toFixed(1)} in ${h.left.toFixed(1)}..${h.right.toFixed(1)}`);
      if (r.left < -0.5 || r.right > innerWidth + 0.5 || r.top < -0.5 || r.bottom > innerHeight + 0.5) bad.push(`${what} outside the window`);
    };
    document.querySelectorAll(".spot.on .hud [data-slot]").forEach((s) => check(s, "slot", s.getBoundingClientRect(), 0));
    document.querySelectorAll(".spot.on .hud button, .spot.on .hud svg, .spot.on .hud kbd, .spot.on .hud .chip, .spot.on .hud .badge").forEach((el) => {
      if (el.getBoundingClientRect().width > 0) check(el, el.tagName.toLowerCase(), el.getBoundingClientRect(), 3);
    });
    document.querySelectorAll(".spot.on .hud [data-slot] *").forEach((el) => {
      const own = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim());
      if (own && !el.closest(".sr-only")) check(el, "text", clipped(el), 3);
    });
    return bad;
  });

test("the longest payloads stay inside the pill", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 }); // the pill window (tauri.conf.json)
  await openPill(page);
  for (const style of STYLES) await eachRow(page, style, { worst: true }, async () => expect(await inside(page)).toEqual([]));
});

test("no state is wider than 480 points", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 });
  await openPill(page);
  for (const style of STYLES)
    await eachRow(page, style, { worst: true }, async () => expect((await box(page)).width).toBeLessThanOrEqual(480.5));
});

test("long text ends in an ellipsis", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 });
  await openPill(page);
  // The element of a slot that cuts its text with "…", and how wide it is.
  const cut = (name: string, selector = "*") =>
    page.evaluate(([n, sel]) => {
      const s = document.querySelector(`.spot.on .hud [data-slot="${n}"]`)!;
      const el = [s, ...s.querySelectorAll(sel)].find((e) => getComputedStyle(e).textOverflow === "ellipsis") as HTMLElement | undefined;
      return el ? { width: el.getBoundingClientRect().width, cut: el.scrollWidth > el.clientWidth + 0.5 } : null;
    }, [name, selector]);
  for (const style of STYLES) {
    await fresh(page, style);
    await byName("Error", { worst: true }).play(page);
    await settle(page);
    const label = await cut("label");
    expect(label, `${style} label cut`).toMatchObject({ cut: true });
    expect(label!.width).toBeLessThanOrEqual(160.5);
    const detail = await cut("detail");
    expect(detail, `${style} detail cut`).toMatchObject({ cut: true });
    expect(detail!.width).toBeLessThanOrEqual(200.5);
    // The provider's name is cut at 110 points, and its off-device icon still shows (Q29).
    await fresh(page, style);
    await byName("Transcribe, Local first", { worst: true }).play(page);
    await settle(page);
    const prov = await page.evaluate(() => {
      const p = [...document.querySelectorAll<HTMLElement>(".spot.on .hud [data-slot=buttons] *")].find((e) => getComputedStyle(e).textOverflow === "ellipsis");
      const chip = document.querySelector<HTMLElement>('.spot.on .hud [role="img"][aria-label="Sends audio off this Mac"]');
      return { name: p ? { width: p.getBoundingClientRect().width, cut: p.scrollWidth > p.clientWidth + 0.5 } : null, chip: chip ? { full: chip.scrollWidth <= chip.clientWidth + 0.5, w: chip.getBoundingClientRect().width } : null };
    });
    expect(prov.name, `${style} provider name`).toMatchObject({ cut: true });
    expect(prov.name!.width).toBeLessThanOrEqual(110.5);
    expect(prov.chip).toMatchObject({ full: true });
    expect(prov.chip!.w).toBeGreaterThan(0);
  }
  // Capsule's Listening hint has no 200-point maximum: Ctrl+Alt+Shift+Space shows in full, keycaps included (A17).
  await fresh(page, "capsule");
  await emit(page, "dictation", { state: "listening", hold: true, key: "Ctrl+Alt+Shift+Space", limit: 300 });
  await settle(page);
  expect(await cut("detail")).toBeNull();
  expect((await readSlot(page, "detail")).width, "wider than 200 points").toBeGreaterThan(200);
  expect(await page.evaluate(() => [...document.querySelectorAll<HTMLElement>(".spot.on .hud [data-slot=detail] *")].every((e) => e.scrollWidth <= e.clientWidth + 0.5))).toBe(true);
  expect(await page.locator(".spot.on .hud [data-slot=detail] kbd").count()).toBeGreaterThan(0);
  expect(await inside(page)).toEqual([]);
});

test("only the detail gives way at 480 points", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 });
  await openPill(page);
  const widths = (name: string) => Promise.all(["label", "time", "buttons"].map(async (s) => (await readSlot(page, s)).width));
  let squeezed = 0;
  for (const style of STYLES)
    for (const long of rows({ worst: true })) {
      if (long.name.startsWith("Listening") || long.name === "Listening, last 30 s" || !long.detail) continue; // the Listening hint isn't cut (Q12)
      await fresh(page, style);
      await long.play(page);
      await settle(page);
      const cut = await page.evaluate(() => {
        const s = document.querySelector(".spot.on .hud [data-slot=detail]")!;
        const el = [s, ...s.querySelectorAll("*")].find((e) => getComputedStyle(e).textOverflow === "ellipsis") as HTMLElement | undefined;
        return el ? { width: el.getBoundingClientRect().width, cut: el.scrollWidth > el.clientWidth + 0.5 } : null;
      });
      if (!cut?.cut) continue; // the detail got all it asked for: nothing to check
      squeezed++;
      const hudW = (await box(page)).width;
      expect(Math.abs(hudW - 480) <= 1 || Math.abs(cut.width - 200) <= 1, `${style} ${long.name}: 480 wide, or 200 for the detail (pill ${hudW}, detail ${cut.width})`).toBe(true);
      const worstWidths = await widths(long.name);
      await fresh(page, style);
      await byName(long.name, { worst: true, short: true }).play(page);
      await settle(page);
      const shortWidths = await widths(long.name);
      worstWidths.forEach((w, i) => expect(Math.abs(w - shortWidths[i]), `${style} ${long.name}: slot ${["label", "time", "buttons"][i]}`).toBeLessThanOrEqual(1));
    }
  expect(squeezed, "some worst-case row must squeeze its detail").toBeGreaterThan(0);
});

test("one row height per style", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES) await eachRow(page, style, {}, async () => expect((await box(page)).height).toBeCloseTo(style === "capsule" ? 40 : 44, 0));
});

test("a trailing button sits at the style's inset", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES)
    await eachRow(page, style, {}, async (r) => {
      if (!r.buttons.length) return;
      const edge = await page.evaluate(() => {
        const bs = document.querySelectorAll<HTMLElement>(".spot.on .hud [data-slot=buttons] button");
        return document.querySelector(".spot.on .hud")!.getBoundingClientRect().right - bs[bs.length - 1].getBoundingClientRect().right;
      });
      expect(edge).toBeCloseTo(style === "capsule" ? 6 : 7, 0);
    });
});

test("icons, never emoji", async ({ page }) => {
  await openPill(page);
  const iconOnly = ["Good dictation", "Bad dictation", "Hide recording pill", "Pause recording", "Resume recording", "Stop recording", "Dismiss"];
  for (const style of STYLES)
    await eachRow(page, style, {}, async (r) => {
      const found = await page.evaluate(() => {
        const text = [...document.querySelectorAll(".spot.on .hud")].map((h) => h.textContent).join("");
        const bare = [...document.querySelectorAll<HTMLElement>(".spot.on .hud button")].filter((b) => !b.textContent!.trim());
        const mark = document.querySelectorAll(".spot.on .hud [data-slot=indicator] [data-kind=check] svg, .spot.on .hud [data-slot=indicator] [data-kind=warn] svg").length;
        return { emoji: text.match(/\p{Extended_Pictographic}/gu) ?? [], bare: bare.map((b) => b.querySelectorAll("svg").length), mark };
      });
      expect(found.emoji).toEqual([]);
      expect(found.bare.length, "every button without words is in the pill's row").toBe(r.buttons.filter((n) => iconOnly.includes(n)).length);
      for (const n of found.bare) expect(n, "a button with no words holds one svg").toBe(1);
      expect(found.mark, "a status mark is one line icon").toBe(r.indicator === "check" || r.indicator === "warn" ? 1 : 0);
    });
});

// ---- AC18, AC68, AC69: what the buttons do

test("each button calls today's command", async ({ page }) => {
  await openPill(page);
  const press = async (rowName: string, button: string, cmd: string, args: unknown) => {
    await fresh(page, "capsule");
    await byName(rowName).play(page);
    await settle(page);
    await page.getByRole("button", { name: button, exact: true }).click();
    expect((await calls(page, cmd)).at(-1) ?? "not called", `${button} calls ${cmd}`).toEqual(args ?? {}); // invoke(cmd) sends {}
  };
  await press("Ask", "Good dictation", "feedback_set", { trace: 7, rating: "up", corrected: null });
  await press("Ask", "Bad dictation", "feedback_set", { trace: 7, rating: "down", corrected: null });
  await press("After thumbs down", "Fix it", "dictation_fix", { trace: 7 });
  await press("Call detected", "Start notes", "call_start", undefined);
  await press("Call detected", "Dismiss", "call_dismiss", undefined);
  await press("Recording", "Pause recording", "meeting_pause", { paused: true });
  await press("Paused", "Resume recording", "meeting_pause", { paused: false });
  await press("Stop?", "Stop recording now", "call_stop", undefined);
  await press("Call ended", "Keep recording", "call_keep", undefined);
  await press("Call ended", "Stop now", "call_stop", undefined);
  await press("Transcribe, Local first", "Local, default", "meeting_stt_choose", { id: 12, endpoint: false });
  await press("Transcribe, Local first", "Whisper Sends audio off this Mac", "meeting_stt_choose", { id: 12, endpoint: true });
  await press("Transcribe now", "Transcribe now, default", "meeting_stt_choose", { id: 12, endpoint: false });
  await press("Transcribe, Local first", "Skip", "meeting_stt_skip", { id: 12 });
  await press("Notes saved", "Open", "meeting_open", { id: 7 });
  await press("Notes failed", "Try again", "meeting_retry", { id: 7 });
});

test("a pressed thumbs button takes no second press", async ({ page }) => {
  await openPill(page);
  for (const [rowName, button] of [["After thumbs up", "Good dictation"], ["After thumbs down", "Bad dictation"]] as const) {
    await fresh(page, "capsule");
    await byName(rowName).play(page);
    await settle(page);
    const pressed = page.getByRole("button", { name: button, exact: true });
    await expect(pressed).toBeDisabled();
    const before = (await calls(page, "feedback_set")).length;
    expect(before).toBe(1);
    await pressed.click({ force: true });
    expect((await calls(page, "feedback_set")).length, rowName).toBe(before);
  }
});

test("hide, the first stop and close call no command", async ({ page }) => {
  await page.clock.install();
  await openPill(page);
  const quiet = async () => {
    for (const c of ["call_stop", "meeting_pause", "call_dismiss", "meeting_open", "meeting_retry"]) expect(await calls(page, c), c).toEqual([]);
  };
  // Hide shows the Hidden row.
  await fresh(page, "capsule");
  await byName("Recording").play(page);
  await settle(page);
  await page.getByRole("button", { name: "Hide recording pill" }).click();
  await settle(page);
  expect((await readSlot(page, "indicator")).kind).toBe("glyph");
  await quiet();
  // The first press on stop shows Stop? and calls nothing; it goes back after 3 s, also while paused.
  for (const rowName of ["Recording", "Paused"]) {
    await fresh(page, "capsule");
    await byName(rowName).play(page);
    await settle(page);
    await page.getByRole("button", { name: "Stop recording", exact: true }).click();
    await expect(page.getByRole("button", { name: "Stop recording now" })).toBeVisible();
    await quiet();
    await page.clock.runFor(3500);
    await expect(page.getByRole("button", { name: "Stop recording", exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Stop recording now" })).toHaveCount(0);
    await quiet();
  }
  // Close on Notes saved and on Notes failed makes the pill go.
  for (const rowName of ["Notes saved", "Notes failed"]) {
    await fresh(page, "capsule");
    await byName(rowName).play(page);
    await settle(page);
    await page.getByRole("button", { name: "Dismiss" }).click();
    await expect(page.locator(".spot.on")).toHaveCount(0);
    await quiet();
  }
});

// ---- AC31: the click rects of the meeting pills

test("a meeting pill's click rect is the pill", async ({ page }) => {
  await openPill(page);
  await instrument(page);
  for (const style of STYLES)
    await eachRow(page, style, {}, async (r) => {
      if (!r.meeting) return;
      await expect.poll(async () => (await lastFrame(page))?.hits.length).toBe(1);
      const f = (await lastFrame(page))!;
      const b = await box(page);
      for (const [i, v] of [b.x, b.y, b.width, b.height].entries()) expect(Math.abs(f.hits[0][i] - v), `${r.name} rect ${i}`).toBeLessThanOrEqual(1);
    });
});

// ---- AC47 to AC49: VoiceOver

test("the status element says each state's words", async ({ page }) => {
  await openPill(page);
  await expect(page.locator('[role="status"]')).toHaveCount(1);
  expect(norm(await page.locator('[role="status"]').textContent())).toBe("");
  for (const style of STYLES)
    await eachRow(page, style, {}, async (r) => {
      const status = page.locator('[role="status"]');
      await expect(status, `${style} ${r.name}: one status element`).toHaveCount(1);
      expect(norm(await status.textContent()), `${style} ${r.name}`).toBe(r.words);
      const b = await status.boundingBox();
      expect(!b || (b.width <= 1.5 && b.height <= 1.5), "visually hidden").toBe(true);
      expect(await status.evaluate((e) => !e.closest(".hud"))).toBe(true);
    });
  await fresh(page, "capsule");
  await emit(page, "dictation", { state: "added" });
  await expect(page.locator('[role="status"]')).toHaveText("Added");
  await emit(page, "dictation", { state: "idle" });
  await expect(page.locator(".spot.on")).toHaveCount(0);
  expect(norm(await page.locator('[role="status"]').textContent()), "empty when no pill shows").toBe("");
});

test("the status text does not change with the clock", async ({ page }) => {
  await page.clock.install();
  await openPill(page);
  for (const name of ["Listening, menu", "Listening, last 30 s", "Recording", "Call ended", "Transcribe, Local first"]) {
    await fresh(page, "capsule");
    await byName(name).play(page);
    await settle(page);
    const before = norm(await page.locator('[role="status"]').textContent());
    expect(before, name).not.toBe("");
    await page.clock.runFor(3000);
    expect(norm(await page.locator('[role="status"]').textContent()), name).toBe(before);
  }
});

test("the shell is not a live region and its buttons are named", async ({ page }) => {
  await openPill(page);
  for (const style of STYLES)
    await eachRow(page, style, {}, async (r) => {
      expect(await page.locator(".spot [aria-live], .spot .hud[role], .spot[role='status'], .hud [role='status']").count(), `${r.name}: no live region in the shell`).toBe(0);
      for (const name of r.buttons) await expect(page.getByRole("button", { name, exact: true }), `${r.name}: ${name}`).toHaveCount(1);
    });
});

// ---- AC78: the buttons' tooltips

test("the buttons keep today's tooltips", async ({ page }) => {
  await openPill(page);
  const titles = async (rowName: string, o: Parameters<typeof rows>[0] = {}) => {
    await fresh(page, "capsule");
    await byName(rowName, o).play(page);
    await settle(page);
    return page.locator(".spot.on .hud button").evaluateAll((bs) => bs.map((b) => [b.getAttribute("aria-label") ?? b.textContent?.trim() ?? "", b.getAttribute("title")]));
  };
  const title = (all: (string | null)[][], name: RegExp) => all.find(([n]) => name.test(n ?? ""))?.[1];
  const ask = await titles("Ask");
  expect(title(ask, /^Good dictation/)).toBe("Good dictation");
  expect(title(ask, /^Bad dictation/)).toBe("Bad dictation");
  const rec = await titles("Recording");
  expect(title(rec, /^Hide/)).toBe("Hide (click it to bring it back)");
  expect(title(rec, /^Pause/)).toBe("Pause");
  expect(title(rec, /^Stop/)).toBe("Stop");
  expect(title(await titles("Paused"), /^Resume/)).toBe("Resume");
  // The provider's button: its full name, also when the name is cut at 110 points.
  const worst = await titles("Transcribe, Local first", { worst: true });
  expect(title(worst, /^A provider/)).toBe("A provider with a forty character name!!");
  expect(title(await titles("Transcribe, Local first"), /^Whisper/)).toBe("Whisper");
});

// ---- AC77: a pill that goes shows no button

test("a pill that goes shows no button", async ({ page }) => {
  await page.clock.install();
  await openPill(page);
  await instrument(page);
  const goneButtons = async (what: string) => {
    await expect(page.locator(".spot.on"), `${what}: the pill starts to go`).toHaveCount(0);
    expect(await page.locator(".spot button").count(), `${what}: no button element`).toBe(0);
    await expect.poll(async () => (await lastFrame(page))?.hits, what).toEqual([]);
  };
  for (const style of STYLES) {
    const go = async (rowName: string, ms: number, what: string) => {
      await fresh(page, style);
      await instrument(page);
      await byName(rowName).play(page);
      await settle(page);
      expect(await page.locator(".spot button").count()).toBeGreaterThan(0);
      await page.clock.runFor(ms);
      await goneButtons(`${style} ${what}`);
    };
    await go("Ask", 4100, "the Ask after 4 s");
    await go("Notes saved", 8100, "Notes saved after 8 s");
    for (const [rowName, button] of [["Call detected", "Dismiss"], ["Notes failed", "Dismiss"]] as const) {
      await fresh(page, style);
      await instrument(page);
      await byName(rowName).play(page);
      await settle(page);
      await page.getByRole("button", { name: button }).click();
      await goneButtons(`${style} close on ${rowName}`);
    }
    await fresh(page, style);
    await instrument(page);
    await byName("Call detected").play(page);
    await settle(page);
    await emit(page, "call", { state: "none" });
    await goneButtons(`${style} a call that goes`);
  }
});

// ---- AC79: Myna's own error and warning texts show in full

const OWN: [string, string | null][] = [
  ["Didn’t hear anything", "Hold the keys while you talk"],
  ["Didn’t hear anything", "Talk, then stop it in the menu"],
  ["Needs Input Monitoring", "Allow it in Settings › Voice typing"],
  ["Needs the Microphone", "Allow it in Settings › Voice typing"],
  ["Needs Accessibility", "Allow it in Settings › Voice typing"],
  ["No speech model", null],
  ["Couldn’t add your words", null],
  ["Couldn’t start notes", "Try the shortcut or the menu"],
  ["Couldn’t start notes", "Allow Microphone in Settings"],
  ["Can’t hear the call", "Allow System Audio in Settings"],
];

test("Myna's own error and warning texts show in full", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 100 });
  await openPill(page);
  const wide = (name: string) =>
    page.evaluate((n) => {
      const s = document.querySelector(`.spot.on .hud [data-slot="${n}"]`)!;
      return [s, ...s.querySelectorAll<HTMLElement>("*")].filter((e) => [...e.childNodes].some((c) => c.nodeType === 3 && c.textContent!.trim())).map((e) => ({ scroll: (e as HTMLElement).scrollWidth, client: (e as HTMLElement).clientWidth }));
    }, name);
  for (const style of STYLES)
    for (const [title, hint] of OWN) {
      await fresh(page, style);
      await emit(page, "dictation", { state: "error", title, hint: hint ?? "x" });
      await settle(page);
      expect(norm((await readSlot(page, "label")).text), `${style} title`).toBe(title);
      for (const w of await wide("label")) expect(w.scroll, `${style} "${title}" is cut`).toBeLessThanOrEqual(w.client + 0.5);
      if (hint) {
        expect(norm((await readSlot(page, "detail")).text), `${style} hint`).toBe(hint);
        for (const w of await wide("detail")) expect(w.scroll, `${style} "${hint}" is cut`).toBeLessThanOrEqual(w.client + 0.5);
      }
    }
});
