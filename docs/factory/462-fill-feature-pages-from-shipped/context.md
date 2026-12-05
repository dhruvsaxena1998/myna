# Context

What this job relies on: the page format, the earlier job that set it up, the sources the pages draw on, and the code the "works today" lines are checked against.

## Decisions and earlier jobs

- [`docs/wiki/README.md`, *Page format*](../../wiki/README.md#page-format): the form every page must take, and the source rule this job extends with a commit (Q1).
- [Job #443, `questions.md`](../443-wiki-as-knowledge-base/questions.md): Q3 chose a backfill from shipped work; Q10 put it in its own job, this one.
- [Job #443, `design.md`, *The 18 feature pages*](../443-wiki-as-knowledge-base/design.md#the-18-feature-pages): how the pages were converted, and why *Plan (history)* is never edited.
- [Job #443, `design.md`, *The backfill job*](../443-wiki-as-knowledge-base/design.md#the-backfill-job): the request this job's issue came from.
- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): packs as the lasting record a page links to.
- [`docs/adr/0001-no-bundled-llm-phase-1.md`](../../adr/0001-no-bundled-llm-phase-1.md), [`0002-agents-as-ai-provider.md`](../../adr/0002-agents-as-ai-provider.md), [`0003-agents-under-seatbelt.md`](../../adr/0003-agents-under-seatbelt.md): app decisions that pages 10, 16 and 17 link as sources.
- [`.claude/skills/trial/prosecutors/evidence.md`, step 7 *Wiki*](../../../.claude/skills/trial/prosecutors/evidence.md): the check the trial runs on every page listed below.
- [`AGENTS.md`, *Shipping*](../../../AGENTS.md): a change updates its wiki page; this job brings the feature pages up to the code they describe.

## Sources the pages draw on

- [GitHub milestones](https://github.com/dhruvsaxena1998/myna/milestones?state=all): one per feature, plus related ones; the tracking lines link them (Q5).
- The commits on `main`: most app work, 433 commits, only 27 naming a PR (Q1).
- The merged PRs (128) and the issues of each milestone.
- [`docs/wiki/local-ai/`](../../wiki/local-ai/map.md) and [`docs/wiki/research/`](../../wiki/research/): the answered questions and research behind many app decisions (Q4).
- Each page's own *Plan (history)*: what was planned, and the reason for decisions that shipped as planned (Q4).

## Code

- `src-tauri/src/`: the Rust side of every feature; the "works today" lines are confirmed here (Q2). [`design.md`, *Sources*](design.md#sources) maps pages to files.
- `src/routes/` and `src/lib/`: the windows and Settings pages a user sees.
- `extension/`: the browser extension of page 07.
- `src-tauri/icons/`: the app and menubar icons of page 15.
- [`GLOSSARY.md`](../../../GLOSSARY.md): the words the pages link instead of defining.

## Wiki pages

- `docs/wiki/README.md`: *Page format* names a commit as a source
- `docs/wiki/product/stories/01-app-shell.md`: 01: App shell and menubar. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/02-onboarding.md`: 02: Onboarding to a working app. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/03-models.md`: 03: Model catalog and downloads. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/04-dictation.md`: 04: Dictation. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/05-meeting-capture.md`: 05: Meeting recording. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/06-mute-and-privacy.md`: 06: Mute state and private segments. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/07-browser-extension.md`: 07: Browser extension (Teams, then Meet). `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/08-screenshots-and-video.md`: 08: Screenshots and window video. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/09-transcript-and-speakers.md`: 09: Speakers and transcript. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/10-ai-providers.md`: 10: AI providers and models. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/11-folders.md`: 11: Folders. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/12-experimental.md`: 12: Experimental features. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/13-data-and-retention.md`: 13: Data and retention. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/14-release-and-updates.md`: 14: Release and auto-update. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/15-branding.md`: 15: Logo and menubar icon. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/16-summary-and-cleanup.md`: 16: Summary and transcript cleanup. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/17-chat.md`: 17: Chat. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist
- `docs/wiki/product/stories/18-settings-v2.md`: 18: Settings v2. `## How it works today` filled from shipped work in place of the not-filled marker, and the `Tracked in GitHub:` line links its milestones where they exist

## Glossary

| Word | Meaning |
|---|---|
| Feature page | A wiki page for one feature of the app: the 18 pages in `docs/wiki/product/stories/`. |
| Page format | The sections of a feature page, defined in `docs/wiki/README.md`, *Page format*. |
| How it works today | The first `##` of a page: what works today, then `### Requirements` and `### Decisions`. |
| Works today line | A list item directly under `## How it works today`: one thing a user can see or do on `main` today. |
| Requirement | An item under `### Requirements`: a thing the feature must do or must never do. |
| Decision | An item under `### Decisions`: what was decided, why, why not each option turned down, and its links. |
| Plan (history) | The last `##` of a feature page: the plan the page held before #443. Nobody edits it. |
| Not-filled marker | The line `Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.` that every page holds before this job. |
| Source | What a list item links: a pack file, a PR, an ADR, an issue or, from this job on, a commit. |
| Tracking line | The `Tracked in GitHub:` line in a page's lead. |
| Milestone | A GitHub milestone. Each feature has one; a related milestone holds later work on the same feature. |
| Related milestone | A milestone whose issues change what a user sees or does in a feature, other than the feature's own. |
| Shipped | On `origin/main` today. |
| Merge base | `git merge-base origin/main HEAD` in the job's worktree: the `main` the pages are compared with. |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/` (ADR 0004). |
| Evidence | The trial's prosecutor that proves the spec's criteria and runs the wiki check. |
