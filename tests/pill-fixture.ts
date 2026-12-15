import { expect, type Page } from "./coverage";
import { fakeTauri } from "./tauri";

// #517: the state table of the spec as the Playwright specs play it ("the fixture"), and the helpers the pill specs share.
// The selectors are the ones of design.md, "Selectors the tests use": `.spot.on`, `.hud`, `[data-slot]`, `[data-kind]`.

export type StyleName = "capsule" | "wave";
export const STYLES: StyleName[] = ["capsule", "wave"];
export const PLACES = ["bottom", "top", "bottom-right", "top-right"];

export const emit = (page: Page, event: string, payload: unknown) => page.evaluate(([e, p]) => (window as any).__emit(e, p), [event, payload] as const);
export const calls = (page: Page, cmd: string): Promise<any[]> => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);
export const norm = (s: string | null | undefined) => (s ?? "").replace(/\s+/g, " ").trim();
export const squash = (s: string | null | undefined) => (s ?? "").replace(/\s+/g, "");

const LOOK = { theme: "auto", accent: "blue", glass: "clear", liquid: true, experimental: true, nerds: false, agents: false, ailog: false, frost: 50 };
export const glassLook = (more: object = {}) => ({ ...LOOK, ...more });

type Open = { style?: StyleName; place?: string; glass?: boolean | object; motion?: "reduce" | "no-preference"; more?: string };
const HANDLERS = `call_start: () => null, call_dismiss: () => null, call_keep: () => null, call_stop: () => null, meeting_pause: () => null,
  meeting_stt_choose: () => null, meeting_stt_skip: () => null, meeting_open: () => null, meeting_retry: () => null, pill_frame: () => null,`;

/** The pill page with the fake backend. Reduce Motion is on unless `motion` says otherwise (the config's default). */
export async function openPill(page: Page, o: Open = {}) {
  const look = { style: o.style ?? "capsule", place: o.place ?? "bottom" };
  const glass = o.glass ? `look_get: () => (${JSON.stringify(glassLook(typeof o.glass === "object" ? o.glass : {}))}),` : "";
  await page.emulateMedia({ reducedMotion: o.motion ?? "reduce" });
  await fakeTauri(page, `{ pill_look_get: () => (${JSON.stringify(look)}), ${glass} ${HANDLERS} ${o.more ?? ""} }`);
  await load(page);
}
export async function load(page: Page) {
  await page.goto("/pill");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c[0] === "plugin:event|listen").length)).toBeGreaterThanOrEqual(12);
}
/** A clean page in `style`: the fixture's rows are played one after another, and a state must not leak into the next. */
export async function fresh(page: Page, style: StyleName, place = "bottom") {
  await load(page);
  await emit(page, "pill-look", { style, place });
}

/** Logs the time and the arguments of each `pill_frame` into `window.__pf`. Call it after the page has loaded. */
export const instrument = (page: Page) =>
  page.evaluate(() => {
    const t = (window as any).__TAURI_INTERNALS__;
    const inv = t.invoke;
    (window as any).__pf = [];
    t.invoke = (cmd: string, args: any, ...rest: any[]) => {
      if (cmd === "pill_frame") (window as any).__pf.push({ t: performance.now(), hits: args?.hits, glass: args?.glass });
      return inv(cmd, args, ...rest);
    };
  });
export const frames = (page: Page): Promise<{ t: number; hits: number[][]; glass: any[] }[]> => page.evaluate(() => (window as any).__pf ?? (window as any).__calls.filter((c: any) => c[0] === "pill_frame").map((c: any) => ({ t: 0, ...c[1] })));
export const lastFrame = async (page: Page) => (await frames(page)).at(-1) ?? null;

export const hud = (page: Page) => page.locator(".spot.on .hud");
export const slot = (page: Page, name: string) => page.locator(`.spot.on .hud [data-slot="${name}"]`);
export const box = async (page: Page) => (await hud(page).boundingBox())!;

/** Waits until the pill shows and its width has stopped moving. */
export async function settle(page: Page) {
  await expect(page.locator(".spot.on .hud")).toBeVisible();
  let last = -1, same = 0;
  for (let i = 0; i < 80 && same < 3; i++) {
    const w = await page.evaluate(() => document.querySelector(".spot.on .hud")?.getBoundingClientRect().width ?? -1);
    same = w === last ? same + 1 : 0;
    last = w;
    await page.waitForTimeout(40);
  }
}

/** What one slot of the shown pill holds. */
export const readSlot = (page: Page, name: string) =>
  page.evaluate((n) => {
    const s = document.querySelector<HTMLElement>(`.spot.on .hud [data-slot="${n}"]`);
    const kind = s?.querySelector<HTMLElement>("[data-kind]")?.dataset.kind ?? null;
    return { found: !!s, width: s?.getBoundingClientRect().width ?? -1, kind, text: s?.textContent ?? "" };
  }, name);

/** The accessible names of the buttons in the buttons slot, in order. */
export async function buttonNames(page: Page): Promise<string[]> {
  await expect(slot(page, "buttons"), "the buttons slot").toHaveCount(1);
  const snap = await slot(page, "buttons").ariaSnapshot();
  return [...snap.matchAll(/- button "((?:[^"\\]|\\.)*)"/g)].map((m) => m[1]);
}

// Words of the worst-case fixture.
const lorem = (n: number) => "Alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa".slice(0, n).trim();
export type Row = {
  name: string;
  meeting: boolean; // a meeting row (the Hidden rows included), not a dictation row
  voice: boolean; // a row about the voice: Waveform draws the badge and the trace
  notes?: boolean; // the page can't clear a notes pill: load the page again
  indicator: string;
  label: string;
  detail: string;
  time: "clock" | "left" | "pct" | null;
  buttons: string[];
  words: string; // the status element's text (AC47)
  play: (page: Page) => Promise<void>;
};

/** The fixture. `worst` gives the worst-case fixture's payloads; `short` replaces each detail with one word (AC67). */
export function rows({ worst = false, short = false }: { worst?: boolean; short?: boolean } = {}): Row[] {
  const key = worst ? "LCtrl+RAlt+LShift+Space" : "Alt+Space";
  const keys = worst ? "⌃L⌥R⇧LSpace" : "⌥Space";
  const spoken = worst ? "Left Control Right Option Left Shift Space" : "Option Space";
  const title = worst ? lorem(80) : "Needs the Microphone";
  const hint = short ? "Ok" : worst ? lorem(80) : "Allow it in Settings › Voice typing";
  const reason = short ? "Ok" : worst ? lorem(80) : "Timed out";
  const mic = short ? "Ok" : worst ? lorem(60) : "Mic live";
  const where = short ? "Ok" : worst ? lorem(80) : "Chrome";
  const provider = worst ? "A provider with a forty character name!!" : "Whisper";
  const failure = short ? "Ok" : worst ? lorem(80) : "It broke";
  const started = async (page: Page) => (await page.evaluate(() => Date.now())) - (worst ? 3_700_000 : 65_000);
  const click = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();
  const dictation = (page: Page, v: object) => emit(page, "dictation", v);
  const listen = (hold: boolean, limit = 300) => (page: Page) => dictation(page, { state: "listening", hold, key, limit });
  const ask = async (page: Page, v: object) => (await dictation(page, v), await emit(page, "dictation-ask", 7));
  const added = (page: Page) => ask(page, { state: "added" });
  const fallback = (page: Page) => ask(page, { state: "fallback", reason });
  const recording = async (page: Page) => emit(page, "meeting", { started: await started(page), mic: null, words: mic });
  const paused = async (page: Page) => emit(page, "meeting", { started: await started(page), mic: "paused", words: "Paused" });
  const offer = (page: Page) => emit(page, "call", { state: "offer", title: "Meeting detected", label: where });
  const sttAsk = async (page: Page, v: object) => emit(page, "meeting-stt-ask", { id: 12, at: (await page.evaluate(() => Date.now())) + 10_000, default: "local", name: provider, off: true, skip: true, ...v });
  const notes = (page: Page, v: object) => emit(page, "meeting-notes", { id: 7, state: "transcribing", progress: 0.4, error: null, ...v });
  const fb = ["Good dictation", "Bad dictation"];
  const stopNames = (stopAsk: boolean) => (stopAsk ? "Stop recording now" : "Stop recording");
  const chip = " Sends audio off this Mac";
  const row = (r: Partial<Row> & Pick<Row, "name" | "indicator" | "label" | "detail" | "time" | "buttons" | "play">): Row => ({ meeting: false, voice: false, words: norm(`${r.label} ${r.detail}`), ...r });
  return [
    row({ name: "Listening, hold", voice: true, indicator: "bars", label: "Listening", detail: `Release ${keys} to paste`, time: "clock", buttons: [], words: `Listening Release ${spoken} to paste`, play: listen(true) }),
    row({ name: "Listening, menu", voice: true, indicator: "bars", label: "Listening", detail: `Press ${keys} again to paste`, time: "clock", buttons: [], words: `Listening Press ${spoken} again to paste`, play: listen(false) }),
    row({ name: "Listening, last 30 s", voice: true, indicator: "bars", label: "Listening", detail: "Adding in", time: "left", buttons: [], words: "Listening", play: listen(false, 25) }),
    row({ name: "Writing", voice: true, indicator: "spin", label: "Writing…", detail: "", time: null, buttons: [], play: (p) => dictation(p, { state: "writing" }) }),
    row({ name: "Cleaning up", voice: true, indicator: "spin", label: "Cleaning up…", detail: "", time: null, buttons: [], play: (p) => dictation(p, { state: "cleaning" }) }),
    row({ name: "Added", indicator: "check", label: "Added", detail: "", time: null, buttons: [], play: (p) => dictation(p, { state: "added" }) }),
    row({ name: "Added without cleanup", indicator: "warn", label: "Added without cleanup", detail: reason, time: null, buttons: [], play: (p) => dictation(p, { state: "fallback", reason }) }),
    row({ name: "Error", indicator: "warn", label: title, detail: hint, time: null, buttons: [], play: (p) => dictation(p, { state: "error", title, hint }) }),
    row({ name: "Ask", indicator: "check", label: "Added", detail: "", time: null, buttons: fb, play: added }),
    row({ name: "After thumbs up", indicator: "check", label: "Added", detail: "", time: null, buttons: ["Good dictation"], play: async (p) => (await added(p), await click(p, "Good dictation")) }),
    row({ name: "After thumbs down", indicator: "check", label: "Added", detail: "", time: null, buttons: ["Bad dictation", "Fix it"], play: async (p) => (await added(p), await click(p, "Bad dictation")) }),
    row({ name: "Ask, after Added without cleanup", indicator: "warn", label: "Added without cleanup", detail: reason, time: null, buttons: fb, play: fallback }),
    row({ name: "After thumbs up, after Added without cleanup", indicator: "warn", label: "Added without cleanup", detail: reason, time: null, buttons: ["Good dictation"], play: async (p) => (await fallback(p), await click(p, "Good dictation")) }),
    row({ name: "After thumbs down, after Added without cleanup", indicator: "warn", label: "Added without cleanup", detail: reason, time: null, buttons: ["Bad dictation", "Fix it"], play: async (p) => (await fallback(p), await click(p, "Bad dictation")) }),
    row({ name: "Call detected", meeting: true, indicator: "live", label: "Meeting detected", detail: where, time: null, buttons: ["Start notes", "Dismiss"], play: offer }),
    row({ name: "Recording", meeting: true, voice: true, indicator: "rec", label: "Recording", detail: mic, time: "clock", buttons: ["Hide recording pill", "Pause recording", stopNames(false)], play: recording }),
    row({ name: "Stop?", meeting: true, voice: true, indicator: "rec", label: "Recording", detail: mic, time: "clock", buttons: ["Hide recording pill", "Pause recording", stopNames(true)], play: async (p) => (await recording(p), await click(p, "Stop recording")) }),
    row({ name: "Paused", meeting: true, voice: true, indicator: "still", label: "Paused", detail: "", time: "clock", buttons: ["Hide recording pill", "Resume recording", stopNames(false)], play: paused }),
    row({ name: "Paused, Stop?", meeting: true, voice: true, indicator: "still", label: "Paused", detail: "", time: "clock", buttons: ["Hide recording pill", "Resume recording", stopNames(true)], play: async (p) => (await paused(p), await click(p, "Stop recording")) }),
    row({ name: "Hidden", meeting: true, indicator: "glyph", label: "", detail: "", time: null, buttons: [], words: "Recording", play: async (p) => (await recording(p), await click(p, "Hide recording pill")) }),
    row({ name: "Hidden, paused", meeting: true, indicator: "glyph-still", label: "", detail: "", time: null, buttons: [], words: "Recording paused", play: async (p) => (await paused(p), await click(p, "Hide recording pill")) }),
    row({ name: "Call ended", meeting: true, indicator: "rec", label: "Call ended", detail: "Stopping in", time: "left", buttons: ["Keep recording", "Stop now"], words: "Call ended", play: async (p) => (await recording(p), await emit(p, "call", { state: "ending", at: (await p.evaluate(() => Date.now())) + 30_000 })) }),
    row({ name: "Transcribe, Local first", meeting: true, indicator: "live", label: "Transcribe", detail: "", time: "left", buttons: ["Local, default", `${provider}${chip}`, "Skip"], play: (p) => sttAsk(p, { default: "local" }) }),
    row({ name: "Transcribe, provider first", meeting: true, indicator: "live", label: "Transcribe", detail: "", time: "left", buttons: [`${provider}, default${chip}`, "Local", "Skip"], play: (p) => sttAsk(p, { default: "endpoint" }) }),
    row({ name: "Transcribe now", meeting: true, indicator: "live", label: "Transcribe", detail: "", time: "left", buttons: ["Transcribe now, default", "Skip"], play: (p) => sttAsk(p, { name: null, off: null }) }),
    row({ name: "Writing up notes", meeting: true, notes: true, indicator: "spin", label: "Writing up notes", detail: "", time: "pct", buttons: [], play: (p) => notes(p, {}) }),
    row({ name: "Notes saved", meeting: true, notes: true, indicator: "check", label: "Notes saved", detail: "", time: null, buttons: ["Open", "Dismiss"], play: (p) => notes(p, { state: "done", progress: 1 }) }),
    row({ name: "Notes failed", meeting: true, notes: true, indicator: "warn", label: "Couldn’t write up notes", detail: failure, time: null, buttons: ["Try again", "Dismiss"], play: (p) => notes(p, { state: "failed", progress: 0, error: failure }) }),
    row({ name: "Notes failed, unread pick", meeting: true, notes: true, indicator: "warn", label: "Couldn’t write up notes", detail: failure, time: null, buttons: ["Open", "Dismiss"], play: (p) => notes(p, { state: "failed", progress: 0, error: failure, unread_pick: true }) }),
  ];
}

/** Plays every row of the fixture in `style`, one fresh page each, and calls `check` once the pill has settled. */
export async function eachRow(page: Page, style: StyleName, o: Parameters<typeof rows>[0], check: (row: Row) => Promise<void>) {
  for (const r of rows(o)) {
    await fresh(page, style);
    await r.play(page);
    await settle(page);
    try {
      await check(r);
    } catch (e) {
      throw new Error(`${style}, row "${r.name}": ${(e as Error).message}`);
    }
  }
}

/** The recorder: calls `fn` in the page, then reads the pill's width and height on each animation frame for `ms`. */
export const sample = (page: Page, steps: [string, unknown][], ms = 700) =>
  page.evaluate(
    async ([steps, ms]) => {
      const out: { w: number; h: number }[] = [];
      const read = () => {
        const r = document.querySelector(".spot .hud")?.getBoundingClientRect();
        out.push({ w: r?.width ?? 0, h: r?.height ?? 0 });
      };
      for (const [e, p] of steps as [string, unknown][]) (window as any).__emit(e, p);
      const t0 = performance.now();
      await new Promise<void>((done) => {
        const tick = () => (read(), performance.now() - t0 < (ms as number) ? requestAnimationFrame(tick) : done());
        requestAnimationFrame(tick);
      });
      return out;
    },
    [steps, ms] as const,
  );
