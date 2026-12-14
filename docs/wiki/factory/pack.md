# Factory pack and job files

Each factory job keeps a committed pack and a few local files. This page says what they are and the rules for their format. The formats themselves are in [`format.md`](../../../.claude/skills/factory/format.md) and its [`formats/`](../../../.claude/skills/factory/formats/) folder.

## How it works today

- A job's pack is `docs/factory/<id>-<slug>/`, committed on the job branch and pushed after every step. It merges with the PR. ([ADR 0004](../../adr/0004-software-factory.md), [format.md, *Pack*](../../../.claude/skills/factory/format.md))
- The pack holds `spec.md`, `design.md`, `context.md`, `questions.md`, `spec-review.md`, `proof.md`, `tests.md`, `build.md` and one `review-<n>.md` per build round, and research, prototype and exhibits when the job has them. ([format.md, *Pack*](../../../.claude/skills/factory/format.md))
- Every pack file puts its answer first: the verdict, the answer or the newest round before the rest. ([format.md, *Pack*](../../../.claude/skills/factory/format.md), [#423 spec](../../factory/423-pack-format-answer-first-files/spec.md))
- Past packs are records: they keep the format they were written in and are never converted. ([format.md](../../../.claude/skills/factory/format.md))
- `context.md` has a `## Wiki pages` list of the wiki pages the job updates. The builder updates them and the review's spec reviewer checks them. ([formats/spec.md](../../../.claude/skills/factory/formats/spec.md), [#443 Q8](../../factory/443-wiki-as-knowledge-base/questions.md))
- Every open question in `questions.md` has a `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` line. An open question with no label counts as blocking. ([formats/questions.md](../../../.claude/skills/factory/formats/questions.md), [#455 Q1, Q4](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- `questions.md` `Q1` is the goal, as the owner corrected the foreman's restatement. `spec.md` has an `## Assumptions` section, and each `[test]` criterion names the test that will prove it. `spec-review.md` holds one section per spec review cycle. ([format.md](../../../.claude/skills/factory/format.md), [#521](https://github.com/dhruvsaxena1998/myna/issues/521))
- `proof.md` holds one entry per assumption the prover probed: the result (`holds`, `wrong` or `unproven`), the command and the output that decides it. ([formats/proof.md](../../../.claude/skills/factory/formats/proof.md), [#522](https://github.com/dhruvsaxena1998/myna/issues/522))
- `tests.md` holds the AC→test table, why each test is red, the stubs, and the commit the tests were frozen at with who signed them off. ([formats/tests.md](../../../.claude/skills/factory/formats/tests.md), [#523](https://github.com/dhruvsaxena1998/myna/issues/523))
- `review-<n>.md` is the review record of build round `n`: the verdict, the frozen-test check, each reviewer's findings with its ruling, and the manual checks. ([formats/review.md](../../../.claude/skills/factory/formats/review.md), [#524](https://github.com/dhruvsaxena1998/myna/issues/524))
- `ledger.md` holds the job's numbers, made in step 7 by `pnpm factory:ledger <id>`, with the head commit it was computed from. A ledger is stale when the branch moved past it: its `head` is not the parent of the commit that last changed `ledger.md`, or a later commit changes another file. ([formats/ledger.md](../../../.claude/skills/factory/formats/ledger.md), [#547 Q48, Q50](../../factory/547-slice-2-the-ledger/questions.md))
- The job's runtime state is `factory/state/<id>/state.md` in the main checkout: stage, `waiting`, risk, round, question counts, worktree, branch, PR and models. It is gitignored and never copied into a worktree. ([format.md, *Runtime state*](../../../.claude/skills/factory/format.md), [#424 Q1](../../factory/424-make-scratch-a-per-worktree/questions.md))
- The factory state folder also holds `main.md`. ([format.md, *Ids*](../../../.claude/skills/factory/format.md))
- Each job has a job log, `factory/state/<id>/log.jsonl`: one JSON line per claim, end of the foreman's turn, message and subagent start or stop, with token counts per model. `factory/state/<id>/session` names the one Claude Code session that holds the job. ([format.md, *Job log*](../../../.claude/skills/factory/format.md), [#545](https://github.com/dhruvsaxena1998/myna/issues/545))
- `factory/state/sessions/<hash>/` holds a session's claim and what its `stop` lines counted. `factory/state/agents/` holds, per subagent, the job it started under and what its `agent-stop` lines counted. ([format.md, *Ids*](../../../.claude/skills/factory/format.md), [#545 Q47](../../factory/545-factory-record-each-jobs-numbers/questions.md))
- `factory/state/prices.md` holds the day's Anthropic prices from models.dev with the date they were fetched, and each job's `state.md` has a `prices` field: the table its intake pinned, or `none`. ([format.md, *Runtime state*](../../../.claude/skills/factory/format.md), [config.md, *Prices*](../../../.claude/factory/config.md))
- `.scratch/` is tmp in each checkout. Nothing that must last goes there. ([AGENTS.md, *Worktrees*](../../../AGENTS.md), [#424 spec](../../factory/424-make-scratch-a-per-worktree/spec.md))

### Requirements

- Pack prose follows `factory-write`, and the formats keep their exact form. ([format.md, *Pack*](../../../.claude/skills/factory/format.md), [#383 Q6](../../factory/383-add-a-writing-for-humans/questions.md))
- `state.md` is never committed. ([format.md, *Runtime state*](../../../.claude/skills/factory/format.md))
- A `## Wiki pages` list has at least one entry. ([formats/spec.md](../../../.claude/skills/factory/formats/spec.md))
- The job log holds no text of a message, a reply or a tool: only numbers, times, model names, subagent types and hashes. Its fields are only added, never renamed or given a new meaning. ([format.md, *Job log*](../../../.claude/skills/factory/format.md), [#545 Q3, Q7](../../factory/545-factory-record-each-jobs-numbers/questions.md))
- The ledger holds numbers only. A number from missing events is marked partial, and its keys are only added. ([formats/ledger.md](../../../.claude/skills/factory/formats/ledger.md), [#547 Q2, Q11, Q13](../../factory/547-slice-2-the-ledger/questions.md))

### Decisions

- **The pack is committed with the job.** Why: `main` keeps the history of how each factory feature was decided. ([ADR 0004](../../adr/0004-software-factory.md))
- **Every pack file is answer-first.** Why: the owner reads the result first and the reasoning only when needed. ([#423 spec](../../factory/423-pack-format-answer-first-files/spec.md))
- **Old packs are not converted.** Why: they stay readable on GitHub. ([#423 Q3](../../factory/423-pack-format-answer-first-files/questions.md))
- **No `events.md`.** Why: it fed only the dashboard's Timeline. The pack's other files already record each stage, and git records when. ([overview](overview.md))
- **The ledger's stage times come from a `Factory-Stage` trailer on each step commit.** Why: git keeps them when the job log is lost, and a rebase keeps each commit's author date and trailer. Why not from the log: a log can start late or lose lines. ([#547 Q8](../../factory/547-slice-2-the-ledger/questions.md))
- **Local state lives in `factory/state/`, a visible folder.** Why: it reads as kept data. Why not `.scratch/factory/`: `.scratch/` is tmp. ([#424 Q1](../../factory/424-make-scratch-a-per-worktree/questions.md))
- **The label is a line under the heading.** Why: it keeps the heading clean. Why not a `[blocking]` tag in the heading: it mixes with `[superseded by Q<n>]`. ([#455 Q4](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **The spec names the wiki pages a job updates.** Why: the review gets a fixed list to check. Why not let the builder pick the pages from the diff: then the review has nothing to check against. ([#443 Q8](../../factory/443-wiki-as-knowledge-base/questions.md))
