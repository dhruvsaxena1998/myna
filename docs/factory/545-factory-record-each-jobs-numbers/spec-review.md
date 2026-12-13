## Cycle 16 (focused, then full)

The focused part checked what cycle 15 changed (`git show e2f2f106`; nothing changed in the pack since that commit): AC6's `Stop` from the job's linked worktree and AC18's prices run from it (Q55), design step 2 of the prices, hook step 3, which finds the main checkout from `CLAUDE_PROJECT_DIR`, and the *Must never happen* items that name AC6 and AC18; and AC23's sentence on a Claude Code session with the `Session` row and the sentence under *Glossary terms from `GLOSSARY.md`* (Q56). The prices script and the hooks now find the main checkout as the claim and `factory-resume.sh` do, and AC6 and AC18 catch a script that uses its own folder. `GLOSSARY.md` has **Dictation session** and **Meeting session**, as the pack names them. It found no gap, so a full check ran, and found none. Q21 already settled the split.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text, written by hooks once a session claims the job: each claim, each end of the foreman's turn with its token counts per model and the origins of the prompts it read, each message marked as the owner's or not, each run of a subagent from start to stop with its type and the token counts of its new calls, and at each line the job's stage and `waiting` reason. At intake the job pins the day's prices from models.dev. One session holds a job at a time, jobs that run at once keep separate logs, each API call counts once, the hooks and scripts use the main checkout's state from any worktree, and a failed hook, claim or prices run never disturbs the session or stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices, removing old session and agent files.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, going on after a failed script from Q35, the origin from Q43, and agent runs from Q44 and Q45.

### Gaps

No gaps.

### Notes for the builder

- AC4 checks only the main checkout. A hook run from a linked worktree in a session with no claim should also make nothing under the worktree: find the main checkout first, and make no folder before the claim and the job's `session` agree (hook step 4).
- AC18's worktree case can build its linked worktree the way `tests/factory-resume.node-test.mjs` does (`git worktree add --detach`), and run the script with that folder as its `cwd`.

## Cycle 15 (focused, then full)

The focused part checked what cycle 14 changed (`git show e89720f6`; nothing changed in the pack since that commit): the `Transcript` row of `context.md`'s glossary, its sentence under *Glossary terms from `GLOSSARY.md`* (Q54), and AC23's sentence on a Claude Code transcript. They agree with each other and with `GLOSSARY.md`'s first line and **Transcript tools**, and the pack's other uses of transcript all mean Claude Code's files. It found no gap, so a full check ran, and found the gaps below. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text, written by hooks once a session claims the job: each claim, each end of the foreman's turn with its token counts per model and the origins of the prompts it read, each message marked as the owner's or not, each run of a subagent from start to stop with its type and the token counts of its new calls, and at each line the job's stage and `waiting` reason. At intake the job pins the day's prices from models.dev. One session holds a job at a time, jobs that run at once keep separate logs, each API call counts once, and a failed hook, claim or prices run never disturbs the session or stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices, removing old session and agent files.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, going on after a failed script from Q35, the origin from Q43, and agent runs from Q44 and Q45.

### Gaps

- Way to break "One job's events go to another job's log" and the promise that each job pins its prices, a session or intake run from a linked worktree: only the claim was tested from a worktree (AC1); no criterion required the hooks or the prices script to use the main checkout's `factory/state/`, and design's prices steps did not say where they read `state.md`, so a script that used its own folder would find no state and write nothing with every test passing. Fixed in Q55.
- Check 3, `GLOSSARY.md`: its **Dictation session** and **Meeting session** use session for parts of the app, while the claim's new entry names the foreman's Claude Code session, and AC23 did not keep them apart as it does for agent, stage, event and transcript. Fixed in Q56.

### Notes for the builder

- A hook can share the claim's way of finding the main checkout (`scripts/factory-state.mjs`); AC6's worktree case runs the hook with `CLAUDE_PROJECT_DIR` set to a `git worktree add` of the test repository, as `tests/factory-resume.node-test.mjs` builds one.
- Under Q22, the owner's message that switches a claimed session to another job (such as `/factory approve <id>` while it holds a different job) lands as a `prompt` line in the job it held, because the claim runs after `UserPromptSubmit`. That is the rule AC2 and AC8 give; keep it, and don't move the line.

## Cycle 14 (focused, then full)

The focused part checked what cycle 13 changed (`git show 4c3ebcb2`; nothing changed in the pack since that commit): the `docs/wiki/factory/pack.md` entry under `## Wiki pages`, which now names `factory/state/agents/` (Q53), the *Code* line for `format.md`, and AC22 and AC23, which they serve. The entry matches the design's files table and AC22, and the page exists with the sections the entry names. It found no gap, so a full check ran, and found the gap below. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text, written by hooks once a session claims the job: each claim, each end of the foreman's turn with its token counts per model and the origins of the prompts it read, each message marked as the owner's or not, each run of a subagent from start to stop with its type and the token counts of its new calls, and at each line the job's stage and `waiting` reason. At intake the job pins the day's prices from models.dev. One session holds a job at a time, jobs that run at once keep separate logs, each API call counts once, and a failed hook, claim or prices run never disturbs the session or stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices, removing old session and agent files.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, going on after a failed script from Q35, the origin from Q43, and agent runs from Q44 and Q45.

### Gaps

- Check 3, `GLOSSARY.md`: the pack uses transcript for Claude Code's JSONL files without defining it, while `GLOSSARY.md` uses it for the text Myna makes from a meeting (its first line, **Transcript tools**, **Chunk notes**), and AC23 did not keep the new `## Factory` entries apart from that meaning, as it does for agent, stage and event. Fixed in Q54.

### Notes for the builder

- Proof A11 found the tier threshold in `tier.size`, with `tier.type` `"context"`: read the threshold from there (design step 5 of the prices).
- The *Must never happen* failure state about the A4 probe names no criterion because it is a rule of the proof, which has already run (`proof.md:37`); nothing in the build can break it.

## Cycle 13 (focused, then full)

The focused part checked what cycle 12 changed (`git show 906039cf`; nothing changed in the pack since that commit): AC16's lock case for `SubagentStop` (Q52), the *A hook disturbs a session* failure state that names it, AC10, and design step 6's two locks. Only `Stop` takes the session's lock and only `SubagentStop` the agent's, so the swap leaves no event kind's lock case untested. It found no gap, so a full check ran, and found the gap below. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text: each claim, each end of the foreman's turn with its token counts per model and the origins of the prompts it read, each message marked as the owner's or not, each run of a subagent from start to stop with its type and the token counts of its new calls, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, jobs that run at once keep separate logs, and a failed claim or prices run never stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, going on after a failed script from Q35, the origin from Q43, and agent runs from Q44 and Q45.

### Gaps

- Check 8 and 9, the wiki pages: `factory/state/agents/`, which design adds (Q47) and AC22 puts in `format.md`, was in no `## Wiki pages` entry, so AC23 would pass a `pack.md` that leaves it out; `context.md`'s *Code* line for `format.md` also left out the folder and the job's `session` file. Fixed in Q53.

### Notes for the builder

- When a `SubagentStart` finds `agents/<agent16>` there but empty or unreadable (a start that crashed between the exclusive create and the fill), writing nothing is the safe choice: the agent has no job yet, and its stops already write nothing (AC10).

## Cycle 12 (focused)

Focused on what cycle 11 changed (`git show ea5b427c`; nothing changed in the pack since that commit): AC10's stale agent lock and damaged `agents/<agent16>.json` (Q50), AC16's 10 MB agent stop (Q51), the *Must never happen* failure states that name them, AC14, and design step 6 (`SubagentStop` and the `Stop` rule it borrows). Step 1 was skipped: *Summary* and *What changes* did not change. A gap was found, so no full check ran. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Gaps

- Way to break "A hook disturbs a session": a `SubagentStop` that finds the agent's lock held. AC10 fixes what it appends but not how long it takes, and AC16's fault matrix holds only the session's lock, so a stop that waited on the agent's lock would pass both. Fixed in Q52.

### Notes for the builder

- The stale agent lock follows the `Stop` rule: rename `agents/<agent16>.lock` to a per-process name and let only the hook whose rename succeeds remove it and `mkdir` again. AC10's stale-lock case sets the lock folder's mtime more than 30 s back with `fs.utimesSync`.

## Cycle 11 (focused)

Focused on what cycle 10 changed (`git diff 6ba4e2f8^ 6ba4e2f8`; nothing changed in the pack since that commit): AC8 and the `origins` field (Q46), AC3, AC9 to AC11, AC14, AC15 and AC24, the agent record, its counted ids and its lock in design step 6 (Q47), the *Out of scope* line of Q48, A4, A12, A13 and A18 (Q49), the `Agent run` and `Origin` rows of `context.md`, and the *Must never happen* failure states that name them. Step 1 was skipped: *Summary* and *What changes* changed only to carry Q43 to Q45, which cycle 10's restatement already holds. Gaps were found, so no full check ran. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Gaps

- Way to break "An API call is counted twice": the agent's lock that cycle 10 added, left by a killed hook and found stale by two `SubagentStop` hooks at once, had no criterion; AC7 tests this only for the session's lock. Fixed in Q50.
- Way to break "An API call is counted twice": an `agents/<agent16>.json` that is not valid JSON had no criterion; design step 6 handles it, AC7 tests only `main.json`. Fixed in Q50.
- Way to break "A hook disturbs a session", and Q31 for agents: since Q44 every stop of an agent reads all its files whole, agent files here reach 7.4 MB, and no criterion bounds that read inside the 3 s timer, so a killed stop would be read again at every later stop and the agent's calls never counted. Fixed in Q51.

### Notes for the builder

- `agents/<agent16>` is made with exclusive create and then filled, so a second `SubagentStart` or a crash can find it empty. Writing a temporary file and `fs.linkSync` to the record's name (which fails when it exists) makes the record appear whole.
- Agent files are read whole at every stop: skip lines that don't contain `"assistant"` before `JSON.parse`, as the main `Stop` can, to keep AC16's 2 s.
- Research (hook-token-usage.md:16) lists `prompt_id` as a common input field, so AC8's `prompt` hash has its input on every `UserPromptSubmit`.

## Cycle 10 (full)

Full, because cycle 9 found no gap. Since then the proof ran (`proof.md`, run 1) and the owner answered Q42 to Q45, but `spec.md` and `design.md` had not changed: the gaps below carry those answers into the pack. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text: each claim, each end of the foreman's turn with its token counts per model, each message marked as the owner's or not and, from a later stop, its origin, each run of a subagent from start to stop with its type and the token counts of its new calls, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, jobs that run at once keep separate logs, and a failed claim or prices run never stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, going on after a failed script from Q35, the origin from Q43, and agent runs from Q44 and Q45.

### Gaps

- Check 3, the pack against the owner's answers: AC8 and design step 6 still relied on a tag for every case, which the proof found wrong for a scheduled task, and Q43's origin had no field, while an append-only log can't add it to the `prompt` line. Fixed in Q46.
- Check 3, the pack against the owner's answers: AC9 to AC11, AC14 and the `.done` marker counted an agent once at its first stop, against Q44 and Q45; Q44 ("each stop with new calls writes a line") and Q45 (each run read from start to stop) read two ways for a stop with no new call. Fixed in Q47.
- Way to break "An API call is counted twice": two `SubagentStop` hooks of one agent at once (the proof saw two 2.4 s apart) had no lock and no criterion. Fixed in Q47.
- Way to break "One job's events go to another job's log": an agent that starts again after the session claimed another job, or after another session took the job, had no rule, and AC3 and AC24 sent every `SubagentStart` through the claim. Fixed in Q47.
- Way to break "An API call is counted twice": an agent's calls in two transcript files across a `/clear` had no criterion. Fixed in Q47.
- Way to break "Text … is stored": `prompt_id`, `promptId`, `turnOrigin` and an `agent_id` used to name files were new inputs that AC15 didn't cover. Fixed in Q46 and Q47.
- Check 2, a quit partway: the last call before a `/clear`, which lags past its `Stop` (proof A5), is lost, and no criterion or *Out of scope* line said so. Fixed in Q48.
- Step 3, assumptions: A4, A12 and A13 still read as the probe's guesses after the proof found them wrong, and Q43's reliance on the transcript's user line (`promptId`, `turnOrigin`, `timestamp`) was not listed. Fixed in Q49 (A18, probe needed).

### Notes for the builder

- The `turnOrigin` count over local transcripts also found `sdk`; it is a name, so it is written as is.
- Tool-result user lines share their prompt's `promptId` but carry no `turnOrigin`; taking only lines with a string `turnOrigin` keeps one entry per prompt.
- The proof saw 24 `SubagentStop` events with no start in one run, all on the no-record path; checking the record before reading any transcript keeps them cheap.

## Cycle 9 (focused, then full)

The focused part checked what cycle 8 changed (`git diff c076a023^ c076a023`; nothing changed since that commit): AC23 and the `context.md` glossary (Q41), against `GLOSSARY.md` **Step**, **Trace** and **Add-on event**, the `stage` list of `format.md` *Runtime state*, and design order step 6 and the log line's `stage`. It found no gap. The full check found no gap either.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text: each claim, each end of the foreman's turn with its token counts per model, each message marked as the owner's or not, each subagent's start and stop with its type and token counts, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, jobs that run at once keep separate logs, and a failed claim or prices run never stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, and going on after a failed script from Q35.

### Gaps

No gaps.

### Notes for the builder

- The `Stage` row of `context.md` is a pack word, not a fifth `GLOSSARY.md` term: AC23 asks only that the `## Factory` entries say factory stage where they name a job's stage, apart from **Step**.
- Intake step 3 writes `state.md` and step 4 writes `models`; the claim and the prices run go after step 4 (AC22), so `factory/state/<id>/state.md` exists when the claim checks it.

## Cycle 8 (focused, then full)

The focused part checked what cycle 7 changed (`git diff 1f7dd15a^ 1f7dd15a`; nothing changed since that commit): AC2 (Q40), against design claim steps 4 and 7, AC3, AC6, AC24 and AC25. It found no gap. The full check found 1 gap, fixed. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text: each claim, each end of the foreman's turn with its token counts per model, each message marked as the owner's or not, each subagent's start and stop with its type and token counts, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, jobs that run at once keep separate logs, and a failed claim or prices run never stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, and going on after a failed script from Q35.

### Gaps

- Check 3, every word against `GLOSSARY.md`: **Step** lists stage under `_Avoid_` and **Add-on event** is the browser add-on's, while the new `## Factory` entries speak of the job's stage and add a plain **Event**; AC23 kept them apart only from **Trace**, **AI log** and **Agent**. Fixed in Q41.

### Notes for the builder

- After `/clear` the session has a new id and so no claim; the factory skill already says the session is no job's foreman until the owner types `/factory <id>`, which claims. The events between the two are lost, as Q6 allows.

## Cycle 7 (focused)

Focused on what cycle 6 changed (`git diff 3f14fcd6 30b73aca`; nothing changed since cycle 6's commit): AC2 (Q37), AC23 and the *Subagent* entry of `context.md` (Q38), A17 (Q39), and what they touch (AC3, AC6, AC24, design claim step 7, the `## Factory` entries, AC13). Step 1 was skipped: *Summary* and *What changes* didn't change. A gap was found, so no full check ran. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Gaps

- Check 3, AC2 against design claim step 7 and AC24: a session whose claim names job A, while A's `session` file is missing or unreadable and no other session claimed A, re-claims A. AC2 ("no other session's claim in between") keeps the calls since the first claim; step 7 starts afresh, as AC24's take-back does. Fixed in Q40.

### Notes for the builder

- The AC2 test can cover the new case by deleting `factory/state/<id>/session` between two claims of the same session and checking that the next `stop` counts only calls at or after the second claim.

## Cycle 6 (focused, then full)

The focused part found nothing to check: the pack had no change since cycle 5's commit. The full check found 3 gaps, all fixed. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log of numbers with no text: each claim, each end of the foreman's turn with its token counts per model, each message marked as the owner's or not, each subagent's start and stop with its type and token counts, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, jobs that run at once keep separate logs, and a failed claim or prices run never stops the job.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), one session per job from Q22, a job in flight on the merge day from Q23, and going on after a failed script from Q35.

### Gaps

- Check 3, AC2 against design claim step 7: "a second claim of the same job" also read as a session that claimed A, then B (or failed a claim, AC3), then A again, whose calls in between AC2 kept and the design drops. Fixed in Q37.
- Check 3, every word against `GLOSSARY.md`: the new `## Factory` entries speak of the job's agents, and `GLOSSARY.md` **Agent** is the coding-agent CLI Myna runs; nothing kept them apart. Fixed in Q38.
- Assumption not listed: AC13 and slice 2 find a model's prices by the transcript's `message.model`, which must be the models.dev key; a different name loses `above` and the price in silence. Fixed in Q39 (A17).

### Notes for the builder

- The last failure state of the first *Must never happen* item (the A4 probe) names no criterion: the probe is the prover's, not the build's, and A4's text is its guard. The prover runs it as A4 says.
- `<synthetic>` appears as `message.model` in local transcripts; the model pattern turns it into `unknown`, and its calls have zero usage, so it adds an `unknown` entry to a `stop` line. Skipping lines with that model is a fine choice.

## Cycle 5 (focused)

Focused on what changed since cycle 4's commit (`git diff d4cbf2f5`): Q35's answer, and what it touches (AC3, AC20, AC22, design's claim and prices sections). Step 1 was skipped: *Summary* and *What changes* didn't change. A gap was found, so no full check ran. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Gaps

- Check 2, the error state AC3 and AC20 create: Q35's answer (go on, show the printed line once) was in no criterion or design step, so nothing would make the builder write the rule or the review check it. Fixed in Q36 (AC26).

### Notes for the builder

- AC26 covers only an exit 1. A prices run that exits 0 after a failed fetch (AC20) also prints a line; showing it to the owner is the skill's choice and no criterion asks for it.

## Cycle 4 (focused)

Focused on what cycle 3 changed (`git diff 400a3ce2^ 400a3ce2`): AC3, AC4, AC6, AC8, AC16, AC20, AC22, AC24, A4, the *Must never happen* items they name, design claim steps 6 and 7, hook step 4, prices steps 2 and 6, and the `overview.md` entry and *Out of scope* line. The pack had no change since cycle 3's commit. Step 1 was skipped: *Summary* and *What changes* didn't change. A gap was found, so no full check ran. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Gaps

- Check 11, one source, which session holds a job: the note said the `claim` lines also record the holder, but a claim whose `<id>/session` write fails after its append (AC3's new case) leaves a line naming the new session while the earlier session keeps the job and keeps logging. Fixed in Q34.
- Check 2, the error state AC3 and AC20 create: the claim and the prices script exit 1, and no criterion says whether the foreman stops the job, goes on and tells the owner, or goes on in silence. Asked in Q35.

### Notes for the builder

- AC16 bounds the first `Stop` after a claim at 20 MB; above what the 3 s timer allows, a `Stop` that writes no `main.json` makes every later `Stop` read the file again. Lines dated before `since` never count, so the first `Stop` can record its progress (or start near the end) without reading the whole file each time.

## Cycle 3 (focused, then full)

The focused part found nothing to check: the pack had no change since cycle 2's commit. The full check found 11 gaps, all fixed. Q21 already settled the split, so no `Split into` or `Cut scope` question is added.

### Goal, in my words

- **Goal:** From the day this merges, each factory job keeps a local log with no text: each claim, each end of the foreman's turn with its token counts per model, each message marked as the owner's or not, each agent's start and stop with its type and token counts, the job's stage and `waiting` reason at each of these, and the prices the job pinned at intake. One session holds a job at a time, and jobs that run at once keep separate logs.
- **Problem:** The factory records no numbers while a job runs, so the ledger of #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost.
- **Not asked:** The ledger and deleting the log after the merge (#547), a report across jobs, logs for jobs that ended before the merge, marking numbers `partial`, OpenTelemetry, fast mode prices.
- **Unsure:** Nothing the pack leaves open.
- **Compared with Q9:** It matches Q9. The `waiting` reason comes from #546 *Shared decisions* (Q18), and a job in flight on the merge day is logged from its next claim with no pin (Q23).

### Gaps

- Check 3, AC4 against AC11: AC4 said a session with no claim writes no file, and AC11 has an agent of a session whose claim was removed write its `agent-stop` line. Fixed in Q26.
- Check 3, AC24 against AC11 and design hook step 4: "no line from a hook" for a job with no `session` file read two ways for an agent's `SubagentStop`. Fixed in Q26.
- Check 3, AC6 against AC2 and AC24: AC6 counted calls from the session's first claim, which a claim of another job or a job taken back resets. Fixed in Q26.
- Check 2, a write refused in the claim: no criterion for a `session` file or claim file that can't be written after the `claim` line is appended. Fixed in Q27.
- A job's state is damaged, a `prices` line that is neither a table nor `none`: prices step 6 added a second `prices` line. Fixed in Q28.
- Assumption not listed, and a typed message marked wrongly: the notices of a background command and a Monitor, which the foreman uses for the gate, weren't among A4's cases or AC8's tags. Fixed in Q29.
- Text is stored, the A4 probe: a typed message that starts with `<` had its text up to the first `>` written. Fixed in Q30.
- A hook disturbs a session, and the job's stops are lost: no criterion that the first `Stop` after a claim over a long transcript ends before the hook's own timer, which would leave every later `Stop` of the job reading it again. Fixed in Q31.
- Check 2, slice 2 reads the pinned prices: no criterion or design step gave the shape of the `prices` JSON. Fixed in Q32.
- Check 3, the wiki: `overview.md` *How it works today* says the factory has no usage records, and `context.md` didn't list that line. Fixed in Q33.
- Check 2, old files: *Out of scope* named the old session folders and not the files under `factory/state/agents/`. Fixed in Q33.

### Notes for the builder

- For AC16's 20 MB first read, test each line for `"type":"assistant"` before `JSON.parse`, and parse only those lines.
- Run `pnpm factory:claim` and `pnpm factory:prices` from the main checkout in the factory skill's rule. A job's worktree branched before this merges has neither script, and Q23 logs such a job from its next claim.
- A foreman session opened before the merge has no hooks registered (Claude Code reads `.claude/settings.json` hooks when a session starts), so a job in flight logs only its claim lines until a new session claims it. Say so in the PR body; slice 2 marks it `partial` (Q23).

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
