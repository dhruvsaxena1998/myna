# Context

Paths are relative to the worktree root.

## ADRs

- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): "Skills it needs are vendored in `.claude/skills/` with a `SOURCE.md` each". This is why the three skills are copied into the repo.

## Rules

- [`AGENTS.md`](../../../AGENTS.md), *Factory*: a skill with a `SOURCE.md` is vendored and changes only as that file records. The three new `SOURCE.md` files record one change (removed `agents/openai.yaml`), so the `SKILL.md` text must stay as upstream.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: not touched. The job changes nothing Myna stores.

## Terms

`GLOSSARY.md` covers the app's domain and has no factory terms. The words used here come from these files:

- **foreman**, **intake**, **job**, **pack**: [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md) and [`format.md`](../../../.claude/skills/factory/format.md).
- **map**, **decision ticket**, the `wayfinder:<type>` labels: the upstream `wayfinder/SKILL.md`, section *The Map*. It says a map and its tickets carry only `wayfinder:` labels because "they are decisions, not implementation work", which is the reason intake refuses them.

## Files the job changes

- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the only existing file edited. `--yolo` is on line 4 (argument hint), line 22 (flags line), line 90 (spec step) and line 104 (high-risk stop). The `wontfix` refusal to extend is step 1.1, line 74.
- `.claude/skills/wayfinder/`, `.claude/skills/to-spec/`, `.claude/skills/to-tickets/`: new, each `SKILL.md` plus `SOURCE.md`.

## Files the job reads

- `~/.claude/plugins/cache/claude-plugins-official/mattpocock-skills/1.3.1/skills/engineering/{wayfinder,to-spec,to-tickets}/`: the upstream copies. Each is `SKILL.md` plus `agents/openai.yaml`; copy only `SKILL.md`.
- [`.claude/skills/research/SOURCE.md`](../../../.claude/skills/research/SOURCE.md): the `SOURCE.md` text to reuse as is. It names no skill, and `grilling`, `prototype` and `domain-modeling` carry the same bytes, from the same 1.3.1 version.
- [`docs/agents/issue-tracker.md`](../../agents/issue-tracker.md), *Wayfinding operations*: how this repo creates maps and child tickets and which `wayfinder:` labels they get. `wayfinder` reads it at run time, so the vendored text needs no repo-specific edit.
- [`docs/agents/triage-labels.md`](../../agents/triage-labels.md): the triage roles, `wontfix` among them. `wayfinder:*` labels are not triage roles and are not added to this table.
- [`.claude/skills/factory/trackers/github.md`](../../../.claude/skills/factory/trackers/github.md): *Read an issue* already returns `labels`, so the refusal needs no new tracker operation. *Start* adds `in-factory` in step 1.3, after the refusal point.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): how to word the edited lines of the factory skill.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the tier table behind *Expected risk*.

## Related issues

- [#400](https://github.com/dhruvsaxena1998/myna/issues/400), the map this ticket is part of: user stories 12 (refuse `wayfinder:*` at intake) and 13 (remove `--yolo`).
- The five `wayfinder:` labels already exist in the repo's GitHub labels, and wayfinder issues that also carry a triage label exist (for example #298: `ready-for-human`, `wayfinder:task`).
