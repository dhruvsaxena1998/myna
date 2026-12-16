import { expect, test, type Page } from "./coverage";
import { fakeTauri, MODELS } from "./tauri";

const BASE = "Fix punctuation, capitals and grammar slips.";
const SHIPPED: Record<string, string> = { default: BASE, code: BASE + " Keep code names.", message: BASE + " Keep it casual.", email: BASE + " Use full sentences." };
const style = (id: string, name: string, apps: string[], text = SHIPPED[id] ?? BASE, extra = {}) => ({ id, name, apps, text, shipped: SHIPPED[id] ?? null, newer: false, ...extra });
const STYLES = [style("default", "Default", []), style("code", "Code", ["Xcode", "Cursor"]), style("message", "Message", ["Slack"], "Keep it casual and short.", { newer: true }), style("email", "Email", ["Mail"])];

// `voice_set` answers like the backend: a key another action has is refused naming it (the fake's Recording shortcut
// is Ctrl+Alt+KeyM), and Ctrl+Alt+KeyK fails like a save that couldn't be written.
// `__globe` stands for the 🌐 key's setting being Do Nothing.
// `models`: the body of `models_list`, as a function's source; the one installed model by default.
async function open(page: Page, key = "Alt+Space", globe = false, extra: { clean?: string | null; key2?: string; ai?: object; at?: string; on?: boolean; voice?: object; models?: string } = {}) {
  await page.addInitScript((g) => ((window as any).__globe = g), globe);
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: ${extra.models ?? `() => ${MODELS}`},
    voice_get: () => ({ on: ${extra.on ?? true}, key: "${key}", ${extra.key2 ? `key2: "${extra.key2}", ` : ""}clean: ${JSON.stringify(extra.clean ?? null)}, mode: "hold", paste: "clipboard", ...${JSON.stringify(extra.voice ?? {})} }),
    cleanup_get: () => ({ styles: window.__styles ??= ${JSON.stringify(STYLES)}, apps: ["Cursor", "Mail", "Notes", "Slack", "Xcode"] }),
    cleanup_spell: () => "Postgres, Myna",
    cleanup_set: ({ styles }) => {
      if (styles.some((s) => s.text === "boom")) throw "Couldn't save the cleanup styles: disk full";
      return window.__styles = styles.map((s) => { const sh = ${JSON.stringify(SHIPPED)}[s.id] ?? null; return { ...s, text: s.text.trim() || sh || ${JSON.stringify(SHIPPED.default)}, shipped: sh, newer: !!window.__newer?.[s.id] && s.text !== sh }; });
    },
    ai_get: () => (${JSON.stringify(extra.ai ?? { providers: [], main: null, fast: null })}),
    globe_ok: () => window.__globe, globe_open: () => {},
    voice_set: ({ voice }) => {
      const say = { "Alt+Space": "Option Space", PageDown: "Page Down", "Ctrl+Shift+KeyC": "Control Shift C", "Ctrl+Alt+KeyM": "Control Option M" };
      const keys = [["Dictate", voice.key], ["Dictate", voice.key2], ["Dictate with cleanup", voice.clean], ["Dictate with cleanup", voice.clean2]].filter(([, k]) => k);
      const twice = keys.find(([, k], i) => keys.slice(0, i).some(([, o]) => o === k));
      if (twice) throw say[twice[1]] + " is already the " + keys.find(([, k]) => k === twice[1])[0] + " shortcut. Pick another key.";
      if (keys.some(([, k]) => k === "Ctrl+Alt+KeyM")) throw say["Ctrl+Alt+KeyM"] + " is already the Recording shortcut. Pick another key.";
      if (voice.key === "Ctrl+Alt+KeyK") throw "Couldn't save voice typing's settings: disk full";
    },
    voice_pause: () => {},
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: extra.at ?? "Listen" }).click();
}
const dictateKey = (page: Page) => page.getByRole("button", { name: /^Dictate shortcut: / });
const calls = (page: Page, cmd: string) => page.evaluate((c) => (window as any).__calls.filter((x: any) => x[0] === c).map((x: any) => x[1]), cmd);

test("shows the shortcut", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("button", { name: "Dictate shortcut: Option Space" })).toHaveText("⌥Space");
});

test("the recorder shows the keycaps; clicking it records a new shortcut and saves it; the old one is paused meanwhile", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await expect(dictateKey(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeFocused();
  await expect(page.getByText("Press the key or keys you want to use. Esc cancels.")).toBeVisible();
  await page.keyboard.down("Control");
  await page.keyboard.down("Shift");
  await page.keyboard.press("KeyD");
  await page.keyboard.up("Shift");
  await page.keyboard.up("Control");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Control Shift D" })).toHaveText("⌃⇧D");
  expect(await calls(page, "voice_pause")).toEqual([{ paused: true }]);
  expect(await calls(page, "voice_set")).toEqual([{ voice: { on: true, key: "Ctrl+Shift+KeyD", clean: null, mode: "hold", paste: "clipboard" } }]);
});
test("Esc cancels and gives the old shortcut back", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Option Space" })).toBeVisible();
  await expect(dictateKey(page)).toBeFocused();
  expect(await calls(page, "voice_pause")).toEqual([{ paused: true }, { paused: false }]);
  expect(await calls(page, "voice_set")).toEqual([]);
});

test("a key that types on its own is refused, and recording goes on", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.press("KeyD");
  await expect(page.getByText("Add ⌘, ⌥ or ⌃, so the key still types normally.")).toBeVisible();
  await page.keyboard.press("F5");
  await expect(page.getByRole("button", { name: "Dictate shortcut: F5" })).toBeVisible();
  await expect(page.getByText("Add ⌘")).toBeHidden();
});

test("a save that fails says so and keeps the old one", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.press("Control+Alt+KeyK");
  await expect(page.getByText("Couldn't save voice typing's settings: disk full")).toBeVisible();
  await expect(page.getByRole("button", { name: "Dictate shortcut: Option Space" })).toBeVisible();
});

test("turning voice typing off leaves only the Use voice typing row; on brings the rest back", async ({ page }) => {
  await open(page);
  const sw = page.getByRole("switch", { name: "Use voice typing" });
  await expect(page.getByRole("listitem").filter({ hasText: "Microphone" })).toContainText("Allowed");
  await sw.click();
  await expect(sw).not.toBeChecked();
  for (const h of ["Shortcuts", "Pill"]) await expect(page.getByRole("heading", { name: h })).toBeHidden();
  await expect(page.getByText("Microphone", { exact: true })).toBeHidden();
  await expect(page.locator(".page .row")).toHaveCount(1);
  await sw.click();
  await expect(page.getByRole("heading", { name: "Shortcuts" })).toBeVisible();
  await expect(page.getByText("Microphone", { exact: true })).toBeVisible();
  expect((await calls(page, "voice_set")).map((c: any) => c.voice.on)).toEqual([false, true]);
});

test("a failed switch-on keeps the error line under the one row", async ({ page }) => {
  await open(page, "Ctrl+Alt+KeyK", false, { on: false }); // voice_set refuses this key
  const sw = page.getByRole("switch", { name: "Use voice typing" });
  await sw.click();
  await expect(page.getByText("Couldn't save voice typing's settings: disk full")).toBeVisible();
  await expect(sw).not.toBeChecked();
  await expect(page.locator(".page .row")).toHaveCount(1);
});

test("fn can be picked while recording; the browser never sees it, so the backend says so", async ({ page }) => {
  await open(page);
  await page.evaluate(() => (window as any).__emit("voice-fn", false)); // not recording: ignored
  await expect(page.getByRole("button", { name: "Dictate shortcut: Option Space" })).toBeVisible();
  await dictateKey(page).click();
  await page.evaluate(() => { (window as any).__emit("voice-fn", true); (window as any).__emit("voice-fn", false); });
  await expect(page.getByRole("button", { name: "Dictate shortcut: fn" })).toHaveText("fn");
  await expect(dictateKey(page)).toBeFocused();
  expect(await calls(page, "voice_set")).toEqual([{ voice: { on: true, key: "Fn", clean: null, mode: "hold", paste: "clipboard" } }]);
});

test("with fn, the 🌐 key row shows the steps until the key is set to Do Nothing", async ({ page }) => {
  await open(page, "Fn");
  const row = page.getByRole("listitem").filter({ hasText: "Set fn to Do Nothing" });
  await expect(row).toContainText("In Keyboard settings, set Press 🌐 key to Do Nothing.");
  await expect(row.locator("kbd")).toHaveText("fn");
  await row.getByRole("button", { name: "Open Keyboard Settings" }).click();
  expect(await calls(page, "globe_open")).toHaveLength(1);
  // Changed in System Settings, then back to Myna.
  await page.evaluate(() => { (window as any).__globe = true; (window as any).__emit("tauri://focus", null); });
  await expect(row).toBeHidden();
});

test("the 🌐 key row is only for fn", async ({ page }) => {
  await open(page);
  await expect(page.getByText("Do Nothing")).toBeHidden();
});

test("Insert method: Paste by default, Type saves and changes the help", async ({ page }) => {
  await open(page, "Alt+Space", false, { at: "Write" });
  await expect(page.getByRole("radio", { name: "Paste" })).toBeChecked();
  await expect(page.getByText("Fastest. Myna puts back whatever you had copied.")).toBeVisible();
  await page.getByRole("radio", { name: "Type" }).check();
  await expect(page.getByText("Types each letter. Slower, but works where pasting is blocked.")).toBeVisible();
  expect(await calls(page, "voice_set")).toEqual([{ voice: { on: true, key: "Alt+Space", clean: null, mode: "hold", paste: "type" } }]);
});

test("only the page scrolls, never the whole window", async ({ page }) => {
  await page.setViewportSize({ width: 880, height: 420 });
  await open(page);
  await expect(page.getByRole("heading", { name: "Pill" })).toBeAttached();
  const doc = await page.evaluate(() => [document.documentElement.scrollHeight, innerHeight]);
  expect(doc[0]).toBeLessThanOrEqual(doc[1]);
});

const OLLAMA = { id: 1, kind: "openai", name: "Ollama on this Mac", url: "http://localhost:11434/v1", has_key: false, off_device: false };
const OR = { id: 2, kind: "openrouter", name: "OpenRouter", url: "https://openrouter.ai/api/v1", has_key: true, off_device: true };
const fastOn = (p: typeof OLLAMA, model: string) => ({ providers: [p], main: null, fast: { provider: p.id, model, gone: false } });
const cleanRow = (page: Page) => page.getByRole("listitem").filter({ hasText: "Dictate with cleanup" });

test("Shortcuts: Dictate, Dictate with cleanup, and no Activation (Q45)", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("heading", { name: "Shortcuts" })).toBeVisible();
  await expect(page.getByText("Adds what you said. Works in any app.")).toBeVisible();
  await expect(page.getByText("Activation")).toHaveCount(0);
  await expect(page.getByRole("radio", { name: "Tap" })).toHaveCount(0);
});

test("cleanup without a Fast model: needs a Fast model, and Set up opens AI providers", async ({ page }) => {
  await open(page);
  const row = cleanRow(page);
  await expect(row).toContainText("Needs a Fast model.");
  await expect(row.getByRole("button", { name: /^Set the / })).toHaveCount(0); // no recorder yet
  await row.getByRole("button", { name: "Set up" }).click();
  await expect(page.getByRole("heading", { name: "AI providers", exact: true, level: 1 })).toBeVisible();
});

test("a Fast model that's gone counts as none", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: { providers: [OLLAMA], main: null, fast: { provider: 1, model: "qwen2.5:7b", gone: true } } });
  await expect(cleanRow(page)).toContainText("Needs a Fast model.");
});

test("cleanup with a Fast model: a one-line description, and it starts unassigned", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b") });
  const row = cleanRow(page);
  await expect(row).toContainText("Fixes punctuation, grammar slips and self-corrections.");
  await expect(row).not.toContainText("Needs a Fast model");
  await expect(row.getByRole("button", { name: "Set the Dictate with cleanup shortcut" })).toHaveText("Set key");
  await expect(row.getByRole("button", { name: "Remove" })).toHaveCount(0);
});

test("Set records the cleanup shortcut and saves it beside Dictate's; the recorder and Remove follow", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b") });
  const row = cleanRow(page);
  await row.getByRole("button", { name: "Set the Dictate with cleanup shortcut" }).click();
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeFocused();
  await page.keyboard.press("Control+Shift+KeyC");
  await expect(page.getByRole("button", { name: "Dictate with cleanup shortcut: Control Shift C" })).toHaveText("⌃⇧C");
  expect(await calls(page, "voice_set")).toEqual([{ voice: { on: true, key: "Alt+Space", clean: "Ctrl+Shift+KeyC", mode: "hold", paste: "clipboard" } }]);
  await expect(row.getByRole("button", { name: "Dictate with cleanup shortcut: Control Shift C" })).toBeVisible();
  await row.getByRole("button", { name: "Remove the Dictate with cleanup shortcut" }).click();
  await expect(row.getByRole("button", { name: "Set the Dictate with cleanup shortcut" })).toHaveText("Set key");
  expect((await calls(page, "voice_set")).at(-1)).toEqual({ voice: { on: true, key: "Alt+Space", clean: null, mode: "hold", paste: "clipboard" } });
});

test("Add another key gives each shortcut a second key; one key can't serve twice; the one × removes the last key", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b"), clean: "Ctrl+Shift+KeyC" });
  const add = page.getByRole("button", { name: "Add another key" });
  await expect(add).toHaveCount(2); // one per shortcut
  await add.first().click();
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeFocused();
  await page.keyboard.press("PageDown");
  await expect(page.getByRole("button", { name: "second Dictate shortcut: Page Down" })).toBeVisible();
  expect((await calls(page, "voice_set")).at(-1)).toEqual({ voice: { on: true, key: "Alt+Space", clean: "Ctrl+Shift+KeyC", key2: "PageDown", mode: "hold", paste: "clipboard" } });
  // Dictate's second key can't also be cleanup's.
  await page.getByRole("button", { name: "Add another key" }).click();
  await page.keyboard.press("PageDown");
  await expect(page.getByText("Page Down is already the Dictate shortcut. Pick another key.")).toBeVisible();
  await page.getByRole("button", { name: "Add another key" }).click();
  await page.keyboard.press("End");
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { clean: "Ctrl+Shift+KeyC", clean2: "End" } });
  await expect(page.getByRole("button", { name: "Remove the Dictate with cleanup shortcut" })).toHaveCount(0); // one × per row
  await page.getByRole("button", { name: "Remove the second Dictate with cleanup shortcut" }).click();
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { key2: "PageDown", clean: "Ctrl+Shift+KeyC", clean2: null } });
  await page.getByRole("button", { name: "Remove the Dictate with cleanup shortcut" }).click();
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { key2: "PageDown", clean: null } });
  await page.getByRole("button", { name: "Remove the second Dictate shortcut" }).click();
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { key2: null } });
  await expect(add).toHaveCount(2);
});

test("a key Meeting notes already uses is refused, naming it", async ({ page }) => {
  await open(page); // the fake's Recording shortcut is Ctrl+Alt+KeyM
  await dictateKey(page).click();
  await page.keyboard.press("Control+Alt+KeyM");
  await expect(page.getByText("Control Option M is already the Recording shortcut. Pick another key.")).toBeVisible();
  await expect(dictateKey(page)).toHaveText("⌥Space");
  await expect(dictateKey(page)).toBeFocused();
});

test("a key already used by the other shortcut is refused with the reason", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b") });
  await cleanRow(page).getByRole("button", { name: "Set the Dictate with cleanup shortcut" }).click();
  await page.keyboard.press("Alt+Space");
  await expect(page.getByText("Option Space is already the Dictate shortcut. Pick another key.")).toBeVisible();
  await expect(cleanRow(page).getByRole("button", { name: "Set the Dictate with cleanup shortcut" })).toBeFocused(); // the old (no) key stays
  // And the other way round.
  await dictateKey(page).click();
  await page.keyboard.press("Control+Shift+KeyC");
  await cleanRow(page).getByRole("button", { name: "Set the Dictate with cleanup shortcut" }).click();
  await page.keyboard.press("Control+Shift+KeyC");
  await expect(page.getByText("Control Shift C is already the Dictate shortcut. Pick another key.")).toBeVisible();
});

test("a Fast model set on AI provider shows on Listen without reloading", async ({ page }) => {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => ${MODELS}, voice_get: () => ({ on: true, key: "Alt+Space", clean: null, mode: "hold", paste: "clipboard" }),
    ai_get: () => (window.__ai ??= ${JSON.stringify({ providers: [OLLAMA], main: null, fast: null })}), globe_ok: () => true,
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "AI providers" }).click();
  await page.evaluate(() => ((window as any).__ai.fast = { provider: 1, model: "qwen2.5:7b", gone: false })); // what picking it there saves
  await page.getByRole("option", { name: "Listen" }).click();
  await expect(cleanRow(page)).not.toContainText("Needs a Fast model");
  await expect(cleanRow(page).getByRole("button", { name: "Set the Dictate with cleanup shortcut" })).toBeVisible();
});

// Cleanup styles: only once there's a Fast model to run them. `window.__newer` marks which edited styles have a newer shipped text.
const withFast = (page: Page) => open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b"), at: "Write" });
const stylesRow = (page: Page) => page.getByRole("listitem").filter({ hasText: "Cleanup styles" });
const toStyles = async (page: Page) => { await stylesRow(page).click(); await expect(page.getByRole("heading", { name: "Cleanup styles", level: 1 })).toBeVisible(); };
const styleRow = (page: Page, name: string) => page.getByRole("listitem").filter({ has: page.getByText(name, { exact: true }) }).filter({ has: page.getByRole("button", { name: /^Edit / }) });
const edit = async (page: Page, name: string) => { await toStyles(page); await styleRow(page, name).click(); await expect(page.getByRole("heading", { name, level: 1 })).toBeVisible(); };
const box = (page: Page) => page.getByRole("textbox", { name: "Instructions" });

test("the Cleanup model row names the model and provider and offers Change; a gone model counts as none", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b"), at: "Write" });
  const row = page.getByRole("listitem").filter({ hasText: "Cleanup model (Fast)" });
  await expect(row.locator(".mono")).toHaveText("qwen2.5:7b");
  await expect(row).toContainText("qwen2.5:7b · Ollama on this Mac");
  await row.getByRole("button", { name: "Change" }).click();
  await expect(page.getByRole("heading", { name: "AI providers", exact: true, level: 1 })).toBeVisible();
});

test("a Fast model on an off-device provider shows the caution pill", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OR as any, "vendor/model"), at: "Write" });
  const row = page.getByRole("listitem").filter({ hasText: "Cleanup model (Fast)" });
  await expect(row.getByRole("img", { name: "Sends text off this Mac" })).toBeVisible();
  await expect(row.locator(".pill:not(.caution)")).toHaveCount(0);
});

test("a Fast model on a local provider shows the neutral Stays on this Mac pill", async ({ page }) => {
  await withFast(page);
  const row = page.getByRole("listitem").filter({ hasText: "Cleanup model (Fast)" });
  await expect(row.getByRole("img", { name: "Stays on this Mac" })).toBeVisible();
  await expect(row.locator(".pill.caution")).toHaveCount(0);
});

test("a Fast model set on AI providers shows on Write without reloading", async ({ page }) => {
  await fakeTauri(page, `{
    storage_status: () => "/tmp/Myna", models_list: () => ${MODELS}, voice_get: () => ({ on: true, key: "Alt+Space", clean: null, mode: "hold", paste: "clipboard" }),
    ai_get: () => (window.__ai ??= ${JSON.stringify({ providers: [OLLAMA], main: null, fast: null })}), globe_ok: () => true,
  }`);
  await page.goto("/settings");
  await page.getByRole("option", { name: "Write" }).click();
  const row = page.getByRole("listitem").filter({ hasText: "Cleanup model (Fast)" });
  await expect(row).toContainText("Dictate with cleanup needs a Fast model on AI providers.");
  await row.getByRole("button", { name: "Set up" }).click();
  await expect(page.getByRole("heading", { name: "AI providers", exact: true, level: 1 })).toBeVisible();
  await page.evaluate(() => ((window as any).__ai.fast = { provider: 1, model: "qwen2.5:7b", gone: false })); // what picking it there saves
  await page.getByRole("option", { name: "Write" }).click();
  await expect(row).toContainText("qwen2.5:7b · Ollama on this Mac");
  await expect(row.getByRole("button", { name: "Change" })).toBeVisible();
});

test("a Fast model that's gone counts as none on Write too", async ({ page }) => {
  await open(page, "Alt+Space", false, { at: "Write", ai: { providers: [OLLAMA], main: null, fast: { provider: 1, model: "qwen2.5:7b", gone: true } } });
  await expect(page.getByText("Dictate with cleanup needs a Fast model on AI providers.")).toBeVisible();
  await expect(stylesRow(page)).toContainText("Available once a Fast model is set.");
});

test("Cleanup styles wait for a Fast model: a dimmed chevron, and the row opens nothing", async ({ page }) => {
  await open(page, "Alt+Space", false, { at: "Write" });
  await expect(page.getByRole("heading", { name: "Text insertion" })).toBeVisible();
  await expect(stylesRow(page)).toContainText("Available once a Fast model is set.");
  await expect(stylesRow(page).getByRole("button")).toHaveCount(0);
  await stylesRow(page).click();
  await expect(page.getByRole("heading", { name: "Write", level: 1 })).toBeVisible();
});

test("the Write row lists the styles with their count and a Newer default pill", async ({ page }) => {
  await withFast(page);
  await expect(stylesRow(page)).toContainText("Default, Code, Message, Email");
  await expect(stylesRow(page).locator(".count")).toHaveText("4");
  await expect(stylesRow(page).locator(".pill.status")).toHaveCount(1); // Message
});

test("Cleanup styles list the four shipped ones with their apps, and mark a newer default", async ({ page }) => {
  await withFast(page);
  await toStyles(page);
  await expect(page.getByText("Dictate with cleanup picks a style by the app you’re in. Only Myna sees the app; its name is never sent.")).toBeVisible();
  await expect(styleRow(page, "Default")).toContainText("Every app that doesn’t have its own style.");
  await expect(styleRow(page, "Code")).toContainText("Xcode, Cursor");
  await expect(styleRow(page, "Message")).toContainText("Slack");
  await expect(styleRow(page, "Message")).toContainText("Newer default");
  await expect(styleRow(page, "Email")).not.toContainText("Newer default");
});

test("Default's Name is disabled, it says which apps it covers and shows what Myna adds, and Reset waits for an edit", async ({ page }) => {
  await withFast(page);
  await edit(page, "Default");
  await expect(page.getByRole("textbox", { name: "Name" })).toBeDisabled();
  await expect(page.getByText("Every app that doesn’t have its own style.")).toBeVisible();
  await expect(page.getByText("What the Fast model is told before it sees your words. Myna always adds: “Spell these exactly as written: Postgres, Myna.”")).toBeVisible();
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeDisabled();
});

test("the Name and Apps rows are 60px, and only Instructions reserves a help line", async ({ page }) => {
  await withFast(page);
  await edit(page, "Email");
  const h = async (label: string) => Math.round((await page.getByRole("listitem").filter({ has: page.getByText(label, { exact: true }) }).last().boundingBox())!.height);
  expect(await h("Name")).toBe(60);
  expect(await h("Apps")).toBe(60);
  expect(await h("Instructions")).toBeGreaterThan(60);
  await page.getByRole("button", { name: "Back" }).click();
  await page.getByRole("button", { name: "Back" }).click();
  await edit(page, "Default"); // the same on Default
  expect(await h("Name")).toBe(60);
  expect(await h("Apps")).toBe(60);
});

test("editing a style's instructions saves on leaving the box, and Reset puts the shipped text back", async ({ page }) => {
  await withFast(page);
  await edit(page, "Email");
  await expect(box(page)).toHaveValue(SHIPPED.email);
  await box(page).fill("Make it formal.");
  expect(await calls(page, "cleanup_set")).toEqual([]); // not on every key
  await box(page).blur();
  expect((await calls(page, "cleanup_set")).at(-1).styles.find((x: any) => x.id === "email")).toMatchObject({ text: "Make it formal." });
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeEnabled();
  await page.getByRole("button", { name: "Reset to default" }).click();
  await expect(box(page)).toHaveValue(SHIPPED.email);
  await expect(page.getByRole("button", { name: "Reset to default" })).toBeDisabled();
});

test("an emptied box goes back to the shipped text", async ({ page }) => {
  await withFast(page);
  await edit(page, "Code");
  await box(page).fill("  ");
  await box(page).blur();
  await expect(box(page)).toHaveValue(SHIPPED.code);
});

test("a newer default keeps the edit until Use the new default", async ({ page }) => {
  await withFast(page);
  await page.evaluate(() => ((window as any).__newer = { message: true }));
  await edit(page, "Message");
  await expect(box(page)).toHaveValue("Keep it casual and short.");
  const row = page.getByRole("listitem").filter({ hasText: "A newer default is available" });
  await expect(row).toContainText("Your edit is kept until you choose.");
  await row.getByRole("button", { name: "Use the new default" }).click();
  await expect(box(page)).toHaveValue(SHIPPED.message);
  await expect(page.getByText("A newer default is available")).toHaveCount(0);
  await page.getByRole("button", { name: "Back" }).click();
  await expect(styleRow(page, "Message")).not.toContainText("Newer default");
  await page.getByRole("button", { name: "Back" }).click();
  await expect(stylesRow(page).locator(".pill.status")).toHaveCount(0); // Write's row agrees
});

test("adding an app moves it from the style that had it; removing one leaves it for Default", async ({ page }) => {
  await withFast(page);
  await edit(page, "Code");
  const add = page.getByRole("combobox", { name: "Add an app to Code" });
  await expect(add.getByRole("option", { name: "Slack (now Message)" })).toHaveCount(1);
  await add.selectOption("Slack");
  await expect(page.getByRole("button", { name: "Remove Slack from Code" })).toBeVisible();
  await page.getByRole("button", { name: "Remove Xcode from Code" }).click();
  await expect(page.getByRole("button", { name: "Remove Xcode from Code" })).toHaveCount(0);
  await expect(add).toBeFocused();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(styleRow(page, "Code")).toContainText("Cursor, Slack");
  await expect(styleRow(page, "Message")).toContainText("No apps yet"); // Slack moved out
});

test("Add style opens its editor with Default's text; the title follows a rename; shipped styles can't be deleted", async ({ page }) => {
  await withFast(page);
  await toStyles(page);
  await page.getByRole("button", { name: "Add style" }).click();
  await expect(page.getByRole("heading", { name: "New style", level: 1 })).toBeVisible();
  const name = page.getByRole("textbox", { name: "Name" });
  await expect(name).toBeFocused();
  await expect(box(page)).toHaveValue(BASE);
  await name.fill("Notes style");
  await name.blur();
  await expect(page.getByRole("heading", { name: "Notes style", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(styleRow(page, "Notes style")).toBeVisible();
  await styleRow(page, "Code").click();
  await expect(page.getByRole("button", { name: "Delete style" })).toHaveCount(0);
});

test("Delete style removes it, lands on the list, and drops its editor from the history", async ({ page }) => {
  await withFast(page);
  await toStyles(page);
  await page.getByRole("button", { name: "Add style" }).click();
  await expect(page.getByRole("heading", { name: "New style", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Delete style" }).click();
  await expect(page.getByRole("heading", { name: "Cleanup styles", level: 1 })).toBeVisible();
  await expect(page.getByText("New style", { exact: true })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Add style" })).toBeFocused();
  await expect(page.getByRole("button", { name: "Forward" })).toBeDisabled(); // ‹ › never lands on the deleted editor
  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("heading", { name: "Write", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(page.getByRole("heading", { name: "Cleanup styles", level: 1 })).toBeVisible();
  await expect(page.getByRole("button", { name: "Forward" })).toBeDisabled();
});

test("a deleted style's editor leaves the history even with pages visited after it", async ({ page }) => {
  await withFast(page);
  await toStyles(page);
  await page.getByRole("button", { name: "Add style" }).click();
  await page.getByRole("option", { name: "Listen" }).click(); // history: Write, styles, editor, Listen
  await page.getByRole("button", { name: "Back" }).click(); // the editor again
  await page.getByRole("button", { name: "Delete style" }).click();
  await expect(page.getByRole("heading", { name: "Cleanup styles", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(page.getByRole("heading", { name: "Listen", level: 1 })).toBeVisible(); // not the deleted editor
  await page.getByRole("button", { name: "Back" }).click();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("heading", { name: "Write", level: 1 })).toBeVisible();
});

test("Delete style keeps its red on hover", async ({ page }) => {
  await withFast(page);
  await toStyles(page);
  await page.getByRole("button", { name: "Add style" }).click();
  const del = page.getByRole("button", { name: "Delete style" });
  const red = () => del.evaluate((e) => getComputedStyle(e).backgroundColor);
  await page.mouse.move(700, 10); // Delete appears under the cursor Add style was clicked with
  await page.waitForTimeout(250);
  const rest = await red();
  await del.hover();
  await page.waitForTimeout(250); // the colour eases in
  const hover = await red();
  const [r, g, b] = hover.match(/[\d.]+/g)!.map(Number);
  expect(r).toBeGreaterThan(g * 2); // still red, only a little lighter
  expect(r).toBeGreaterThan(b * 2);
  expect(hover).not.toBe(rest);
});

test("a failed save says why and shows what was kept", async ({ page }) => {
  await withFast(page);
  await edit(page, "Email");
  await box(page).fill("boom");
  await box(page).blur();
  await expect(page.getByText("Couldn't save the cleanup styles: disk full")).toBeVisible();
  await expect(box(page)).toHaveValue(SHIPPED.email);
});

test("Sounds is on unless switched off, and saves with the other voice settings", async ({ page }) => {
  await open(page);
  const sounds = page.getByRole("switch", { name: "Start and stop sounds" });
  await expect(sounds).toBeChecked();
  await sounds.click();
  await expect(sounds).not.toBeChecked();
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { key: "Alt+Space", sounds: false } });
});

test("Write's empty state while voice typing is off sends you to Listen; Understand says why", async ({ page }) => {
  await open(page, "Alt+Space", false, { on: false, at: "Write" });
  await expect(page.getByText("Voice typing is off", { exact: true })).toBeVisible();
  await expect(page.getByText("Turn it on in Listen to choose how your words are added.")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Text insertion" })).toHaveCount(0);
  await page.getByRole("option", { name: "Understand" }).click();
  await expect(page.getByText("Voice typing is off. Turn it on in Listen. Meeting notes use their own model.")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Speech-to-text" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Your words" })).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Suggested fixes" })).toHaveCount(0);
  await page.getByRole("option", { name: "Write" }).click();
  await page.getByRole("button", { name: "Go to Listen" }).click();
  await expect(page.getByRole("heading", { name: "Listen", level: 1 })).toBeVisible();
  await expect(page.getByRole("switch", { name: "Use voice typing" })).not.toBeChecked();
});

test("Understand and Write show their rows while voice typing is on", async ({ page }) => {
  await open(page, "Alt+Space", false, { at: "Understand" });
  await expect(page.getByRole("heading", { name: "Your words" })).toBeVisible();
  await expect(page.getByText("Voice typing is off")).toHaveCount(0);
});

test("the recorders' right edges line up across Dictate and Dictate with cleanup", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b") });
  const right = async (loc: import("@playwright/test").Locator) => { const b = (await loc.boundingBox())!; return Math.round(b.x + b.width); };
  const rows = [page.getByRole("listitem").filter({ hasText: "Adds what you said" }), cleanRow(page)];
  const plus = rows.map((r) => r.getByRole("button", { name: "Add another key" }));
  const keys = rows.map((r) => r.getByRole("button", { name: /^(Dictate|Set the)/ }));
  expect(await right(plus[0])).toBe(await right(plus[1]));
  expect(await right(keys[0])).toBe(await right(keys[1]));
  // Recording doesn't move the edge.
  const edge = await right(keys[0]);
  await keys[0].click();
  expect(await right(page.getByRole("button", { name: "Press keys…" }))).toBe(edge);
  await page.keyboard.press("Escape");
  expect(await right(keys[0])).toBe(edge);
});

test("Set up and the other end buttons share the shortcut buttons' right edge", async ({ page }) => {
  await open(page, "Fn");
  const right = async (loc: import("@playwright/test").Locator) => { const b = (await loc.boundingBox())!; return Math.round(b.x + b.width); };
  const edge = await right(page.getByRole("listitem").filter({ hasText: "Adds what you said" }).locator(".end")); // the × column
  expect(await right(page.getByRole("button", { name: "Set up" }))).toBe(edge);
  expect(await right(page.getByRole("button", { name: "Open Keyboard Settings" }))).toBe(edge);
});

// Holds `down` in order, then lets go of `up` in order (all of `down`, reversed, by default).
async function hold(page: Page, down: string[], up = [...down].reverse()) {
  for (const k of down) await page.keyboard.down(k);
  for (const k of up) await page.keyboard.up(k);
}
const picked = async (page: Page) => (await calls(page, "voice_set")).map((c: any) => c.voice);

for (const [k, key, cap, word] of [["Control", "Ctrl", "⌃", "Control"], ["Alt", "Alt", "⌥", "Option"], ["Shift", "Shift", "⇧", "Shift"], ["Meta", "Super", "⌘", "Command"]]) {
  test(`AC50: ${k} pressed and let go is saved alone, with the side pressed and shown (Q43, Q49)`, async ({ page }) => {
    await open(page);
    for (const side of ["Left", "Right"]) {
      await dictateKey(page).click();
      await page.keyboard.press(`${k}${side}`);
      await expect(dictateKey(page)).toHaveText(cap + side[0]); // the keycap and its small L or R
      await expect(dictateKey(page)).toHaveAttribute("title", `${side} ${word}`);
    }
    expect((await picked(page)).map((v: any) => v.key)).toEqual([`L${key}`, `R${key}`]);
  });
}

test("AC91: the Listen header shows right ⌥ with its R, drawn by the same keycap as the button (Q51)", async ({ page }) => {
  await open(page, "RAlt");
  const nav = page.getByRole("navigation", { name: "Where your voice goes" });
  const header = nav.locator(".keys");
  await expect(header.locator("kbd")).toHaveText(["⌥R"]);
  const snap = await nav.ariaSnapshot();
  expect(snap).toContain("Hold Right Option"); // C610: the name inline, as text, not an image
  expect(snap).not.toContain("- img");
  await expect(dictateKey(page)).toHaveText("⌥R");
  // One component: the header's keycap and the button's have the same markup.
  const html = (l: import("@playwright/test").Locator) => l.locator("kbd").first().evaluate((k) => k.innerHTML.replace(/ class="[^"]*"/g, ""));
  expect(await html(header)).toBe(await html(dictateKey(page)));
});

test("AC51: Hyper is saved as LCtrl+LAlt+LSuper+LShift, in whatever order the keys go down", async ({ page }) => {
  await open(page);
  for (const order of [["Control", "Alt", "Meta", "Shift"], ["Shift", "Meta", "Alt", "Control"]]) {
    await dictateKey(page).click();
    await hold(page, order);
    await expect(page.getByRole("button", { name: "Dictate shortcut: Left Control Left Option Left Command Left Shift" })).toHaveText("⌃L⌥L⌘L⇧L");
  }
  expect((await picked(page)).map((v: any) => v.key)).toEqual(["LCtrl+LAlt+LSuper+LShift", "LCtrl+LAlt+LSuper+LShift"]);
});

test("AC52: every modifier held since the recorder opened is saved, once all are let go", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.down("Control");
  await page.keyboard.down("Alt");
  await page.keyboard.up("Control");
  await page.keyboard.down("Shift");
  await page.keyboard.up("Shift");
  expect(await picked(page)).toEqual([]);
  await page.keyboard.up("Alt");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Left Control Left Option Left Shift" })).toBeVisible();
  expect((await picked(page)).map((v: any) => v.key)).toEqual(["LCtrl+LAlt+LShift"]);
  // Both sides of one modifier: the first pressed is kept.
  await dictateKey(page).click();
  await hold(page, ["AltLeft", "AltRight"]);
  expect((await picked(page)).at(-1).key).toBe("LAlt");
});

test("AC53: modifiers and a key are saved at the key press, letting go saves nothing more, and a typing key alone is refused", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.down("Control");
  await page.keyboard.down("Alt");
  await page.keyboard.press("KeyD");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Control Option D" })).toHaveText("⌃⌥D");
  await page.keyboard.up("Alt");
  await page.keyboard.up("Control");
  expect((await picked(page)).map((v: any) => v.key)).toEqual(["Ctrl+Alt+KeyD"]);
  await dictateKey(page).click();
  await page.keyboard.press("KeyD");
  await expect(page.getByText("Add ⌘, ⌥ or ⌃, so the key still types normally.")).toBeVisible();
});

test("AC54: Esc while modifiers are held cancels, and letting go after saves nothing", async ({ page }) => {
  await open(page);
  await dictateKey(page).click();
  await page.keyboard.down("Control");
  await page.keyboard.down("Alt");
  await page.keyboard.press("Escape");
  await page.keyboard.up("Alt");
  await page.keyboard.up("Control");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Option Space" })).toBeVisible();
  expect(await picked(page)).toEqual([]);
});

test("AC55: fn from the backend joins the modifiers held, alone or with a key", async ({ page }) => {
  await open(page);
  const fn = (down: boolean) => page.evaluate((d) => (window as any).__emit("voice-fn", d), down);
  await dictateKey(page).click();
  await fn(true);
  await page.keyboard.press("Control");
  expect(await picked(page)).toEqual([]);
  await fn(false);
  await expect(page.getByRole("button", { name: "Dictate shortcut: fn Left Control" })).toHaveText("fn⌃L");
  await dictateKey(page).click();
  await fn(true);
  await fn(false);
  await expect(page.getByRole("button", { name: "Dictate shortcut: fn" })).toHaveText("fn");
  await dictateKey(page).click();
  await fn(true);
  await page.keyboard.press("Alt+KeyD");
  await expect(page.getByRole("button", { name: "Dictate shortcut: fn Option D" })).toBeVisible();
  expect((await picked(page)).map((v: any) => v.key)).toEqual(["Fn+LCtrl", "Fn", "Fn+Alt+KeyD"]);
});

test("AC56: the second Dictate key and both cleanup keys take a modifier-only key too", async ({ page }) => {
  await open(page, "Alt+Space", false, { ai: fastOn(OLLAMA, "qwen2.5:7b"), clean: "Ctrl+Shift+KeyC" });
  await page.getByRole("button", { name: "Add another key" }).first().click();
  await hold(page, ["Control", "Alt"]);
  await expect(page.getByRole("button", { name: "second Dictate shortcut: Left Control Left Option" })).toBeVisible();
  await cleanRow(page).getByRole("button", { name: "Dictate with cleanup shortcut: Control Shift C" }).click();
  await hold(page, ["Meta"]);
  await expect(page.getByRole("button", { name: "Dictate with cleanup shortcut: Left Command" })).toBeVisible();
  await cleanRow(page).getByRole("button", { name: "Add another key" }).click();
  await hold(page, ["AltRight", "Shift"]);
  await expect(page.getByRole("button", { name: "second Dictate with cleanup shortcut: Right Option Left Shift" })).toBeVisible();
  expect((await picked(page)).at(-1)).toMatchObject({ key2: "LCtrl+LAlt", clean: "LSuper", clean2: "RAlt+LShift" });
});

test("AC58: no side choice shows, and a key stored with no side keeps its keycaps (Q43)", async ({ page }) => {
  for (const key of ["Ctrl+Alt", "LCtrl+RAlt", "Fn", "Alt+Space"]) {
    await open(page, key);
    await expect(page.getByRole("group", { name: /side/ })).toHaveCount(0);
    await expect(page.getByRole("radio", { name: /Either|Left|Right/ })).toHaveCount(0);
  }
  await open(page, "Ctrl+Alt");
  await expect(page.getByRole("button", { name: "Dictate shortcut: Control Option" })).toHaveText("⌃⌥"); // no side, no mark
  await expect(page.getByRole("button", { name: "Dictate shortcut: Control Option" })).toHaveAttribute("title", "Control Option");
  expect(await picked(page)).toEqual([]);
});

test("AC59: a screen reader hears a key by its names, sides and fn included", async ({ page }) => {
  for (const [key, says] of [["Ctrl+Alt+Super+Shift", "Control Option Command Shift"], ["Ctrl+LAlt", "Control Left Option"], ["Fn+Ctrl", "fn Control"]]) {
    await open(page, key);
    await expect(page.getByRole("button", { name: `Dictate shortcut: ${says}` })).toBeVisible();
  }
});

test("double-tap only shows only when a shortcut has a key, and says what it does", async ({ page }) => {
  const only = page.getByRole("switch", { name: "Double-tap only" });
  await open(page, "Alt+Space");
  await expect(page.getByRole("listitem").filter({ has: only })).toContainText("Holding does nothing. Tap twice to start, tap again to stop. For a shortcut with a key, like ⌥ Space.");
  // Modifiers only, alone or together: the switch does nothing there (hotkey.rs `only_on`), so it isn't shown. The lock stays.
  for (const key of ["RAlt", "LCtrl+LAlt+LSuper"]) {
    await open(page, key, false, { voice: { double_tap_only: true } });
    await expect(page.getByRole("switch", { name: "Double-tap to lock" })).toBeVisible();
    await expect(only).toHaveCount(0);
  }
  // One shortcut with a key is enough, also when it is the cleanup one.
  await open(page, "RAlt", false, { clean: "Alt+KeyC" });
  await expect(only).toBeVisible();
});

test("AC62: the lock, double-tap only and the tap time show; turning the lock off saves double-tap only off (Q48, trial 5 C402)", async ({ page }) => {
  await open(page, "Alt+Space", false, { voice: { double_tap_only: true } });
  const lock = page.getByRole("switch", { name: "Double-tap to lock" });
  const only = page.getByRole("switch", { name: "Double-tap only" });
  const tap = page.getByRole("combobox", { name: "Count as a tap under" });
  const row = page.getByRole("listitem").filter({ has: tap });
  await expect(lock).toBeChecked();
  await expect(only).toBeChecked();
  await expect(tap).toHaveValue("200");
  await expect(tap.locator("option")).toHaveText(["0.1 s", "0.2 s", "0.3 s", "0.4 s", "0.5 s"]);
  await expect(row).toContainText("A shorter press is a tap: tap twice to lock.");
  await lock.click();
  expect((await picked(page)).at(-1)).toMatchObject({ double_tap_lock: false, double_tap_only: false });
  await expect(only).toBeDisabled();
  await expect(row).toContainText("A shorter press adds nothing.");
  await expect(row).not.toContainText("tap twice");
});

test("AC81: Input Monitoring has a row under voice typing; while the warning shows, only the warning has a button (Q41)", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: true, audio: "allowed", input: false }));
  await open(page);
  const row = page.getByRole("listitem").filter({ hasText: "Input Monitoring", hasNotText: "is required" });
  await expect(row).toContainText("Switch Myna on in System Settings, then come back."); // trial 2 C163
  await expect(row.getByRole("button")).toHaveCount(0);
  await expect(page.getByRole("button", { name: /Input Monitoring/ })).toHaveCount(1);
  await page.getByRole("button", { name: "Open Input Monitoring Settings" }).click();
  expect(await calls(page, "permission_ask")).toEqual([{ kind: "input" }]);
});

test("Trial 3 C231: in a narrow window the Input Monitoring warning's button sits under its text", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: true, audio: "allowed", input: false }));
  await page.setViewportSize({ width: 640, height: 900 });
  await open(page, "F5");
  const text = (await page.getByText("Input Monitoring is required so Myna can hear your shortcut.").boundingBox())!;
  const button = (await page.getByRole("button", { name: "Open Input Monitoring Settings" }).boundingBox())!;
  expect(button.y).toBeGreaterThanOrEqual(text.y + text.height);
});

test("AC88: while Input Monitoring isn't allowed, Listen warns that Myna can't hear the shortcut, with a button to System Settings (Q38)", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: true, audio: "allowed", input: false }));
  await open(page, "F5");
  const warn = page.getByRole("listitem").filter({ hasText: "Input Monitoring is required so Myna can hear your shortcut." });
  await warn.getByRole("button", { name: "Open Input Monitoring Settings" }).click();
  expect(await calls(page, "permission_ask")).toEqual([{ kind: "input" }]);
});

test("AC81: with Input Monitoring allowed, its row says Allowed and its reason, and no warning shows", async ({ page }) => {
  await open(page);
  const row = page.getByRole("listitem").filter({ hasText: "Input Monitoring", hasNotText: "is required" });
  await expect(row).toContainText("So Myna can hear a shortcut that has a key in it.");
  await expect(row).toContainText("Allowed");
  await expect(page.getByText("Input Monitoring is required so Myna can hear your shortcut.")).toHaveCount(0);
});

test("AC89: Listen shows Accessibility beside Input Monitoring, for the shortcut (Q40)", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: false, audio: "allowed", input: true }));
  await open(page, "Ctrl+Alt");
  const row = page.getByRole("listitem").filter({ hasText: /^Accessibility/ });
  await expect(row).toContainText("Switch Myna on in System Settings, then come back.");
  await expect(row.getByRole("button", { name: "Open System Settings for Accessibility" })).toBeVisible();
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: true, audio: "allowed", input: true }));
  await open(page, "Ctrl+Alt");
  await expect(page.getByRole("listitem").filter({ hasText: /^Accessibility/ })).toContainText("So Myna can hear your shortcut.");
});

test("Trial 2 C151: opening the recorder on a modifier-only key moves no row", async ({ page }) => {
  await open(page, "Ctrl+Alt");
  const lock = page.getByRole("listitem").filter({ hasText: /^Double-tap to lock/ });
  const before = (await lock.boundingBox())!.y;
  await dictateKey(page).click();
  await expect(page.getByRole("button", { name: "Press keys…" })).toBeVisible();
  expect((await lock.boundingBox())!.y).toBe(before);
});

test("AC82: the Settings page with a modifier-only key and Input Monitoring missing", async ({ page }) => {
  await page.addInitScript(() => ((window as any).__perms = { mic: "allowed", ax: true, audio: "allowed", input: false }));
  for (const scheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await open(page, "LCtrl+RAlt");
    await expect(page.getByRole("button", { name: "Dictate shortcut: Left Control Right Option" })).toBeVisible();
    await page.screenshot({ path: `docs/factory/505-modifier-only-shortcuts-for-voice/exhibits/settings-voice-modifier-key-${scheme}.png`, fullPage: true });
  }
});

// AC5 (Q8, Q33, Q45), #579 AC25 (Q24): the switch is on Understand, after Unload after, and shows only for an active voice typing
// model whose `live` is true; for another model, or none, it is not in the page, and `voice_live` is kept. Hidden with voice typing off;
// Listen has no such row.
test("transcribe while you talk is on Understand and hidden for a model that can't use it", async ({ page }) => {
  // MODELS with the active voice typing model's `live` set, or no active model.
  const models = (live: boolean, active: string | null = "p") => {
    const all = JSON.parse(MODELS);
    all[0].active = active;
    for (const m of all[0].models) m.live = live;
    return `() => (${JSON.stringify(all)})`;
  };
  const sw = (p: Page) => p.getByRole("switch", { name: "Transcribe while you talk" });
  const row = (p: Page) => p.getByRole("listitem").filter({ hasText: "Transcribe while you talk" });
  const stt = (p: Page) => p.locator("section", { has: p.getByRole("heading", { name: "Speech-to-text", exact: true }) });

  // A model that can: on when the saved value is missing, the last row of Speech-to-text after Unload after, and a click saves it off.
  await open(page, "Alt+Space", false, { models: models(true), at: "Understand" });
  await expect(sw(page)).toBeEnabled();
  await expect(sw(page)).toBeChecked();
  await expect(row(page)).toContainText("Transcribes while you talk.");
  const rows = stt(page).getByRole("listitem");
  await expect(rows.last()).toContainText("Transcribe while you talk");
  await expect(rows.nth(-2)).toContainText("Unload model when idle");
  await sw(page).click();
  await expect(sw(page)).not.toBeChecked();
  expect((await calls(page, "voice_set")).at(-1)).toMatchObject({ voice: { key: "Alt+Space", live: false } });

  // Saved on, a model that can.
  const on = await page.context().newPage();
  await open(on, "Alt+Space", false, { models: models(true), voice: { live: true }, at: "Understand" });
  await expect(sw(on)).toBeChecked();
  await expect(sw(on)).toBeEnabled();

  // Hidden: a model that can't, and no active model. Nothing is saved, and the last row is Unload after.
  const cases: [string, string, object][] = [
    ["a model that can't, saved off", models(false), { live: false }],
    ["a model that can't, saved on", models(false), { live: true }],
    ["no active model, nothing saved", models(true, null), {}],
  ];
  for (const [name, list, voice] of cases) {
    const p = await page.context().newPage();
    await open(p, "Alt+Space", false, { models: list, voice, at: "Understand" });
    await expect(p.getByRole("heading", { name: "Speech-to-text", exact: true }), name).toBeVisible();
    await expect(sw(p), name).toHaveCount(0);
    await expect(p.getByText("Not available for this model"), name).toHaveCount(0);
    await expect(stt(p).getByRole("listitem").last(), name).toContainText("Unload model when idle");
    expect(await calls(p, "voice_set"), name).toEqual([]);
  }

  // A model that can, saved off: the switch shows, is enabled and is off.
  const saved = await page.context().newPage();
  await open(saved, "Alt+Space", false, { models: models(true), voice: { live: false }, at: "Understand" });
  await expect(sw(saved)).toBeEnabled();
  await expect(sw(saved)).not.toBeChecked();

  // Voice typing off: Understand still shows its model rows, but not the switch.
  const off = await page.context().newPage();
  await open(off, "Alt+Space", false, { models: models(true), on: false, at: "Understand" });
  await expect(off.getByRole("listitem").filter({ hasText: "Unload model when idle" })).toBeVisible();
  await expect(sw(off)).toHaveCount(0);

  // models_list failing: Understand shows its error state, and no switch.
  const failed = await page.context().newPage();
  await open(failed, "Alt+Space", false, { models: `() => { throw "Couldn't list the models: disk full"; }`, at: "Understand" });
  await expect(failed.getByText("Myna couldn't list its models")).toBeVisible();
  await expect(sw(failed)).toHaveCount(0);

  // Listen has no such row, with a model that can.
  const listen = await page.context().newPage();
  await open(listen, "Alt+Space", false, { models: models(true) });
  await expect(listen.getByRole("heading", { name: "Shortcuts" })).toBeVisible();
  await expect(sw(listen)).toHaveCount(0);
});
