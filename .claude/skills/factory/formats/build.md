# Rounds

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

`build.md` and `verify.md` hold every round under `## Round <n>`, round 1 included. The newest round comes first in the file: a new round goes above the earlier ones.

A build round has these `###` entries, in this order:

- `### What changed`: one line per file or group.
- `### Defaults taken` (from #455 to #521 only): one line per open question whose recommended option the builder took, or `None.` A round from #521 on has no such entry.
- `### Oath` (before #524 only): the answers to `.claude/skills/trial/oath.md`.
- `### Gate`: one line per check (pass or fail, duration), the last lines of each check's output, and the test counts before and after.
- `### Left running`: every process the builder left running, or `None.`
