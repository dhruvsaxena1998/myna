# Issue tracker: GitHub Issues

Issues and specs for this repo live in its GitHub Issues (`dhruvsaxena1998/myna`). Use `gh`. Issue bodies are public: never paste local paths, secrets or anything private.

Product docs, decisions and research notes live in [`docs/wiki/`](../wiki/README.md); ADRs in `docs/adr/`.

## Conventions

- **A feature is a milestone.** Story features are titled `NN · Name`; others by their name (`Refactor: …`, `Stats for nerds`).
- **Its spec or map is the milestone's parent issue.** Its body is the spec or map. When a feature has both, the spec is the parent and the map a closed child, `Part of` it. The parent is in its milestone.
- **A ticket is an issue** in that milestone, its body starting `Part of #<parent>`. One issue per ticket, never a combined tickets issue.
- **Status is a label**: a triage role from `triage-labels.md`. An issue closed as done carries no triage label.
- **Comments are issue comments.**
- Lists need `--limit 500`: `gh issue list` returns 30 by default.

## When a skill says "publish to the issue tracker"

`gh issue create --title "<title>" --body-file <file> --milestone "<milestone>" --label <role>`. Create the milestone first when it's a new feature: `gh api repos/{owner}/{repo}/milestones -f title="<name>"`.

## When a skill says "fetch the relevant ticket"

`gh issue view <n> --comments`. The user will normally pass the issue number.

## Wayfinding operations

Used by `/factory-plan` (`.claude/skills/factory-plan/`, which replaced `/wayfinder`). The labels keep the `wayfinder:` names. The **map** is an issue with one **child** issue per ticket, all in one milestone.

- **Map**: `gh issue create --title "<effort>" --label wayfinder:map --milestone "<effort>" --body-file map.md` (the Notes / Decisions-so-far / Fog body).
- **Child ticket**: `gh issue create --title "<question>" --label wayfinder:<research|prototype|grilling|task> --milestone "<effort>" --body "Part of #<map>…"`, with the question in the body.
- **Blocking**: a `Blocked by: #<n>, #<n>` line at the top of the body. A ticket is unblocked when every issue it lists is closed.
- **Frontier**: `gh issue list --milestone "<effort>" --state open --limit 500 --json number,title,body,assignees`; take the unblocked, unassigned ones, lowest number first.
- **Claim**: `gh issue edit <n> --add-assignee @me` before any work.
- **Resolve**: `gh issue comment <n> --body-file answer.md` (the answer under an `## Answer` heading), `gh issue close <n> --reason completed`, then `gh issue comment <map> --body "<gist> (#<n>)"` so the map's Decisions-so-far gains a context pointer.
