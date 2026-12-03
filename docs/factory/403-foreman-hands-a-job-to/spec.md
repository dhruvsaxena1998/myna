---
id: 403
title: Foreman hands a job to a fresh session through a local handoff
issue: https://github.com/dhruvsaxena1998/myna/issues/403
created: 2026-12-03
---
# Foreman hands a job to a fresh session through a local handoff

## Problem

The foreman runs a whole job from one session, so its context grows with every interview, stage and trial round, and nothing tells it to stop and start fresh. A job can only move to a new session by `/factory <id>`, which reads the pack and `state.md` but loses whatever lived only in the chat: decisions the user made there, their preferences, and work left half done. This job gives the foreman a checkable rule for when to hand a job over, a local file that carries only what the pack doesn't hold, and a resume path that reads it.

## Behaviour

The words used here: a **boundary** is the point where a job's `state.md` `stage` changes, or where the job stops on a `waiting` value. The **trigger** holds when, in the current session, any of these is true (Q1): the session ran an interview or a trial round for this job; it ran two or more stages of this job; its earlier context was auto-compacted (summarised). The **handoff** is the file `.scratch/factory/<id>/handoff.md`, beside the job's `state.md` in the main checkout.

1. **Check at every boundary.** At each boundary of a job that is not `done` or `abandoned`, the foreman checks the trigger. When it doesn't hold, nothing changes from today.
2. **Write the handoff.** When the trigger holds, the foreman first finishes the step as today (`state.md`, `events.md`, commit and push of the pack), then writes the handoff. It holds only what the pack doesn't: decisions made in chat, the user's preferences, and work half done. Nothing the pack, `state.md` or the issue already says is repeated.
3. **At a stage change** (no other wait): the foreman sets `waiting: handoff`, tells the user the handoff is written, asks them to run `/clear` and then `/factory <id>`, and stops. The job sits in the dashboard's Needs you column with a `handoff` badge (Q3).
4. **At a stop on another `waiting` value** (`questions`, `approve`, …): the foreman writes the handoff before it stops (Q2). `waiting` keeps the value the job is really waiting on. The foreman asks the user to run `/clear` before the `/factory <id>` (or `/factory approve <id>`) that continues the job.
5. **The foreman never restarts a session itself.** It doesn't run `/clear`, start another `claude` process, or open a terminal or pane. It asks, and the user does it.
6. **The user can decline** (Q4). When the user says to continue in this session, the foreman deletes the handoff, sets `waiting` back to `null` if it was `handoff`, and carries on. At the next boundary where the trigger holds, it writes a new handoff and asks again.
7. **Resume.** `/factory <id>` (and `/factory approve <id>`) checks for the job's handoff before anything else it does for the job. When one exists, the session reads it and treats its contents as the user's own instructions for this job, alongside the pack. It then continues the job from `state.md` `stage`.
8. **Delete after the first state change.** The receiving session deletes the handoff right after its first write to the job's `state.md`, never before. That write also clears `waiting: handoff`. A session that crashes before that write leaves the handoff in place for the next `/factory <id>`.
9. **Missing handoff.** When `state.md` says `waiting: handoff` and no handoff file exists, the session tells the user the handoff is missing, and continues from the pack and `state.md` alone.
10. **Never committed.** The handoff stays under `.scratch/`, which `.gitignore` already ignores. The foreman never copies the file, or text from it, into the pack, a commit message, a PR body or an issue.
11. **`format.md`** documents the handoff file and adds `handoff` to the `waiting` values.
12. **The dashboard needs no code change.** `column()` in `factory/dashboard/server.mjs` puts any job with a non-null `waiting` in Needs you, and `JobCard.svelte`, `JobSheet.svelte` and the notification in `App.svelte` print the `waiting` value as text, so `handoff` shows up without a change. `loadJobs` reads only `state.md` from the job's state folder, so `handoff.md` is never served.

### The handoff file

Plain markdown, no frontmatter, three sections in this order. A section with nothing to say holds the single word `None.`

```markdown
## Decisions made in chat
## Preferences
## Work half done
```

- *Decisions made in chat*: what the user decided in this session that no pack file records yet.
- *Preferences*: how the user wants this job run or reported (for example, "show me every charge, not only the escalated ones").
- *Work half done*: anything started and not finished, with enough to finish or undo it: a subagent still running, prototype code not yet deleted, child issues partly created.

## Acceptance criteria

AC1-AC14 are checked by reading the changed files on the job branch. AC15 is checked from the diff.

### When to hand off (`.claude/skills/factory/SKILL.md`)

- **AC1** `SKILL.md` has a section headed `## Handoff`. It defines a boundary as a change of `state.md` `stage` or a stop on a `waiting` value, and tells the foreman to check the trigger at every boundary of a job that is not `done` or `abandoned`.
- **AC2** The *Handoff* section lists the three trigger signals, any one of which is enough: this session ran an interview or a trial round for the job; this session ran two or more stages of the job; this session's earlier context was auto-compacted. It names no token count or context size as a signal.
- **AC3** The *Handoff* section tells the foreman to write the handoff only after the step's usual `state.md` update, `events.md` line and pack commit and push.
- **AC4** The *Handoff* section says what goes in the handoff (decisions made in chat, the user's preferences, work half done) and that nothing the pack, `state.md` or the issue already holds is repeated.
- **AC5** The *Handoff* section says that at a stage change with the trigger holding, the foreman sets `waiting: handoff`, asks the user to run `/clear` then `/factory <id>`, and stops.
- **AC6** The *Handoff* section says that at a stop on another `waiting` value with the trigger holding, the foreman writes the handoff before it stops, leaves `waiting` at that other value, and asks the user to run `/clear` before the command that continues the job.
- **AC7** The *Handoff* section says the foreman never restarts a session itself: it asks the user to run `/clear`, and it does not run `/clear`, start another `claude` process, or open a terminal or pane.
- **AC8** The *Handoff* section says that when the user says to continue in the same session, the foreman deletes the handoff, sets `waiting` back to `null` if it was `handoff`, carries on, and asks again at the next boundary where the trigger holds.
- **AC9** The *Handoff* section says the handoff is local and never committed, and that the foreman never copies the file or text from it into the pack, a commit message, a PR body or an issue.

### Resume (`.claude/skills/factory/SKILL.md`)

- **AC10** The *Commands* table's `/factory <id>` row says the command reads the job's handoff when one exists, and the *Handoff* section says `/factory <id>` and `/factory approve <id>` check for it before anything else they do for the job.
- **AC11** The *Handoff* section tells the receiving session to delete the handoff right after its first write to the job's `state.md` and not before, and says that write clears `waiting: handoff`.
- **AC12** The *Handoff* section says that with `waiting: handoff` and no handoff file, the session tells the user the handoff is missing and continues from the pack and `state.md`.

### The job files contract (`.claude/skills/factory/format.md`)

- **AC13** `format.md`'s `state.md` example lists `handoff` among the `waiting` values, and every value listed there before (`questions`, `spec-change`, `high-risk-start`, `verify`, `permission`, `approve`, `rounds-exhausted`, `apply`) is still listed.
- **AC14** `format.md` describes `.scratch/factory/<id>/handoff.md`: local and gitignored, written by the foreman, deleted by the receiving session after its first `state.md` write, and holding the three sections of *The handoff file* above in that order, with `None.` for an empty one. The *Ids* table or a section of its own names the path.

### Nothing else changes

- **AC15** The job's diff against `main` changes only `.claude/skills/factory/SKILL.md`, `.claude/skills/factory/format.md` and this pack. No file under `factory/dashboard/` changes, and `git check-ignore .scratch/factory/403/handoff.md` succeeds without a change to `.gitignore`.

## Out of scope

- The `sessions` field in `state.md` and a start time per step (#400, analytics).
- Opening a fresh foreman session automatically, in a Rex pane or anywhere else. The user runs `/clear`.
- OTel measurement, and comparing foreman tokens before and after (#400 story 73).
- A trigger based on a real token count. The foreman can't read one (Q1).
- A new `events.md` milestone for writing, reading or declining a handoff. The events line format and its list of milestones stay as they are.
- Dashboard changes: no new column, badge style or view of the handoff's contents.
- The ADR 0004 amendment covering handoffs (#413).
- App code: nothing under `src/` or `src-tauri/` changes.

## Expected risk

No row of `.claude/skills/trial/risk.md` matches: the diff changes two skill files under `.claude/` and this pack. `state.md` is factory runtime state, not the app's stored data, and it only gains a value. Tier: **low**.
