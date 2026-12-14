---
name: factory-review
description: Review a diff against its spec, the code standards and for bugs, with three parallel reviewers. Use for the factory's review step, and to review a branch, PR or commit range by hand.
---

# Review

1. **Pin the target.** Factory: `$(git -C <worktree> merge-base main HEAD)..HEAD` in round 1, then `<the commit the last review saw>..HEAD` with the last blocking findings. By hand: the PR or range given, or `$(git merge-base main HEAD)..HEAD` plus uncommitted and untracked files. Check the range resolves and the diff is not empty.
2. **Find the spec.** Factory: the pack's `spec.md`, `tests.md` and `questions.md` (its newest `The goal, in my words` entry that is not superseded is the confirmed goal). By hand: the issue the argument or a commit names (`docs/agents/issue-tracker.md`); with none, ask the user.
3. **Frozen tests** (factory only). `node scripts/frozen-tests.mjs <worktree> <pack>`: each test changed or removed is a blocking finding. With no `tests.md`, skip and say so.
4. **Tier.** Match the changed lines against [risk.md](risk.md). Write each row matched and its line.
5. **Reviewers.** Start three fresh `general-purpose` agents in parallel, never `fork` (a fork carries the author's story); in the factory, on the `reviewer` model. Each brief has the diff command, the spec, the finding format and its files, and says: changed lines only, at most 400 words, no finding without a concrete failure. A test or command it ran, with output, beats an argument; else give the `file:line` path from input to wrong outcome.
   - **Spec:** [spec-reviewer.md](spec-reviewer.md).
   - **Standards:** the `CODE_STANDARDS.md` rules whose `paths` match a changed file, copied whole, and [smells.md](smells.md).
   - **Correctness:** [correctness.md](correctness.md); plus [security.md](security.md) when the *Agent sandbox*, *Permissions & signing*, *IPC* or *Browser extension* row matched, or outside input reaches HTML, a path, SQL or a command; plus [ui.md](ui.md) when the diff touches `src/routes/`, `.svelte` or `extension/`.

   A finding: `### F<n>: <claim>`, then `- axis: spec | standards | correctness`, `- where: <file:line>`, `- failure: <state or input, and the wrong outcome>`, `- impact: <what goes wrong in the app> — <who notices> — <how often> (`factory/formats/questions.md`, *The impact line*)`, `- source: <spec line, rule id, or none>`.
6. **Rule each finding** after reading its cited lines.
   - `blocking`: a criterion missing, partial or wrong; a changed line no criterion asks for; a `must` rule broken; a correctness failure; a frozen test changed; a failed manual check (`[screenshot]` criteria go to the owner).
   - `spec-change`: the fix changes a criterion, what the user sees or the scope, or a `must` rule reads two ways. The owner decides.
   - `follow-up`: a smell, a `should` rule, architecture, an idea. File all in one `needs-triage` issue in the milestone (`Architecture follow-ups` for ad-hoc work).
   - `dropped`: no concrete failure, cited lines that don't say what it claims, outside the changed lines, or it undoes what a criterion or answered question pins.
7. **Report.** The verdict first: tier, blocking ids or `No blocking findings`, the follow-up link. Then each reviewer's findings with rulings under `## Spec`, `## Standards`, `## Correctness`, never merged or reranked across axes. By hand: write it to `.scratch/reviews/YYYY-MM-DD-<slug>.md`; the PR body gets the tier and verdict.

Done when: every finding has a ruling, the follow-ups are filed, and the verdict names the tier and the blocking findings or `No blocking findings`.
