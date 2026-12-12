---
name: factory
description: Software factory. Takes a feature request or issue through spec (interviewing the user), a spec review that loops until it finds no gap, a proof that runs the spec's assumptions, failing tests written and frozen first, build, one limited review, PR and a risk-gated merge, each job on its own worktree. Use when the user types /factory, or asks to "send this to the factory", "factory this", or to continue, approve or check a factory job.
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
| `/factory <id>` | Continue the job: read its handoff when one exists (*Handoff*), then ask its open questions, resume a stage that stopped, or retry a `rounds-exhausted` job with the user's notes. |
| `/factory approve <id>` | Merge a medium or high PR after the user's review (step 7). |
| `/factory status` | One line per job from `factory/state/*/state.md` in the main checkout: id, title, stage, waiting, risk, round. |
| `/factory status <id>` | Reconcile the job's files and its wiki pages with what is true now (*Status of one job*), then show its line and what changed. |
| `/factory ask <query>` | Answer a "what", "why" or "why not" question from the wiki, with sources. Reads only (*Ask*). |

Flags: `--model <stage>=<model>` (repeatable) beats the config.

An argument whose first word is `ask` is the *Ask* command, never a request: *Intake* doesn't run for it.

Free text in the chat that answers a job's open questions counts as answers: you don't need a command.

## Every step

- **State:** after each step, update `factory/state/<id>/state.md` in the main checkout (stage, `waiting`, and whatever else changed).
  - After each change to `questions.md`, count again from the file: set `open_questions` to the number of entries under `## Open`, and `blocking_questions` to the number of those entries that are blocking. An open entry with no `**Blocking:**` line counts as blocking (`formats/questions.md`).
- **Questions:** record every interview question and every later decision in `questions.md` in the form of `format.md` (*`questions.md`*): the answer first, as `**Answer:** <answer> (user)`, then the reasoning. When an answer replaces an earlier one, add ` [superseded by Q<n>]` to the end of the earlier entry's heading.
  - **Asking.** Ask every open question in one chat message, blocking ones first. Never ask the owner to confirm a label. A non-blocking question still needs an answer before the build (step 3): the owner can answer it, or say to take its recommendation.
  - **How to show a question.** Show each open question in full, blocking or not, in the round format of the [factory-understand](../factory-understand/SKILL.md) skill (its `questions.md`): `❓ **Q<n> - <title>** (blocking | not blocking): <the question in plain words>`, its options as a list, then `➡️ <the recommended option and why>`. Write each so the owner can answer it without the pack. Blocking questions come first. Then, before the non-blocking ones, one line: the owner can answer any of them, move one to blocking, or say to take the recommendations.
  - **Moved to blocking.** When the owner moves a question to blocking, rewrite its label to `**Blocking:** yes — <the owner's reason, or "moved by the owner"> (user)` and count the questions again (*State*).
- **Commit and push** the pack on the job branch after each step (`git -C <worktree> add docs/factory && git commit && git push -u origin <branch>`). The pushed branch is what keeps the pack safe across machines and sessions.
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

After an agent returns, decide what to do from its receipt alone. Open a file it names only when `needs` is not `none`, to show the user the question, split proposal or permission request. Read `## Open` of `questions.md` also when `needs` is `none`: to count the questions (*Every step*, *State*) and to show the non-blocking ones (*Every step*, *Questions*; step 3). Steps that build something from the pack, such as step 6's PR body from `verify.md` and `build.md`, still read the pack's files.

## Handoff

`factory/state/<id>/handoff.md` in the main checkout keeps what lives only in this chat, so a session whose context shrank (auto-compact, `/clear`) or a new session can carry on the job.

- **When:** at every boundary of a job whose stage is not `done` or `abandoned`. A boundary is a change of `state.md` `stage`, or a stop on a `waiting` value. Write it after the step's usual `state.md` update and pack commit and push, and before you start the next stage or stop. Replace the whole file each time.
- **What:** only what the pack, `state.md` and the issue don't already hold. Three sections, in this order, each `None.` when empty (format in [format.md](format.md#handoff-factorystateidhandoffmd)):
  - `## Decisions made in chat`: what the user decided in this session that no pack file records yet.
  - `## Preferences`: how the user wants this job run or reported.
  - `## Work half done`: anything started and not finished, with enough to finish or undo it (a subagent still running, prototype code not yet deleted, child issues partly created).

  A refresh drops whatever a pack file has recorded since the last one.
- **Nothing waits on it:** writing it sets no `waiting` value. Carry on with the next stage as usual. Never restart a session, start another `claude` process, or open a terminal or pane for it: auto-compact is the only thing that shrinks the context.
- **Local only:** it lives in the factory state folder (`factory/state/`), which is gitignored, and is never committed. Never copy the file, or text from it, into the pack, a commit message, a PR body or an issue.
- **Delete it** in the step that sets `stage: done` or `stage: abandoned`. Until then it is only replaced.
- **Read it:** `/factory <id>` and `/factory approve <id>` read the job's handoff, with `state.md` and the pack, before anything else they do for the job, and treat it as the record of what the user said in chat about the job. With no handoff, continue from the pack and `state.md` alone.
- **After a compaction or `/clear`:** a `SessionStart` hook (`.claude/hooks/factory-resume.sh`) lists the active jobs, starting with the line `Factory jobs in progress. …`, each with the paths of its `state.md`, pack and handoff. If this session is the foreman of a listed job, read that job's `state.md`, pack and handoff before your next action on it. After `/clear` the session is no job's foreman until the user types `/factory <id>`.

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

Sections other rules name by title: *Diagnosis* is [stages/diagnosis.md](stages/diagnosis.md); *A failing gate at step 6.1 or 7.1* and *A changed answer* are in [stages/7-merge.md](stages/7-merge.md); *Status of one job* and *Changing a `verify.md` row* are [commands/status.md](commands/status.md); *Ask* is [commands/ask.md](commands/ask.md).

## Jobs that change no code

A job whose output is data, docs or issues (for example, a migration) still runs every stage. Its build produces a reviewable artefact instead of code (such as `migration.md`), the gate is skipped and says so (at steps 6.1 and 7.1 too), and the review looks for mistakes and leaks in the artefact. Anything that publishes or can't be undone (creating issues, posting, deleting) happens only after the user approves, as `waiting: apply`, whatever the tier.

## Abandoning

When the user drops a job: tracker *Abandoned*, `state.md` stage `abandoned`, delete the handoff (*Handoff*), `wt remove` the worktree. The branch and pack stay on the remote as the record. Then suggest the next job as in step 7.6.
