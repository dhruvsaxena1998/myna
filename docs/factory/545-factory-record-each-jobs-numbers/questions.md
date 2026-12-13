## Open

### Q2: Slice into tickets?

**Blocking:** yes — the answer decides what this job builds.

The size check found two signals. The decisions point to more than about 10 acceptance criteria. The work also has two outcomes that can ship and be checked on their own: the job log, which records events as they happen, and the ledger, which is computed from the log, git and the pack.

- (a) Two slices. Slice 1, the job log: a session claims its job, and hooks append each job's waits, agent runs and token counts to a local file as they finish. Low risk. Slice 2, the ledger: a script computes `ledger.md` from the log, git and the pack, and the foreman commits it before the merge. Low risk, blocked by slice 1.
- (b) Two slices, in the other order: the ledger from git and the pack first, then the log with waits and tokens.
- (c) One job.

Recommendation: (a). Data starts to collect from the day slice 1 merges, and every job that runs while slice 2 is built adds to it.

### Q3: How do the hooks get token counts?

**Blocking:** yes — it decides what the hooks read, and the owner set the rule that no prompt is stored or seen.

- (a) A hook script opens the finished agent's transcript in memory, keeps only the model name and the numeric usage fields of each API call, and stores those numbers. No text is stored or shown.
- (b) Claude Code's OpenTelemetry metrics, which carry numbers only by design. They need a local receiver, the kind of process #535 removed.
- (c) Only the total tokens in the agent's completion notice, written by the foreman. There is no split by model or cache, so the cost is rough, and the foreman writes during the job again.

Recommendation: (a). The research (`research/hook-token-usage.md`) confirms it works. `SubagentStop` gives the agent's type and transcript path. Each API call in that file has the model and the token counts, with cache writes split by 5-minute and 1-hour lifetime, which the prices need. The script counts each `message.id` once, because a call is written once per content block. The main session's file holds no subagent calls, so the two sums don't overlap. The `SubagentStop` input also carries the agent's last message as text, and the hook must never store it.

### Q7: How does the hook tell the owner's message from an agent's report?

**Blocking:** yes — without it, owner wait is wrong for every job that runs background agents.

The research found that `UserPromptSubmit` fires for the owner's message, and also when a background agent reports back, a scheduled task runs or another session sends a message. Every factory stage runs background agents, so a report would end an owner wait that hasn't ended.

- (a) The hook checks in memory whether the message starts with the tag Claude Code puts on such reports, and keeps only `owner` or `not owner`. The text is never stored.
- (b) Make no distinction. Any `UserPromptSubmit` ends a wait, so owner wait comes out too low.
- (c) Count a wait as ended only by a `claim`, which the foreman runs on each message from the owner. This adds a rule the foreman must follow at every turn.

Recommendation: (a). It is the same in-memory rule as Q3 (a). The proof stage checks that the reports carry a fixed tag.

### Q4: Does wait count while an agent of the job still runs?

**Blocking:** no — a counting rule, and a later change only changes the script.

- (a) No. Owner wait counts only while the foreman's turn has ended and no agent of the job is running.
- (b) Yes. Every gap from the foreman's stop to the owner's next message counts.

Recommendation: (a). When the foreman stops while a builder runs, the factory is working, not waiting.

### Q5: Where do model prices come from?

**Blocking:** no — the tokens are stored either way, and a price is one table row.

- (a) A price table per model in `.claude/factory/config.md`, edited by hand. The ledger stores the tokens per model and the cost computed with the table of that day.
- (b) Store tokens only and compute cost in the later report.

Recommendation: (a). The owner asked for cost in the ledger.

### Q6: What happens when a hook fails?

**Blocking:** no — the hook must never block a turn, and the rest is wording.

- (a) The hook exits 0 in silence, writes nothing for that event, and the ledger marks its numbers `partial`.
- (b) The hook shows a warning to the owner.

Recommendation: (a). A warning in every session would interrupt work that has nothing to do with the job.

## Answered
