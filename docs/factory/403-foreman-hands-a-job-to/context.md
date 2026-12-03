# Context

- [Issue #403](https://github.com/dhruvsaxena1998/myna/issues/403): the job's four acceptance criteria.
- [Issue #400](https://github.com/dhruvsaxena1998/myna/issues/400), *Receipts, trial records and handoffs* (stories 27-31): where the handoff lives, what it holds, who deletes it and that the user runs `/clear`. It also names what belongs to other tickets: `sessions`, OTel, the Rex pane.
- [`questions.md`](questions.md): the #395 decisions and Q1-Q4, the authority for the trigger, the wait boundary, `waiting: handoff` and declining.
- [ADR 0004: Software factory](../../adr/0004-software-factory.md): "a job only runs while its foreman session is open; `/factory <id>` resumes it", and runtime state stays local in `.scratch/factory/<id>/`. The handoff extends that resume path. Its amendment is #413.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the foreman's steps. Gains a *Handoff* section and a change to the `/factory <id>` row of *Commands*. *Every step* already orders the state update, event and push that the handoff must follow.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the `state.md` `waiting` values and the *Columns* rule (Needs you whenever `waiting` is not null). Gains `handoff` and the handoff file. Its first line applies: change a field's meaning only by adding.
- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `column()` returns `needs-you` for any truthy `waiting`, and `loadJobs` reads only `state.md` from `.scratch/factory/<id>/`. This is why no dashboard change is needed.
- [`factory/dashboard/src/lib/JobCard.svelte`](../../../factory/dashboard/src/lib/JobCard.svelte), [`JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte), [`App.svelte`](../../../factory/dashboard/src/App.svelte): each prints `job.waiting` as plain text (badge, sheet description, notification), so an unknown value displays as itself.
- [`.gitignore`](../../../.gitignore): line 1 ignores `.scratch/`, so the handoff can't be committed by `git add`.
- [`scripts/worktree-setup.sh`](../../../scripts/worktree-setup.sh) and [`.config/wt.toml`](../../../.config/wt.toml): a new worktree gets a copy of `.scratch/`, and `pre-remove` copies newer `.scratch/` files back to the main checkout. A handoff copied into another job's worktree can come back after it was deleted (Q6).
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: covers the app's stored data, which this job doesn't touch. The same add-only habit is kept for `state.md`.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches a `.claude/`-only text change, so the tier is low.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): the changed files are read by agents. Keep the handoff's rules under one heading (co-location) and point to it from *Commands*.
- `GLOSSARY.md`: has no factory terms. *Foreman* and *pack* come from ADR 0004 and the factory skill; the skill says "the user" where the issue says "the owner".
