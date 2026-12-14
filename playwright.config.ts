import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";

// Each checkout gets its own dev-server port, from a hash of its path, so test runs in two worktrees
// don't collide on one port. PW_PORT overrides it.
const root = fileURLToPath(new URL(".", import.meta.url));
const port = Number(process.env.PW_PORT) || 1500 + (createHash("sha256").update(root).digest().readUInt16BE(0) % 500);
const base = `http://127.0.0.1:${port}`;

// Svelte UI in headless WebKit (closest to the app's WKWebView), Tauri IPC faked per test.
// A click or fill on an element that never shows fails after 5 s, not at the end of the test's timeout.
export default defineConfig({
  testDir: "tests",
  use: { baseURL: base, browserName: "webkit", colorScheme: "dark", reducedMotion: "reduce", actionTimeout: 5000 },
  webServer: { command: `node_modules/.bin/vite dev --port ${port} --strictPort`, url: `${base}/settings`, reuseExistingServer: false },
});
