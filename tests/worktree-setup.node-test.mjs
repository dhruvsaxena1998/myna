// Run with `pnpm test:unit`. Tests scripts/worktree-setup.sh (factory job 424) on a temp repo and linked worktree,
// with a fake `mise` on PATH; `node_modules/` is made beforehand so the script skips `pnpm install`.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

const SCRIPT = resolve(import.meta.dirname, "../scripts/worktree-setup.sh");
const ENV = '[env]\nCLAUDE_CODE_ENABLE_TELEMETRY = "1"\nOTEL_LOGS_EXPORTER = "otlp"\n';
const PIN = '[tools]\ncmake = "3.31.1"\n';

const temps = [];
test.after(() => temps.forEach((d) => rmSync(d, { recursive: true, force: true })));
function tempDir() {
  const d = realpathSync(mkdtempSync(join(tmpdir(), "wt setup-")));
  temps.push(d);
  return d;
}
const put = (file, text) => (mkdirSync(dirname(file), { recursive: true }), writeFileSync(file, text));

/** A main checkout holding `files` (path -> text, all gitignored), and a linked worktree of it. */
function checkout(files = {}) {
  const root = tempDir();
  const main = join(root, "main");
  const wt = join(root, "wt");
  const git = (...a) => execFileSync("git", ["-C", main, ...a], { stdio: "ignore" });
  mkdirSync(main);
  git("init", "-q");
  put(join(main, "scripts/worktree-setup.sh"), "");
  copyFileSync(SCRIPT, join(main, "scripts/worktree-setup.sh"));
  put(join(main, "mise.toml"), "");
  put(join(main, ".gitignore"), ".env*.local\n.scratch/\n.impeccable/\nmise.local.toml\nfactory/state/\nnode_modules\n");
  git("add", ".");
  git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "init");
  for (const [f, text] of Object.entries(files)) put(join(main, f), text);
  git("worktree", "add", "-q", "-b", "b", wt);
  mkdirSync(join(wt, "node_modules"));
  return { main, wt };
}

/** A fake mise: `ls` lists cmake `cmake` (none when empty), `trust` succeeds. */
function fakeMise(cmake) {
  const bin = tempDir();
  const json = cmake ? `[{"version": "${cmake}", "requested_version": "${cmake}"}]` : "[]";
  put(join(bin, "mise"), `#!/bin/sh\ncase "$1" in ls) echo '${json}' ;; esac\nexit 0\n`);
  chmodSync(join(bin, "mise"), 0o755);
  return bin;
}

function setup(wt, cmake = "3.31.1") {
  const r = spawnSync(join(wt, "scripts/worktree-setup.sh"), [], { cwd: wt, env: { ...process.env, PATH: `${fakeMise(cmake)}:${process.env.PATH}` }, encoding: "utf8" });
  return { status: r.status, out: r.stdout + r.stderr };
}
const local = (dir) => (existsSync(join(dir, "mise.local.toml")) ? readFileSync(join(dir, "mise.local.toml"), "utf8") : null);
/** `[section]` -> lines (comments and blank lines dropped), in file order. */
function sections(text) {
  const out = {};
  let cur = "";
  for (const line of text.split("\n")) {
    if (/^\[/.test(line)) out[(cur = line.trim())] ??= [];
    else if (line.trim() && !line.startsWith("#")) (out[cur] ??= []).push(line.trim());
  }
  return out;
}

const MAIN_FILES = {
  ".env.local": "KEY=value\n",
  ".scratch/x": "tmp\n",
  ".impeccable/config.json": "{}\n",
  "factory/state/1/state.md": "---\nid: 1\n---\n",
  "mise.local.toml": `${PIN}\n# usage export\n${ENV}`,
};

test("AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not", () => {
  const { wt } = checkout(MAIN_FILES);
  const r = setup(wt);
  assert.equal(r.status, 0, r.out);
  assert.equal(readFileSync(join(wt, ".env.local"), "utf8"), "KEY=value\n");
  for (const f of [".scratch", ".impeccable", "factory/state"]) assert.ok(!existsSync(join(wt, f)), f);
});

test("AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's", () => {
  const { main, wt } = checkout(MAIN_FILES);
  assert.equal(setup(wt).status, 0);
  const text = local(wt);
  assert.equal(text.match(/^\[env\]/gm).length, 1);
  assert.deepEqual(sections(text)["[tools]"], ['cmake = "3.31.1"']);
  assert.deepEqual(sections(text)["[env]"], sections(local(main))["[env]"]);
});

test("AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin", () => {
  for (const files of [{}, { "mise.local.toml": PIN }]) {
    const { wt } = checkout(files);
    const r = setup(wt);
    assert.equal(r.status, 0, r.out);
    assert.equal(local(wt), PIN);
  }
});

test("AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin", () => {
  const { wt } = checkout(MAIN_FILES);
  assert.equal(setup(wt).status, 0);
  const first = local(wt);
  assert.equal(setup(wt).status, 0);
  assert.equal(local(wt), first);

  const old = checkout(MAIN_FILES);
  put(join(old.wt, "mise.local.toml"), PIN); // made by the setup script before #424
  assert.equal(setup(old.wt).status, 0);
  assert.equal(setup(old.wt).status, 0);
  const text = local(old.wt);
  assert.ok(text.startsWith(PIN), text);
  assert.equal(text.match(/^\[env\]/gm).length, 1);
  assert.deepEqual(sections(text)["[env]"], sections(ENV)["[env]"]);
});

test("AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env]", () => {
  const { wt } = checkout(MAIN_FILES);
  let r = setup(wt, "");
  assert.equal(r.status, 0, r.out);
  let s = sections(local(wt));
  assert.deepEqual(s["[env]"], sections(ENV)["[env]"]);
  assert.ok(!/cmake/.test(local(wt)));
  r = setup(wt, "3.31.1");
  assert.equal(r.status, 0, r.out);
  s = sections(local(wt));
  assert.deepEqual(s["[env]"], sections(ENV)["[env]"]);
  assert.equal(local(wt).match(/^cmake = /gm).length, 1);
  assert.deepEqual(s["[tools]"], ['cmake = "3.31.1"']);
});

test("trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header", () => {
  const { wt } = checkout(MAIN_FILES);
  put(join(wt, "mise.local.toml"), '[env]\nX = "1"\n\n[tools]\nnode = "lts"\n');
  assert.equal(setup(wt).status, 0);
  assert.equal(setup(wt).status, 0);
  const text = local(wt);
  assert.equal(text.match(/^\[tools\]/gm).length, 1, text);
  assert.deepEqual(sections(text)["[tools]"], ['cmake = "3.31.1"', 'node = "lts"']);
  assert.deepEqual(sections(text)["[env]"], ['X = "1"']);
});

test("437 AC20: setup sets core.hooksPath to .githooks, seen in the worktree and the main checkout, also when run in the main checkout", () => {
  const hooksPath = (dir) => execFileSync("git", ["-C", dir, "config", "core.hooksPath"], { encoding: "utf8" }).trim();
  const { main, wt } = checkout(MAIN_FILES);
  assert.equal(setup(wt).status, 0);
  assert.equal(hooksPath(wt), ".githooks");
  assert.equal(hooksPath(main), ".githooks");

  const other = checkout(MAIN_FILES);
  const r = setup(other.main);
  assert.equal(r.status, 0, r.out);
  assert.equal(hooksPath(other.main), ".githooks");
  assert.equal(hooksPath(other.wt), ".githooks");
});
