---
id: 386
title: Push-notify the owner when a job starts waiting
issue: https://github.com/dhruvsaxena1998/myna/issues/386
created: 2026-12-04
---

## Summary

The foreman sends a push notification each time a job starts to wait on the owner, or starts to wait for a different reason. The notification names the job, the reason and the command that resumes it.
Out: dashboard or server code, a per-job off switch, a second channel for when the tool skips the notification.
Risk tier: low. The change is text in `.claude/skills/factory/SKILL.md`.
10 criteria, all checked by reading the skill.
When the notification can't be sent, the stop goes on as before and the chat message says so.

## Problem

A job that needs the owner sets `waiting:` in its `state.md` and stops. The owner learns of it only by looking at the foreman's session or at the dashboard. In job #258 the `rounds-exhausted` stop waited 47 minutes before the owner saw it. Nothing tells an owner who is away from the terminal that a job needs them.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- When the foreman writes a `state.md` whose `waiting:` holds a new value that isn't null, it also sends one notification with Claude Code's `PushNotification` tool, in the same step. The value before can be null or another value.
- A write that clears `waiting:` to null sends nothing. A write that leaves `waiting:` at the value it had sends nothing.
- The message holds the job id, the job title, the `waiting:` value, the need line and the resume command, in under 200 characters. A long title is cut short. For example: `Factory #386 Push-notify the owner…: waiting on questions. 2 open questions. /factory 386`.
- The owner sees the notification on the Mac, and on the phone when Remote Control is connected. When the owner is at the terminal the tool skips it, and the foreman does nothing more.
- When the notification can't be sent, because the session has no `PushNotification` tool or the call returns an error, the foreman carries on with the stop, doesn't call the tool again, and says in its chat message that no notification was sent. A skip at the terminal is not this case: the chat message doesn't mention it.
- A session that ends between the `state.md` write and the call sends nothing, then or later: when the job is resumed, `waiting:` already holds that value.
- Everything else the foreman does at a stop stays: the `state.md` write, the message to the owner in chat, the `events.md` line, the pack commit and the handoff.

## Must never happen

- A job starts to wait on the owner, or changes its reason for waiting, and the foreman's step has no notification call. Criteria: AC1, AC3. Questions: [Q1](questions.md), [Q2](questions.md).
- A notification is sent when `waiting:` is cleared to null, or is written again with the same value. Criterion: AC2. Question: [Q2](questions.md).
- A message is 200 characters or longer, or lacks the job id, the `waiting:` value or the resume command. Criteria: AC4, AC5, AC6. Question: [Q3](questions.md).
- The notification takes the place of what the foreman tells the owner in chat. Criterion: AC8. Question: [Q4](questions.md), because the tool skips the notification while the owner is at the terminal.
- A notification that can't be sent stops the job's stop, is tried again, or goes unsaid in the chat message. Criterion: AC10. Question: [Q5](questions.md).

## Acceptance criteria

All 10 criteria are `[reading]`: the proof is the text of `.claude/skills/factory/SKILL.md` and the job's diff. A skill's text has no test to run. None needs the owner.

### When the foreman sends it

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `.claude/skills/factory/SKILL.md`, *Every step*, has one rule that tells the foreman to call the `PushNotification` tool in the same step as each `state.md` write that changes `waiting` to a value that isn't null and differs from the value before, whether the value before was null or another value. |
| AC2 | [reading] | The same rule says that a write that sets `waiting` to null, and a write that leaves `waiting` at the value it had, send no notification. |
| AC3 | [reading] | The rule gives a need line for each of the eight `waiting` values of `format.md`: `questions`, `spec-change`, `high-risk-start`, `verify`, `permission`, `approve`, `rounds-exhausted` and `apply`. No place in the skill that sets a `waiting` value says to skip the notification. |

### What the message says

| AC | Check | Criterion |
|---|---|---|
| AC4 | [reading] | The rule gives the message's parts in this order: the job id, the job title, the `waiting` value, the need line, the resume command. The resume command is `/factory approve <id>` when the value is `approve`, and `/factory <id>` for every other value. |
| AC5 | [reading] | The rule says the whole message is under 200 characters, and that the foreman reaches that by cutting the title short, ending the cut title with `…`. The job id, the `waiting` value and the resume command are never cut. |
| AC6 | [reading] | The rule holds one example message. The example has the five parts of AC4 in order and is under 200 characters. |

### What stays as it is

| AC | Check | Criterion |
|---|---|---|
| AC7 | [reading] | The rule says the tool skips the notification while the owner is at the terminal, and that the foreman then sends nothing by another channel, doesn't try again and doesn't mention the skip in chat. The skill and `config.md` have no setting that turns notifications off for one job. |
| AC8 | [reading] | The rule says the notification is sent in addition to the step's other work. Every place in the skill that says to tell or show the user something at a stop still says so, word for word as before the job. |
| AC9 | [reading] | The job's diff, outside the pack, changes only `.claude/skills/factory/SKILL.md`. The `waiting` values in `format.md` and every file under `factory/dashboard/` are unchanged. |

### When it can't be sent

| AC | Check | Criterion |
|---|---|---|
| AC10 | [reading] | The rule says that when the session has no `PushNotification` tool, or the call returns an error, the foreman does the rest of the stop as before, doesn't call the tool again, and says in its chat message to the user that no notification was sent. |

## Out of scope

- A notification sent by the dashboard server when it sees `state.md` change (Q1, option b).
- A setting that turns notifications off for one job (Q4).
- A second channel, or a retry, for the times the tool skips the notification because the owner is at the terminal (Q4).
- A notification when `waiting:` is cleared, when a stage changes, or when a job is done (Q2).
- A notification from a subagent. Only the foreman writes `waiting:` (Q1).
- A second try when the call fails (Q5, option c).

## Risk

Low. No row of `.claude/skills/trial/risk.md` matches: the diff is text in one skill file, with no stored data, no name a build looks up, no concurrency, no sandbox, no IPC and no app code. The roster is architecture, security and evidence. Security's brief says that neither *Agent sandbox* nor *Permissions & signing* matched. For its general list, the message's text goes out of the machine to the owner's phone and holds only the job id, the issue title, the `waiting` value and a count or a short phrase.
