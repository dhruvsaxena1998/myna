import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { column, parseEvents, safeJoin, loadJobs, frontmatter } from "./server.mjs";

test("column: waiting wins, unknown stages hidden", () => {
  assert.equal(column({ stage: "build", waiting: "questions" }), "needs-you");
  assert.equal(column({ stage: "review", waiting: null }), "review");
  assert.equal(column({ stage: "abandoned" }), null);
});

test("parseEvents keeps only well-formed lines", () => {
  const ev = parseEvents("2026-12-02 10:42 builder: tests red (3 failing)\njunk\n2026-12-02 10:51 trial: C2 guilty", 7);
  assert.deepEqual(ev.map((e) => e.actor), ["builder", "trial"]);
  assert.equal(ev[0].job, 7);
});

test("safeJoin refuses escapes", () => {
  assert.equal(safeJoin("/a/pack", "../secret"), null);
  assert.equal(safeJoin("/a/pack", "/etc/passwd"), null);
  assert.equal(safeJoin("/a/pack", "research/../../x"), null);
  assert.equal(safeJoin("/a/pack", "exhibits/x.png"), "/a/pack/exhibits/x.png");
});

test("loadJobs reads state, prefers the worktree pack, flags stalls", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "factory-"));
  const wt = fs.mkdtempSync(path.join(os.tmpdir(), "factory-wt-"));
  fs.mkdirSync(path.join(root, ".scratch/factory/7"), { recursive: true });
  fs.mkdirSync(path.join(wt, "docs/factory/7-dark-mode"), { recursive: true });
  fs.writeFileSync(path.join(wt, "docs/factory/7-dark-mode/events.md"), "2026-12-02 10:42 builder: gate pass\n");
  fs.writeFileSync(
    path.join(root, ".scratch/factory/7/state.md"),
    `---\nid: 7\nslug: dark-mode\nstage: build\nwaiting: null\nworktree: ${wt}\nheartbeat: 2026-12-02T10:00:00\n---\n`,
  );
  const [job] = loadJobs(root, 30, Date.parse("2026-12-02T10:20:00"));
  assert.equal(job.column, "build");
  assert.equal(job.pack, path.join(wt, "docs/factory/7-dark-mode"));
  assert.equal(job.events.length, 1);
  assert.equal(job.stalled, false);
  assert.equal(loadJobs(root, 30, Date.parse("2026-12-02T11:00:00"))[0].stalled, true);
});

test("frontmatter tolerates files without it", () => {
  assert.deepEqual(frontmatter("# no frontmatter"), {});
});
