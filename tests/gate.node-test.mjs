// Run with `pnpm test:unit`. Tests scripts/gate.sh and .githooks/pre-push (factory job 437, #438) on temp repos.
// Each temp repo has its own .claude/factory/config.md whose checks are tiny shell commands that log to a file
// outside the repo, so the tests never run the real gate.
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

const GATE = resolve(import.meta.dirname, "../scripts/gate.sh");
const HOOK = resolve(import.meta.dirname, "../.githooks/pre-push");
const INSTALL = resolve(import.meta.dirname, "../scripts/install-hook.sh");

const temps = [];
test.after(() => temps.forEach((d) => rmSync(d, { recursive: true, force: true })));
function tempDir() {
  const d = realpathSync(mkdtempSync(join(tmpdir(), "gate-")));
  temps.push(d);
  return d;
}
const put = (file, text) => (mkdirSync(dirname(file), { recursive: true }), writeFileSync(file, text));
const ENV = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));

/** A *Gate* table with `rows` ([check, command, deadline cell]), in a config.md like the real one. */
function config(rows) {
  const table = rows.map(([c, cmd, d]) => `| ${c} | ${cmd} | ${d} |`).join("\n");
  return `# Factory config\n\n## Models\n\n| a | b |\n|---|---|\n| x | y |\n\n## Gate\n\nThe local gate.\n\n| Check | Command | Deadline |\n|---|---|---|\n${table}\n\nA note.\n\n## Merge\n\n| m | n |\n|---|---|\n| 1 | 2 |\n`;
}

/** A checkout with scripts/gate.sh, the hook, and `cfg` as config.md (none when null). `log` collects what checks ran. */
function checkout(cfg) {
  const root = tempDir();
  const dir = join(root, "repo");
  const log = join(root, "ran.log");
  mkdirSync(dir);
  const git = (...a) => execFileSync("git", ["-C", dir, ...a], { env: ENV, encoding: "utf8" }).trim();
  git("init", "-q", "-b", "main");
  git("config", "user.name", "t");
  git("config", "user.email", "t@t");
  put(join(dir, "scripts/gate.sh"), "");
  copyFileSync(GATE, join(dir, "scripts/gate.sh"));
  put(join(dir, ".githooks/pre-push"), "");
  copyFileSync(HOOK, join(dir, ".githooks/pre-push"));
  copyFileSync(INSTALL, join(dir, "scripts/install-hook.sh"));
  put(join(dir, ".gitignore"), "ignored/\n");
  put(join(dir, "src/app.js"), "1\n");
  if (cfg !== null) put(join(dir, ".claude/factory/config.md"), cfg);
  git("add", ".");
  git("commit", "-q", "-m", "init");
  return { dir, log, git, ran: () => (existsSync(log) ? readFileSync(log, "utf8").trim().split("\n").filter(Boolean) : []) };
}
const logCmd = (log, name, code = 0) => `\`echo ${name} >> '${log}'; exit ${code}\``;

function gate(dir) {
  const r = spawnSync(join(dir, "scripts/gate.sh"), [], { cwd: dir, env: ENV, encoding: "utf8" });
  return { status: r.status, out: r.stdout + r.stderr };
}
const record = (c) => {
  const p = c.git("rev-parse", "--git-path", "gate-passed");
  const f = resolve(c.dir, p);
  return existsSync(f) ? readFileSync(f, "utf8").trim() : null;
};

/** A checkout whose gate logs `a` and passes or fails, with a bare remote `origin` holding its first commit on main. */
function pushable(pass = true) {
  const c = checkout(null);
  put(join(c.dir, ".claude/factory/config.md"), config([["a", logCmd(c.log, "a", pass ? 0 : 1), "1 min"]]));
  c.git("add", ".");
  c.git("commit", "-q", "-m", "config");
  const remote = join(dirname(c.dir), "remote.git");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", remote], { env: ENV });
  c.git("remote", "add", "origin", remote);
  c.git("push", "-q", "origin", "main"); // before the hook is installed
  execFileSync(join(c.dir, "scripts/install-hook.sh"), { cwd: c.dir, env: ENV }); // as worktree setup and pnpm install do
  c.remote = (ref = "main") => execFileSync("git", ["-C", remote, "rev-parse", ref], { env: ENV, encoding: "utf8" }).trim();
  c.push = (...a) => {
    const r = spawnSync("git", ["-C", c.dir, "push", "-q", "origin", ...a], { env: ENV, encoding: "utf8" });
    return { status: r.status, out: r.stdout + r.stderr };
  };
  c.commit = (file, text = "x\n") => (put(join(c.dir, file), text), c.git("add", "."), c.git("commit", "-q", "-m", file), c.git("rev-parse", "HEAD"));
  return c;
}

// ---- scripts/gate.sh ----

test("AC9: the second of three checks fails: the third does not run, the failed check is named, exit non-zero", () => {
  const c = checkout(null);
  put(join(c.dir, ".claude/factory/config.md"), config([["first", logCmd(c.log, "1"), "1 min"], ["second one", logCmd(c.log, "2", 3), "1 min"], ["third", logCmd(c.log, "3"), "1 min"]]));
  const r = gate(c.dir);
  assert.notEqual(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["1", "2"]);
  assert.match(r.out, /second one: fail/);
  assert.match(r.out, /gate failed: second one/);
});

test("AC10: every check passes: exit 0, one line per check with name, pass and duration", () => {
  const c = checkout(null);
  put(join(c.dir, ".claude/factory/config.md"), config([["alpha", logCmd(c.log, "a"), "1 min"], ["beta", "`true` (a note that is not read)", "2 min"]]));
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.match(r.out, /^alpha: pass \(\d+s\)$/m);
  assert.match(r.out, /^beta: pass \(\d+s\)$/m);
});

test("AC11: a check past its deadline is stopped with its children and fails", () => {
  const c = checkout(null);
  const pidFile = join(dirname(c.dir), "child.pid");
  // 0.05 min = 3 s. The child sleeps in the background, so only a kill of the whole group stops it.
  put(join(c.dir, ".claude/factory/config.md"), config([["slow", `\`sleep 60 & echo $! > '${pidFile}'; wait\``, "0.05 min"], ["after", logCmd(c.log, "after"), "1 min"]]));
  const t = Date.now();
  const r = gate(c.dir);
  assert.notEqual(r.status, 0, r.out);
  assert.ok(Date.now() - t < 20000, "stopped at the deadline");
  assert.match(r.out, /slow: fail/);
  assert.deepEqual(c.ran(), []);
  const pid = Number(readFileSync(pidFile, "utf8"));
  assert.throws(() => process.kill(pid, 0), "the background child is gone");
});

const alive = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } };
const until = async (ok, ms = 15000) => { for (const t = Date.now(); !ok(); ) { if (Date.now() - t > ms) return false; await new Promise((r) => setTimeout(r, 100)); } return true; };

test("trial-1 C10: at the deadline a grandchild in its own process group is stopped too", () => {
  const c = checkout(null);
  const pidFile = join(dirname(c.dir), "child.pid");
  // Like Playwright's webServer: a detached child in a new process group, whose parent stays.
  put(join(c.dir, ".claude/factory/config.md"), config([["slow", `\`perl -e 'setpgrp 0,0; sleep 60' & echo $! > '${pidFile}'; wait\``, "0.05 min"]]));
  const t = Date.now();
  const r = gate(c.dir);
  assert.match(r.out, /slow: fail/);
  assert.ok(Date.now() - t < 20000, "stopped at the deadline, with nothing left holding the output");
  const pid = Number(readFileSync(pidFile, "utf8"));
  assert.ok(!alive(pid), "the detached grandchild is gone");
});

test("trial-1 C11: Ctrl-C (INT to the gate's group) stops the running check's children and fails the gate", async () => {
  const c = checkout(null);
  const pidFile = join(dirname(c.dir), "child.pid");
  put(join(c.dir, ".claude/factory/config.md"), config([["s", `\`sleep 300 & echo $! > '${pidFile}'; wait\``, "10 min"]]));
  const g = spawn(join(c.dir, "scripts/gate.sh"), [], { cwd: c.dir, env: ENV, detached: true, stdio: "ignore" });
  const done = new Promise((r) => g.on("exit", r));
  assert.ok(await until(() => existsSync(pidFile) && readFileSync(pidFile, "utf8").trim()), "the check started");
  const pid = Number(readFileSync(pidFile, "utf8"));
  process.kill(-g.pid, "SIGINT");
  assert.notEqual(await done, 0);
  assert.ok(await until(() => !alive(pid), 5000), "the check's child is gone");
});

/** The deadline wrapper's perl code, as written in `file`. */
const wrapper = (file) => readFileSync(resolve(import.meta.dirname, "..", file), "utf8").match(/perl -e '([^']+)'/)[1];

test("trial-2 C52: the wrapper in gate.sh and in factory-builder.md are the same", () => {
  assert.equal(wrapper(".claude/agents/factory-builder.md"), wrapper("scripts/gate.sh"));
});

test("trial-2 C52: INT before the deadline exits 130, even when stopping runs past the deadline", async () => {
  // Stopping waits 2 s between TERM and KILL. INT at 1.5 s of a 3 s deadline: an alarm left set fires at 3 s, mid-stop.
  const w = spawn("perl", ["-e", wrapper("scripts/gate.sh"), "3", "perl", "-e", "$SIG{TERM}='IGNORE'; sleep 30"], { stdio: "ignore" });
  const done = new Promise((r) => w.on("exit", (code) => r(code)));
  await new Promise((r) => setTimeout(r, 1500));
  w.kill("SIGINT");
  assert.equal(await done, 130);
});

test("trial-3 C60: INT that arrives between fork and the child's pid being kept still stops the child", async () => {
  // Widen that window: the parent sleeps 1 s after fork, before $p is assigned. INT at 0.4 s lands inside it.
  const code = wrapper("scripts/gate.sh");
  const wide = code.replace("$p=fork", "$p=do{my $x=fork; select undef,undef,undef,1 if $x; $x}");
  assert.notEqual(wide, code, "the window was widened");
  const pidFile = join(tempDir(), "child.pid");
  const child = `$SIG{TERM}="IGNORE"; open F,">${pidFile}"; print F $$; close F; sleep 30`;
  const w = spawn("perl", ["-e", wide, "30", "perl", "-e", child], { stdio: "ignore" });
  const done = new Promise((r) => w.on("exit", (c) => r(c)));
  await new Promise((r) => setTimeout(r, 400));
  w.kill("SIGINT");
  assert.equal(await done, 130);
  const pid = Number(readFileSync(pidFile, "utf8"));
  assert.ok(await until(() => !alive(pid), 5000), "the child is gone");
});

test("AC12: a pass on a clean tree records the tree of HEAD", () => {
  const c = checkout(config([["ok", "`true`", "1 min"]]));
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.equal(record(c), c.git("rev-parse", "HEAD^{tree}"));
});

test("AC13: a pass with an uncommitted change or an untracked file records nothing and says why", () => {
  for (const dirty of ["uncommitted", "untracked"]) {
    const c = checkout(config([["ok", "`true`", "1 min"]]));
    put(join(c.dir, "ignored/x"), "ignored files don't count\n");
    put(join(c.dir, dirty === "uncommitted" ? "src/app.js" : "src/new.js"), "2\n");
    const r = gate(c.dir);
    assert.equal(r.status, 0, r.out);
    assert.equal(record(c), null, dirty);
    assert.match(r.out, /not recorded/);
  }
});

test("trial-1 C3: a commit made while the checks run records nothing", () => {
  const c = checkout(config([["commits", "`sleep 1; echo 2 > src/app.js; git add .; git commit -q -m mid`", "1 min"]]));
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.equal(record(c), null);
  assert.match(r.out, /not recorded/);
});

test("AC62: a missing config, no Gate table, or an unreadable row: nothing runs, no record, exit non-zero naming what is missing", () => {
  const cases = [
    [null, /config\.md/],
    ["# Factory config\n\n## Merge\n\nx\n", /Gate table/],
    [config([]), /Gate table/],
    [config([["a", "`echo a >> LOG`", "1 min"], ["no command", "pnpm check", "5 min"]]), /no command/],
    [config([["a", "`echo a >> LOG`", "1 min"], ["no deadline", "`true`", "soon"]]), /no deadline/],
  ];
  for (const [cfg, msg] of cases) {
    const c = checkout(null);
    if (cfg !== null) put(join(c.dir, ".claude/factory/config.md"), cfg.replaceAll("LOG", `'${c.log}'`));
    c.git("add", ".");
    c.git("commit", "-q", "--allow-empty", "-m", "cfg");
    const r = gate(c.dir);
    assert.notEqual(r.status, 0, r.out);
    assert.match(r.out, msg);
    assert.deepEqual(c.ran(), []);
    assert.equal(record(c), null);
  }
});

// ---- .githooks/pre-push ----

test("AC14: a code push to main with no record and a failing gate: the hook runs it, the push fails, main stays", () => {
  const c = pushable(false);
  const before = c.remote();
  c.commit("src/app.js", "2\n");
  const r = c.push("main");
  assert.notEqual(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["a"]);
  assert.equal(c.remote(), before);
});

test("AC15: the same push with a passing gate: the hook runs it and main moves", () => {
  const c = pushable(true);
  const sha = c.commit("src/app.js", "2\n");
  const r = c.push("main");
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["a"]);
  assert.equal(c.remote(), sha);
});

test("AC16: a code push to main whose tree has a gate record goes through with no check", () => {
  const c = pushable(true);
  const sha = c.commit("src/app.js", "2\n");
  assert.equal(gate(c.dir).status, 0);
  rmSync(c.log);
  const r = c.push("main");
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), []);
  assert.equal(c.remote(), sha);
});

test("AC17: a push to main that changes only docs/ or .md files runs no check", () => {
  const c = pushable(false);
  for (const files of [["docs/factory/1-x/events.md", "docs/factory/1-x/data.json"], ["README.md", "docs/wiki/a.txt", "src/notes.md"]]) {
    let sha;
    for (const f of files) sha = c.commit(f, `${f}\n`);
    const r = c.push("main");
    assert.equal(r.status, 0, r.out);
    assert.equal(c.remote(), sha);
  }
  assert.deepEqual(c.ran(), []);
});

test("AC18: a code push to a factory branch or a tag runs no check", () => {
  const c = pushable(false);
  const sha = c.commit("src/app.js", "2\n");
  let r = c.push("HEAD:refs/heads/factory/1-x");
  assert.equal(r.status, 0, r.out);
  assert.equal(c.remote("factory/1-x"), sha);
  c.git("tag", "v1");
  r = c.push("v1");
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), []);
});

test("AC19: a code push to main with no record, not checked out or not clean: refused, no check, names pnpm gate", () => {
  const c = pushable(true);
  const before = c.remote();
  // The pushed commit is not the one checked out.
  const sha = c.commit("src/app.js", "2\n");
  c.git("checkout", "-q", "-b", "other", "HEAD~1");
  let r = c.push(`${sha}:refs/heads/main`);
  assert.notEqual(r.status, 0, r.out);
  assert.match(r.out, /pnpm gate/);
  // Checked out, but the tree has an uncommitted change.
  c.git("checkout", "-q", "main");
  put(join(c.dir, "src/app.js"), "3\n");
  r = c.push("main");
  assert.notEqual(r.status, 0, r.out);
  assert.match(r.out, /pnpm gate/);
  assert.deepEqual(c.ran(), []);
  assert.equal(c.remote(), before);
});

test("trial-1 C2: a code file renamed into docs/ is a code change: the push runs the gate", () => {
  const c = pushable(false);
  const before = c.remote();
  mkdirSync(join(c.dir, "docs"));
  c.git("mv", "src/app.js", "docs/app.js");
  c.git("commit", "-q", "-m", "move");
  const r = c.push("main");
  assert.notEqual(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["a"]);
  assert.equal(c.remote(), before);
});
