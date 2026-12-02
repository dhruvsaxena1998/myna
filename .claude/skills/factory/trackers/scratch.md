# Tracker: local markdown (`.scratch/`)

Issues are markdown files: one folder per feature, `.scratch/<feature>/issues/<NN>-<slug>.md`, numbered from `01`, with a `Status:` line near the top holding a triage role from `docs/agents/triage-labels.md`. A feature's spec is `.scratch/<feature>/spec.md`. Comments go at the bottom of the file under `## Comments`.

| Operation | How |
|---|---|
| Job id | `<feature>-<NN>` |
| Read an issue | read the file |
| Create from free text | ask the user which feature folder it belongs to (or a new one), then write the next `NN` file with `Status: needs-triage` |
| Start | set `Status: in-factory` |
| Spec passed | set `Status: ready-for-agent` |
| Abandoned | set the status back to what it was, and add a `## Comments` line saying why, with a link to the pack |
| Close | after merge, set `Status: done` and add the PR link under `## Comments` |
| Split into child jobs | one new `NN` file per child, each starting `Part of <parent path>` |
| Backlog (dashboard) | every `.scratch/*/issues/*.md` whose status isn't `done` or `wontfix`, grouped by feature folder |

`.scratch/` is gitignored and lives on this machine only; the PR body links the pack in `docs/factory/` instead of the issue file.
