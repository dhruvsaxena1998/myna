# Context

- [Issue #386](https://github.com/dhruvsaxena1998/myna/issues/386): the job. It says "from null to a value". Q2 widens that to any new value that isn't null.
- [Issue #382](https://github.com/dhruvsaxena1998/myna/issues/382): the parent, *Factory improvements*.
- [`questions.md`](questions.md): the authority. Q1 is who sends it and with what, Q2 is when, Q3 is the message, Q4 is the skip at the terminal and the absent off switch, Q5 is a notification that can't be sent, Q6 is the resume command at `approve`. Q7 and Q8 are the enrich check's fixes.
- [ADR 0004: Software factory](../../adr/0004-software-factory.md): a job runs only while its foreman session is open, and the foreman is the one that talks to the user. So the foreman is the sender.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the file that changes. *Every step*, **State**, is the `state.md` write the new rule depends on. The places that set a `waiting` value are *Permissions* (`permission`), step 2 and step 3 (`questions`), the end of step 3 (`high-risk-start`), step 4 and step 5 (`spec-change`), step 5 (`verify`, `rounds-exhausted`), step 6 (`approve`) and *Jobs that change no code* (`apply`). *Commands* gives the two resume commands, `/factory <id>` and `/factory approve <id>`.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md), *Runtime state*: the eight `waiting` values, and `open_questions`, `title` and `id` that the message reads. It doesn't change.
- [Job #258's pack](../258-move-scratch-tracker-to-github/): the `rounds-exhausted` stop that waited 47 minutes.
- Claude Code's `PushNotification` tool: built in, and not in this repo. It shows a notification on the Mac, and on the phone when Remote Control is connected, and skips it while the user is at the terminal (Q1, Q4). It takes `message` (a string of at least 1 character, to keep under 200) and an optional `status: "proactive"`. When it skips, it returns that the notification was not sent, which is a result and not an error (Q5, Q7). The builder is a subagent and may not have the tool, so these facts are recorded here.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches a skill-text change, so the tier is low.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): the foreman reads the new rule. Keep it under one bullet, and state what to do.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: covers what the app stores. This job stores nothing.
- `GLOSSARY.md`: has no factory terms. The words below come from ADR 0004 and the factory skill.

## Glossary

| Word | Meaning |
|---|---|
| Job | One request that the factory takes through its stages. Its id is its issue number. |
| Foreman | The Claude Code session that runs a job, talks to the user and writes `state.md`. |
| Owner | The person the job waits on. The factory skill calls this person "the user". |
| Pack | The job's committed folder, `docs/factory/<id>-<slug>/`. |
| `state.md` | The job's runtime state, `factory/state/<id>/state.md` in the main checkout. |
| `waiting:` | The field of `state.md` that is null, or one of eight values that say why the job waits on the owner. |
| Stop | The point where the foreman sets a `waiting:` value and ends its work until the owner acts. |
| Notification | One call of Claude Code's `PushNotification` tool. |
| Need line | The part of the message that says in one line what the owner must do. |
| Resume command | What the owner types to carry the job on: `/factory approve <id>` at `waiting: approve`, else `/factory <id>`. |
| Remote Control | The Claude Code feature that connects a session to the owner's phone. |
