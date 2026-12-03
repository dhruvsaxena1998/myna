#!/bin/sh
# The script is JavaScript below line 4, run by node (a repo tool; mise pins it).
SELF_DIR="$(cd "$(dirname "$0")" && pwd)" exec node --input-type=commonjs -e "$(sed '1,4d' "$0")" -- "$@"
// Leak check for job #258 (spec.md, "Public text and the leak check").
// Usage: leak-check.sh [--self-test] [path ...]
//   No paths: scans this pack folder (minus its own two scripts and migration/sources.sha256) and docs/wiki/.
//   Exit 0 when clean, 1 on any hit. Output names file, line and class, never the matched text.
// Env: LEAK_MAIN overrides the main checkout (where .env.local and .secrets/ are read);
//      LEAK_NAMES overrides the file holding the Names table (default: <pack>/migration.md).
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto');
const { execFileSync } = require('child_process');

const PACK = process.env.SELF_DIR;
const REPO = path.resolve(PACK, '..', '..', '..');
const SKIP = new Set(['apply.sh', 'leak-check.sh', path.join('migration', 'sources.sha256')].map(p => path.join(PACK, p)));
// Let through: written here, listed under "Calls for the owner" in migration.md.
const ALLOW = [/git@github\.com/g];

const sha = s => crypto.createHash('sha256').update(s).digest('hex');

function mainCheckout() {
  if (process.env.LEAK_MAIN) return process.env.LEAK_MAIN;
  const common = execFileSync('git', ['-C', PACK, 'rev-parse', '--path-format=absolute', '--git-common-dir']).toString().trim();
  return path.dirname(common);
}

// Class 4 needles: values from .env.local and lines of files under .secrets/. Never printed.
function secretNeedles(main) {
  const out = [];
  try {
    for (const l of fs.readFileSync(path.join(main, '.env.local'), 'utf8').split('\n')) {
      const m = l.match(/^\s*(?:export\s+)?[A-Za-z_][A-Za-z0-9_]*\s*=\s*(.*)$/);
      if (!m) continue;
      const v = m[1].trim().replace(/^['"]|['"]$/g, '');
      if (v.length >= 6) out.push(v);
    }
  } catch {}
  const walk = d => { let es = []; try { es = fs.readdirSync(d, { withFileTypes: true }); } catch {} for (const e of es) { const p = path.join(d, e.name); if (e.isDirectory()) walk(p); else { const t = fs.readFileSync(p, 'utf8'); if (t.trim().length >= 8) out.push(t.trim()); for (const l of t.split('\n')) { const s = l.trim(); if (s.length >= 12 && !/^-----(BEGIN|END)/.test(s)) out.push(s); } } } };
  walk(path.join(main, '.secrets'));
  return [...new Set(out)];
}

// Class 5: Names rows marked `removed`. The name itself is never written: its cell is `sha256:<hex of the lowercased name>`.
function removedNames(namesFile) {
  const set = new Set();
  let t = '';
  try { t = fs.readFileSync(namesFile, 'utf8'); } catch { return set; }
  const sec = t.split(/^## /m).find(s => s.startsWith('Names'));
  if (!sec) return set;
  for (const l of sec.split('\n')) {
    if (!/\|\s*removed\s*\|?\s*$/.test(l)) continue;
    const m = l.match(/sha256:([0-9a-f]{64})/);
    if (m) set.add(m[1]);
  }
  return set;
}

function entropy(s) {
  const f = {}; for (const c of s) f[c] = (f[c] || 0) + 1;
  return Object.values(f).reduce((e, n) => e - (n / s.length) * Math.log2(n / s.length), 0);
}

const KEY_PATTERNS = [
  /(?<![A-Za-z0-9-])sk-(?:ant-|or-v1-|proj-)?[A-Za-z0-9_-]{20,}/, /gh[pousr]_[A-Za-z0-9]{30,}/, /github_pat_[A-Za-z0-9_]{30,}/,
  /xox[abprs]-[A-Za-z0-9-]{10,}/, /AKIA[0-9A-Z]{16}/, /AIza[0-9A-Za-z_-]{35}/, /hf_[A-Za-z0-9]{30,}/,
  /glpat-[A-Za-z0-9_-]{20,}/, /-----BEGIN [A-Z ]*PRIVATE KEY-----/, /dg_[A-Za-z0-9]{30,}/,
];

function scanText(text, ctx) {
  const hits = [];
  for (const re of ALLOW) text = text.replace(re, m => ' '.repeat(m.length));
  const lines = text.split('\n');
  const lower = text.toLowerCase();
  const lineOf = i => text.slice(0, i).split('\n').length;
  lines.forEach((l, i) => {
    const n = i + 1;
    if (/\/(?:Users|home)\/[^\s/`'")\]]+/.test(l) || (ctx.homeName && l.includes(ctx.homeName))) hits.push([n, 1, 'local absolute path']);
    if (/[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/.test(l)) hits.push([n, 2, 'email address']);
    if (KEY_PATTERNS.some(re => re.test(l))) hits.push([n, 3, 'key or token prefix']);
    else for (const tok of l.replace(/https?:\/\/\S+/g, '').match(/[A-Za-z0-9+/_=-]{32,}/g) || []) { // link paths and commit hashes are not secrets
      if (/[a-z]/.test(tok) && /[A-Z]/.test(tok) && /[0-9]/.test(tok) && entropy(tok) > 4.5) { hits.push([n, 3, 'high-entropy string']); break; }
    }
  });
  for (const v of ctx.secrets) { let i = -1; while ((i = text.indexOf(v, i + 1)) !== -1) hits.push([lineOf(i), 4, 'value from .env.local or .secrets/']); }
  if (ctx.removed.size) {
    const words = []; const re = /[\p{L}\p{N}'’-]+/gu; let m;
    while ((m = re.exec(lower))) words.push([m[0], m.index]);
    for (let i = 0; i < words.length; i++) for (let k = 1; k <= 3 && i + k <= words.length; k++) {
      const g = words.slice(i, i + k).map(w => w[0]).join(' ');
      if (ctx.removed.has(sha(g))) hits.push([lineOf(words[i][1]), 5, 'name marked removed']);
    }
  }
  return hits;
}

function files(p) {
  const st = fs.statSync(p);
  if (!st.isDirectory()) return SKIP.has(path.resolve(p)) ? [] : [p];
  return fs.readdirSync(p, { withFileTypes: true }).flatMap(e => e.name === '.DS_Store' ? [] : files(path.join(p, e.name)));
}

function run(targets, ctx, base = REPO) {
  let n = 0;
  for (const f of targets.flatMap(files)) {
    const buf = fs.readFileSync(f);
    if (buf.includes(0)) continue; // binary
    for (const [line, cls, what] of scanText(buf.toString('utf8'), ctx)) { console.log(`${path.relative(base, f)}:${line}: class ${cls} (${what})`); n++; }
  }
  return n;
}

function context(main, namesFile) {
  return { homeName: path.basename(process.env.HOME || os.homedir()), secrets: secretNeedles(main), removed: removedNames(namesFile) };
}

function selfTest() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'leak-selftest-'));
  const main = path.join(dir, 'main'); fs.mkdirSync(path.join(main, '.secrets'), { recursive: true });
  const secret = 'Zq' + crypto.randomBytes(9).toString('hex');
  fs.writeFileSync(path.join(main, '.env.local'), `SOME_KEY=${secret}\n`);
  fs.writeFileSync(path.join(main, '.secrets', 'k'), 'secretline-' + secret.split('').reverse().join('') + '\n');
  const names = path.join(dir, 'names.md');
  fs.writeFileSync(names, `## Names\n\n| Name | What | Where public |\n|---|---|---|\n| sha256:${sha('jane roe')} | person | removed |\n`);
  const home = path.basename(process.env.HOME || os.homedir());
  const seeded = path.join(dir, 'seeded.md');
  const fakeKey = 'sk-' + 'ant-' + 'A'.repeat(24);
  fs.writeFileSync(seeded, [`path /Users/${home}/x`, 'mail someone@example.org', `key ${fakeKey}`, `env ${secret}`, `sec secretline-${secret.split('').reverse().join('')}`, 'met Jane Roe today', 'clean git@github.com line'].join('\n'));
  const clean = path.join(dir, 'clean.md');
  fs.writeFileSync(clean, 'nothing here but git@github.com and ~/Library/Application Support/Myna\n');
  const ctx = context(main, names);
  const lines = []; const log = console.log; console.log = s => lines.push(s);
  const nSeeded = run([seeded], ctx, dir), nClean = run([clean], ctx, dir);
  console.log = log;
  const out = lines.join('\n');
  const classes = [1, 2, 3, 4, 5].filter(c => out.includes(`class ${c} `));
  const leaked = [secret, fakeKey, 'Jane', 'someone@'].filter(s => out.includes(s));
  fs.rmSync(dir, { recursive: true, force: true });
  console.log(out);
  const ok = nSeeded > 0 && classes.length === 5 && nClean === 0 && leaked.length === 0;
  console.log(`self-test: seeded hits ${nSeeded}, classes reported ${classes.join(',')}, clean-file hits ${nClean}, matched values printed ${leaked.length}: ${ok ? 'PASS' : 'FAIL'}`);
  return ok;
}

const args = process.argv.slice(1);
if (args[0] === '--self-test') process.exit(selfTest() ? 0 : 1);
const targets = args.length ? args : [PACK, path.join(REPO, 'docs', 'wiki')].filter(fs.existsSync);
const ctx = context(mainCheckout(), process.env.LEAK_NAMES || path.join(PACK, 'migration.md'));
const n = run(targets, ctx);
console.log(n ? `leak-check: ${n} hit(s)` : `leak-check: clean (${targets.flatMap(files).length} files)`);
process.exit(n ? 1 : 0);
