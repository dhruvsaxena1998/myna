## Open

## Answered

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

