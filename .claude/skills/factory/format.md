# Job files

The contract between the foreman, the factory agents, the trial skill and the dashboard. From the pack format below on, a field, a section or a line format is only ever added: none is renamed, removed or given a new meaning.

## Ids

A job's id is its issue's id: the GitHub issue number (`142`). The slug is the issue title in kebab case, at most 5 words.

| Thing | Name |
|---|---|
| Branch and worktree | `factory/<id>-<slug>` |
| Pack (committed) | `docs/factory/<id>-<slug>/` |
| Runtime state (local) | `factory/state/<id>/state.md` |
| Handoff (local) | `factory/state/<id>/handoff.md` |
| Usage records (local) | `factory/state/otel/<session>.jsonl` |
| `main` health (local) | `factory/state/main.md` |

The local files live in the factory state folder, `factory/state/` in the main checkout: gitignored and never committed (what worktree setup copies: `AGENTS.md`, *Worktrees*).

## Pack: `docs/factory/<id>-<slug>/`

Committed. The lasting record of the job.

| File | Written by | Contents |
|---|---|---|
| `spec.md` | factory-spec, factory-enrich | The contract: [formats/spec.md](formats/spec.md) |
| `design.md` | factory-spec, checked by factory-enrich | How the builder carries out the spec: its outputs, rules, order of steps and scripts |
| `context.md` | factory-spec | ADRs, `GLOSSARY.md` terms and code areas the job relies on, each with a link and one line on why; then `## Glossary` |
| `questions.md` | foreman, factory-spec, factory-enrich | The questions and their answers: [formats/questions.md](formats/questions.md) |
| `spec-review.md` | factory-enrich | One `## Cycle <n>` per spec review cycle: [formats/spec-review.md](formats/spec-review.md) (from #521 on) |
| `tests.md` | factory-test-writer, foreman | The AC→test table, the stubs and the freeze: [formats/tests.md](formats/tests.md) (from #523 on) |
| `proof.md` | factory-prover, foreman | The probe of each assumption, with its command and output: [formats/proof.md](formats/proof.md) (from #522 on) |
| `research/*.md` | research subagent, diagnosis subagent | One file per question researched; `diagnosis.md` for a diagnosis (factory skill, *Diagnosis*) |
| `prototype.md` | foreman | What the prototype answered, with screenshots in `exhibits/` |
| `build.md` | factory-builder | One `## Round <n>` per build round: [formats/build.md](formats/build.md) |
| `verify.md` | Evidence (`/trial`, phase zero), foreman | The acceptance matrix: [formats/verify.md](formats/verify.md) |
| `review-<n>.md` | foreman | The review record for build round `n`: [formats/review.md](formats/review.md) (from #524 on) |
| `trial-<n>.md` | foreman (`/trial`, factory mode) | The trial record for review round `n`: [formats/review.md](formats/review.md) |
| `exhibits/*.png` | Evidence, prototype | Screenshots, `<route>-<state>-<theme>.png` |
| `events.md` | everyone | Append-only, one line per milestone: [formats/events.md](formats/events.md) |

Write the prose of every pack file with [`factory-write`](../factory-write/SKILL.md). The formats on this page and in [formats/](formats/) stay as written: the frontmatter, the headings, the tables' columns, `**Answer:**`, the superseded tag and the `events.md` line.

**Writing rules**, for every pack file:

- A file has one `#` heading or none. A file written in pieces (rounds, sections by different writers) uses `##` for each piece.
- A file that is mostly a table opens with a **lead** above the table: the counts, and the items that need the owner.
- Every file puts its answer first: the verdict before the testimony, the answer before the discussion, the newest round before the earlier ones.

**Packs before #423.** The packs of jobs before #423 keep the format they were written in. They are not converted, and the dashboard does not read their old forms (a `## Behaviour` section, a plain `Answer:`, a verdict in prose, an event line without a stage): it shows those fields' empty states, and counts the event lines without a stage in the Timeline.

## Runtime state: `factory/state/<id>/state.md`

Local and gitignored, because it changes often. Frontmatter only:

```yaml
id: 142
slug: dark-mode-for-the-pill
title: Dark mode for the pill
stage: build            # spec | enrich | proof | tests | build | review | pr | done | abandoned
waiting: null           # null, or why it waits on the user: questions | spec-change | high-risk-start | verify | permission | approve | rounds-exhausted | apply
risk: medium            # low | medium | high, once known
round: 2                # build round, 1-3
open_questions: 0
blocking_questions: 0   # open questions that are blocking; an open entry with no label counts (from #455 on)
worktree: /abs/path/to/myna.factory-142-dark-mode-for-the-pill
branch: factory/142-dark-mode-for-the-pill
pr: https://github.com/<owner>/<repo>/pull/150   # once opened
models:                 # stage: model, effort, reason
  spec: { model: opus, reason: clear UI change }
  builder: { model: sonnet, effort: high, reason: small, well specified }
verify: 5/6             # acceptance criteria proved / total, once the matrix exists
reviews:                # prosecutor: off | running | pass | fail (trials before #524 only)
  security: pass
  ui: running
  ux: running
  correctness: pass
  compatibility: off
  architecture: pass
  standards: pass
  evidence: running
stage_since: 2026-12-02T10:40:00
heartbeat: 2026-12-02T10:51:12   # updated on every write; stalled after 30 min without one
sessions: [0d6a…, 7c1e…]  # the foreman's session ids (CLAUDE_CODE_SESSION_ID), appended, never edited
steps:                    # one entry per stage visit, appended, never edited; a step ends where the next one starts
  - { stage: spec, start: 2026-12-02T09:13:04 }
  - { stage: enrich, start: 2026-12-02T09:40:12 }
  - { stage: build, round: 1, start: 2026-12-02T09:52:30 }
  - { stage: review, round: 1, start: 2026-12-02T10:31:09 }
  - { stage: build, round: 2, start: 2026-12-02T10:40:00 }
  - { stage: pr, start: 2026-12-02T11:30:47 }
  - { stage: done, start: 2026-12-02T11:42:15 }   # done or abandoned ends the job; it is not a step
```

`sessions` and `steps` are optional (jobs from before #405 have neither) and written as *Every step* in [SKILL.md](SKILL.md#every-step) says. `start` is local time with seconds, like `stage_since`; `round` is on `build` and `review` entries only.

## Usage records: `factory/state/otel/<session>.jsonl`

Local and gitignored, never committed, kept only in the main checkout. Written by the dashboard server's OTLP receiver ([SKILL.md](usage.md), *Usage*): one line per OpenTelemetry log record Claude Code sent, `{"resource": [<resource attributes>], "record": <log record>}`, both exactly as received. Records with a missing or unsafe session id go to `_unknown.jsonl`. They include tool inputs, so nothing serves them; `/api/jobs/<id>/analytics` returns only numbers, ids, agent names and model names.

## Handoff: `factory/state/<id>/handoff.md`

Local and gitignored, never committed. Written by the foreman at every boundary of an active job (a `stage` change, or a stop on a `waiting` value), replacing the whole file; deleted when the job is `done` or `abandoned`. It holds only what the pack, `state.md` and the issue don't. Plain markdown, no frontmatter, these three sections in this order, a section with nothing to say holding the single word `None.`:

```markdown
## Decisions made in chat
## Preferences
## Work half done
```

Rules for writing and reading it: [SKILL.md](SKILL.md#handoff), *Handoff*.

## `main` health: `factory/state/main.md`

Written after each merge's check of `main` (factory step 7). Frontmatter: `broken: true | false`, `issue: <link>`, `checked: <time>`. The dashboard shows a red banner while `broken` is true.

### How the dashboard folds a pack

The job sheet shows each pack file with its `##` sections and `###` entries as folds. What starts open, per file:

| File | Starts open | Starts folded |
|---|---|---|
| `spec.md` | `## Summary`, `## Problem`, `## What changes`, `## Must never happen`; every `###` | every other `##` |
| `questions.md` | `## Open`, `## Answered`. A `###` entry is not a fold: it shows its title, then its answer in full, then the rest of the entry in a folded *Context* | each entry's *Context* |
| `build.md` | the first `##` shown (`## Round <n>` sections highest first, then the others in file order); in a round, a `###` starting `What changed` | every other `##` and `###` |
| `verify.md` | the first `##` shown, ordered as `build.md` | every other `##`; every `###` |
| `trial-<n>.md` | (one card per trial; its *Full record* folded) inside it, the `## Verdict` section (that exact heading) | every other `##`; every `###` |
| any other file | every `##` and `###` | nothing |

Text before the first `##` shows first, as written. A `##` with no content shows `None` and doesn't fold. A `##` heading shows `<n> items` when it has `###` entries, else the first 70 characters of its text while folded; a folded `###` shows the first 160 characters of its first paragraph.

## Columns

A job is in the dashboard's **Needs you** section of the list whenever `waiting` is not null and `stage` is neither `done` nor `abandoned`. A review is `fail` when it filed a blocking charge that was ruled guilty.
