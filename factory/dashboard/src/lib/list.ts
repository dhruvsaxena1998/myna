// The job list's logic (#422), shared by the Svelte side and list.test.mjs (Node runs this file by stripping its types,
// so keep it to erasable TypeScript: no enums, no imports other than `import type`).
import type { Job } from "./api";

export const STAGES = ["spec", "enrich", "proof", "tests", "build", "review", "pr"];

/** spec.md, *What a job needs from the owner*: the phrase per `waiting` value. */
const ASK: Record<string, string> = {
  questions: "Answer open questions",
  tests: "Sign off the tests",
  approve: "Approve the merge",
  verify: "Check something by hand",
  "spec-change": "Approve a spec change",
  "high-risk-start": "Confirm a high-risk start",
  permission: "Grant a permission",
  "rounds-exhausted": "Out of build rounds: decide",
  apply: "Run the approved apply step",
};

export function need(waiting: string, id: Job["id"]) {
  return { phrase: ASK[waiting] ?? waiting, command: waiting === "approve" ? `/factory approve ${id}` : `/factory ${id}` };
}

/** A trial charge row's ruling chip (AC43). */
export const rulingChip = (ruling: string) => (ruling === "guilty" ? "chip-red" : ["acquitted", "dismissed", "withdrawn"].includes(ruling) ? "chip-green" : "chip-amber");

/** The list's sections; `Job.column` (server.mjs `column`) says which one a job is in. */
export const SECTIONS = [
  { key: "needs-you", label: "Needs you" },
  { key: "in-progress", label: "In progress" },
  { key: "done", label: "Done" },
] as const;

export const matches = (j: Job, query: string) => !query || `${j.id} ${j.title ?? j.slug}`.toLowerCase().includes(query.toLowerCase());

/** Jobs per section matching `query`, newest `stage_since` first; Done is cut to 10 unless filtered or `showAll`. */
export function group(jobs: Job[], query: string, showAll = false) {
  const newest = (a: Job, b: Job) => (b.stage_since ?? "").localeCompare(a.stage_since ?? ""); // a missing one sorts last
  const lists: Record<string, Job[]> = Object.fromEntries(SECTIONS.map(({ key }) => [key, jobs.filter((j) => j.column === key && matches(j, query)).sort(newest)]));
  const doneTotal = lists.done.length;
  const cut = !query && !showAll && doneTotal > 10;
  if (cut) lists.done = lists.done.slice(0, 10);
  return { lists, doneTotal, cut };
}

/** A row's second line: the red phrase for a job in Needs you, then the last event. */
export function secondLine(j: Job) {
  const e = j.lastEvent;
  if (j.column === "needs-you") return { phrase: need(j.waiting ?? "", j.id).phrase, text: e ? ` · ${e.what}` : "" };
  return { phrase: "", text: e ? `${e.actor}: ${e.what}` : "" };
}

/** The 5-step stage bar: "on" before the stage, "now" at it, all "on" when done; and its label. */
export function stageBar(j: Pick<Job, "stage" | "round">) {
  const i = STAGES.indexOf(j.stage);
  const done = j.stage === "done";
  return {
    steps: STAGES.map((_, k) => (done || (i >= 0 && k < i) ? "on" : k === i ? "now" : "")),
    label: done ? "merged" : j.stage === "build" && j.round ? `build · r${j.round}` : j.stage,
  };
}

/** A remembered value: `parse` returns undefined for anything the dashboard doesn't write; then, or on any error, `fallback`. */
export function readStored<T>(get: (key: string) => string | null, key: string, parse: (raw: string) => T | undefined, fallback: T): T {
  try {
    const raw = get(key);
    const v = raw == null ? undefined : parse(raw);
    return v === undefined ? fallback : v;
  } catch {
    return fallback;
  }
}

/**
 * A pack-relative link (`context.md#glossary`) as the tab showing that file and the id of its anchor, or null when the
 * href has a scheme, isn't a `.md` path or no tab shows that file. Ids follow pack.mjs: `pv-<tab key slug>[-<file>]-<frag>`.
 */
export function packLink(href: string, keys: string[]): { tab: string; id: string | null } | null {
  const m = /^([\w.-]+|research\/[\w.-]+)\.md(?:#(.+))?$/.exec(href);
  if (!m) return null;
  const [, file, frag] = m;
  const own = /^((trial|review)-\d+|research\/.+)$/.test(file); // files that share a tab get their own id part
  const tab = /^(trial|review)-\d+$/.test(file) ? "trials" : file.startsWith("research/") ? "research" : keys.includes(`${file}.md`) ? `${file}.md` : file;
  if (!keys.includes(tab)) return null;
  const prefix = `pv-${tab.toLowerCase().replace(/[^a-z0-9]+/g, "-")}${own ? `-${file.replace(/^research\//, "").toLowerCase()}` : ""}`;
  return { tab, id: frag ? `${prefix}-${decodeURIComponent(frag)}` : null };
}
