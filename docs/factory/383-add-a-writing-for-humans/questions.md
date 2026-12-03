## Open

## Answered

### Q1: Which text does writing-for-humans cover beyond the issue's five kinds?

The issue names README, PR bodies, release notes, wiki pages and GitHub issues. Should the skill also cover factory pack files, commit messages, ADRs and `GLOSSARY.md`?

Answer: all three are in. The skill covers factory pack files (`spec.md`, `questions.md`, `build.md`, trial records and the rest), commit messages, the ADRs in `docs/adr/` and `GLOSSARY.md`, in addition to the issue's five kinds. (user)

### Q2: How is upstream `unslop` vendored?

Upstream `pstack/skills/unslop/SKILL.md` starts with frontmatter (`name: unslop`, `disable-model-invocation: true`) and a short intro.

Answer: copy it verbatim, frontmatter included, as `writing-for-humans/unslop.md`. `SOURCE.md` pins the upstream commit, so an update stays a plain copy. (user)

### Q3: Where does the factory's issue-writing step point at writing-for-humans?

Answer: one line in `.claude/skills/factory/trackers/github.md`, beside *Create* and *Split*, where issue bodies are written. (user)

### Q4: The release notes format conflicts with unslop rules 14 and 16

`.claude/skills/release/SKILL.md` step 5 asks for `- **Short name:** what the user can now do`, a bold label and a colon.

Answer: change the release format to `- **Short name.** What the user can now do.` (rule 16 allows a bold lead-in that ends in a period). Earlier tags stay as they are. (user)
