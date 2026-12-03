---
id: 383
title: Add a writing-for-humans skill and one style rule for all markdown
issue: https://github.com/dhruvsaxena1998/myna/issues/383
created: 2026-12-03
---
# Add a writing-for-humans skill and one style rule for all markdown

## Problem

Agents write most of this repo's markdown: the README, PR bodies, release notes, wiki pages, issues, factory pack files, commit messages, ADRs and the glossary. No file tells them how to write it for a person, so the text carries AI patterns and reads differently from file to file. `writing-for-agents` covers structure for documents an agent reads, but has no style rule either.

## Behaviour

Words used here:

- **The rules**: the numbered rules in `.claude/skills/writing-for-humans/unslop.md`. That file is their single source of truth. No other file repeats a rule's text; a file that needs the rules points to the skill.
- **Pointer**: one line in a file that links to `writing-for-humans/SKILL.md` and says when to use it.
- **Human text**: the nine kinds of text the skill covers (issue #383 and Q1): `README.md`, PR bodies, release notes, wiki pages (`docs/wiki/`), GitHub issues, factory pack files (`docs/factory/<id>-<slug>/`), commit messages, ADRs (`docs/adr/`) and `GLOSSARY.md`.

### The new skill

1. `.claude/skills/writing-for-humans/` holds three files: `SKILL.md`, `unslop.md` and `SOURCE.md`.
2. `unslop.md` is a byte-for-byte copy of upstream `pstack/skills/unslop/SKILL.md` from `github.com/cursor/plugins`, frontmatter included (Q2). Fetch it at the pinned commit:

   ```sh
   SHA=$(gh api 'repos/cursor/plugins/commits?path=pstack/skills/unslop&per_page=1' --jq '.[0].sha')
   gh api "repos/cursor/plugins/contents/pstack/skills/unslop/SKILL.md?ref=$SHA" --jq .content | base64 -d
   ```

   When this spec was written the sha was `2f87c854fe3e2fcda44ca86b46ede35aad3c46b7` and the upstream folder held only `SKILL.md`. Use the sha the first command returns on the day of the build.
3. `SOURCE.md` follows the layout of `.claude/skills/writing-for-agents/SOURCE.md`:
   - *From*: `cursor/plugins`, the path `pstack/skills/unslop/SKILL.md`, and the full 40-character commit sha.
   - *License*: MIT, copyright (c) 2026 Lauren Tan, with the full text of upstream `pstack/LICENSE` under `## License`.
   - It says which file is vendored: only `unslop.md`. `SKILL.md` and `SOURCE.md` are this repo's own.
   - *Local changes*: the file is renamed from `SKILL.md` to `unslop.md`; its content has no changes.
   - *To update*: copy the new upstream `SKILL.md` over `unslop.md` and change the sha.
4. `SKILL.md` is this repo's own file, written with `writing-for-agents`. It holds:
   - Frontmatter `name: writing-for-humans` and a `description` that names all nine kinds of human text, so the skill is reached for each one.
   - The sentence `Write in ASD-STE100.`, exactly.
   - An instruction to apply every rule in [`unslop.md`](unslop.md), with a link to it. Rule numbers are stable ids with gaps; cite a rule by its number.
   - One statement on fixed formats: a format that another file fixes stays as that file gives it, and the rules apply to the words written inside it. The fixed formats are the `pr` template (as step 6 leaves it), the pack file fields and the `events.md` line in `format.md`, the release notes layout in `release` step 5, and a commit subject prefix such as `chore:`.
   - No copy of any rule's text.

### The line in `writing-for-agents`

5. `.claude/skills/writing-for-agents/SKILL.md` gains this line, exactly, once, in the opening section before `## Context pointers`:

   ```markdown
   Write in ASD-STE100. Apply the rules in `../writing-for-humans/unslop.md`.
   ```

   Its `SOURCE.md` *Local changes* list gains one bullet that quotes the line. Nothing else in that folder changes.

### Pointers

One pointer per place. Each vendored skill's `SOURCE.md` records its pointer under *Local changes*, quoting the line (`AGENTS.md`, *Factory*).

6. **PR bodies.** `.claude/skills/pr/SKILL.md` gains one pointer in *Sections*, beside "Skip all preambles and keep prose brief". Three lines change to sentence case (Q5, rule 17): in the template, `## Merge Danger` becomes `## Merge danger` and `**Blast Radius:**` becomes `**Blast radius:**`; in *Sections*, `### Merge Danger` becomes `### Merge danger`. The rest of the template stays, with the `**Before:**`, `**After:**` and `**Door:**` labels. `pr/SOURCE.md` *Local changes* gains two bullets: one quotes the pointer, one names the three sentence case lines. The factory's PR step (factory `SKILL.md` step 6.2) already writes the body with the `pr` skill, so it reaches the rules through this pointer and gets no line of its own.
7. **Release notes.** `.claude/skills/release/SKILL.md` step 5 changes in three ways:
   - It gains one pointer.
   - The bullet format becomes `- **Short name.** What the user can now do, in plain words.` (Q4). The rest of that bullet line (no ticket numbers, file names or internals) stays.
   - The sentence "Keep the house style of the last tag" is reworded so that it asks only for the last tag's section layout, and says the bullet format given in step 5 wins over the bullets of an earlier tag. Tags made before this job still use `**Short name:**`; a release made after it must not copy that.
8. **GitHub issues.** `.claude/skills/factory/trackers/github.md` gains one pointer below the operations table, beside the "Issue bodies are public" paragraph. It names the *Create from free text* and *Split into child jobs* rows as the places where an issue body is written (Q3).
9. **Factory pack files.** `.claude/skills/factory/format.md` gains one pointer in the *Pack* section, below the table of pack files. It says that the prose of every pack file follows `writing-for-humans`, and that the formats on that page (frontmatter, headings, `Answer:`, the `events.md` line) stay as written. No factory agent file under `.claude/agents/` and no other factory file gains a pointer. The foreman, `factory-spec` and `factory-enrich` read `format.md`. `factory-builder` and `/trial` don't read it; they reach the skill through the `AGENTS.md` map (step 11), which names factory pack files.
10. **ADRs and `GLOSSARY.md`.** `.claude/skills/domain-modeling/SKILL.md` gains one pointer, in *During the session* or directly above it, that covers both the glossary and ADRs. `domain-modeling/SOURCE.md` records the change. `ADR-FORMAT.md` and `GLOSSARY-FORMAT.md` don't change.
11. **`AGENTS.md`.** *Agent skills* gains a `### Writing` subsection with at most three non-blank lines below its heading. It is the map for all writing and the only pointer for commit messages, `README.md` and wiki pages:
    - Human text, with the nine kinds named, uses `.claude/skills/writing-for-humans/SKILL.md`.
    - A document an agent reads (a skill, `AGENTS.md`, `CLAUDE.md`, an agent definition) uses `.claude/skills/writing-for-agents/SKILL.md`.

### What stays

12. No existing document is rewritten to the rules. The only edits to existing files are the lines named in steps 5 to 11.
13. The job changes no code, so the local gate is skipped and `build.md` says so (factory `SKILL.md`, *Jobs that change no code*). Nothing is published and nothing needs `waiting: apply`.
14. `README.md` doesn't change: the app gains no user-visible feature.
15. The text this job itself writes (the new `SKILL.md`, the pointers, `build.md`, the PR body) follows the rules.

## Acceptance criteria

Each one is checked in the worktree with `diff`, `grep` or `git diff main...HEAD`.

- **AC1** `.claude/skills/writing-for-humans/` holds exactly `SKILL.md`, `unslop.md` and `SOURCE.md`.
- **AC2** `SOURCE.md` names a 40-character commit sha of `cursor/plugins`. `unslop.md` is identical, by `diff`, to `pstack/skills/unslop/SKILL.md` fetched at that sha, and starts with the frontmatter `name: unslop`.
- **AC3** `writing-for-humans/SOURCE.md` has: a *From* line with the repo, the path and the sha; "MIT" and "Copyright (c) 2026 Lauren Tan"; a *Local changes* entry for the rename; update instructions; and under `## License` a text identical to upstream `pstack/LICENSE`.
- **AC4** `writing-for-humans/SKILL.md` has frontmatter `name: writing-for-humans`, and its `description` names all nine kinds of human text: README, PR bodies, release notes, wiki pages, GitHub issues, factory pack files, commit messages, ADRs, `GLOSSARY.md`.
- **AC5** `writing-for-humans/SKILL.md` contains the exact sentence `Write in ASD-STE100.`, a markdown link to `unslop.md`, and the statement on fixed formats from step 4.
- **AC6** No file in the repo other than `writing-for-humans/unslop.md` contains the text of a rule. Check: `grep -rn 'No AI vocabulary\|No vague attributions\|Sentence case headings' .claude AGENTS.md` matches only `unslop.md`.
- **AC7** `writing-for-agents/SKILL.md` contains the line ``Write in ASD-STE100. Apply the rules in `../writing-for-humans/unslop.md`.`` exactly once, before `## Context pointers`. `git diff main...HEAD` for that file shows only added lines for it.
- **AC8** `writing-for-agents/SOURCE.md` *Local changes* has a new bullet that quotes the line of AC7. The path `../writing-for-humans/unslop.md` resolves from `.claude/skills/writing-for-agents/`.
- **AC9** `pr/SKILL.md` has exactly one link to `../writing-for-humans/SKILL.md`, in *Sections*. `git diff main...HEAD` for that file shows, apart from the pointer line, only three changed lines: `## Merge danger` and `**Blast radius:**` in the template block (the first fenced block) and the heading `### Merge danger`. `grep -c 'Merge Danger\|Blast Radius' .claude/skills/pr/SKILL.md` returns 0. `pr/SOURCE.md` *Local changes* records the pointer and the sentence case change.
- **AC10** `release/SKILL.md` step 5 has exactly one link to `../writing-for-humans/SKILL.md` and the bullet format `- **Short name.** What the user can now do, in plain words.`. The string `**Short name:**` is no longer in the file.
- **AC11** `release/SKILL.md` step 5 no longer says "Keep the house style of the last tag". The new sentence limits what is taken from the last tag to its section layout and says the step's bullet format wins. Steps 1 to 4 and 6 to 9 have no diff.
- **AC12** `factory/trackers/github.md` has exactly one link to `writing-for-humans/SKILL.md`, outside the table, and that line names *Create from free text* and *Split into child jobs*. The table rows have no diff.
- **AC13** `factory/format.md` has exactly one link to `writing-for-humans/SKILL.md`, in the *Pack* section. The line says the formats on the page stay. No table row, frontmatter block or `events.md` rule on the page has a diff.
- **AC14** `domain-modeling/SKILL.md` has exactly one link to `../writing-for-humans/SKILL.md`, on a line that names both `GLOSSARY.md` and ADRs. `domain-modeling/SOURCE.md` *Local changes* records it. `ADR-FORMAT.md` and `GLOSSARY-FORMAT.md` have no diff.
- **AC15** `AGENTS.md` has a `### Writing` subsection under *Agent skills*, with at most three non-blank lines below the heading. It names the nine kinds of human text with the path of `writing-for-humans/SKILL.md`, and documents for agents with the path of `writing-for-agents/SKILL.md`. No other part of `AGENTS.md` has a diff.
- **AC16** Every link and path that this job adds resolves to a file that exists in the worktree.
- **AC17** `git diff --name-only main...HEAD` lists only: the three new files; `writing-for-agents/SKILL.md` and `SOURCE.md`; `pr/SKILL.md` and `SOURCE.md`; `domain-modeling/SKILL.md` and `SOURCE.md`; `release/SKILL.md`; `factory/trackers/github.md`; `factory/format.md`; `AGENTS.md`; and files in this job's pack. No file under `docs/wiki/`, `docs/adr/`, `README.md`, `GLOSSARY.md`, `src/`, `src-tauri/` or another job's pack is in the list.
- **AC18** `build.md` says the gate was skipped and why (step 13).
- **AC19** The new `writing-for-humans/SKILL.md` and every line this job adds to another file break none of the rules. Check by reading each added line against `unslop.md`; at the least, `git diff main...HEAD -- .claude AGENTS.md | grep '^+' | grep -n '—\|–'` returns no line (rule 13; upstream `unslop.md` has no such character at the sha of step 2).

## Out of scope

- Rewriting existing docs, wiki pages, ADRs, the glossary, earlier pack files, earlier tags or the README to the rules (issue #383).
- Any change to the content of `unslop.md`, or a local rule added to it. A rule this repo wants changed is a later job.
- Pointers in other vendored skills that write issues or docs (`to-tickets`, `to-spec`, `wayfinder`, `research`, `prototype`) and in `docs/agents/issue-tracker.md`. The `AGENTS.md` map covers them (Q3 names one place for issues).
- A pointer in the factory agent files (`.claude/agents/factory-*.md`) or in factory `SKILL.md`.
- A lint, hook or test that enforces the rules.
- Any change to the pack file formats or the dashboard.
- Any change to the PR template other than the two sentence case lines of step 6 (Q5).
- Text inside the app (`src/`, `src-tauri/`, `extension/`).

## Expected risk

No *High* or *Medium* row of `.claude/skills/trial/risk.md` matches. The diff is skill files, `AGENTS.md` and this pack: docs only. `release/SKILL.md` is edited, but only its notes format; `scripts/release.sh`, the update feed and the install path (*Permissions & signing*) are not touched.

Tier: **low**. Roster: architecture, security, evidence. No `.svelte`, `src/routes/` or `extension/` file changes, so ui and ux stay off.
