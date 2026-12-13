## Open

### Q57: Keep the spec review's fixes since Q42?

**Blocking:** yes — the fixes set rules the build follows, and the owner hasn't seen them.

The spec review passed again in cycle 16. Its answers since Q42, marked `(enrich)`, are Q46 to Q56. Each one is listed in the foreman's message of this round with what it settled.

- (a) Keep them all.
- (b) Keep them all except the ones the owner names.

Recommendation: (a).


## Answered

### Q56: "Session" in the pack and in `GLOSSARY.md`

**Answer:** AC23 requires a `## Factory` entry of `GLOSSARY.md` that names a session to call it a Claude Code session, apart from **Dictation session** and **Meeting session**, and `context.md` names both entries. `GLOSSARY.md` uses session for those two parts of the app, and the claim's entry must name the foreman's session, the same clash Q38, Q41 and Q54 settled for agent, stage, event and transcript. (enrich)

### Q55: The hooks and the prices script run from a linked worktree

**Answer:** AC6 now requires a `Stop` whose `CLAUDE_PROJECT_DIR` is the job's linked worktree to append to the main checkout's log, and AC18 runs the prices script from the job's linked worktree and requires it to write the main checkout's `prices.md` and `state.md`. Design step 2 of the prices finds the main checkout as the claim does. `factory/state/` exists only in the main checkout (`AGENTS.md`, *Worktrees*), and only the claim (AC1) was tested from a worktree, so a hook or a prices script that used its own folder would find no state and write nothing, with no test failing. (enrich)

### Q54: "Transcript" in the pack and in `GLOSSARY.md`

**Answer:** `context.md` defines a transcript as a Claude Code transcript, the JSONL file of a session's or an agent's messages and API calls, apart from a meeting's transcript, and AC23 requires a `## Factory` entry of `GLOSSARY.md` that names a transcript to say Claude Code transcript. `GLOSSARY.md` uses transcript for the text Myna makes from a meeting (its first line, **Transcript tools**, **Chunk notes**), and the pack uses it for Claude Code's files without saying so, as Q38 and Q41 found for agent, stage and event. (enrich)

### Q53: The agents folder in the wiki and `format.md` entries

**Answer:** `context.md` now names `factory/state/agents/` in the `docs/wiki/factory/pack.md` entry under `## Wiki pages`, next to the sessions folder, and its *Code* line for `format.md` lists the job's `session` file and the agents folder, as AC22 already does. Cycle 10 added the folder (Q47), but the wiki entry was not updated, so a `pack.md` that left the folder out would pass AC23 while the page no longer described what the factory writes (`AGENTS.md`, *Shipping*). (enrich)

### Q52: A `SubagentStop` that finds the agent's lock held

**Answer:** AC16's fault matrix now runs `SubagentStop` with the agent's lock (`agents/<agent16>.lock`) held by another hook, as it runs the other events with the session's lock held: the hook exits 0, prints nothing and returns within 5 s. Cycle 10 added the agent's lock (Q47) and AC10 says the stop that finds it held appends `"tokens":{}`, but no criterion bounded how long that stop may take, so one that waited for the lock would pass AC10 and could still run long. *A hook disturbs a session* names both locks. (enrich)

### Q51: An agent's stop over large transcript files

**Answer:** AC16 adds a no-fault case: a `SubagentStop` of an agent with a start record, whose transcript files hold 10 MB that no stop counted, appends its `agent-stop` line within 2 s, and *A hook disturbs a session* lists the failure state. Since Q44 the hook reads every file of the agent whole at each of its stops, and agent files in this repo reach 7.4 MB (138 are over 1 MB). A stop killed by the hook's 3 s timer writes no `agents/<agent16>.json`, so every later stop would read the same files again and the agent's calls would never be counted: the case Q31 settled for the main transcript. (enrich)

### Q50: An agent's stale lock and a damaged record of its counted calls

**Answer:** AC10 now tests both, as AC7 does for the session: given an agent's lock older than 30 s, two `SubagentStop` hooks of the agent started at once count each call once between them; given an `agents/<agent16>.json` that is not valid JSON, the next stop appends `"tokens":{}` and no later stop counts a call that was in the agent's files then. *An API call is counted twice* lists both failure states. Design step 6 already handles them by the `Stop` rule (Q47); only the criteria were missing. (enrich)

### Q49: The proof's results in *Assumptions*

**Answer:** A4, A12 and A13 now state what the proof found, `settled` with their `proof.md` lines, and name the question that changed the design (Q43, Q44, Q45). A18 is new and `probe needed`: the design of Q43 relies on the transcript's user line of a prompt carrying `promptId`, `turnOrigin` and a `timestamp` by the next `Stop` or a later one. The proof saw the first two (`proof.md:35`), and a count over this repo's local transcripts saw a `timestamp` on every such line, but no probe has checked them from a `Stop` hook. (enrich)

### Q48: The last call before a `/clear`

**Answer:** It goes to *Out of scope* as a lost call. The proof (A5) found that the last call of a turn usually lags past its `Stop`; before a `/clear`, that call stays in the old session's transcript, which no later `Stop` reads, because the session then has a new id and transcript. It is lost, never counted twice: the loss Q6 accepts for a failed event and Q11 accepts for the turn that switches jobs. (enrich)

### Q47: Carrying Q44 and Q45 into the spec

**Answer:** AC9, AC10, AC11 and AC14 now follow Q44 and Q45, and design step 6 replaces the `.done` marker with `agents/<agent16>.json`, the agent's counted message ids. To keep the answers and the earlier criteria together:

- An agent's job is fixed at its first start that writes a line, in `agents/<agent16>`, which is never changed. Every later start and stop of the agent goes to that job, also after the session claimed another job or another session took it: Q12 and AC11 already send an agent's stop to the job it started under, and a later start is the same agent's work. AC3 and AC24 now say that only the `SubagentStart` of an agent with no start record follows the claim.
- The record keeps the time of that first start, and a stop counts only the agent's calls dated at or after it: Q10's rule, so an agent that started before the claim and starts again after it doesn't charge the job for its earlier calls.
- Every stop of an agent with a record writes an `agent-stop` line, with `"tokens":{}` when it has no new call. Q44 says each stop with new calls writes a line with only those calls; Q45 says slice 2 reads each run from its start to its stop, which needs a stop line for every run.
- Two `SubagentStop` hooks of one agent can run at once (the proof saw two stops 2.4 s apart, inside a hook's 3 s), so the agent's stop takes a lock by the `Stop` hook's rule, and AC10 tests it.
- The hook finds the agent's files as `<project>/*/subagents/agent-<agent id>.jsonl`, with `<project>` the folder of `transcript_path`. An `agent_id` that is not a plain name writes nothing, so it can't name another file, and AC15 tests it. (enrich)

### Q46: Carrying Q43 into the spec

**Answer:** AC8 now follows Q43. The log is append only (*Must never happen*: an earlier log line rewritten by a later append), so the origin can't be written into the `prompt` line. The `prompt` line gets `prompt`, the 16-character hash of `prompt_id`, and the `stop` line whose read of the transcript takes in the user line gets `origins`, which maps that hash to `turnOrigin`. Because a transcript line can lag (A5), that may be a later `stop` than the next one. A `turnOrigin` that is not a name is written as `other`, and a user line dated before the session started on the job adds nothing, as for calls (Q10). The tag check uses the three prefixes the proof found, so a pasted message, which starts with `<pasted_content`, stays the owner's. AC15 adds `prompt_id`, `promptId` and `turnOrigin` to its canary fields. (enrich)

### Q43: A scheduled task's prompt has no tag (proof A4 wrong)

**Answer:** The `prompt` line keeps the hash of `prompt_id`. At the next `Stop`, the hook finds the transcript's user line with that `promptId` and writes its `turnOrigin`, a fixed value and never text, as the `prompt` line's origin. The tag check (the three prefixes) stays as the value at the time of the hook, for a turn with no later `Stop`. AC8 changes to test both. Recommendation taken. (user)


The probe (`proof.md`, A4) found that a scheduled task, and so a `/loop` iteration, reaches `UserPromptSubmit` as plain text with the same input keys as a typed message. The other cases do have tags, at the start: `<agent-message `, `<task-notification>` and `<cross-session-message `. Two of them carry an attribute, so the hook must match prefixes. A pasted typed message starts with `<pasted_content`, so "starts with `<`" alone would mark the owner's paste as not typed. After the turn, the transcript's user line holds `turnOrigin`: `human` for a typed message, `peer`, `task_notification` or `scheduled` for the others. That value isn't there yet when `UserPromptSubmit` runs. This touches AC8, and Q4 and Q7 through the `owner` value slice 2 reads.

- (a) The `prompt` line keeps the hash of `prompt_id`. At the next `Stop`, the hook finds the transcript's user line with that `promptId` and writes its `turnOrigin`, a fixed value and never text, as the `prompt` line's origin. The tag check (the three prefixes) stays as the value at the time of the hook, for a turn with no later `Stop`. AC8 changes to test both.
- (b) Keep tags only, with the three prefixes, and accept as a known risk that a scheduled task counts as the owner. The factory runs no scheduled tasks today.
- (c) As (b), and also treat any prompt that starts with `<` and is not `<pasted_content` as not owner.

Recommendation: (a). It is exact for every case, the paste included. It reads one fixed field of the transcript, by the same rule as the token counts (Q3).

### Q44: An agent can stop more than once and gain calls (proof A12 wrong)

**Answer:** Replace the `.done` marker with a record per agent of the counted message ids, hashed, as `main.json` does for the main session. Each `SubagentStop` counts only the calls not counted before, and reads every `agent-<id>.jsonl` of that agent in the project's session folders. Each stop with new calls writes an `agent-stop` line with only those calls. Recommendation taken. (user)


The probe (`proof.md`, A12) found that one agent fired `SubagentStop` four times, with 4, 5, 6 and then 7 calls in its transcript, so its first stop missed 3 calls. An agent that runs across a `/clear` writes two transcript files, one in each session's folder, and the stop after the `/clear` names only the new one.

- (a) Replace the `.done` marker with a record per agent of the counted message ids, hashed, as `main.json` does for the main session. Each `SubagentStop` counts only the calls not counted before, and reads every `agent-<id>.jsonl` of that agent in the project's session folders. Each stop with new calls writes an `agent-stop` line with only those calls.
- (b) Keep one count per agent and accept the lost calls as a known risk.

Recommendation: (a). It counts each call once, which is the *Must never happen* item, and it loses none.

### Q45: A finished agent can start again (proof A13 wrong)

**Answer:** Treat each `SubagentStart` to the next `SubagentStop` of an agent as one run. A start writes an `agent-start` line each time. A stop whose agent has a start record writes an `agent-stop` line with its new calls (Q44). A stop with no start record and no readable transcript writes nothing, as AC10 already says. Slice 2 reads "an agent runs" from start to stop, per run. Recommendation taken. (user)


The probe (`proof.md`, A13) found that a finished agent starts again with the same `agent_id`: when its own background command finishes, which nobody asked for, and when the parent sends it a message. A repeat `SubagentStop` can also come with no `SubagentStart` before it. After almost every `Stop`, a `SubagentStop` fired with no start, no type and a transcript path that can't be read: 24 times in the run.

- (a) Treat each `SubagentStart` to the next `SubagentStop` of an agent as one run. A start writes an `agent-start` line each time. A stop whose agent has a start record writes an `agent-stop` line with its new calls (Q44). A stop with no start record and no readable transcript writes nothing, as AC10 already says. Slice 2 reads "an agent runs" from start to stop, per run.
- (b) Log only the first start and the last stop of an agent.

Recommendation: (a). The probe showed an agent working again after its first stop, and in that time the factory isn't waiting on the owner.

### Q42: Keep the spec review's fixes?

**Answer:** Keep them all. (user)


The spec review passed in cycle 9. Its answers, marked `(enrich)`, are Q11 to Q20 and Q24 to Q41. Each one is listed in the foreman's message of this round with what it settled.

- (a) Keep them all.
- (b) Keep them all except the ones the owner names.

Recommendation: (a).

### Q41: "Stage" and "event" in `GLOSSARY.md`

**Answer:** `GLOSSARY.md` **Step** lists stage under `_Avoid_`, for the steps a dictation's text passes through, and **Add-on event** is what the browser add-on reports. The new `## Factory` entries speak of the job's stage, and add a plain **Event**, and AC23 kept them apart only from **Trace**, **AI log** and **Agent**. AC23 now requires the entries to call the job's stage a factory stage, apart from **Step**, and the event's entry to keep it apart from **Add-on event**; `context.md` defines Stage and says the same. (enrich)

### Q40: AC2 and a job whose `session` file is missing

**Answer:** AC2 kept the calls between two claims of the same job when no other session claimed it in between. A job whose `session` file is missing or unreadable, with no other claim, fits that reading, while design claim step 7 keeps `since` only when the file read in step 4 named the session. AC24 already says such a job gets no line from the session's hooks, so the session doesn't hold it, and a session that takes a job back counts from that claim (AC24, Q22). AC2 now keeps the calls only while the job's `session` file still names the session, and lists when a session doesn't hold the job. (enrich)

### Q39: Transcript model names and models.dev keys

**Answer:** A17 is added to `spec.md` *Assumptions*, probe needed: the `message.model` of a transcript call is the key models.dev uses for that model. AC13 finds a model's tiers in the job's `prices` by that name, and slice 2 prices each model by it, so a name that differs (a dated id, say) would leave the job with no `above` and no price, in silence. Local transcripts and the research name the same ids for Opus and Haiku 5.5; the prover checks every model. (enrich)

### Q38: "Agent" in `GLOSSARY.md`

**Answer:** `GLOSSARY.md` defines **Agent** as the coding-agent CLI Myna runs, and this job adds the first factory terms to the same file, where owner wait's entry speaks of the job's agents. `context.md` now defines a subagent and says the new entries use that word, and AC23 requires the `## Factory` entries to say subagent, apart from **Agent**. The factory wiki pages already say subagent. (enrich)

### Q37: AC2 read two ways for a session that left the job and came back

**Answer:** AC2 said a second claim of the same job keeps counting the calls between the two claims when no other session claimed the job in between. Read literally, that covers a session that claimed A, then B, then A again, or whose claim of A a failed claim removed (AC3); design claim step 7 starts such a session on A afresh, as Q10 and Q11 say. AC2 now keeps the calls only when the session's current claim already names the job, and says a session with no current claim counts from its new claim. (enrich)

### Q36: The foreman goes on after a failed claim or prices run

**Answer:** Q35's answer was in no criterion or design step. AC26 now says the factory skill tells the foreman to go on with the job when `pnpm factory:claim` or `pnpm factory:prices` exits 1, and to show the owner the printed line once in its next message. `design.md` says the same under the claim and in *Order of steps* step 5, and *Summary* counts 26 criteria, 7 by reading. (enrich)

### Q35: What does the foreman do when the claim or the prices script exits 1?

**Answer:** Go on with the job, and show the owner the printed line once in the foreman's next message. (user)

AC3 and AC20 make `pnpm factory:claim` and `pnpm factory:prices` print one line and exit 1 (a job with no `state.md` or an unknown stage, a write that fails, a damaged `prices` line). AC22 has the foreman run them at intake and on `/factory <id>` and `/factory approve <id>`, but no criterion says what it does next. A failed claim leaves the job unlogged from then on; a failed prices run leaves the job with no pin, so slice 2 can't price it.

- (a) Go on with the job, and show the owner the printed line once in the foreman's next message. The numbers never stop a job, as a failed hook doesn't (Q6) and a failed fetch doesn't (Q8).
- (b) Stop the job and ask the owner, as for any failed step.
- (c) Go on in silence.

Recommendation: (a). The log serves the ledger, not the job, and Q6 and Q8 already let numbers be lost before work stops; the one line lets the owner fix a damaged `state.md` while it still matters.

### Q34: The `claim` lines are not the record of who holds a job

**Answer:** `design.md` *One source for each value* said which session holds a job is also in the log's `claim` lines. A claim whose write of `<id>/session` fails after its line is appended (AC3) leaves a line that names the new session while the job stays with the earlier one, whose events still reach the log. The note now says the `claim` lines record each claim that reached its append, and the two files are the only record of who holds the job. (enrich)

### Q33: The overview page's "no usage records" line, and old agent files

**Answer:** `context.md` now has the `overview.md` entry change the *How it works today* line that says the factory has no usage records since the clean-up, which the new line about the job log would contradict. *Out of scope* now names old files under `factory/state/agents/` next to the old session folders: nothing removes either. (enrich)

### Q32: The shape of a job's pinned prices

**Answer:** `design.md` prices step 6 gives the JSON of the `prices` field: `fetched`, and per model `input`, `cache_write_5m`, `cache_write_1h`, `cache_read`, `output` and `above` keyed by the tier's threshold. AC22 has `format.md` *Runtime state* give that shape, because slice 2 reads it to compute a job's cost and `format.md` is the contract it reads. (enrich)

### Q31: The first `Stop` after a claim over a long transcript

**Answer:** AC16 adds a no-fault case: a claimed session's first `Stop` over a 20 MB main transcript that no `Stop` read before appends its `stop` line within 2 s. A session that worked for hours before its claim has a transcript of that size (the largest in this repo is about 19 MB), and the first `Stop` reads it from the start. A hook stopped by its own 3 s timer writes no `main.json`, so every later `Stop` would read it again and the job would get no `stop` line again. (enrich)

### Q30: Can the A4 probe write a typed message?

**Answer:** Not any more. The A4 probe wrote the text up to the first `>` of any prompt that starts with `<`, so a typed message such as `<div> is broken` would be written. Its test hook now runs only in a session opened for the probe with `claude --settings`, whose typed messages are the probe's own fixed prompts, so no message of the owner's sessions reaches it. The *Must never happen* failure state says so. (enrich)

### Q29: Notices of background commands and Monitors

**Answer:** A4 and AC8 add a fourth and fifth case: the notice that a background command finished and a Monitor event. The foreman runs the gate in the background watched by Monitor (`AGENTS.md`, *Tests*). If those notices reach `UserPromptSubmit` with no tag in the list, each one is logged as `"owner":true` and ends an owner wait that hasn't ended, against Q7. The probe finds whether they reach the hook and with which tag. (enrich)

### Q28: A `prices` line that is neither a table nor `none`

**Answer:** The prices script leaves that `state.md` as it was and exits 1 with one line (AC20, design prices step 2), the failure model of Q8 for a `state.md` it can't read. Before, step 6 added a second `prices` line before the closing `---`, so the file held the key twice. (enrich)

### Q27: A claim whose `session` file or claim file can't be written

**Answer:** It prints one line and exits 1, and the session stays unclaimed: its later stops, prompts and agent starts write nothing (AC3, design claim steps 6 and 7). Before, only a failed append had a criterion. It is Q17's rule for the writes after the append. (enrich)

### Q26: Three criteria that read two ways after Q24

**Answer:** AC4 said a session with no claim writes no file, and AC11 says an agent of that session that started under a claim still writes its `agent-stop` line: AC4 now excludes such an agent. AC24 said a job with no `session` file gets no line from any hook, and an agent's `SubagentStop` goes to the job it started under without that check (AC11): AC24 now names the three hooks the check applies to, and design hook step 4 says a `SubagentStop` reads neither the claim nor the job's `session`. AC6 counted calls from "the session's first claim", which AC2 and AC24 reset: it now names the time the session started on the job. (enrich)

### Q25: A job in flight on the merge day, in *Out of scope*

**Answer:** *Out of scope* said logs for jobs that "ran before this merges" are out, which also reads as the jobs in flight that Q23 logs. It now says jobs that ended before the merge, and that a job in flight is logged from its next claim, with no pinned prices and so no `above`, and slice 2 marks it `partial` (Q23). (enrich)

### Q24: Carrying Q22 into the spec: one session per job

**Answer:** AC24 (test): a claim of job A by session S2 writes S2's hash in `factory/state/A/session`; S1's later stops, prompts and agent starts write nothing, an agent S1 started under A still stops into A's log, S1 takes A back with a new claim that counts only calls from then on, two claims at once leave exactly one session logging, and a missing or unreadable `session` file gets no line. AC25 (reading): the claim removes the session's earlier claim file, appends its line, writes the job's `session`, then the session's claim file, so a crash never leaves the session claimed by another job than its last line names; the old order left the earlier job's claim file in place after a crash between the line and the file. AC1 names the `session` file, AC2 keeps `since` only with no other session's claim in between, AC22 adds the file to `format.md` *Ids*. `design.md` adds the file, the check in hook step 4, the claim's new steps and the one-source note; `context.md` adds it to *Claim* and the `pack.md` wiki entry. (enrich)

### Q21: Split into: the job log, and the prices?

**Answer:** Keep one job. Recommendation taken. (user)


The spec has 23 criteria, well over the review's limit of about 15. Q2 sliced the goal into the log and the ledger; nothing has sized this slice since its criteria were written. The prices are a group of their own.

- (a) Split. Child 1, the job log: AC1 to AC12, AC14 to AC17, the claim parts of AC22 and AC23. Child 2, the prices: AC13, AC18 to AC21, the prices parts of AC22 and AC23. Child 2 is blocked by child 1, because AC13 is in the hooks.
- (b) Keep one job. The prices are 5 criteria in their own script, and every job that starts between two merges would have no pin, so its cost can't be computed.

Recommendation: (b). The prices are what turns the log's tokens into a cost, and a split leaves a window of jobs with tokens and no prices, the same lost data Q9 wants to avoid. The PR stays one area and one low tier.

### Q22: Which job gets a claimed session's later work, and a job claimed by two sessions?

**Answer:** A claim takes the job from every other session that claimed it: their later events go to no log. One session per job. Recommendation taken. (user)


Q10 settles the calls before a session's first claim. After it, the session's tokens and the owner's typed messages go to the claimed job until it claims another. Two cases the spec doesn't settle: the session does unrelated work, or answers other things while the job waits at `pr` for approval, so its tokens count for the job and its typed messages end the job's owner wait; and a second session claims the same job (an approval days later in a new session while the old one stays open), so both sessions log to it.

- (a) As the spec has it: a session's events go to its claimed job until it claims another; two sessions that claimed one job both log to it.
- (b) As (a), but a claim takes the job from every other session that claimed it: their later events go to no log. One session per job.
- (c) As (b), and add `pnpm factory:release`, which the foreman runs when it ends its work on a job (at `pr`, or when the owner turns to other work); the session's events go to no log until its next claim.

Recommendation: (b). The foreman's session is the job's, and unrelated work in it is rare, but an old session left open after the approval moved to a new one is common, and its messages would end owner waits that haven't ended. (c) adds a rule the foreman must remember at every turn.

### Q23: Does a job already running on the merge day get a log?

**Answer:** Log it from its next claim. With no `prices` field, no `above` is written (AC13), and no prices are pinned later; slice 2 marks its numbers `partial`. Recommendation taken. (user)


#546 *Shared decisions* says past jobs get no log. A job whose intake ran before the merge has no `prices` in `state.md`, and its next `/factory <id>` would claim it and start its log halfway through.

- (a) Log it from its next claim. With no `prices` field, no `above` is written (AC13), and no prices are pinned later; slice 2 marks its numbers `partial`.
- (b) As (a), and pin the day's prices at that claim, a later day's table than its start.
- (c) Don't log it: the claim refuses a job whose `state.md` has no `prices` field.

Recommendation: (a). Part of a job's numbers is more than none, and slice 2 already marks gaps `partial`.

### Q20: Which assumptions does the design rely on that no one listed?

**Answer:** Five added to `spec.md` *Assumptions*: A12, the agent's transcript is complete at `SubagentStop` (probe needed); A13, a second `SubagentStop` for one agent is a repeat, not a resumed agent (probe needed); A14, every line of one `message.id` carries the final `usage` (probe needed); A15, only the foreman writes `state.md`, in its own turn (settled); A16, an agent keeps its `agent_id` across a `/clear` (probe needed). (enrich)

### Q19: Wording, tests and docs the review found unclear

**Answer:** AC8 requires a tag in the list for each of A4's three cases and one test case per tag. AC18 says the date is the local one and the test sets `TZ`. AC20 gives both printed lines. The hook's own timer is 3 s, inside AC16's 5 s. The *Must never happen* item "An API call is counted twice" links Q3 and Q10. *Risk* says why the `spawnSync` calls and the rewrite of `state.md` don't match *Concurrency* or *User data loss*. AC23 adds event to `GLOSSARY.md`, with `_Avoid_` lines that keep the job log and the event apart from **Trace** and **AI log**, and `context.md` defines a session. (enrich)

### Q18: Does the log carry the reason for an owner wait?

**Answer:** Yes. Each line carries `waiting`, the job's `state.md` value from the list `format.md` gives, or `null` (AC1, AC5, AC8, design *The log line*). #546 *Shared decisions* (from Q1) keeps owner wait broken down by reason, and the log is slice 2's only record of when the reason changed. (enrich)

### Q17: What does a claim do when a write fails, or the stage is unknown?

**Answer:** The claim appends its log line first and writes the session's claim file second. A failed append removes the session's earlier claim, prints one line and exits 1. A job whose `stage` is missing or not one of `spec` to `pr` is refused as a finished one is (AC3). `design.md` *One source for each value* names the claim file as the record the hooks read. (enrich)

### Q16: The prices script's re-run, two runs at once, a damaged table, and the order of writes

**Answer:** A run for a job that already pinned a table keeps it and makes no request (AC19), as Q5 says each job keeps the prices of its start day; `prices: none` or no field is pinned with this run's table. Each run names its temporary file with its process id and removes only one older than 10 minutes, so two runs at once both finish (AC20). A `prices.md` that doesn't parse counts as no table: it is fetched again, replaced on a good fetch and left as it is on a failed one (AC20). `prices.md` is written before `state.md`; the pin in `state.md` is the job's record, and a re-run pins after a crash between the two (design *One source for each value*). The factory skill's *State* rule keeps the `prices` line on the foreman's own writes, and intake runs the prices after step 4 writes `models` (AC22). A `state.md` with no `prices` field, or one that is not valid JSON, gets no `above` (AC13). (enrich)

### Q15: Can a message id or the A4 probe store text?

**Answer:** No. `main.json` keeps the first 16 hex characters of the SHA-256 of each message id, and AC15 puts the canary in `message.id`. The A4 probe writes only a leading tag of at most 40 characters for a prompt that starts with `<`, and `other` for any other prompt, so a typed message is never written. (enrich)

### Q14: How long may a hook take with no fault?

**Answer:** Within 1 s for each event kind, both with no claim and with a claim and a 1 MB transcript (AC16). *What changes* promises no delay a session can notice, and the hook runs on every prompt of every session in the repo. (enrich)

### Q13: How does the `Stop` lock fail safely?

**Answer:** A `Stop` that finds the lock held still appends its `stop` line with `"tokens":{}`, so each turn's end is logged; the next `Stop` counts its calls. A stale lock is taken by renaming it, and only the hook whose rename succeeds goes on, so two hooks can't both take it. A `main.json` that is not valid JSON makes that `Stop` mark every call so far as counted and write `"tokens":{}`, losing those calls rather than counting them twice. AC7 covers all three. (enrich)

### Q12: Where does an agent's stop go when its start record is missing or the session moved?

**Answer:** To the job its `SubagentStart` recorded, and nowhere when there is no record. The record lives in `factory/state/agents/`, outside the session's folder, so a stop after `/clear` (a new session id) finds it, and a stop after the session's claim moved or was removed still goes to the job it started under (AC11). An agent with no record, because it started before the claim or its start hook failed, writes nothing (AC10): Q6 says a failed hook writes nothing, and Q10 says calls before a claim never count. This replaces the fallback to the session's claimed job, which could put job A's agent in job B's log. (enrich)

### Q11: Which job gets calls not counted yet when the session claims another job?

**Answer:** None. A claim of another job sets the session's `since` to that claim's time, and a `stop` counts only calls dated at or after `since`; older calls no `stop` counted are marked counted and go to no log (AC2). It is Q10's rule applied to each job a session works on: a job is never charged for another job's calls, and the calls lost are those of the turn that switched jobs. (enrich)

### Q10: Which of the foreman's calls count for a job?

**Answer:** Count the calls dated at or after the session's first claim. The calls of a session before it worked on any job are never counted, and the foreman runs the claim as its first action. (user)


A session can work on other things before its first claim, and the turn of `/factory <id>` makes a few calls (reading the skill) before the claim runs. The `Stop` hook must decide which of the main transcript's calls belong to the job.

- (a) Count the calls dated at or after the session's first claim. The calls of a session before it worked on any job are never counted. The few calls of the claiming turn before the claim are lost, so the foreman runs the claim as its first action.
- (b) Count every call not counted before, from the start of the session's transcript. A session that did other work first puts that work's cost on the job.
- (c) Count from the start of the turn in which the claim ran. The hook would need to know when that turn started, which an unclaimed session doesn't record.

Recommendation: (a). It never charges a job for unrelated work, and the calls it misses are a handful per session. `spec.md` AC6 is written to (a).

### Q9: The goal, in my words (slice 1)

**Answer:** From the day this merges, every factory job writes a local log of numbers as it runs: each time the foreman stops, each message from the owner marked `owner` or `not owner`, each agent run's start, end, type and token counts per model, the foreman's own tokens per turn, the job's stage at each event, and the day's prices pinned when the job starts. The log holds only numbers, times and names, never text. Jobs running at the same time write to separate files. The problem: without this log, the ledger in #547 has nothing to compute owner wait or cost from, and every job that runs before the log exists is lost data. Not asked: computing the ledger and deleting the log after the merge (both #547), any report. (user)

The owner answered Q8 in the same round and made no correction to this restatement. The stage comes from `state.md` at each event, not from the agent's type, because `general-purpose` agents run both research and reviews.

Second size check, with every decision known: about 12 to 15 criteria, one area (factory tooling), one risk tier (low), one outcome, and one session of build. One job.

### Q1: The goal, in my words [superseded by Q9]

**Answer:** Each factory job records numbers about itself as it runs. Each wait on the owner, each finished agent run and its tokens and cost go into a log the moment they happen. After the PR opens, those numbers are combined with the stage times from git and the counts from the pack into a ledger in the job's pack, final at the merge. The ledger shows the tokens and cost in total and per stage, and how long the factory waited on the owner, kept apart from the time it worked. Several jobs at once keep separate numbers. Nothing in the ledger comes from what anyone typed. The problem: the factory has no numbers to tell whether a change to it made jobs better, and the set of ledgers grows as the owner runs more issues. Owner wait is any time the factory waits on the owner, whatever its length (questions, test sign-off, a PR review of one to two days), broken down by reason. Not asked: a report across jobs, ledgers for past jobs, comparing models, a retro step. (user)

The first restatement left out tokens and cost, wrote the ledger once at step 6, and set gaps over 2 hours apart as parked. The owner corrected all three. The owner confirmed the corrected version with "everything else goes with your recommendation".

### Q2: Slice into tickets?

**Answer:** Two slices. Slice 1, the job log: a session claims its job, and hooks append each job's waits, agent runs and token counts to a local file as they finish. Slice 2, the ledger: a script computes `ledger.md` from the log, git and the pack, and the foreman commits it before the merge. Recommendation taken. (user)


The size check found two signals. The decisions point to more than about 10 acceptance criteria. The work also has two outcomes that can ship and be checked on their own: the job log, which records events as they happen, and the ledger, which is computed from the log, git and the pack.

- (a) Two slices. Slice 1, the job log: a session claims its job, and hooks append each job's waits, agent runs and token counts to a local file as they finish. Low risk. Slice 2, the ledger: a script computes `ledger.md` from the log, git and the pack, and the foreman commits it before the merge. Low risk, blocked by slice 1.
- (b) Two slices, in the other order: the ledger from git and the pack first, then the log with waits and tokens.
- (c) One job.

Recommendation: (a). Data starts to collect from the day slice 1 merges, and every job that runs while slice 2 is built adds to it.

### Q3: How do the hooks get token counts?

**Answer:** A hook script opens the finished agent's transcript in memory, keeps only the model name and the numeric usage fields of each API call, and stores those numbers. No text is stored or shown. Recommendation taken. (user)


- (a) A hook script opens the finished agent's transcript in memory, keeps only the model name and the numeric usage fields of each API call, and stores those numbers. No text is stored or shown.
- (b) Claude Code's OpenTelemetry metrics, which carry numbers only by design. They need a local receiver, the kind of process #535 removed.
- (c) Only the total tokens in the agent's completion notice, written by the foreman. There is no split by model or cache, so the cost is rough, and the foreman writes during the job again.

Recommendation: (a). The research (`research/hook-token-usage.md`) confirms it works. `SubagentStop` gives the agent's type and transcript path. Each API call in that file has the model and the token counts, with cache writes split by 5-minute and 1-hour lifetime, which the prices need. The script counts each `message.id` once, because a call is written once per content block. The main session's file holds no subagent calls, so the two sums don't overlap. The `SubagentStop` input also carries the agent's last message as text, and the hook must never store it.

### Q7: How does the hook tell the owner's message from an agent's report?

**Answer:** The hook checks in memory whether the message starts with the tag Claude Code puts on such reports, and keeps only `owner` or `not owner`. The text is never stored. Recommendation taken. (user)


The research found that `UserPromptSubmit` fires for the owner's message, and also when a background agent reports back, a scheduled task runs or another session sends a message. Every factory stage runs background agents, so a report would end an owner wait that hasn't ended.

- (a) The hook checks in memory whether the message starts with the tag Claude Code puts on such reports, and keeps only `owner` or `not owner`. The text is never stored.
- (b) Make no distinction. Any `UserPromptSubmit` ends a wait, so owner wait comes out too low.
- (c) Count a wait as ended only by a `claim`, which the foreman runs on each message from the owner. This adds a rule the foreman must follow at every turn.

Recommendation: (a). It is the same in-memory rule as Q3 (a). The proof stage checks that the reports carry a fixed tag.

### Q4: Does wait count while an agent of the job still runs?

**Answer:** No. Owner wait counts only while the foreman's turn has ended and no agent of the job is running. Recommendation taken. (user)


- (a) No. Owner wait counts only while the foreman's turn has ended and no agent of the job is running.
- (b) Yes. Every gap from the foreman's stop to the owner's next message counts.

Recommendation: (a). When the foreman stops while a builder runs, the factory is working, not waiting.

### Q6: What happens when a hook fails?

**Answer:** The hook exits 0 in silence, writes nothing for that event, and the ledger marks its numbers `partial`. Recommendation taken. (user)


- (a) The hook exits 0 in silence, writes nothing for that event, and the ledger marks its numbers `partial`.
- (b) The hook shows a warning to the owner.

Recommendation: (a). A warning in every session would interrupt work that has nothing to do with the job.

### Q8: Where does the day's price table live?

**Answer:** The day's table is a local file in the factory state folder, `factory/state/prices.md`, with the fetch date. `config.md` holds only the rule and the source, models.dev. Each job copies the table into its `state.md` at intake, and its ledger records the prices it used. (user)


Q5 says the foreman updates the price table with the day's date. `.claude/factory/config.md` is committed. An edit in the main checkout leaves `main` with a changed file until someone commits and pushes it. A job's worktree reads its own copy from its branch, so it doesn't see the edit.

- (a) The day's table is a local file in the factory state folder, `factory/state/prices.md`, with the fetch date. `config.md` holds only the rule and the source, models.dev. Each job copies the table into its `state.md` at intake, and its ledger records the prices it used.
- (b) The foreman edits `config.md`, commits it and pushes it to `main` once a day, before the job starts.
- (c) The foreman edits `config.md` in the main checkout and never commits it.

Recommendation: (a). It keeps the pinned price per job and the daily fetch, and makes no commit to `main`.

### Q5: Where do model prices come from?

**Answer:** From models.dev. At the start of each job, the foreman uses the prices fetched that day. When none were fetched that day, it fetches them and updates the price table with the date, so the whole day uses one price. Each job keeps the prices of its start day, so a later price change doesn't change the cost of a job already done. (user)

The fetch follows the network rules of #384: a timeout, bounded retries, and a safe re-run. A check on 2026-12-13 found every model the factory uses on models.dev, with `input`, `output`, `cache_read` and one `cache_write` price per million tokens, and a `tiers` list for a higher price above a context size (Haiku 5.5, above 100,000 tokens). models.dev has no price for 1-hour cache writes, which the transcripts count apart. Anthropic prices them at 2 times input, so the script derives that price and `spec.md` lists it as an assumption. Where the table lives is Q8.

