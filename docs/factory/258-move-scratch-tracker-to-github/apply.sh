#!/bin/sh
# The script is JavaScript below line 4, run by node (a repo tool; mise pins it).
SELF_DIR="$(cd "$(dirname "$0")" && pwd)"; SELF="$SELF_DIR/$(basename "$0")"; export SELF_DIR SELF; exec node --input-type=commonjs -e "$(sed '1,4d' "$0")" -- "$@"
// Apply for job #258 (spec.md, "apply.sh"). Reads migration.md and migration/ in this pack.
// Usage: apply.sh            dry run: prints every call and deletion, changes nothing
//        apply.sh --apply    does it (only after the owner's approval line in events.md)
//        apply.sh --self-test  runs both against a stub gh and temporary copies; touches nothing real
// Env (tests): APPLY_PACK, APPLY_MAIN, APPLY_GH, APPLY_REPO_DIR, APPLY_BRANCH, APPLY_STATE_DIR, APPLY_PAUSE_MS.
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto');
const { execFileSync, spawnSync } = require('child_process');

const REPO = 'dhruvsaxena1998/myna'; // spec.md `issue:` link
const args = process.argv.slice(1);
const PACK = process.env.APPLY_PACK || process.env.SELF_DIR;
const REPO_DIR = process.env.APPLY_REPO_DIR || path.resolve(process.env.SELF_DIR, '../../..');
const git = (dir, ...a) => execFileSync('git', ['-C', dir, ...a], { stdio: ['ignore', 'pipe', 'pipe'] }).toString();
const MAIN = process.env.APPLY_MAIN || path.dirname(git(REPO_DIR, 'rev-parse', '--path-format=absolute', '--git-common-dir').trim());
const GH = process.env.APPLY_GH || 'gh';
const PAUSE = +(process.env.APPLY_PAUSE_MS ?? 8000); // ~450 creates an hour, under GitHub's content-creation limits
const STATE_DIR = process.env.APPLY_STATE_DIR || path.join(MAIN, '.scratch/factory/258');
const LOCK = path.join(STATE_DIR, 'lock');
const DELETING = new Set(['create-open', 'create-closed', 'merge', 'wiki', 'drop']);

if (args[0] === '--self-test') process.exit(selfTest());
const APPLY = args[0] === '--apply';
let failed = false;

// ---------- lock (P1): one --apply at a time, released on every exit ----------
let held = false;
const bodies = new Set(); // body files not yet removed
process.on('exit', () => {
  for (const f of bodies) fs.rmSync(f, { force: true }); // process.exit skips finally blocks
  if (held) fs.rmSync(LOCK, { recursive: true, force: true });
});
for (const [sig, code] of [['SIGINT', 130], ['SIGTERM', 143], ['SIGHUP', 129]]) process.on(sig, () => { console.error(`stopped by ${sig}; re-run to continue`); process.exit(code); });
const alive = pid => { try { process.kill(pid, 0); return true; } catch (e) { return e.code === 'EPERM'; } };
function lock() {
  fs.mkdirSync(STATE_DIR, { recursive: true });
  const t = `${LOCK}.${process.pid}`; fs.mkdirSync(t, { recursive: true }); fs.writeFileSync(path.join(t, 'pid'), String(process.pid));
  try { fs.renameSync(t, LOCK); held = true; return; } catch { fs.rmSync(t, { recursive: true, force: true }); } // rename fails while LOCK exists
  // Never taken over automatically (Q24): a lock left by a crash is deleted by the owner.
  let pid = null; try { pid = +fs.readFileSync(path.join(LOCK, 'pid'), 'utf8'); } catch {}
  const who = pid && alive(pid) ? `another apply is running (pid ${pid})` : `a lock is left by a run that is not running${pid ? ` (pid ${pid})` : ''}`;
  console.error(`${who}; stopped before any call. If no apply is running, delete ${LOCK} and re-run.`); process.exit(2);
}
if (APPLY) lock(); // before the first read, so no run acts on a list another run is changing

// ---------- migration.md ----------
function cells(line) { return line.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map(s => s.trim().replace(/\\\|/g, '|')); }
function table(md, heading) {
  const sec = md.split(/^## /m).find(s => s.startsWith(heading + '\n'));
  if (!sec) throw new Error(`migration.md has no "## ${heading}"`);
  const lines = sec.split('\n').filter(l => l.startsWith('|'));
  const head = cells(lines[0]);
  return lines.slice(2).map(l => Object.fromEntries(cells(l).map((c, i) => [head[i], c])));
}
const MD = path.join(PACK, 'migration.md');
const md = fs.readFileSync(MD, 'utf8');
const files = table(md, 'Files');
const closes = table(md, 'GitHub closes').filter(r => r.Action === 'close');
const toCreate = table(md, 'To create');
const order = fs.readFileSync(path.join(PACK, 'migration/order.txt'), 'utf8').split('\n').filter(Boolean);
const creates = files.filter(r => r.Action.startsWith('create-')).sort((a, b) => ((order.indexOf(a.Row) + 1) || 1e9) - ((order.indexOf(b.Row) + 1) || 1e9));
const textOf = r => { const m = (r.Text || '').match(/\((migration\/[A-Z]\d+\.md)\)/); return m ? fs.readFileSync(path.join(PACK, m[1]), 'utf8') : null; };
const msOf = r => r.Target.replace(/ · #\d+$/, '');
const marker = (id, close) => `<!-- scratch-migration: ${id}${close ? ' close' : ''} -->`;
const twinHash = i => crypto.createHash('sha256').update(`${i.title}\n${i.body}`).digest('hex');

// ---------- gh ----------
let writes = 0;
function gh(a, write) {
  if (write && !APPLY) { console.log('would: gh ' + a.map(x => /\s/.test(x) ? JSON.stringify(x) : x).join(' ')); return ''; }
  if (write) console.log('gh ' + a.slice(0, 3).join(' ') + ' …');
  const r = spawnSync(GH, a, { encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) { console.error(`gh ${a.slice(0, 3).join(' ')} failed: ${(r.stderr || '').trim().split('\n')[0]}`); console.error('stopped: nothing deleted; re-run to continue'); process.exit(2); }
  if (write) writes++;
  return r.stdout;
}
// A writing call, then the pause; awaiting lets a signal stop the run between calls.
async function w(a) { const out = gh(a, true); if (APPLY) await new Promise(r => setTimeout(r, PAUSE)); return out; }
async function withBody(text, f) {
  if (!APPLY) return f(null);
  const p = path.join(os.tmpdir(), `apply258-${process.pid}-${crypto.randomBytes(4).toString('hex')}.md`);
  fs.writeFileSync(p, text); bodies.add(p);
  try { return await f(p); } finally { fs.rmSync(p, { force: true }); bodies.delete(p); }
}

async function main() {
// ---------- preflight ----------
gh(['auth', 'status']);
const repo = JSON.parse(gh(['repo', 'view', REPO, '--json', 'nameWithOwner'])).nameWithOwner;
if (repo !== REPO) { console.error(`wrong repo: ${repo}`); process.exit(2); }
const issues = JSON.parse(gh(['issue', 'list', '-R', REPO, '--state', 'all', '--limit', '5000', '--json', 'number,title,body,state,milestone']));
const byNum = Object.fromEntries(issues.map(i => [i.number, i]));
const comments = gh(['api', '--paginate', `repos/${REPO}/issues/comments?per_page=100`, '--jq', '.[] | {u: .issue_url, b: .body}']).split('\n').filter(Boolean).map(l => JSON.parse(l)).map(c => ({ n: +c.u.split('/').pop(), b: c.b }));
const num = {}; // row id -> issue number
for (const i of issues) { const m = (i.body || '').match(/<!-- scratch-migration: ([A-Z]\d+) -->/); if (m) num[m[1]] = i.number; }
const hasComment = (n, mk) => comments.some(c => c.n === n && c.b.includes(mk));

// ---------- re-check live state against the table (P1), before any write ----------
const twins = Object.fromEntries(fs.readFileSync(path.join(PACK, 'migration/twins.sha256'), 'utf8').split('\n').filter(Boolean).map(l => { const [h, n] = l.split('  '); return [+n.slice(1), h]; }));
// A row an earlier run already acted on is not checked again, so a Q22 re-run is never blocked by later edits (C-corr2-2).
// A `nothing newer` twin gets no comment, so its only proof is a complete earlier apply: every create row has its marker.
const ranBefore = creates.every(r => num[r.Row]); // a complete earlier apply (Q25)
const bad = [];
for (const r of closes) { const n = +r.Issue.slice(1), i = byNum[n]; if (i && (i.state === 'CLOSED' || hasComment(n, marker(r.Row, true)))) continue; if (!i) bad.push(`${r.Row}: #${n} is gone`); else if (i.title !== r.Title) bad.push(`${r.Row}: #${n} is now titled ${JSON.stringify(i.title)}, the table says ${JSON.stringify(r.Title)}`); }
for (const r of files.filter(r => r.Action === 'merge')) { const n = +r.Target.slice(1), i = byNum[n]; if (/migration\//.test(r.Text) ? hasComment(n, marker(r.Row)) : ranBefore) continue; if (!i) bad.push(`${r.Row}: twin #${n} is gone`); else if (twinHash(i) !== twins[n]) bad.push(`${r.Row}: twin #${n}'s title or body changed since the table was built`); }
// Existing issues a create row is `Part of` join that row's milestone (Q21: the twin parents)
const msEdits = {};
const msDone = new Set(); // parents with a child already created: an earlier run set the milestone, never touch it again
for (const r of creates) { const m = (textOf(r) || '').match(/^Part of #(\d+)/); if (m) { (msEdits[m[1]] ||= new Set()).add(msOf(r)); if (num[r.Row]) msDone.add(m[1]); } }
for (const n of msDone) delete msEdits[n];
for (const [n, s] of Object.entries(msEdits)) { if (s.size > 1) bad.push(`#${n}: its children are in ${s.size} milestones`); if (!byNum[n]) bad.push(`#${n} (a parent) is gone`); }
if (bad.length) { console.error('live issues differ from the table; stopped before any write:\n  ' + bad.join('\n  ')); process.exit(2); }

if (APPLY) {
  const snap = path.join(STATE_DIR, 'before.json');
  if (!fs.existsSync(snap)) fs.writeFileSync(snap, JSON.stringify(issues, null, 1)); // kept on a re-run
}
const labels = new Set(JSON.parse(gh(['label', 'list', '-R', REPO, '--limit', '500', '--json', 'name'])).map(l => l.name));
const milestones = new Set(JSON.parse(gh(['api', `repos/${REPO}/milestones?state=all&per_page=100`])).map(m => m.title));
const state = Object.fromEntries(issues.map(i => [i.number, i.state]));

// ---------- labels, milestones, twin parents' milestones ----------
const wantLabels = new Set([...toCreate.filter(r => r.Kind === 'label').map(r => r.Name), ...creates.flatMap(r => r.Labels ? r.Labels.split(',').map(s => s.trim()) : [])]);
for (const l of wantLabels) if (!labels.has(l)) { await w(['label', 'create', l, '-R', REPO]); labels.add(l); }
const wantMs = new Set([...toCreate.filter(r => r.Kind === 'milestone').map(r => r.Name), ...creates.map(msOf)]);
for (const m of wantMs) if (!milestones.has(m)) { await w(['api', '-X', 'POST', `repos/${REPO}/milestones`, '-f', `title=${m}`]); milestones.add(m); }
for (const [n, s] of Object.entries(msEdits)) { const m = [...s][0]; if (byNum[n].milestone?.title !== m) await w(['issue', 'edit', n, '-R', REPO, '--milestone', m]); }

// ---------- issues (parents first, then tickets) ----------
const fill = (t, id) => t.replace(/\{\{(R\d+)\}\}/g, (x, r) => {
  if (num[r]) return '#' + num[r];
  if (!APPLY) return `#<${r}>`;
  console.error(`${id}: {{${r}}} is not created yet`); process.exit(2);
});
for (const r of creates) {
  if (num[r.Row]) continue; // already applied
  const out = await withBody(fill(textOf(r), r.Row), f => {
    const a = ['issue', 'create', '-R', REPO, '--title', r.Title, '--milestone', msOf(r), '--body-file', f || `migration/${r.Row}.md`];
    for (const l of (r.Labels || '').split(',').map(s => s.trim()).filter(Boolean)) a.push('--label', l);
    return w(a);
  });
  if (APPLY) { const m = out.match(/\/issues\/(\d+)/); if (!m) { console.error(`${r.Row}: no issue number in gh output`); process.exit(2); } num[r.Row] = +m[1]; state[+m[1]] = 'OPEN'; }
  else num[r.Row] = 0;
}

// ---------- merge comments ----------
for (const r of files.filter(r => r.Action === 'merge' && /migration\//.test(r.Text))) {
  const n = +r.Target.replace('#', '');
  if (hasComment(n, marker(r.Row))) continue;
  await withBody(fill(textOf(r), r.Row), f => w(['issue', 'comment', String(n), '-R', REPO, '--body-file', f || `migration/${r.Row}.md`]));
}

// ---------- closes ----------
const toClose = [...creates.filter(r => r.Action === 'create-closed').map(r => ({ id: r.Row, n: () => num[r.Row], ev: r.Evidence })),
  ...closes.map(r => ({ id: r.Row, n: () => +r.Issue.replace('#', ''), ev: r.Evidence }))];
for (const c of toClose) {
  const n = c.n();
  if (APPLY && state[n] === 'CLOSED') continue;
  const mk = marker(c.id, true);
  if (!hasComment(n, mk)) await w(['issue', 'comment', String(n || `<${c.id}>`), '-R', REPO, '--body', `Done: ${c.ev}\n\n${mk}`]);
  await w(['issue', 'close', String(n || `<${c.id}>`), '-R', REPO, '--reason', 'completed']);
}

// ---------- write-back ----------
if (APPLY) {
  let out = md.replace(/\{\{(R\d+)\}\}/g, (x, r) => num[r] ? '#' + num[r] : x);
  out = out.split('\n').map(l => {
    if (!/^\| R\d+ \|/.test(l)) return l;
    const c = cells(l); if (!c[2].startsWith('create-') || !num[c[0]]) return l;
    c[4] = `${c[4].replace(/ · #\d+$/, '')} · #${num[c[0]]}`;
    return '| ' + c.map(s => s.replace(/\|/g, '\\|')).join(' | ') + ' |';
  }).join('\n');
  fs.writeFileSync(MD, out);
  console.log(`write-back: ${Object.keys(num).length} issue numbers in migration.md`);
}

// ---------- local deletions ----------
const hashes = Object.fromEntries(fs.readFileSync(path.join(PACK, 'migration/sources.sha256'), 'utf8').split('\n').filter(Boolean).map(l => { const [h, ...p] = l.split('  '); return [p.join('  '), h]; }));
const own = Object.fromEntries(files.map(r => [r.Path, r]));
function rowFor(p) { if (own[p]) return own[p]; return files.filter(r => r.Path.endsWith('/') && p.startsWith(r.Path)).sort((a, b) => b.Path.length - a.Path.length)[0]; }
const branch = process.env.APPLY_BRANCH || git(REPO_DIR, 'rev-parse', '--abbrev-ref', 'HEAD').trim();
function inOrigin(p) { for (const ref of [`origin/${branch}`, 'origin/main']) { try { git(REPO_DIR, 'cat-file', '-e', `${ref}:${p}`); return true; } catch {} } return false; }
function walk(root, d = '') { let out = []; for (const e of fs.readdirSync(path.join(root, d), { withFileTypes: true })) { const p = d ? `${d}/${e.name}` : e.name; if (!d && (e.name === 'factory' || e.name === 'trials')) continue; if (e.name === 'node_modules') continue; out = out.concat(e.isDirectory() ? walk(root, p) : [p]); } return out; }
const checkouts = git(MAIN, 'worktree', 'list', '--porcelain').split('\n').filter(l => l.startsWith('worktree ')).map(l => l.slice(9));
const changed = [], left = [];
for (const co of checkouts) {
  const S = path.join(co, '.scratch'), name = co === MAIN ? 'main' : path.basename(co);
  if (!fs.existsSync(S)) continue;
  const tracked = new Set(git(co, 'ls-files', '--', '.scratch').split('\n').filter(Boolean).map(p => p.slice('.scratch/'.length)));
  let n = 0;
  for (const p of walk(S)) {
    if (path.basename(p) === '.DS_Store') continue;
    const r = rowFor(p);
    if (!r || !DELETING.has(r.Action) || tracked.has(p)) continue;
    const h = crypto.createHash('sha256').update(fs.readFileSync(path.join(S, p))).digest('hex');
    if (hashes[p] !== h) { changed.push(`${name}: .scratch/${p}`); continue; }
    if (r.Action === 'wiki') { const t = r.Path.endsWith('/') ? r.Target + p.slice(r.Path.length) : r.Target; if (!inOrigin(t)) { left.push(`${name}: .scratch/${p}`); continue; } }
    if (APPLY) fs.unlinkSync(path.join(S, p)); else console.log(`would delete: ${name}: .scratch/${p}`);
    n++;
  }
  if (APPLY) { (function prune(d) { for (const e of fs.readdirSync(d, { withFileTypes: true })) if (e.isDirectory() && !(d === S && (e.name === 'factory' || e.name === 'trials'))) { const p = path.join(d, e.name); prune(p); if (!fs.readdirSync(p).length) fs.rmdirSync(p); } })(S); }
  console.log(`${APPLY ? 'deleted' : 'would delete'} ${n} file(s) in ${name}`);
}

// ---------- .impeccable, in every checkout ----------
for (const co of checkouts) {
  const imp = path.join(co, '.impeccable');
  for (const f of [path.join(imp, 'config.json'), ...(fs.existsSync(path.join(imp, 'surfaces')) ? fs.readdirSync(path.join(imp, 'surfaces')).filter(f => f.endsWith('.md')).map(f => path.join(imp, 'surfaces', f)) : [])]) {
    if (!fs.existsSync(f)) continue;
    const t = fs.readFileSync(f, 'utf8');
    if (!t.includes('.scratch/myna/prototype/')) continue;
    if (APPLY) fs.writeFileSync(f, t.split('.scratch/myna/prototype/').join('docs/wiki/product/prototype/')); else console.log(`would repoint: ${co === MAIN ? 'main' : path.basename(co)}: ${path.relative(co, f)}`);
  }
}

if (changed.length) { console.log('edited since the table was built, left in place:\n  ' + changed.join('\n  ')); failed = true; }
if (left.length) { console.log('wiki target not on origin yet, left in place:\n  ' + left.join('\n  ')); failed = true; }
console.log(`${APPLY ? 'done' : 'dry run done'}: ${writes} write call(s)${failed ? '; some files left, see above' : ''}`);
process.exit(failed ? 1 : 0);
}
main().catch(e => { console.error(e.stack || e); process.exit(2); });

// ---------- self-test ----------
function selfTest() {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'apply258-'));
  const results = []; const ok = (name, cond) => { results.push(`${cond ? 'PASS' : 'FAIL'} ${name}`); return cond; };
  ok('C-corr-4 SELF is an absolute path', path.isAbsolute(process.env.SELF));
  const realMd = fs.readFileSync(path.join(process.env.SELF_DIR, 'migration.md'), 'utf8');
  const rowsAll = table(realMd, 'Files'), cl = table(realMd, 'GitHub closes'), tc = table(realMd, 'To create');
  const nCreate = rowsAll.filter(r => r.Action.startsWith('create-')).length, nClosed = rowsAll.filter(r => r.Action === 'create-closed').length;
  const nMergeText = rowsAll.filter(r => r.Action === 'merge' && /migration\//.test(r.Text)).length, nClose = cl.filter(r => r.Action === 'close').length;
  const realScratch = path.join(path.dirname(git(process.env.SELF_DIR, 'rev-parse', '--path-format=absolute', '--git-common-dir').trim()), '.scratch');
  const realText = r => { const m = (r.Text || '').match(/\((migration\/[A-Z]\d+\.md)\)/); return m ? fs.readFileSync(path.join(process.env.SELF_DIR, m[1]), 'utf8') : ''; };
  // existing issues a create row is `Part of`: apply sets their milestone unless it is already set (Q21)
  const partOf = {}; for (const r of rowsAll.filter(r => r.Action.startsWith('create-'))) { const m = realText(r).match(/^Part of #(\d+)/); if (m) partOf[+m[1]] = r.Target; }
  const EDITS = [250, 251, 252];
  // stub gh: state in a JSON file, one log line per call
  const stub = path.join(tmp, 'gh');
  fs.writeFileSync(stub, `#!/usr/bin/env node
const fs=require('fs'),a=process.argv.slice(2),S=process.env.STUB_STATE,st=JSON.parse(fs.readFileSync(S,'utf8'));
const out=s=>fs.writeSync(1,s+'\\n'); // console.log + process.exit can cut a piped write short
const w=['create','comment','close','edit','POST'].some(k=>a.includes(k));
fs.appendFileSync(process.env.STUB_LOG,JSON.stringify({a,w,before:fs.existsSync(process.env.STUB_BEFORE)})+'\\n');
const kind=a[0]==='issue'&&['create','comment','close','edit'].includes(a[1])?a[1]:a[0]==='label'&&a[1]==='create'?'label':a.includes('POST')?'milestone':null;
if(kind&&process.env.STUB_FAIL){const [k,n]=process.env.STUB_FAIL.split(':');if(k===kind){st.seen=st.seen||{};st.seen[k]=(st.seen[k]||0)+1;fs.writeFileSync(S,JSON.stringify(st));if(st.seen[k]===+n){console.error('stub failure');process.exit(1);}}}
const v=f=>a[a.indexOf(f)+1];const save=()=>fs.writeFileSync(S,JSON.stringify(st));
if(a[0]==='auth')process.exit(0);
if(a[0]==='repo'){out(JSON.stringify({nameWithOwner:'dhruvsaxena1998/myna'}));process.exit(0);}
if(a[0]==='label'&&a[1]==='list'){out(JSON.stringify(st.labels.map(name=>({name}))));process.exit(0);}
if(a[0]==='label'&&a[1]==='create'){st.labels.push(a[2]);save();process.exit(0);}
if(a[0]==='api'&&a.includes('POST')){st.milestones.push(v('-f').slice(6));save();out('{}');process.exit(0);}
if(a[0]==='api'&&a[1]==='--paginate'){for(const c of st.comments)out(JSON.stringify({u:'https://api.github.com/repos/x/y/issues/'+c.n,b:c.b}));process.exit(0);}
if(a[0]==='api'){out(JSON.stringify(st.milestones.map(title=>({title}))));process.exit(0);}
if(a[0]==='issue'&&a[1]==='list'){out(JSON.stringify(st.issues.map(i=>({number:i.number,title:i.title,body:i.body,state:i.state,milestone:i.milestone?{title:i.milestone}:null}))));process.exit(0);}
if(a[0]==='issue'&&a[1]==='create'){const n=st.next++;const ls=a.flatMap((x,i)=>x==='--label'?[a[i+1]]:[]);if(!st.milestones.includes(v('--milestone')))process.exit(3);if(ls.some(l=>!st.labels.includes(l)))process.exit(4);st.issues.push({number:n,title:v('--title'),body:fs.readFileSync(v('--body-file'),'utf8'),state:'OPEN',milestone:v('--milestone'),labels:ls});save();out('https://github.com/dhruvsaxena1998/myna/issues/'+n);process.exit(0);}
if(a[0]==='issue'&&a[1]==='edit'){const i=st.issues.find(i=>i.number===+a[2]);if(!i)process.exit(5);if(!st.milestones.includes(v('--milestone')))process.exit(3);i.milestone=v('--milestone');save();process.exit(0);}
if(a[0]==='issue'&&a[1]==='comment'){const b=a.includes('--body')?v('--body'):fs.readFileSync(v('--body-file'),'utf8');st.comments.push({n:+a[2],b});save();process.exit(0);}
if(a[0]==='issue'&&a[1]==='close'){const i=st.issues.find(i=>i.number===+a[2]);if(!i)process.exit(5);i.state='CLOSED';save();process.exit(0);}
console.error('stub: unknown call '+a.join(' '));process.exit(9);
`);
  fs.chmodSync(stub, 0o755);
  const stateFile = path.join(tmp, 'state.json');
  const closeTitle = Object.fromEntries(cl.map(r => [+r.Issue.slice(1), r.Title]));
  const seed = () => fs.writeFileSync(stateFile, JSON.stringify({
    next: 1000, comments: [],
    issues: Array.from({ length: 258 }, (_, i) => ({ number: i + 1, title: closeTitle[i + 1] || `seed ${i + 1}`, body: 'seed', state: 'OPEN', milestone: partOf[i + 1] && !EDITS.includes(i + 1) ? partOf[i + 1] : null })),
    labels: ['ready-for-agent', 'ready-for-human', 'wontfix', 'wayfinder:map', 'wayfinder:task', 'wayfinder:research', 'wayfinder:grilling', 'wayfinder:prototype'].filter(l => !tc.some(r => r.Name === l)),
    milestones: [...new Set(rowsAll.filter(r => r.Action.startsWith('create-')).map(r => r.Target))].filter(m => !tc.some(r => r.Name === m)),
  }));
  // temporary main checkout with a second worktree, holding copies of a few scratch files
  const main = path.join(tmp, 'main'), wt = path.join(tmp, 'wt'), TMPD = path.join(tmp, 'tmpdir'), lockDir = path.join(tmp, 'sd/lock');
  fs.mkdirSync(TMPD);
  const pick = a => rowsAll.find(r => r.Action === a && !r.Path.endsWith('/') && fs.existsSync(path.join(realScratch, r.Path))).Path;
  const sample = { create: pick('create-open'), closed: pick('create-closed'), merge: pick('merge'), wiki: 'hex-ideas.md', drop: pick('drop'), edited: rowsAll.filter(r => r.Action === 'drop' && !r.Path.endsWith('/')).map(r => r.Path).find(p => !p.startsWith('myna/') && fs.existsSync(path.join(realScratch, p)) && p !== pick('drop')), keep: 'shots/write.png', tracked: 'myna/spec.md' };
  const twinNum = +rowsAll.find(r => r.Path === sample.merge).Target.slice(1), closeNum = +cl.find(r => r.Action === 'close').Issue.slice(1);
  const mk = (root) => { for (const p of Object.values(sample)) { fs.mkdirSync(path.dirname(path.join(root, '.scratch', p)), { recursive: true }); fs.copyFileSync(path.join(realScratch, p), path.join(root, '.scratch', p)); } for (const p of ['factory/x/state.md', 'trials/t.md']) { fs.mkdirSync(path.dirname(path.join(root, '.scratch', p)), { recursive: true }); fs.writeFileSync(path.join(root, '.scratch', p), 'local'); } fs.mkdirSync(path.join(root, '.impeccable/surfaces'), { recursive: true }); fs.writeFileSync(path.join(root, '.impeccable/config.json'), '{"p":".scratch/myna/prototype/index.html"}'); fs.writeFileSync(path.join(root, '.impeccable/surfaces/s.md'), 'surface: .scratch/myna/prototype/settings.html\n'); };
  const sh = (...a) => execFileSync(a[0], a.slice(1), { stdio: 'pipe' });
  const reset = () => { fs.rmSync(main, { recursive: true, force: true }); fs.rmSync(wt, { recursive: true, force: true }); fs.mkdirSync(main); sh('git', '-C', main, 'init', '-q'); fs.writeFileSync(path.join(main, '.gitignore'), '.scratch/*\n!.scratch/myna/\n'); mk(main); sh('git', '-C', main, 'add', '.gitignore', '.scratch/myna/spec.md'); sh('git', '-C', main, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'seed'); sh('git', '-C', main, 'worktree', 'add', '-q', wt); mk(wt); };
  reset();
  fs.appendFileSync(path.join(main, '.scratch', sample.edited), '\nedited after the table was built\n');
  const snapshot = root => Object.fromEntries(['keep', 'tracked'].map(k => [k, fs.readFileSync(path.join(root, '.scratch', sample[k]), 'utf8')]).concat([['factory', fs.readFileSync(path.join(root, '.scratch/factory/x/state.md'), 'utf8')]]));
  const before = snapshot(main);
  const twinHash = i => crypto.createHash('sha256').update(`${i.title}\n${i.body}`).digest('hex');
  // a fresh pack copy and stub state; twins.sha256 is taken from the seed, then `mut` changes the live state
  const fresh = (mut) => {
    const pk = path.join(tmp, 'pack'); fs.rmSync(pk, { recursive: true, force: true }); fs.mkdirSync(pk); fs.cpSync(path.join(process.env.SELF_DIR, 'migration'), path.join(pk, 'migration'), { recursive: true }); fs.copyFileSync(path.join(process.env.SELF_DIR, 'migration.md'), path.join(pk, 'migration.md')); seed(); fs.rmSync(path.join(tmp, 'sd'), { recursive: true, force: true });
    const st = JSON.parse(fs.readFileSync(stateFile, 'utf8'));
    fs.writeFileSync(path.join(pk, 'migration/twins.sha256'), [...new Set(rowsAll.filter(r => r.Action === 'merge').map(r => +r.Target.slice(1)))].map(n => `${twinHash(st.issues.find(i => i.number === n))}  #${n}`).join('\n') + '\n');
    if (mut) { mut(st); fs.writeFileSync(stateFile, JSON.stringify(st)); }
    return pk;
  };
  const log = path.join(tmp, 'calls.log');
  const envFor = (pk, fail, extra) => ({ ...process.env, TMPDIR: TMPD, APPLY_PACK: pk, APPLY_MAIN: main, APPLY_GH: stub, APPLY_PAUSE_MS: '0', APPLY_STATE_DIR: path.join(tmp, 'sd'), STUB_STATE: stateFile, STUB_LOG: log, STUB_BEFORE: path.join(tmp, 'sd/before.json'), STUB_FAIL: fail || '', T: tmp, ...extra });
  const callsOf = f => fs.existsSync(f) ? fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(JSON.parse) : [];
  const run = (pk, flag, fail, extra) => { fs.writeFileSync(log, ''); const r = spawnSync(process.env.SELF, flag ? [flag] : [], { encoding: 'utf8', env: envFor(pk, fail, extra) }); return { code: r.status, out: r.stdout + r.stderr, calls: callsOf(log) }; };
  const count = (calls, k) => calls.filter(c => c.a[0] === 'issue' && c.a[1] === k).length;
  const exists = (root, p) => fs.existsSync(path.join(root, '.scratch', p));
  const allThere = () => Object.values(sample).every(p => exists(main, p) && exists(wt, p));
  const noBodyFiles = () => !fs.readdirSync(TMPD).some(f => f.startsWith('apply258-'));
  const noDup = () => { const s = JSON.parse(fs.readFileSync(stateFile, 'utf8')); const marks = s.issues.map(i => (i.body.match(/scratch-migration: (R\d+)/) || [])[1]).filter(Boolean).concat(s.comments.map(c => (c.b.match(/scratch-migration: ([A-Z]\d+(?: close)?)/) || [])[1])); return new Set(marks).size === marks.length && s.issues.filter(i => /scratch-migration/.test(i.body)).length === nCreate; };
  const edits = calls => calls.filter(c => c.a[0] === 'issue' && c.a[1] === 'edit');

  // AC30: dry run
  let pk = fresh(); let r = run(pk);
  ok('AC30 dry run makes no writing call', r.calls.every(c => !c.w));
  ok('AC30 dry run deletes nothing', allThere());
  ok('AC30 dry run prints one line per planned create, comment, close', (r.out.match(/^would: gh issue create/mg) || []).length === nCreate && (r.out.match(/^would: gh issue close/mg) || []).length === nClosed + nClose);
  ok('AC30 dry run prints planned deletions', /would delete: main: \.scratch\//.test(r.out));
  ok('AC39 dry run lists exactly three issue edit --milestone, on #250 #251 #252', JSON.stringify((r.out.match(/^would: gh issue edit \d+ .*--milestone/mg) || []).map(l => +l.split(' ')[4]).sort()) === JSON.stringify(EDITS));
  // AC31, AC33, AC34, AC35: full run
  r = run(pk, '--apply');
  const st = JSON.parse(fs.readFileSync(stateFile, 'utf8'));
  ok('AC31 one create per create-* row', count(r.calls, 'create') === nCreate);
  ok('AC31 one comment per merge text, close comment per close', count(r.calls, 'comment') === nMergeText + nClosed + nClose);
  ok('AC31 one close per create-closed and close row', count(r.calls, 'close') === nClosed + nClose);
  const after = fs.readFileSync(path.join(pk, 'migration.md'), 'utf8');
  ok('AC33 no {{R…}} left in migration.md', !/\{\{R\d+\}\}/.test(after));
  ok('AC33 every create row has an issue number', table(after, 'Files').filter(x => x.Action.startsWith('create-')).every(x => / · #\d+$/.test(x.Target)));
  ok('AC33 no placeholder in any sent text', st.issues.concat(st.comments.map(c => ({ body: c.b }))).every(i => !/\{\{R/.test(i.body)));
  ok('AC34 untracked deleting files gone in main and worktree', ['create', 'closed', 'merge', 'wiki', 'drop'].every(k => !exists(main, sample[k]) && !exists(wt, sample[k])));
  ok('AC34 tracked file still present', exists(main, sample.tracked));
  ok('AC34 edited file left, named, exit non-zero', exists(main, sample.edited) && r.out.includes(sample.edited) && r.code === 1);
  ok('AC34 keep, factory/, trials/ unchanged', JSON.stringify(snapshot(main)) === JSON.stringify(before) && exists(main, 'trials/t.md'));
  ok('AC34 no empty folder left', (function empty(d) { return fs.readdirSync(d, { withFileTypes: true }).some(e => e.isDirectory() && (!fs.readdirSync(path.join(d, e.name)).length || empty(path.join(d, e.name)))); })(path.join(main, '.scratch')) === false);
  ok('AC35 only allowed calls', r.calls.every(c => !c.w || (c.a[0] === 'issue' && ['create', 'comment', 'close'].includes(c.a[1])) || (c.a[0] === 'issue' && c.a[1] === 'edit' && EDITS.includes(+c.a[2]) && c.a.length === 7 && c.a[5] === '--milestone') || (c.a[0] === 'label' && c.a[1] === 'create') || (c.a[0] === 'api' && c.a.includes('POST') && c.a.some(x => /\/milestones$/.test(x)))) && r.calls.every(c => !(c.a[0] === 'issue' && ['delete', 'reopen'].includes(c.a[1]))));
  const firstW = r.calls.findIndex(c => c.w);
  ok('AC35 first write after repo check and before.json', firstW > r.calls.findIndex(c => c.a[0] === 'repo') && r.calls[firstW].before);
  ok('AC39 issue edit --milestone on #250 #251 #252 once each, after before.json, into its children\'s milestone', JSON.stringify(edits(r.calls).map(c => +c.a[2]).sort()) === JSON.stringify(EDITS) && edits(r.calls).every(c => c.before) && EDITS.every(n => st.issues.find(i => i.number === n).milestone === partOf[n]));
  ok('C-compat-3 .impeccable config.json and surfaces/*.md repointed in every checkout', [main, wt].every(root => ['config.json', 'surfaces/s.md'].every(f => { const t = fs.readFileSync(path.join(root, '.impeccable', f), 'utf8'); return t.includes('docs/wiki/product/prototype/') && !t.includes('.scratch/myna/'); })));
  ok('C-corr-6 no body file left in TMPDIR', noBodyFiles());
  ok('C-corr-1 lock released after a run', !fs.existsSync(lockDir));
  r = run(pk, '--apply');
  ok('AC31 second run: zero creates, comments, closes, edits', count(r.calls, 'create') + count(r.calls, 'comment') + count(r.calls, 'close') + count(r.calls, 'edit') === 0);
  // AC32: failures, then a clean re-run
  for (const fail of ['create:3', 'comment:1', 'close:1', 'edit:1']) {
    reset(); pk = fresh(); r = run(pk, '--apply', fail);
    ok(`AC32 fail at ${fail}: non-zero exit, every scratch file kept, lock released, no body file left`, r.code !== 0 && allThere() && !fs.existsSync(lockDir) && noBodyFiles());
    const r2 = run(pk, '--apply');
    ok(`AC32 fail at ${fail}: re-run completes, no duplicate create or comment`, r2.code === 0 && noDup());
  }
  // C-corr-2: live state differs from the table → exit 2 before any write
  for (const [name, mut] of [["a close row's title changed", s => { s.issues.find(i => i.number === closeNum).title = 'something else'; }], ["a merge twin's title changed", s => { s.issues.find(i => i.number === twinNum).title = 'renamed'; }], ["a merge twin's body changed", s => { s.issues.find(i => i.number === twinNum).body = 'edited'; }], ['a merge twin is gone', s => { s.issues = s.issues.filter(i => i.number !== twinNum); }]]) {
    reset(); pk = fresh(mut); r = run(pk, '--apply');
    ok(`C-corr-2 ${name}: exit 2, no write, every file kept`, r.code === 2 && r.calls.every(c => !c.w) && allThere());
  }
  // C-corr-1: a second run while one holds the lock; a signal; a crash (SIGKILL) and the re-run after it
  const waitW = `i=0; until grep -q '"w":true' "$STUB_LOG" 2>/dev/null || [ $i -ge 400 ]; do sleep 0.05; i=$((i+1)); done`;
  const bg = (script) => spawnSync('sh', ['-c', `"$SELF" --apply >"$T/a.out" 2>&1 & p=$!; ${waitW}; ${script}`], { encoding: 'utf8', env: envFor(pk, '', { APPLY_PAUSE_MS: '5000' }) }).stdout;
  reset(); pk = fresh(); fs.writeFileSync(log, ''); fs.rmSync(path.join(tmp, 'b.log'), { force: true });
  let o = bg(`STUB_LOG="$T/b.log" "$SELF" --apply >"$T/b.out" 2>&1; echo "b=$?"; kill -TERM $p; wait $p; echo "a=$?"`);
  ok('C-corr-1 a concurrent run is refused with exit 2 before any gh call', /b=2/.test(o) && callsOf(path.join(tmp, 'b.log')).length === 0 && /another apply is running.*If no apply is running, delete .*lock and re-run/.test(fs.readFileSync(path.join(tmp, 'b.out'), 'utf8')));
  ok('C-corr-1 SIGTERM stops the run and releases the lock', /a=143/.test(o) && !fs.existsSync(lockDir) && noBodyFiles() && allThere());
  fs.writeFileSync(log, '');
  o = bg(`kill -KILL $p; wait $p; echo "a=$?"`);
  ok('C-corr-1 a crash (SIGKILL) leaves a stale lock', /a=137/.test(o) && fs.existsSync(lockDir));
  r = run(pk, '--apply');
  ok('C-r3-1 re-run after a crash: exit 2 with the delete hint, no gh call, lock kept (Q24: no automatic takeover)', r.code === 2 && /If no apply is running, delete .*lock and re-run/.test(r.out) && r.calls.length === 0 && fs.existsSync(lockDir));
  fs.rmSync(lockDir, { recursive: true, force: true }); // what the owner does by hand
  r = run(pk, '--apply');
  ok('C-r3-1 after the lock is deleted: completes, every create made once, no duplicate, lock released', r.code === 0 && noDup() && !fs.existsSync(lockDir));
  // C-corr-5: a wiki source whose target is not on origin is left, listed, and the exit is non-zero
  reset(); pk = fresh(); r = run(pk, '--apply', '', { APPLY_REPO_DIR: main, APPLY_BRANCH: 'no-such-branch' });
  ok('C-corr-5 wiki source left: exit 1, listed in the summary', r.code === 1 && exists(main, sample.wiki) && new RegExp('wiki target not on origin yet, left in place:\\n(  .*\\n)*  main: \\.scratch/' + sample.wiki.replace(/\./g, '\\.')).test(r.out));
  // C-corr2-1: two runs started together, 30 times: exactly one gets past the lock each time
  const two = () => spawnSync('sh', ['-c', `"$SELF" --apply >"$T/a.out" 2>&1 & a=$!; "$SELF" --apply >"$T/b.out" 2>&1 & b=$!; sleep 1.5; kill -TERM $a $b 2>/dev/null; wait $a; wait $b`], { encoding: 'utf8', env: envFor(pk, '', { APPLY_PAUSE_MS: '5000' }) });
  const past = () => callsOf(log).filter(c => c.a[0] === 'auth').length;
  let onePast = 0;
  for (let k = 0; k < 30; k++) { pk = fresh(); fs.writeFileSync(log, ''); two(); if (past() === 1) onePast++; }
  ok(`C-corr2-1 two runs at once, 30 times: exactly one past the lock every time (${onePast}/30), lock released`, onePast === 30 && !fs.existsSync(lockDir));
  // C-r3-1: a lock left by a dead pid stops both of two runs started together; neither takes it over
  const dead = spawnSync('true').pid;
  pk = fresh(); fs.mkdirSync(lockDir, { recursive: true }); fs.writeFileSync(path.join(lockDir, 'pid'), String(dead)); fs.writeFileSync(log, ''); two();
  ok('C-r3-1 dead-pid lock, two runs at once: neither gets past it, both say how to clear it', past() === 0 && ['a.out', 'b.out'].every(f => /If no apply is running, delete .*lock and re-run/.test(fs.readFileSync(path.join(tmp, f), 'utf8'))) && fs.existsSync(lockDir));
  fs.rmSync(lockDir, { recursive: true, force: true });
  // C-corr2-2: after a completed apply, later edits never block a Q22 re-run, and it makes no write
  reset(); pk = fresh(); r = run(pk, '--apply'); const firstCode = r.code;
  const textTwin = +rowsAll.find(x => x.Action === 'merge' && /migration\//.test(x.Text)).Target.slice(1);
  const edit = f => { const s = JSON.parse(fs.readFileSync(stateFile, 'utf8')); f(n => s.issues.find(i => i.number === n)); fs.writeFileSync(stateFile, JSON.stringify(s)); };
  edit(at => { at(250).milestone = 'Somewhere else'; });
  r = run(pk, '--apply');
  ok('C-corr2-2 re-run after apply, #250 moved by hand: no write, no issue edit, it stays moved', firstCode === 0 && r.code === 0 && r.calls.every(c => !c.w) && JSON.parse(fs.readFileSync(stateFile, 'utf8')).issues.find(i => i.number === 250).milestone === 'Somewhere else');
  const nnTwin = +rowsAll.find(x => x.Action === 'merge' && x.Text === 'nothing newer').Target.slice(1);
  edit(at => { at(nnTwin).body = 'edited after apply'; at(twinNum).body = 'edited after apply'; at(textTwin).body = 'edited after apply'; at(closeNum).title = 'retitled after it was closed'; });
  mk(main); // the scratch files come back, as when an old worktree is pruned
  r = run(pk, '--apply');
  ok('C-corr2-2 re-run after apply, with twin bodies edited and a closed issue retitled: exit 0, 0 writes, files deleted', r.code === 0 && r.calls.every(c => !c.w) && ['create', 'closed', 'merge', 'wiki', 'drop'].every(k => !exists(main, sample[k])));
  // C-r3-2: a first run that crashed after some creates does not switch off the `nothing newer` twin check
  reset(); pk = fresh(); r = run(pk, '--apply', 'create:3');
  const partial = r.code === 2 && JSON.parse(fs.readFileSync(stateFile, 'utf8')).issues.filter(i => /scratch-migration/.test(i.body)).length === 2;
  { const st2 = JSON.parse(fs.readFileSync(stateFile, 'utf8')); st2.issues = st2.issues.filter(i => i.number !== nnTwin); fs.writeFileSync(stateFile, JSON.stringify(st2)); }
  r = run(pk, '--apply');
  ok('C-r3-2 crashed first run (2 creates), then a nothing-newer twin deleted: re-run exits 2 before any write, every file kept', partial && r.code === 2 && r.calls.every(c => !c.w) && new RegExp(`twin #${nnTwin} is gone`).test(r.out) && allThere());
  fs.rmSync(tmp, { recursive: true, force: true });
  console.log(results.join('\n'));
  const pass = results.every(l => l.startsWith('PASS'));
  console.log(`self-test: ${results.filter(l => l.startsWith('PASS')).length}/${results.length} ${pass ? 'PASS' : 'FAIL'}`);
  return pass ? 0 : 1;
}
