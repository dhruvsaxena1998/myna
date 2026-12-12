# Writing a skill

Read [agents.md](agents.md) first. This file covers what is different for a skill.

- **Model-invoked** (no `disable-model-invocation`): the description is always loaded, so the agent and other skills can start it, and a person can still type it. Write the description as a pointer: what it is, then one trigger per case. Choose this only when an agent or another skill must start it.
- **User-invoked** (`disable-model-invocation: true`): only a person typing its name starts it. Its description is a one-line summary for people and costs no context. Choose this when it only ever starts by hand.
- Reference two user-invoked skills both need goes in a plain file both point to: neither can start the other.
- Split off a new model-invoked skill only for a trigger word you really use on its own, or when another skill must reach it. Its description costs context in every session.
- When there are too many user-invoked skills to remember, add one user-invoked **router** skill that names them and when to use each. It can only suggest; it can't start them.
- A skill of ours keeps a `SOURCES.md` beside it when it is built from other skills: each source, its licence, and a coverage table with each source rule and where it went or why it was dropped.
