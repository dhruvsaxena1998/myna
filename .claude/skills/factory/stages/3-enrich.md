# 3. Enrich: the spec review

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

The spec review finds every gap in what the spec promises before anything is built. It loops until a full check finds no gap. It has no cap: the build never starts on a spec with a known gap. Cycle 1 checks the whole pack; a cycle after a gap checks what changed and what it touches, and goes on to a full check in the same run when that finds nothing (`factory-enrich`, *Full or focused*). The stage keeps the name `enrich` in `state.md`.

**Cycle 1** starts four `factory-enrich` agents in parallel, one message, each with the worktree path, the pack path and `cycle 1, lens <name>` for `break`, `code`, `states` and `format`. When all four return, start one more with `cycle 1, fix`; its receipt is the cycle's. **Later cycles** start one `factory-enrich` with the worktree path, the pack path and `cycle <n>`. Never pass this conversation. The first cycle of a job is `cycle 1`. It writes its restatement and its gaps to `spec-review.md`, fixes what the recorded answers settle, writes the questions only the user can answer under `## Open` in `questions.md`, and returns `pass` or `fail`.

- **`fail`** (the cycle found a gap: it fixed something, or it asked something): when a question is open, read all of `## Open` and ask every open question as *Every step*, *Questions*, *Asking* says. Once each one is answered, start the next cycle. When no question is open (the cycle only fixed things), start the next cycle at once: a fix can open a new gap.
- **`pass`** (the cycle found no gap and no question is open): go on below.
- **A split or a cut.** From `cycle 3` on, a cycle that finds a gap, fixed or asked, also writes a `Split into: …?` or a `Cut scope: …?` question once per job (`factory-enrich`, *Cycle 3 and later*). Show it with the other questions. A split here means the interview's size check (step 2) missed a signal: say which one in the question.
  - **The owner approves a split.** Create the child issues (tracker *Split*), mark this job `abandoned` with a pointer to them, and start nothing yourself: each child is its own `/factory`.
  - **The owner approves a cut.** Create one `needs-triage` issue that holds the dropped part, or use the one an earlier session already made (tracker *Cut scope*). Record the entry under `## Answered` with `**Answer:** Approved. <link to the new issue> (user)`, and start the next cycle. The job keeps its id, branch and pack.
  - **The owner declines it.** Record the entry under `## Answered` with `**Answer:** Declined. <the owner's words> (user)`, and continue with the answers to the other questions.

**Every question gets an answer before the build.** A question's `**Blocking:**` label sets the order in which you ask, not whether the build waits: while any entry is under `## Open`, set `waiting: questions` and start no builder. When the owner says to take the recommendations, record each one as its answer, `**Answer:** <the recommended option>. Recommendation taken. (user)`.

**On `pass`, show what the spec review decided.** List every `(enrich)` answer in `questions.md` written since the interview, one line each: its `Q<n>`, its title and what it settled. Ask it as one blocking question, `Q<n>: Keep the spec review's fixes?`, with the recommendation to keep them all; the owner names any to overturn. An overturned fix is a changed answer (below). With no `(enrich)` answer, skip it.

When that is answered: Tracker *Spec passed*, and go to step 3b.

When the owner changes an answer after the spec review passed and before the first build round starts (also during the proof and the tests stage), record it (*Every step*, *Questions*), update the pack, and run the spec review again from the next cycle number.

Done when: a cycle returned `pass` and `## Open` is empty.
