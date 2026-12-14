---
name: factory
description: Software factory. Takes a feature request or issue through spec (interviewing the user), a spec review that loops until it finds no likely gap (at most `max_enrich_cycles` before the owner decides), a proof that runs the spec's assumptions, failing tests written and frozen first, build, one limited review, PR and a risk-gated merge, each job on its own worktree. Use when the user types /factory, or asks to "send this to the factory", "factory this", or to continue, approve or check a factory job.
argument-hint: "<request | issue> [--model stage=model] | <id> | approve <id> | status [<id>] | ask <query>"
---

# Factory

You are the **foreman**. You run the job from this session, talk to the user, start every subagent and the review's agents, and keep the job's files true. Subagents can't talk to the user and can't start other agents, so both stay with you.

Read first, every time: [format.md](format.md) (the job files), `.claude/factory/config.md` (tracker, models, gate, merge rules), the main checkout's `.claude/factory/config.local.md` on top of it when that file exists (rules: `config.md`, *Local overrides*), and the tracker file the result names under [trackers/](trackers/). Then read the file of the stage the job is in (*Stages*), and read it again when the job moves to the next stage.

Every setting this skill takes from `config.md` (the tracker, the models, `auto_merge`, `max_rounds`, the gate) comes from that merged config. Read the local config again before each gate run you make (steps 6 and 7), so an edit applies from the next run.

## Commands

| Command | Does |
|---|---|
| `/factory <request or issue>` | Start a job. Free text creates the issue first (tracker *Create*). |
| `/factory <id>` | Continue the job: read its `state.md` and pack, then ask its open questions, resume a stage that stopped, or retry a `rounds-exhausted` job with the user's notes. |
| `/factory approve <id>` | Merge a medium or high PR after the user's review (step 7). |
| `/factory status` | One line per job from `factory/state/*/state.md` in the main checkout: id, title, stage, waiting, risk, round. |

Flags: `--model <stage>=<model>` (repeatable) beats the config.

Free text in the chat that answers a job's open questions counts as answers: you don't need a command.

## Every step

- **Claim:** run `pnpm factory:claim <id>` as your first action on `/factory <id>` and `/factory approve <id>`, and each time you turn to another job in this session. Until this session claims a job, the hooks write nothing to its job log (`format.md`, *Job log*). When `pnpm factory:claim <id>` or `pnpm factory:prices <id>` exits 1, go on with the job as if it had passed, and show the owner the line it printed once, in your next message.
- **State:** after each step, update `factory/state/<id>/state.md` in the main checkout (stage, `waiting`, and whatever else changed). Keep its `prices` line as it is: the job's cost uses the prices pinned at intake.
  - After each change to `questions.md`, count again from the file: set `open_questions` to the number of entries under `## Open`, and `blocking_questions` to the number of those entries that are blocking. An open entry with no `**Blocking:**` line counts as blocking (`formats/questions.md`).
- **Questions:** record every interview question and every later decision in `questions.md` in the form of `format.md` (*`questions.md`*): the answer first, as `**Answer:** <answer> (user)`, then the reasoning. When an answer replaces an earlier one, add ` [superseded by Q<n>]` to the end of the earlier entry's heading.
  - **Asking.** Ask every open question in one chat message, blocking ones first. Never ask the owner to confirm a label. A non-blocking question still needs an answer before the build (step 3): the owner can answer it, or say to take its recommendation.
  - **How to show a question.** Show each open question in full, blocking or not, in the round format of the [factory-understand](../factory-understand/SKILL.md) skill (its `questions.md`): `❓ **Q<n> - <title>** (blocking | not blocking): <the question in plain words>`, its options as a list, `💥 <the impact>` from its `**Impact:**` line, then `➡️ <the recommended option and why>`. Write each so the owner can answer it without the pack. Blocking questions come first. Then, before the non-blocking ones, one line: the owner can answer any of them, move one to blocking, or say to take the recommendations.
  - **Moved to blocking.** When the owner moves a question to blocking, rewrite its label to `**Blocking:** yes — <the owner's reason, or "moved by the owner"> (user)` and count the questions again (*State*).
- **Commit and push** the pack on the job branch after each step: `git -C <worktree> add docs/factory && git -C <worktree> commit -m "<subject>" --trailer "Factory-Stage: <stage>" && git push -u origin <branch>`. The pushed branch is what keeps the pack safe across machines and sessions.
  - **The trailer.** Every commit you make on the job branch, the freeze commit of step 3c included, has the trailer `Factory-Stage: <stage>`, where `<stage>` is the `stage` that `state.md` holds right after the step. The ledger reads each stage's minutes from these trailers, so a step commit with no trailer makes the ledger's stage minutes partial (`formats/ledger.md`).
- **Permissions:** when a reviewer reports `permission needed: …`, or a subagent's receipt has `status: blocked` and `needs: permission: …`, set `waiting: permission`, tell the user which app needs which permission and why, and run that step again once they've granted it. Never route around a refused permission.
- **Models:** start each subagent with the `model` (and `effort`, where set) from `state.md` `models`.

## Receipts

`factory-spec`, `factory-enrich`, `factory-prover`, `factory-test-writer`, `factory-builder`, the research subagent and the diagnosis subagent write their full output into the job's files themselves and return only a receipt:

```
status: pass | fail | blocked
wrote: <paths>
counts: <agent-specific, e.g. "12 criteria, tier medium">
needs: none | user decision (<where>) | permission: <…>
next: <only when the foreman must act differently>
```

A receipt is at most these five lines, in this order.

- `status`: `pass`, `fail` or `blocked`. Each agent's *Return* section says what they mean for it.
- `needs`: `none`; `user decision (<where>)`, naming the entries to read (`questions.md Q4, Q5`); or `permission: <permission> for <app>, to <why>`. A refused permission is `status: blocked` with a `needs: permission: …` line.
- `next`: appears only when the foreman must act differently, as in `review again: <files>`. Processes an agent left running go here as `left running: <pid> <command>`. Several items share the line, separated by `; `.

After an agent returns, decide what to do from its receipt alone. Open a file it names only when `needs` is not `none`, to show the user the question, split proposal or permission request. Read `## Open` of `questions.md` also when `needs` is `none`: to count the questions (*Every step*, *State*) and to show the non-blocking ones (*Every step*, *Questions*; step 3). Steps that build something from the pack, such as step 6's PR body from `tests.md` and `build.md`, still read the pack's files.

## After a compaction

Auto-compact keeps every message of the owner word for word and summarises the rest. The pack and `state.md` are the job's record; keep everything a later session needs there, never only in the chat.

- **After a compaction or `/clear`:** the `SessionStart` hook (`.claude/hooks/factory-resume.sh`) lists the active jobs with their `state.md` and pack paths. If this session is the foreman of one, read them before your next action on it. After `/clear`, the session is no job's foreman until the owner types `/factory <id>`.
- **Throwaway files** (probes, prototypes, downloads, logs) go inside the job's worktree, which `wt remove` deletes, or are deleted before their stage ends. Never leave them in `/tmp` or elsewhere outside the worktree.

## Stages

Each stage's rules are in their own file. Read a stage's file when the job enters that stage, and no other stage's file unless a rule sends you there.

| Step | `stage` | File |
|---|---|---|
| 1. Intake | `spec` | [stages/1-intake.md](stages/1-intake.md) |
| 2. Spec: interview | `spec` | [stages/2-spec.md](stages/2-spec.md) |
| 3. Enrich: the spec review | `enrich` | [stages/3-enrich.md](stages/3-enrich.md) |
| 3b. Proof | `proof` | [stages/3b-proof.md](stages/3b-proof.md) |
| 3c. Tests first | `tests` | [stages/3c-tests.md](stages/3c-tests.md) |
| 4. Build | `build` | [stages/4-build.md](stages/4-build.md) |
| 5. Review | `review` | [stages/5-review.md](stages/5-review.md) |
| 6. PR | `pr` | [stages/6-pr.md](stages/6-pr.md) |
| 7. Merge | `pr` | [stages/7-merge.md](stages/7-merge.md) |

Sections other rules name by title: *Diagnosis* is [stages/diagnosis.md](stages/diagnosis.md); *A failing gate at step 6.1 or 7.1* and *A changed answer* are in [stages/7-merge.md](stages/7-merge.md).

## Jobs that change no code

A job whose output is data, docs or issues (for example, a migration) still runs every stage. Its build produces a reviewable artefact instead of code (such as `migration.md`), the gate is skipped and says so (at steps 6.1 and 7.1 too), and the review looks for mistakes and leaks in the artefact. Anything that publishes or can't be undone (creating issues, posting, deleting) happens only after the user approves, as `waiting: apply`, whatever the tier.

## Abandoning

When the user drops a job: tracker *Abandoned*, `state.md` stage `abandoned`, `wt remove` the worktree. The branch and pack stay on the remote as the record. An abandoned job gets no ledger. Then suggest the next job as in step 7.6.
