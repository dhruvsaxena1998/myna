## Open

## Answered

Decided before this job: use Claude Code's OpenTelemetry export (#393, with its build notes); the Analytics view is a table with headline numbers, one row per step expanding to one row per agent, the foreman as its own row, "not measured" for gaps (#399). The Analytics tab itself is a later ticket of #400; this job builds the receiver, the stored data and the API.

### Q1: Which port does the OTLP receiver listen on?

The dashboard serves on 4317, the OTLP gRPC default.

Answer (foreman, from the OTLP spec): 4318, the OTLP/HTTP default, so the exporter's default HTTP endpoint works unchanged. Local only (127.0.0.1), like the dashboard.

### Q2: What does the receiver keep from each OTLP batch?

With `OTEL_LOG_TOOL_DETAILS=1` the records include tool inputs (commands, file paths, possibly secrets).

Answer (user): the raw records as received, appended per session to `.scratch/factory/otel/<session>.jsonl`: local, gitignored, never committed, served only on localhost. Attribution can change later and re-read old data.

### Q3: Where do the OTel environment settings live?

Answer (user): the factory skill documents an `env` block for `.claude/settings.local.json` (local, this repo's sessions only, nothing committed). The owner adds it once per machine.

### Q4: How does the analytics API split a job into steps when build and review repeat?

Answer (user): one row per stage visit (Spec, Enrich, Build r1, Review r1, Build r2, …, PR). The foreman is one separate row for the whole job.

### Q5: How are a foreman session's records split when it runs several jobs in a row?

This session ran #404 and then #405.

Answer (user): a record counts for a job only when it comes from one of the job's sessions and falls between the job's first step start and its done time. Overlapping jobs in one session would share that time; that is reported, not guessed apart.

### Q6: How does the foreman learn its session id?

Answer (foreman, checked): Bash sessions get `CLAUDE_CODE_SESSION_ID`; the foreman appends it to `state.md` `sessions` at intake and on each resume.
