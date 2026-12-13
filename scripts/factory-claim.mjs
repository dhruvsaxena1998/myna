// `pnpm factory:claim <id>` (issue #545): this Claude Code session claims factory job <id>, so the hooks of
// .claude/hooks/factory-log.mjs append its events to the job's log. One session holds a job at a time: the claim
// takes the job from any other session. Prints one line; exits 1 when the claim fails, leaving the session unclaimed.
import { mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { appendLine, hash8, jobState, mainCheckout, stateRoot, writeAtomic } from "./factory-state.mjs";

function fail(why) {
  console.log(`claim: ${why}`);
  process.exit(1);
}

const read = (path) => {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
};

const sessionId = process.env.CLAUDE_CODE_SESSION_ID;
if (!sessionId) fail("no session id");
const id = process.argv[2] ?? "";
const time = Date.now();
const hash = hash8(sessionId);

const main = mainCheckout(process.cwd());
if (!main) fail("not in a git repository");
const state = stateRoot(main);
const sessionDir = join(state, "sessions", hash);
const claimFile = join(sessionDir, "claim");

// Removes the session's earlier claim, so a failed claim leaves the session unclaimed rather than on its old job.
function unclaim() {
  try {
    rmSync(claimFile, { force: true });
  } catch {
    fail("can't remove this session's earlier claim");
  }
}

if (!/^\d+$/.test(id)) {
  unclaim();
  fail(`the job id is not a number`);
}
const jobDir = join(state, id);
let stage = null;
let waiting = null;
try {
  ({ stage, waiting } = jobState(join(jobDir, "state.md")));
} catch {
  unclaim();
  fail(`job ${id} has no readable state.md`);
}
if (!stage) {
  unclaim();
  fail(`job ${id} is not at a running stage`);
}

const old = (() => {
  try {
    return JSON.parse(read(claimFile));
  } catch {
    return null;
  }
})();
const holder = read(join(jobDir, "session"))?.trim();
unclaim();

try {
  appendLine(join(jobDir, "log.jsonl"), { v: 1, time, event: "claim", session: hash, stage, waiting });
} catch {
  fail(`can't append to job ${id}'s log`);
}
try {
  writeAtomic(join(jobDir, "session"), `${hash}\n`);
} catch {
  fail(`can't write job ${id}'s session file`);
}
// A claim of the job this session already holds keeps the time it started on it; any other claim starts afresh.
const keep = old?.job === id && holder === hash && Number.isInteger(old?.since);
try {
  mkdirSync(sessionDir, { recursive: true });
  writeAtomic(claimFile, JSON.stringify({ v: 1, job: id, since: keep ? old.since : time, time }) + "\n");
} catch {
  fail("can't write this session's claim");
}
console.log(`claimed ${id}`);
