---
name: factory-plan
description: Break a large or unclear effort into issues. Use to chart or work a map of decision tickets ("wayfinder"), or to split a spec or plan into build tickets ("to tickets").
---

# Plan

The tracker is GitHub Issues, used as `docs/agents/issue-tracker.md` says; the labels are in `docs/agents/triage-labels.md`. Name each issue by its title in what a person reads, with the link inside the name, never a bare `#42`.

1. **Read the source**: the conversation, or the issue with its comments (`gh issue view <n> --comments`). Find what the repo already knows with [`factory-domain`](../factory-domain/SKILL.md), and use the glossary's words.
2. **Pick the mode.** When decisions are still open and the way to the end is unclear, or the effort is too big for one session, chart or work a map: follow [map.md](map.md) and stop here. When the decisions are made (a spec or a settled plan), go on.
3. **Draft tickets as vertical slices.** Each one is a narrow path through every layer it needs (storage, Rust command, Svelte UI, tests), can be shown or checked on its own, and fits one fresh session. A prefactor that makes the change easy comes first. Give each ticket its blockers: the tickets that must be done before it starts. A wide refactor, one mechanical change that breaks callers across the codebase at once, is sequenced by [refactor.md](refactor.md).
4. **Ask the user** with a numbered list: each ticket's title, its blockers, and the behaviour it makes work. Ask whether the size is right, whether each blocker really gates, and what to merge or split. Change it until the user approves.
5. **Publish** one issue per ticket, blockers first, so each `Blocked by` names a real issue. The body: `Part of #<parent>` when the source was an issue, `## What to build` (the behaviour, from the user's side), `## Acceptance criteria` as a checklist, `## Blocked by` (or "None"). Label each `ready-for-agent` unless the user says otherwise. Put no file paths or code in a body; a prototype's snippet that states a decision can stay, trimmed and marked. Leave the parent issue as it is. Work starts at the frontier: the tickets whose blockers are all closed.

Done when: the user approved the breakdown; each ticket is an issue in the milestone with its parent, behaviour, criteria, blockers and label; and the parent issue is unchanged.
