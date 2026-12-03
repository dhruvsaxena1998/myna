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

### Q5: The user answers a wait in the same session after a handoff was written

Q2 has the foreman write the handoff before it stops on a wait such as `waiting: questions`, and ask for `/clear`. The skill also says free text in the chat counts as answers. If the user answers in the same session without `/clear`, the handoff is still on disk and the session is still the large one. Options:

- (a) Treat it as declining (Q4): the foreman deletes the handoff, carries on in this session, and asks again at the next boundary where the trigger holds.
- (b) The foreman records the answer in the pack, then asks again for `/clear` and `/factory <id>` and does nothing else in this session.

Recommendation (spec): (a). It matches Q4 and never ignores an answer. The spec's Behaviour 4 and AC6 cover only the stop itself until this is answered.

Answer: Record the answer and continue in this session. `/clear` is not a dependency of a handoff: the owner may skip it, for example when the context window isn't full yet. The handoff is an offer, so the foreman never stops work only to wait for `/clear`; continuing counts as declining (Q4), and the handoff is deleted with the session's next `state.md` change. (user)

### Q6: A deleted handoff can come back from another worktree

`scripts/worktree-setup.sh` copies `.scratch/` into every new worktree, and the `pre-remove` hook in `.config/wt.toml` copies newer `.scratch/` files back to the main checkout. If another job's worktree is created while this job's handoff exists, that worktree holds a copy; removing it later puts the handoff back after the receiving session deleted it, and the next `/factory <id>` would read stale instructions. Options:

- (a) Exclude `factory/*/handoff.md` from both copies (one line each in `scripts/worktree-setup.sh` and `.config/wt.toml`). This widens the job beyond the two skill files.
- (b) Accept the risk in this job and file a follow-up issue.
- (c) Give the handoff a `written` time and have `/factory <id>` delete, unread, a handoff older than `state.md` `stage_since`.

Recommendation (spec): (a). It removes the cause and adds no new rule for the foreman to follow. The spec's AC15 (only two skill files change) would then also allow those two files.

Answer: (a). Exclude `factory/*/handoff.md` from both copies, in `scripts/worktree-setup.sh` and `.config/wt.toml`. AC15 allows those two files. (user)
