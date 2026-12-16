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
// No GIT_* and no GATE_BASE of the caller: the pre-push hook exports GATE_BASE when it runs the gate, and it would set the base of every gate a test runs.
const ENV = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_") && k !== "GATE_BASE"));

/**
 * A *Gate* table with `rows` ([check, command, deadline cell, runs-when cell?]), in a config.md like the real one.
 * The table has the *Runs when the diff touches* column when a row has a fourth cell.
 */
function config(rows) {
  const paths = rows.some((r) => r.length > 3);
  const table = rows.map(([c, cmd, d, p = ""]) => `| ${c} | ${cmd} | ${d} |${paths ? ` ${p} |` : ""}`).join("\n");
  const head = paths ? "| Check | Command | Deadline | Runs when the diff touches |\n|---|---|---|---|" : "| Check | Command | Deadline |\n|---|---|---|";
  return `# Factory config\n\n## Models\n\n| a | b |\n|---|---|\n| x | y |\n\n## Gate\n\nThe local gate.\n\n${head}\n${table}\n\nA note.\n\n## Merge\n\n| m | n |\n|---|---|\n| 1 | 2 |\n`;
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

function gate(dir, args = [], env = {}) {
  const r = spawnSync(join(dir, "scripts/gate.sh"), args, { cwd: dir, env: { ...ENV, ...env }, encoding: "utf8" });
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
  assert.equal(record(c).split(" ")[0], c.git("rev-parse", "HEAD^{tree}"));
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

// ---- which checks run: the *Runs when the diff touches* column ----

const ALL = ["builds", "rust", "unit", "ext"];

/**
 * A checkout whose Gate table has the four rows of ALL, each with its path patterns. `cmd(log, name)` is a row's
 * command cell. `c.base` is the commit with the table; `c.save` commits files, `c.write` only writes them.
 */
function scoped(cmd = (log, name) => logCmd(log, name)) {
  const c = checkout(null);
  const paths = {
    builds: "`src/*`, `src-tauri/*`",
    rust: "`src-tauri/*`",
    unit: "`scripts/*`, `.githooks/*`, `.claude/*`, `tests/*.node-test.mjs`",
    ext: "`extension/*`",
  };
  put(join(c.dir, ".claude/factory/config.md"), config(ALL.map((n) => [n, cmd(c.log, n), "1 min", paths[n]])));
  put(join(c.dir, "tests/a.node-test.mjs"), "1\n");
  c.git("add", ".");
  c.git("commit", "-q", "-m", "config");
  c.base = c.git("rev-parse", "HEAD");
  c.write = (...files) => files.forEach((f) => put(join(c.dir, f), `${f}\n`));
  c.save = (...files) => (c.write(...files), c.git("add", "."), c.git("commit", "-q", "-m", "change"), c.git("rev-parse", "HEAD"));
  return c;
}
/** Puts `c` on a branch `work` off `c.base`, with origin/main at `c.base`. */
const onBranch = (c) => (c.git("update-ref", "refs/remotes/origin/main", c.base), c.git("checkout", "-q", "-b", "work"));

test("path gate: only the checks whose patterns match a changed file run, and the gate says which and why", () => {
  const c = scoped();
  onBranch(c);
  c.save("src-tauri/src/deep/x.rs"); // `*` also matches `/`
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["builds", "rust"]);
  assert.match(r.out, /^gate: changed files: 1; running: builds \(src-tauri\/src\/deep\/x\.rs\), rust \(src-tauri\/src\/deep\/x\.rs\); skipped: unit, ext/m);
});

test("path gate: uncommitted and untracked files count as changed, with main as the base when there is no origin/main", () => {
  const c = scoped();
  put(join(c.dir, "tests/a.node-test.mjs"), "2\n");
  c.write("extension/a.js");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["unit", "ext"]);
  assert.match(r.out, /^gate: changed files: 2; running: unit \(tests\/a\.node-test\.mjs\), ext \(extension\/a\.js\); skipped: builds, rust/m);
});

test("path gate: a changed file that matches no row runs every check and names the file", () => {
  const c = scoped();
  onBranch(c);
  c.save("extension/a.js", "package.json");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: .*package\.json/m);
});

test("path gate: a change to gate.sh, pre-push or config.md runs every check", () => {
  for (const file of ["scripts/gate.sh", ".githooks/pre-push", ".claude/factory/config.md"]) {
    const c = scoped();
    onBranch(c);
    writeFileSync(join(c.dir, file), `${readFileSync(join(c.dir, file), "utf8")}\n# a change\n`);
    c.git("commit", "-q", "-am", "gate change");
    const r = gate(c.dir);
    assert.equal(r.status, 0, r.out);
    assert.deepEqual(c.ran(), ALL, file);
    assert.match(r.out, /^gate: running every check: /m, file);
  }
});

test("path gate: no changed file (the merge step's run on main) runs every check", () => {
  const c = scoped();
  c.git("update-ref", "refs/remotes/origin/main", c.base);
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: /m);
});

test("path gate: --all runs every check", () => {
  const c = scoped();
  onBranch(c);
  c.save("extension/a.js");
  const r = gate(c.dir, ["--all"]);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: /m);
});

test("path gate: files under docs/ and top-level .md files are not changed files", () => {
  const c = scoped();
  onBranch(c);
  c.save("extension/a.js", "docs/wiki/a.txt", "docs/a.md", "README.md");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["ext"]);
  assert.match(r.out, /^gate: changed files: 1; /m);
});

test("path gate: a nested .md file is a changed file, as tests read it", () => {
  const c = scoped();
  onBranch(c);
  c.save(".claude/skills/x/SKILL.md");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["unit"]);
});

test("path gate: config.md changed together with a file a row matches runs every check, naming config.md", () => {
  const c = scoped();
  onBranch(c);
  const cfg = join(c.dir, ".claude/factory/config.md");
  writeFileSync(cfg, `${readFileSync(cfg, "utf8")}\n# a change\n`);
  c.save("extension/a.js");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: .*\.claude\/factory\/config\.md/m);
});

test("path gate: no base found (no main, or a GATE_BASE not in the repo) runs every check", () => {
  const c = scoped();
  c.git("branch", "-m", "main", "other");
  c.save("extension/a.js");
  let r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: /m);
  rmSync(c.log);
  r = gate(c.dir, [], { GATE_BASE: "1234567890123456789012345678901234567890" });
  assert.deepEqual(c.ran(), ALL);
  assert.match(r.out, /^gate: running every check: /m);
});

test("path gate: GATE_BASE sets the base", () => {
  const c = scoped();
  const first = c.save("extension/a.js");
  c.save("src-tauri/x.rs");
  const r = gate(c.dir, [], { GATE_BASE: first });
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["builds", "rust"]);
});

test("path gate: a table with no Runs when column runs every check on any change", () => {
  const c = checkout(null);
  put(join(c.dir, ".claude/factory/config.md"), config([["a", logCmd(c.log, "a"), "1 min"], ["b", logCmd(c.log, "b"), "1 min"]]));
  c.git("add", ".");
  c.git("commit", "-q", "-m", "config");
  c.base = c.git("rev-parse", "HEAD");
  onBranch(c);
  put(join(c.dir, "src/app.js"), "2\n");
  c.git("commit", "-q", "-am", "change");
  const r = gate(c.dir);
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["a", "b"]);
});

test("path gate: the record holds the tree, the base and the scope", () => {
  // A partial run.
  let c = scoped();
  onBranch(c);
  c.save("extension/a.js");
  assert.equal(gate(c.dir).status, 0);
  assert.equal(record(c), `${c.git("rev-parse", "HEAD^{tree}")} ${c.base} partial`);
  // Every check, asked for.
  assert.equal(gate(c.dir, ["--all"]).status, 0);
  assert.equal(record(c), `${c.git("rev-parse", "HEAD^{tree}")} ${c.base} all`);
  // Every check, as no file changed: the base is HEAD.
  c = scoped();
  assert.equal(gate(c.dir).status, 0);
  assert.equal(record(c), `${c.git("rev-parse", "HEAD^{tree}")} ${c.base} all`);
});

// ---- the hook and the scope of a recorded pass ----

/** A scoped checkout pushed to a bare origin, with the hook installed. Each check logs "<name> base=<GATE_BASE>". */
function scopedPushable() {
  const c = scoped((log, n) => `\`echo "${n} base=$GATE_BASE" >> '${log}'\``);
  const remote = join(dirname(c.dir), "remote.git");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", remote], { env: ENV });
  c.git("remote", "add", "origin", remote);
  c.git("push", "-q", "origin", "main");
  execFileSync(join(c.dir, "scripts/install-hook.sh"), { cwd: c.dir, env: ENV });
  c.remote = () => execFileSync("git", ["-C", remote, "rev-parse", "main"], { env: ENV, encoding: "utf8" }).trim();
  c.push = () => {
    const r = spawnSync("git", ["-C", c.dir, "push", "-q", "origin", "main"], { env: ENV, encoding: "utf8" });
    return { status: r.status, out: r.stdout + r.stderr };
  };
  c.setRecord = (text) => writeFileSync(resolve(c.dir, c.git("rev-parse", "--git-path", "gate-passed")), `${text}\n`);
  return c;
}

test("path hook: with no record the hook runs the gate with GATE_BASE set to the remote main", () => {
  const c = scopedPushable();
  const before = c.remote();
  const sha = c.save("extension/a.js");
  const r = c.push();
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), [`ext base=${before}`]);
  assert.equal(c.remote(), sha);
});

test("path hook: a partial pass whose base is the remote main lets the push through with no check", () => {
  const c = scopedPushable();
  const sha = c.save("extension/a.js");
  assert.equal(gate(c.dir).status, 0);
  assert.equal(record(c), `${c.git("rev-parse", "HEAD^{tree}")} ${c.remote()} partial`);
  rmSync(c.log);
  const r = c.push();
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), []);
  assert.equal(c.remote(), sha);
});

test("path hook: a partial pass on another base: the hook runs the gate again on the remote main", () => {
  const c = scopedPushable();
  const before = c.remote();
  const first = c.git("rev-list", "--max-parents=0", "HEAD");
  const sha = c.save("extension/a.js");
  c.setRecord(`${c.git("rev-parse", "HEAD^{tree}")} ${first} partial`);
  const r = c.push();
  assert.equal(r.status, 0, r.out);
  assert.deepEqual(c.ran(), [`ext base=${before}`]);
  assert.equal(c.remote(), sha);
});

test("path hook: an all pass on any base, and an old record with only a tree, let the push through with no check", () => {
  for (const scope of ["all", "old"]) {
    const c = scopedPushable();
    const first = c.git("rev-list", "--max-parents=0", "HEAD");
    const sha = c.save("extension/a.js");
    const tree = c.git("rev-parse", "HEAD^{tree}");
    c.setRecord(scope === "all" ? `${tree} ${first} all` : tree);
    const r = c.push();
    assert.equal(r.status, 0, r.out);
    assert.deepEqual(c.ran(), [], scope);
    assert.equal(c.remote(), sha);
  }
});

test("path hook: a push to main that changes only .claude/factory/config.md runs the gate", () => {
  const c = pushable(false);
  const before = c.remote();
  const cfg = join(c.dir, ".claude/factory/config.md");
  c.commit(".claude/factory/config.md", `${readFileSync(cfg, "utf8")}\n# a change\n`);
  const r = c.push("main");
  assert.notEqual(r.status, 0, r.out);
  assert.deepEqual(c.ran(), ["a"]);
  assert.equal(c.remote(), before);
});

// ---- the real Gate table ----

test("real gate table: real paths select the right checks", () => {
  const c = checkout(null);
  // The real config.md, with each check's command replaced by one that logs the check's name.
  let on = false;
  let n = 0;
  const real = readFileSync(resolve(import.meta.dirname, "../.claude/factory/config.md"), "utf8").split("\n").map((line) => {
    if (line.startsWith("## ")) on = /^## Gate\s*$/.test(line);
    if (!on || !line.startsWith("|") || ++n <= 2) return line;
    const cells = line.split("|");
    cells[2] = ` ${logCmd(c.log, cells[1].trim().replaceAll(" ", "_"))} `;
    return cells.join("|");
  });
  put(join(c.dir, ".claude/factory/config.md"), real.join("\n"));
  c.git("add", ".");
  c.git("commit", "-q", "-m", "config");
  c.base = c.git("rev-parse", "HEAD");
  onBranch(c);
  const every = ["app_builds", "Rust_tests", "clippy", "frontend_types", "unit_tests", "extension_tests", "UI_tests"];
  const runs = (file) => {
    put(join(c.dir, file), "x\n");
    c.git("add", ".");
    c.git("commit", "-q", "-m", file);
    rmSync(c.log, { force: true });
    const r = gate(c.dir);
    assert.equal(r.status, 0, r.out);
    c.git("reset", "-q", "--hard", c.base);
    return c.ran();
  };
  assert.deepEqual(runs("tests/extension/protocol.json"), ["Rust_tests", "clippy", "extension_tests"]);
  const lib = runs("src-tauri/src/lib.rs");
  for (const check of ["app_builds", "Rust_tests", "clippy", "unit_tests"]) assert.ok(lib.includes(check), `src-tauri/src/lib.rs: ${check}`);
  const fixture = runs("tests/pill-fixture.ts");
  for (const check of ["frontend_types", "UI_tests"]) assert.ok(fixture.includes(check), `tests/pill-fixture.ts: ${check}`);
  assert.deepEqual(runs("scripts/warm-build.sh"), ["unit_tests"]);
  assert.deepEqual(runs(".claude/skills/factory/formats/ledger.md"), ["unit_tests"]);
  assert.deepEqual(runs("package.json"), every);
});
