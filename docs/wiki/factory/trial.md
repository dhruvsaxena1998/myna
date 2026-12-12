# Factory trial

> Since [#524](https://github.com/dhruvsaxena1998/myna/issues/524), the factory no longer runs the trial: step 5 of the factory skill is one limited review ([stages](stages.md)). The trial stays usable by hand: since the plugin quick win it starts only when typed (`/trial`), so its description is not loaded in every session. This page describes it and the trials of earlier jobs.

The factory reviews each build round with `/trial`, run in factory mode. This page says who sits on the panel, how the spec is proved, and which charges stop a merge.

## How it works today

- The tier comes from the rows of `risk.md` that the changed lines match. The highest row sets it, and a diff that matches no row is low. ([risk.md](../../../.claude/skills/trial/risk.md))
- Architecture, security and Evidence sit on every panel. Medium adds correctness, and high adds correctness and compatibility. ([risk.md, *Roster*](../../../.claude/skills/trial/risk.md))
- The standards prosecutor sits on every panel when `CODE_STANDARDS.md` has at least one rule under `## Rules`. Its brief holds the rules whose `paths` match a file the diff changes, and it charges only the lines the diff adds or changes. It reads and runs nothing. ([risk.md, *Roster*](../../../.claude/skills/trial/risk.md), [standards](../../../.claude/skills/trial/prosecutors/standards.md), [#442 Q3, Q5](../../factory/442-trial-check-repo-coding-rules/questions.md))
- `CODE_STANDARDS.md` at the repo root holds the rules: `### R<n>: <rule>` with a severity (`must` or `should`), `paths` and an optional `why`. A rule id is never used again; a retired rule keeps its id under `## Retired`. ([CODE_STANDARDS.md](../../../CODE_STANDARDS.md), [#442 Q1, Q6](../../factory/442-trial-check-repo-coding-rules/questions.md))
- The ui and ux prosecutors join at any tier when the diff touches `src/routes/`, a `.svelte` file or `extension/`. ([risk.md, *Roster*](../../../.claude/skills/trial/risk.md), [ADR 0004](../../adr/0004-software-factory.md))
- Before the prosecutors, Evidence proves each acceptance criterion with the proof its *Check* tag names, and writes the acceptance matrix to `verify.md`. ([Evidence](../../../.claude/skills/trial/prosecutors/evidence.md), [ADR 0004](../../adr/0004-software-factory.md))
- A criterion with no proof, or whose proof fails, is a `correctness` charge. ([Evidence, *Verify*](../../../.claude/skills/trial/prosecutors/evidence.md))
- A guilty `correctness`, `compatibility` or `security` charge blocks at every tier. At high tier an unproven charge blocks too. Quality and architecture-debt charges never block. ([trial skill, step 7](../../../.claude/skills/trial/SKILL.md))
- A guilty `standards` charge blocks when its rule is `must`, and at high tier an unproven one does too. A charge against a `should` rule never blocks: it is fixed when cheap. ([trial skill, step 7](../../../.claude/skills/trial/SKILL.md), [#442 Q4](../../factory/442-trial-check-repo-coding-rules/questions.md))
- In factory mode a judge agent rules at every tier, and the record is `trial-<n>.md` in the pack. ([trial skill, *Factory mode*](../../../.claude/skills/trial/SKILL.md), [ADR 0004](../../adr/0004-software-factory.md))
- The job stops for the owner only on a charge that would change the spec, at high tier on a guilty security or compatibility charge, or at any tier when the judge can't tell what a `must` rule means for a line. That last one stops at `waiting: spec-change`; the owner rules, and the builder makes the rule's text clearer in the same job. ([trial skill, *Factory mode*](../../../.claude/skills/trial/SKILL.md), [judge](../../../.claude/skills/trial/judge.md), [factory skill, step 5](../../../.claude/skills/factory/stages/5-review.md), [#442 Q13, Q16](../../factory/442-trial-check-repo-coding-rules/questions.md))
- The trial ends with a retro: each guilty `quality` charge about style or idiom becomes a draft rule in the record's `## Retro`, with `decision: pending`. A bug or race stays a precedent. A proposal never blocks. ([trial skill, step 8](../../../.claude/skills/trial/SKILL.md), [#442 Q11, Q14](../../factory/442-trial-check-repo-coding-rules/questions.md))
- In a factory job the foreman asks the owner to keep or drop each proposal after the merge report (factory step 7.7). A kept rule goes into `CODE_STANDARDS.md` with the next unused id, as an ad-hoc docs commit on `main`. An unanswered one stays `pending`, and `/factory status <id>` asks again. ([factory skill, step 7](../../../.claude/skills/factory/stages/7-merge.md), [#442 Q14, Q17](../../factory/442-trial-check-repo-coding-rules/questions.md))
- Evidence checks the wiki: each page in the job's `## Wiki pages` list changed, says what its entry says, has working links and follows the page format. With no list it finds the pages through the wiki index. ([Evidence, *Wiki*](../../../.claude/skills/trial/prosecutors/evidence.md), [#443 spec](../../factory/443-wiki-as-knowledge-base/spec.md))
- A wiki update that is missing or wrong is a `correctness` charge, so a guilty one blocks at every tier. ([Evidence, *Wiki*](../../../.claude/skills/trial/prosecutors/evidence.md), [#443 Q9](../../factory/443-wiki-as-knowledge-base/questions.md))
- A user-visible change that doesn't update `README.md` is a `quality` charge from architecture, and doesn't block. ([architecture](../../../.claude/skills/trial/prosecutors/architecture.md), [#443 Q15](../../factory/443-wiki-as-knowledge-base/questions.md))

### Requirements

- The spec is the contract: Evidence proves the criteria, not the diff or the witnesses. ([Evidence, *Verify*](../../../.claude/skills/trial/prosecutors/evidence.md), [ADR 0004](../../adr/0004-software-factory.md))
- Only Evidence runs commands, in its own worktree. ([Evidence](../../../.claude/skills/trial/prosecutors/evidence.md))
- A prosecutor never fixes a charge. The builder does. ([trial skill, step 9](../../../.claude/skills/trial/SKILL.md))
- A wiki update that is missing or wrong never passes a trial without a blocking charge. ([#443 spec](../../factory/443-wiki-as-knowledge-base/spec.md))
- There is one rules file for the whole repo, with no local override, so a change can't pass on one machine and fail on another. ([#442 Q2](../../factory/442-trial-check-repo-coding-rules/questions.md))
- New and changed lines follow a rule even when the rest of the file doesn't. Old lines are not charged. ([#442 Q5, Q12](../../factory/442-trial-check-repo-coding-rules/questions.md))

### Decisions

- **The review is `/trial`.** Why: one review for the factory and for work by hand. ([ADR 0004](../../adr/0004-software-factory.md))
- **The trial verifies against the spec, not the diff.** Why: a diff can pass its own tests and still miss what was asked. ([ADR 0004](../../adr/0004-software-factory.md))
- **A judge agent rules at every tier in factory mode.** Why: the job stops for the owner only where the owner must decide. ([ADR 0004](../../adr/0004-software-factory.md))
- **Evidence checks the wiki, with class `correctness`.** Why: Evidence sits on every panel and step 7 already blocks on its class, so no new prosecutor or class is needed. Why not a separate wiki prosecutor: it needs a roster change. ([#443 Q9](../../factory/443-wiki-as-knowledge-base/questions.md), [#443 design](../../factory/443-wiki-as-knowledge-base/design.md))
- **The architecture prosecutor doesn't charge the wiki rule.** Why: one missing page gives one charge, not two under two classes. ([#443 design](../../factory/443-wiki-as-knowledge-base/design.md))
- **A missing `README.md` update stays non-blocking.** Why: the owner kept the README check as it was. ([#443 Q15](../../factory/443-wiki-as-knowledge-base/questions.md))
- **Rules get their own prosecutor.** Why: one narrow job per prosecutor finds more. Why not the architecture prosecutor: its hunt list is already long. ([#442 Q3](../../factory/442-trial-check-repo-coding-rules/questions.md))
- **Each rule has a severity, `must` or `should`, carried by a new class, `standards`.** Why: a broken rule can block when nobody fixes it, without every rule blocking. ([#442 Q4](../../factory/442-trial-check-repo-coding-rules/questions.md))
- **A disputed `must` reading reuses `waiting: spec-change`.** Why: no new `waiting` value, so `format.md`, the notifications and the dashboard stay as they are. ([#442 Q16](../../factory/442-trial-check-repo-coding-rules/questions.md))
- **A trial may propose rules; only the owner keeps them.** Why: the owner wanted the trial to suggest rules, and a rule is the team's law. A rule a tool can enforce moves to that tool and leaves the file. ([#442 Q10, Q11, Q14](../../factory/442-trial-check-repo-coding-rules/questions.md))
