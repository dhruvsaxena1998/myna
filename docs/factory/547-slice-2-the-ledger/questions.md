## Open

## Answered

### Q18: What does machine time show when owner wait is partial?

**Answer:** (b) Machine time is the time the log places as machine time: the foreman's turns, subagent runs with a start and a stop, and gaps that end with a message the owner didn't type. Time the log can't place goes in a third number, `unknown`. Owner wait, machine time and `unknown` add up to the whole job, and both `partial` numbers are lower bounds. Recommendation taken. (user)

Q9 makes machine time the whole job minus owner wait. Q13 makes every `partial` number a lower bound. When the log has a gap that can't be bounded (a subagent run with no stop, a lost message line, a log that starts late), owner wait adds nothing for it and is a lower bound. Machine time then gets that time, so it is an upper bound, and its `partial` mark means the opposite of what Q13 says.

- (a) Keep Q9's rule: machine time is the whole job minus owner wait. When owner wait is `partial`, machine time is marked `partial` too, and the ledger says that for machine time this mark means "at most".
- (b) Machine time is the time the log shows as machine time: the foreman's turns, the subagent runs with a start and a stop, and the gaps that end with a message the owner didn't type. Time the log can't place goes in neither number but in a third one, `unknown`. Then owner wait, machine time and `unknown` add up to the whole job, and both `partial` numbers are lower bounds. With no gap in the log, `unknown` is 0 and the result is the same as (a).

Recommendation: (b). Every `partial` number keeps the one meaning Q13 gave it, and `unknown` shows how much of the job the log missed. The spec's criteria AC4, AC7, AC8 and AC9 follow (b) until this is answered.

### Q8: How does the script tell which stage a step commit belongs to?

**Answer:** (a) A `Factory-Stage: <stage>` git trailer on every step commit, the stage `state.md` says right after the step; the job was in that stage until the next step commit. Commits without it make the stage minutes `partial`. Recommendation taken. (user)

Step commits today have free subjects ("factory 545: spec review cycle 3, 11 fixed"), so a script can't read the stage from them.

- (a) A git trailer on every step commit, `Factory-Stage: <stage>`, the stage `state.md` says right after the step. The job was in that stage from that commit until the next one. The factory skill's *Commit and push* rule adds it.
- (b) A fixed subject, `factory <id> <stage>: <what happened>`.
- (c) No change to commits: take the stage times from the `stage` field of the job log's lines.

Recommendation: (a). The subject stays free for people, the trailer is easy to parse, and the times stay in git, which survives a lost or partial log. Commits without the trailer (this job's first ones, and every job before this merges) make the stage minutes `partial`.

### Q9: Which gaps are owner wait, and what is machine time?

**Answer:** (a) A gap (the foreman's turn ended, no subagent of the job running) is owner wait when it ends with a message the owner typed or with a claim; its reason is the `waiting` at the `stop` that started it, or `none` when that was `null`. Any other gap is machine time. Machine time is the whole job, intake to the ledger run, minus owner wait. Recommendation taken. (user)

#546 says owner wait counts only while the foreman's turn has ended and no subagent of the job runs. A gap like that ends with the next message, which is the owner's or not (a finished background command, a subagent's report), or with a claim from a new session.

- (a) A gap is owner wait when it ends with a message the owner typed or with a claim. Its reason is the `waiting` value at the `stop` that started it, or `none` when that was `null` (the owner left without being asked anything). A gap that ends with a message the owner didn't type is machine time, since the factory was waiting on its own work (the gate in the background). Machine time is then the whole job, from intake to the ledger run, minus owner wait.
- (b) Count only gaps whose `waiting` is set (questions, tests, approve, and so on). Gaps with `waiting: null` that end with the owner's message are a third number, "idle".
- (c) Machine time is only the time the foreman's turn or a subagent ran, and every other gap is either owner wait or idle.

Recommendation: (a). It needs no third bucket, every minute of the job lands in one of two numbers, and `none` shows the time the owner was away without being asked.

### Q10: Do the stage minutes include the owner wait in that stage?

**Answer:** (a) Each stage row shows its minutes from git and, beside them, the owner wait inside that stage from the log. Recommendation taken. (user)

- (a) Each stage row shows its minutes from git (owner wait included) and, beside them, the owner wait inside that stage from the log. Working minutes are the difference.
- (b) Stage minutes from git only, with owner wait as one separate total.

Recommendation: (a). A stage with 2 days of minutes is a slow stage or a weekend of waiting; the row should say which.

### Q11: What does `ledger.md` look like?

**Answer:** (a) YAML frontmatter with every number and `v: 1`, then tables made from the same numbers. A later version only adds keys. Recommendation taken. (user)

- (a) YAML frontmatter with every number and `v: 1`, then tables for people, made from the same numbers. A later version only adds keys.
- (b) Tables only, with the version in a first line.
- (c) A `ledger.json` beside a short `ledger.md`.

Recommendation: (a). One file, a parser reads the frontmatter, a person reads the tables, and the frontmatter is where the add-only rule applies.

### Q12: When does the ledger run, and what if it fails?

**Answer:** (a) Once, in step 7, after the gate of 7.1 passes and right before `gh pr merge`: commit `ledger.md` to the PR branch, push, merge. A job that goes back to build runs it again at the next merge and replaces the file. A script that exits 1 doesn't stop the merge; the foreman shows the owner its line once. Abandoned jobs get no ledger. Recommendation taken. (user)

- (a) Once, in step 7, after the gate of 7.1 passes and right before `gh pr merge`. The foreman commits `ledger.md` to the PR branch, pushes, then merges. When the job goes back to build from 7.1, the next merge runs it again and replaces the file. When the script exits 1, the foreman merges without a ledger and shows the owner the line it printed, as for a failed claim (#545 Q35). Abandoned jobs get no ledger.
- (b) As (a), and also once when the PR opens, so the owner sees the numbers so far while reviewing.
- (c) As (a), but a failed script stops the merge until it is fixed.

Recommendation: (a). One run, final at the merge, and the numbers never hold up a working change.

### Q13: What does a number with missing events show?

**Answer:** (a) The sum of what was recorded, marked `partial`: a lower bound, never a guess. A gap that can't be bounded adds nothing and marks the number `partial`. Recommendation taken. (user)

Gaps the script can see: no log at all, a log that starts after intake, a subagent start with no stop, commits with no trailer, a model with no price, `prices: none`.

- (a) The sum of what was recorded, marked `partial`. A lower bound, never a guess. A gap that can't be bounded (a subagent that started and never stopped, so the wait after it is unknown) adds nothing and marks the number `partial`.
- (b) No number at all, only `partial`.

Recommendation: (a). A lower bound still tells the owner something, and the mark says not to trust it as a total.

### Q14: Keep or delete the job log after the merge?

**Answer:** (a) Keep `factory/state/<id>/log.jsonl` after the merge. Recommendation taken. (user)

- (a) Keep `factory/state/<id>/log.jsonl`. It is local, small, holds no text, and lets a fixed script compute a ledger again.
- (b) Delete it once the ledger is committed.

Recommendation: (a). Nothing reads it after the merge, but nothing grows from keeping it, and the rest of `factory/state/<id>/` stays too.

### Q15: How is the size of the change counted?

**Answer:** (a) Files changed, lines added and lines removed in the PR's diff against `main`, without the job's own pack. Recommendation taken. (user)

- (a) Files changed, lines added and lines removed in the PR's diff against `main`, without the job's own pack.
- (b) The same, with the pack included.
- (c) The same as (a), split into code and docs.

Recommendation: (a). The pack's size says how much the factory wrote about the change, not how big the change is.

### Q16: Break tokens and cost down further than by stage?

**Answer:** (b) Total, per stage, per model and per subagent type. Recommendation taken. (user)

- (a) Total and per stage only, as the issue says.
- (b) Also per model and per subagent type.

Recommendation: (b). Prices differ by model, so the model split explains the cost, and the subagent split shows which agent cost most.

### Q17: How are questions counted?

**Answer:** (a) Questions in total, split by who answered (the owner or the spec review), plus open ones and superseded answers. Recommendation taken. (user)

- (a) Questions in total, split by who answered (the owner or the spec review), plus open ones and superseded answers.
- (b) One total and the superseded count.

Recommendation: (a). Questions the spec review settled itself and questions that waited on the owner tell different stories.

### Q1: The goal, in my words

**Answer:** After each factory job's PR opens, a script computes `ledger.md` in the job's pack, and the foreman commits it before the merge. The ledger holds numbers only: minutes per stage, spec review cycles, build rounds, blocking findings per round, questions and superseded answers, the size of the change, tokens and cost in total and per stage at the prices the job pinned at its start, owner wait by reason, and machine time. Stage times come from the job branch's step commits, by author date; waits and tokens from slice 1's job log; counts from the pack. Where events are missing, the number is marked `partial`, never guessed. The problem: slice 1 writes raw events, but nothing turns them into a job's numbers, so nobody can tell whether a change to the factory made jobs faster, cheaper or lighter on the owner. Not asked: a report across jobs, ledgers for past or abandoned jobs, any UI. (user)

### Q2: No text in the ledger

**Answer:** No prompt text, message text or tool content is stored or shown. The ledger holds numbers only. (from #546)

### Q3: Owner wait, by reason

**Answer:** Owner wait is any time the factory waits on the owner, whatever its length, broken down by reason: questions, test sign-off, PR approval. (from #546)

### Q4: Owner wait while a subagent runs

**Answer:** Owner wait counts only while the foreman's turn has ended and no subagent of the job is running. (from #546)

### Q5: A failed hook

**Answer:** A hook that fails exits 0 in silence, and the ledger marks its numbers `partial`. (from #546)

### Q6: Prices

**Answer:** Prices come from models.dev, fetched at most once a day. Each job keeps the prices of its start day. (from #546)

### Q7: Which jobs

**Answer:** Metrics start with the first job after slice 1 merges. Past jobs get no log or ledger. (from #546)
