# Trial 3: job 429, retrial of C1 and C3

Target: the round 3 diff (`git diff a080219..HEAD -- . ':!docs/factory'`) plus C1 and C3 from trial 2. Tier low, as in trial 2. Factory mode, retrial 1 of 2.

Author testimony: the oath in `build.md` Round 3.

## 4. Charges

### Security and architecture

**C1 (security): closed.** `SKILL.md:173` (6.2) now requires "the line `config.local.md overrides: <keys>` naming each of `auto_merge`, `merge` and `max_rounds` that came from the local config, keys only, never values, absent when none did", and `config.md` has the matching bullet. Residual, not a charge: the line is in the PR body that an auto-merge tier merges, so the disclosure comes with the merge, not before it, which is what the user ruled.

**C3 (quality): closed.** `SKILL.md:173` takes the gate-rows line from "your own gate run in step 6.1 ... not from `build.md`"; `SKILL.md:183` (7.1) comments with the run's line, or `... : none`, when the set differs, before merging. The `none` comment is the only way to correct a PR body that named a check.

### C4: Local-key disclosure is not refreshed at 7.1, though the gate line is
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md:173 and :183 (steps 6.2 and 7.1); .claude/factory/config.md, bullet "Saying that a local key changed merging"
- evidence: A PR that waits for `/factory approve` can sit for days. Step 7.1 re-reads the local config for the gate and comments if the set of local checks changed. Nothing does the same for `auto_merge`, `merge` and `max_rounds`. If the local file changes after 6.2, the `config.local.md overrides:` line goes stale, and step 7.2's merge method may come from a key the PR body never named. The gate line has a correction path and this line has none.
- experiment: none. Read 6.2 and 7.1 and confirm that only the gate line is compared at 7.1.
- spec-change: yes. AC26 says nothing about re-checking at merge time, so a fix would add behaviour. If the user prefers, leave it as accepted debt.

### Evidence

Matrix: 26 of 26 proved (`verify.md`: AC23 rewritten, AC26 added, AC21 quote refreshed). C1 fixed, C3 fixed for 6.2 and 7.1. Its two charges are numbered C5 and C6 here.

### C5: 7.1's `none` comment is not in the spec
- prosecutor: evidence
- class: quality
- where: .claude/skills/factory/SKILL.md step 7.1 "(or `gate rows from config.local.md: none`)"; spec.md Behaviour 12 and AC23
- evidence: Behaviour 12 says the line is absent when no check came from a local row. SKILL.md 7.1 writes `gate rows from config.local.md: none` as a comment. No spec line allows that wording, and the "absent" rule can be read as forbidding it.
- experiment: Read Behaviour 12, AC23 and SKILL.md 7.1 side by side. Behaviour 12 and AC23 never mention `none`.
- spec-change: add to Behaviour 12 and AC23: "when the set goes back to empty, the 7.1 comment reads `gate rows from config.local.md: none`, so the PR body's line is retracted". Or drop `(or ...: none)` from 7.1. Not blocking.

### C6: 7.1 re-checks gate rows but not the merge keys
- prosecutor: evidence
- class: quality
- where: SKILL.md 6.2 and 7.1; config.md *Saying that a local key changed merging*
- evidence: The foreman reads the local config again before each gate run. The `overrides:` line comes only from the 6.2 read. If `auto_merge`, `merge` or `max_rounds` is edited in the local file after the PR body is written, nothing re-discloses it. Gate rows get a 7.1 comment for this case; merge keys don't. SKILL.md 6.4 and 7 decide the merge, so the stale disclosure matters most there.
- experiment: Add `auto_merge: [low, medium, high]` to the local config after step 6.3, then read 6.4 and 7.1. No step posts an `overrides:` line.
- spec-change: either make 7.1 also add a `config.local.md overrides:` comment when the keys differ from the PR body, or state in Behaviour 12 and the new AC26 that the line records the local keys as of 6.2 only. Low, not blocking.

## 5. Rebuttal

By the fresh witness.

**C4:** partial. AC26 (`spec.md:127`) and Q27 ask only for the 6.2 line, with nothing about re-checking at merge. `SKILL.md:183` (7.1) compares only the gate-rows set, so the gap is real: a spec limit, not a build defect.

**C5:** no rebuttal on the facts. Behaviour 12 (`spec.md:70`) and AC23 (`spec.md:126`) require a 7.1 comment whenever the set differs, and a move to an empty set is a different set. "The line is absent" refers to `build.md` and to the 6.2 PR line. The literal `none` wording is unspecified.

**C6:** duplicate of C4, with the same evidence.

## 6. Ruling

The judge's rulings, verbatim:

**C1: acquitted, fixed (security)**
- why: `SKILL.md:173` (step 6.2) now requires the line `config.local.md overrides: <keys>`, naming keys only and absent when none came from the local config. `config.md:82` has the matching bullet, and spec Behaviour 12 and AC26 match.
- escalate: no

**C3: acquitted, fixed (quality)**
- why: `SKILL.md:173` takes the gate-rows line from the foreman's own 6.1 run, "not from `build.md`". `SKILL.md:183` (step 7.1) posts the new line as a comment when the set differs, before merging. This matches AC23 (`spec.md:126`).
- escalate: no

**C4: guilty (quality)**
- why: `SKILL.md:183` (7.1) compares only the gate-rows set. Nothing refreshes the `config.local.md overrides:` line from 6.2, so a local `auto_merge`, `merge` or `max_rounds` edit made while the PR waits for approval goes undisclosed. The rebuttal concedes the gap. AC26 (`spec.md:127`) asks only for the 6.2 line, so the build meets its spec; the gap is in the spec.
- next: the user picks one. (a) Have 7.1 also comment with an `overrides:` line when the local keys differ from the PR body's. This adds behaviour and changes AC26. (b) Say in Behaviour 12 and AC26 that the line records the keys as of 6.2 only. (c) Accept it as known debt.
- spec-change: yes
- escalate: yes

**C5: acquitted (quality)**
- why: Behaviour 12 (`spec.md:70`) and AC23 (`spec.md:126`) require a 7.1 comment whenever the set differs, and a move to an empty set is a difference. The "absent" rule applies to the `build.md` line and the 6.2 PR line, not to the 7.1 comment. `... : none` is the only form that satisfies the requirement and retracts a stale PR-body line. Dropping it, the other fix the charge offers, would reopen the C3 gap. The spec lacks the literal wording, but that is a nit, not a defect.
- escalate: no

**C6: guilty, merged into C4 (quality)**
- why: same gap as C4, same evidence (`SKILL.md:173` and `:183`), as the rebuttal says. The prosecutor's experiment (edit `auto_merge` after 6.3, and no step posts `overrides:`) follows the cited steps. The fix options are the same as C4's.
- next: settled by the user's C4 decision; no separate work.
- spec-change: yes
- escalate: yes, as part of the C4 question, not separately

Remarks: C5's `none` wording could be added to Behaviour 12 and AC23 in the same pack edit if the user picks C4 option (a) or (b).

## 7. Verdict

Tier low. No blocking charges: C1 and C3 are fixed; C4 and C6 are guilty quality charges, which don't block; C5 is acquitted. C4 (with C6) goes to the user as a spec change. No manual checks. No issues filed or precedents proposed in this retrial.
