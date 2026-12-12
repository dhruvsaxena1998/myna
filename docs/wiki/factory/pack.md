# Factory pack and job files

Each factory job keeps a committed pack and a few local files. This page says what they are and the rules for their format. The formats themselves are in [`format.md`](../../../.claude/skills/factory/format.md).

## How it works today

- A job's pack is `docs/factory/<id>-<slug>/`, committed on the job branch and pushed after every step. It merges with the PR. ([ADR 0004](../../adr/0004-software-factory.md), [format.md, *Pack*](../../../.claude/skills/factory/format.md))
- The pack holds `spec.md`, `design.md`, `context.md`, `questions.md`, `build.md`, `verify.md`, the trial records, `events.md`, and research, prototype and exhibits when the job has them. ([format.md, *Pack*](../../../.claude/skills/factory/format.md))
- Every pack file puts its answer first: the verdict, the answer or the newest round before the rest. ([format.md, *Pack*](../../../.claude/skills/factory/format.md), [#423 spec](../../factory/423-pack-format-answer-first-files/spec.md))
- A field, section or line format of `format.md` is only ever added, never renamed, removed or given a new meaning. ([format.md](../../../.claude/skills/factory/format.md), [#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- Packs from before #423 keep the format they were written in. ([format.md, *Pack*](../../../.claude/skills/factory/format.md), [#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- From #443 on, `context.md` has a `## Wiki pages` list of the wiki pages the job updates. The builder updates them, the trial checks them, and `/factory status <id>` checks them again. ([format.md, *`context.md`*](../../../.claude/skills/factory/formats/spec.md), [#443 Q8](../../factory/443-wiki-as-knowledge-base/questions.md))
- From #455 on, every open question in `questions.md` has a `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` line. An open question with no label counts as blocking. ([format.md, *`questions.md`*](../../../.claude/skills/factory/formats/questions.md), [#455 Q1, Q4](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- `questions.md` `Q1` is the goal, as the owner corrected the foreman's restatement. `spec.md` has an `## Assumptions` section, and each `[test]` criterion names the test that will prove it. `spec-review.md` holds one section per spec review cycle. ([format.md](../../../.claude/skills/factory/format.md), [#521](https://github.com/dhruvsaxena1998/myna/issues/521))
- `proof.md` holds one entry per assumption the prover probed: the result (`holds`, `wrong` or `unproven`), the command and the output that decides it. ([format.md, *`proof.md`*](../../../.claude/skills/factory/formats/proof.md), [#522](https://github.com/dhruvsaxena1998/myna/issues/522))
- `tests.md` holds the AC→test table, why each test is red, the stubs, and the commit the tests were frozen at with who signed them off. ([format.md, *`tests.md`*](../../../.claude/skills/factory/formats/tests.md), [#523](https://github.com/dhruvsaxena1998/myna/issues/523))
- `review-<n>.md` is the review record of build round `n`: the verdict, the frozen-test check, each reviewer's findings with its ruling, and the manual checks. Its frontmatter has the shape of `trial-<n>.md`'s. ([format.md, *`review-<n>.md`*](../../../.claude/skills/factory/formats/review.md), [#524](https://github.com/dhruvsaxena1998/myna/issues/524))
- Build rounds from #455 to #521 have a `### Defaults taken` entry, and their open questions a `**Taken for the build:**` line. Later packs have neither: every question is answered before the build. ([format.md, *Rounds*](../../../.claude/skills/factory/formats/build.md), [#521](https://github.com/dhruvsaxena1998/myna/issues/521))
- `state.md` has `blocking_questions` next to `open_questions`. ([format.md, *Runtime state*](../../../.claude/skills/factory/format.md), [#455 Q4](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- `events.md` gets one line per milestone, `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>`, appended and never edited. ([format.md, *`events.md`*](../../../.claude/skills/factory/formats/events.md), [#423 Q4](../../factory/423-pack-format-answer-first-files/questions.md))
- The job's runtime state is `factory/state/<id>/state.md` in the main checkout. It is gitignored and never copied into a worktree. ([format.md, *Runtime state*](../../../.claude/skills/factory/format.md), [#424 Q1](../../factory/424-make-scratch-a-per-worktree/questions.md))
- The factory state folder also holds each active job's handoff, the usage records and `main.md`. ([format.md, *Ids*](../../../.claude/skills/factory/format.md))
- `.scratch/` is tmp in each checkout. Nothing that must last goes there. ([AGENTS.md, *Worktrees*](../../../AGENTS.md), [#424 spec](../../factory/424-make-scratch-a-per-worktree/spec.md))

### Requirements

- Pack prose follows `factory-write`, and the formats of `format.md` keep their exact form. ([format.md, *Pack*](../../../.claude/skills/factory/format.md), [#383 Q6](../../factory/383-add-a-writing-for-humans/questions.md))
- The handoff and `state.md` are never committed. ([format.md, *Handoff*](../../../.claude/skills/factory/format.md))
- A `## Wiki pages` list has at least one entry. ([format.md, *`context.md`*](../../../.claude/skills/factory/formats/spec.md))

### Decisions

- **The pack is committed with the job.** Why: `main` keeps the history of how each factory feature was decided. ([ADR 0004](../../adr/0004-software-factory.md))
- **Every pack file is answer-first.** Why: the dashboard guessed each file's result from prose, and some guesses were wrong. Why not keep the old format: the owner reads the board to decide on a merge, so a wrong guess is a wrong signal. ([#423 spec](../../factory/423-pack-format-answer-first-files/spec.md))
- **Old packs are not converted.** Why: they stay readable on GitHub. ([#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- **An event line of a finished job carries the stage the job was in before it ended.** Why: it keeps the six stage words, which #406 will draw as lanes. Why not add `done` and `abandoned` as stage words: that breaks the set of six. ([#423 Q4](../../factory/423-pack-format-answer-first-files/questions.md))
- **Local state lives in `factory/state/`, a visible folder.** Why: it reads as kept data. Why not `.scratch/factory/`: `.scratch/` is now tmp. ([#424 Q1](../../factory/424-make-scratch-a-per-worktree/questions.md))
- **A job's `state.md` and usage records stay after it ends.** Why: the board's *Done* list and past analytics read them. ([#424 Q8](../../factory/424-make-scratch-a-per-worktree/questions.md))
- **A defaulted question stays open.** Why: an answer the owner never gave is not an answer. Why not move it to `## Answered` with a `(default)` marker: the owner turned it down. ([#455 Q5](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **The label is a line under the heading.** Why: it keeps the heading clean. Why not a `[blocking]` tag in the heading: it mixes with `[superseded by Q<n>]`. ([#455 Q4](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **The spec names the wiki pages a job updates.** Why: the trial gets a fixed list to check. Why not let the builder pick the pages from the diff: then the trial has nothing to check against. ([#443 Q8](../../factory/443-wiki-as-knowledge-base/questions.md))
