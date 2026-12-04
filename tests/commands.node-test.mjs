// Run with `pnpm test:unit`. Checks the UI tests' fake backend and the app's own invoke calls against the real
// #[tauri::command]s (factory job 437, #439): command names, argument names, and registration in generate_handler!.
// It reads source text only. Return shapes are not checked: the trial's Evidence prosecutor covers those.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import test from "node:test";

/**
 * The only functions allowed to pass invoke a command name that is a variable: file -> function -> the command names
 * it can pass (trial-2 C51). Their callers are checked like invoke calls (AC64), and an arguments object written out
 * in the variable call is checked against each listed command (trial-2 C50).
 */
export const VARIABLE = {
  "src/lib/Meetings.svelte": { act: ["folder_delete", "folder_hint_dismiss", "folder_rename", "folder_suggest", "meeting_delete", "meeting_move", "meeting_pause", "meeting_rename"] },
  "src/lib/Meeting.svelte": { folderAct: ["folder_hint_dismiss", "folder_suggest", "meeting_move"] },
  "src/lib/Fixes.svelte": { act: ["fix_add", "fix_dismiss"] },
  "src/lib/Correct.svelte": { act: ["fix_add", "fix_dismiss"] },
  "src/routes/pill/+page.svelte": { callDo: ["call_start", "call_dismiss", "call_keep", "call_stop"] },
};

const FILLED = /^(tauri::)?(State|AppHandle|Window|WebviewWindow)\b/; // parameters Tauri fills in
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase()); // Tauri's argument names

/** Splits `text` at top-level commas, skipping brackets and string literals; `<>` count as brackets only when `angle`. */
function split(text, angle = false) {
  const out = [];
  let depth = 0, quote = null, cur = "";
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quote) { cur += ch; if (ch === "\\") cur += text[++i] ?? ""; else if (ch === quote) quote = null; continue; }
    if (ch === '"' || ch === "'" || ch === "`") quote = ch;
    else if ("([{".includes(ch) || (angle && ch === "<")) depth++;
    else if (")]}".includes(ch) || (angle && ch === ">" && text[i - 1] !== "-")) depth--;
    if (ch === "," && depth === 0) { out.push(cur.trim()); cur = ""; } else cur += ch;
  }
  if (cur.trim()) out.push(cur.trim());
  return out;
}

/** The index just past the bracket that closes the one at `open`, skipping string literals. */
function close(text, open) {
  const pairs = { "(": ")", "[": "]", "{": "}", "<": ">" };
  const stack = [pairs[text[open]]];
  let quote = null;
  for (let i = open + 1; i < text.length; i++) {
    const ch = text[i];
    if (quote) { if (ch === "\\") i++; else if (ch === quote) quote = null; continue; }
    if (ch === '"' || ch === "'" || ch === "`") quote = ch;
    else if (ch === "=" && text[i + 1] === ">") i++;
    else if (pairs[ch] && (ch !== "<" || stack.at(-1) === ">")) stack.push(pairs[ch]);
    else if (ch === stack.at(-1)) { stack.pop(); if (!stack.length) return i + 1; }
  }
  return text.length;
}

/** Rust files [{path, text}] -> Map command -> {path, args: Map argName -> required}. */
export function commands(files) {
  const out = new Map();
  for (const { path, text: raw } of files) {
    const text = raw.replace(/'\w+\b(?!')/g, ""); // lifetimes, which would read as quotes
    for (const m of text.matchAll(/#\[tauri::command[^\]]*\]\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*(?:<[^(]*>)?\(/g)) {
      const open = m.index + m[0].length - 1;
      const args = new Map();
      for (const p of split(text.slice(open + 1, close(text, open) - 1), true)) {
        const [, name, type] = p.match(/^(?:mut\s+)?(\w+)\s*:\s*([\s\S]+)$/) ?? [];
        if (name && !FILLED.test(type)) args.set(camel(name), !/^Option\s*</.test(type));
      }
      out.set(m[1], { path, args });
    }
  }
  return out;
}

/** lib.rs text -> the names in generate_handler![…], without module paths. */
export function registered(lib) {
  const m = lib.match(/generate_handler!\s*\[([^\]]*)\]/);
  return new Set((m?.[1] ?? "").split(",").map((s) => s.trim().split("::").at(-1)).filter(Boolean));
}

/** A spec's text -> its fake handlers [{name, reads: [arg] | null}]; null when the handler's arguments can't be read. */
export function fakes(text) {
  const out = [];
  const re = /(?:^|[\s{,(`"'])(?:"([^"]+)"|(\w+)):\s*(async\s+)?(\(\(?|\w+\s*=>)/g;
  const found = [...text.matchAll(re)];
  found.forEach((m, k) => {
    const name = m[1] ?? m[2];
    let at = m.index + m[0].length - m[4].length;
    if (m[4].startsWith("((")) return out.push({ name, reads: null }); // a handler built by a function call
    let param;
    if (text[at] === "(") {
      const end = close(text, at);
      if (!/^\s*=>/.test(text.slice(end))) return; // not an arrow function: a value
      param = text.slice(at + 1, end - 1).trim();
    } else param = m[4].replace(/\s*=>$/, "");
    const body = text.slice(at, found[k + 1]?.index ?? text.length);
    let reads = [];
    if (param.startsWith("{")) reads = split(param.slice(1, close(param, 0) - 1)).map((p) => p.match(/^(?:\.\.\.)?(\w+)/)?.[1]).filter((p) => p && !param.includes(`...${p}`));
    else if (param) reads = [...new Set([...body.matchAll(new RegExp(`\\b${param}\\.(\\w+)`, "g"))].map((r) => r[1]))];
    out.push({ name, reads });
  });
  // Top-level handlers of a `fakeTauri(page, `{…}`)` written as a method, a function expression or a reference:
  // their arguments aren't read, but their names are checked (trial-1 C12).
  for (const m of text.matchAll(/fakeTauri\([^,]+,\s*`\s*\{/g)) {
    const open = m.index + m[0].length - 1;
    for (const e of split(text.slice(open + 1, close(text, open) - 1))) {
      const n = e.match(/^(?:async\s+)?(?:"([^"]+)"|(\w+))\s*(?:\([^)]*\)\s*\{|:\s*(?:async\s+)?function\b|:\s*[A-Za-z_$][\w$.]*$)/);
      if (n) out.push({ name: n[1] ?? n[2], reads: null });
    }
  }
  return out;
}

/** tests/tauri.ts text -> the names it has default answers for. */
export function defaults(text) {
  const names = [...text.matchAll(/cmd === "([^"]+)"/g)].map((m) => m[1]);
  for (const m of text.matchAll(/\[([^\]]*)\]\.includes\(cmd\)/g)) names.push(...[...m[1].matchAll(/"([^"]+)"/g)].map((s) => s[1]));
  return [...new Set(names)];
}

/** An app file's text -> its named functions [{name, from, to}]: `function f(…) {…}` and `const f = (…) => …`. */
export function functions(text) {
  const out = [];
  for (const m of text.matchAll(/\bfunction\s+(\w+)\s*(?:<[^(]*>)?\(|\b(?:const|let|var)\s+(\w+)\s*=\s*(?:async\s+)?\(/g)) {
    let at = close(text, m.index + m[0].length - 1);
    if (m[1]) at = text.indexOf("{", at);
    else {
      const arrow = text.slice(at).match(/^\s*(?::[^;{=]*)?=>\s*/);
      if (!arrow) continue; // not an arrow function
      at += arrow[0].length;
    }
    if (at < 0) continue;
    // shortcut: an expression body that doesn't start with a bracket ends at the line's end; fine for one-line arrows.
    const to = "({[".includes(text[at]) ? close(text, at) : (text.indexOf("\n", at) + 1 || text.length);
    out.push({ name: m[1] ?? m[2], from: m.index, to });
  }
  return out;
}

/** An app file's text -> its calls to invoke and to `helpers` [{at, via, names: [name] | null, keys: [key] | null, spread}]. */
export function calls(text, helpers = []) {
  const out = [];
  for (const m of text.matchAll(new RegExp(`(?<!function\\s+)\\b(${["invoke", ...helpers].join("|")})\\s*(?=[<(])`, "g"))) {
    let at = m.index + m[0].length;
    if (text[at] === "<") at = close(text, at);
    if (text[at] !== "(") continue;
    const [first, second] = split(text.slice(at + 1, close(text, at) - 1));
    const lit = first?.match(/^(["'])([^"'`]+)\1$/);
    const choice = first?.match(/\?\s*(["'])([^"']+)\1\s*:\s*(["'])([^"']+)\3$/);
    const names = lit ? [lit[2]] : choice ? [choice[2], choice[4]] : null;
    let keys = null, spread = false;
    if (second === undefined) keys = [];
    else if (second.startsWith("{")) {
      keys = [];
      for (const e of split(second.slice(1, close(second, 0) - 1))) {
        if (e.startsWith("...") || e.startsWith("[")) spread = true;
        else keys.push(e.match(/^["']?(\w+)/)[1]);
      }
    }
    out.push({ at: m.index, via: m[1], names, keys, spread });
  }
  return out;
}

/** The whole check. `tree`: {rust, lib, specs, tauri, src: [{path, text}] (specs and src), variable}. Returns findings. */
export function check({ rust, lib, specs, tauri, src, variable = VARIABLE }) {
  const cmds = commands(rust);
  const out = [];
  const takes = (c) => [...cmds.get(c).args.keys()].join(", ") || "no arguments";
  const skip = (n) => n.startsWith("plugin:");

  const reg = registered(lib);
  for (const [name, { path }] of cmds) if (!reg.has(name)) out.push(`command ${name} (${path}) is not in generate_handler! in lib.rs`);

  for (const { path, text } of specs) {
    for (const { name, reads } of fakes(text)) {
      if (skip(name)) continue;
      if (!cmds.has(name)) { out.push(`${path}: fake ${name} is not a command`); continue; }
      for (const r of reads ?? []) if (!cmds.get(name).args.has(r)) out.push(`${path}: fake ${name} reads argument ${r}, which the command does not take (it takes ${takes(name)})`);
    }
  }

  for (const name of defaults(tauri)) if (!skip(name) && !cmds.has(name)) out.push(`tests/tauri.ts: default answer ${name} is not a command`);

  for (const { path, text } of src) {
    const allowed = variable[path] ?? {};
    const fns = functions(text);
    for (const { at, via, names: literal, keys, spread } of calls(text, Object.keys(allowed))) {
      let names = literal;
      if (!names) {
        const fn = fns.filter((f) => f.from <= at && at < f.to).at(-1)?.name;
        const list = Object.hasOwn(allowed, fn ?? "") ? allowed[fn] : null;
        if (!list) {
          out.push(`${path}: ${via === "invoke" ? "an invoke" : `a ${via}`} call passes a command name that is not a string literal${fn ? `, in ${fn}` : ""}; list ${fn ?? "the function"} and the names it can pass in VARIABLE in tests/commands.node-test.mjs`);
          continue;
        }
        for (const n of list) if (!cmds.has(n)) out.push(`${path}: VARIABLE lists ${n}, which is not a command`);
        names = list.filter((n) => cmds.has(n));
      }
      for (const name of names) {
        if (skip(name)) continue;
        if (!cmds.has(name)) { out.push(`${path}: ${via}("${name}"): not a command`); continue; }
        if (!keys) continue;
        const args = cmds.get(name).args;
        for (const k of keys) if (!args.has(k)) out.push(`${path}: ${via}("${name}") passes ${k}, which the command does not take (it takes ${takes(name)})`);
        if (!spread) for (const [a, required] of args) if (required && !keys.includes(a)) out.push(`${path}: ${via}("${name}") leaves out the required argument ${a}`);
      }
    }
  }
  return out;
}

// ---- fixture cases ----

const RUST = [{
  path: "src-tauri/src/lib.rs",
  text: `
#[tauri::command]
fn meeting_rename(d: tauri::State<'_, Data>, id: i64, title: String) -> Result<(), String> { Ok(()) }
#[tauri::command]
async fn model_delete(app: AppHandle, d: tauri::State<'_, Data>, id: String, task: Option<String>) -> Result<Option<String>, String> { todo!() }
#[tauri::command]
pub fn pill_hit(window: tauri::Window, rect: Option<[f64; 4]>) {}
#[tauri::command]
fn segments_include(d: tauri::State<Data>, meeting_id: i64, ids: Vec<(i64, String)>) {}
fn run() { tauri::Builder::default().invoke_handler(tauri::generate_handler![meeting_rename, model_delete, pill::pill_hit, segments_include]); }
`,
}];
const LIB = RUST[0].text;
const tree = (over = {}) => ({ rust: RUST, lib: LIB, specs: [], tauri: "", src: [], variable: {}, helpers: {}, ...over });
const spec = (text) => ({ specs: [{ path: "tests/x.spec.ts", text }] });
const app = (text, path = "src/lib/X.svelte") => ({ src: [{ path, text }] });

test("437: the fixture tree on its own has no findings, and commands are read with their arguments", () => {
  assert.deepEqual(check(tree()), []);
  const c = commands(RUST);
  assert.deepEqual([...c.get("model_delete").args], [["id", true], ["task", false]]);
  assert.deepEqual([...c.get("segments_include").args], [["meetingId", true], ["ids", true]]);
});

test("437 AC23: a fake whose name is not a command fails, naming the spec and the handler", () => {
  const f = check(tree(spec("await fakeTauri(page, `{ meeting_rename: () => null, meeting_renamed: () => null }`)")));
  assert.deepEqual(f, ["tests/x.spec.ts: fake meeting_renamed is not a command"]);
});

test("437 AC24: a fake that reads an argument the command does not take fails, naming spec, handler and argument", () => {
  const f = check(tree(spec("fakeTauri(page, `{ meeting_rename: ({ name }) => null, model_delete: ({ id, task }) => null, segments_include: (a) => a.meetingId + a.who }`)")));
  assert.equal(f.length, 2, f.join("\n"));
  assert.match(f[0], /tests\/x\.spec\.ts: fake meeting_rename reads argument name/);
  assert.match(f[1], /tests\/x\.spec\.ts: fake segments_include reads argument who/);
});

test("437 AC25: a default answer in tests/tauri.ts for a name that is not a command fails", () => {
  const f = check(tree({ tauri: `if (cmd === "meeting_rename" && !(cmd in h)) return; if (["pill_hit", "gone_cmd"].includes(cmd)) return; if (cmd === "old_cmd") return 1;` }));
  assert.deepEqual(f.sort(), ["tests/tauri.ts: default answer gone_cmd is not a command", "tests/tauri.ts: default answer old_cmd is not a command"]);
});

test("437 AC26: an app call to a name that is not a command fails, for a literal and for a choice", () => {
  let f = check(tree(app(`await invoke<string>("meeting_renam", { id, title });`)));
  assert.deepEqual(f, [`src/lib/X.svelte: invoke("meeting_renam"): not a command`]);
  f = check(tree(app(`await invoke(local ? "model_delete" : "meeting_local", { id });`)));
  assert.deepEqual(f, [`src/lib/X.svelte: invoke("meeting_local"): not a command`]);
});

test("437 AC27: an app call that passes a key the command does not take fails, naming file, command and key", () => {
  const f = check(tree(app(`invoke("meeting_rename", { id: 1, title, name: "x" })`)));
  assert.equal(f.length, 1);
  assert.match(f[0], /^src\/lib\/X\.svelte: invoke\("meeting_rename"\) passes name,/);
});

test("437 AC28: an app call without a required argument fails; an Option argument may be left out", () => {
  assert.deepEqual(check(tree(app(`invoke("meeting_rename", { id })`))), [`src/lib/X.svelte: invoke("meeting_rename") leaves out the required argument title`]);
  assert.deepEqual(check(tree(app(`invoke("meeting_rename")`))).length, 2);
  assert.deepEqual(check(tree(app(`invoke("model_delete", { id: "x" }); invoke("pill_hit")`))), []);
  assert.deepEqual(check(tree(app(`invoke("segments_include", { meetingId: 1, ids: [[1, "a, b"]] })`))), []);
});

test("437 AC29: a call with a variable name fails unless VARIABLE lists the file, and every listed name must be a command", () => {
  const text = `async function act(cmd: string, args: object) { await invoke(cmd, args); }`;
  assert.match(check(tree(app(text)))[0], /src\/lib\/X\.svelte: an invoke call passes a command name that is not a string literal/);
  assert.deepEqual(check(tree({ ...app(text), variable: { "src/lib/X.svelte": { act: ["meeting_rename"] } } })), []);
  assert.deepEqual(check(tree({ ...app(text), variable: { "src/lib/X.svelte": { act: ["meeting_rename", "nope"] } } })), ["src/lib/X.svelte: VARIABLE lists nope, which is not a command"]);
});

test("437 AC64: a call through a helper that passes a command name and arguments on to invoke is checked like invoke", () => {
  const text = `async function act(cmd: string, args: object) { await invoke(cmd, args); }\nact("meeting_rename", { id: 1, name: "x" }); act("meeting_rename", { id: 1 }); act("nope", {});`;
  const over = { ...app(text), variable: { "src/lib/X.svelte": { act: ["meeting_rename"] } } };
  const f = check(tree(over));
  assert.equal(f.length, 4, f.join("\n"));
  assert.match(f[0], /^src\/lib\/X\.svelte: act\("meeting_rename"\) passes name,/);
  assert.equal(f[1], `src/lib/X.svelte: act("meeting_rename") leaves out the required argument title`);
  assert.equal(f[2], `src/lib/X.svelte: act("meeting_rename") leaves out the required argument title`);
  assert.equal(f[3], `src/lib/X.svelte: act("nope"): not a command`);
});

test("437 AC27, AC28, trial-2 C50: invoke(cmd, { … }) with a variable name is checked against each command VARIABLE allows", () => {
  const text = `async function act(cmd: string) { await invoke(cmd, { id: 1, keyy: 2 }); }`;
  const f = check(tree({ ...app(text), variable: { "src/lib/X.svelte": { act: ["model_delete", "meeting_rename"] } } }));
  assert.deepEqual(f, [
    `src/lib/X.svelte: invoke("model_delete") passes keyy, which the command does not take (it takes id, task)`,
    `src/lib/X.svelte: invoke("meeting_rename") passes keyy, which the command does not take (it takes id, title)`,
    `src/lib/X.svelte: invoke("meeting_rename") leaves out the required argument title`,
  ]);
});

test("trial-2 C51: a variable invoke outside the functions VARIABLE names fails, naming the function", () => {
  const text = `async function act(cmd: string, args: object) { await invoke(cmd, args); }\nconst go = (cmd, a) => invoke(cmd, a);\ngo("meeting_rename", { id: 1, nope: 2 });`;
  const f = check(tree({ ...app(text), variable: { "src/lib/X.svelte": { act: ["meeting_rename"] } } }));
  assert.deepEqual(f, ["src/lib/X.svelte: an invoke call passes a command name that is not a string literal, in go; list go and the names it can pass in VARIABLE in tests/commands.node-test.mjs"]);
});

test("437 AC30: a command that is not in generate_handler! fails, naming it", () => {
  const lib = LIB.replace("pill::pill_hit, ", "");
  assert.deepEqual(check(tree({ lib })), ["command pill_hit (src-tauri/src/lib.rs) is not in generate_handler! in lib.rs"]);
});

test("437 AC31: parameters Tauri fills in are not arguments: leaving them out passes, naming them fails", () => {
  assert.deepEqual(check(tree(app(`invoke("model_delete", { id: "a" })`))), []);
  assert.equal(check(tree(app(`invoke("model_delete", { id: "a", app: 1 })`))).length, 1);
  assert.equal(check(tree(app(`invoke("pill_hit", { window: 1 })`))).length, 1);
  assert.equal(check(tree(spec("fakeTauri(page, `{ model_delete: ({ d }) => null }`)"))).length, 1);
});

test("437 AC32: a name that starts with plugin: is not checked", () => {
  const f = check(tree({ ...app(`invoke("plugin:window|hide"); invoke("plugin:nope|x", { a: 1 })`), ...spec('fakeTauri(page, `{ "plugin:app|version": () => "1" }`)'), tauri: `if (cmd === "plugin:app|version") return "0.1.0";` }));
  assert.deepEqual(f, []);
});

test("trial-1 C12: a fake written as a method, a function expression or a reference still has its name checked", () => {
  const text = "fakeTauri(page, `{ meeting_renamed() { return null }, meeting_gone: function (a) { return a.x }, meeting_x: handler, meeting_rename: async ({ id }) => null }`)";
  assert.deepEqual(fakes(text).map((f) => f.name).sort(), ["meeting_gone", "meeting_rename", "meeting_renamed", "meeting_x"]);
  assert.deepEqual(check(tree(spec(text))).sort(), ["tests/x.spec.ts: fake meeting_gone is not a command", "tests/x.spec.ts: fake meeting_renamed is not a command", "tests/x.spec.ts: fake meeting_x is not a command"]);
});

// ---- the real tree ----

const ROOT = resolve(import.meta.dirname, "..");
const walk = (dir, ok) => readdirSync(join(ROOT, dir), { recursive: true }).map(String).filter(ok).sort().map((f) => {
  const path = join(dir, f);
  return { path, text: readFileSync(join(ROOT, path), "utf8") };
});

/** Fakes and app calls on the real tree whose arguments the check can't read, so only their names are checked (trial-1 C33). */
const UNREAD = [
  "tests/ai.spec.ts: fake ai_test",
  "tests/ai.spec.ts: fake ai_decide",
  "tests/ai.spec.ts: fake ai_decide",
  'src/lib/AiProviders.svelte: invoke("ai_decide")',
  // These pass `key` on its own; act's invoke(cmd, { key }) is checked against both commands (trial-2 C50).
  'src/lib/Correct.svelte: act("fix_add")',
  'src/lib/Correct.svelte: act("fix_dismiss")',
  'src/lib/Fixes.svelte: act("fix_add")',
  'src/lib/Fixes.svelte: act("fix_dismiss")',
  'src/lib/PillLook.svelte: invoke("pill_look_set")',
];

test("437 AC33: the real commands, fakes, default answers and app calls agree", () => {
  const rust = walk("src-tauri/src", (f) => f.endsWith(".rs"));
  const specs = walk("tests", (f) => !f.includes("/") && f.endsWith(".spec.ts"));
  const src = walk("src", (f) => f.endsWith(".svelte") || f.endsWith(".ts"));
  const lib = readFileSync(join(ROOT, "src-tauri/src/lib.rs"), "utf8");
  assert.ok(commands(rust).size > 100, "found the commands");
  assert.ok(specs.length > 20 && src.some((s) => calls(s.text).length), "found the specs and the app calls");
  const real = { rust, lib, specs, tauri: readFileSync(join(ROOT, "tests/tauri.ts"), "utf8"), src };
  const f = check(real);
  assert.deepEqual(f, [], `\n${f.join("\n")}`);
  for (const p of Object.keys(VARIABLE)) assert.ok(src.some((s) => s.path === p), `the list names ${p}, which is not in src/`);

  // AC64 on the real tree: renaming folder_rename's `name` argument fails at Meetings.svelte's act call.
  const renamed = rust.map((r) => ({ ...r, text: r.text.replace(/(fn folder_rename\([^)]*?)\bname:/, "$1title:") }));
  assert.ok(check({ ...real, rust: renamed }).some((m) => m.startsWith(`src/lib/Meetings.svelte: act("folder_rename") passes name,`)));

  // trial-2 C50: renaming fix_add's `key` fails at Fixes.svelte's invoke(cmd, { key }).
  const rekeyed = rust.map((r) => ({ ...r, text: r.text.replace(/(fn fix_add\([^)]*?)\bkey:/, "$1name:") }));
  assert.ok(check({ ...real, rust: rekeyed }).some((m) => m.startsWith(`src/lib/Fixes.svelte: invoke("fix_add") passes key,`)));

  // trial-2 C51: the record's new helper in Meetings.svelte fails.
  const go = src.map((s) => s.path === "src/lib/Meetings.svelte" ? { ...s, text: s.text.replace("</script>", `const go = (cmd, a) => invoke(cmd, a); go("meeting_rename", { id: 1, nope: 2 });\n</script>`) } : s);
  assert.ok(check({ ...real, src: go }).some((m) => m.startsWith("src/lib/Meetings.svelte: an invoke call passes a command name that is not a string literal, in go;")));

  // trial-1 C33: what the check can't read is pinned, so a new unreadable fake or call fails here until listed.
  const unread = [
    ...specs.flatMap((s) => fakes(s.text).filter((x) => !x.reads).map((x) => `${s.path}: fake ${x.name}`)),
    ...src.flatMap((s) => calls(s.text, Object.keys(VARIABLE[s.path] ?? {})).filter((x) => x.names && !x.keys).map((x) => `${s.path}: ${x.via}("${x.names.join('" | "')}")`)),
  ];
  assert.deepEqual(unread, UNREAD, `\n${unread.join("\n")}`);

  // trial-1 C34: a spec that imports test from @playwright/test would drop out of coverage:ui.
  for (const s of specs) assert.match(s.text, /^import \{[^}]*\btest\b[^}]*\} from "\.\/coverage";/m, `${s.path} imports test from "./coverage"`);
});
