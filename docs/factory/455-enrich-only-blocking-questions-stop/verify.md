---
proved: 53/53
failing: []
---

53/53 proved. No failing rows. 49 `[reading]` rows were read in the diff against the worktree files; the 4 `[test]` rows were bitten (red under a mutation, green after the restore). The suite `node --test factory/dashboard/*.test.mjs` passes, 84 of 84.

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | reading `.claude/skills/factory/format.md` | *questions.md*, `**The blocking label.**`: first line under the heading, yes/no, one-line reason | pass |
| AC2 | reading `.claude/skills/factory/format.md; .claude/agents/factory-enrich.md check 10; .claude/agents/factory-spec.md` | rule stated once in format.md; spec and enrich point to it | pass |
| AC3 | reading `.claude/agents/factory-spec.md` | Write paragraph and Return: label on each question, `needs` blocking only, `none` otherwise | pass |
| AC4 | reading `.claude/agents/factory-enrich.md` | check 10 and the Only-the-user bullet: label on written entries, all entries checked, wrong corrected, missing added | pass |
| AC5 | reading `.claude/agents/factory-enrich.md` | check 10: a `yes` line ending `(user)` is left as is | pass |
| AC6 | reading `.claude/agents/factory-enrich.md` | check 10: one recommended option; none means `yes` | pass |
| AC7 | reading `.claude/agents/factory-enrich.md` | Split and Cut scope questions labelled `**Blocking:** yes` | pass |
| AC8 | reading `.claude/skills/factory/format.md` | diff has no removed lines; the pre-#455 sentence is there | pass |
| AC9 | reading `.claude/agents/factory-enrich.md` | *Return*, `pass` bullet | pass |
| AC10 | reading `.claude/agents/factory-enrich.md` | *Return*, `fail` bullet, whoever wrote it | pass |
| AC11 | reading `.claude/agents/factory-enrich.md` | *Return*, `counts` example `3 fixed, 3 open, 2 blocking`; `needs` blocking only, else `none` | pass |
| AC12 | reading `.claude/agents/factory-enrich.md` | both events lines in the form the spec gives | pass |
| AC13 | reading `.claude/skills/factory/format.md` | line 218, directly after `open_questions` | pass |
| AC14 | reading `.claude/skills/factory/SKILL.md` | *Every step*, State sub-bullet; unlabelled counts as blocking | pass |
| AC15 | reading `.claude/skills/factory/SKILL.md` | *Notify* `<need>` and the example message | pass |
| AC16 | reading `.claude/skills/factory/SKILL.md` | *Every step*, Questions, *Asking*; step 3 points to it | pass |
| AC17 | reading `.claude/skills/factory/SKILL.md` | *Asking*: never confirm a label, never wait on a non-blocking question | pass |
| AC18 | reading `.claude/skills/factory/SKILL.md` | *Moved to blocking*: rewrites the label with `(user)` and recounts | pass |
| AC19 | reading `.claude/skills/factory/SKILL.md` | step 2, paragraph after `factory-spec` returns | pass |
| AC20 | reading `.claude/skills/factory/SKILL.md` | step 3, `On pass`: lists them, sets no `waiting: questions`, goes on | pass |
| AC21 | reading `.claude/skills/factory/SKILL.md` | step 3 Done when reads "no blocking question is open" | pass |
| AC22 | reading `.claude/skills/factory/SKILL.md` | step 4, first paragraph | pass |
| AC23 | reading `.claude/skills/factory/SKILL.md` | step 3 opening: `cycle <n> of <max_rounds>` | pass |
| AC24 | reading `.claude/agents/factory-enrich.md` | *The last cycle*: `Cut scope: …?`, names criteria, parts, blocking questions removed | pass |
| AC25 | reading `.claude/skills/factory/SKILL.md` | step 3, *The cap* bullet | pass |
| AC26 | reading `.claude/skills/factory/SKILL.md; .claude/agents/factory-enrich.md; .claude/agents/factory-builder.md` | grep of the three files: no sentence lets step 4 start with a blocking question open; step 3 says `The cap never starts a build` | pass |
| AC27 | reading `.claude/skills/factory/SKILL.md` | step 3, *The owner answers*: Declined with `(user)`, `cycle 1` | pass |
| AC28 | reading `.claude/skills/factory/SKILL.md` | step 3, *The owner approves the cut*: Approved, issue link, `cycle 1`, same id, branch, pack | pass |
| AC29 | reading `.claude/skills/factory/trackers/github.md` | *Cut scope* row: `needs-triage`, `Cut from #<n>`, same milestone | pass |
| AC30 | reading `.claude/agents/factory-enrich.md` | *An approved cut*: removes criteria and design, Out of scope with link, ids kept | pass |
| AC31 | reading `.claude/agents/factory-enrich.md` | *An approved cut*, last bullet: `Not needed. Its part was cut (Q<n>). (enrich)` | pass |
| AC32 | reading `.claude/skills/factory/SKILL.md` | step 3, *Neither* bullet | pass |
| AC33 | reading `.claude/agents/factory-builder.md` | *Defaults* bullet, first sentences | pass |
| AC34 | reading `.claude/agents/factory-builder.md; .claude/skills/factory/format.md` | builder's Round entries and format.md *Rounds*: `### Defaults taken` after `### What changed` | pass |
| AC35 | reading `.claude/agents/factory-builder.md; .claude/skills/factory/format.md` | `**Taken for the build:**` line, entry stays under Open, no Answer paragraph; format.md describes it | pass |
| AC36 | reading `.claude/agents/factory-builder.md` | *Defaults*, last sentence | pass |
| AC37 | reading `.claude/skills/factory/SKILL.md` | step 6.2: `Defaults taken` list and the override line; absent with no open entry | pass |
| AC38 | reading `.claude/skills/factory/SKILL.md` | step 6.2 sub-bullet: no PR, back to step 4 with the missing record | pass |
| AC39 | reading `.claude/skills/factory/SKILL.md` | step 6 opening paragraph | pass |
| AC40 | reading `.claude/skills/factory/SKILL.md` | step 6.4 and the `/factory approve` Commands row | pass |
| AC41 | reading `AGENTS.md` | *Factory* bullet: low-risk job with defaults waits for approve | pass |
| AC42 | reading `.claude/skills/factory/SKILL.md` | *An overridden default*, different answer bullet | pass |
| AC43 | reading `.claude/skills/factory/SKILL.md` | same bullet: counts toward `max_rounds`, step 5 and 6 again, `gh pr edit` | pass |
| AC44 | reading `.claude/skills/factory/SKILL.md` | *An overridden default*, the-default-taken bullet | pass |
| AC45 | `factory/dashboard/pack.test.mjs` #455 AC45 | mutated pack.mjs to drop the chip from `chips` → red (AC45); restored → green | pass |
| AC46 | `pack.test.mjs` #455 AC46 | chip allowed in any section → red; chip on every Open entry → red; restored → green | pass |
| AC47 | `pack.test.mjs` #455 AC47 | mutated the open-entry body to drop the label paragraph → red; restored → green | pass |
| AC48 | `pack.test.mjs` #455 AC48 | chip on every Open entry → red (fixture's unlabelled entry gets one); restored → green | pass |
| AC49 | reading `.claude/skills/factory/SKILL.md` | *Receipts*: reads `## Open` also when `needs` is `none` | pass |
| AC50 | reading `.claude/skills/factory/SKILL.md` | step 3 paragraph after `On pass`, also at `high-risk-start` | pass |
| AC51 | reading `docs/adr/0004-software-factory.md` | one added consequence naming #455; no other line changed | pass |
| AC52 | reading `.claude/skills/factory/SKILL.md` | step 3, *The owner answers*, last sentence | pass |
| AC53 | reading `.claude/agents/factory-enrich.md; .claude/skills/factory/SKILL.md` | enrich: no Cut scope question and reason on `next`; SKILL.md cap bullet: offer only "answer them" with the reason | pass |

### Manual checklist

None.
