## Open

## Answered

### Q5: Does the `pr` template change to sentence case?

The spec keeps every fixed format and applies the rules only to the words inside it. One fixed format breaks a rule by itself: the `pr` template has the heading `## Merge Danger` and the label `**Blast Radius:**`, and rule 17 asks for sentence case headings. Each PR body written from the template will carry that heading. In Q4 you changed the release format when it broke rules 14 and 16. No file or script in the repo reads these two strings.

- A: change the template to `## Merge danger` and `**Blast radius:**`, and the matching `### Merge Danger` heading in *Sections*. `pr/SOURCE.md` records it as a local change. Step 6, AC9 and *Out of scope* change to allow it.
- B: keep the template as upstream gives it. The spec stays as written, and each PR body keeps a title case heading.

Recommendation: A. It follows your Q4 answer, and it costs three changed lines in a vendored file.

Answer: A. Change the template to sentence case and record it in `pr/SOURCE.md`. (user)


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

### Q6: Do fixed formats keep their form?

The spec says a format that another file fixes stays, and the rules apply to the words inside it. You did not say this word for word.

Answer: yes, for the pack fields, the `events.md` line, the release layout and the commit prefixes. The dashboard parses `Answer:`, the headings and the `events.md` line (`format.md`), and `format.md` allows a change only by adding a field. `release` step 2 reads the `chore:` and `docs:` prefixes. The release layout of step 5 already agrees with the rules after Q4. The `pr` template is the one format that breaks a rule, and it is Q5. (enrich)

### Q7: Does the factory's PR step get its own pointer?

The issue says to point the factory's PR step at the right skill. The spec gives it no line.

Answer: no line of its own. Factory `SKILL.md` step 6.2 says "Write the PR body with the pr skill" and links to it, and the `pr` skill gains the pointer (step 6). A second pointer would repeat the first one (`writing-for-agents`, *single source of truth*). (enrich)

### Q8: Are the pointer places right?

The spec puts the pack pointer in `format.md`, the ADR and glossary pointer in `domain-modeling/SKILL.md`, and covers commit messages, the README, wiki pages and the other vendored issue-writing skills only with the `### Writing` map in `AGENTS.md`.

Answer: yes. `AGENTS.md` is loaded on every turn, so the map reaches each agent, and no skill in the repo writes the README, a wiki page or a commit message as its own job. One claim was wrong and is fixed: the spec said every factory agent reads `format.md`. `factory-builder` and `/trial` don't read it. Step 9 and `context.md` now say that those two reach the skill through the `AGENTS.md` map, which names factory pack files. (enrich)

### Q9: Which criteria had unclear wording?

Answer: two. AC15 and step 11 said "at most three lines" and did not say if the heading and blank lines count. They now say three non-blank lines below the heading. AC19 said the dash check returns only lines from `unslop.md`. Upstream `unslop.md` has no em dash or en dash at the pinned sha, so the check now must return no line. (enrich)

### Q10: What changes in the pack after the Q5 answer?

Answer: step 6, AC9 and *Out of scope* in `spec.md` now allow the three sentence case lines in `pr/SKILL.md` and ask for a second *Local changes* bullet in `pr/SOURCE.md`. Step 4 says the `pr` template is fixed in the form step 6 leaves it. `context.md` names Q5. A new search found no file or script that reads `Merge Danger` or `Blast Radius`, so the risk tier stays low. (enrich)
