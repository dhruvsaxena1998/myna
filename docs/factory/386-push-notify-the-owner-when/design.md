# Design

One new rule in `.claude/skills/factory/SKILL.md`, under *Every step*. No other file changes outside the pack.

## Output

A bullet named **Notify** in *Every step*, placed straight after the **State** bullet, because the rule depends on the `state.md` write that bullet describes. The ten places in the skill that set one of the eight `waiting` values ([`context.md`](context.md) lists them) stay as they are: the rule is written once and applies to each of them through the write.

## The rule's content

Write the rule so that it says all of this, in the skill's own style, with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md):

1. **When.** In the same step as a `state.md` write that changes `waiting` to a value that isn't null and differs from the value before, call the `PushNotification` tool once, straight after the write and before the chat message to the user, so that the message can say when the call failed (point 6). The value before can be null or another value. A write that sets `waiting` to null, or keeps its value, sends nothing.
2. **Message.** `Factory #<id> <title>: waiting on <value>. <need>. <resume command>`
   - `<id>`, `<title>` and `<value>` come from the job's `state.md`.
   - `<resume command>` is `/factory approve <id>` when the value is `approve`, else `/factory <id>`.
   - `<need>` is one line from the table below, with its number filled in.
   - The whole message is under 200 characters. To get there, cut the title and end it with `…`. Cut nothing else.
3. **Need lines.**

   | `waiting` | Need line |
   |---|---|
   | `questions` | `<n> open questions` (`state.md` `open_questions`) |
   | `spec-change` | `A fix would change the spec, rule on it` |
   | `high-risk-start` | `High risk, confirm before the build starts` |
   | `verify` | `<n> manual checks to sign off` |
   | `permission` | `<app> needs <permission>` |
   | `approve` | `PR ready for your review` |
   | `rounds-exhausted` | `<n> blocking charges left after <max_rounds> rounds` |
   | `apply` | `Approve the apply step` |

4. **Example.** `Factory #386 Push-notify the owner…: waiting on questions. 2 open questions. /factory 386`
5. **Skipped at the terminal.** The tool skips the notification while the user is at the terminal. Then send nothing else and don't try again.
6. **Can't be sent.** When the session has no `PushNotification` tool, or the call returns an error, do the rest of the stop as before, don't call the tool again, and say in the chat message that no notification was sent. A skip (point 5) is not an error: the tool returns that the notification was not sent, and the chat message doesn't mention it.
7. **In addition.** The notification is added to the step's other work. Still tell the user in chat what the job needs.

The skill says "the user" where the issue says "the owner". Use "the user" in the rule.

## Rules for the builder

- State what the foreman does. Don't add a setting, a script, a hook or an `events.md` line for the notification.
- Don't edit `format.md`, `config.md`, the agent definitions or `factory/dashboard/`.
- Don't reword the ten places that set a `waiting` value.
- `README.md` doesn't describe the factory's stops, so it needs no change.

## Order of steps

1. Read *Every step* in `.claude/skills/factory/SKILL.md`.
2. Add the **Notify** bullet after **State**.
3. Read the new bullet against AC1 to AC8 and AC10, one by one.
4. Run `git diff --stat main...HEAD` and check AC9: outside the pack, only `SKILL.md` changed.
5. Gate: no code changed, so the gate is skipped and `build.md` says so.
