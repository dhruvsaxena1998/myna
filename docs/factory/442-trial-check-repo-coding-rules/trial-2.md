---
tier: low
blocking: []
charges:
  C2: acquitted
  C3: acquitted
  C4: acquitted
  C5: guilty
---
## Verdict

Tier low. No blocking charges.

C4, the blocking charge from round 1, is acquitted: the wiki pages now match the change. C5 (quality, guilty) doesn't block and stays in the record. Its fix is a one-line rewording of factory SKILL.md step 7.7 *Kept*, and the same wording in trial SKILL.md step 8.

## Tier

Low, as in round 1 (`trial-1.md` *Tier*). The new diff is markdown under `.claude/` and `docs/wiki/`, and the pack. Roster: architecture, security, evidence.

## Charges

Retrial of the round-1 charges C2, C3 and C4, and of the new diff: commit 4ab2eae, plus the rebase merge of factory SKILL.md *Status of one job*. Head 3e0616f (1c6a6fd with the pack commit), merge base 03ca3d0.

Phase zero (Evidence, *Verify*): 29/29 proved (`verify.md` Round 2). AC27: `git diff --numstat origin/main...HEAD` on `format.md` gives 3 added, 0 removed. AC28: dashboard `pnpm test` gives 80/80 on the branch and on `origin/main`; still weak, since no test reads `CHIPS`. AC8: still weak, as in Round 1. AC29: holds after the renumbering. Item 3 is #443's wiki item, item 4 is pending proposals, *Record* is item 5, and *Done when* names both.

### C2 (round 1, quality): the keep-a-rule id rule is restated with different wording
- evidence (Evidence, architecture): trial SKILL.md step 8 now says a kept rule goes in "as the factory skill's step 7.7 (*Kept*) says", and the id rule is stated only in 7.7.

### C3 (round 1, architecture-debt): no fetch before taking the id, and no "already kept" check
- evidence (Evidence, architecture): step 7.7 *Kept* runs `git fetch origin` and brings `main` up to `origin/main` before taking an id. When `## Rules` already holds the same rule text, it adds nothing and writes `kept as R<m>`.

### C4 (round 1, correctness): docs/wiki/factory/trial.md is wrong after the change
- evidence (Evidence): `docs/wiki/factory/trial.md` now covers the standards prosecutor, `CODE_STANDARDS.md`, `must` against `should` blocking, the `waiting: spec-change` stop for an unclear `must` rule, the retro and step 7.7, and cites step 9 for the retrial. `docs/wiki/factory/stages.md` has a step 7.7 line. `context.md` `## Wiki pages` lists both pages, and each entry's content is on its page. All relative links resolve, the Q1 to Q17 cites exist, and each item links the pack. No reference to a renumbered *Status of one job* item: every mention in `.claude/`, `docs/wiki` and `docs/adr` is by name (factory SKILL.md:23, :228; `docs/wiki/factory/overview.md:10`).

### C5: Two bullets of 7.7 disagree on when to write `kept as R<m>`
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md step 7.7, *Kept* bullet versus the next bullet ("Write `kept`, `kept as R<m>` when the id differs from the draft's, or `dropped`")
- evidence: the *Kept* bullet says that when the rule is already in `## Rules`, write `kept as R<m>` with that rule's id. The next bullet limits `kept as R<m>` to the case where the id differs from the draft's. In the crash-recovery case the existing id usually equals the draft's, so the foreman gets two instructions (`kept as R12` or plain `kept`). Harmless, but the text should say one thing. Suggested fix: the *Kept* bullet says "write the `decision` per the next bullet" and drops its own wording.
- experiment: none

Security: no new charges. Nit from Evidence, not a charge: the new `trial.md` line says the standards prosecutor "reads and runs nothing"; "reads the diff and runs nothing" is more accurate (`context.md` has the same wording).

## Rebuttal

- C2, C3, C4: the author's answer is the fix in 4ab2eae, with the evidence above.
- C5: no rebuttal.

## Ruling

From the judge, verbatim.

C2: acquitted
- why: the id rule now lives only in factory SKILL.md:226 (step 7.7 *Kept*). trial SKILL.md:108 points to it ("as the factory skill's step 7.7 (*Kept*) says") and doesn't restate it.
- next: none

C3: acquitted
- why: factory SKILL.md:226 runs `git fetch origin` and brings `main` up to `origin/main` before it takes an id. When `## Rules` already holds the same rule text, it adds nothing and writes `kept as R<m>`. Both gaps are closed.
- next: none

C4: acquitted
- why: docs/wiki/factory/trial.md:9-19 now covers the standards prosecutor, `CODE_STANDARDS.md`, blocking for `must` versus `should`, the `waiting: spec-change` stop, the retro and step 7.7, and line 28 cites step 9 for the retrial. stages.md:16 has the step 7.7 line. context.md `## Wiki pages` lists both pages. I checked that every relative link on both pages resolves.
- next: none

C5: guilty
- why: factory SKILL.md:226 says to write `kept as R<m>` whenever the rule is already in `## Rules`. SKILL.md:227 says to write it only "when the id differs from the draft's". When the existing id matches the draft's, the two lines give opposite instructions.
- next: in the *Kept* bullet (:226), replace "write `kept as R<m>` with that rule's id" with "use that rule's id as R<m> and write the `decision` per the next bullet". Bullet :227 then decides alone between `kept` and `kept as R<m>`.

Remarks
- trial SKILL.md:108 (trial run by hand) says "Write `kept` or `dropped`" and leaves out `kept as R<m>`. Since it defers to step 7.7 for adding the rule, it should defer to :227 for the `decision` wording too. This is the same fix as C5, in the second place it applies.
- Evidence's nit holds: "reads and runs nothing" at trial.md:9, and the same words in context.md, should read "reads the diff and runs nothing".

Architecture debt: none to file. Precedents: none proposed, and no guilty charge applied one.
