---
id: 404
title: Vendor the wayfinder skills, refuse decision tickets at intake, remove --yolo
issue: https://github.com/dhruvsaxena1998/myna/issues/404
created: 2026-12-03
---

## Problem

The factory's map (#400) plans to route requests with unclear scope through `/wayfinder`, but `wayfinder`, `to-spec` and `to-tickets` exist only as a plugin installed on the owner's machine, while ADR 0004 says every skill the factory needs is vendored. Intake refuses a `wontfix` issue but accepts one labelled `wayfinder:*`, so a decision ticket or a map could be specced and built as if it were code. `--yolo` lets a job skip the interview and the high-risk stop, which #400 rules out: every job clears its spec and plan before building.

## Behaviour

This job changes skill files only. No app code changes.

1. **Three vendored skills.** `.claude/skills/wayfinder/`, `.claude/skills/to-spec/` and `.claude/skills/to-tickets/` exist in the repo. Each holds the upstream `SKILL.md` from `mattpocock-skills` 1.3.1, unedited, and a `SOURCE.md`. The upstream `agents/openai.yaml` is not copied. Because `disable-model-invocation: true` stays in each frontmatter, the skills run only when the owner types `/wayfinder`, `/to-spec` or `/to-tickets`.
   - Upstream copies on this machine: `~/.claude/plugins/cache/claude-plugins-official/mattpocock-skills/1.3.1/skills/engineering/{wayfinder,to-spec,to-tickets}/`.
   - Each `SOURCE.md` is the same text as `.claude/skills/research/SOURCE.md`: same source, version, license and the one local change (removed `agents/openai.yaml`).
2. **Intake refuses decision tickets.** The owner types `/factory <issue>`. In intake step 1.1 of `.claude/skills/factory/SKILL.md`, after resolving the issue, the foreman checks its labels. If any label starts with `wayfinder:` (`wayfinder:map`, `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`), the foreman stops and tells the owner in chat that the issue is a wayfinder map or decision ticket and to resolve it with `/wayfinder`. This is the same kind of stop as the existing `wontfix` one, which stays.
   - The refusal comes before step 1.2, so no worktree, `state.md`, pack or `in-factory` label exists, and the foreman writes nothing to the tracker (no label, no comment).
   - Other labels on the issue don't change the outcome: an issue labelled `ready-for-human` and `wayfinder:task` is refused. So is a closed one.
3. **`--yolo` is gone.** `.claude/skills/factory/SKILL.md` no longer mentions it. Every job runs the interview in step 2, and every job whose `spec.md` expects high risk stops with `waiting: high-risk-start` in step 3. `--model` is unchanged.

## Acceptance criteria

Each is checked by reading the files or running the command given, from the worktree root. `<up>` is the upstream folder named in *Behaviour* 1; `<s>` is each of `wayfinder`, `to-spec`, `to-tickets`.

**Vendored skills**

- **AC1**: `ls -A .claude/skills/<s>` lists exactly `SKILL.md` and `SOURCE.md`, for each of the three skills. There is no `agents/` folder.
- **AC2**: `cmp <up>/<s>/SKILL.md .claude/skills/<s>/SKILL.md` reports no difference, for each of the three skills.
- **AC3**: The frontmatter of each `.claude/skills/<s>/SKILL.md` contains the line `disable-model-invocation: true`.
- **AC4**: `cmp .claude/skills/research/SOURCE.md .claude/skills/<s>/SOURCE.md` reports no difference, for each of the three skills.
- **AC5**: `git diff main --stat -- .claude/skills` lists only files under `.claude/skills/wayfinder/`, `.claude/skills/to-spec/`, `.claude/skills/to-tickets/`, and `.claude/skills/factory/SKILL.md`. No other vendored skill changes.

**Intake refusal** (all in `.claude/skills/factory/SKILL.md`, section *1. Intake*)

- **AC6**: Step 1.1 says that when the resolved issue carries any label starting with `wayfinder:`, the foreman stops and tells the owner to resolve the issue with `/wayfinder`.
- **AC7**: The rule in AC6 covers `wayfinder:map` as well as the four ticket types: it is written as a prefix or names the map, and makes no exception for it.
- **AC8**: The rule in AC6 is in step 1.1, before the step that creates the worktree, and the text says the foreman writes nothing to the tracker on a refusal (no label, no comment).
- **AC9**: Step 1.1 still says that a `wontfix` issue stops the job.

**`--yolo` removed** (all in `.claude/skills/factory/SKILL.md`)

- **AC10**: `git grep -i yolo -- .claude` prints nothing.
- **AC11**: The frontmatter line is exactly `argument-hint: "<request | issue> [--model stage=model] | <id> | approve <id> | status"`.
- **AC12**: The `Flags:` line under *Commands* still says `--model <stage>=<model>` (repeatable) beats the router, and names no other flag.
- **AC13**: Section *2. Spec: interview* has no sentence about skipping the interview. The paragraph that starts "Then start `factory-spec`" (it says the spec agent writes `spec.md` and `context.md`) is unchanged.
- **AC14**: Section *3. Enrich* says that if `spec.md` expects high risk, the foreman sets `waiting: high-risk-start` and asks the user to confirm before building, with no condition on a flag. The rest of that paragraph (tracker *Spec passed*, the second `factory-router` run, applying `--model` flags) is unchanged.

**Records stay**

- **AC15**: `git diff main --stat -- docs/factory` lists only files under `docs/factory/404-vendor-the-wayfinder-skills-refuse/`. Past packs that mention `--yolo` are not edited.

## Out of scope

- Any edit to the text of the three vendored `SKILL.md` files, including their pointers to `/setup-matt-pocock-skills` (Q1: the repo's behaviour lives in `docs/agents/issue-tracker.md`).
- Routing a request to a map, a `map` stage, `waiting: map`, or resuming a mapped job: later tickets of #400. They may relax the refusal of `wayfinder:map` (Q2).
- Writing a label or comment on a refused issue (Q3).
- Changes to `.claude/skills/factory/trackers/*.md`, `format.md`, the `factory-*` agents, the dashboard, `docs/agents/issue-tracker.md` or `docs/agents/triage-labels.md`.
- Mentions of `--yolo` outside `.claude/` (past packs in `docs/factory/`, an unrelated "YOLO" in `docs/wiki/local-ai/research/14-acp-research.md`).
- Removing the plugin's copies from the owner's machine.

## Expected risk

Tier **low**. The diff touches only markdown under `.claude/skills/` and this pack, which matches no High or Medium row of `.claude/skills/trial/risk.md` and falls under *Low: everything else (docs)*. No `.svelte`, `src/routes/` or `extension/` file changes, so no ui or ux prosecutor.

No code changes, so this is a job under *Jobs that change no code* in the factory skill: the gate is skipped and says so. Nothing is published or deleted outside the repo, so no `waiting: apply` stop is needed.
