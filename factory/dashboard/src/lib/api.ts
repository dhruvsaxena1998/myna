// Job shapes follow .claude/skills/factory/format.md (state.md frontmatter plus what server.mjs adds).
// The pack view's shapes (PackView and below) are stated in factory/dashboard/CONTRACT.md.
export type Review = "off" | "running" | "pass" | "fail";
export type Event = { time: string; stage: string; actor: string; what: string; job: string | number };
export type Job = {
  id: string | number;
  slug: string;
  title?: string;
  stage: string;
  waiting: string | null;
  column: "needs-you" | "in-progress" | "done";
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

export type Tone = "red" | "green" | "amber";
export type TrialCard = { n: number; tier: string | null; blocking: number | null; verdict: string | null; latest: boolean; charges: { id: string; title: string; ruling: string }[]; summary: string | null; html: string };
export type PackTab = {
  key: string;
  label: string;
  count?: string;
  countTone?: "red";
  more: boolean;
  html?: string;
  nav?: { id: string; title: string; depth: number }[];
  cards?: TrialCard[];
  events?: Omit<Event, "job">[];
  older?: { time: string; actor: string; what: string }[];
  note?: string;
  images?: string[];
};
export type Overview = {
  empty: boolean;
  issue: string | null;
  summary: string | null;
  changes: string | null;
  latest: { when: string; actor: string; what: string }[];
  note: string | null;
  open: string[];
  stands: { key: string; label: string; value: string; tone: Tone | null; line: string }[];
  more: { key: string; label: string; text: string }[];
};
export type PackView = { tabs: PackTab[]; overview: Overview };

/** `GET /api/jobs/<id>/analytics` (server.mjs `analytics`, #405). A `null` value has no usage record behind it. */
export type Tokens = { input: number | null; output: number | null; cache_read: number | null; cache_creation: number | null; total: number | null };
export type AgentRow = { id: string; parent: string | null; name: string | null; model: string | null; tokens: Tokens | null; cost_usd: number | null };
export type Step = { stage: string; round: number | null; start: string; run_ms: number; agents: number | null; tokens: Tokens | null; cost_usd: number | null; agent_rows: AgentRow[] };
export type Analytics = {
  measured: boolean;
  wall_ms: number | null;
  tokens: Tokens | null;
  cost_usd: number | null;
  subagents: number | null;
  foreman: { model: string | null; tokens: Tokens | null; cost_usd: number | null } | null;
  steps: Step[];
  shared_with: string[];
};

const get = async <T>(url: string): Promise<T> => {
  const res = await fetch(url);
  if (!res.ok) throw new Error((await res.json().catch(() => ({}))).error ?? res.statusText);
  return res.json();
};

export const api = {
  jobs: () => get<{ jobs: Job[]; main: { broken?: boolean; issue?: string } }>("/api/jobs"),
  view: (id: Job["id"]) => get<PackView>(`/api/jobs/${id}/view`),
  analytics: (id: Job["id"]) => get<Analytics>(`/api/jobs/${id}/analytics`),
  image: (id: Job["id"], name: string) => `/api/jobs/${id}/file?name=${encodeURIComponent(name)}`,
  backlog: (refresh = false) => get<{ tracker: string; issues: Issue[] }>(`/api/backlog${refresh ? "?refresh" : ""}`),
  start: async (issue: string) => {
    const res = await fetch(`/api/start?issue=${encodeURIComponent(issue)}`, { method: "POST", headers: { "x-factory": "1" } });
    return (await res.json()) as { opened?: boolean; command?: string; error?: string };
  },
};

export const CHIPS = [
  ["sec", "security"],
  ["ui", "ui"],
  ["ux", "ux"],
  ["corr", "correctness"],
  ["compat", "compatibility"],
  ["arch", "architecture"],
  ["std", "standards"],
  ["evid", "evidence"],
] as const;

export function since(iso?: string) {
  if (!iso) return "";
  const m = Math.max(0, Math.round((Date.now() - Date.parse(iso)) / 60_000));
  return m < 60 ? `${m}m` : m < 1440 ? `${Math.floor(m / 60)}h` : `${Math.floor(m / 1440)}d`;
}

/** localStorage, or nothing when the browser refuses it (list.ts readStored falls back to the default). */
export const stored = {
  get: (key: string) => localStorage.getItem(key),
  set: (key: string, value: string | null) => {
    try {
      if (value === null) localStorage.removeItem(key);
      else localStorage.setItem(key, value);
    } catch {} // a refused write only means it isn't remembered
  },
};
