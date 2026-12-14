import type { Page } from "@playwright/test";

/** Fake the Tauri backend: `handlers[cmd](args)` answers `invoke(cmd, args)`; a thrown string becomes the rejection. */
export async function fakeTauri(page: Page, handlers: string) {
  await page.addInitScript((src) => {
    const h = new Function(`return (${src})`)();
    const cbs: Record<number, Function> = {};
    const listeners: Record<string, number[]> = {}; // one per component listening
    // Lets a test play the backend's events: `window.__emit("model-state", {...})`.
    (window as any).__emit = (event: string, payload: unknown) => (listeners[event] ?? []).forEach((id) => cbs[id]({ event, id: 0, payload }));
    const calls: [string, unknown][] = ((window as any).__calls = []);
    (window as any).__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: "settings" }, currentWebview: { label: "settings" } },
      convertFileSrc: (path: string) => `asset://localhost${path}`,
      transformCallback: (cb: Function) => { const id = Object.keys(cbs).length + 1; cbs[id] = cb; return id; },
      invoke: async (cmd: string, args: unknown) => {
        calls.push([cmd, args]);
        if (cmd === "plugin:app|version") return "0.1.0";
        if (cmd === "plugin:event|listen") return void (listeners[(args as any).event] ??= []).push((args as any).handler);
        if (cmd === "plugin:event|unlisten") return;
        if (cmd === "plugin:window|hide") return;
        if (["pill_hit", "pill_frame", "dictation_fix", "feedback_set", "fix_take"].includes(cmd) && !(cmd in h)) return cmd === "feedback_set" ? [] : cmd === "fix_take" ? null : undefined;
        if (cmd === "permissions_state" && !(cmd in h)) return { mic: "allowed", ax: true, audio: "allowed", input: true, ...(window as any).__perms };
        if (cmd === "permission_ask" && !(cmd in h)) return;
        if (cmd === "stt_unload_get" && !(cmd in h)) return -1;
        if (cmd === "pill_look_get" && !(cmd in h)) return { style: "capsule", place: "bottom" };
        if (cmd === "look_get" && !(cmd in h)) return { theme: "auto", accent: "blue", glass: "clear", liquid: null, experimental: false, nerds: false };
        if (cmd === "glass_set" && !(cmd in h)) return;
        if (cmd === "globe_ok" && !(cmd in h)) return true;
        if (cmd === "voice_get" && !(cmd in h)) return { on: true, key: "Alt+Space", mode: "hold", paste: "clipboard", clean: null };
        if (cmd === "meeting_get" && !(cmd in h)) return { on: false, key: "Ctrl+Alt+KeyM" };
        if (cmd === "addon_get" && !(cmd in h)) return { connected: false, code: "MYNA-4F7Q-K2" };
        if (cmd === "meetings_list" && !(cmd in h)) return [];
        if (cmd === "meeting_running" && !(cmd in h)) return null;
        if (cmd === "rules_get" && !(cmd in h)) return { settings: { language: "en", tidy: true, words: [], keep: [] }, languages: [["en", "English"], ["de", "German"]] };
        if (cmd === "rules_set" && !(cmd in h)) return;
        if (cmd === "fixes_get" && !(cmd in h)) return [];
        if (cmd === "feedback_set" && !(cmd in h)) return [];
        if (cmd === "cleanup_get" && !(cmd in h)) return { styles: [], apps: [] };
        if (cmd === "traces_list" && !(cmd in h)) return [];
        if (cmd === "traces_all" && !(cmd in h)) return [];
        if (cmd === "summary_prefs_get" && !(cmd in h)) return { auto: true, model: "main", gone: false, template: "recap" };
        if (cmd === "summary_templates_get" && !(cmd in h)) return [{ id: "recap", name: "Recap", text: "Write a Recap.", shipped: "Write a Recap.", newer: false }];
        if (cmd === "summary_model" && !(cmd in h)) throw "Main model: Not set";
        if (cmd === "transcript_prefs_get" && !(cmd in h)) return { on: false, model: "fast", gone: false, prompt: "Fix punctuation.", shipped: "Fix punctuation.", newer: false };
        if (cmd === "title_prefs_get" && !(cmd in h)) return { on: true, model: "fast", gone: false };
        if (cmd === "ai_get" && !(cmd in h)) return { providers: [], main: null, fast: null };
        if (cmd === "meeting_stt_get" && !(cmd in h)) return { kind: "local" };
        if (cmd === "updates_get" && !(cmd in h)) return { mode: "auto", channel: "beta", every: "launch" };
        if (cmd === "update_state" && !(cmd in h)) return { state: "idle" };
        if (!(cmd in h)) throw `no fake for ${cmd}`;
        return h[cmd](args);
      },
    };
  }, handlers);
}

/** One installed speech-to-text model, enough for Understand to list. Use as `models_list: () => ${MODELS}`. */
export const MODELS = JSON.stringify([
  { id: "stt", active: "p", models: [{ id: "p", name: "Model P", vendor: "V", desc: "d", acc: 4, spd: 4, default: true, size: 1, min_macos: 0, repo: "r", revision: "x", files: [{}], system: false, runtime: false, installed: true, needs: null }] },
  { id: "diar", active: null, models: [] },
]);
