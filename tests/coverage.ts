// Every spec imports `test` from here. With MYNA_COVERAGE set (`pnpm coverage:ui`), it saves `window.__coverage__`
// of every page a test loads into coverage/ui/raw/, which `nyc report` turns into line coverage. Without it, nothing.
import { test as base } from "@playwright/test";
// @ts-expect-error type error without @types/node package
import { mkdirSync, writeFileSync } from "node:fs";

export * from "@playwright/test";

const DIR = "coverage/ui/raw";

export const test = base.extend<{ coverage: void }>({
  coverage: [
    async ({ context }, use, info) => {
      // @ts-expect-error type error without @types/node package
      if (!process.env.MYNA_COVERAGE) return use();
      mkdirSync(DIR, { recursive: true });
      let n = 0;
      const save = (data: unknown) => void (data && writeFileSync(`${DIR}/${info.testId}-${info.retry}-${n++}.json`, JSON.stringify(data)));
      // A full page load resets the counters, so each page saves its own on the way out.
      await context.exposeFunction("__saveCoverage", save);
      await context.addInitScript(() => addEventListener("beforeunload", () => (window as any).__saveCoverage((window as any).__coverage__)));
      await use();
      for (const page of context.pages()) save(await page.evaluate(() => (window as any).__coverage__).catch(() => null));
    },
    { auto: true },
  ],
});
