import { expect, test } from "./coverage";
import { fakeTauri, MODELS } from "./tauri";

// Factory job 437, AC40: only `pnpm coverage:ui` instruments the app.
test("a normal UI test run loads code that is not instrumented", async ({ page }) => {
  // @ts-expect-error type error without @types/node package
  test.skip(!!process.env.MYNA_COVERAGE, "the coverage run instruments on purpose");
  await fakeTauri(page, `{ storage_status: () => "/tmp/Myna", models_list: () => ${MODELS} }`);
  await page.goto("/settings");
  await expect(page.getByRole("option", { name: "General" })).toBeVisible();
  expect(await page.evaluate(() => typeof (window as any).__coverage__)).toBe("undefined");
});
