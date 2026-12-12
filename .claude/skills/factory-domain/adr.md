# ADRs

Read when a decision is made. Offer an ADR only when all three tests pass:

1. **Hard to reverse:** a change of mind later costs real work.
2. **Surprising without context:** a future reader will ask why it was done this way.
3. **A real trade-off:** there were real alternatives, and one was picked for stated reasons.

When one test fails, write no ADR. Decisions that often pass: the shape of the architecture, how two parts talk, a technology that locks us in, a boundary or scope ("not" decisions count), a deliberate step away from the obvious way, a limit the code doesn't show, and an alternative rejected for a reason that isn't obvious.

## The file

- `docs/adr/NNNN-<slug>.md`: one more than the highest number in `docs/adr/`.
- Write it with [`factory-write`](../factory-write/SKILL.md).
- A title, then one to three sentences: the context, the decision, and why. One paragraph is a whole ADR.
- Add a section only when it helps: a `Status` (proposed, accepted, deprecated, superseded by ADR-NNNN) for a decision that is revisited, `Considered options` when the rejected ones are worth keeping, `Consequences` for effects that aren't obvious.
