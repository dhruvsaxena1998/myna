// PROTOTYPE (#396): renders each pack as written. Display rules come from how the files are written:
//   tabs = the files a pack has; sidebar = ## headings; ## = an always-open block, except "## Round n" (collapsible,
//   the last one open); ### = a collapsible item (open under "## Open" in questions.md); trial files = one collapsible
//   each, last open; events.md lines (YYYY-MM-DD HH:MM actor: text) = a table by day. Nothing is summarised.
// Run: node build.mjs && open index.html
import { readFileSync, readdirSync, existsSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import MarkdownIt from 'markdown-it';
const md = new MarkdownIt({ html: false, linkify: true });

const KNOWN = [
  ['spec', 'Spec', f => f === 'spec.md'], ['design', 'Design', f => f === 'design.md'],
  ['questions', 'Questions', f => f === 'questions.md'], ['context', 'Context', f => f === 'context.md'],
  ['research', 'Research', f => f.startsWith('research/')], ['prototype', 'Prototype', f => f === 'prototype.md'],
  ['verify', 'Evidence', f => f === 'verify.md'], ['trials', 'Trials', f => /^trial-\d+\.md$/.test(f)],
  ['build', 'Build', f => f === 'build.md'], ['events', 'Timeline', f => f === 'events.md'], ['analytics', 'Analytics', f => f === 'analytics.json'],
];
const files = dir => readdirSync(dir).flatMap(f => statSync(join(dir, f)).isDirectory()
  ? (f === 'research' ? readdirSync(join(dir, f)).filter(x => x.endsWith('.md')).map(x => `research/${x}`) : [])
  : f.endsWith('.md') || f === 'analytics.json' ? [f] : []);
const front = t => { const m = t.match(/^---\n([\s\S]*?)\n---\n?/); return [m ? Object.fromEntries(m[1].split('\n').map(l => l.split(/:\s*/, 2))) : {}, m ? t.slice(m[0].length) : t]; };
const strip = h => h.replace(/<[^>]+>/g, '');
let n = 0; const uid = s => 'h' + n++ + '-' + strip(s).toLowerCase().replace(/[^a-z0-9]+/g, '-').slice(0, 40);
const snip = h => strip(h).replace(/\s+/g, ' ').trim().slice(0, 160);
let INDEX; // search entries for the job being built: { k: tab key, cat, title, desc, id }
const chips = h => h.replace(/<code>\[(test|reading|after apply|screenshot)\]<\/code>/g, (_, t) => `<span class="chip ${t.split(' ')[0]}">${t}</span>`);

function structure(html, { dropH1, nav, key, tabName, prefix = tabName }) {
  const parts = html.split(/(?=<h[1-3]>)/); let pre = '', secs = [];
  for (const p of parts) {
    const m = p.match(/^<h([1-3])>(.*?)<\/h\1>([\s\S]*)$/);
    if (!m) { (secs.length ? (secs.at(-1).subs.at(-1) || secs.at(-1)).body += p : pre += p); continue; }
    const [, lvl, head, body] = m;
    if (lvl === '1') { pre += dropH1 ? body : `<h1>${head}</h1>${body}`; continue; }
    if (lvl === '2' || !secs.length) secs.push({ head, body: lvl === '2' ? body : `<h3>${head}</h3>${body}`, subs: [] });
    else secs.at(-1).subs.push({ head, body });
  }
  const rounds = secs.filter(s => /^Round \d/.test(strip(s.head)));
  return pre + secs.map(s => {
    const id = uid(s.head); nav.push([id, strip(s.head)]);
    INDEX.push({ k: key, cat: prefix, title: strip(s.head), desc: snip(s.body), id });
    const subs = s.subs.map(x => {
      const sid = uid(x.head);
      INDEX.push({ k: key, cat: `${prefix} › ${strip(s.head)}`, title: strip(x.head), desc: snip(x.body), id: sid });
      const who = (x.body.match(/\((user|enrich|foreman)\)\s*<\/p>\s*$/) || [])[1];
      const open = key === 'questions' && strip(s.head) === 'Open';
      return `<details class="item" id="${sid}"${open ? ' open' : ''}><summary>${x.head}${who ? ` <span class="chip">${who}</span>` : ''}</summary><div>${x.body}</div></details>`;
    }).join('');
    const inner = s.body + subs;
    if (rounds.includes(s)) return `<details class="round" id="${id}"${s === rounds.at(-1) ? ' open' : ''}><summary>${s.head}</summary>${inner}</details>`;
    return `<section class="block" id="${id}"><h2>${s.head}</h2>${inner}${s.subs.length ? '' : ''}</section>`;
  }).join('');
}

function timeline(text, key) {
  const rows = text.split('\n').map(l => l.match(/^(\d{4}-\d\d-\d\d) (\d\d:\d\d) ([\w-]+): (.*)$/)).filter(Boolean);
  let prev, day, out = '';
  for (const [, d, t, actor, what] of rows) {
    const at = new Date(`${d}T${t}`); const gap = prev ? Math.round((at - prev) / 60000) : 0; prev = at;
    if (d !== day) { out += `${day ? '</table>' : ''}<h3>${d}</h3><table class="tl"><tr><th>Time</th><th>+min</th><th>Who</th><th>What happened</th></tr>`; day = d; }
    const rid = uid(d + t + actor); INDEX.push({ k: key, cat: `Timeline › ${d}`, title: `${t} ${actor}`, desc: snip(what), id: rid });
    out += `<tr id="${rid}"${gap >= 30 ? ' class="long"' : ''}><td>${t}</td><td>${gap ? '+' + gap : ''}</td><td><span class="actor ${actor}">${actor}</span></td><td>${md.renderInline(what)}</td></tr>`;
  }
  return out + '</table>';
}

const jobs = readdirSync('packs').map(id => {
  INDEX = [];
  const dir = join('packs', id), all = files(dir).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));
  const read = f => front(readFileSync(join(dir, f), 'utf8'));
  const title = existsSync(join(dir, 'spec.md')) ? read('spec.md')[0].title : id;
  const groups = [...KNOWN.map(([key, name, test]) => ({ key, name, files: all.filter(test) })),
    ...all.filter(f => !KNOWN.some(k => k[2](f))).map(f => ({ key: f.replace(/\W/g, '_'), name: f.replace(/\.md$/, '').replace(/^./, c => c.toUpperCase()), files: [f] }))];
  const tabs = groups.filter(g => g.files.some(f => read(f)[1].trim())).map(g => {
    const nav = [], multi = g.files.length > 1;
    const html = g.files.map((f, i) => {
      const body = read(f)[1];
      if (g.key === 'events') return `<div id="tlviz"></div><article>${timeline(body, g.key)}</article>`;
      if (g.key === 'analytics') return `<div id="anviz"></div>`;
      const h = chips(structure(md.render(body), { dropH1: !multi || g.key === 'trials', nav: multi ? [] : nav, key: g.key, tabName: g.name, prefix: multi ? `${g.name} › ${f}` : g.name }));
      const hh = h.replace(/<tr>\s*<td>(AC\d+)<\/td>([\s\S]*?)<\/tr>/g, (row, ac, rest) => {
        const rid = uid(ac + '-' + g.key + i); const cells = rest.match(/<td>([\s\S]*?)<\/td>/g) || [];
        INDEX.push({ k: g.key, cat: `${g.name} › acceptance criteria`, title: ac, desc: snip(cells.at(-1) || ''), id: rid });
        return row.replace('<tr>', `<tr id="${rid}">`);
      });
      if (!multi) return `<article>${hh}</article>`;
      const id = uid(f), t = (body.match(/^# (.*)$/m) || [, f])[1]; nav.push([id, t, true]);
      INDEX.push({ k: g.key, cat: g.name, title: strip(md.renderInline(t)), desc: f, id });
      return `<details class="file" id="${id}"${i === g.files.length - 1 ? ' open' : ''}><summary>${md.renderInline(t)} <span class="src">${f}</span></summary><article>${hh}</article></details>`;
    }).join('');
    let badge = multi ? `${g.files.length}` : '';
    if (g.key === 'questions') { const q = read(g.files[0])[1]; const open = (q.split(/^## Answered/m)[0].match(/^### /gm) || []).length; badge = open ? `${open} open` : ''; }
    return { key: g.key, name: g.name, badge, html, nav, src: g.files.join(', ') };
  });
  tabs.forEach(t => INDEX.push({ k: t.key, cat: 'Tab', title: t.name, desc: t.src, id: '' }));
  const ev = existsSync(join(dir, 'events.md')) ? read('events.md')[1].split('\n').map(l => l.match(/^(\d{4}-\d\d-\d\d) (\d\d:\d\d) ([\w-]+): (.*)$/)).filter(Boolean).map(([, d, t, actor, what]) => ({ t: `${d}T${t}`, actor, what })) : [];
  const analytics = existsSync(join(dir, 'analytics.json')) ? JSON.parse(readFileSync(join(dir, 'analytics.json'), 'utf8')) : null;
  return { id, title, tabs, index: INDEX, ev, analytics };
});

const css = `:root{--bg:#fafaf9;--fg:#1c1917;--muted:#78716c;--line:#e7e5e4;--card:#fff;--accent:#2563eb;--warn:#b45309;--ok:#15803d;--chip:#f5f5f4}
@media (prefers-color-scheme:dark){:root{--bg:#0c0a09;--fg:#e7e5e4;--muted:#a8a29e;--line:#292524;--card:#1c1917;--accent:#60a5fa;--warn:#f59e0b;--ok:#4ade80;--chip:#292524}}
*{box-sizing:border-box}body{margin:0;font:15px/1.6 system-ui,sans-serif;background:var(--bg);color:var(--fg)}
.proto{background:#fde68a;color:#78350f;padding:6px 16px;font-size:13px}
header{padding:14px 24px 0;border-bottom:1px solid var(--line)}header h1{font-size:19px;margin:0 0 10px}
.tabs{display:flex;gap:2px;flex-wrap:wrap}.tabs button{border:0;background:none;color:var(--muted);padding:8px 12px;font:inherit;cursor:pointer;border-bottom:2px solid transparent}
.tabs button.on{color:var(--fg);border-color:var(--accent);font-weight:600}.badge{font-size:11px;background:var(--chip);border-radius:9px;padding:0 6px;margin-left:4px}.badge.open{background:var(--warn);color:#fff}
.wrap{display:grid;grid-template-columns:230px minmax(0,1fr);gap:28px;padding:20px 24px;max-width:1320px}
nav{position:sticky;top:12px;align-self:start;font-size:13px;max-height:90vh;overflow:auto}nav a{display:block;color:var(--muted);text-decoration:none;padding:3px 0}nav a.f{color:var(--fg);font-weight:600}nav a:hover{color:var(--fg)}
.bar{display:flex;justify-content:space-between;color:var(--muted);font-size:12px;margin-bottom:10px}.bar button{font:inherit;border:1px solid var(--line);background:var(--card);color:var(--fg);border-radius:6px;padding:2px 8px;cursor:pointer;margin-left:4px}
article{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:4px 20px 14px;margin-bottom:14px}
.block{padding:12px 0;border-bottom:1px solid var(--line)}.block:last-child{border:0}.block>h2{font-size:16px;margin:0 0 8px}
details.round{border:1px solid var(--line);border-radius:8px;margin:12px 0;padding:0 14px}details.round>summary{font-weight:600;padding:10px 0;cursor:pointer}
details.item{border-bottom:1px solid var(--line)}details.item>summary{padding:7px 0;cursor:pointer;font-weight:500}details.item>div{padding:0 0 8px 18px}
details.file{margin-bottom:12px}details.file>summary{font-weight:600;padding:8px 0;cursor:pointer}.src{color:var(--muted);font-weight:400;font-size:12px}
code{background:var(--chip);padding:0 4px;border-radius:3px;font-size:13px}pre code{display:block;padding:8px;overflow:auto}
table{border-collapse:collapse;width:100%;font-size:13.5px;display:block;overflow:auto}td,th{border-bottom:1px solid var(--line);padding:5px 8px;text-align:left;vertical-align:top}td:first-child{white-space:nowrap;font-weight:600}
li{margin:4px 0}.chip{font-size:11px;padding:1px 7px;border-radius:10px;background:var(--chip);white-space:nowrap;font-weight:500}.chip.test{color:var(--ok)}.chip.reading,.chip.screenshot{color:var(--warn)}.chip.after{color:var(--accent)}
#ck{position:fixed;inset:0;background:#0006;display:none;align-items:flex-start;justify-content:center;padding-top:10vh;z-index:9}#ck.on{display:flex}
#ck .box{width:min(720px,92vw);background:var(--card);border:1px solid var(--line);border-radius:12px;box-shadow:0 20px 60px #0005;overflow:hidden}
#ck input{width:100%;border:0;border-bottom:1px solid var(--line);padding:14px 16px;font:inherit;font-size:16px;background:var(--card);color:var(--fg);outline:0}
#ck ul{list-style:none;margin:0;padding:6px;max-height:60vh;overflow:auto}#ck li{padding:8px 10px;border-radius:8px;cursor:pointer;margin:0}#ck li.on{background:var(--chip)}
#ck .t{font-weight:600}#ck .c{font-size:11px;color:var(--accent);margin-left:8px}#ck .d{font-size:12.5px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}#ck mark{background:#fde68a;color:#000;border-radius:2px}
#ck .hint{font-size:11px;color:var(--muted);padding:6px 16px;border-top:1px solid var(--line)}.kbd{border:1px solid var(--line);border-radius:4px;padding:0 5px;font-size:11px}
.flash{animation:fl 1.6s}@keyframes fl{0%,40%{background:#fde68a66}}
:root{--s1:#257de0;--s2:#f47230;--s3:#00b894;--s4:#f2a600;--s5:#ee7fac;--s6:#008a17;--s7:#6a4ce2}
@media (prefers-color-scheme:dark){:root{--s1:#338ced;--s2:#e76624;--s3:#00a888;--s4:#d28e05;--s5:#e24d8b;--s6:#0aac23;--s7:#9887ef}}
:root{--g1:var(--s1);--g2:var(--s3);--g3:var(--s4);--g4:var(--s7)}
.vizcard{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:14px 18px;margin-bottom:14px}.vh{font-size:12px;color:var(--muted);margin:6px 0}
svg.viz{width:100%;height:auto;display:block}svg .grid{stroke:var(--line)}svg .axis{fill:var(--muted);font-size:11px}svg .lbl{fill:var(--fg);font-size:12px}svg .val{fill:var(--muted);font-size:11px}
svg rect[data-tip]:hover{stroke:var(--fg);stroke-width:1.5}svg .fail{stroke:var(--warn);stroke-dasharray:3 3}svg .failt{fill:var(--warn);font-size:10px}
#tip{position:fixed;display:none;z-index:20;max-width:330px;background:var(--card);border:1px solid var(--line);border-radius:8px;padding:8px 10px;font-size:12px;box-shadow:0 8px 24px #0003;pointer-events:none}.tl-ev{color:var(--muted);margin-top:3px}
.strip{display:flex;gap:2px;height:22px;border-radius:5px;overflow:hidden;margin:6px 0 12px}.strip>div{min-width:2px}.strip.tall{height:30px}.strip.tall span{font-size:11px;color:#fff;padding:0 6px;line-height:30px;white-space:nowrap;overflow:hidden;display:block}
.two{display:grid;grid-template-columns:1fr 1fr;gap:24px}.vt{display:table}.vt td{border:0;padding:3px 6px;font-weight:400}.vt td:first-child{font-weight:400}
.sw{display:inline-block;width:10px;height:10px;border-radius:3px;margin-right:6px;vertical-align:-1px}.ib{display:block;height:8px;border-radius:0 4px 4px 0}.ibw{flex:1;display:block}
ul.long{font-size:13px;padding-left:18px}details.stretch{border-bottom:1px solid var(--line);padding:4px 0}details.stretch summary{display:flex;align-items:center;gap:8px;cursor:pointer}
.when{color:var(--muted);font-size:12px;width:170px}.warnc{color:var(--warn);font-size:12px}
.kpis{display:flex;gap:28px;margin-bottom:12px;flex-wrap:wrap}.kpis div{font-size:12px;color:var(--muted)}.kpis b{display:block;font-size:22px;color:var(--fg)}.kpis b.muted{color:var(--muted);font-size:16px;padding-top:6px}
.ahead,.arow summary,.asub{display:grid;grid-template-columns:180px 70px 80px 70px 80px 1fr 60px;gap:8px;align-items:center;font-size:13px;padding:5px 0}.ahead{color:var(--muted);font-size:12px;border-bottom:1px solid var(--line)}
.arow{border-bottom:1px solid var(--line)}.arow summary{cursor:pointer}.asub{color:var(--muted);padding-left:14px}.ag{color:var(--muted);font-size:12px}.at{text-align:right;font-variant-numeric:tabular-nums}
.legend{display:flex;gap:14px;font-size:12px;margin:4px 0 8px}.mrow{display:grid;grid-template-columns:140px 1fr 80px;gap:8px;align-items:center;font-size:12.5px;padding:2px 0}.mv{text-align:right;color:var(--muted)}
.vnote{font-size:12px;color:var(--muted)}
#vbar{position:fixed;bottom:14px;left:50%;transform:translateX(-50%);display:none;gap:6px;align-items:center;background:#1c1917;color:#fff;border-radius:10px;padding:6px 10px;font-size:12px;z-index:10;box-shadow:0 8px 24px #0005}
#vbar button{font:inherit;border:1px solid #57534e;background:none;color:#e7e5e4;border-radius:6px;padding:3px 9px;cursor:pointer}#vbar button.on{background:#fde68a;color:#000;border-color:#fde68a}
table.tl td:first-child{font-weight:400;color:var(--muted)}table.tl td:nth-child(2){color:var(--muted);font-size:12px}tr.long td:nth-child(2){color:var(--warn);font-weight:600}
.actor{font-size:11px;padding:1px 7px;border-radius:10px;background:var(--chip)}.actor.user{background:var(--warn);color:#fff}.actor.trial{color:var(--accent)}.actor.builder{color:var(--ok)}`;
writeFileSync('index.html', `<!doctype html><html><head><meta charset="utf-8"><title>PROTOTYPE · #396 pack view</title><style>${css}</style></head><body>
<div class="proto">PROTOTYPE for #396. Each pack is rendered as written; display follows how the files are written (see build.mjs header). Job: <select id="job"></select>
 · 258's spec.md and design.md are its original text regrouped (make-spec-258.mjs); other 258 files are copied unchanged. #900 is invented.</div>
<div id="ck"><div class="box"><input id="q" placeholder="Search this job: criteria, questions, rounds, events… (also other jobs)"><ul id="res"></ul><div class="hint"><span class="kbd">↑↓</span> move · <span class="kbd">Enter</span> open · <span class="kbd">Esc</span> close</div></div></div>
<header><h1 id="title"></h1><div style="float:right;margin-top:-34px"><button onclick="ck()" style="font:inherit;font-size:13px;border:1px solid var(--line);background:var(--card);color:var(--muted);border-radius:8px;padding:4px 10px;cursor:pointer">Search <span class="kbd">⌘K</span></button></div><div class="tabs" id="tabs"></div></header>
<div class="wrap"><nav id="nav"></nav><main id="main"></main></div>
<script>const JOBS=${JSON.stringify(jobs)};
${['client.js', 'viz.js'].map(f => readFileSync(f, 'utf8')).join('\n').replace(/<\/script/gi, '<\\/script')}
</script></body></html>`);
console.log(jobs.map(j => j.id + ': ' + j.tabs.map(t => t.name).join(' | ')).join('\n'));
