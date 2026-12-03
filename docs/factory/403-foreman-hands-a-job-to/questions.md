## Open

## Answered

Decided before this job, in #395: the handoff holds only what the pack doesn't (decisions made in chat, the owner's preferences, work half done); it lives in `.scratch/factory/<id>/handoff.md`, local and never committed; the receiving session deletes it after its first `state.md` change; the foreman asks the owner to run `/clear` then `/factory <id>` and never restarts a session itself.

### Q1: What triggers a handoff?

The foreman can't read its own token count, so "when the context is large" needs checkable signals.

Answer: At the next boundary, hand off when any of these holds: this session already ran an interview or a trial round for the job, it ran two or more stages, or its earlier context was auto-compacted (summarised). (user)

### Q2: Do long waits count as a boundary?

Answer: Yes. When the job stops on any `waiting:` value and the Q1 trigger holds, the foreman writes the handoff before it stops, so a later `/factory <id>` starts from a fresh session. (user)

### Q3: Does the board show a pending handoff?

Answer: Yes: a new `waiting: handoff` value, so the job sits in Needs you until the fresh session picks it up. `format.md` gains the value. (user)

### Q4: Can the owner decline a handoff?

Answer: Yes. If the owner says to continue, the foreman deletes the handoff and carries on in the same session, and asks again at the next boundary where the trigger holds. (user)
