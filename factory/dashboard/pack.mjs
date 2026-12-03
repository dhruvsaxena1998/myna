// The pack view renderer (#414, #422): a pack folder (.claude/skills/factory/format.md) as the job sheet's tabs and
// Overview. Its HTML and JSON contract with the Svelte side is CONTRACT.md, beside this file.
import fs from "node:fs";
import path from "node:path";
import YAML from "yaml";
import MarkdownIt from "markdown-it";

const md = new MarkdownIt({ html: false, linkify: true }); // html: false escapes any raw HTML in pack text
const esc = md.utils.escapeHtml;
// A `#` heading that isn't the file's title renders as a small label (AC49).
md.renderer.rules.heading_open = (t, i, o, env, self) => (t[i].tag === "h1" ? '<p class="label">' : self.renderToken(t, i, o));
md.renderer.rules.heading_close = (t, i, o, env, self) => (t[i].tag === "h1" ? "</p>\n" : self.renderToken(t, i, o));
// Inline code that names a file or folder (`a/b`, `x.md`) is underlined like a link.
const FILE = /^[\w.~-]*(\/[\w.<>-]*)+$|^[\w.-]+\.[a-z][\w]{0,5}$|^[\w.-]+\/$/;
md.renderer.rules.code_inline = (t, i) => `<code${FILE.test(t[i].content) ? ' class="file"' : ""}>${esc(t[i].content)}</code>`;

export function frontmatter(text) {
  const m = /^---\n([\s\S]*?)\n---/.exec(text);
  return m ? YAML.parse(m[1]) ?? {} : {};
}

/** `YYYY-MM-DD HH:MM actor: text` lines; anything else is skipped. */
export function parseEvents(text, job) {
  return text
    .split("\n")
    .map((l) => /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}) ([\w-]+): (.*)$/.exec(l))
    .filter(Boolean)
    .map(([, time, actor, what]) => ({ time, actor, what, job }));
}

const read = (p) => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "");
const stripFront = (text) => text.replace(/^---\n(?:[\s\S]*?\n)?---(\n|$)/, "");
const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 60);
const base = (f) => f.replace(/^.*\//, "").replace(/\.md$/, "");
const words = (text) => text.split(/\s+/).filter(Boolean).length;
/** A preview: the first `n` characters, then an ellipsis when there were more. */
const first = (s, n) => (s.length > n ? `${s.slice(0, n)}…` : s);
/** Cut to at most `n` characters, the last one an ellipsis when cut. */
const cut = (s, n) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);

/** Plain text of an inline token: its text and code, without markdown markup. */
const inlineText = (t) => (t?.children ?? []).map((c) => (c.type === "text" || c.type === "code_inline" ? c.content : c.type.endsWith("break") ? " " : "")).join("");
const textOf = (tokens) => tokens.filter((t) => t.type === "inline").map(inlineText).join(" ").replace(/\s+/g, " ").trim();
const paragraphs = (tokens) => tokens.flatMap((t, i) => (t.type === "paragraph_open" ? [textOf([tokens[i + 1]])] : []));

const TAGS = /\[(test|reading|screenshot|after apply)\]/g;
const WORDS = /\b(pass(?:ed)?|fail(?:ed)?|guilty|acquitted|waiting)\b/gi;
const tone = (w) => (/^(pass|acq)/i.test(w) ? "green" : /^(fail|guilty)/i.test(w) ? "red" : "amber");
/** Replace in the text of `html` only: never inside a tag or in code. */
const outsideCode = (html, re, f) => html.split(/(<pre[\s\S]*?<\/pre>|<code[ >][\s\S]*?<\/code>|<[^>]+>)/).map((part, i) => (i % 2 ? part : part.replace(re, f))).join("");
/** Check tags become chips on every tab (AC50). */
const tagChips = (html) => outsideCode(html, TAGS, (_, t) => `<span class="chip">${t}</span>`);
/** Verdict words become coloured chips in table cells and ###/#### headings (AC50; Evidence and Trials only). */
const wordChips = (html) =>
  html.replace(/<(td|th|h3|h4)((?: [^>]*)?)>([\s\S]*?)<\/\1>/g, (_, tag, attrs, inner) => `<${tag}${attrs}>${outsideCode(inner, WORDS, (w) => `<span class="chip chip-${tone(w)}">${w}</span>`)}</${tag}>`);

/** A file's tokens split at level-0 `##` and `###` headings; the first part is the lead. The file's title `#` is dropped. */
function parse(text) {
  const env = {};
  const tokens = md.parse(stripFront(text), env);
  if (tokens[0]?.type === "heading_open" && tokens[0].tag === "h1") tokens.splice(0, 3); // AC49
  const parts = [{ level: 0, tokens: [] }];
  for (let i = 0; i < tokens.length; i++) {
    const t = tokens[i];
    if (t.type === "heading_open" && t.level === 0 && (t.tag === "h2" || t.tag === "h3")) {
      parts.push({ level: t.tag === "h2" ? 2 : 3, title: inlineText(tokens[i + 1]).trim(), inline: tokens[i + 1], tokens: [] });
      i += 2;
    } else parts.at(-1).tokens.push(t);
  }
  const sections = [];
  const loose = []; // `###` before the first `##`
  for (const p of parts.slice(1)) {
    if (p.level === 2) sections.push({ ...p, items: [] });
    else (sections.at(-1)?.items ?? loose).push(p);
  }
  return { env, lead: parts[0].tokens, loose, sections };
}

const roundN = (s) => Number(/^Round (\d+)/.exec(s.title)?.[1] ?? NaN);
/** Build and Evidence: `## Round <n>` sections highest first, then the others in file order. */
const roundsFirst = (secs) => [...secs.filter((s) => !Number.isNaN(roundN(s))).sort((a, b) => roundN(b) - roundN(a)), ...secs.filter((s) => Number.isNaN(roundN(s)))];
const isVerdict = (s) => /verdict/i.test(s.title);

/** What starts open, per file (AC37 to AC43, AC47). */
const RULES = {
  default: { h2: () => true, h3: () => true },
  spec: { h2: (s) => /^(Problem|Behaviou?r)$/.test(s.title), h3: () => true, navItems: true },
  questions: { h2: () => true, h3: (t, sec) => sec === "Open", questions: true },
  build: { order: roundsFirst, h2: (s, i) => i === 0, h3: (t) => /^What changed/.test(t) },
  verify: { order: roundsFirst, h2: (s, i) => i === 0, h3: () => false },
  trial: { h2: isVerdict, h3: () => false },
};

/**
 * One file as foldable html (markup: CONTRACT.md). Pushes its `##` headings to `nav` at `depth`; `ids` keeps ids
 * unique within the tab. Returns the html and the displayed sections with their ids (the Overview links into them).
 */
function renderFile(text, { prefix, nav, depth, ids, rules }) {
  const { env, lead, loose, sections } = parse(text);
  const render = (tokens) => md.renderer.render(tokens, md.options, env);
  const inline = (p) => md.renderer.renderInline(p.inline.children, md.options, env);
  const uid = (s) => {
    let id = `${prefix}-${slug(s) || "x"}`;
    for (let n = 2; ids.has(id); n++) id = `${prefix}-${slug(s) || "x"}-${n}`;
    return ids.add(id), id;
  };
  /** Questions aren't folds: the title, the full answer, then a folded Context when the entry says more than its answer. */
  const question = (p, sec) => {
    const id = uid(`${sec}-${p.title}`);
    const at = p.tokens.findIndex((t, i) => t.type === "inline" && p.tokens[i - 1]?.type === "paragraph_open" && /^Answer:/.test(textOf([t])));
    const who = at >= 0 && /\((user|enrich)\)$/.exec(textOf([p.tokens[at]]))?.[1];
    const sup = paragraphs(p.tokens).find((x) => /^superseded by Q\d+/i.test(x));
    const chips = (who ? ` <span class="chip">${who}</span>` : "") + (sup ? ` <span class="chip chip-amber">superseded · ${/Q\d+/i.exec(sup)[0].toUpperCase()}</span>` : "");
    const head = `<h3>${inline(p)}${chips}</h3>`;
    if (at < 0) return { id, title: p.title, html: `<div id="${id}" class="q">${head}${render(p.tokens)}</div>` };
    const answer = render(p.tokens.slice(at - 1, at + 2)).replace(/^<p>Answer:\s*/, '<p class="answer"><b>Answer:</b> ').replace(/\s*\((user|enrich)\)<\/p>/, "</p>"); // the chip says who
    const rest = [...p.tokens.slice(0, at - 1), ...p.tokens.slice(at + 2)];
    const ctx = rest.length ? `<details id="${id}-context" class="ctx" data-fold><summary>Context</summary>${render(rest)}</details>` : "";
    return { id, title: p.title, html: `<div id="${id}" class="q">${head}${answer}${ctx}</div>` };
  };
  const item = (p, sec) => {
    if (rules.questions) return question(p, sec);
    const id = uid(`${sec}-${p.title}`);
    const paras = paragraphs(p.tokens);
    const pv = paras.length ? `<span class="pv only-closed">${esc(first(paras[0], 160))}</span>` : "";
    return {
      id,
      title: p.title,
      html: `<details id="${id}" class="i" data-fold${rules.h3(p.title, sec) ? " open" : ""}><summary><div class="item"><h3>${inline(p)}</h3>${pv}</div></summary><div class="in">${render(p.tokens)}</div></details>`,
    };
  };
  let out = render(lead) + loose.map((p) => item(p, "").html).join("");
  const shown = (rules.order ?? ((s) => s))(sections).map((s, i) => {
    const id = uid(s.title);
    nav.push({ id, title: s.title, depth });
    const qn = (p) => Number(/^Q(\d+)/i.exec(p.title)?.[1] ?? Infinity);
    // Agents don't always append questions in order; show them by number.
    const items = (rules.questions ? s.items.toSorted((a, b) => qn(a) - qn(b)) : s.items).map((p) => item(p, s.title));
    if (rules.navItems) for (const x of items) nav.push({ id: x.id, title: x.title, depth: depth + 1 });
    if (!s.tokens.length && !items.length) out += `<div class="empty-sec" id="${id}"><h2>${inline(s)}</h2><span>None</span></div>`;
    else {
      const hint = items.length ? `${items.length} item${items.length === 1 ? "" : "s"}` : `<span class="pv-s">${esc(first(textOf(s.tokens), 70))}</span>`;
      out += `<details id="${id}" class="s" data-fold${rules.h2(s, i) ? " open" : ""}><summary><h2>${inline(s)}</h2><span class="hint">${hint}</span></summary>${render(s.tokens)}${items.map((x) => x.html).join("")}</details>`;
    }
    return { id, title: s.title, tokens: s.tokens, items };
  });
  return { html: out, sections: shown };
}

const TIER = /\bTier[ \t*]*:?[ \t*]*(low|medium|high)\b/i;
const RULING = /^(guilty|acquitted|unproven|escalated|dismissed|withdrawn)/i;
const CHARGE = /^([A-Za-z0-9-]+):\s*(.*)$/;
const headings = (text) => {
  const tokens = md.parse(stripFront(text), {});
  return tokens.flatMap((t, i) => (t.type === "heading_open" ? [{ i, tag: t.tag, title: inlineText(tokens[i + 1]).trim() }] : [])).map((h) => ({ ...h, tokens }));
};

/**
 * A trial's status from its record (AC45, AC46). `all` is every trial file of the job, lowest number first.
 * `verdict` and `blocking` are null while it has no verdict yet.
 */
export function trialStatus(text, all) {
  const hs = headings(text);
  const tokens = md.parse(stripFront(text), {});
  const big = hs.filter((h) => h.tag === "h1" || h.tag === "h2");
  const v = big.findLast((h) => /verdict/i.test(h.title));
  let verdict = null;
  if (v) {
    const end = big.find((h) => h.i > v.i)?.i ?? tokens.length;
    verdict = textOf(tokens.slice(v.i + 3, end));
  }
  const rulings = new Map();
  for (const h of hs.filter((h) => h.tag === "h3")) {
    const [, id, rest] = CHARGE.exec(h.title) ?? [];
    const r = id && RULING.exec(rest)?.[1];
    if (r) rulings.set(id, r.toLowerCase());
  }
  const known = new Set();
  const titles = new Map();
  for (const h of all.flatMap(headings).filter((h) => h.tag === "h3" || h.tag === "h4")) {
    const [, id, rest] = CHARGE.exec(h.title) ?? [];
    if (!id) continue;
    known.add(id);
    if (!titles.has(id) && !RULING.test(rest)) titles.set(id, rest.replace(/^\([^)]*\):?\s*/, ""));
  }
  const charges = [...rulings].map(([id, ruling]) => ({ id, title: titles.get(id) ?? "", ruling }));
  let blocking = null;
  if (verdict !== null) {
    const after = /Blocking:([^.;]*)/i.exec(verdict)?.[1];
    if (/no blocking/i.test(verdict)) blocking = 0;
    else if (after !== undefined) blocking = new Set((after.match(/[A-Za-z0-9-]+/g) ?? []).filter((id) => known.has(id))).size;
    else blocking = charges.filter((c) => c.ruling === "guilty").length;
  }
  return { tier: TIER.exec(text)?.[1].toLowerCase() ?? null, verdict, charges, blocking };
}

// Tabs after Overview, in this order (AC21); `more` ones sit after the divider. Unknown top-level files go before Timeline.
const KNOWN = [
  ["spec", "Spec", (f) => f === "spec.md"],
  ["questions", "Questions", (f) => f === "questions.md"],
  ["verify", "Evidence", (f) => f === "verify.md"],
  ["trials", "Trials", (f) => /^trial-\d+\.md$/.test(f)],
  ["build", "Build", (f) => f === "build.md"],
  ["context", "Context", (f) => f === "context.md"],
  ["design", "Design", (f) => f === "design.md"],
  ["research", "Research", (f) => /^research\/[^/]+\.md$/.test(f)],
  ["prototype", "Prototype", (f) => f === "prototype.md"],
  ["timeline", "Timeline", (f) => f === "events.md"],
];
const MAIN = new Set(["spec", "questions", "verify", "trials", "build"]);
const MORE = [
  ["spec", "Problem, behaviour and every acceptance criterion"],
  ["questions", "What was asked and how it was answered"],
  ["verify", "How each criterion was proved"],
  ["trials", "Charges, rebuttals and rulings"],
  ["build", "What changed each round and the gate"],
  ["context", "ADRs, words and code it relies on"],
];

/** The last table's rows whose last cell doesn't say pass, as `<first cell>: <last cell>` (AC31 (b)). */
function failingRows(text) {
  const tokens = md.parse(stripFront(text), {});
  const start = tokens.findLastIndex((t) => t.type === "table_open");
  if (start < 0) return [];
  const rows = [];
  let row = null;
  for (const t of tokens.slice(start)) {
    if (t.type === "tbody_open") row = [];
    else if (t.type === "tr_open" && row) row = [];
    else if (t.type === "inline" && row) row.push(inlineText(t).trim());
    else if (t.type === "tr_close" && row?.length) rows.push(row);
    else if (t.type === "table_close") break;
  }
  return rows.filter((r) => !/pass/i.test(r.at(-1))).map((r) => `${r[0]}: ${r.at(-1)}`);
}

/** `GET /api/jobs/<id>/view`: the job sheet's tabs and Overview for a pack folder and the job's state (CONTRACT.md). */
export function packView(pack, state = {}) {
  const exists = fs.existsSync(pack);
  const list = (sub) => (exists && fs.existsSync(path.join(pack, sub)) ? fs.readdirSync(path.join(pack, sub)).map((f) => (sub ? `${sub}/${f}` : f)) : []);
  const byName = (a, b) => a.localeCompare(b, "en", { numeric: true });
  const mdFiles = [...list(""), ...list("research")].filter((f) => f.endsWith(".md") && fs.statSync(path.join(pack, f), { throwIfNoEntry: false })?.isFile()).sort(byName);
  const text = Object.fromEntries(mdFiles.map((f) => [f, read(path.join(pack, f))]));
  const has = (f) => stripFront(text[f] ?? "").trim() !== "";
  const groups = [
    ...KNOWN.slice(0, -1).map(([key, label, match]) => ({ key, label, files: mdFiles.filter(match) })),
    ...mdFiles.filter((f) => !f.includes("/") && !KNOWN.some(([, , match]) => match(f))).map((f) => ({ key: f, label: base(f).replace(/^./, (c) => c.toUpperCase()), files: [f] })),
    { key: "timeline", label: "Timeline", files: mdFiles.filter(KNOWN.at(-1)[2]) },
  ];
  const tabs = [{ key: "overview", label: "Overview", more: false }];
  const rendered = {};
  const verify = /^(\d+)\/(\d+)$/.exec(String(state.verify ?? "").trim());
  let trialFiles = [];
  for (const g of groups) {
    const files = g.files.filter(has);
    if (!files.length) continue;
    const t = { key: g.key, label: g.label, more: !MAIN.has(g.key), words: files.reduce((n, f) => n + words(text[f]), 0) };
    tabs.push(t);
    if (g.key === "timeline") {
      t.events = parseEvents(text[files[0]], null);
      continue;
    }
    const nav = [];
    const ids = new Set();
    const prefix = `pv-${slug(g.key)}`;
    if (g.key === "trials") {
      trialFiles = files;
      const all = files.map((f) => text[f]);
      t.cards = files
        .map((f) => {
          const id = `${prefix}-${slug(base(f))}`;
          const st = trialStatus(text[f], all);
          const inner = renderFile(text[f], { prefix: id, nav: [], depth: 0, ids, rules: RULES.trial }).html;
          const guilty = st.charges.filter((c) => c.ruling === "guilty").map((c) => c.id);
          return {
            n: Number(/\d+/.exec(base(f))[0]),
            tier: st.tier,
            blocking: st.blocking,
            verdict: st.verdict,
            charges: st.charges,
            summary: st.charges.length ? `${st.charges.length} charges: ${guilty.join(", ") || "none"} guilty` : null,
            html: wordChips(tagChips(`<details id="${id}" class="record" data-fold><summary><h2>Full record</h2><span class="hint">${Math.round(words(text[f]) / 230)} min</span></summary>${inner}</details>`)),
          };
        })
        .reverse()
        .map((c, i) => ({ ...c, latest: i === 0, charges: i === 0 ? c.charges : [], summary: i === 0 ? null : c.summary }));
      t.count = String(files.length);
      continue;
    }
    let html;
    if (g.key === "research") {
      html = files
        .map((f) => {
          const id = `${prefix}-${slug(base(f))}`;
          nav.push({ id, title: base(f), depth: 0 });
          const inner = renderFile(text[f], { prefix: id, nav, depth: 1, ids, rules: RULES.default }).html;
          return `<section id="${id}"><h2 class="file">${esc(base(f))}</h2>${inner}</section>`; // file names skip markdown-it
        })
        .join("");
    } else {
      const r = renderFile(text[files[0]], { prefix, nav, depth: 0, ids, rules: RULES[g.key] ?? RULES.default });
      rendered[g.key] = r;
      html = r.html;
    }
    t.html = tagChips(html);
    if (g.key === "verify" || g.key === "trials") t.html = wordChips(t.html);
    t.nav = nav;
  }
  const tab = (key) => tabs.find((t) => t.key === key);

  // Counts (AC22).
  const openQs = rendered.questions?.sections.find((s) => s.title === "Open")?.items ?? [];
  if (openQs.length) Object.assign(tab("questions"), { count: String(openQs.length), countTone: "red" });
  if (verify && tab("verify")) tab("verify").count = verify[0];
  const rounds = (rendered.build?.sections ?? []).map(roundN).filter((n) => !Number.isNaN(n));
  if (rounds.length) tab("build").count = `r${Math.max(...rounds)}`;

  // Overview (AC27 to AC36): only text the pack holds.
  const spec = rendered.spec;
  const problem = spec?.sections.find((s) => s.title === "Problem");
  const paras = [];
  problem?.tokens.forEach((t, i) => {
    if (t.type === "paragraph_open" && t.level === 0 && paras.length < 2) paras.push(problem.tokens.slice(i, problem.tokens.findIndex((c, k) => k > i && c.type === "paragraph_close") + 1));
  });
  const behaviour = spec?.sections.find((s) => /^Behaviou?r$/.test(s.title));
  let changes = [];
  if (behaviour?.items.length) changes = behaviour.items.map((x) => ({ text: x.title, id: x.id }));
  else if (behaviour) {
    const tk = behaviour.tokens;
    changes = tk
      .flatMap((t, i) => (t.type === "list_item_open" && t.level === 1 ? [tk.slice(i, tk.findIndex((c, k) => k > i && c.type === "list_item_close" && c.level === 1))] : []))
      .slice(0, 6)
      .map((item) => ({ text: cut(textOf(item), 120), id: null }));
  }
  const fails = has("verify.md") ? failingRows(text["verify.md"]) : [];
  const n = verify ? Number(verify[1]) : 0;
  const m = verify ? Number(verify[2]) : 0;
  const latest = trialFiles.length ? trialStatus(text[trialFiles.at(-1)], trialFiles.map((f) => text[f])) : null;
  const asked = rendered.questions ? (({ loose, sections }) => [...loose, ...sections.flatMap((s) => s.items)])(parse(text["questions.md"])).filter((p) => /^Q/.test(p.title)).length : 0;
  let issue = null;
  try {
    issue = has("spec.md") && frontmatter(text["spec.md"]).issue;
  } catch {} // frontmatter YAML that doesn't parse costs only the issue link, not the sheet (trial 1, C18)
  const events = tab("timeline")?.events ?? [];

  const overview = {
    empty: tabs.length === 1,
    issue: typeof issue === "string" && /^https?:\/\//i.test(issue) ? issue : null,
    problem: paras.length ? md.renderer.render(paras.flat(), md.options, {}) : null,
    changes,
    latest: events.slice(-5).reverse().map((e) => ({ when: e.time.slice(5), actor: e.actor, what: e.what })),
    open: openQs.map((q) => q.title),
    stands: [
      { key: "verify", label: "Evidence", value: verify ? verify[0] : "—", tone: null, line: fails.length ? fails.slice(0, 3).join(" · ") : verify && n === m ? "Every criterion proved" : verify ? `${m - n} waiting` : "No matrix yet" },
      !latest
        ? { key: "trials", label: "Latest trial", value: "—", tone: null, line: "Not reviewed yet" }
        : latest.blocking === null
          ? { key: "trials", label: "Latest trial", value: "in progress", tone: "amber", line: "No verdict yet" }
          : { key: "trials", label: "Latest trial", value: latest.blocking ? `${latest.blocking} blocking` : "clear", tone: latest.blocking ? "red" : "green", line: cut(latest.verdict, 180) },
      !rendered.questions
        ? { key: "questions", label: "Questions", value: "—", tone: null, line: "None asked" }
        : { key: "questions", label: "Questions", value: openQs.length ? `${openQs.length} open` : "all answered", tone: openQs.length ? "red" : null, line: `${asked} asked` },
    ],
    more: MORE.filter(([k]) => tab(k)).map(([k, d]) => ({ key: k, label: tab(k).label, text: `${d} · ${Math.max(1, Math.round(tab(k).words / 230))} min` })),
  };
  for (const t of tabs) delete t.words;

  const images = list("exhibits").filter((f) => f.endsWith(".png")).sort(byName);
  if (images.length) tabs.push({ key: "exhibits", label: "Exhibits", count: String(images.length), more: true, images });
  overview.empty = tabs.length === 1;
  return { tabs, overview };
}
