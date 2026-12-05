# Context

- [Issue #455](https://github.com/dhruvsaxena1998/myna/issues/455): the job. Its six changes and two guarantees are the base of the spec.
- [`questions.md`](questions.md): the authority. Q1 gives the labelling rule. Q2 and Q8 give the cap and the scope cut. Q3 says who decides a label. Q4 gives the form of the label, the `blocking_questions` count and the notification. Q5 keeps a defaulted question under `## Open`. Q6 says who labels, and gives the dashboard chip. Q7 makes an override a spec-change charge. Q9 makes a job with defaults taken wait for the owner at every tier. Q10 makes the foreman list the non-blocking questions when enrich passes. Q11 to Q19 are the fixes enrich made.
- [ADR 0004: software factory](../../adr/0004-software-factory.md): "Each round is limited (3 enrich cycles, 3 build rounds); after that the job waits for the user instead of looping." The job keeps this, and says how the job goes on after the wait. The ADR also says that a PR "merges itself at low risk", and Q9 adds an exception, so the ADR gains one consequence (AC51).
- [`.claude/agents/factory-enrich.md`](../../../.claude/agents/factory-enrich.md): *Return* holds the rule the job changes, "`pass` only when every check holds and there are no questions". The `Split into: …?` sentence is the model for `Cut scope: …?`.
- [`.claude/agents/factory-spec.md`](../../../.claude/agents/factory-spec.md): the spec agent writes open questions too, so it labels them (Q6).
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): reads `questions.md` and writes each round of `build.md`. It takes the defaults and records them.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the foreman. *Every step* holds the `state.md`, notification and question rules. Step 2 pauses a job on a deferred interview answer. Step 3 holds the cap sentence. Step 6.2 lists what a PR body must contain, and step 6.4 holds the merge rule. *A failing gate at step 6.1 or 7.1* is the model for a job that goes back to build from the PR stage. *Receipts* says the foreman decides from the receipt alone, which is why enrich's `counts` names the open and blocking questions.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the job-file contract. It is add-only, so the label, the taken line, `### Defaults taken` and `blocking_questions` are added and nothing is renamed.
- [`.claude/skills/factory/trackers/github.md`](../../../.claude/skills/factory/trackers/github.md): *Split into child jobs* is the row next to which *Cut scope* goes. Issue bodies are public, and are written with `writing-for-humans`.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): `max_rounds: 3` is the cap for build rounds and enrich cycles. `auto_merge: [low]` is the rule that Q9 touches. The file does not change.
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md) and [`judge.md`](../../../.claude/skills/trial/judge.md): define `spec-change: yes`, a charge that goes to the user for a ruling. An override is such a charge that the owner has already ruled on (Q7). The files do not change.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches, so the tier is low.
- [`factory/dashboard/pack.mjs`](../../../factory/dashboard/pack.mjs): `question()` renders one `questions.md` entry and builds its chips. The `bold()` helper inside it finds the `**Answer:**` paragraph, and the label is found the same way.
- [`factory/dashboard/pack.test.mjs`](../../../factory/dashboard/pack.test.mjs): the `qhtml` and `questions` helpers render a `questions.md` text and split it into entries. Run it with `pnpm --dir factory/dashboard test`. The gate does not run it.
- [`factory/dashboard/CONTRACT.md`](../../../factory/dashboard/CONTRACT.md): states the markup `pack.mjs` gives the Svelte side. *Chips* gains the `blocking` chip.
- [`factory/dashboard/src/app.css`](../../../factory/dashboard/src/app.css): already has `.chip-red`, so the chip needs no new style.
- [`AGENTS.md`](../../../AGENTS.md): *Factory* says "Low risk merges itself". *Compatibility* is about data the app stores and does not apply to job files.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the three area pages the job updates.
- [`GLOSSARY.md`](../../../GLOSSARY.md): product terms only. It has no factory terms and does not change.

## Wiki pages

- `docs/wiki/factory/stages.md`: enrich passes with no blocking question open, the builder takes the defaults, the override goes back to build, the two ways on at the enrich cap, and when a low tier PR with defaults waits
- `docs/wiki/factory/pack.md`: the `**Blocking:**` and `**Taken for the build:**` lines of `questions.md`, `### Defaults taken` in `build.md`, and `blocking_questions` in `state.md`
- `docs/wiki/factory/dashboard.md`: the `blocking` chip on open blocking questions

## Glossary

[`GLOSSARY.md`](../../../GLOSSARY.md) holds product terms and none of these. *Foreman*, *pack* and *trial* come from ADR 0004 and the factory skill.

| Word | Meaning |
|---|---|
| Owner | The person who answers the factory's questions and approves its merges. The factory skill calls this person the user. |
| Foreman | The session that runs a factory job and talks to the owner (`.claude/skills/factory/SKILL.md`). |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/`. |
| Enrich | The stage where `factory-enrich`, a fresh agent, checks the spec pack before the build. |
| Spec agent | `factory-spec`, the agent that writes `spec.md`, `design.md` and `context.md`. |
| Open question | A `### Q<n>` entry under `## Open` in `questions.md`. It has no `**Answer:**` paragraph. |
| Blocking question | An open question whose answer changes scope, behaviour, stored data or risk. A build without the answer could build the wrong thing. An open question with no label also counts as blocking. |
| Non-blocking question | An open question about wording, defaults or small UI details. The builder can take its recommended option, and a later change is cheap. |
| Label | The line `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` under an open question's heading. |
| Recommended option | The option that an open question's text recommends. |
| Default | The recommended option of a non-blocking question, taken by the builder as the choice for the build because the owner did not answer. |
| Defaults taken | The list of defaults: `### Defaults taken` in a round of `build.md`, and the list of the same name in the PR body. |
| Override | The owner's answer to a defaulted question, given after the build started and before the merge, that differs from the default. |
| Cycle | One run of enrich. A failed cycle is a run that returns `fail`. |
| Cap | `max_rounds` in `.claude/factory/config.md`: the most failed enrich cycles in one set, 3 today. |
| Last cycle | The cycle whose number equals the cap. |
| Fresh set of cycles | The count of cycles starts again at 1. |
| Cut scope question | An open question titled `Cut scope: …?` that enrich writes in the last cycle. It proposes which criteria and parts to drop so that the blocking questions go away. |
| Split question | An open question titled `Split into: …?` that enrich writes when the criteria fall into independent groups. Approving it ends the job and starts child jobs. |
| Charge | A claim against a build that the builder must answer. A blocking charge sends the job back to build. |
| `spec-change: yes` | The mark on a charge whose fix changes the spec. Such a charge needs the owner's ruling. |
| Tier | The job's risk: low, medium or high, from `.claude/skills/trial/risk.md`. |
| Receipt | The five lines at most that a factory agent returns to the foreman. |
| Chip | A small coloured tag in the dashboard, `<span class="chip …">`. |
