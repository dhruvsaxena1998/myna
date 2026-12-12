# Tracker: GitHub Issues

Issues live in this repo's GitHub Issues. Use `gh`. Triage roles are labels with the names in `docs/agents/triage-labels.md`, plus `in-factory`. If a label is missing, create it once (`gh label create <name>`).

| Operation | How |
|---|---|
| Job id | the issue number |
| Read an issue | `gh issue view <n> --json number,title,body,labels,milestone,comments` |
| Create from free text | `gh issue create --title "<title>" --body "<request, then: Started by /factory>"`; the new number is the job id |
| Start | `gh issue edit <n> --add-label in-factory` |
| Spec passed | `gh issue edit <n> --add-label ready-for-agent --remove-label needs-triage,needs-info` |
| Abandoned | `gh issue edit <n> --remove-label in-factory`, and a comment saying why with a link to the pack |
| Close | the PR body says `Closes #<n>`; merging closes it |
| Phases | Parent: `gh issue create --title "<the effort>" --milestone "<milestone>" --body-file <plan>`, with `## Goal`, `## Phases` (each phase's title, what it makes work, its issue link, *Blocked by*) and `## Shared decisions`; create the milestone first when the issue has none, named after the effort (`docs/agents/issue-tracker.md`). Each later phase: `gh issue create --title "Phase <k>: <title>" --milestone "<milestone>" --label ready-for-agent --body-file <phase>`, its body starting `Part of #<parent>`, then `## What to build`, `## Acceptance criteria` as known so far, `Blocked by: #<n>`. This job's issue: `gh issue edit <n> --title "Phase <k>: <title>" --milestone "<milestone>" --body-file <body>`, with `Part of #<parent>` first and the old body after it. Then edit the parent's `## Phases` with every link. |
| Split into child jobs | one `gh issue create` per child, each body starting `Part of #<n>`, same milestone |
| Cut scope | first `gh issue list --state open --milestone "<milestone>" --search "\"Cut from #<n>\" in:body" --json number,url,body` and keep only the issues whose body starts `Cut from #<n>`; when one is left, an earlier session made it: use its link and create nothing. Otherwise one `gh issue create --label needs-triage` holding the dropped part, its body starting `Cut from #<n>`, same milestone |
| Backlog | `gh issue list --state open --limit 500 --json number,title,labels,milestone,updatedAt` |

Issue bodies are public. Never paste local paths, secrets, or anything from local files (`.scratch/`, `factory/state/`) that the user hasn't seen in the issue text first.

Write each issue body that *Create from free text*, *Phases*, *Split into child jobs* and *Cut scope* make with [`factory-write`](../../factory-write/SKILL.md).
