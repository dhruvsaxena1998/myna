#!/usr/bin/env node
// The factory's frozen-test check (#524, factory skill step 5): every test that tests.md lists is still in its file,
// with the same lines as at the freeze commit. Usage: node scripts/frozen-tests.mjs <worktree> <pack folder>.
// Exits 1 and names each changed or removed test. Running the tests is the gate's job, not this script's.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

/** The lines of the test called `name`: its attributes (`#[test]`, `#[ignore]`), its head and its braced body. */
export function block(text, name) {
  const lines = text.split("\n");
  const esc = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const head = new RegExp(`\\bfn\\s+${esc}\\s*[(<]|["'\`]${esc}["'\`]`);
  const at = lines.findIndex((l) => head.test(l));
  if (at < 0) return null;
  let start = at;
  while (start > 0 && /^\s*#\[/.test(lines[start - 1])) start--;
  let depth = 0;
  let opened = false;
  for (let i = at; i < lines.length; i++) {
    for (const c of lines[i]) {
      if (c === "{") (depth++, (opened = true));
      else if (c === "}") depth--;
    }
    // shortcut: braces inside strings count too; fine for test bodies, revisit if a frozen test trips it
    if (opened && depth <= 0) return lines.slice(start, i + 1).join("\n");
  }
  return lines.slice(start).join("\n");
}

/** The freeze commit and the tests of tests.md's table (rows whose Test cell is "`file`, `name`"). */
export function rows(md) {
  const frozen = /^frozen:\s*(\S+)/m.exec(md)?.[1] ?? null;
  const tests = [];
  for (const line of md.split("\n")) {
    const cells = line.split("|").map((c) => c.trim());
    const m = /^`([^`]+)`,\s*`([^`]+)`$/.exec(cells[3] ?? "");
    if (/^AC\d+$/.test(cells[1] ?? "") && m) tests.push({ ac: cells[1], file: m[1], name: m[2] });
  }
  return { frozen, tests };
}

/** "same", "changed" or "removed": the test `name` at the freeze (`before`) against now (`after`). */
export function compare(before, after, name) {
  const now = block(after, name);
  if (now === null) return "removed";
  return block(before, name) === now ? "same" : "changed";
}

function main([worktree, pack]) {
  if (!worktree || !pack) {
    console.error("usage: node scripts/frozen-tests.mjs <worktree> <pack folder>");
    return 2;
  }
  const { frozen, tests } = rows(readFileSync(join(pack, "tests.md"), "utf8"));
  if (!frozen) {
    console.error("tests.md has no frozen commit");
    return 2;
  }
  let bad = 0;
  for (const t of tests) {
    let before;
    try {
      before = execFileSync("git", ["-C", worktree, "show", `${frozen}:${t.file}`], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    } catch {
      console.log(`${t.ac} ${t.file} ${t.name}: not in the freeze commit`);
      bad++;
      continue;
    }
    let after = "";
    try {
      after = readFileSync(join(worktree, t.file), "utf8");
    } catch {}
    const r = compare(before, after, t.name);
    if (r !== "same") {
      console.log(`${t.ac} ${t.file} ${t.name}: ${r}`);
      bad++;
    }
  }
  console.log(bad ? `${bad} of ${tests.length} frozen tests changed` : `${tests.length} frozen tests unchanged`);
  return bad ? 1 : 0;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) process.exit(main(process.argv.slice(2)));
