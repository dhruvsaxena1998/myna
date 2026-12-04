# Context

- [Issue #443](https://github.com/dhruvsaxena1998/myna/issues/443): the job. It left one thing for the interview, how the story pages fit, which Q7 settles.
- [`questions.md`](questions.md): the authority. Q1 and Q7 give the page format. Q2 and Q13 give the factory pages. Q3 and Q10 move the backfill to the next job. Q4 and Q11 define `/factory ask`. Q5, Q8 and Q12 say who updates the wiki and from which list. Q9 makes a missing update blocking. Q14 gives the fix to `/factory status <id>`.
- [ADR 0004: software factory](../../adr/0004-software-factory.md): the pack is the lasting record of how a job was decided, and the review is `/trial`. This job adds the page that joins the packs, and one bullet to the ADR. It is also a source for the six area pages.
- [`AGENTS.md`](../../../AGENTS.md): *Shipping* has the README rule the wiki rule sits next to. *Domain docs* names `docs/wiki/`. *Worktrees* says work with no ticket goes straight to `main`, which is how `/factory status <id>` already pushes a `done` job's pack. *Compatibility* doesn't apply: the job stores no app data.
- [`docs/wiki/README.md`](../../wiki/README.md): the wiki's index. It gains the page format, so one file tells a writer where a page is and how it is built.
- [`docs/wiki/product/stories/`](../../wiki/product/stories/README.md): the 18 story pages. None has a `###` heading today, which is why adding one `#` to each heading is safe. `README.md` there lists 01 to 17 and lacks 18.
- [`docs/wiki/factory/design.md`](../../wiki/factory/design.md): the factory's design from its first day. It stays as history (Q13), and several of its statements are no longer true, so the area pages are written from the skills and the packs, not from it.
- [`docs/factory/`](../): the 13 shipped packs the area pages are written from: 258, 383, 384, 386, 401, 402, 403, 404, 405, 422, 423, 424, 429. The packs before #423 use the older format.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the foreman. *Commands* and *Status of one job* are where `ask` and the wiki check go. *Every step*, *Dashboard* starts the dashboard at every command, which `ask` must not do. *Intake* turns free text into an issue, which is why `ask` must be told apart from a request.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the job-file contract, added to only. *`context.md`* gains `## Wiki pages`.
- [`.claude/agents/factory-spec.md`](../../../.claude/agents/factory-spec.md), [`factory-enrich.md`](../../../.claude/agents/factory-enrich.md), [`factory-builder.md`](../../../.claude/agents/factory-builder.md): they write, check and carry out the list. The builder's *Docs in the same commit* bullet already holds the README rule.
- [`.claude/skills/trial/prosecutors/evidence.md`](../../../.claude/skills/trial/prosecutors/evidence.md): the prosecutor that sits on every panel, holds the spec as the contract and files `correctness` charges. Its record folder is the pack in factory mode. The wiki check goes here.
- [`.claude/skills/trial/prosecutors/architecture.md`](../../../.claude/skills/trial/prosecutors/architecture.md): *Shipping rules* charges a missing `README.md` update as `quality`, which does not block. It must not charge the wiki rule a second time.
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md), step 7: a guilty `correctness` charge blocks at every tier. The job relies on this sentence and does not change the file.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches, so the tier is low. *Roster* puts Evidence on every panel.
- Job #442, branch `origin/factory/442-trial-check-repo-coding-rules`, pack `docs/factory/442-trial-check-repo-coding-rules/` on that branch: it adds a standards prosecutor and changes the trial's `SKILL.md`, `risk.md`, `judge.md` and `precedents.md`, the factory skill's steps 5 and 7 and *Status of one job*, `format.md`, `factory-builder.md` and `AGENTS.md`. [`design.md`](design.md#job-442-changes-the-same-files) says how the two diffs stay apart.
- [`.claude/skills/factory/trackers/github.md`](../../../.claude/skills/factory/trackers/github.md): *Create from free text* makes the issue at intake. This is why the backfill job needs no issue from this job.
- [`.claude/skills/writing-for-humans/SKILL.md`](../../../.claude/skills/writing-for-humans/SKILL.md) and [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): wiki pages are text for people. `AGENTS.md`, the skills, the prosecutors and the agent files are read by agents.
- [`GLOSSARY.md`](../../../GLOSSARY.md): product terms only. It has no wiki, factory or trial terms and does not change.

## Wiki pages

- `docs/wiki/README.md`: the new opening, `## Page format`, and the index lines for the feature pages and the six area pages
- `docs/wiki/product/stories/README.md`: says the pages are feature pages, and gains the row for 18
- `docs/wiki/product/stories/01-app-shell.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/02-onboarding.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/03-models.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/04-dictation.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/05-meeting-capture.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/06-mute-and-privacy.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/07-browser-extension.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/08-screenshots-and-video.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/09-transcript-and-speakers.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/10-ai-providers.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/11-folders.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/12-experimental.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/13-data-and-retention.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/14-release-and-updates.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/15-branding.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/16-summary-and-cleanup.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/17-chat.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- `docs/wiki/product/stories/18-settings-v2.md`: structure only, the not-filled marker under `## How it works today` and the old plan under `## Plan (history)`
- new page: `docs/wiki/factory/overview.md`: what the factory is for, its commands, tracker, config and models
- new page: `docs/wiki/factory/stages.md`: a job from intake to merge
- new page: `docs/wiki/factory/trial.md`: the review, the tiers, what blocks, the wiki check
- new page: `docs/wiki/factory/dashboard.md`: the board, the job list and the job sheet
- new page: `docs/wiki/factory/usage.md`: how a job's time, tokens and cost are recorded
- new page: `docs/wiki/factory/pack.md`: the job files and their format

## Glossary

| Word | Meaning |
|---|---|
| Wiki | `docs/wiki/`. The knowledge base of the app and of the dev tooling. |
| Feature page | A wiki page for one feature of the app. The 18 pages in `docs/wiki/product/stories/`, which were the story pages. |
| Area page | A wiki page for one area of the dev tooling. The six pages in `docs/wiki/factory/`. |
| Page format | The sections of a feature page and an area page, defined in `docs/wiki/README.md`, *Page format*. |
| How it works today | The first `##` of a page: what works today, then `### Requirements` and `### Decisions`. |
| Plan (history) | The last `##` of a feature page: the plan the page held before this job, kept unchanged. |
| Decision | One list item on a page: what was decided, why, why not the option turned down, and the link to where that is recorded. |
| Source | The file a statement on a page links to: a pack file, a PR, an ADR or an issue. |
| Not-filled marker | The fixed line a feature page holds under `## How it works today` until the backfill job fills it. |
| Backfill job | The next job, docs only, which fills the 18 feature pages from shipped work (Q10). |
| Index | The lists of pages in `docs/wiki/README.md`. |
| Wiki pages list | The `## Wiki pages` section of a job's `context.md`: the pages the job updates. |
| Gap | A page that lacks something a pack it links holds, or says something different from that pack. |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/` (ADR 0004). |
| Foreman | The session that runs `/factory` and talks to the user (ADR 0004). |
| Trial | The review run by `/trial`: witnesses testify, prosecutors file charges, a judge rules. |
| Evidence | The trial's prosecutor that runs checks and proves the spec's criteria. It sits on every panel. |
| Charge | A prosecutor's claim, in the schema of the trial skill's step 4. Its class decides whether a guilty charge blocks. |
| Blocking | A charge the job must fix before it merges. A guilty `correctness` charge blocks at every tier. |
| Head | The newest commit of the job branch. |
| The diff | `git diff $(git merge-base origin/main HEAD)..HEAD` in the job's worktree. |
