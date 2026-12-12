# Job files

The contract between the foreman and the factory agents. Past packs in `docs/factory/` are records: they keep the format they were written in and are never converted.

## Ids

A job's id is its issue's id: the GitHub issue number (`142`). The slug is the issue title in kebab case, at most 5 words.

| Thing | Name |
|---|---|
| Branch and worktree | `factory/<id>-<slug>` |
| Pack (committed) | `docs/factory/<id>-<slug>/` |
| Runtime state (local) | `factory/state/<id>/state.md` |
| Handoff (local) | `factory/state/<id>/handoff.md` |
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
| `spec-review.md` | factory-enrich | One `## Cycle <n>` per spec review cycle: [formats/spec-review.md](formats/spec-review.md) |
| `tests.md` | factory-test-writer, foreman | The AC→test table, the stubs and the freeze: [formats/tests.md](formats/tests.md) |
| `proof.md` | factory-prover, foreman | The probe of each assumption, with its command and output: [formats/proof.md](formats/proof.md) |
| `research/*.md` | research subagent, diagnosis subagent | One file per question researched; `diagnosis.md` for a diagnosis (factory skill, *Diagnosis*) |
| `prototype.md` | foreman | What the prototype answered, with screenshots in `exhibits/` |
| `build.md` | factory-builder | One `## Round <n>` per build round: [formats/build.md](formats/build.md) |
| `verify.md` | Evidence (`/trial`, phase zero), foreman | The acceptance matrix: [formats/verify.md](formats/verify.md) |
| `review-<n>.md` | foreman | The review record for build round `n`: [formats/review.md](formats/review.md) |
| `trial-<n>.md` | foreman (`/trial`, factory mode) | The trial record for review round `n`: [formats/review.md](formats/review.md) |
| `exhibits/*.png` | Evidence, prototype | Screenshots, `<route>-<state>-<theme>.png` |

Write the prose of every pack file with [`factory-write`](../factory-write/SKILL.md). The formats on this page and in [formats/](formats/) stay as written: the frontmatter, the headings, the tables' columns, `**Answer:**` and the superseded tag.

**Writing rules**, for every pack file:

- A file has one `#` heading or none. A file written in pieces (rounds, sections by different writers) uses `##` for each piece.
- A file that is mostly a table opens with a **lead** above the table: the counts, and the items that need the owner.
- Every file puts its answer first: the verdict before the testimony, the answer before the discussion, the newest round before the earlier ones.

## Runtime state: `factory/state/<id>/state.md`

Local and gitignored, because it changes often. Frontmatter only:

```yaml
id: 142
slug: dark-mode-for-the-pill
title: Dark mode for the pill
stage: build            # spec | enrich | proof | tests | build | review | pr | done | abandoned
waiting: null           # null, or why it waits on the user: questions | tests | spec-change | high-risk-start | verify | permission | approve | rounds-exhausted | apply
risk: medium            # low | medium | high, once known
round: 2                # build round
open_questions: 0
blocking_questions: 0   # open questions that are blocking; an open entry with no label counts
worktree: /abs/path/to/myna.factory-142-dark-mode-for-the-pill
branch: factory/142-dark-mode-for-the-pill
pr: https://github.com/<owner>/<repo>/pull/150   # once opened
models:                 # stage: model, effort, reason
  spec: { model: opus, reason: clear UI change }
  builder: { model: sonnet, effort: high, reason: small, well specified }
```


## Handoff: `factory/state/<id>/handoff.md`

Local and gitignored, never committed. Written by the foreman at every boundary of an active job (a `stage` change, or a stop on a `waiting` value), replacing the whole file; deleted when the job is `done` or `abandoned`. It holds only what the pack, `state.md` and the issue don't. Plain markdown, no frontmatter, these three sections in this order, a section with nothing to say holding the single word `None.`:

```markdown
## Decisions made in chat
## Preferences
## Work half done
```

Rules for writing and reading it: [SKILL.md](SKILL.md#handoff), *Handoff*.

## `main` health: `factory/state/main.md`

Written after each merge's check of `main` (factory step 7). Frontmatter: `broken: true | false`, `issue: <link>`, `checked: <time>`.
