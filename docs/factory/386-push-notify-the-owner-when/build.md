## Round 1

### What changed

- `.claude/skills/factory/SKILL.md`: a new **Notify** bullet in *Every step*, straight after **State**. It tells the foreman to call `PushNotification` when a `state.md` write gives `waiting` a new value that isn't null, and gives the message format, the need line for each of the eight values, the resume command, the 200-character limit, an example, the skip at the terminal and what to do when the call can't be made.

### Oath

1. **Architecture:** one skill file changed, `.claude/skills/factory/SKILL.md`. The foreman reads it. Before, a stop was: write `state.md` with a `waiting` value, tell the user in chat, append to `events.md`, commit the pack. After, a `PushNotification` call goes straight after the `state.md` write and before the chat message. State still lives in `factory/state/<id>/state.md` in the main checkout. No code, no new state.
2. **Why this approach:** the user chose the foreman and the built-in tool (Q1). The dashboard server sending it (Q1 b) was turned down: it only runs while the dashboard is up and reaches only the Mac. One rule in *Every step* instead of an edit at each of the ten places that set `waiting`, so the rule can't be missed at one of them and the ten places stay word for word (design.md).
3. **Assumptions:** that `PushNotification` takes a `message` string and returns "not sent" (not an error) on a skip at the terminal, as `context.md` records; I couldn't check it, as the builder has no such tool. If a skip came back as an error, the chat message would wrongly say no notification was sent, which is harmless. That the foreman knows the value `waiting` had before the write; it reads `state.md` at each step, so it does.
4. **Races & failure:** a session that ends between the `state.md` write and the call sends nothing, then or later, because a resumed job finds `waiting` already at that value (spec, *What changes*). A failed call doesn't stop the stop and isn't retried. No stored data changes, so an older Myna build is untouched.
5. **Proof:** reading. `git diff main -- .claude/skills/factory/SKILL.md` shows one added bullet with four sub-bullets; read it against AC1 to AC8 and AC10. `git diff --stat main` lists, outside the pack, only `.claude/skills/factory/SKILL.md` (AC9). The example `Factory #386 Push-notify the owner…: waiting on questions. 2 open questions. /factory 386` is 89 characters.
6. **Blast radius:** every foreman run of `/factory` reads *Every step*. The intended side effect is one notification per new non-null `waiting` value. `format.md`, `config.md`, the agent definitions and `factory/dashboard/` are unchanged.
7. **Not tested:** a real `PushNotification` call, its skip at the terminal, and its delivery to the phone. The builder is a subagent without the tool; the first foreman stop after merge is the first real run.

### Gate

gate skipped: no code changed. The diff outside the pack is text in `.claude/skills/factory/SKILL.md`.

Tests before and after: not run (no code changed).

### Left running

None.
