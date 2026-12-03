// Shapes follow .claude/skills/factory/format.md (state.md frontmatter plus what server.mjs adds).
export type Review = "off" | "running" | "pass" | "fail";
export type Event = { time: string; actor: string; what: string; job: string | number };
export type Job = {
  id: string | number;
  slug: string;
  title?: string;
  stage: string;
  waiting: string | null;
  column: string;
  risk?: "low" | "medium" | "high";
  round?: number;
  open_questions?: number;
  pr?: string;
  verify?: string;
  models?: Record<string, { model: string; effort?: string; reason?: string }>;
  reviews?: Record<string, Review>;
  stage_since?: string;
  heartbeat?: string;
  stalled: boolean;
  lastEvent: Event | null;
};
export type Issue = { id: string; title: string; group: string; labels: string[] };
/** One job-sheet tab (server.mjs packView): rendered markdown with its sidebar, the timeline, or the exhibits. */
export type PackTab = { key: string; label: string; html?: string; nav?: { id: string; title: string; depth: number }[]; foldable?: boolean; events?: Event[]; images?: string[] };

const get = async <T>(url: string): Promise<T> => {
  const res = await fetch(url);
  if (!res.ok) throw new Error((await res.json().catch(() => ({}))).error ?? res.statusText);
  return res.json();
};

export const api = {
  jobs: () => get<{ jobs: Job[]; feed: Event[]; main: { broken?: boolean; issue?: string } }>("/api/jobs"),
  view: (id: Job["id"]) => get<{ tabs: PackTab[] }>(`/api/jobs/${id}/view`),
  image: (id: Job["id"], name: string) => `/api/jobs/${id}/file?name=${encodeURIComponent(name)}`,
  backlog: (refresh = false) => get<{ tracker: string; issues: Issue[] }>(`/api/backlog${refresh ? "?refresh" : ""}`),
  start: async (issue: string) => {
    const res = await fetch(`/api/start?issue=${encodeURIComponent(issue)}`, { method: "POST", headers: { "x-factory": "1" } });
    return (await res.json()) as { opened?: boolean; command?: string; error?: string };
  },
};

export const COLUMNS = [
  { key: "needs-you", label: "Needs you" },
  { key: "spec", label: "Spec" },
  { key: "enrich", label: "Enrich" },
  { key: "build", label: "Build" },
  { key: "review", label: "Review" },
  { key: "pr", label: "PR" },
  { key: "done", label: "Done" },
] as const;

export const CHIPS = [
  ["sec", "security"],
  ["ui", "ui"],
  ["ux", "ux"],
  ["corr", "correctness"],
  ["compat", "compatibility"],
  ["arch", "architecture"],
  ["evid", "evidence"],
] as const;

export function since(iso?: string) {
  if (!iso) return "";
  const m = Math.max(0, Math.round((Date.now() - Date.parse(iso)) / 60_000));
  return m < 60 ? `${m}m` : m < 1440 ? `${Math.floor(m / 60)}h` : `${Math.floor(m / 1440)}d`;
}
