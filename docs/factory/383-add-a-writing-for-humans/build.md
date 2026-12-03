# Build: #383

## Round 1

### What changed

- `.claude/skills/writing-for-humans/unslop.md`: a byte-for-byte copy of upstream `pstack/skills/unslop/SKILL.md` at commit `2f87c854fe3e2fcda44ca86b46ede35aad3c46b7`. The upstream folder holds only `SKILL.md` at that commit.
- `.claude/skills/writing-for-humans/SOURCE.md`: new. It gives the upstream repo, path and sha, the MIT license of Lauren Tan, the rename as the only local change, the update steps and the full upstream `pstack/LICENSE`.
- `.claude/skills/writing-for-humans/SKILL.md`: new. It has the nine kinds of text in its description, `Write in ASD-STE100.`, a link to `unslop.md`, and the statement on fixed formats. It holds no rule text.
- `.claude/skills/writing-for-agents/SKILL.md` and `SOURCE.md`: the one style line above `## Context pointers`, and a *Local changes* bullet that quotes it.
- `.claude/skills/pr/SKILL.md` and `SOURCE.md`: one pointer in *Sections*. `Merge Danger` and `Blast Radius` change to sentence case in three lines. There are two *Local changes* bullets.
- `.claude/skills/release/SKILL.md`: step 5 gets the pointer and the bullet format `- **Short name.** …`. It takes only the section layout from the last tag.
- `.claude/skills/factory/trackers/github.md`: one pointer below the "Issue bodies are public" paragraph. It names *Create from free text* and *Split into child jobs*.
- `.claude/skills/factory/format.md`: one pointer below the table of pack files. It says that the formats on that page stay.
- `.claude/skills/domain-modeling/SKILL.md` and `SOURCE.md`: one pointer below `## During the session` for `GLOSSARY.md` and ADRs, and a *Local changes* bullet.
- `AGENTS.md`: a `### Writing` subsection after *Domain docs*, with two non-blank lines.
- `README.md` does not change, because the app gets no user-visible feature. There is no new glossary term and no new decision, so there is no ADR.

### Oath (author witness: the builder)

1. **Architecture:** This job changes only markdown that agents read. Before this job, no file gave a style rule for text that a person reads. After this job, an agent gets to `writing-for-humans/SKILL.md` through one of six pointers. These are the `AGENTS.md` map, which is loaded on every turn, `pr` *Sections*, `release` step 5, `trackers/github.md`, `format.md` *Pack* and `domain-modeling`. That skill sends the agent to `unslop.md`, which holds the rules. `writing-for-agents` points straight at `unslop.md`. No state is stored.
2. **Why this approach:** The spec and Q1 to Q10 fix the places for the pointers. I wrote each pointer as one line that links to the skill. I did not copy rule text, because `unslop.md` must stay the single source (AC6). In the vendored `SOURCE.md` files, I quoted each added line in a double-backtick span. A single-backtick span breaks on the backticks inside the quoted line.
3. **Assumptions:** (a) Claude Code loads only `SKILL.md` as a skill. If it also reads `unslop.md` as a skill, a second skill named `unslop` with `disable-model-invocation: true` shows up and does nothing. (b) No script reads `Merge Danger`, `Blast Radius` or `**Short name:**`. I checked this with `git grep` on `main`, outside the factory packs. The only hits are in `pr/SKILL.md` and `release/SKILL.md`. If a script reads these strings, it no longer matches them.
4. **Races & failure:** None. No code runs, and no data is written. An older Myna build is not affected, because the change is outside the app.
5. **Proof:** The AC checks are in `.scratch/ac-check.sh`. This is a tmp file, so its output is below. Before the change, 18 of 19 checks failed. AC6 passed already, because the rule text was in no file. After the change, all 19 pass. The script runs `diff` of `unslop.md` against a new upstream fetch at the pinned sha, `diff` of the `## License` text against upstream `pstack/LICENSE`, the `grep` of AC6, the dash check of AC19, the `git diff main...HEAD` checks of AC7, AC9, AC11, AC12, AC13 and AC15, and the file list of AC17. For AC16, it resolves each added markdown link against the folder of its file. I also read each added line against `unslop.md`.
6. **Blast radius:** Every agent turn loads `AGENTS.md`, so the two new lines cost context on each turn. The `pr` skill now makes PR bodies with `## Merge danger` and `**Blast radius:**`. The next release uses the new bullet format. Earlier tags and PR bodies do not change.
7. **Not tested:** No agent ran with the new skill, so I did not check that an agent reaches the skill or follows it. The rule check of AC19 is my own reading, and the only automatic part is the dash grep. Tier is low, and ADR 0004 has no check for this.

### Gate

gate skipped: no code changed. The job edits only skills, `AGENTS.md` and this pack. Each check in `.claude/factory/config.md` builds or tests code (factory `SKILL.md`, *Jobs that change no code*). The spec's grep and diff checks ran in place of the gate:

- AC checks (`.scratch/ac-check.sh`): pass, under 1 s. 19 pass, 0 fail.

Checks: 1 of 19 passed before, 19 of 19 passed after.

<details><summary>AC checks (last lines)</summary>

```
pass AC1
pass AC2
pass AC3
pass AC4
pass AC5
pass AC6
pass AC7
pass AC8
pass AC9
pass AC10
pass AC11
pass AC12
pass AC13
pass AC14
pass AC15
pass AC16
pass AC17
pass AC18
pass AC19
failing: 0
```

</details>

### Processes left running

None.
