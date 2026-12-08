# Myna wiki

The wiki is the knowledge base of the app and of the dev tooling (the factory). A page says how its subject works today, its requirements and its decisions. For the details, it links to the factory packs in [`docs/factory/`](../factory/), the PRs, the ADRs in [`docs/adr/`](../adr/) and [`GLOSSARY.md`](../../GLOSSARY.md). Every change updates its page in the same commit (`AGENTS.md`, *Shipping*).

**GitHub holds the status**, not this wiki: each feature is a [milestone](https://github.com/dhruvsaxena1998/myna/milestones), its spec or map is the milestone's parent issue, and each ticket is an [issue](https://github.com/dhruvsaxena1998/myna/issues). A page that had a `Status:` line links its milestone or issue in its place.

## Page format

There are two kinds of page. A feature page is one feature of the app, in `product/stories/`. An area page is one area of the dev tooling, in `factory/`. Both have this form:

```markdown
# <title>

<lead: one or two lines on what this is. A feature page keeps its tracking lines here.>

## How it works today

- <one thing that works today, in one line>. ([source](<link>))

### Requirements

- <one thing it must do or must never do, in one line>. ([source](<link>))

### Decisions

- **<the decision>.** Why: <one sentence>. Why not <the option turned down>: <one sentence>. ([source](<link>))

## Plan (history)
```

- `## How it works today` is the first `##`. It holds, in this order, the list items that each state one thing that works today, then `### Requirements`, then `### Decisions`.
- A feature page ends with `## Plan (history)`: the plan the page had before it became a feature page. Nobody updates it. An area page has no `## Plan (history)`.
- Every list item under `## How it works today`, `### Requirements` and `### Decisions` ends with at least one link to its source: a pack file (`docs/factory/<id>-<slug>/spec.md`, `questions.md`), a PR, an ADR, an issue or a commit.
- A page states each thing in one line. The full reasons stay in the source: don't copy or reword its text.
- A word that `GLOSSARY.md` defines is linked there, not defined on the page.
- A decision is one list item: the decision in bold, then `Why:` and one sentence, then `Why not <option>:` and one sentence for each option that was turned down, then the links to its sources. A decision with no other option has no `Why not`.
- A `### Requirements` or `### Decisions` with no entry holds `None yet.`
- The not-filled marker is exactly this line: `Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.` A feature page holds it directly under `## How it works today` until the backfill job fills the page. A job that updates a page that still has the marker adds its entries, and the `###` headings they need, below the marker, and leaves the marker in place.
- A new page is added to the index on this page, in the list of its folder.
- The format holds for feature pages and area pages only. An index (a `README.md`) and the notes that pages link to (`local-ai/`, `research/`, `product/spec.md`, `factory/design.md`, `factory/393-factory-analytics-tooling.md`) are not held to it.

## Product

- [product/spec.md](product/spec.md): the phase 1 spec.
- [product/stories/](product/stories/README.md): the feature pages, one per feature, 01 to 18.
- [product/prototype/](product/prototype/): the clickable prototype of the app.

## Local AI

- [local-ai/map.md](local-ai/map.md): local and cloud AI for summaries and chat, and the decisions it led to.
- [local-ai/issues/](local-ai/issues/): its answered questions, one page each.
- [local-ai/research/](local-ai/research/): the research behind those answers.
- [local-ai/live/](local-ai/live/): harnesses and notes from live runs.

## Factory

- [factory/overview.md](factory/overview.md): what the factory is for, its commands, the tracker, the config and the models per stage.
- [factory/stages.md](factory/stages.md): a job from intake to merge, receipts, the handoff, notifications, round limits and job scripts.
- [factory/trial.md](factory/trial.md): the review, its tiers and panel, the acceptance matrix, which charges block, and the wiki check.
- [factory/dashboard.md](factory/dashboard.md): the job list, the job sheet and what the board may write.
- [factory/usage.md](factory/usage.md): how a job's time, tokens and cost are recorded, and what the analytics endpoint returns.
- [factory/pack.md](factory/pack.md): the job files, the answer-first format, the `## Wiki pages` list, `state.md` and `events.md`.
- [factory/design.md](factory/design.md): the design agreed on the first day (2026-12-02), kept as history. [ADR 0004](../adr/0004-software-factory.md) holds what lasted.
- [factory/393-factory-analytics-tooling.md](factory/393-factory-analytics-tooling.md): which tool measures time, tokens, cost and agents per step (#393).

## Testing

- [testing/coverage.md](testing/coverage.md): line coverage of the Rust, UI and unit tests, the least covered modules that matter most, and how to measure again (#440).

## Research

- [research/hex/](research/hex/): how Hex (and Granola) do speed, accuracy, audio, output and call detection.
- [research/hex-ideas.md](research/hex-ideas.md): ideas taken from Hex.
- [research/hinglish-stt.md](research/hinglish-stt.md) and [research/hinglish-stt-models.md](research/hinglish-stt-models.md): speech-to-text for Hindi-English.
- [research/auto-update/](research/auto-update/02-updater-facts.md): updater and signing facts.
- [research/cost-vs-wispr-granola/](research/cost-vs-wispr-granola/research.md): what Myna costs a user with Scribe, next to Wispr Flow and Granola, with an interactive report.
- [research/glass-ui/](research/glass-ui/research.md): a glass look for Myna.
- [research/learn-from-dictations/](research/learn-from-dictations/01-read-back-across-apps.md): read-back across apps.
- [research/light-ui/](research/light-ui/report.html): why Granola and Wispr Flow feel light: a report to read in the browser, the [research notes](research/light-ui/research.md) and an [audit](research/light-ui/myna-audit.md) of why Myna feels heavy.
- [research/meeting-settings-ux/](research/meeting-settings-ux/research.md): how comparable apps lay out meeting settings, and an inventory of Myna's page.
- [research/rules-cleanup/](research/rules-cleanup/): model biasing, Apple speech and spoken numbers.
- [research/stt-catalog/](research/stt-catalog/01-stt-model-candidates.md): public speech-to-text models Myna could offer.
