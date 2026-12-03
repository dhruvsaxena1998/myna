// PROTOTYPE v2, throwaway. Question: list instead of board, and a job sheet that shows what matters first, the rest one click away.
// Reads the real state (.scratch/factory/*/state.md) and packs (docs/factory/, or the job's worktree). Job 900 is a SAMPLE (proto-396 pack, made-up state).
// Run from a myna checkout: node prototype/build.mjs . && open prototype/index.html
import { readFileSync, readdirSync, writeFileSync, existsSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
const REPO = process.argv[2] ?? process.cwd(); // the myna checkout
const req = createRequire(join(REPO, 'factory/dashboard/package.json'));
const md = new (req('markdown-it'))({ html: false, linkify: true, typographer: true });
const YAML = req('yaml');

const slug = s => s.replace(/<[^>]+>/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 48);
function render(text, prefix) {
  text = text.replace(/^---\n[\s\S]*?\n---\n?/, '');
  let i = 0;
  return md.render(text).replace(/<h([1-4])>(.*?)<\/h\1>/g, (_, d, t) => `<h${d} id="${prefix}${slug(t)}-${i++}">${t}</h${d}>`);
}
const pack = (dir, id) => {
  if (!existsSync(dir)) return [];
  const out = [];
  for (const f of readdirSync(dir).sort()) {
    const p = join(dir, f);
    if (statSync(p).isDirectory()) { if (f === 'research') for (const r of readdirSync(p).filter(x => x.endsWith('.md'))) out.push({ name: `research/${r}`, html: render(readFileSync(join(p, r), 'utf8'), `${id}-r${out.length}-`) }); continue; }
    if (f === 'events.md') { out.push({ name: f, events: readFileSync(p, 'utf8').split('\n').map(l => l.match(/^(\d{4}-\d\d-\d\d) (\d\d:\d\d) ([\w-]+): (.*)$/)).filter(Boolean).map(m => ({ day: m[1], time: m[2], actor: m[3], what: md.renderInline(m[4]) })) }); continue; }
    if (f.endsWith('.md')) { const t = readFileSync(p, 'utf8'); out.push({ name: f, html: render(t, `${id}-${out.length}-`), words: t.split(/\s+/).length }); }
  }
  return out;
};

const jobs = [];
const SF = join(REPO, '.scratch/factory');
for (const id of readdirSync(SF)) {
  const sp = join(SF, id, 'state.md');
  if (!existsSync(sp)) continue;
  const s = YAML.parse(readFileSync(sp, 'utf8').match(/^---\n([\s\S]*?)\n---/)[1]);
  const rel = `docs/factory/${s.id}-${s.slug}`;
  const dir = s.worktree && existsSync(join(s.worktree, rel)) ? join(s.worktree, rel) : join(REPO, rel);
  jobs.push({ ...s, files: pack(dir, s.id) });
}
// SAMPLE in-flight job so the "Needs you" and "In progress" sections have something real-looking in them
jobs.push({ id: 900, slug: 'search-dictations', title: 'Search dictations (SAMPLE)', stage: 'spec', waiting: 'questions', risk: 'medium', open_questions: 1, stage_since: '2026-12-03T18:40:00', sample: true, files: pack(join(REPO, 'factory/dashboard/proto-396/packs/900-search-dictations'), 900) });
jobs.push({ id: 901, slug: 'sample-build', title: 'Pill shows the live word count (SAMPLE)', stage: 'build', waiting: null, risk: 'low', round: 1, stage_since: '2026-12-03T19:10:00', sample: true, files: [] });

const html = readFileSync(new URL('./shell.html', import.meta.url), 'utf8').replace('/*DATA*/', () => `const JOBS=${JSON.stringify(jobs).replace(/</g, '\\u003c')};`);
writeFileSync(new URL('./index.html', import.meta.url), html);
console.log(`wrote index.html: ${jobs.length} jobs`);
