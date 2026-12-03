#!/bin/sh
# The script is JavaScript below line 4, run by node (a repo tool; mise pins it).
SELF_DIR="$(cd "$(dirname "$0")" && pwd)"; SELF="$SELF_DIR/$(basename "$0")"; export SELF_DIR SELF; exec node --input-type=commonjs -e "$(sed '1,4d' "$0")" -- "$@"
// One-time move for job #424 (spec.md, steps 16 to 18): .scratch/factory/ -> factory/state/, then the
// migration.md deletions, in the main checkout (found with git rev-parse --git-common-dir), wherever this is run from.
// Usage: apply.sh               dry run: prints every move and deletion, changes nothing
//        apply.sh --apply       does it (only after the owner's second approval line in events.md)
//        apply.sh --self-test   runs the cases on temporary folders; touches nothing real
// Env (self-test only): APPLY_MAIN, APPLY_PACK, APPLY_PORT, APPLY_PAUSE_MS, APPLY_KILL_AFTER.
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto'), http = require('http');
const { execFileSync, execFile } = require('child_process');

const args = process.argv.slice(1);
const PACK = process.env.APPLY_PACK || process.env.SELF_DIR;
const REPO = path.resolve(process.env.SELF_DIR, '../../..');
const MAIN = process.env.APPLY_MAIN || path.dirname(execFileSync('git', ['-C', process.env.SELF_DIR, 'rev-parse', '--path-format=absolute', '--git-common-dir']).toString().trim());
const PORT = +(process.env.APPLY_PORT || (/^port:\s*(\d+)/m.exec(fs.readFileSync(path.join(REPO, '.claude/factory/config.md'), 'utf8')) || [])[1] || 4317);
const OLD = path.join(MAIN, '.scratch'), NEW = path.join(MAIN, 'factory/state');
const LOCK = path.join(MAIN, '.git', 'factory-424-apply.lock'); // in the git folder: never moved, never in the tree
const JUDGED = ['local-ai', 'myna', 'research', 'factory']; // folders whose every file needs a row or a move (step 16)

const sha = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const rel = (f) => path.relative(MAIN, f);
const isFile = (f) => { try { return fs.lstatSync(f).isFile(); } catch { return false; } };
const isDir = (f) => { try { return fs.lstatSync(f).isDirectory(); } catch { return false; } };
const ls = (d) => (isDir(d) ? fs.readdirSync(d) : []);
/** Every file under `d`, never inside node_modules/ (Q15). */
const walk = (d) => ls(d).flatMap((n) => (n === 'node_modules' ? [] : isDir(path.join(d, n)) ? walk(path.join(d, n)) : [path.join(d, n)]));

// ---------- the plan: read from disk now, every step re-checked right before it acts (P1) ----------

function rows() {
  const out = new Map();
  let text = '';
  try { text = fs.readFileSync(path.join(PACK, 'migration.md'), 'utf8'); } catch { return out; }
  for (const l of text.split('\n')) {
    const c = l.split('|').map((s) => s.trim().replace(/^`|`$/g, ''));
    if (c.length >= 5 && ['wiki', 'delete', 'keep'].includes(c[2])) out.set(c[1], c[2]);
  }
  return out;
}
function hashes() {
  const out = new Map();
  try { for (const l of fs.readFileSync(path.join(PACK, 'migration.sha256'), 'utf8').split('\n')) { const m = /^([0-9a-f]{64}) [ *](.+)$/.exec(l); if (m) out.set(m[2], m[1]); } } catch {}
  return out;
}

function plan() {
  const moves = [];
  const fac = path.join(OLD, 'factory');
  // A job folder holds a state.md, or was half moved by a killed run (its folder already exists in factory/state/).
  for (const id of ls(fac)) {
    const d = path.join(fac, id);
    if (id !== 'otel' && isDir(d) && (isFile(path.join(d, 'state.md')) || isDir(path.join(NEW, id)))) for (const f of walk(d)) if (path.basename(f) !== '.DS_Store') moves.push([f, path.join(NEW, path.relative(fac, f))]);
  }
  if (isFile(path.join(fac, 'main.md'))) moves.push([path.join(fac, 'main.md'), path.join(NEW, 'main.md')]);
  for (const f of walk(path.join(fac, 'otel'))) if (path.basename(f) !== '.DS_Store') moves.push([f, path.join(NEW, 'otel', path.relative(path.join(fac, 'otel'), f))]);
  const moving = new Set(moves.map(([s]) => s));
  const want = hashes(), act = rows();
  const deletes = [], left = [];
  for (const top of JUDGED) for (const f of walk(path.join(OLD, top))) {
    const r = path.relative(OLD, f);
    if (moving.has(f) || path.basename(f) === '.DS_Store') continue;
    if (!['wiki', 'delete'].includes(act.get(r))) left.push([f, 'no row in migration.md']);
    else if (sha(f) !== want.get(r)) left.push([f, 'changed since migration.sha256']);
    else deletes.push(f);
  }
  return { moves, deletes, left };
}

// ---------- moves ----------

/** Move one file without ever overwriting. Returns a reason when it is left where it is. */
function move(src, dst, dry) {
  if (!isFile(src)) return null; // gone since the plan
  const a = fs.lstatSync(src);
  if (isFile(dst)) {
    const b = fs.lstatSync(dst);
    if (a.ino === b.ino && a.dev === b.dev) { if (!dry) fs.unlinkSync(src); return null; } // a killed run's link: finish it
    if (!src.endsWith('.jsonl')) return 'destination exists';
    const old = fs.readFileSync(src, 'utf8'), cur = fs.readFileSync(dst, 'utf8');
    if (dry) return console.log(`merge  ${rel(src)} -> ${rel(dst)}`), null;
    if (!cur.startsWith(old)) { // not merged yet: old lines first, written beside it and renamed into place
      const tmp = `${dst}.tmp-424`;
      fs.writeFileSync(tmp, old + (old && !old.endsWith('\n') ? '\n' : '') + cur);
      fs.renameSync(tmp, dst);
    }
    fs.unlinkSync(src);
    return null;
  }
  if (fs.existsSync(dst)) return 'destination exists';
  if (dry) return console.log(`move   ${rel(src)} -> ${rel(dst)}`), null;
  fs.mkdirSync(path.dirname(dst), { recursive: true });
  fs.linkSync(src, dst); // fails if dst exists, so nothing is overwritten
  fs.unlinkSync(src);
  return null;
}

/** Remove folders left empty (a lone .DS_Store counts as empty; a node_modules/ never does), bottom up. */
function prune(d, dry) {
  if (!isDir(d)) return true;
  let empty = true;
  for (const n of ls(d)) {
    const p = path.join(d, n);
    if (n === 'node_modules' || (isDir(p) ? !prune(p, dry) : n !== '.DS_Store')) empty = false;
  }
  if (empty && !dry) fs.rmSync(d, { recursive: true }); // only .DS_Store files and empty folders are left in it
  return empty;
}

// ---------- lock (P1): one --apply at a time, released on every exit, never taken over ----------

let held = false;
function lock() {
  try { fs.mkdirSync(LOCK); } catch {
    let pid = null; try { pid = +fs.readFileSync(path.join(LOCK, 'pid'), 'utf8'); } catch {}
    let alive = false; try { if (pid) process.kill(pid, 0), (alive = true); } catch {}
    console.error(`${alive ? `another apply is running (pid ${pid})` : 'a lock is left by a run that is no longer running'}; nothing was changed.`);
    console.error(`If no apply is running, delete ${LOCK} and run again.`);
    return false;
  }
  held = true;
  fs.writeFileSync(path.join(LOCK, 'pid'), String(process.pid));
  process.on('exit', () => held && fs.rmSync(LOCK, { recursive: true, force: true }));
  for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(s, () => process.exit(128 + os.constants.signals[s]));
  return true;
}

function dashboardUp() {
  return new Promise((resolve) => {
    const req = http.get({ host: 'localhost', port: PORT, path: '/api/health', timeout: 2000 }, (res) => (res.resume(), resolve(res.statusCode === 200)));
    req.on('error', () => resolve(false));
    req.on('timeout', () => (req.destroy(), resolve(false)));
  });
}

async function main() {
  const dry = args[0] !== '--apply';
  if (args[0] && dry) return console.error('usage: apply.sh [--apply | --self-test]'), 64;
  if (!dry) {
    if (await dashboardUp()) return console.error(`The factory dashboard answers on localhost:${PORT}. Stop the dashboard, then run --apply again. Nothing was changed.`), 1;
    if (!lock()) return 2;
    if (process.env.APPLY_PAUSE_MS) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, +process.env.APPLY_PAUSE_MS);
  }
  const { moves, deletes, left } = plan();
  for (const [src, dst] of moves) { const why = move(src, dst, dry); if (why) left.push([src, `${why}: ${rel(dst)}`]); }
  if (process.env.APPLY_KILL_AFTER === 'moves') process.kill(process.pid, 'SIGKILL');
  const want = hashes();
  for (const f of deletes) {
    if (!isFile(f)) continue; // a row whose file is already gone
    if (sha(f) !== want.get(path.relative(OLD, f))) { left.push([f, 'changed since migration.sha256']); continue; } // re-checked right before the delete
    if (dry) console.log(`delete ${rel(f)}`); else fs.unlinkSync(f);
  }
  if (!dry) for (const top of JUDGED) prune(path.join(OLD, top), false);
  for (const [f, why] of left) console.log(`left   ${rel(f)} (${why})`);
  if (!moves.length && !deletes.length && !left.length) console.log('nothing to do');
  else if (dry) console.log(`dry run: ${moves.length} to move, ${deletes.length} to delete, ${left.length} left. Nothing was changed; run with --apply to do it.`);
  return left.length ? 1 : 0;
}

// ---------- self-test ----------

async function selfTest() {
  const tmp = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'apply-424-')));
  let pass = 0, fail = 0;
  const ok = (name, cond) => (cond ? pass++ : fail++, console.log(`${cond ? 'ok  ' : 'FAIL'} ${name}`));
  const put = (root, f, text) => (fs.mkdirSync(path.dirname(path.join(root, f)), { recursive: true }), fs.writeFileSync(path.join(root, f), text));
  const snap = (root) => Object.fromEntries(['.scratch', 'factory/state'].flatMap((d) => (function all(x) { return ls(x).flatMap((n) => (isDir(path.join(x, n)) ? all(path.join(x, n)) : [path.join(x, n)])); })(path.join(root, d))).map((f) => [path.relative(root, f), sha(f)]));
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  // A free port with nothing on it, so the dashboard check finds no dashboard.
  const freePort = await new Promise((r) => { const s = http.createServer().listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => r(p)); }); });
  let n = 0;
  /** A main checkout and a pack. rows: path -> action; files: path under .scratch -> text. */
  function fixture({ files = {}, state = {}, rowsFor = null } = {}) {
    const root = path.join(tmp, `case-${++n}`), main = path.join(root, 'main'), pack = path.join(root, 'pack');
    fs.mkdirSync(path.join(main, '.git'), { recursive: true });
    fs.mkdirSync(pack, { recursive: true });
    const base = {
      'factory/258/state.md': 'id: 258\n', 'factory/258/apply.log': 'log\n', 'factory/258/before.json': '{}\n', 'factory/258/report.md': 'r\n',
      'factory/7/state.md': 'id: 7\n', 'factory/7/handoff.md': 'h\n', 'factory/main.md': 'broken: false\n', 'factory/otel/s1.jsonl': '{"a":1}\n',
      'factory/design.md': 'design\n', 'research/n.md': 'note\n', 'local-ai/issues/01-a.md': 'a\n', 'local-ai/live/12/or.py': 'py\n',
      'myna/stories/01-b.md': 'b\n', 'myna/stories/.DS_Store': 'ds', 'echo-bleed/x.sh': 'keep\n', 'trials/t.md': 'trial\n', ...files,
    };
    for (const [f, t] of Object.entries(base)) if (t !== undefined) put(path.join(main, '.scratch'), f, t);
    for (const [f, t] of Object.entries(state)) put(path.join(main, 'factory/state'), f, t);
    const act = rowsFor || { 'factory/design.md': 'wiki', 'research/n.md': 'wiki', 'local-ai/issues/01-a.md': 'delete', 'local-ai/live/12/or.py': 'delete', 'myna/stories/01-b.md': 'delete' };
    const table = ['| Path | Action | Note |', '|---|---|---|', ...Object.entries(act).map(([p, a]) => `| \`${p}\` | ${a} | x |`), '| `echo-bleed/` | keep | tmp |', '| `trials/` | keep | tmp |'];
    fs.writeFileSync(path.join(pack, 'migration.md'), `# Migration\n\n${table.join('\n')}\n`);
    fs.writeFileSync(path.join(pack, 'migration.sha256'), Object.entries(act).filter(([p]) => isFile(path.join(main, '.scratch', p))).map(([p]) => `${sha(path.join(main, '.scratch', p))}  ${p}`).join('\n') + '\n');
    return { main, pack };
  }
  const run = (fx, flag, env = {}) => new Promise((resolve) => {
    const a = flag ? [flag] : [];
    execFile(process.env.SELF, a, { env: { ...process.env, APPLY_MAIN: fx.main, APPLY_PACK: fx.pack, APPLY_PORT: String(freePort), ...env } }, (err, stdout, stderr) =>
      resolve({ code: err ? (err.code ?? null) : 0, signal: err?.signal ?? null, out: stdout + stderr }));
  });
  const has = (fx, f) => fs.existsSync(path.join(fx.main, f));
  const read = (fx, f) => fs.readFileSync(path.join(fx.main, f), 'utf8');
  const lockOf = (fx) => path.join(fx.main, '.git', 'factory-424-apply.lock');
  const STATE_FILES = ['258/state.md', '258/apply.log', '258/before.json', '258/report.md', '7/state.md', '7/handoff.md', 'main.md', 'otel/s1.jsonl'];

  try {
    // AC29: the dry run prints one line per move and deletion and changes nothing.
    let fx = fixture();
    let before = snap(fx.main);
    let r = await run(fx);
    const lines = r.out.split('\n');
    ok('AC29 dry run: one line per move (8) and deletion (5), exit 0', r.code === 0 && lines.filter((l) => l.startsWith('move ')).length === 8 && lines.filter((l) => l.startsWith('delete ')).length === 5);
    ok('AC29 dry run: every file under both folders unchanged (paths and hashes)', same(before, snap(fx.main)));

    // AC30, AC31, AC43 (.DS_Store): --apply moves the state, deletes the rows, keeps the keep folders.
    r = await run(fx, '--apply');
    const after = snap(fx.main);
    ok('AC30 every state file is at factory/state/ with the same hash, exit 0', r.code === 0 && STATE_FILES.every((f) => after[`factory/state/${f}`] === before[`.scratch/factory/${f}`]));
    ok('AC30 .scratch/factory/ is gone', !has(fx, '.scratch/factory'));
    ok('AC31 every wiki and delete row with an unchanged hash is gone', ['research/n.md', 'local-ai/issues/01-a.md', 'local-ai/live/12/or.py', 'myna/stories/01-b.md'].every((f) => !has(fx, `.scratch/${f}`)));
    ok('AC31 keep folders have the same files and hashes', same(Object.entries(after).filter(([k]) => /^\.scratch\/(echo-bleed|trials)\//.test(k)), Object.entries(before).filter(([k]) => /^\.scratch\/(echo-bleed|trials)\//.test(k))) && has(fx, '.scratch/trials/t.md'));
    ok('AC43 a folder holding only rowed files and a .DS_Store is removed', !has(fx, '.scratch/myna') && !has(fx, '.scratch/local-ai') && !has(fx, '.scratch/research'));
    ok('lock released after a run', !fs.existsSync(lockOf(fx)));

    // AC35: a second --apply finds nothing to do; so does one on a checkout with no .scratch/.
    r = await run(fx, '--apply');
    ok('AC35 a second --apply prints nothing to do and exits 0', r.code === 0 && /nothing to do/.test(r.out) && same(after, snap(fx.main)));
    const bare = { main: path.join(tmp, 'bare'), pack: fx.pack };
    fs.mkdirSync(path.join(bare.main, '.git'), { recursive: true });
    r = await run(bare, '--apply');
    ok('AC35 --apply on a checkout with no .scratch/ exits 0 with nothing to do', r.code === 0 && /nothing to do/.test(r.out));

    // AC32: a file with no row and a listed file edited since are left and named; the rest is done.
    fx = fixture();
    put(path.join(fx.main, '.scratch'), 'local-ai/issues/99-new.md', 'new\n');
    put(path.join(fx.main, '.scratch'), 'myna/stories/01-b.md', 'edited\n');
    r = await run(fx, '--apply');
    ok('AC32 both left and named, exit non-zero', r.code !== 0 && has(fx, '.scratch/local-ai/issues/99-new.md') && read(fx, '.scratch/myna/stories/01-b.md') === 'edited\n' && /left +\.scratch\/local-ai\/issues\/99-new\.md \(no row/.test(r.out) && /left +\.scratch\/myna\/stories\/01-b\.md \(changed/.test(r.out));
    ok('AC32 the other moves and deletions are done', !has(fx, '.scratch/factory') && has(fx, 'factory/state/7/handoff.md') && !has(fx, '.scratch/local-ai/issues/01-a.md') && !has(fx, '.scratch/research'));

    // AC33: an existing state.md is never overwritten; a .jsonl on both sides becomes one file, old lines first.
    fx = fixture({ files: { 'factory/9/state.md': 'old 9\n' }, state: { '9/state.md': 'new 9\n', 'otel/s1.jsonl': '{"b":2}\n' } });
    r = await run(fx, '--apply');
    ok('AC33 both state.md files as they were, path named, exit non-zero', r.code !== 0 && read(fx, '.scratch/factory/9/state.md') === 'old 9\n' && read(fx, 'factory/state/9/state.md') === 'new 9\n' && /left +\.scratch\/factory\/9\/state\.md \(destination exists: factory\/state\/9\/state\.md\)/.test(r.out));
    ok('AC33 s1.jsonl holds the old lines then its own, the old file is gone', read(fx, 'factory/state/otel/s1.jsonl') === '{"a":1}\n{"b":2}\n' && !has(fx, '.scratch/factory/otel/s1.jsonl'));

    // AC34: a dashboard answering 200 on /api/health stops --apply before any change.
    fx = fixture();
    before = snap(fx.main);
    const dash = http.createServer((q, s) => s.end(q.url === '/api/health' ? '{"ok":true}' : ''));
    await new Promise((res) => dash.listen(0, 'localhost', res));
    r = await run(fx, '--apply', { APPLY_PORT: String(dash.address().port) });
    dash.close();
    ok('AC34 dashboard up: nothing changed, non-zero, says to stop the dashboard', r.code !== 0 && same(before, snap(fx.main)) && /Stop the dashboard/.test(r.out) && !fs.existsSync(lockOf(fx)));

    // AC34: a second --apply while one holds the lock changes nothing and exits non-zero.
    const first = run(fx, '--apply', { APPLY_PAUSE_MS: '1500' });
    for (let i = 0; i < 100 && !fs.existsSync(lockOf(fx)); i++) await new Promise((res) => setTimeout(res, 20));
    const midway = snap(fx.main);
    r = await run(fx, '--apply');
    ok('AC34 concurrent run: refused, non-zero, nothing changed by it', r.code !== 0 && /another apply is running/.test(r.out) && same(midway, before));
    r = await first;
    ok('AC34 the first run still completes and releases the lock', r.code === 0 && !has(fx, '.scratch/factory') && !fs.existsSync(lockOf(fx)));

    // AC41: killed after the moves, the lock stays; once deleted, a re-run finishes and loses nothing.
    fx = fixture({ files: { 'factory/otel/s2.jsonl': '{"c":3}\n' }, state: { 'otel/s2.jsonl': '{"c":3}\n{"d":4}\n' } });
    before = snap(fx.main);
    r = await run(fx, '--apply', { APPLY_KILL_AFTER: 'moves' });
    ok('AC41 killed after the moves: the lock is left', r.signal === 'SIGKILL' && fs.existsSync(lockOf(fx)));
    // AC42: a lock left by a run that is no longer running is never taken over.
    const mid = snap(fx.main);
    r = await run(fx, '--apply');
    ok('AC42 stale lock: nothing changed, non-zero, prints the lock path and how to clear it', r.code !== 0 && same(mid, snap(fx.main)) && r.out.includes(lockOf(fx)) && /delete .* and run again/.test(r.out) && /no longer running/.test(r.out));
    fs.rmSync(lockOf(fx), { recursive: true }); // what the owner does by hand
    r = await run(fx, '--apply');
    const done = snap(fx.main);
    ok('AC41 the re-run exits 0', r.code === 0);
    ok('AC41 every source file is at its destination with the same hash, or deleted by its row', STATE_FILES.every((f) => done[`factory/state/${f}`] === before[`.scratch/factory/${f}`]) && Object.keys(before).filter((k) => /^\.scratch\/(local-ai|myna|research|factory)\//.test(k)).every((k) => !(k in done)));
    ok('AC41 a destination that already starts with the old lines is left byte-identical and the old file removed', done['factory/state/otel/s2.jsonl'] === before['factory/state/otel/s2.jsonl'] && !has(fx, '.scratch/factory/otel/s2.jsonl'));

    // A killed run between the link and the unlink of one file: the re-run finishes that move.
    fx = fixture();
    fs.mkdirSync(path.join(fx.main, 'factory/state/7'), { recursive: true });
    fs.linkSync(path.join(fx.main, '.scratch/factory/7/state.md'), path.join(fx.main, 'factory/state/7/state.md'));
    r = await run(fx, '--apply');
    ok('a half-done link is finished, not reported as a conflict', r.code === 0 && !has(fx, '.scratch/factory') && read(fx, 'factory/state/7/state.md') === 'id: 7\n');

    // AC43: node_modules/ is never touched and changes nothing in the exit code; a row whose file is gone is skipped.
    fx = fixture({ files: { 'research/node_modules/p/index.js': 'nm\n', 'local-ai/issues/01-a.md': undefined } });
    const nm = sha(path.join(fx.main, '.scratch/research/node_modules/p/index.js'));
    r = await run(fx, '--apply');
    ok('AC43 node_modules/ kept with the same files, exit 0, not named', r.code === 0 && sha(path.join(fx.main, '.scratch/research/node_modules/p/index.js')) === nm && !/node_modules/.test(r.out) && !has(fx, '.scratch/research/n.md'));
    ok('a row whose file is already gone is skipped without an error', r.code === 0 && !/01-a\.md/.test(r.out));
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  console.log(`self-test: ${pass} passed, ${fail} failed: ${fail ? 'FAIL' : 'PASS'}`);
  return fail === 0;
}

// Last, so every top-level binding (the lock's `held`) is initialised before main() runs.
if (args[0] === '--self-test') selfTest().then((ok) => process.exit(ok ? 0 : 1));
else main().then((code) => process.exit(code));
