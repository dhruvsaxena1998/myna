---
status: deprecated
---

# Factory job numbers come from Claude Code hooks that read the transcripts for numbers only

Deprecated on 2026-12-16: the owner removed the job log, the claim, the prices, the ledger and the `Factory-Stage` trailers, because no one read the numbers. The factory keeps no numbers about a job now.

The factory had no numbers about a running job once the clean-up of 2026-12-12 removed the usage records (#545). Now the foreman's Claude Code session claims its job with `pnpm factory:claim <id>`, and hooks on `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop` append one line per event to a local job log, `factory/state/<id>/log.jsonl`. The hooks read the prompt and the Claude Code transcripts in memory and keep only numbers, times, model names, subagent types and hashes, never the text of a message, a reply or a tool (#545 Q3, Q7).

## Considered options

- **An OpenTelemetry receiver** (#405): it needs a process running for every session, and the clean-up removed it.
- **The foreman's own reports:** they have no split of tokens by model or by cache read and write.

## Consequences

- A session that claimed no job writes nothing, and a failed hook is silent and writes nothing for that event. A lost event shows as a gap, and the ledger (#547) marks those numbers `partial`.
- One session holds a job at a time: a claim takes the job from every other session. A subagent's lines go to the job it started under.
- The log's fields are only added, as for any data the factory keeps.
