# Context

- [Issue #402](https://github.com/dhruvsaxena1998/myna/issues/402): the job's four acceptance criteria.
- [Issue #400](https://github.com/dhruvsaxena1998/myna/issues/400), *Receipts, trial records and handoffs*: the receipt's definition and the sibling tickets (#403, #404, #408, #409, #410, #413) that own the rest.
- [ADR 0004: Software factory](../../adr/0004-software-factory.md): the foreman runs the job and starts every subagent; a refused permission is reported, never worked around. The receipt keeps both.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the foreman's steps; gains *Receipts* and changes in *Every step*, steps 1.4, 2, 3, 4 and 6.1.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the `state.md` `models` shape the router now writes, the `questions.md` entry shape enrich now writes, and the `events.md` line format and actors. Its `questions.md` row's *Written by* changes to "foreman, factory-spec, factory-enrich" (Q8).
- [`.claude/agents/factory-router.md`](../../../.claude/agents/factory-router.md): gains `Edit`/`Write` and writes `models` and its event line itself.
- [`.claude/agents/factory-spec.md`](../../../.claude/agents/factory-spec.md): its "Reply with…" line becomes a *Return* section.
- [`.claude/agents/factory-enrich.md`](../../../.claude/agents/factory-enrich.md): writes its questions and split proposal into `questions.md`; its `verdict/fixed/questions/split` reply goes.
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): its `permission needed:` report and reply line become receipt fields; stopping on a spec-changing fix is `status: blocked` (Q7), and its rebase-conflict note goes to `build.md` and `next`.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches a `.claude/`-only text change, so the tier is low.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): the changed files are read by agents; define the receipt once (co-location) and point to it from each agent.
- `GLOSSARY.md`: has no factory terms; *foreman*, *pack* and *receipt* are defined in ADR 0004 and the factory skill.
