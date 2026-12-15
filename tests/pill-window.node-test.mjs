// Run with `pnpm test:unit`. #577 slice 2a, AC1: the pill's window is one fixed size.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));

test("the pill window is 496 by 186 and not resizable", () => {
  const pill = conf.app.windows.find((w) => w.label === "pill");
  assert.ok(pill, "a window with the label pill");
  assert.equal(pill.width, 496);
  assert.equal(pill.height, 186);
  assert.equal(pill.resizable, false);
});
