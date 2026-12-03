# Verify

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `ls -A .claude/skills/<s>` | each of 3 lists exactly `SKILL.md SOURCE.md`, no agents/ | pass |
| AC2 | `cmp <up>/<s>/SKILL.md ...` | silent for 3; mutation (appended line to to-spec) → cmp differs, restored → silent | pass |
| AC3 | `head -6 SKILL.md \| grep '^disable-model-invocation: true$'` | line 4 in all 3 | pass |
| AC4 | `cmp research/SOURCE.md <s>/SOURCE.md` | silent for 3 | pass |
| AC5 | `git diff <merge-base> --stat -- .claude/skills` | 7 files: 3x2 vendored + factory/SKILL.md only | pass |
| AC6 | read step 1.1 in diff | "any label starting with `wayfinder:` ... stop ... tell the user ... resolve with `/wayfinder`" | pass |
| AC7 | read step 1.1 | prefix rule, `wayfinder:map` named, no exception | pass |
| AC8 | read step 1.1 vs 1.2 | rule is in 1.1, worktree is 1.2; "write nothing to the tracker (no label, no comment)" | pass |
| AC9 | read step 1.1 | "If it's `wontfix`, stop and say so." retained | pass |
| AC10 | `git grep -i yolo -- .claude` | no output, rc=1; mutation (appended "yolo") → printed, restored → none | pass |
| AC11 | `grep -n '^argument-hint'` | exact line matches spec | pass |
| AC12 | `grep -n 'Flags:'` | "Flags: `--model <stage>=<model>` (repeatable) beats the router." only | pass |
| AC13 | diff of section 2 | only the "With `--yolo`, skip the interview" paragraph removed; "Then start `factory-spec`..." unchanged | pass |
| AC14 | diff of section 3 | only "and there's no `--yolo`" removed; rest unchanged | pass |
| AC15 | `git diff <merge-base> --stat -- docs/factory` | only 5 files under docs/factory/404-vendor-the-wayfinder-skills-refuse/ | pass |
