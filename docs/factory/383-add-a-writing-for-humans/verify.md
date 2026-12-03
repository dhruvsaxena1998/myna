# Verify: 383

Run by the evidence prosecutor in the worktree, range `45c3235..HEAD`. Docs-only job, so every proof is a `diff`, `grep` or `ls` run by hand, not trusted from `build.md`.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `ls .claude/skills/writing-for-humans` | lists exactly SKILL.md, SOURCE.md, unslop.md | pass |
| AC2 | `cmp` against `gh api .../SKILL.md?ref=2f87c854...` | byte-identical; starts `name: unslop`; sha is 40 chars and still the latest upstream commit for the folder | pass |
| AC3 | SOURCE.md read; license `diff` against upstream `pstack/LICENSE` at the sha | From line, MIT, "Copyright (c) 2026 Lauren Tan", rename entry, update line present; license text identical | pass |
| AC4 | SKILL.md frontmatter | `name: writing-for-humans`; description names all nine kinds | pass |
| AC5 | SKILL.md read | has `Write in ASD-STE100.`, link to `unslop.md`, fixed-formats statement with the four formats | pass |
| AC6 | `grep -rn 'No AI vocabulary\|No vague attributions\|Sentence case headings' .claude AGENTS.md` | three hits, all in `unslop.md` | pass |
| AC7 | `git diff` and `grep -n` | the line is added once at line 10, before `## Context pointers` (line 12); only added lines | pass |
| AC8 | diff of SOURCE.md; `ls` of the relative path | bullet quotes the line; `../writing-for-humans/unslop.md` resolves | pass |
| AC9 | `git diff`, `grep -c`, `grep` for the link | one pointer in *Sections*; three sentence case lines only; `Merge Danger\|Blast Radius` count is 0; SOURCE.md has two bullets; one link | pass |
| AC10 | `git diff`, `grep -c` | one link in step 5; new bullet format; `Short name:**` count 0 | pass |
| AC11 | `git diff -U0` | one hunk in step 5; "house style" gone; reworded sentence limits to section layout and says the bullet format below wins; no other step changed | pass |
| AC12 | `git diff` | one link, in a paragraph below the table, naming both rows; table untouched | pass |
| AC13 | `git diff`, `grep -n '^## '` | one link, inside `## Pack`, after the table; says formats stay; no other hunk | pass |
| AC14 | `git diff`, name list | one link naming `GLOSSARY.md` and ADRs, below `## During the session`; SOURCE.md bullet; FORMAT files not in the diff | pass |
| AC15 | `git diff -U1 AGENTS.md` | `### Writing` before `### Worktrees` (under *Agent skills*), two bullet lines, nine kinds and both paths; only that hunk | pass |
| AC16 | `ls` on every added relative link | all resolve (`../pr`, `../factory/format.md`, `../release`, pointers, `unslop.md`) | pass |
| AC17 | `git diff --name-only 45c3235..HEAD` | only the listed skill files, `AGENTS.md` and this pack; nothing under wiki, adr, README, GLOSSARY, src | pass |
| AC18 | `build.md` line 31 | says gate skipped, no code changed, cites *Jobs that change no code* | pass |
| AC19 | dash `grep` on added lines (no hits); read added lines against rules 3, 7, 13, 14, 16, 17, 23, 29 | no em or en dashes; no flagged vocabulary; no breaking line found | pass |

Manual checklists: none.
