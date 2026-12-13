// Run with `pnpm test:unit`. Tests scripts/factory-state.mjs, the helpers the job log scripts share (factory job 545).
import assert from "node:assert/strict";
import { mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { cleanup, repo, tempDir } from "./factory-log-fixtures.mjs";
import { field, frontmatter, mainCheckout, writeAtomic } from "../scripts/factory-state.mjs";

test.after(cleanup);

test("the main checkout comes from the folder asked about, even inside a git hook that sets GIT_DIR", () => {
  const asked = repo();
  const other = repo();
  const saved = process.env.GIT_DIR;
  process.env.GIT_DIR = join(other, ".git");
  try {
    assert.equal(mainCheckout(asked), asked);
  } finally {
    if (saved === undefined) delete process.env.GIT_DIR;
    else process.env.GIT_DIR = saved;
  }
  assert.equal(mainCheckout(tempDir()), null);
});

test("a frontmatter value drops its trailing comment and quotes, and a file with no frontmatter has none", () => {
  const fm = frontmatter('---\nstage: spec            # spec | enrich\nslug: "a-b"\n---\nstage: done\n');
  assert.equal(field(fm, "stage"), "spec");
  assert.equal(field(fm, "slug"), "a-b");
  assert.equal(field(fm, "waiting"), undefined);
  assert.equal(frontmatter("stage: build\n"), null);
  assert.equal(frontmatter("---\nstage: build\n"), null);
});

test("a write that fails leaves no temporary file behind", () => {
  const d = tempDir();
  // A folder in place of the file, as in AC3: the rename fails.
  mkdirSync(join(d, "session", "x"), { recursive: true });
  assert.throws(() => writeAtomic(join(d, "session"), "abc"));
  assert.deepEqual(readdirSync(d), ["session"]);
  writeAtomic(join(d, "claim"), "abc");
  assert.deepEqual(readdirSync(d).sort(), ["claim", "session"]);
});
