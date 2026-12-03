# Verify

## Round 1

Tests: `node --test tests/factory-resume.node-test.mjs` passes 8/8. Bite checks were run on a copy of the script and test in /tmp (no tracked file touched).

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | SKILL.md `## Handoff`, "When" bullet | read: boundary defined, whole-file replace, after state/events/commit, not for done/abandoned | pass |
| AC2 | SKILL.md `## Handoff`, "What" bullet | read: three kinds, only what pack/state/issue lack, refresh drops recorded items | pass |
| AC3 | SKILL.md "Nothing waits on it" | read; `grep "waiting: handoff"` in factory/ finds nothing; only `/clear` mentions describe the hook, none asks the user to run it | pass |
| AC4 | SKILL.md Handoff "Delete it", step 7.5, Abandoning, split (step 3) | read diff | pass |
| AC5 | SKILL.md "Local only" | read | pass |
| AC6 | Commands table row, Handoff "Read it" | read diff | pass |
| AC7 | SKILL.md "After a compaction or `/clear`" | read | pass |
| AC8 | format.md Ids row + `## Handoff` section | read diff | pass |
| AC9 | format.md diff touches no `waiting` list | diff has no change to the example's waiting values | pass |
| AC10 | `.claude/settings.json`, `git ls-files -s` | JSON parses; one SessionStart entry, matcher `compact\|clear`, quoted `"${CLAUDE_PROJECT_DIR}/.claude/hooks/factory-resume.sh"`; no deleted lines (permissions unchanged); mode 100755 | pass |
| AC11 | `AC11: an active job with a handoff...` | test green; mutation removing the handoff append not caught by AC11 itself but AC12 goes red | pass |
| AC12 | `AC12: without a handoff...` | mutated `[ -f handoff ] &&` away -> red, restored -> green | pass |
| AC13 | `AC13: done and abandoned...` | mutated stage filter to include done -> red; mutated sort to plain `sort` -> red | pass |
| AC14 | `AC14: no active job...` | mutated stage filter -> red | pass |
| AC15 | `AC15: the output never holds the title...` | green; the script never reads title or file bodies (code read) | pass |
| AC16 | `AC16: from a linked worktree...` | mutated main lookup to project dir -> red | pass |
| AC17 | ran `scripts/worktree-setup.sh` in a /tmp linked worktree | printed `local files: copied 1`; worktree has `state.md` only (mise step then fails, as the spec allows) | pass |
| AC18 | ran the `pre-remove` command (from wt.toml) in /tmp | main checkout got `8/state.md`, not `8/handoff.md`; command keeps `--update` and `--exclude node_modules` | pass |
| AC19 | `git diff --name-only 5f94c28..HEAD` | only the listed files plus the pack; nothing under `factory/dashboard/`; `git check-ignore .scratch/factory/403/handoff.md` succeeds, `.gitignore` unchanged | pass |
| AC20 | `AC20: trailing comments and surrounding quotes...` | mutated away the comment strip -> red | pass |
| AC21 | `AC21: a job with an unsafe slug...` | removed the slug check -> red; removed the worktree check -> red | pass |

Manual checklists: none.

## Round 2

Round 2 diff (`8b34dd3..HEAD`, outside the pack) touches only `.claude/hooks/factory-resume.sh` and `tests/factory-resume.node-test.mjs`. `pnpm test:unit`: 17 pass, 0 fail (hook tests now 10). Bite checks on /tmp copies: removing the worktree-membership check fails AC21 and AC22; removing the folder-equals-id check fails AC23.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1-AC9 | SKILL.md, format.md | unchanged, round 1 | pass |
| AC10 | settings.json | unchanged, round 1 | pass |
| AC11 | `AC11` test | green in `pnpm test:unit`; its pack-path assertion was tightened to the repo's own path | pass |
| AC12 | `AC12` test | green; unchanged, round 1 mutation | pass |
| AC13 | `AC13` test | green; unchanged, round 1 | pass |
| AC14 | `AC14` test | green; unchanged, round 1 | pass |
| AC15 | `AC15` test | green; script still reads no title or body | pass |
| AC16 | `AC16` test | green; the main lookup now keeps the full worktree list, still first entry | pass |
| AC17, AC18, AC19 | worktree-setup, wt.toml, file list | unchanged, round 1 | pass |
| AC20 | `AC20` test | green; unchanged, round 1 | pass |
| AC21 | `AC21` test | green; worktree-check mutant fails it | pass |
| AC22 | `AC22` test (worktree not git's is dropped; `@` plus space listed) | green; mutant without the membership check fails; hand run in /private/tmp/ev3 | pass |
| AC23 | `AC23` test (folder not named its id dropped) | green; mutant without the check fails; hand run | pass |

Manual checklists: none.
