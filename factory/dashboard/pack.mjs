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

/** A pack file's frontmatter, `{}` when it isn't valid YAML or isn't a map (#423 AC12). */
function packFront(text) {
  try {
    const f = frontmatter(text);
    return f && typeof f === "object" && !Array.isArray(f) ? f : {};
  } catch {
    return {};
  }
}
const scalar = (v) => typeof v === "string" || typeof v === "number";
/** A list of ids as strings, or null when the field is absent or not a list of scalars (#423 AC12). */
const ids = (v) => (Array.isArray(v) && v.every(scalar) ? v.map(String) : null);
/** `<n>/<m>` with n ≤ m, or null (#423 AC3, AC12). */
const proved = (v) => {
  const m = typeof v === "string" ? /^(\d+)\/(\d+)$/.exec(v.trim()) : null;
  return m && Number(m[1]) <= Number(m[2]) ? { text: m[0], n: Number(m[1]), m: Number(m[2]) } : null;
};

/** `YYYY-MM-DD HH:MM [stage] actor: text` lines; anything else, an unstaged line included, is skipped (#423 AC9). */
export function parseEvents(text, job) {
  return text
    .split("\n")
    .map((l) => /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}) \[([A-Za-z0-9-]+)\] ([\w-]+): (.*)$/.exec(l))
    .filter(Boolean)
    .map(([, time, stage, actor, what]) => ({ time, stage, actor, what, job }));
}

const OLDER = /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}) ([\w-]+): (.*)$/;
/** How many lines parseEvents skips that are in the older, stage-less form `<time> <actor>: <text>` (#423 Q12). */
export const olderEvents = (text) => text.split("\n").filter((l) => OLDER.test(l)).length;
/** Those lines, for the Timeline chart of a job without `steps` (#406 Q1). */
const parseOlder = (text) =>
  text
    .split("\n")
    .map((l) => OLDER.exec(l))
    .filter(Boolean)
    .map(([, time, actor, what]) => ({ time, actor, what }));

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
const isVerdict = (s) => s?.title === "Verdict"; // the one verdict heading: trial fold rule and trialStatus

/** What starts open, per file (AC37 to AC43, AC47). */
const RULES = {
  default: { h2: () => true, h3: () => true },
  spec: { h2: (s) => /^(Summary|Problem|What changes|Must never happen)$/.test(s.title), h3: () => true, navItems: true },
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
  /**
   * Questions aren't folds: the title, the full answer, then a folded Context when the entry says more than its answer.
   * The answer is the paragraph that opens with a bold `Answer:` (#423 AC5); the superseded tag ends the heading (AC6).
   */
  const question = (p, sec) => {
    const sup = SUPERSEDED.exec(p.title)?.[1];
    const title = sup ? p.title.replace(SUPERSEDED, "") : p.title;
    const id = uid(`${sec}-${title}`);
    // The index of the first token after a bold `<label>` that opens a paragraph's inline children, else -1.
    const bold = (c = [], label) => {
      const k = c.findIndex((x) => !(x.type === "text" && x.content === "")); // markdown-it opens with an empty text token
      return c[k]?.type === "strong_open" && c[k + 1]?.type === "text" && c[k + 1].content === label && c[k + 2]?.type === "strong_close" ? k + 3 : -1;
    };
    const para = (label) => p.tokens.findIndex((t, i) => t.type === "inline" && p.tokens[i - 1]?.type === "paragraph_open" && bold(t.children, label) >= 0);
    const at = para("Answer:");
    const who = at >= 0 && /\((user|enrich)\)$/.exec(textOf([p.tokens[at]]))?.[1];
    const lb = sec === "Open" ? para("Blocking:") : -1; // #455: the label the file holds, open entries only
    const blocking = lb >= 0 && /^\s*yes\b/.test(p.tokens[lb].children[bold(p.tokens[lb].children, "Blocking:")]?.content ?? "");
    const chips = (who ? ` <span class="chip">${who}</span>` : "") + (sup ? ` <span class="chip chip-amber">superseded · ${sup}</span>` : "") + (blocking ? ' <span class="chip chip-red">blocking</span>' : "");
    const head = `<h3>${inline(p).replace(SUPERSEDED, "")}${chips}</h3>`;
    if (at < 0) return { id, title, html: `<div id="${id}" class="q">${head}${render(p.tokens)}</div>` };
    const answer = render(p.tokens.slice(at - 1, at + 2)).replace(/^<p><strong>Answer:<\/strong>\s*/, '<p class="answer"><b>Answer:</b> ').replace(/\s*\((user|enrich)\)<\/p>/, "</p>"); // the chip says who
    const rest = [...p.tokens.slice(0, at - 1), ...p.tokens.slice(at + 2)];
    const ctx = rest.length ? `<details id="${id}-context" class="ctx" data-fold><summary>Context</summary>${render(rest)}</details>` : "";
    return { id, title, html: `<div id="${id}" class="q">${head}${answer}${ctx}</div>` };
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

const SUPERSEDED = /\s*\[superseded by (Q\d+)\]$/;
const TIERS = ["low", "medium", "high"];
const RULING = /^(guilty|acquitted|unproven|escalated|dismissed|withdrawn)/i;
const CHARGE = /^([A-Za-z0-9-]+):\s*(.*)$/;
const headings = (text) => {
  const tokens = md.parse(stripFront(text), {});
  return tokens.flatMap((t, i) => (t.type === "heading_open" ? [{ i, tag: t.tag, title: inlineText(tokens[i + 1]).trim() }] : []));
};

/**
 * A trial's status from its frontmatter and `## Verdict` (#423 AC7, AC8). `all` is every trial file of the job, lowest
 * number first: a charge's title is the first `###` or `####` heading for its id that isn't a ruling. `blocking` is
 * null without a frontmatter list; `verdict` is null without a `## Verdict` as the first `##`. Both null: no verdict yet.
 */
export function trialStatus(text, all) {
  const f = packFront(text);
  const ruled = f.charges && typeof f.charges === "object" && !Array.isArray(f.charges) && Object.values(f.charges).every(scalar) ? Object.entries(f.charges) : [];
  const titles = new Map();
  for (const h of all.flatMap(headings).filter((h) => h.tag === "h3" || h.tag === "h4")) {
    const [, id, rest] = CHARGE.exec(h.title) ?? [];
    if (id && !titles.has(id) && !RULING.test(rest)) titles.set(id, rest.replace(/^\([^)]*\):?\s*/, ""));
  }
  const first = parse(text).sections[0];
  const para = isVerdict(first) ? first.tokens.findIndex((t) => t.type === "paragraph_open" && t.level === 0) : -1;
  const blocking = ids(f.blocking)?.length ?? null;
  return {
    tier: TIERS.includes(f.tier) ? f.tier : null,
    verdict: para >= 0 ? textOf([first.tokens[para + 1]]) : null,
    charges: ruled.map(([id, ruling]) => ({ id, title: titles.get(id) ?? "", ruling: String(ruling) })),
    blocking,
  };
}

// Tabs after Overview, in this order (AC21); `more` ones sit after the divider. Unknown top-level files go before Timeline.
const KNOWN = [
  ["spec", "Spec", (f) => f === "spec.md"],
  ["questions", "Questions", (f) => f === "questions.md"],
  ["verify", "Evidence", (f) => f === "verify.md"],
  ["trials", "Trials", (f) => /^(trial|review)-\d+\.md$/.test(f)], // review-<n>.md from #524 on
  ["build", "Build", (f) => f === "build.md"],
  ["context", "Context", (f) => f === "context.md"],
  ["design", "Design", (f) => f === "design.md"],
  ["research", "Research", (f) => /^research\/[^/]+\.md$/.test(f)],
  ["prototype", "Prototype", (f) => f === "prototype.md"],
  ["timeline", "Timeline", (f) => f === "events.md"],
];
const MAIN = new Set(["spec", "questions", "verify", "trials", "build"]);
const MORE = [
  ["spec", "Summary, problem, what changes and every acceptance criterion"],
  ["questions", "What was asked and how it was answered"],
  ["verify", "How each criterion was proved"],
  ["trials", "Charges, rebuttals and rulings"],
  ["build", "What changed each round and the gate"],
  ["context", "ADRs, words and code it relies on"],
];

/** The content of the `## <title>` section of a spec, as HTML, or null when it is missing or empty (#423 AC1, AC2). */
function sectionHtml(text, title) {
  const tokens = md.parse(stripFront(text ?? ""), {});
  const at = tokens.findIndex((t, i) => t.type === "heading_open" && t.tag === "h2" && t.level === 0 && inlineText(tokens[i + 1]).trim() === title);
  if (at < 0) return null;
  const end = tokens.findIndex((t, i) => i > at && t.type === "heading_open" && t.level === 0 && (t.tag === "h1" || t.tag === "h2"));
  const body = tokens.slice(at + 3, end < 0 ? tokens.length : end);
  return body.length ? md.renderer.render(body, md.options, {}) : null;
}

/** `GET /api/jobs/<id>/view`: the job sheet's tabs and Overview for a pack folder (CONTRACT.md). */
export function packView(pack) {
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
  const vf = packFront(text["verify.md"] ?? "");
  const verify = proved(vf.proved);
  let trialFiles = [];
  for (const g of groups) {
    const files = g.files.filter(has);
    if (!files.length) continue;
    const t = { key: g.key, label: g.label, more: !MAIN.has(g.key), words: files.reduce((n, f) => n + words(text[f]), 0) };
    tabs.push(t);
    if (g.key === "timeline") {
      t.events = parseEvents(text[files[0]], null);
      const k = olderEvents(text[files[0]]);
      if (k) t.note = `${k} event lines in an older format aren't shown`;
      const older = parseOlder(text[files[0]]);
      if (older.length) t.older = older;
      continue;
    }
    const nav = [];
    const ids = new Set();
    const prefix = `pv-${slug(g.key)}`;
    if (g.key === "trials") {
      trialFiles = files;
      if (files.some((f) => f.startsWith("review-"))) t.label = "Reviews";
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
  if (verify && tab("verify")) tab("verify").count = verify.text;
  const rounds = (rendered.build?.sections ?? []).map(roundN).filter((n) => !Number.isNaN(n));
  if (rounds.length) tab("build").count = `r${Math.max(...rounds)}`;

  // Overview (AC27 to AC36): only text the pack holds.
  const fails = has("verify.md") ? ids(vf.failing) ?? [] : [];
  const { n, m } = verify ?? {};
  const waiting = verify ? m - n - fails.length : 0;
  const kind = trialFiles.at(-1)?.startsWith("review-") ? "Latest review" : "Latest trial";
  const latest = trialFiles.length ? trialStatus(text[trialFiles.at(-1)], trialFiles.map((f) => text[f])) : null;
  const asked = rendered.questions ? (({ loose, sections }) => [...loose, ...sections.flatMap((s) => s.items)])(parse(text["questions.md"])).filter((p) => /^Q/.test(p.title)).length : 0;
  const issue = has("spec.md") && packFront(text["spec.md"]).issue; // bad YAML costs only the link (trial 1, C18)
  const events = tab("timeline")?.events ?? [];

  const overview = {
    empty: tabs.length === 1,
    issue: typeof issue === "string" && /^https?:\/\//i.test(issue) ? issue : null,
    summary: has("spec.md") ? sectionHtml(text["spec.md"], "Summary") : null,
    changes: has("spec.md") ? sectionHtml(text["spec.md"], "What changes") : null,
    latest: events.slice(-5).reverse().map((e) => ({ when: e.time.slice(5), actor: e.actor, what: e.what })),
    note: tab("timeline")?.note ?? null,
    open: openQs.map((q) => q.title),
    stands: [
      {
        key: "verify",
        label: "Evidence",
        value: verify ? verify.text : "—",
        tone: null,
        line: fails.length ? fails.join(" · ") + (waiting > 0 ? ` · ${waiting} waiting` : "") : verify && n === m ? "Every criterion proved" : verify ? `${m - n} waiting` : has("verify.md") ? "Count not recorded" : "No matrix yet",
      },
      !latest
        ? { key: "trials", label: kind, value: "—", tone: null, line: "Not reviewed yet" }
        : latest.blocking === null
          ? latest.verdict === null
            ? { key: "trials", label: kind, value: "in progress", tone: "amber", line: "No verdict yet" }
            : { key: "trials", label: kind, value: "—", tone: null, line: "Verdict not recorded" }
          : { key: "trials", label: kind, value: latest.blocking ? `${latest.blocking} blocking` : "clear", tone: latest.blocking ? "red" : "green", line: cut(latest.verdict ?? "", 180) },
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
