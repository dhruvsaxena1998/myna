---
proved: 10/10
failing: []
---

10/10 proved. No failing rows. Every criterion is a reading of `.claude/skills/factory/SKILL.md` at the job branch's HEAD, lines 46 to 50.

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `SKILL.md:46`, *Every step*, **Notify** | One rule: call `PushNotification` once in the same step as a `state.md` write that changes `waiting` to a non-null value that differs from the value before (null or another value) | pass |
| AC2 | `SKILL.md:46` | Same bullet: a write that sets `waiting` to null, or leaves it at the value it had, sends nothing | pass |
| AC3 | `SKILL.md:48` | Need lines for all eight values (`questions`, `spec-change`, `high-risk-start`, `verify`, `permission`, `approve`, `rounds-exhausted`, `apply`). Grep of `notif`/`skip` in `SKILL.md` and `config.md` finds no place that sets `waiting` and skips the notification | pass |
| AC4 | `SKILL.md:47` | Order is id, title, value, need, resume command. Resume command is `/factory approve <id>` for `approve`, else `/factory <id>` | pass |
| AC5 | `SKILL.md:47` | Under 200 characters, cut the title and end it with `…`, never cut the id, value or resume command | pass |
| AC6 | `SKILL.md:47` | One example with the five parts in order; `wc -m` gives 89 characters | pass |
| AC7 | `SKILL.md:49` | Tool skips at the terminal: send nothing by another channel, don't retry, don't mention it in chat. No per-job off switch in `SKILL.md` or `config.md` (grep) | pass |
| AC8 | `SKILL.md:46` and the diff | Rule says the notification is in addition, and the chat message still happens. The diff to `SKILL.md` is 5 added lines and 0 removed, so every other tell-the-user line is unchanged | pass |
| AC9 | `git diff bee41963..HEAD --stat` outside `docs/factory` | Only `.claude/skills/factory/SKILL.md` (5 insertions). `format.md` and `factory/` show an empty diff | pass |
| AC10 | `SKILL.md:50` | No tool or call error: finish the stop as before, no second call, say in chat that no notification was sent | pass |
