# Trial 2: job 424, round 2 (retrial)

Retrial of the round 1 charges C4 (blocking) and C1 (quality) on the new diff `8a2f84e..HEAD`. Tier low, unchanged. Author testimony: `build.md` Round 2.

## 4. Charges (retrial: Evidence on the new diff)

- **C4:** temp main + linked worktree, fake mise (cmake 3.31.1). `[tools]\nnode = "lts"` → `[tools]\ncmake = "3.31.1"\nnode = "lts"`; a second run left it unchanged; `[env]` then `[tools]` put the pin under `[tools]`, `[env]` untouched. Real `mise ls` (after `mise trust`) parsed both, showing cmake 3.31.1 and node lts. Mutation: script restored to 8a2f84e → `pnpm test:unit` 23 pass, 1 fail (the new "trial-1 C4" test); fix restored → 24/24. Not tested: an indented `[tools]` header or one with trailing text.
- **C1:** `trial/SKILL.md:18` reads "gitignored and tmp (`AGENTS.md`, *Worktrees*)"; `format.md:18` "gitignored and never committed (what worktree setup copies: `AGENTS.md`, *Worktrees*)"; `factory/SKILL.md:88` "see `AGENTS.md`, *Worktrees*, for what worktree setup copies". No copy rule left in the three files (the remaining `factory/SKILL.md:70` hit is about not copying handoff text into commits). Copy rules only at AGENTS.md:21-26.
- New charges: none.

## 5. Rebuttal

None needed: no charge open against the author.

## 6. Ruling

Judge (opus), verbatim:

C4: acquitted
- why: `scripts/worktree-setup.sh:20-24` now checks for an existing `^\[tools\]` header and uses awk to put `cmake = "<v>"` right under it. It only appends a new `[tools]` table when the file has none. Retrial evidence (trial-2.md §4): `[tools]\nnode = "lts"` became a single `[tools]` table holding cmake and node, a second run left it unchanged, and real `mise ls` parsed it. The new test `tests/worktree-setup.node-test.mjs:134-143` checks the hand-made `[env]`+`[tools]` case across two runs. A mutation run (restoring the 8a2f84e script) made that test fail, 23/24, and it passes again with the fix, 24/24.
- next: none

C1: acquitted
- why: none of the three files restates a copy rule now. `trial/SKILL.md:18` says "gitignored and tmp (`AGENTS.md`, *Worktrees*)". `format.md:18` says "never committed (what worktree setup copies: `AGENTS.md`, *Worktrees*)". `factory/SKILL.md:88` says "see `AGENTS.md`, *Worktrees*, for what worktree setup copies". I grepped for "cop" in those files. The only other hit is `factory/SKILL.md:70`, which is about not copying handoff text into commits. The copy rules now appear only at AGENTS.md:21-26.
- next: none

Remarks:
- Not tested: a `[tools]` header that is indented or has trailing text or a comment. The awk regex `^\[tools\]` would still match a trailing comment. An indented header would get a second table appended, which is a rare hand edit and not a charge.

## 7. Verdict

Tier low. No blocking charges. No manual checks, no issues filed, no precedents proposed. Next: PR.
