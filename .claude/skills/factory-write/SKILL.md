---
name: factory-write
description: Style rules for any text you write. Use when you write or edit a README, PR body, commit message, release notes, wiki page, issue, ADR, GLOSSARY.md, factory pack file, skill, AGENTS.md or agent definition.
---

# Write

1. **Name the reader.** A person reads a README, a PR body, a commit message, release notes, a wiki page, an issue, an ADR, `GLOSSARY.md`, `CODE_STANDARDS.md` or a factory pack file. An agent reads a skill, `AGENTS.md`, `CLAUDE.md` or an agent definition.
2. **Load the reader's file.** For a person, nothing more. For an agent, [agents.md](agents.md); for a skill, also [skills.md](skills.md). For a PR body, [pr.md](pr.md).
3. **Write in plain technical English** (ASD-STE100): short sentences, one meaning per word, active voice, the words the reader already uses. Use `GLOSSARY.md`'s words for this project's things.
4. **Keep fixed formats.** A format another file fixes keeps its form, and these rules apply only to the words inside it: the PR template in [pr.md](pr.md), the pack fields and the `events.md` line in `.claude/skills/factory/format.md`, the release notes layout in `.claude/skills/release/SKILL.md`, a commit subject prefix such as `chore:`.
5. **Check every line** against [style.md](style.md) and rewrite each line that breaks a rule. Cite a rule by its number ("rule 13").

Done when: every line you wrote passes each rule of `style.md`, and the reader's file was followed.
