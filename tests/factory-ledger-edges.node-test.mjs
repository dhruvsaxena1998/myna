// Run with `pnpm test:unit`. Edges of scripts/factory-ledger.mjs (factory job 547) that the frozen tests in
// tests/factory-ledger.node-test.mjs don't cover: a renamed file in the size, and a merge of main into the job branch,
// which changes no path of its own and is no step commit that lacks its trailer.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { REPO, baseEnv, cleanup, tempDir } from "./factory-log-fixtures.mjs";

test.after(cleanup);

const LEDGER = join(REPO, "scripts/factory-ledger.mjs");
const DAY = Date.UTC(2026, 11, 10);
const at = (h) => DAY + h * 3_600_000;

function git(dir, args, date) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
  Object.assign(env, { GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1", GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" });
  if (date !== undefined) env.GIT_AUTHOR_DATE = env.GIT_COMMITTER_DATE = `@${Math.floor(date / 1000)} +0000`;
  return execFileSync("git", ["-C", dir, ...args], { env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}

// A main checkout with origin/main holding `old.txt`, and a job worktree with one step commit.
function setup() {
  const dir = tempDir("factory ledger edges-");
  const origin = join(dir, "origin.git");
  const root = join(dir, "main");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", origin]);
  mkdirSync(root);
  git(root, ["init", "-q", "-b", "main"]);
  writeFileSync(join(root, "old.txt"), Array.from({ length: 20 }, (_, i) => `line ${i}\n`).join(""));
  writeFileSync(join(root, ".gitignore"), "factory/state/\n");
  git(root, ["add", "-A"]);
  git(root, ["commit", "-q", "-m", "base"], at(0));
  git(root, ["remote", "add", "origin", origin]);
  git(root, ["push", "-q", "origin", "main"]);
  git(root, ["fetch", "-q", "origin"]);
  const wt = join(dir, "job");
  git(root, ["worktree", "add", "-q", "-b", "factory/9-edges", wt, "origin/main"]);
  const pack = join(wt, "docs/factory/9-edges");
  mkdirSync(pack, { recursive: true });
  mkdirSync(join(root, "factory/state/9"), { recursive: true });
  writeFileSync(join(root, "factory/state/9/state.md"), "---\nid: 9\nstage: pr\nprices: none\n---\n");
  writeFileSync(join(pack, "spec.md"), "spec\n");
  git(wt, ["add", "-A"]);
  git(wt, ["commit", "-q", "-m", "step", "--trailer", "Factory-Stage: spec"], at(10));
  return { root, wt, pack };
}

function ledger(env, now) {
  const r = spawnSync(process.execPath, [LEDGER, "9"], { cwd: env.wt, env: baseEnv({ FACTORY_LEDGER_NOW: String(now) }), encoding: "utf8", timeout: 60_000 });
  assert.equal(r.status, 0, `${r.stdout}${r.stderr}`);
  const fm = {};
  for (const l of readFileSync(join(env.pack, "ledger.md"), "utf8").split("\n---\n")[0].split("\n").slice(1)) {
    const i = l.indexOf(": ");
    fm[l.slice(0, i)] = l.slice(i + 2);
  }
  return fm;
}

test("a renamed file counts once in the size", () => {
  const env = setup();
  git(env.wt, ["-c", "diff.renames=true", "mv", "old.txt", "new.txt"]);
  writeFileSync(join(env.wt, "new.txt"), readFileSync(join(env.wt, "new.txt"), "utf8") + "added\n");
  writeFileSync(join(env.wt, "other.txt"), "a\nb\n");
  git(env.wt, ["add", "-A"]);
  git(env.wt, ["commit", "-q", "-m", "code"], at(11));
  const fm = ledger(env, at(12));
  assert.deepEqual(JSON.parse(fm.size), { files: 2, added: 3, removed: 0 });
});

test("a merge of main into the job branch does not make the stage minutes partial", () => {
  const env = setup();
  writeFileSync(join(env.root, "main.txt"), "main\n");
  git(env.root, ["add", "-A", "--", "main.txt"]);
  git(env.root, ["commit", "-q", "-m", "main moves"], at(10.5));
  git(env.root, ["push", "-q", "origin", "main"]);
  git(env.wt, ["fetch", "-q", "origin"]);
  git(env.wt, ["merge", "-q", "--no-ff", "-m", "merge main", "origin/main"], at(11));
  const fm = ledger(env, at(12));
  assert.equal(fm.partial.includes("stage_minutes"), false, fm.partial);
  assert.equal(JSON.parse(fm.stages).spec.minutes, 120);
});
