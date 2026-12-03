## Open

## Answered

### Q1: What local changes do the vendored copies get?

wayfinder, to-spec and to-tickets come from mattpocock-skills 1.3.1, the version the other vendored skills came from.

Answer (user): only drop `agents/openai.yaml`, as for the other vendored skills, and record it in `SOURCE.md`. No edits to the skill text: repo-specific behaviour already lives in `docs/agents/issue-tracker.md`.

### Q2: Does the intake refusal include the map issue (`wayfinder:map`)?

Answer (user): yes, refuse every `wayfinder:*` label, map included. Later tickets of #400 that make the map a job stage can relax this.

### Q3: Does a refusal write anything to the tracker?

Answer (user): no. Intake stops before the worktree, `state.md` or the `in-factory` label exist, and tells the owner in chat to resolve the issue with `/wayfinder` (a `wontfix` issue is refused the same way, as today).

### Q4: Which paragraph does AC13 protect?

AC13 said "the paragraph that starts `factory-spec`", but in `.claude/skills/factory/SKILL.md` section *2* that paragraph starts "Then start `factory-spec`".

Answer: reworded AC13 to quote the paragraph's real opening, "Then start `factory-spec`". (enrich)
