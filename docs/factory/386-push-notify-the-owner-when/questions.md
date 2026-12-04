## Open

## Answered

### Q6: Which command does the notification name when the job waits on `approve`?

**Answer:** `/factory approve <id>`. Every other `waiting` value names `/factory <id>`. (user)

Q3 asked for "the command that resumes it". At `waiting: approve` that command is `/factory approve <id>`. The spec writer chose it; the user confirmed it.

### Q5: What does the foreman do when the notification can't be sent?

**Answer:** (a) Carry on with the stop as today, and say in the chat message that no notification was sent. (user)

The `PushNotification` tool can be absent in the session, or its call can fail. Q4 covers only the case where the tool skips the notification because the owner is at the terminal.

- (a) Carry on with the stop as today, and say in the chat message that no notification was sent.
- (b) Carry on with the stop as today, and say nothing about it.
- (c) Try once more, then do (a).

Recommendation: (a). The stop and the chat message don't depend on the notification, and the owner learns that the phone stayed silent.
### Q1: Who sends the notification?

**Answer:** (a) The foreman, with Claude Code's built-in notification tool (`PushNotification`), in the same step that sets `waiting:`. (user)

Only the foreman sets `waiting:` (factory `SKILL.md`); no subagent writes it. The tool shows a notification on the Mac and on the phone when Remote Control is connected.

- (a) The foreman, with the built-in tool. Only new lines in the factory skill; reaches the phone.
- (b) The dashboard server, on a change it sees in `state.md`. Catches any writer, but only while the dashboard runs, and only on the Mac.
- (c) Both.

Recommendation: (a).

### Q2: Send one when `waiting:` changes from one value to another?

**Answer:** Yes. Send one whenever `waiting:` gets a new value that isn't null, whether the old value was null or another value. Clearing it to null sends nothing. (user)

The issue says "from null to a value", but a job can go from `verify` straight to `spec-change`.

### Q3: What does the message say?

**Answer:** The job id, its title, the `waiting:` value, one line on what's needed and the command that resumes it, under 200 characters, with the title cut short when needed. For example: `Factory #386 Push-notify the owner…: waiting on questions. 2 open questions. /factory 386`. (user)

### Q4: Accept that no notification is sent while the owner is at the terminal?

**Answer:** Yes. The tool skips it then, because the owner can already see the session. No setting turns notifications off for one job. (user)

A per-job off switch is out of scope.
