# Factory trial

The factory reviews each build round with `/trial`, run in factory mode. This page says who sits on the panel, how the spec is proved, and which charges stop a merge.

## How it works today

- The tier comes from the rows of `risk.md` that the changed lines match. The highest row sets it, and a diff that matches no row is low. ([risk.md](../../../.claude/skills/trial/risk.md))
- Architecture, security and Evidence sit on every panel. Medium adds correctness, and high adds correctness and compatibility. ([risk.md, *Roster*](../../../.claude/skills/trial/risk.md))
- The ui and ux prosecutors join at any tier when the diff touches `src/routes/`, a `.svelte` file or `extension/`. ([risk.md, *Roster*](../../../.claude/skills/trial/risk.md), [ADR 0004](../../adr/0004-software-factory.md))
- Before the prosecutors, Evidence proves each acceptance criterion with the proof its *Check* tag names, and writes the acceptance matrix to `verify.md`. ([Evidence](../../../.claude/skills/trial/prosecutors/evidence.md), [ADR 0004](../../adr/0004-software-factory.md))
- A criterion with no proof, or whose proof fails, is a `correctness` charge. ([Evidence, *Verify*](../../../.claude/skills/trial/prosecutors/evidence.md))
- A guilty `correctness`, `compatibility` or `security` charge blocks at every tier. At high tier an unproven charge blocks too. Quality and architecture-debt charges never block. ([trial skill, step 7](../../../.claude/skills/trial/SKILL.md))
- In factory mode a judge agent rules at every tier, and the record is `trial-<n>.md` in the pack. ([trial skill, *Factory mode*](../../../.claude/skills/trial/SKILL.md), [ADR 0004](../../adr/0004-software-factory.md))
- The job stops for the owner only on a charge that would change the spec, or at high tier on a guilty security or compatibility charge. ([trial skill, *Factory mode*](../../../.claude/skills/trial/SKILL.md), [factory skill, step 5](../../../.claude/skills/factory/SKILL.md))
- Evidence checks the wiki: each page in the job's `## Wiki pages` list changed, says what its entry says, has working links and follows the page format. With no list it finds the pages through the wiki index. ([Evidence, *Wiki*](../../../.claude/skills/trial/prosecutors/evidence.md), [#443 spec](../../factory/443-wiki-as-knowledge-base/spec.md))
- A wiki update that is missing or wrong is a `correctness` charge, so a guilty one blocks at every tier. ([Evidence, *Wiki*](../../../.claude/skills/trial/prosecutors/evidence.md), [#443 Q9](../../factory/443-wiki-as-knowledge-base/questions.md))
- A user-visible change that doesn't update `README.md` is a `quality` charge from architecture, and doesn't block. ([architecture](../../../.claude/skills/trial/prosecutors/architecture.md), [#443 Q15](../../factory/443-wiki-as-knowledge-base/questions.md))

### Requirements

- The spec is the contract: Evidence proves the criteria, not the diff or the witnesses. ([Evidence, *Verify*](../../../.claude/skills/trial/prosecutors/evidence.md), [ADR 0004](../../adr/0004-software-factory.md))
- Only Evidence runs commands, in its own worktree. ([Evidence](../../../.claude/skills/trial/prosecutors/evidence.md))
- A prosecutor never fixes a charge. The builder does. ([trial skill, step 8](../../../.claude/skills/trial/SKILL.md))
- A wiki update that is missing or wrong never passes a trial without a blocking charge. ([#443 spec](../../factory/443-wiki-as-knowledge-base/spec.md))

### Decisions

- **The review is `/trial`.** Why: one review for the factory and for work by hand. ([ADR 0004](../../adr/0004-software-factory.md))
- **The trial verifies against the spec, not the diff.** Why: a diff can pass its own tests and still miss what was asked. ([ADR 0004](../../adr/0004-software-factory.md))
- **A judge agent rules at every tier in factory mode.** Why: the job stops for the owner only where the owner must decide. ([ADR 0004](../../adr/0004-software-factory.md))
- **Evidence checks the wiki, with class `correctness`.** Why: Evidence sits on every panel and step 7 already blocks on its class, so no new prosecutor or class is needed. Why not a separate wiki prosecutor: it needs a roster change. ([#443 Q9](../../factory/443-wiki-as-knowledge-base/questions.md), [#443 design](../../factory/443-wiki-as-knowledge-base/design.md))
- **The architecture prosecutor doesn't charge the wiki rule.** Why: one missing page gives one charge, not two under two classes. ([#443 design](../../factory/443-wiki-as-knowledge-base/design.md))
- **A missing `README.md` update stays non-blocking.** Why: the owner kept the README check as it was. ([#443 Q15](../../factory/443-wiki-as-knowledge-base/questions.md))
