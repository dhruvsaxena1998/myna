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
| `spec.md` | factory-spec, factory-enrich | The contract: *`spec.md`* below |
| `design.md` | factory-spec, checked by factory-enrich | How the builder carries out the spec: its outputs, rules, order of steps and scripts |
| `context.md` | factory-spec | ADRs, `GLOSSARY.md` terms and code areas the job relies on, each with a link and one line on why; then `## Glossary` |
| `questions.md` | foreman, factory-spec, factory-enrich | The questions and their answers: *`questions.md`* below |
| `spec-review.md` | factory-enrich | One `## Cycle <n>` per spec review cycle: *`spec-review.md`* below (from #521 on) |
| `tests.md` | factory-test-writer, foreman | The AC→test table, the stubs and the freeze: *`tests.md`* below (from #523 on) |
| `proof.md` | factory-prover, foreman | The probe of each assumption, with its command and output: *`proof.md`* below (from #522 on) |
| `research/*.md` | research subagent, diagnosis subagent | One file per question researched; `diagnosis.md` for a diagnosis (factory skill, *Diagnosis*) |
| `prototype.md` | foreman | What the prototype answered, with screenshots in `exhibits/` |
| `build.md` | factory-builder | One `## Round <n>` per build round: *Rounds* below |
| `verify.md` | Evidence (`/trial`, phase zero), foreman | The acceptance matrix: *`verify.md`* below |
| `review-<n>.md` | foreman | The review record for build round `n`: *`review-<n>.md`* below (from #524 on) |
| `trial-<n>.md` | foreman (`/trial`, factory mode) | The trial record for review round `n`: *`trial-<n>.md`* below |
| `exhibits/*.png` | Evidence, prototype | Screenshots, `<route>-<state>-<theme>.png` |
| `events.md` | everyone | Append-only, one line per milestone: *`events.md`* below |

Write the prose of every pack file with [`factory-write`](../factory-write/SKILL.md). The formats on this page stay as written: the frontmatter, the headings, the tables' columns, `**Answer:**`, the superseded tag and the `events.md` line.

**Writing rules**, for every pack file:

- A file has one `#` heading or none. A file written in pieces (rounds, sections by different writers) uses `##` for each piece.
- A file that is mostly a table opens with a **lead** above the table: the counts, and the items that need the owner.
- Every file puts its answer first: the verdict before the testimony, the answer before the discussion, the newest round before the earlier ones.

**Packs before #423.** The packs of jobs before #423 keep the format they were written in. They are not converted, and the dashboard does not read their old forms (a `## Behaviour` section, a plain `Answer:`, a verdict in prose, an event line without a stage): it shows those fields' empty states, and counts the event lines without a stage in the Timeline.

### `spec.md`

Frontmatter:

```yaml
id: 142
title: Dark mode for the pill
issue: https://github.com/<owner>/<repo>/issues/142
created: 2026-12-02
```

Then these `##` sections, in this order:

1. `## Summary`: at most five lines. What changes, what stays out, the risk tier, how many criteria and how they are checked.
2. `## Problem`: what is wrong or missing today, and for whom.
3. `## What changes`: what someone can observe once the job is done, with a link to `design.md` for how.
4. `## Must never happen`: the guarantees the trial checks first. Each one links to its criteria and to the questions behind it.
5. `## Acceptance criteria`: the tables below.
6. `## Out of scope`: what the job does not do, including what was asked about and deferred.
7. `## Risk`: the rows of `.claude/skills/factory-review/risk.md` the change touches, and the tier.
8. `## Assumptions` (from #521 on): each thing the job relies on that the pack doesn't prove. One list item each: `- A<n>: <the assumption>. settled: <file:line>` when the code proves it, or `- A<n>: <the assumption>. probe needed: <what a probe would run>`. `None.` when there are none.

The words the spec uses are defined in `context.md`'s `## Glossary`, and the spec links there instead of defining words inline.

**Acceptance criteria.** One table per group of criteria, each group under a `###` heading, with the columns `AC`, `Check` and `Criterion` in that order:

```markdown
### The pill

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | In dark mode the pill's background is `--pill-dark`. |
| AC2 | [screenshot] | The pill in dark mode, idle and recording. |
```

- *Check* is one of `[test]`, `[reading]`, `[screenshot]`, `[after apply]`: the proof Evidence looks for (`.claude/skills/trial/prosecutors/evidence.md`, *Verify*).
- Ids are `AC1`, `AC2`… across the whole spec, not per group.
- The criterion text is complete. Nothing is shortened to fit the table.
- From #521 on, a `[test]` criterion ends with `Proved by: <test file>, <test name>.`
- From #521 on, each *Must never happen* item lists its failure states, each with the criterion that covers it.

### `context.md`

The decisions, ADRs, terms and code the job relies on, then a `## Glossary` section: a table of the words the job uses and their meanings.

From #443 on, `context.md` has a `## Wiki pages` section above `## Glossary`: the wiki pages the job updates. One list item per page, in one of these two forms:

```markdown
- `docs/wiki/factory/trial.md`: the wiki check and which charges it files
- new page: `docs/wiki/factory/release.md`: how a release is cut
```

- The section has at least one entry.
- The builder updates these pages, the review's spec reviewer checks them (factory skill, step 5; before #524 the trial did, `.claude/skills/trial/prosecutors/evidence.md`, *Wiki*), and `/factory status <id>` checks them again later.
- A pack from before #443 has no `## Wiki pages`.

### `questions.md`

`## Open`, then `## Answered`. Each entry is `### Q<n>: <title>`, numbered after the highest `Q<n>` already in the file.

An answered entry's first paragraph is its answer, and who gave it:

```markdown
### Q3: Keep the old list view?

**Answer:** No. The new list replaces it. (user)

The reasoning, the options and the recommendation come after the answer.
```

- Who answered is `(user)` or `(enrich)`, at the end of the answer paragraph.
- From #521 on, `Q1` is `### Q1: The goal, in my words`: the foreman's restatement of the goal and the problem, as the owner corrected it.
- An answer the owner gave by taking the recommendation reads `**Answer:** <the recommended option>. Recommendation taken. (user)`.
- An open entry has no answer paragraph: the question, the options and the recommendation.
- When a later answer replaces an entry, the entry gets ` [superseded by Q<n>]` at the end of its heading, naming the entry that replaces it: `### Q1: Keep the old list view? [superseded by Q3]`. Its own text stays as it was.

**The blocking label.** From #455 on, an open entry has `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` as the first line under its heading. The reason is one line. A label the owner set ends with `(user)`: `**Blocking:** yes — moved by the owner (user)`.

The labelling rule, kept only here: a question is **blocking** when its answer changes scope, behaviour, stored data or risk, so that a build without the answer could build the wrong thing. A question is **non-blocking** when it is about wording, defaults or small UI details, the builder can take the recommended option, and a later change is cheap.

- An open entry with no `**Blocking:**` line counts as blocking.
- A non-blocking entry names one recommended option.
- Before #521, the builder took the recommended option of a non-blocking entry and added `**Taken for the build:** <the option taken>` under its `**Blocking:**` line. From #521 on, every entry is answered before the build, so new packs have no such line.
- Each of the two lines is a paragraph of its own, with an empty line after it, as `**Answer:**` is. Without the empty line, GitHub and the dashboard join the lines into one.

```markdown
### Q7: Call the button "Retry" or "Try again"?

**Blocking:** no — wording only, and a later change is one string.

- (a) "Retry".
- (b) "Try again".

Recommendation: (a), it fits the narrow pill.
```

A pack from before #455 has no `**Blocking:**` lines and no `### Defaults taken` entry.

### `spec-review.md`

From #521 on. One `## Cycle <n>` per spec review cycle, the newest first. Each cycle has these `###` entries, in this order:

- `### Goal, in my words`: the reviewer's restatement from `spec.md`, `design.md` and `context.md` alone (`.claude/skills/factory-understand/SKILL.md`), then each difference from `questions.md` `Q1`.
- `### Gaps`: one line per gap, `<the check, or the way it breaks>: <what is missing>. <fixed in Q<n> | asked in Q<n>>`, or `No gaps.`

### `proof.md`

From #522 on. A lead first: the number of probes and how many hold, are wrong or are unproven, and the entries that need the owner. Then one `## Run <n>` per proof run, the newest first, with one `### A<n>: <the assumption>` per assumption, its id as in `spec.md` *Assumptions*:

```markdown
### A2: SQLite can refuse at COMMIT after the file write

**Result:** holds

- Probe: a scratch test with a commit hook that returns an error.
- Command: `cargo test --manifest-path src-tauri/Cargo.toml probe_commit_refused`
- Output: `test probe_commit_refused ... ok` (the hook ran, COMMIT returned SQLITE_CONSTRAINT_COMMITHOOK)
```

- `**Result:**` is `holds`, `wrong` or `unproven`, as its own paragraph.
- A `wrong` entry says what is true instead and names the criteria and *Must never happen* items it touches. An `unproven` entry says why no probe decided it and what would.
- With nothing to probe, the file is the single line `Nothing to probe.`

### `tests.md`

From #523 on. Frontmatter:

```yaml
frozen: 3f2a9c1e…   # the commit the tests were frozen at; empty until the sign-off
signed: owner       # owner | reviewer; empty until the sign-off
```

Then a lead: the number of `[test]` criteria, how many tests are red and how many `already true`, and the rows that need the owner. Then `## Tests`, one table, one row per criterion, in AC order:

```markdown
| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `src-tauri/src/stt.rs`, `ac1_local_pick_never_uploads` | `keep` is a stub (`todo!()`) |
| AC2 | [screenshot] | – | – |
| AC3 | [test] | `tests/pill.node-test.mjs`, `AC3 pill shows the pick` | already true |
```

Then `## Stubs`: one line per stub, `<file>: <signature>`, or `None.`

### Rounds

`build.md` and `verify.md` hold every round under `## Round <n>`, round 1 included. The newest round comes first in the file: a new round goes above the earlier ones.

A build round has these `###` entries, in this order:

- `### What changed`: one line per file or group.
- `### Defaults taken` (from #455 to #521 only): one line per open question whose recommended option the builder took, or `None.` A round from #521 on has no such entry.
- `### Oath` (before #524 only): the answers to `.claude/skills/trial/oath.md`.
- `### Gate`: one line per check (pass or fail, duration), the last lines of each check's output, and the test counts before and after.
- `### Left running`: every process the builder left running, or `None.`

### `verify.md`

Frontmatter, rewritten for the newest round:

```yaml
proved: 5/6        # criteria proved as of the newest round / the spec's criteria
failing: [AC4]     # ids of the criteria whose result is fail as of the newest round; [] when none
```

- `proved` is `<n>/<m>`: the acceptance criteria proved as of the newest round over the spec's criteria. It is the same value as `state.md` `verify`, and never a count of table rows: a retrial's matrix may group or split criteria.
- `failing` lists the ids of the criteria whose result is fail as of the newest round, `[]` when none.

Then, before the first `##`, the lead: the line `<n>/<m> proved`, followed by the failing rows. Then the rounds (*Rounds*), each with its acceptance matrix and, below it, its manual checklists.

### `review-<n>.md`

From #524 on, one per build round. Frontmatter, once the verdict is known, in the shape of `trial-<n>.md`'s, so the dashboard reads both:

```yaml
tier: medium              # low | medium | high, from .claude/skills/factory-review/risk.md
blocking: [F2]            # ids of the blocking findings; [] when none
charges:                  # one entry per finding: id to ruling
  F1: follow-up
  F2: blocking
  F3: dropped
```

- A ruling is `blocking`, `spec-change`, `follow-up` or `dropped` (factory skill, step 5).

Then these `##` sections, in this order:

1. `## Verdict`: the tier, then the blocking finding ids or `No blocking findings`, then one line per blocking finding, and the link of the follow-up issue.
2. `## Frozen tests`: the output of `scripts/frozen-tests.mjs`, or why it was skipped.
3. `## Spec`, `## Standards`, `## Correctness`: each reviewer's report, its findings as `### F<n>: <claim>` with the lines `- axis:`, `- where:`, `- failure:`, `- source:`, and `- ruling:`. Ids are `F1`, `F2`… across the job, numbered after the highest id of the earlier rounds.
4. `## Manual checks`: one line per `[screenshot]` criterion, with the owner's sign-off or failure, or `None.`

### `trial-<n>.md`

Before #524. Frontmatter, once the verdict is known:

```yaml
tier: medium              # low | medium | high
blocking: [C2]            # ids of the blocking charges; [] when none
charges:                  # one entry per charge ruled: id to ruling
  C1: acquitted
  C2: guilty
  C3: unproven
```

- `tier` is one of `low`, `medium`, `high`.
- `blocking` lists the ids of the blocking charges, `[]` when none. The dashboard shows a trial with no `blocking` as in progress, or as `not recorded` when its first `##` is `## Verdict`.
- `charges` maps each charge ruled to its ruling, one of `guilty`, `unproven`, `acquitted`, `escalated` (the words of `.claude/skills/trial/judge.md`).
- When #409 moves trial rounds into `trial-<n>/rulings.md`, these three fields keep their names and shapes there.

The first `##` section is `## Verdict`. Its first paragraph gives the tier and the blocking charge ids, or `No blocking charges`, followed by one line per blocking charge. The testimony, charges, rebuttals and rulings come after it, each piece under its own `##`.

The last `##` section is `## Retro` (trials from #442 on). It holds `None.`, or one `### R<n>: <rule>` entry per rule proposal with the lines `- severity:`, `- paths:`, `- why:`, `- from: C<n>` (the charge it came from) and `- decision:`. `decision` is `pending`, `kept` or `dropped`; a kept rule whose id changed on `main` reads `kept as R<m>`. The dashboard shows it as one more folded section of the record.

### `events.md`

One line per milestone, appended, never edited:

```
2026-12-02 10:42 [build] builder: tests red (3 failing)
2026-12-02 10:51 [trial] foreman: C2 guilty (correctness)
```

Format: `YYYY-MM-DD HH:MM [<stage>] <actor>: <what happened>`, local time.

- `<stage>` is one of `spec`, `enrich`, `build`, `trial`, `pr`, `apply`: the job's `state.md` `stage` when the line is written, with `review` written as `trial`, and `apply` for the lines of an approved apply step. A line written once the job is `done` or `abandoned` carries the stage the job was in before it ended: `pr` for a merged job, the stage it was dropped in for an abandoned one.
- Actors: `foreman`, `spec`, `enrich`, `research`, `prover`, `test-writer`, `builder`, `review`, `gate`, `user`. Packs before #525 also have `router` and `trial`.
- A milestone is a stage change, a verdict, a gate result, a question asked or answered, a model chosen, a PR opened or merged. Not every tool call.
- The dashboard skips a line without a stage. It counts the skipped lines in the older form `YYYY-MM-DD HH:MM <actor>: <text>` and says how many in the Timeline and under *Latest*.

From #406 on, the Timeline chart of a job without `steps` places the lines without a stage by their actor. The raw event tables and *Latest* still skip them.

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

Local and gitignored, never committed, kept only in the main checkout. Written by the dashboard server's OTLP receiver ([SKILL.md](SKILL.md#usage), *Usage*): one line per OpenTelemetry log record Claude Code sent, `{"resource": [<resource attributes>], "record": <log record>}`, both exactly as received. Records with a missing or unsafe session id go to `_unknown.jsonl`. They include tool inputs, so nothing serves them; `/api/jobs/<id>/analytics` returns only numbers, ids, agent names and model names.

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
