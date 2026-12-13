// Shared helpers of the factory job log (issue #545): the main checkout, the id hashes, a job's state.md frontmatter,
// the log append and the write through a temporary file and a rename. Used by factory-claim.mjs, factory-prices.mjs
// and .claude/hooks/factory-log.mjs. Node's built-in modules only.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// The stages of a running job: a claim and the hooks act only on these.
export const STAGES = ["spec", "enrich", "proof", "tests", "build", "review", "pr"];
// The `waiting` values of format.md, *Runtime state*. Any other value is logged as null.
export const WAITING = ["questions", "tests", "spec-change", "high-risk-start", "verify", "permission", "approve", "rounds-exhausted", "apply"];
// A name the log may hold (agent type, model, turn origin). Anything else could be text.
export const NAME = /^[A-Za-z0-9_:.-]{1,64}$/;

const sha = (s) => createHash("sha256").update(String(s)).digest("hex");
export const hash8 = (s) => sha(s).slice(0, 8);
export const hash16 = (s) => sha(s).slice(0, 16);

// The main checkout: the first worktree git lists, from `dir`. Null when `dir` is in no git repository.
// GIT_* variables are dropped so a run inside a git hook asks about `dir`, not the hook's repository.
export function mainCheckout(dir) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
  const r = spawnSync("git", ["-C", dir, "worktree", "list", "--porcelain"], { encoding: "utf8", env, timeout: 5_000 });
  if (r.status !== 0 || typeof r.stdout !== "string") return null;
  const line = r.stdout.split("\n").find((l) => l.startsWith("worktree "));
  return line ? line.slice("worktree ".length) : null;
}

export const stateRoot = (main) => join(main, "factory", "state");

// The frontmatter lines of a state.md text (between the first two `---` lines), or null when it has none.
export function frontmatter(text) {
  const lines = text.split("\n");
  if (lines[0] !== "---") return null;
  const close = lines.indexOf("---", 1);
  return close < 0 ? null : { lines, close };
}

// A frontmatter value from its `key: value` line, without a trailing ` # …` comment or surrounding quotes.
export function field(fm, key) {
  const line = fm.lines.slice(1, fm.close).find((l) => l.startsWith(`${key}:`));
  if (line === undefined) return undefined;
  let v = line.slice(key.length + 1).replace(/\s#.*$/, "").trim();
  if (/^(".*"|'.*')$/.test(v)) v = v.slice(1, -1);
  return v;
}

// The `stage` and `waiting` of a job's state.md, the stage only when it is a running one. Throws when unreadable.
export function jobState(path) {
  const fm = frontmatter(readFileSync(path, "utf8"));
  if (!fm) return { stage: null, waiting: null, fm: null };
  const stage = field(fm, "stage");
  const waiting = field(fm, "waiting");
  return { stage: STAGES.includes(stage) ? stage : null, waiting: WAITING.includes(waiting) ? waiting : null, fm };
}

// Appends one whole line with a single O_APPEND write, so concurrent appends don't interleave.
export function appendLine(path, obj) {
  appendFileSync(path, JSON.stringify(obj) + "\n");
}

// Writes `text` to `path` through a temporary file named with the process id, then a rename.
export function writeAtomic(path, text) {
  const tmp = `${path}.tmp-${process.pid}`;
  try {
    writeFileSync(tmp, text);
    renameSync(tmp, path);
  } catch (e) {
    rmSync(tmp, { force: true, recursive: true });
    throw e;
  }
}
