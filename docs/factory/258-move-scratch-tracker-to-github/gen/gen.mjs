// Builds migration.md, migration/<row id>.md, migration/sources.sha256 and rewrites links in docs/wiki/.
// Builder tool for job #258 (not part of apply). Inputs: the main checkout's .scratch/, the TSVs in this folder
// (research by the builder's helpers), and read-only gh calls. Run: node gen/gen.mjs
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';

const GEN = path.dirname(new URL(import.meta.url).pathname);
const PACK = path.dirname(GEN);
const REPO = path.resolve(PACK, '../../..');
const MAIN = path.dirname(execFileSync('git', ['-C', PACK, 'rev-parse', '--path-format=absolute', '--git-common-dir']).toString().trim());
const S = path.join(MAIN, '.scratch');
const GH = 'dhruvsaxena1998/myna';
const BLOB = `https://github.com/${GH}/blob/main/`;
const sh = (c, a) => execFileSync(c, a, { maxBuffer: 1 << 28 }).toString();
const tsv = f => fs.readFileSync(path.join(GEN, f), 'utf8').split('\n').filter(Boolean).map(l => l.split('\t'));

// ---------- inputs ----------
const ALL = [];
(function walk(d) {
  for (const e of fs.readdirSync(path.join(S, d), { withFileTypes: true })) {
    const p = d ? `${d}/${e.name}` : e.name;
    if (e.name === '.DS_Store' || e.name === 'node_modules' || (!d && (e.name === 'factory' || e.name === 'trials'))) continue;
    e.isDirectory() ? walk(p) : ALL.push(p);
  }
})('');
ALL.sort();
const issues = JSON.parse(sh('gh', ['issue', 'list', '-R', GH, '--state', 'all', '--limit', '500', '--json', 'number,title,state,createdAt,body']));
const titleOf = Object.fromEntries(issues.map(i => [i.number, i.title]));
const msAll = JSON.parse(sh('gh', ['api', `repos/${GH}/milestones?state=all&per_page=100`]));
const milestones = msAll.map(m => m.title);
const labelsGH = JSON.parse(sh('gh', ['label', 'list', '-R', GH, '--limit', '500', '--json', 'name'])).map(l => l.name);
// Every number that resolves in this repo (issues and PRs share one sequence); a bare #N must be one of them (P2).
const known = new Set([...issues.map(i => i.number), ...JSON.parse(sh('gh', ['pr', 'list', '-R', GH, '--state', 'all', '--limit', '1000', '--json', 'number'])).map(p => p.number)]);
const UPSTREAM = { Hex: 'https://github.com/anomalyco/hex/issues/' }; // a #N on a line naming one of these is that project's
const merged = new Set(JSON.parse(sh('gh', ['pr', 'list', '-R', GH, '--state', 'merged', '--limit', '500', '--json', 'number'])).map(p => p.number));
const BUILT = new Date();

const done = {};
for (const f of ['done-A.tsv', 'done-B.tsv', 'done-C.tsv']) for (const [p, v, ev, left, note, ms, twin] of tsv(f)) done[p] = { v, ev, left, note, ms, twin };
const mergeRows = Object.fromEntries(tsv('merge.tsv').filter(r => r[1] !== 'none').map(([p, n, t, note]) => [p, { n: +n, t, note }]));
// Builder override (see Calls): #214 is the issue that answered this map; restating that on #214 adds nothing.
mergeRows['stop-when-call-ends/map.md'] = { n: 214, t: 'nothing newer', note: 'the map says it was resolved by #214 itself; nothing to add', call: 'nothing newer: the helper drafted a comment restating that #214 resolved the map; the builder judged it adds nothing to #214' };
const wikiMap = Object.fromEntries(tsv('wikimap.tsv'));
const names = tsv('names.tsv');

// ---------- classification ----------
const FOLDERS = {
  'agents-provider': { ms: 'Agents as an AI provider', parent: 'agents-provider/map.md' },
  architecture: { ms: 'Architecture follow-ups' },
  'ask-meeting': { ms: 'Ask this meeting', twinParent: 252 },
  'auto-update': { ms: '14 · Release and auto-update', twinParent: 70 },
  'echo-bleed': { ms: 'Echo bleed', parent: 'echo-bleed/spec.md' },
  'learn-from-dictations': { ms: 'Learn from bad dictations', parent: 'learn-from-dictations/map.md' },
  'markdown-to-folder': { ms: 'Save meetings as Markdown', twinParent: 251 },
  'meeting-playback': { ms: 'Meeting playback' },
  'meeting-settings-ux': { ms: 'Meeting notes settings overview', parent: 'meeting-settings-ux/spec.md' },
  'meetings-mcp': { ms: 'Meetings for your agents (MCP)', twinParent: 250 },
  'paste-last': { ms: 'Paste last dictation', parent: 'paste-last/map.md' },
  qol: { ms: 'Quality of life' },
  'rules-cleanup': { ms: 'Rules cleanup', parent: 'rules-cleanup/map.md' },
  'speaker-editing': { ms: 'Speaker editing' },
  'stt-catalog': { ms: 'Speech-to-text catalog', parent: 'stt-catalog/map.md' },
};
const KEEP_FOLDERS = {
  'dictation-sounds/': 'sound prototypes (HTML)', 'echo-bleed/fixtures/': 'test fixtures an ignored test in src-tauri/src/echo.rs reads',
  'echo-bleed/probe/': 'probe scripts echo.rs names', 'learn-from-dictations/prototype/': 'read-back probe prototype (Swift)',
  'meeting-settings-ux/': 'prototype, trial data and generated report pages (non-markdown files only)',
  'rules-cleanup/fixtures/': 'test fixtures', 'settings-prototype/': 'settings prototype and its screenshots', 'shots/': 'screenshots',
  'story-18/': 'screenshot harness, scripts and outputs for story 18', 'unslop-ui/settings-v2/': 'screenshots (non-markdown files only)',
  'unslop-ui/shots/': 'screenshots', 'unslop-ui/story/': 'story page and video',
};
const OTHER_MD = {
  'meeting-settings-ux/inventory.md': ['wiki', 'research/meeting-settings-ux/inventory.md', 'a dated inventory of the page from code; proposed wiki so the drill-in tickets can still point at it'],
  'meeting-settings-ux/judge-brief.md': ['drop', '', 'brief for the trial of the UX maps; finished working note'],
  'meeting-settings-ux/retrial-brief.md': ['drop', '', 'brief for the retrial of two maps; finished working note'],
};
const calls = [];
const rows = [];
const covered = new Set();
const isMd = p => p.endsWith('.md');
const isTicket = p => /(^|\/)issues\/[^/]+\.md$/.test(p) || /(^|\/)issue\.md$/.test(p) || /-issue\.md$/.test(p);
const top = p => p.split('/')[0];

function row(o) { rows.push(o); return o; }
// Folder rows first, so per-file rows can be recognised as their own.
row({ path: 'myna/', action: 'wiki', target: 'docs/wiki/product/', notes: 'committed folder (Q8): `git mv` by the PR; tickets and prototype included; handoffs have their own rows' });
row({ path: 'local-ai/', action: 'wiki', target: 'docs/wiki/local-ai/', notes: 'committed folder (Q8): `git mv` by the PR; its local research/ notes are copied' });
for (const [f, why] of Object.entries(KEEP_FOLDERS)) row({ path: f, action: 'keep', notes: why, call: 'keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop' });

for (const p of ALL) {
  if (p.startsWith('myna/handoffs/')) { row({ path: p, action: 'drop', notes: 'handoff note (Q6, Q12); tracked, so the PR removes it with `git rm` and git history keeps it', call: 'handoff dropped (Q12)' }); continue; }
  if (p.startsWith('myna/') || p.startsWith('local-ai/')) {
    if (wikiMap[p] || p === 'local-ai/research/05-stt-models-and-endpoints.md') row({ path: p, action: 'wiki', target: 'docs/wiki/' + wikiMap[p], notes: '' });
    continue; // covered by the folder row
  }
  if (!isMd(p)) continue; // covered by a keep folder row (checked below)
  if (wikiMap[p]) { row({ path: p, action: 'wiki', target: 'docs/wiki/' + wikiMap[p], notes: 'research note (Q9)' }); continue; }
  const base = path.basename(p);
  if (/^(walk|outline)/.test(base)) { row({ path: p, action: 'drop', notes: 'walk or outline: finished working note (Q6)' }); continue; }
  if (OTHER_MD[p]) { const [a, t, why] = OTHER_MD[p]; row({ path: p, action: a, target: t ? 'docs/wiki/' + t : '', notes: `other markdown; builder's proposal: ${why}`, call: `other markdown: proposed ${a}` }); continue; }
  if (mergeRows[p]) { const m = mergeRows[p]; row({ path: p, action: 'merge', twin: m.n, mtext: m.t, notes: m.note, call: m.call }); continue; }
  row({ path: p, action: 'create' });
}
// Every non-markdown file must sit under a keep or wiki folder row.
for (const p of ALL) if (!isMd(p) && !rows.some(r => r.path.endsWith('/') && p.startsWith(r.path))) throw new Error('uncovered ' + p);

// ---------- create rows: milestone, parent, labels, state ----------
const head = t => (t.match(/^# (.+)$/m) || [])[1]?.trim();
const field = (t, k) => { const m = t.match(new RegExp(`^(?:\\*\\*)?${k}:?(?:\\*\\*)?:?\\s*(.*)$`, 'mi')) || t.match(new RegExp(`(?:^|· )${k}: ([a-z-]+)`, 'mi')); return m ? m[1].replace(/\*\*/g, '').trim() : ''; };
// Q21: a map beside a parent spec is a closed child of it; the parent carries what is left. Evidence: the PR that built the feature.
const MAP_CHILD = { 'echo-bleed/map.md': '#231', 'markdown-to-folder/map.md': '#254', 'meetings-mcp/map.md': '#253' };
const d0 = () => 'map beside the parent spec: a closed child of it (Q21); what is left stays on the parent';
const ROLES = ['needs-triage', 'needs-info', 'ready-for-agent', 'ready-for-human', 'wontfix'];
const src = p => fs.readFileSync(path.join(S, p), 'utf8');
for (const r of rows.filter(r => r.action === 'create')) {
  const t = src(r.path), f = top(r.path), d = MAP_CHILD[r.path] ? { v: 'done', ev: MAP_CHILD[r.path], note: d0(r.path) } : done[r.path];
  if (!d) throw new Error('no done-ness for ' + r.path);
  r.title = head(t) || path.basename(r.path, '.md');
  r.closed = d.v === 'done';
  r.evidence = d.ev; r.left = d.left;
  const cfg = FOLDERS[f];
  const ticket = isTicket(r.path);
  if (cfg) {
    r.ms = cfg.ms;
    if (cfg.parent === r.path) r.role = 'parent';
    else { r.role = 'ticket'; if (cfg.parent) r.parentPath = cfg.parent; if (cfg.twinParent) r.parentTwin = cfg.twinParent; }
  } else { r.ms = d.ms; r.role = 'parent'; if (!r.ms) throw new Error('no milestone ' + r.path); }
  const status = (field(t, 'Status').split(/[\s(.,;]/)[0] || '').toLowerCase();
  const type = (field(t, 'Type').split(/[\s·]/)[0] || '').toLowerCase();
  const labels = [];
  if (ROLES.includes(status) && !r.closed) labels.push(status);
  if (type && ['research', 'prototype', 'grilling', 'task'].includes(type)) labels.push('wayfinder:' + type);
  if (path.basename(r.path) === 'map.md' && !MAP_CHILD[r.path]) labels.push('wayfinder:map');
  r.labels = labels;
  const n = [];
  if (d.note) n.push(d.note);
  if (status && !ROLES.includes(status)) n.push(`Status: ${status}, so no triage label`);
  else if (status && r.closed) n.push(`closed, so no triage label`);
  if (!r.closed) n.push(`left: ${d.left}`);
  if (!ticket && r.role !== 'parent' && !MAP_CHILD[r.path]) n.push('not a ticket: issue in the milestone');
  r.notes = n.join('; ');
  if (/answer in body/.test(d.ev)) r.call = 'evidence is the `## Answer` section in the body';
}
// Second files in a folder with both spec and map.
for (const [f, other] of [['echo-bleed', 'echo-bleed/map.md'], ['markdown-to-folder', 'markdown-to-folder/map.md'], ['meetings-mcp', 'meetings-mcp/map.md']]) {
  const r = rows.find(x => x.path === other);
  r.call = (f === 'echo-bleed' ? 'folder has spec and map: spec is the parent' : `folder has spec and map: the spec's twin #${FOLDERS[f].twinParent} is the parent`) + '; the map is a closed child, `Part of` it, with no `wayfinder:map` label (Q21)';
}
for (const f of ['ask-meeting', 'markdown-to-folder', 'meetings-mcp']) {
  const r = rows.find(x => x.parentTwin === FOLDERS[f].twinParent);
  if (r) r.call = r.call || `parent is the existing issue #${FOLDERS[f].twinParent}; apply sets its milestone with one \`issue edit --milestone\`, its only edit to an existing issue (Q21)`;
}
// Titles: disambiguate repeats among new rows; none may equal an existing title.
const ghTitles = new Set(issues.map(i => i.title.toLowerCase()));
const creates = rows.filter(r => r.action === 'create');
const count = {}; for (const r of creates) count[r.title.toLowerCase()] = (count[r.title.toLowerCase()] || 0) + 1;
for (const r of creates) {
  if (count[r.title.toLowerCase()] > 1 || ghTitles.has(r.title.toLowerCase())) { r.notes += `${r.notes ? '; ' : ''}title gets " · ${r.ms}" to tell it apart`; r.title = `${r.title} · ${r.ms}`; }
  if (ghTitles.has(r.title.toLowerCase()) || r.title.includes('|')) throw new Error('title clash ' + r.title);
}

// ---------- ids and apply order ----------
rows.sort((a, b) => a.path < b.path ? -1 : 1);
rows.forEach((r, i) => { r.id = 'R' + String(i + 1).padStart(3, '0'); });
const byPath = Object.fromEntries(rows.map(r => [r.path, r]));
for (const r of creates) if (r.parentPath) r.parentId = byPath[r.parentPath].id;
const order = [...creates.filter(r => r.role === 'parent'), ...creates.filter(r => r.role !== 'parent')];
order.forEach((r, i) => { r.ord = i; });

// ---------- reference rewriting ----------
function ownerRow(p) { // row covering scratch path p (file or folder)
  if (byPath[p]) return byPath[p];
  return rows.filter(r => r.path.endsWith('/') && (p + '/').startsWith(r.path)).sort((a, b) => b.path.length - a.path.length)[0];
}
function wikiPathOf(p) { // docs/wiki path for a scratch path under a wiki row
  const r = ownerRow(p); if (!r || r.action !== 'wiki') return null;
  return r.path.endsWith('/') ? r.target + p.slice(r.path.length) : r.target;
}
// Resolve a link target written in scratch file `from` to {scratch} or {repo} path.
function resolve(from, target) {
  const clean = target.replace(/^<|>$/g, '').split('#')[0];
  if (!clean || /^[a-z]+:/i.test(clean)) return null;
  if (clean.startsWith('.scratch/')) return { scratch: clean.slice(9).replace(/\/$/, '') };
  const abs = path.posix.normalize(path.posix.join('.scratch', path.posix.dirname(from), clean));
  if (abs.startsWith('.scratch/')) return { scratch: abs.slice(9).replace(/\/$/, '') };
  if (abs.startsWith('../')) return null;
  return { repo: abs.replace(/\/$/, '') };
}
const exists = p => fs.existsSync(path.join(S, p));
// mode 'issue' (body of row `self`) or 'wiki' (page at docs/wiki path `self`)
function describe(sp, mode, self, text) {
  if (!exists(sp)) { const c = ALL.filter(p => p.startsWith(sp + '-') || p.startsWith(sp + '.')); if (c.length === 1) sp = c[0]; } // `issues/04` names `issues/04-….md`
  if (FOLDERS[sp]) return { inline: `the milestone “${FOLDERS[sp].ms}”`, link: `${text} (milestone “${FOLDERS[sp].ms}”)` };
  if (!byPath[sp] && fs.existsSync(path.join(S, sp)) && fs.statSync(path.join(S, sp)).isDirectory()) { // a folder of wiki pages
    const ws = ALL.filter(p => p.startsWith(sp + '/')).map(wikiPathOf);
    if (ws.length && ws.every(Boolean)) { const dir = path.posix.dirname(ws[0]) + '/'; const url = mode === 'issue' ? BLOB + dir : path.posix.relative(path.posix.dirname(self), dir) + '/'; return { inline: `[\`${dir}\`](${url})`, link: `[${text}](${url})` }; }
  }
  if (!byPath[sp] && fs.existsSync(path.join(S, sp)) && fs.statSync(path.join(S, sp)).isDirectory()) { // a folder of tickets
    const rs = ALL.filter(p => p.startsWith(sp + '/') && isMd(p)).map(p => byPath[p]);
    const ms = [...new Set(rs.map(r => r?.action === 'create' && r.ms))];
    if (rs.length && ms.length === 1 && ms[0]) { const words = `the issues in the milestone “${ms[0]}”`; return { inline: words, link: words }; }
  }
  const r = ownerRow(sp);
  if (!r) return null;
  if (r.action === 'create' && r.path === sp) {
    if (mode === 'issue' && r.ord < self.ord) return { inline: `{{${r.id}}}`, link: `${text} ({{${r.id}}})` };
    const words = `the issue “${r.title}”` + (mode === 'wiki' ? ` (milestone ${r.ms})` : '');
    return { inline: words, link: `${text} (${words})` };
  }
  if (r.action === 'merge' && r.path === sp) return mode === 'issue' ? { inline: `#${r.twin}`, link: `${text} (#${r.twin})` } : { inline: `[#${r.twin}](https://github.com/${GH}/issues/${r.twin})`, link: `[${text}](https://github.com/${GH}/issues/${r.twin})` };
  const w = wikiPathOf(sp);
  if (w) { const url = mode === 'issue' ? BLOB + w : path.posix.relative(path.posix.dirname(self), w) || '.'; return { inline: mode === 'issue' ? `[\`${w}\`](${url})` : `[\`${w}\`](${url})`, link: `[${text}](${url})` }; }
  if (r.action === 'drop') return { inline: 'a working note (not kept)', link: `${text} (a working note, not kept)` };
  if (r.action === 'keep') return { inline: `\`.scratch/${sp}\` (local only)`, link: `${text} (\`.scratch/${sp}\`, local only)` };
  // a feature folder: name its milestone
  const f = FOLDERS[sp] ? FOLDERS[sp].ms : null;
  if (f) return { inline: `the milestone “${f}”`, link: `${text} (milestone “${f}”)` };
  if (r.action === 'create' || r.action === 'merge') return null;
  return null;
}
function rewrite(text, from, mode, self) {
  const log = { links: 0, images: 0, unresolved: [] };
  // images to local files
  text = text.replace(/!\[([^\]]*)\]\(([^)\s]+)\)/g, (m, alt, t) => {
    if (/^https?:/.test(t)) return m;
    if (mode === 'wiki') { const res = resolve(from, t); if (res?.scratch) { const w = wikiPathOf(res.scratch); if (w) { log.links++; return `![${alt}](${path.posix.relative(path.posix.dirname(self), w)})`; } } else if (res?.repo) { log.links++; return `![${alt}](${path.posix.relative(path.posix.dirname(self), res.repo)})`; } }
    log.images++; return `(image removed: ${alt || 'local screenshot'})`;
  });
  text = text.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (m, t, target) => {
    const res = resolve(from, target);
    if (!res) return m;
    if (res.repo) {
      if (mode === 'wiki') { const rel = path.posix.relative(path.posix.dirname(self), res.repo) + (target.includes('#') ? '#' + target.split('#')[1] : ''); if (rel === target) return m; log.links++; return `[${t}](${rel})`; }
      log.links++; return `[${t}](${BLOB}${res.repo})`;
    }
    if (mode === 'wiki' && wikiPathOf(from) && wikiPathOf(res.scratch)) { // page to page inside the wiki
      const rel = path.posix.relative(path.posix.dirname(self), wikiPathOf(res.scratch)) + (target.includes('#') ? '#' + target.split('#')[1] : '');
      if (rel === target) return m; log.links++; return `[${t}](${rel})`;
    }
    const d = describe(res.scratch, mode, self, t);
    if (!d) { if (!exists(res.scratch)) { log.unresolved.push(target); return t; } log.unresolved.push(target); return m; }
    log.links++; return /^`?\.scratch\//.test(t) ? d.inline : d.link; // a path as link text would be rewritten again below (C-arch-2)
  });
  // bare .scratch/ paths, and backticked .md names that resolve to a scratch file
  text = text.replace(/`?\.scratch\/([A-Za-z0-9_.\/-]*[A-Za-z0-9_\/-])`?/g, (m, p) => {
    p = p.replace(/\/$/, '');
    if (/^(factory|trials)(\/|$)/.test(p)) return m;
    if (ownerRow(p)?.action === 'keep' && !byPath[p]) return m; // a keep path stays as written (AC19)
    const d = describe(p, mode, self, '`.scratch/' + p + '`');
    if (!d) { if (exists(p) && ownerRow(p)?.action === 'keep') return m; log.unresolved.push('.scratch/' + p); return m; }
    log.links++; return d.inline;
  });
  // bare relative paths in prose: `../spec.md`, `issues/02-x.md`
  text = text.replace(/(?<![\w\/`(\[.-])((?:\.\.\/)+[\w.\/-]*\w\.md|issues\/[\w.-]+\.md|(?:spec|map)\.md)(?![\w`)\]])/g, (m, p) => {
    let cand = path.posix.normalize(path.posix.join(path.posix.dirname(from), p));
    if (!exists(cand) && /^(spec|map)\.md$/.test(p)) cand = path.posix.join(top(from), p);
    if (cand.startsWith('..') || !exists(cand) || cand === from) return m;
    if (mode === 'wiki' && wikiPathOf(from) && wikiPathOf(cand)) return m;
    const d = describe(cand, mode, self, p);
    if (!d) return m;
    log.links++; return d.inline;
  });
  text = text.replace(/`([A-Za-z0-9_.\/-]+\.md)`/g, (m, p) => {
    for (const cand of [path.posix.join(path.posix.dirname(from), p), path.posix.join(top(from), p)]) {
      if (cand === from || !exists(cand) || cand.startsWith('..')) continue;
      if (mode === 'wiki' && wikiPathOf(from) && wikiPathOf(cand)) return m; // same layout after the move
      const d = describe(cand, mode, self, '`' + p + '`');
      if (d) { log.links++; return d.inline; }
    }
    return m;
  });
  // P2: on a line naming an upstream project, a #N that is not this repo's is that project's issue: write its URL
  if (mode === 'issue') text = text.split('\n').map(l => {
    const up = Object.keys(UPSTREAM).find(k => new RegExp(`\\b${k}\\b`).test(l));
    return up ? l.replace(BARE, (m, n) => known.has(+n) ? m : (log.links++, UPSTREAM[up] + n)) : l;
  }).join('\n');
  return { text, log };
}
const BARE = /(?<![\w\/&#-])#(\d+)\b/g; // a GitHub autolink to this repo's issue N

// ---------- leak removal (classes 1-4) ----------
const EMAIL = /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/g;
function scrub(text) {
  const log = {};
  const home = path.basename(process.env.HOME);
  text = text.replace(/\/(?:Users|home)\/[^\s/`'")\]]+/g, () => { log[1] = (log[1] || 0) + 1; return '~'; });
  if (home) text = text.split(home).join('(removed)');
  text = text.replace(EMAIL, m => m === 'git@github.com' ? m : (log[2] = (log[2] || 0) + 1, '(address removed)'));
  return { text, log };
}
const logNote = (l, s) => [l.links && `references rewritten: ${l.links}`, l.images && `local images removed: ${l.images}`, ...Object.entries(s).map(([c, n]) => `leak removed: class ${c} ×${n}`)].filter(Boolean).join('; ');

// ---------- texts ----------
const MIG = path.join(PACK, 'migration');
fs.rmSync(MIG, { recursive: true, force: true }); fs.mkdirSync(MIG);
const problems = [];
for (const r of rows) {
  if (r.action === 'create') {
    const { text, log } = rewrite(src(r.path), r.path, 'issue', r);
    const sc = scrub(text);
    let body = sc.text.replace(/\s+$/, '');
    if (r.parentId) body = `Part of {{${r.parentId}}}\n\n` + body;
    else if (r.parentTwin) body = `Part of #${r.parentTwin}\n\n` + body;
    body += `\n\n<!-- scratch-migration: ${r.id} -->\n`;
    if (body.length > 65536) throw new Error('too long ' + r.id);
    fs.writeFileSync(path.join(MIG, r.id + '.md'), body);
    r.text = `migration/${r.id}.md`;
    const ln = logNote(log, sc.log); if (ln) r.notes = [r.notes, ln].filter(Boolean).join('; ');
    if (log.unresolved.length) problems.push(`${r.id} unresolved: ${log.unresolved.join(', ')}`);
  } else if (r.action === 'merge' && r.mtext === 'text') {
    const draft = fs.readFileSync(path.join(GEN, 'merge', r.path.replace(/\//g, '__')), 'utf8');
    const { text, log } = rewrite(draft, r.path, 'issue', { ord: Infinity });
    const sc = scrub(text);
    fs.writeFileSync(path.join(MIG, r.id + '.md'), sc.text.replace(/\s+$/, '') + `\n\n<!-- scratch-migration: ${r.id} -->\n`);
    r.text = `migration/${r.id}.md`;
    const ln = logNote(log, sc.log); if (ln) r.notes = [r.notes, ln].filter(Boolean).join('; ');
  } else if (r.action === 'merge') r.text = 'nothing newer';
}
// P2: every bare #N in a text sent to GitHub resolves in this repo, and none sits on a line naming an upstream project
for (const f of fs.readdirSync(MIG).filter(f => f.endsWith('.md'))) fs.readFileSync(path.join(MIG, f), 'utf8').split('\n').forEach((l, i) => {
  for (const [, n] of l.matchAll(BARE)) if (!known.has(+n) || Object.keys(UPSTREAM).some(k => new RegExp(`\\b${k}\\b`).test(l))) problems.push(`${f}:${i + 1} bare #${n} is not this repo's issue (P2)`);
});
// Each merge twin's title and body as read now; apply stops if either changed before it writes (P1)
const twinHash = i => crypto.createHash('sha256').update(`${i.title}\n${i.body}`).digest('hex');
fs.writeFileSync(path.join(MIG, 'twins.sha256'), [...new Set(rows.filter(r => r.action === 'merge').map(r => r.twin))].sort((a, b) => a - b).map(n => `${twinHash(issues.find(i => i.number === n))}  #${n}`).join('\n') + '\n');

// ---------- wiki: copy untracked research notes, fix links in every page, scrub ----------
const WIKI = path.join(REPO, 'docs/wiki');
const wikiLog = {};
for (const [sp, w] of Object.entries(wikiMap).concat([['meeting-settings-ux/inventory.md', 'research/meeting-settings-ux/inventory.md']])) {
  fs.mkdirSync(path.dirname(path.join(WIKI, w)), { recursive: true });
  fs.copyFileSync(path.join(S, sp), path.join(WIKI, w));
}
// Q20: GitHub is the one source of status. A page's `Status:` line becomes a link to its milestone or issue,
// and the stories index loses its "all draft" claim and its frozen "Next up" list.
const ISSUES_URL = `https://github.com/${GH}/issues/`, MS_URL = `https://github.com/${GH}/milestone/`;
function tracked(wp) {
  const msLink = t => { const m = msAll.find(x => x.title === t); return m && `[milestone “${t}”](${MS_URL}${m.number})`; };
  let story = wp.match(/^docs\/wiki\/product\/stories\/(\d\d)-/), links = [];
  if (story) {
    const m = msAll.find(x => x.title.startsWith(story[1] + ' · ')), i = issues.find(x => x.title.startsWith(`Story ${story[1]}:`));
    links = [m && msLink(m.title), i && `[#${i.number}](${ISSUES_URL}${i.number})`].filter(Boolean);
  } else if (wp.startsWith('docs/wiki/local-ai/')) links = [msLink('10 · AI providers and models')];
  return links.length ? `Tracked in GitHub: ${links.join(' and ')}.` : `Tracked in GitHub: no milestone yet; see the [milestones](https://github.com/${GH}/milestones).`;
}
function statusLinks(wp, text) {
  text = text.replace(/^\**Status\b.*$/m, () => tracked(wp));
  if (wp === 'docs/wiki/product/stories/README.md') text = text.replace(/^All stories are \*\*draft\*\*\. /m, '').replace(/^## Next up\n[\s\S]*?(?=^\| # )/m, '');
  return text;
}
// Tracked pages are rewritten from their git-mv'd copy (the committed text), untracked ones from the copy just made.
const wikiPages = sh('git', ['-C', REPO, 'ls-files', '--others', '--cached', '--exclude-standard', 'docs/wiki']).split('\n').filter(p => p.endsWith('.md') && p !== 'docs/wiki/README.md');
const scratchOf = {}; // docs/wiki path -> scratch path
for (const r of rows.filter(r => r.action === 'wiki')) {
  if (r.path.endsWith('/')) for (const p of ALL.filter(p => p.startsWith(r.path) && !byPath[p])) scratchOf[r.target + p.slice(r.path.length)] = p;
  else scratchOf[r.target] = r.path;
}
for (const wp of wikiPages) {
  const sp = scratchOf[wp];
  if (!sp) { problems.push('wiki page with no row: ' + wp); continue; }
  const before = fs.readFileSync(path.join(S, sp), 'utf8'); // always from the source, so a re-run is idempotent
  const { text, log } = rewrite(before, sp, 'wiki', wp);
  const sc = scrub(text);
  fs.writeFileSync(path.join(REPO, wp), statusLinks(wp, sc.text));
  const ln = logNote(log, sc.log); if (ln) wikiLog[sp] = ln;
  if (log.unresolved.length) problems.push(`${wp} unresolved: ${log.unresolved.join(', ')}`);
}
for (const r of rows.filter(r => r.action === 'wiki')) {
  const own = r.path.endsWith('/') ? Object.entries(wikiLog).filter(([p]) => p.startsWith(r.path) && !byPath[p]).map(([p, l]) => `${p.slice(r.path.length)}: ${l}`) : (wikiLog[r.path] ? [wikiLog[r.path]] : []);
  if (own.length) r.notes = [r.notes, ...own].filter(Boolean).join('; ');
  if (!r.path.endsWith('/') && !fs.existsSync(path.join(REPO, r.target))) problems.push('wiki target missing ' + r.target);
}

// ---------- sources.sha256 ----------
const deleting = new Set(['create', 'merge', 'wiki', 'drop']);
const hashes = [];
for (const p of ALL) { const r = ownerRow(p); if (r && deleting.has(r.action)) hashes.push(`${crypto.createHash('sha256').update(fs.readFileSync(path.join(S, p))).digest('hex')}  ${p}`); }
fs.writeFileSync(path.join(MIG, 'sources.sha256'), hashes.join('\n') + '\n');

// ---------- evidence check (AC11, AC14) ----------
const originMain = sh('git', ['-C', REPO, 'rev-parse', 'origin/main']).trim();
function evidenceOk(ev) {
  if (!ev || /^resolved$/i.test(ev.trim()) || /^status/i.test(ev.trim())) return false;
  return ev.split(';').map(s => s.replace(/\s*\(.*\)$/, '').trim()).filter(Boolean).every(part => {
    if (part === 'answer in body') return true;
    let m;
    if ((m = part.match(/^#(\d+)$/))) return merged.has(+m[1]);
    if (/^[0-9a-f]{7,40}$/.test(part)) { try { execFileSync('git', ['-C', REPO, 'merge-base', '--is-ancestor', part, originMain]); return true; } catch { return false; } }
    const [file, sym] = part.split('::');
    let body; try { body = sh('git', ['-C', REPO, 'show', `${originMain}:${file}`]); } catch { return false; }
    return !sym || body.includes(sym);
  });
}
for (const r of creates) {
  if (r.closed && !evidenceOk(r.evidence)) problems.push(`${r.id} evidence does not resolve: ${r.evidence}`);
  if (/answer in body/.test(r.evidence) && !/^## Answer/m.test(src(r.path))) problems.push(`${r.id} answer in body but no ## Answer`);
}

// ---------- GitHub closes ----------
const openNow = issues.filter(i => i.state === 'OPEN' && i.number !== 258).sort((a, b) => a.number - b.number);
const dRows = Object.fromEntries(tsv('done-D.tsv').map(([n, v, ev, left]) => [+n, { v, ev, left }]));
const closes = openNow.map(i => {
  const d = dRows[i.number]; if (!d) throw new Error('no verdict for #' + i.number);
  if (d.v === 'close' && !evidenceOk(d.ev)) problems.push(`C${i.number} evidence does not resolve`);
  return { id: 'C' + i.number, n: i.number, title: i.title, v: d.v, ev: d.ev, left: d.left };
});

// ---------- names ----------
const nameRows = {};
for (const [kind, value, files, where] of names) {
  if (kind !== 'name') continue;
  const k = value.toLowerCase();
  const pub = where && !/not public/.test(where) ? where : 'kept: public company, product or account; first named in the repo by this job';
  (nameRows[k] ||= { value, where: new Set() }).where.add(pub);
}

// ---------- write migration.md ----------
const esc = s => String(s ?? '').replace(/\|/g, '\\|').replace(/\n/g, ' ');
const tbl = (hdr, rs) => [`| ${hdr.join(' | ')} |`, `|${hdr.map(() => '---').join('|')}|`, ...rs.map(r => `| ${r.map(esc).join(' | ')} |`)].join('\n');
const msNeeded = [...new Set(creates.map(r => r.ms))];
const msCreate = msNeeded.filter(m => !milestones.includes(m));
const lblNeeded = [...new Set(creates.flatMap(r => r.labels))];
const lblCreate = lblNeeded.filter(l => !labelsGH.includes(l));
const act = r => r.action === 'create' ? (r.closed ? 'create-closed' : 'create-open') : r.action;
const fileRows = rows.map(r => {
  let target = '';
  if (r.action === 'create') target = r.ms;
  else if (r.action === 'merge') target = `#${r.twin}`;
  else if (r.action === 'wiki') target = r.target;
  const ev = r.action === 'create' && r.closed ? r.evidence : '';
  const text = r.text?.startsWith('migration/') ? `[${r.text}](${r.text})` : (r.text || '');
  return [r.id, r.path, act(r), r.title || '', target, (r.labels || []).join(', '), ev, text, r.notes || ''];
});
const callRows = rows.filter(r => r.call).map(r => [r.id, r.path, r.call]);
const extraCalls = [
  ['—', 'Names table', 'company, product and account names no tracked file or issue names yet are kept (public vendors and publishers cited in research); none is removed'],
  ['—', 'Names table', 'the example speaker name in speaker-editing ticket 03 is kept as an invented example'],
  ['—', 'meeting text', 'the interview meeting title and participant name in the markdown-to-folder, meetings-mcp and ask-meeting specs are already public in #250 and #251; their merge rows send nothing of it'],
  ['—', 'meeting text', 'local-ai ticket 27 (docs/wiki/local-ai/issues/27-live-seatbelt-run.md) holds sample meeting lines from a live test; they read as a test fixture and were already committed'],
  ['—', 'leak-check.sh', 'pattern let through: `git@github.com` (an SSH remote, not an address)'],
  ['—', 'single maps', 'story milestone picks: live-text in 05 · Meetings, live-chapters in 16 · Summary; maps with no fitting story go to Ideas (none today)'],
  ['—', 'meeting-title/map.md', 'marked done: the built feature names the meeting after the write-up, not while recording as the map asks'],
  ['—', 'real-app checks', 'every ticket or issue whose only remaining work is the owner\'s real-app check stays open'],
  ['—', 'docs/wiki status (Q20)', "each wiki `Status:` line now links its GitHub milestone and story issue; stories with no milestone (02, 06, 08, 09, 11, 12, 13, 15, 17) and the phase 1 spec link the milestones list; local-ai tickets link the milestone “10 · AI providers and models”"],
  ['—', 'titles', 'repeated ticket titles (Real check, Settings row) get " · <milestone>" appended'],
  ['—', 'Names table', 'a name marked `removed` is written as `sha256:<hash of the lowercased name>` so the table itself does not publish it; leak-check.sh matches the hash'],
];
const md = `Built: ${BUILT.toISOString().slice(0, 16).replace('T', ' ')} UTC

# Migration table: #258

Approve, change or drop any row before apply. Row ids are stable within a build; \`{{R…}}\` becomes \`#<number>\` when apply writes back. A folder row covers every file below it that has no row of its own. Texts under [migration/](migration/) are exactly what apply sends; a closing comment is the row's evidence, built by apply as "Done: <evidence>".

Counts: ${Object.entries(rows.reduce((a, r) => (a[act(r)] = (a[act(r)] || 0) + 1, a), {})).map(([k, v]) => `${k} ${v}`).join(', ')}; GitHub closes: close ${closes.filter(c => c.v === 'close').length}, stays open ${closes.filter(c => c.v !== 'close').length}.

## Files

${tbl(['Row', 'Path', 'Action', 'Title', 'Target', 'Labels', 'Evidence', 'Text', 'Notes'], fileRows)}

## GitHub closes

Open issues at build time (\`gh issue list --state open --limit 500\`), except #258.

${tbl(['Row', 'Issue', 'Title', 'Action', 'Evidence', 'Left to do'], closes.map(c => [c.id, `#${c.n}`, c.title, c.v, c.ev, c.left]))}

## Names

Every person or company name found in a public text, and where it is already public. \`kept\` means it appears in no tracked file or issue yet and the builder proposes to keep it (see *Calls for the owner*).

${tbl(['Name', 'Where public'], Object.values(nameRows).sort((a, b) => a.value.localeCompare(b.value)).map(n => [n.value, [...n.where].join('; ')]))}

## Calls for the owner

${tbl(['Row', 'Path', 'Call (builder\'s proposal)'], [...callRows, ...extraCalls])}

## To create

${tbl(['Kind', 'Name'], [...lblCreate.map(l => ['label', l]), ...msCreate.map(m => ['milestone', m])])}
`;
fs.writeFileSync(path.join(PACK, 'migration.md'), md);
// Rows apply reads: the Files table and GitHub closes, plus per-row parent and order (in the Files table order is row order, parents first).
fs.writeFileSync(path.join(MIG, 'order.txt'), order.map(r => r.id).join('\n') + '\n');
console.log(`rows ${rows.length}, creates ${creates.length}, closes ${closes.filter(c => c.v === 'close').length}, milestones to create ${msCreate.length}, labels to create ${lblCreate.join(',')}`);
if (problems.length) { console.log('PROBLEMS:\n' + problems.join('\n')); process.exitCode = 1; }
