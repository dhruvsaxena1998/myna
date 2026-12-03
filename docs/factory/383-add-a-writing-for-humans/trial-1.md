# Trial 1: job 383, writing-for-humans skill

Target: `45c3235..HEAD` on `factory/383-add-a-writing-for-humans`. Spec: `spec.md`. Author testimony: `build.md` Round 1 oath.

## 1. Tier

Tier: **low**. No row of `risk.md` High or Medium matches. The diff changes only markdown: skills under `.claude/skills/`, `AGENTS.md` and this pack. No code, no stored data, no names a build looks up.

Roster: architecture, security, evidence. No ui or ux: the diff touches no `src/routes/`, `.svelte` or `extension/`. Security brief: neither *Agent sandbox* nor *Permissions & signing* matched.

Precedents: none whose `paths` match the diff.

## 2. Testimony

### Author witness

See `build.md` Round 1, *Oath*.

### Fresh witness

1. **Architecture.** Markdown only: no runtime code, entry points or state. New: `.claude/skills/writing-for-humans/SKILL.md` (the trigger and the "Write in ASD-STE100" rule), `unslop.md` (vendored rules 3 to 33, with gaps) and `SOURCE.md`. Pointer lines added to `writing-for-agents/SKILL.md` and `SOURCE.md`, `pr/SKILL.md` and `SOURCE.md`, `release/SKILL.md`, `domain-modeling/SKILL.md` and `SOURCE.md`, `factory/format.md`, `factory/trackers/github.md`, and `AGENTS.md` (a new *Writing* section). Before: no shared style rule. After: a skill description or an `AGENTS.md` line routes the agent to `SKILL.md`, which routes it to `unslop.md`.
2. **Why this approach.** Inferred alternatives: rules inline in `AGENTS.md` (bloats an always-loaded file); vendor `unslop` as its own skill (it is `disable-model-invocation`, so it would never trigger); rewrite existing docs (out of scope). The chosen split keeps upstream text unchanged with a thin local trigger. Fixed formats keep their form.
3. **Assumptions.** Claude Code loads only `SKILL.md` as a skill, so `unslop.md` is not registered as a second skill. `SOURCE.md` claims `unslop.md` has no changes apart from the rename; the witness could not check this against upstream `2f87c854…`. Nothing reads `Merge Danger`, `Blast Radius` or `**Short name:**` (grep outside `docs/factory` found none). The relative links resolve: only the three files in `writing-for-humans/` were checked.
4. **Races and failure.** None: static text. Older Myna builds are unaffected: no app data, schema or settings changed. New release notes use `**Name.**` in place of `**Name:**`.
5. **Proof.** `ls .claude/skills/writing-for-humans` lists three files. `grep -c 'Merge Danger\|Blast Radius' .claude/skills/pr/SKILL.md` prints 0. Each `../writing-for-humans/...` link resolves. No Rust, svelte-check or clippy relevance.
6. **Blast radius.** Every agent that writes README, PR bodies, release notes, wiki pages, issues, pack files, commit messages, ADRs or `GLOSSARY.md`. The vendored skills `pr`, `domain-modeling` and `writing-for-agents` change, and their `SOURCE.md` files record it.
7. **Not tested.** That an agent loads `writing-for-humans` when it writes a PR. That `unslop.md` is byte-identical to upstream. The template's `**Door:**` and `**Before:**` labels with colons, kept under the fixed-format rule. Whether the rules produce readable prose. Whether `disable-model-invocation: true` in `unslop.md` has any effect.

## 3. Leads

1. Architecture: agree.
2. Why this approach: agree.
3. Assumptions: **L1.** The fresh witness can't confirm `unslop.md` is verbatim upstream (`SOURCE.md` says "no changes"); the author says a script diffed it at the pinned sha, but that script is tmp. **L2.** Both assume Claude Code loads only `SKILL.md` as a skill, so `unslop.md` with its `name: unslop` frontmatter registers nothing.
4. Races and failure: agree.
5. Proof: **L3.** The author's AC script lives in `.scratch/` (tmp), so the proof is not reproducible from committed files; `verify.md` must stand on its own.
6. Blast radius: **L4.** Only the author names the per-turn context cost of the new `AGENTS.md` lines.
7. Not tested (both): **L5.** No agent has run with the skill, so no proof any pointer fires. **L6.** AC19 (new lines follow the rules) is checked only by the author's reading, apart from the dash grep. **L7.** The `pr` template keeps `**Door:**` and `**Before:**` bold labels with colons under the fixed-format rule, while `**Blast radius:**` was only re-cased.

## 4. Charges

### Phase zero: Verify

Evidence proved 19 of 19 acceptance criteria (`verify.md`). No manual rows. `unslop.md` is byte-identical to upstream at `2f87c854fe3e2fcda44ca86b46ede35aad3c46b7`, still upstream's latest for that folder, and the `SOURCE.md` license text matches upstream `pstack/LICENSE`. This settles L1 and L3. Evidence checked AC19 against rules 3, 7, 13, 14, 16, 17, 23 and 29 plus a vocabulary grep, not all 33 rules.

### Phase one: security

No charges. `unslop.md` holds only style rules: no instruction to run commands, fetch URLs, touch files or send data. No new line names local paths, `factory/state/` or `.scratch/` as a source for public text; the public-body rule in `trackers/github.md` is unchanged, and release step 5 still forbids ticket numbers, file names and internals. Side lead, no charge: rule 27 ("name the mechanism or the number") could push local detail into a PR body, and no line bans local paths in PR bodies as `trackers/github.md` does for issues. That gap predates this change.

### Phase one: architecture

#### C1: Always-loaded context repeats itself: the AGENTS.md *Writing* lines duplicate the skill descriptions
- prosecutor: architecture
- class: quality
- where: AGENTS.md:19-22 (against .claude/skills/writing-for-humans/SKILL.md:3 and .claude/skills/writing-for-agents/SKILL.md:3)
- evidence: AGENTS.md bullet 1 lists the same nine kinds of text as the writing-for-humans `description`, which is also always loaded. Bullet 2 lists "a skill, AGENTS.md, CLAUDE.md" and repeats the existing writing-for-agents `description`. Bullet 2 is the likelier no-op. Bullet 1 is the only route for README and commit messages if the description fails to fire.
- experiment: run an agent on a commit-message task and a README edit with the AGENTS.md *Writing* section removed, and on a skill edit with bullet 2 removed; check whether the skill loads from its description alone.
- spec-change: yes, AC15 and spec step 11 require the subsection.

#### C2: "Write in ASD-STE100" lives in two files, and the fixed-formats list repeats what the pointer lines already say
- prosecutor: architecture
- class: quality
- where: .claude/skills/writing-for-agents/SKILL.md:10 and .claude/skills/writing-for-humans/SKILL.md:6-16
- evidence: the ASD-STE100 instruction is written twice; writing-for-agents points straight at `unslop.md`, a second route to the rules. `writing-for-humans/SKILL.md` lists every fixed format, which `pr/SKILL.md:39`, `factory/format.md:37` and `release/SKILL.md:46` each also state. The closing paragraph restates the one before it.
- experiment: none (static reading).
- spec-change: yes, AC5 and AC7 fix the exact sentence in both files and the fixed-formats statement.

#### C3: `writing-for-humans/` has a `SOURCE.md`, so the AGENTS.md vendoring rule applies to the whole folder
- prosecutor: architecture
- class: architecture-debt
- where: AGENTS.md:59, .claude/skills/writing-for-humans/SOURCE.md
- evidence: the AGENTS.md rule keys on the presence of `SOURCE.md`; this folder mixes a repo-owned `SKILL.md` with one vendored file. `SOURCE.md` says `SKILL.md` belongs to this repo, but nothing in AGENTS.md says a `SOURCE.md` can cover part of a folder.
- experiment: none.

Leads: L1, L3 settled by phase zero. L2 no charge: only `<folder>/SKILL.md` registers as a skill. L4 covered by C1. L5 covered by C1's experiment. L6 no charge: Evidence's check. L7 no charge: rule 16 bans only a bold label that restates its line; `**Door:**` and `**Before:**` don't.

### Phase two: Evidence

Not run. C1's experiment needs agent runs on edited copies of `AGENTS.md`; C1 and C2 are quality and C3 is architecture debt, so no result could make them blocking. C2's fact (the sentence is in two files) is not disputed: AC5 requires it.

## 5. Rebuttal

By the fresh witness (factory mode: the author's testimony is `build.md`, and no author session is live).

- **C1.** Partial. `spec.md:67` (step 11) makes the `AGENTS.md` subsection "the map for all writing and the only pointer for commit messages, `README.md` and wiki pages"; `spec.md:96` (AC15) requires it. Bullet 1 is the only route for those kinds that does not depend on a skill description firing. No rebuttal on bullet 2. The experiment was not run.
- **C2.** Partial. `spec.md:86` (AC5) and `spec.md:88` (AC7) require the sentence in both files. No rebuttal on the fixed-formats list or the closing paragraph.
- **C3.** `.claude/skills/writing-for-humans/SOURCE.md:8`: "Only `unslop.md` is vendored. `SKILL.md` and this file belong to this repo." `AGENTS.md:59` says change vendored skills "only as that file records", and that file records a scope of `unslop.md` only. No evidence against the gap that `AGENTS.md` doesn't say a `SOURCE.md` can cover part of a folder.

## 6. Ruling

By the judge agent, verbatim.

- **C1: unproven.** The duplication is real: AGENTS.md:20-21 lists the same kinds of text as the description at writing-for-humans/SKILL.md:3. But the charge's harm, that the bullets do nothing, rests on an experiment nobody ran. spec.md:67 (step 11) and AC15 also make bullet 1 the only route for commit messages, README and wiki pages that does not depend on a skill description firing. Next: run the charge's experiment. Escalate: no. An unproven ruling does not require a spec change. If the experiment later shows bullet 2 does nothing, removing it would change AC15, and that goes to the user then.
- **C2: guilty (class quality, does not block).** Confirmed. `Write in ASD-STE100.` is at writing-for-humans/SKILL.md:6 and again at writing-for-agents/SKILL.md:10. The fixed-formats list at writing-for-humans/SKILL.md:10-15 repeats what the pr, factory and release files say about their own formats. But AC5 and AC7 require exactly this, and each skill loads on its own, so each file needs the rule. Next: none within the spec. Line 17, the closing re-read step, is a verification step, not a pure restatement of line 8. Keep it. Escalate: no.
- **C3: acquitted.** SOURCE.md:8 says "Only `unslop.md` is vendored. `SKILL.md` and this file belong to this repo." AGENTS.md:59 says to change a vendored skill "only as that file records", so the rule already defers to the scope that SOURCE.md records. Next: none. Optionally, one clause in AGENTS.md could say that a SOURCE.md can cover part of a folder. Escalate: no.

Architecture debt filed: none (C3 acquitted). Precedents: none applied, none proposed.

## 7. Verdict

Tier **low**. Blocking charges: **none**. Manual checks: none. Verify 19/19. C2 stands as a non-blocking quality finding the spec requires.
