// Fixtures for the job log tests of factory job 545 (tests/factory-claim, factory-log and factory-prices .node-test.mjs):
// a temporary git repository, jobs, claims, hook runs and Claude Code transcripts. Not a test file itself.
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";

export const REPO = resolve(import.meta.dirname, "..");
export const CLAIM = join(REPO, "scripts/factory-claim.mjs");
export const PRICES = join(REPO, "scripts/factory-prices.mjs");
export const HOOK = join(REPO, ".claude/hooks/factory-log.mjs");
export const WRAPPER = join(REPO, ".claude/hooks/factory-log.sh");

export const OPUS = "claude-opus-5-5";
export const SONNET = "claude-sonnet-5-5";
export const HAIKU = "claude-haiku-5-5";

const sha = (s) => createHash("sha256").update(s).digest("hex");
export const h8 = (s) => sha(s).slice(0, 8);
export const h16 = (s) => sha(s).slice(0, 16);

export function sleep(ms) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

const temps = [];
export function cleanup() {
  for (const d of temps) {
    spawnSync("chmod", ["-R", "u+rwX", d]);
    rmSync(d, { recursive: true, force: true });
  }
}

// A space in the path checks the scripts' quoting.
export function tempDir(prefix = "factory log-") {
  const d = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  temps.push(d);
  return d;
}

export function repo() {
  const d = tempDir();
  const git = (...a) => execFileSync("git", ["-C", d, ...a], { stdio: "ignore" });
  git("init", "-q");
  git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "init");
  return d;
}

export function worktree(root) {
  const wt = join(tempDir(), "linked tree");
  execFileSync("git", ["-C", root, "worktree", "add", "-q", "--detach", wt], { stdio: "ignore" });
  return wt;
}

export const stateDir = (root) => join(root, "factory/state");
export const jobDir = (root, id) => join(root, "factory/state", String(id));
export const statePath = (root, id) => join(jobDir(root, id), "state.md");

// Writes factory/state/<id>/state.md. `fields` override the defaults; a field set to undefined is left out.
export function job(root, id, fields = {}) {
  const all = { id: String(id), slug: `job-${id}`, title: `Job ${id}`, stage: "build", waiting: "null", risk: "low", worktree: root, ...fields };
  const fm = Object.entries(all).filter(([, v]) => v !== undefined).map(([k, v]) => `${k}: ${v}`).join("\n");
  mkdirSync(jobDir(root, id), { recursive: true });
  writeFileSync(statePath(root, id), `---\n${fm}\n---\n`);
  return statePath(root, id);
}

// The environment of a script run, without the variables of the session that runs these tests.
export function baseEnv(extra = {}) {
  const env = { ...process.env };
  for (const k of Object.keys(env)) if (k.startsWith("CLAUDE_") || k.startsWith("FACTORY_") || k === "MYNA_CAFFEINATED") delete env[k];
  return { ...env, ...extra };
}

const result = (r, ms) => ({ status: r.status, stdout: r.stdout ?? "", stderr: r.stderr ?? "", out: `${r.stdout ?? ""}${r.stderr ?? ""}`, ms });

export function outLines(r) {
  return r.out.split("\n").filter((l) => l.trim() !== "");
}

// `pnpm factory:claim <id>` run from `cwd`, as the session `session` (undefined: no CLAUDE_CODE_SESSION_ID).
export function claim(cwd, id, session) {
  const env = baseEnv(session === undefined ? {} : { CLAUDE_CODE_SESSION_ID: session });
  const t = Date.now();
  const r = spawnSync(process.execPath, [CLAIM, String(id)], { cwd, env, encoding: "utf8", timeout: 30_000 });
  return result(r, Date.now() - t);
}

export function mustClaim(cwd, id, session) {
  const r = claim(cwd, id, session);
  assert.equal(r.status, 0, `claim of ${id} failed: ${r.out}`);
  return r;
}

export function claimAsync(cwd, id, session) {
  return runAsync(process.execPath, [CLAIM, String(id)], { cwd, env: baseEnv({ CLAUDE_CODE_SESSION_ID: session }) });
}

export function runAsync(cmd, args, { cwd, env, input }) {
  return new Promise((done) => {
    const t = Date.now();
    const p = spawn(cmd, args, { cwd, env });
    let stdout = "";
    let stderr = "";
    p.stdout.on("data", (d) => (stdout += d));
    p.stderr.on("data", (d) => (stderr += d));
    p.on("close", (status) => done(result({ status, stdout, stderr }, Date.now() - t)));
    p.stdin.on("error", () => {});
    p.stdin.end(input ?? "");
  });
}

const hookInput = (input) => (typeof input === "string" ? input : JSON.stringify(input));

// The hook script run directly, as the wrapper runs it, with CLAUDE_PROJECT_DIR set to `project`.
export function hook(project, input, env = {}) {
  const t = Date.now();
  const r = spawnSync(process.execPath, [HOOK], {
    input: hookInput(input),
    env: baseEnv({ CLAUDE_PROJECT_DIR: project, ...env }),
    encoding: "utf8",
    timeout: 30_000,
  });
  return result(r, Date.now() - t);
}

export function hookAsync(project, input, env = {}) {
  return runAsync(process.execPath, [HOOK], { cwd: project, env: baseEnv({ CLAUDE_PROJECT_DIR: project, ...env }), input: hookInput(input) });
}

// The registered hook: the wrapper, as Claude Code starts it.
export function wrapper(project, input, env = {}) {
  const t = Date.now();
  const r = spawnSync(WRAPPER, [], {
    input: hookInput(input),
    env: baseEnv({ CLAUDE_PROJECT_DIR: project, ...env }),
    encoding: "utf8",
    timeout: 30_000,
  });
  return result(r, Date.now() - t);
}

// A Claude Code session: its id and its main transcript, `<project>/<id>.jsonl`, in a projects folder outside the repo.
export function session(project, id) {
  return { id, project, transcript: join(project, `${id}.jsonl`) };
}

export const agentFile = (project, sessionId, agentId) => join(project, sessionId, "subagents", `agent-${agentId}.jsonl`);

export const stopIn = (s, root) => ({
  session_id: s.id,
  transcript_path: s.transcript,
  cwd: root,
  permission_mode: "default",
  hook_event_name: "Stop",
  stop_hook_active: false,
  last_assistant_message: "Done.",
});

export const promptIn = (s, root, prompt, promptId) => ({
  session_id: s.id,
  transcript_path: s.transcript,
  cwd: root,
  permission_mode: "default",
  hook_event_name: "UserPromptSubmit",
  prompt,
  prompt_id: promptId,
});

export const startIn = (s, root, agentId, agentType = "general-purpose") => ({
  session_id: s.id,
  transcript_path: s.transcript,
  cwd: root,
  hook_event_name: "SubagentStart",
  agent_id: agentId,
  agent_type: agentType,
});

export const agentStopIn = (s, root, agentId, agentType = "general-purpose") => ({
  session_id: s.id,
  transcript_path: s.transcript,
  cwd: root,
  permission_mode: "default",
  hook_event_name: "SubagentStop",
  stop_hook_active: false,
  agent_id: agentId,
  agent_type: agentType,
  agent_transcript_path: agentFile(s.project, s.id, agentId),
  last_assistant_message: "Report.",
});

const iso = (ms) => new Date(ms).toISOString();

// Usage of a call numbered n: every field a multiple of n, so a sum of calls is a sum of their numbers.
export const usage = (n) => ({ input: n, output: 2 * n, cache_read: 3 * n, w5: 4 * n, w1h: 5 * n });

// The token counts of the calls with these usages, in the form of a `tokens` entry.
export function tok(...usages) {
  const t = { input: 0, output: 0, cache_read: 0, cache_write_5m: 0, cache_write_1h: 0, calls: 0 };
  for (const u of usages) {
    const v = typeof u === "number" ? usage(u) : u;
    t.input += v.input;
    t.output += v.output;
    t.cache_read += v.cache_read;
    t.cache_write_5m += v.w5;
    t.cache_write_1h += v.w1h;
    t.calls += 1;
  }
  return t;
}

// One API call as `lines` transcript lines with the same message id, as Claude Code writes a reply with several blocks.
// `u` is a number (see `usage`) or { input, output, cache_read, w5, w1h }; `noCreation` leaves out `cache_creation`.
export function call(id, model, u, at, { lines = 1, noCreation = false, sessionId = "s" } = {}) {
  const v = typeof u === "number" ? usage(u) : u;
  const usageField = {
    input_tokens: v.input,
    output_tokens: v.output,
    cache_read_input_tokens: v.cache_read,
    cache_creation_input_tokens: v.w5 + v.w1h,
    ...(noCreation ? {} : { cache_creation: { ephemeral_5m_input_tokens: v.w5, ephemeral_1h_input_tokens: v.w1h } }),
    service_tier: "standard",
  };
  const out = [];
  for (let i = 0; i < lines; i++) {
    out.push(
      JSON.stringify({
        parentUuid: null,
        isSidechain: false,
        type: "assistant",
        timestamp: iso(at),
        sessionId,
        uuid: `${id}-${i}`,
        message: { id, type: "message", role: "assistant", model, content: [{ type: "text", text: `part ${i}` }], usage: usageField },
      }),
    );
  }
  return out.join("\n") + "\n";
}

// A user line of the transcript: a prompt's line with `promptId` and `turnOrigin` (undefined: left out).
export function userLine(promptId, origin, at, content = "a message") {
  const o = { parentUuid: null, type: "user", timestamp: iso(at), uuid: `u-${promptId}-${at}`, message: { role: "user", content } };
  if (promptId !== undefined) o.promptId = promptId;
  if (origin !== undefined) o.turnOrigin = origin;
  return JSON.stringify(o) + "\n";
}

export function append(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  appendFileSync(path, text);
}

export const logPath = (root, id) => join(jobDir(root, id), "log.jsonl");

export function rawLog(root, id) {
  return existsSync(logPath(root, id)) ? readFileSync(logPath(root, id), "utf8") : "";
}

export function logLines(root, id) {
  return rawLog(root, id).split("\n").filter(Boolean).map((l) => JSON.parse(l));
}

export const last = (lines) => lines[lines.length - 1];

// Every log.jsonl under factory/state/, by job folder name, as text.
export function allLogs(root) {
  const out = {};
  const dir = stateDir(root);
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    const p = join(dir, name, "log.jsonl");
    if (existsSync(p)) out[name] = readFileSync(p, "utf8");
  }
  return out;
}

// Every path under `dir` (but .git), with each file's bytes as text and "<dir>" for a folder.
export function snapshot(dir) {
  const out = {};
  const walk = (d) => {
    for (const name of readdirSync(d)) {
      const p = join(d, name);
      const rel = relative(dir, p);
      if (rel === ".git") continue;
      if (statSync(p).isDirectory()) {
        out[rel] = "<dir>";
        walk(p);
      } else {
        try {
          out[rel] = readFileSync(p, "latin1");
        } catch {
          out[rel] = "<unreadable>";
        }
      }
    }
  };
  if (existsSync(dir)) walk(dir);
  return out;
}

// Per-model sums of the base token fields of every `stop` or `agent-stop` line given (`above` left out).
export function sumTokens(lines) {
  const sum = {};
  for (const l of lines) {
    for (const [model, t] of Object.entries(l.tokens ?? {})) {
      const s = (sum[model] ??= { input: 0, output: 0, cache_read: 0, cache_write_5m: 0, cache_write_1h: 0, calls: 0 });
      for (const k of Object.keys(s)) s[k] += t[k];
    }
  }
  return sum;
}
