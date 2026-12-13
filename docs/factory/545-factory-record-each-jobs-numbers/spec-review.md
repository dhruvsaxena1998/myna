## Cycle 2 (focused)

### Gaps

- Check 2 and check 9, Q22's answer (one session per job): no criterion or design step took the job from the session that claimed it before. Fixed in Q24.
- Check 3, AC2 against Q22: a session that claims its job again after another session took it kept its first `since`, so its calls from the time it didn't hold the job counted for the job. Fixed in Q24.
- One job's events go to another job's log, a crash in the claim after the `claim` line and before the claim file, when the session claimed another job before: the old claim file stayed, so the hooks logged to the earlier job. Fixed in Q24 (AC25).
- Check 11, one source, which session holds a job: the new value is in each session's claim file, the job's `session` file and the log, with no note on where a claim takes effect or the order of the writes. Fixed in Q24.
- Check 3, *Out of scope* against Q23: "logs for jobs that ran before this merges" also read as the jobs in flight that Q23 logs. Fixed in Q25.

### Notes for the builder

- AC24's race case: start both claims as child processes at once and repeat it a few times; assert on which session's later `stop` lands, not on the order of the two `claim` lines.

## Cycle 1 (full)

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local, text-free record of what happened while it ran: each end of the foreman's turn with its token counts, each message marked as the owner's or not, each agent's start and end with its type and token counts, the job's stage at each of these, and the prices the job pinned when it started. Jobs that run at the same time keep separate records.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the record exists is lost.
- **Not asked:** The ledger itself, deleting the record after the merge, a report across jobs, records for jobs that ran before the merge, marking numbers `partial`.
- **Unsure:** Whether a job already in flight on the merge day gets a log and a price pin. Whether events of a claimed session that turns to unrelated work go to the job.
- **Compared with Q9:** The restatement matches Q9 line by line. One difference with the slice's parent: #546 *Shared decisions* (from Q1) keeps owner wait broken down by reason (questions, test sign-off, PR approval), and the pack recorded no reason.

### Gaps

- Step 1, goal (#546 *Shared decisions*, Q1): no line held the reason for an owner wait, so slice 2 could not break owner wait down by reason. Fixed in Q18. [states]
- Words: *Owner wait* in `context.md` had no reason, against #546's definition. Fixed in Q18. [states]
- One job's events go to another job's log, calls not yet counted when the session claims another job: a `Stop` summed every uncounted call since the session's first claim into job B. Fixed in Q11. [break] [code]
- Check 1, AC2: "keeps the session's first claim time" named no observable outcome. Fixed in Q11. [format]
- Check 10, AC10 fell back to the claimed job for a `SubagentStop` with no start record, which can put job A's agent in job B's log. Fixed in Q12. [break]
- Check 2, agents started before the session's first claim: AC10's fallback counted their calls for the claimed job, against Q10. Fixed in Q12. [states]
- Design, hook steps 4 and 5 against AC11: a `SubagentStop` wrote nothing when the session's claim was removed or the claimed job ended, though its agent started under an active job. Fixed in Q12. [code]
- Check 2, `/clear` while an agent of the job runs: the stop carries a new session id and found no start record under it. Fixed in Q12, with A16. [states] [break]
- An API call is counted twice, stale-lock takeover: two `Stop` hooks could both remove a stale lock and both count. Fixed in Q13. [break]
- Check 2, quit or crash while a `Stop` holds the lock: no criterion proved a later `Stop` takes a stale lock. Fixed in Q13. [states]
- Check 2, a second `Stop` while the first holds the lock wrote no `stop` line, so the turn's end time was lost. Fixed in Q13. [states]
- Check 2, a damaged `main.json`: read as empty it counts again, read as an error every later stop is lost. Fixed in Q13. [states]
- A hook disturbs a session, runs long on the normal path: no criterion bounded a hook with no fault, with or without a claim. Fixed in Q14. [break] [code]
- Check 1, AC16: the 5 s bound equalled the script's own 5 s timer. Fixed in Q19. [format]
- Text is stored, message ids: `main.json` kept each `message.id` as read, with no check. Fixed in Q15. [break]
- Text is stored, the A4 probe wrote the first 30 characters of every prompt, typed ones included. Fixed in Q15. [break]
- A job's state or the price table is damaged, two prices runs at once: a run removed the other run's temporary file. Fixed in Q16. [break] [states]
- A job's state or the price table is damaged, a `prices.md` that doesn't parse: no criterion said what the script does. Fixed in Q16. [break] [states]
- Check 7 and check 2, a re-run of the prices script replaced the pin with a later day's table, against Q5. Fixed in Q16. [format] [states]
- Data an older build wrote: a `state.md` with no `prices` field or a `prices` value that is not valid JSON had no criterion in the hooks. Fixed in Q16. [break]
- Check 11, one source, the price table: no note on the order of the writes to `prices.md` and `state.md`. Fixed in Q16. [break]
- Consistent, intake step 4 and the factory skill's *State* rule: the foreman's later writes of `state.md` could drop the `prices` line. Fixed in Q16, with A15. [code] [break]
- Check 11, one source, the claim: no note on the order of the claim file and the `claim` line, or what a crash between them leaves. Fixed in Q17. [break] [states]
- Check 2, a claim of a job with no `stage` or a stage outside the list. Fixed in Q17. [states]
- Assumption not listed: the agent's transcript is complete at `SubagentStop`. Fixed in Q20 (A12). [break] [code]
- Assumption not listed: a second `SubagentStop` is a repeat, not a resumed agent. Fixed in Q20 (A13). [break]
- Assumption not listed: every line of one `message.id` carries the final `usage`. Fixed in Q20 (A14). [code]
- Assumption not listed: a single writer of `state.md`. Fixed in Q20 (A15). [break]
- Check 6, risk: *Risk* didn't say why the `spawnSync` calls and the rewrite of `state.md` don't match *Concurrency* or *User data loss*. Fixed in Q19. [code]
- Check 1, AC8: "any tag in the hook's list" passed with an empty list. Fixed in Q19. [format]
- Check 1, AC20: no printed line for a failed fetch with no table. Fixed in Q19. [format]
- Check 1, AC18 and AC19: "today" named no clock. Fixed in Q19. [format]
- Check 8, the item "An API call is counted twice" linked no question. Fixed in Q19. [format]
- Words: `GLOSSARY.md` *Trace* avoids "log" and "event", and the pack added no `_Avoid_` line, no *Event* entry and no definition of a session. Fixed in Q19. [states]
- Check 2, a claimed session's unrelated work, and a second session that claims the same job: no criterion or *Out of scope* line. Asked in Q22. [states]
- Check 2, a job already in flight on the merge day: two readings of whether it is logged and pinned. Asked in Q23. [states]
- Check 5, sized: 23 criteria in two groups that can ship apart. Asked in Q21. [format]

### Notes for the builder

- Read `stage` and `waiting` the way `factory-resume.sh` `value()` does: drop a trailing ` # …` comment and surrounding quotes. The template in `format.md` *Runtime state* shows `stage: build            # spec | …`.
- In the tests, override or delete the inherited `CLAUDE_CODE_SESSION_ID` and `CLAUDE_PROJECT_DIR`, and run every script from a temporary repository. `pnpm test:unit` runs inside a Claude session, and an inherited value could write to the real `factory/state/`.
- AC3, AC19 and AC20 say the script prints one line. Run the script with `node` in the tests, because `pnpm` adds its own header and `ELIFECYCLE` lines.
- To keep AC16's 1 s on the no-claim path, find the main checkout without starting `git` when you can: a linked worktree's `.git` file names `<main>/.git/worktrees/<name>`.
