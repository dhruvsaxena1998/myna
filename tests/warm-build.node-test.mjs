// Run with `pnpm test:unit`. Tests scripts/warm-build.sh on a temp folder with a fake `cargo` on PATH.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const SCRIPT = resolve(import.meta.dirname, "../scripts/warm-build.sh");

const temps = [];
test.after(() => temps.forEach((d) => rmSync(d, { recursive: true, force: true })));

/** A worktree folder and a bin folder whose fake `cargo` writes its folder and arguments, then sleeps `sleep` s. */
function setup(sleep = 0) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "warm build-")));
  temps.push(root);
  const wt = join(root, "wt");
  const bin = join(root, "bin");
  mkdirSync(wt);
  mkdirSync(bin);
  const fake = join(bin, "cargo");
  writeFileSync(fake, `#!/bin/sh\necho "$PWD|$*" > "${root}/cargo.args"\nsleep ${sleep}\necho built\n`);
  chmodSync(fake, 0o755);
  return { root, wt, bin };
}

const run = (wt, bin) =>
  spawnSync(SCRIPT, wt ? [wt] : [], { env: { PATH: `${bin}:/usr/bin:/bin` }, encoding: "utf8", timeout: 10000 });

async function waitFor(file) {
  for (let i = 0; i < 50 && !existsSync(file); i++) await new Promise((r) => setTimeout(r, 100));
  return existsSync(file);
}

test("warm build: runs the Rust test build in the worktree, in the background, logged to .scratch", async () => {
  const { root, wt, bin } = setup();
  const r = run(wt, bin);
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stdout, /^warm build: started, pid \d+, log \.scratch\/warm-build\.log$/m);
  assert.ok(await waitFor(join(root, "cargo.args")), "cargo was not started");
  assert.equal(readFileSync(join(root, "cargo.args"), "utf8").trim(), `${wt}|test --no-run --manifest-path src-tauri/Cargo.toml`);
  for (let i = 0; i < 50 && !readFileSync(join(wt, ".scratch/warm-build.log"), "utf8").includes("built"); i++)
    await new Promise((r) => setTimeout(r, 100));
  assert.match(readFileSync(join(wt, ".scratch/warm-build.log"), "utf8"), /built/);
});

test("warm build: returns at once while the build still runs", () => {
  const { wt, bin } = setup(5);
  const start = Date.now();
  const r = run(wt, bin);
  assert.equal(r.status, 0, r.stderr);
  assert.ok(Date.now() - start < 3000, `took ${Date.now() - start} ms`);
});

test("warm build: with no worktree argument, prints usage and exits non-zero", () => {
  const { bin } = setup();
  const r = run(undefined, bin);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /usage: scripts\/warm-build\.sh <worktree>/);
});
