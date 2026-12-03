# Software factory: agreed design (grilling, 2026-12-02)

Status: agreed with the user. Build in one PR, branch `factory-bootstrap`, 4 commits: skills → trial → factory → dashboard.
Goal: build for Myna first, extract later as a generic, shareable factory.

## Pipeline

- `/factory <request | issue>` runs in the user's session (the **foreman**). Free text creates an issue first. **Job id = issue id** (GitHub `#142` → branch `factory/142-slug`, pack `docs/factory/142-slug/`; scratch tracker → `<feature>-<NN>`).
- Commands: `/factory <request>`, `/factory <id>` (continue whatever the job needs: answers, resume, retry with notes), `/factory approve <id>`, `/factory status`. Flags: `--model stage=model`, `--yolo` (skip interview and the high-tier pre-build stop).
- **Router** (haiku) runs at intake (picks spec/enrich models) and again after enrich passes (builder model). Writes model + one-line reason per stage into state.
- **Spec**: interview in the foreman session, grounded in GLOSSARY.md, docs/adr/, docs/. Research runs as a background subagent; prototypes run in the job worktree (created at spec), code deleted before build, notes/screenshots kept. A `factory-spec` subagent (routed model) writes the pack from the transcript.
  - Pack: `spec.md` (problem, behaviour, testable acceptance criteria, out of scope, expected risk tier), `context.md` (ADRs, glossary terms, code areas), `questions.md` (Q&A record, `## Open` section), `research/`, prototype notes.
  - Pack committed to `main` (docs-only) at spec start; the job PR updates it.
  - Open questions: no `answer` command. Foreman asks them in chat; user answers freely, foreman records them and re-runs enrich.
  - New terms / decisions → GLOSSARY entry / draft ADR (domain-modeling) in the job's PR.
- **Enrich-spec** (`factory-enrich`, fresh agent): checks vague/untestable criteria, ADR/glossary conflicts, missing edge cases, data compatibility (AGENTS.md), scope to split. (i) fixes what it can itself, (ii) user-only decisions → open questions. Max 3 cycles. Too big → proposes N child jobs for user approval. Pass → sets issue `ready-for-agent`, build starts automatically; expected high tier asks the user once first.
- Any open issue can be started (the interview is the triage), except `wontfix`.
- **Build** (`factory-builder`, in the `wt` worktree; never Agent `isolation: worktree`): tdd from acceptance criteria, ponytail rules, diagnosing-bugs when stuck, README for user-visible changes. On review failure gets only the blocking charges.
  - **Local gate** (no CI; repo is public but macOS runners stay pending): `pnpm tauri build --debug --no-bundle`, Rust tests with time limit, `pnpm test:unit`, `pnpm test:extension`, `pnpm check`, clippy no new warnings. Output in `build.md`. Non-code jobs record skipped steps.
- **Review** = upgraded `/trial`, started by the foreman (subagents can't spawn the trial's agents).
  - Panel = tier roster + **security always** + **ui/ux** when diff touches `src/routes/`, `*.svelte`, `extension/`. All in parallel in phase one. Applies to every /trial.
  - New **step 0 Exhibits**: Evidence runs `vite dev` + Playwright screenshots of touched routes in spec'd states; given to ui/ux. Evidence stays the only executor.
  - **Factory mode**: judge agent rules at every tier. Pause for the user on `escalate: spec-change` charges (fix would change acceptance criteria, user-visible behaviour, scope, or conflict with spec/ADR), and at high tier on guilty security/compatibility charges. User rules, pack updates, loop continues. Manual /trial keeps the user as high-tier judge.
  - Factory trial records + exhibits committed: `docs/factory/<id>/trial-<n>.md`. Manual trials stay in `.scratch/trials/`. Update AGENTS.md Review rule.
  - Max 3 builder rounds → Needs you.
- **PR**: rebase onto main before final gate; conflicts → builder; gate always re-runs; trial re-runs only if resolution changed code beyond the merge. Body (pr skill): tier + verdict, each gate command pass/fail + duration + ~20-line tail, test counts before/after, pack link, `Closes #N`. Screenshots not in PR (dashboard only).
  - Low → foreman squash-merges, removes worktree (`wt remove --reap`). Medium/High → waits for `/factory approve <id>`. Always a PR, never a direct push to main.
- Parallel jobs allowed (separate sessions, one worktree each). `/factory <id>` resumes a stalled job; stalled = no state change for 30 min.

## State and storage

- Lasting record (the "wiki"): `docs/factory/<id>-<slug>/` committed: pack, `events.md` (append-only milestone lines, e.g. `10:42 builder: tests red (3 failing)`), trials, exhibits.
- Fast runtime state: `.scratch/factory/<id>/state.md` (stage, attempt, heartbeat, worktree path, models).

## Config and models

- `.claude/factory/config.md`: `tracker: github | scratch` (default github), model table, dashboard port.
- Defaults: spec/enrich opus (router may pick fable for ambiguous / design-heavy), builder opus or sonnet at high effort (small, well-specified packs), research sonnet, prosecutors sonnet, judge opus. Precedence: user flag > router > config. Interview model = user's session model.
- Tracker adapters: `.claude/skills/factory/trackers/github.md` and `scratch.md`. Issue sync: `in-factory` label (scratch: `Status: in-factory`) on start, removed if abandoned; `Closes #N`. Stage not mirrored.

## Dashboard

- `factory/dashboard/`: own package.json, Vite + Svelte 5 + Tailwind + shadcn-svelte primitives (Card, Badge, Sheet, Tabs, Dialog, Button), default shadcn theme, light/dark. Built static, served by a Node server on `:4317` (`pnpm factory:dash`; `/factory` starts it if not running and prints the link). Markdown via markdown-it (already a dependency). fs.watch + SSE.
- Reads packs from the job's worktree when present (`wt list --format=json`), else main.
- Columns: **Needs you** (left, highlighted; origin tag) | Spec | Enrich | Build | Review | PR | Done (last 10 + search).
- Card: id, title, tier chip, review chips `sec ui ux corr compat arch evid` (pass/fail/running/off), build round `2/3`, open-questions badge, model chips, time in stage, heartbeat dot, PR link, copy `/factory <id>`.
- Side panel tabs: Spec, Research, Build, Trials, Exhibits gallery, Timeline.
- Bottom strip: latest events across jobs. Header: in progress, waiting on you, merged this week. No cost tracking in v1.
- Browser notification when a card enters Needs you.
- **Backlog popup**: open issues grouped by milestone (scratch: feature folder), triage filter chips (`ready-for-agent` first), search; in-job issues show stage chip. Start / drag to Spec opens a terminal pane with `claude "/factory <issue>"` (Rex if available, else Terminal.app, else copy command). Only write action on the board.

## Repo

- Vendored skills (copy into `.claude/skills/<name>/` + `SOURCE.md`: origin, version, license, lines changed): grilling, domain-modeling, codebase-design, tdd, diagnosing-bugs, pr, prototype, research, writing-for-agents (mattpocock-skills 1.3.1, MIT), ponytail (5.3.3, MIT; skill only, no hook). Drop `agents/openai.yaml`; tdd's `code-review` mention → `/trial`. Factory-specific behaviour lives in factory files, not in vendored skills.
- Not vendored: wizard, rex, ponytail-audit/debt/gain/help/review, mattpocock code-review, built-ins.
- `.claude/settings.json` allowlist: wt (switch, remove, list, step prune), gh (pr create/view/merge, issue view/edit/create), pnpm, cargo, git add/commit/push/rebase/fetch. No force-push, no push to main.
- ADR `0004-software-factory.md`; AGENTS.md Factory section + Review rule update. README unchanged (dev tooling).

## First job (dogfood)

Consolidate the issue trackers: 152 `.scratch` issue files + 31 open GitHub issues (16 milestones) → GitHub. Build produces `migration.md` (per file: create / merge into #N / close as done / drop, with the exact text). Trial focuses on mapping correctness + private-content leaks. Always Needs you before applying (public, irreversible). Apply script runs `gh` and writes issue numbers back.

## Unchecked

- `.impeccable/` content; shadcn-svelte with Tailwind v4 in a standalone Vite app. Check in commit 4.

## Changes after agreement (2026-12-02, during the build)

- Pack is committed and pushed on the **job branch** after every step (not to main at spec start); the branch is created at intake, so it holds the pack from the first question. Merges with the PR.
- **Verify** (phase zero of /trial, Evidence): acceptance matrix `verify.md`, one proof per AC (biting test, exhibit, or manual checklist); unproved AC blocks; manual rows → `waiting: verify`; matrix leads the PR body.
- **Post-merge main check** in the job's warm worktree; failure → needs-triage issue + `.scratch/factory/main.md` broken banner.
- **No Rex / terminal dependency** anywhere in trial or factory: real app = background `pnpm tauri dev` + log + `screencapture`. Backlog Start uses Terminal.app (osascript) or copies the command.
- **Permissions:** any agent reports `permission needed: …`; foreman sets `waiting: permission` and asks; never worked around.
- **Security prosecutor** uses vendored Cloudflare `security-audit` (guidance mode only), topic files picked by diff.
- shadcn-svelte preset: `nova`, base colour neutral.
