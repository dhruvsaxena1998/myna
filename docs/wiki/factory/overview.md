# Factory overview

The software factory takes a request or a GitHub issue to a merged PR. This page says what it is for, its commands and its settings. The other area pages cover the [stages](stages.md), the [trial](trial.md), the [dashboard](dashboard.md), the [usage records](usage.md) and the [pack](pack.md).

## How it works today

- `/factory <request | issue>` runs one job through spec, enrich (the spec review), proof, tests first, build, one limited review, PR and merge, each job in its own worktree. ([ADR 0004](../../adr/0004-software-factory.md), [factory skill](../../../.claude/skills/factory/SKILL.md))
- The user's own session is the foreman: it talks to the user and starts every subagent. ([ADR 0004](../../adr/0004-software-factory.md))
- `/factory <id>` continues a job, and `/factory approve <id>` merges a medium or high PR after the owner's review. ([factory skill, *Commands*](../../../.claude/skills/factory/SKILL.md))
- `/factory status` shows one line per job, and `/factory status <id>` makes one job's files and wiki pages agree with what is true now. ([factory skill, *Status of one job*](../../../.claude/skills/factory/commands/status.md), [#443 Q14](../../factory/443-wiki-as-knowledge-base/questions.md))
- `/factory ask <query>` answers a "what", "why" or "why not" question from the wiki and its links, with sources, and changes no file. ([factory skill, *Ask*](../../../.claude/skills/factory/commands/ask.md), [#443 Q4, Q11](../../factory/443-wiki-as-knowledge-base/questions.md))
- GitHub Issues is the only tracker. The job id is the issue number. ([ADR 0004](../../adr/0004-software-factory.md), [#258 Q10](../../factory/258-move-scratch-tracker-to-github/questions.md), [#424 Q2](../../factory/424-make-scratch-a-per-worktree/questions.md))
- `.claude/factory/config.md` holds the tracker, the dashboard ports, the models per stage, the gate and the merge rules. ([config.md](../../../.claude/factory/config.md))
- One person's overrides go in `.claude/factory/config.local.md` in the main checkout. It is gitignored, and it replaces keys and table rows of `config.md`. ([config.md, *Local overrides*](../../../.claude/factory/config.md), [#429 spec](../../factory/429-factory-rules-file-overrides-defaults/spec.md))
- A model for a stage comes from the `--model` flag first, then the local config, then the default in `config.md`. There is no router since [#525](https://github.com/dhruvsaxena1998/myna/issues/525). ([config.md, *Models*](../../../.claude/factory/config.md), [#525](https://github.com/dhruvsaxena1998/myna/issues/525))
- The factory runs on seven skills of our own: `factory-understand`, `factory-prove`, `factory-test`, `factory-build`, `factory-review`, `factory-write` and `factory-plan`. Each one distills borrowed skills; its `SOURCES.md` credits them and maps every rule to where it went or why it was dropped. Only `security-audit` stays vendored, started by hand. ([`.claude/skills/`](../../../.claude/skills/))
- The factory skill loads in parts: `SKILL.md` holds the commands and the rules for every step, and each stage's rules are in `stages/`, read when the job enters that stage. The job file formats are in `format.md` plus one file per pack file in `formats/`, so each agent reads only the formats of the files it writes. ([factory skill](../../../.claude/skills/factory/SKILL.md), [format.md](../../../.claude/skills/factory/format.md))
- All text follows the `factory-write` skill: plain English and the style rules for everyone, plus a file for agent documents and one for PR bodies. It replaced `writing-for-humans`, `writing-for-agents` and `pr`, and its `SOURCES.md` shows where each of their rules went. ([factory-write](../../../.claude/skills/factory-write/SKILL.md))
- The design agreed on the first day is in [design.md](design.md). It is history, and some of its statements are no longer true. ([#443 Q13](../../factory/443-wiki-as-knowledge-base/questions.md))

### Requirements

- A job that needs the user stops and waits. A subagent never asks the user. ([ADR 0004](../../adr/0004-software-factory.md))
- The factory never works around a refused permission. ([ADR 0004](../../adr/0004-software-factory.md))
- `/factory ask` reads only: no file, commit, issue, worktree or job, and no dashboard. ([#443 Q11](../../factory/443-wiki-as-knowledge-base/questions.md), [#443 spec](../../factory/443-wiki-as-knowledge-base/spec.md))
- The local config changes only what `config.md` holds, not the skill's other rules. ([#429 Q3](../../factory/429-factory-rules-file-overrides-defaults/questions.md))

### Decisions

- **A skill and subagents run the factory.** Why: the interview, open questions and spec changes need the user during a job, and subagents can't talk to the user. Why not a Workflow script or background `claude -p` processes: neither can talk to the user. ([ADR 0004](../../adr/0004-software-factory.md))
- **GitHub Issues is the tracker.** Why: any agent can read the issues, and one number names the issue, the branch and the pack. Why not the local scratch tracker: it lived on one machine. ([#258 spec](../../factory/258-move-scratch-tracker-to-github/spec.md), [#424 Q2](../../factory/424-make-scratch-a-per-worktree/questions.md))
- **Local overrides live in a gitignored file next to `config.md`.** Why: `config.md` is shared, so a change to it changes the factory for everyone. ([#429 Q1, Q2](../../factory/429-factory-rules-file-overrides-defaults/questions.md))
- **A model row in the local config sets its stage.** Why: only the person's own `--model` flag should beat it. ([#525](https://github.com/dhruvsaxena1998/myna/issues/525))
- **No router.** Why: it was a whole agent run to choose between two models per stage, and the defaults held for almost every job. ([#525](https://github.com/dhruvsaxena1998/myna/issues/525))
- **Every reader uses the main checkout's local config.** Why: one copy, and an edit reaches running jobs. Why not a copy per worktree: the copies would drift. ([#429 Q11](../../factory/429-factory-rules-file-overrides-defaults/questions.md))
- **Vendored skills keep the upstream text.** Why: an update stays a plain copy, and repo rules live in `docs/agents/`. ([#404 Q1](../../factory/404-vendor-the-wayfinder-skills-refuse/questions.md), [#383 Q2](../../factory/383-add-a-writing-for-humans/questions.md))
- **The writing rules live in one skill, and other files point to it.** Why: one place to change a rule. Why not a copy in each file: copies drift. ([#383 spec](../../factory/383-add-a-writing-for-humans/spec.md), [#383 Q7](../../factory/383-add-a-writing-for-humans/questions.md))
- **Our skills distill the skills they come from, with a coverage table.** Why: a copy of each skill loaded overlapping rules in every session; one skill with files per reader loads only what the text needs. Why not keep the vendored copies: their rules already live in ours, and `SOURCES.md` keeps the link and commit to compare updates. ([factory-write](../../../.claude/skills/factory-write/SKILL.md))
- **The wiki is the knowledge base, and `/factory ask` answers from it.** Why: a reader learns how the factory works today without a search through many packs. Why not let `ask` edit the wiki: its edits would get no review. ([#443 Q1, Q4, Q11](../../factory/443-wiki-as-knowledge-base/questions.md))
