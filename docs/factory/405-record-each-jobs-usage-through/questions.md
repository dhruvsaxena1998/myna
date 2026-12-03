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

### Q7: What is a row's "tokens"?

A request record carries four counts: input, output, cache read and cache creation. #399 asks for one tokens figure per row.

Answer (spec, from the export's docs): the API returns the four counts and a `total` that is their sum, the same four kinds Claude Code's own `subagent_completed.total_tokens` adds up. The tab can show any of them.

### Q8: Where does a running job's window end?

Q5 ends the window at the job's done time, which a running job doesn't have.

Answer (spec): at the time of the API request. The last step's run time is measured to the same moment.

### Q9: Where does a record go when its session id is missing or unsafe as a file name?

Answer (spec, from Q2): Q2 keeps every record as received, so it is stored, in `.scratch/factory/otel/_unknown.jsonl`. It counts for no job. A session id is a file name only when made of letters, digits, `-` and `_`.

### Q10: How does the API say "not measured"?

Answer (spec, from #399): the JSON value `null`, never `0`. `measured: false` when no record counts for the job, so the later tab knows to stay hidden.

### Q11: What happens when the OTLP port is already taken?

Answer (spec): the dashboard still serves the board and prints one line saying usage is not being recorded. The board is worth more than the numbers.

### Q12: Should worktree setup and removal skip `.scratch/factory/otel/`?

`scripts/worktree-setup.sh` copies `.scratch/` from the main checkout into every new worktree, and `.config/wt.toml`'s `pre-remove` copies newer `.scratch/` files back. The receiver writes the raw records, tool inputs included, to `.scratch/factory/otel/` in the main checkout, and the files only grow. As things are, every new worktree gets a full copy of them. #403 added the same kind of exclude for `factory/*/handoff.md`.

Options: (a) exclude `factory/otel/` from both copies, so the records live in one place; (b) leave the copies as they are. The spec assumes neither: both files are untouched until this is answered. Suggested: (a).

Answer (user): (a), exclude `factory/otel/` from both the worktree setup copy and the pre-remove copy back.

### Q13: How is the AC28 fixture recorded, and what is committed?

The fixture is committed to a public repo, and with `OTEL_LOG_TOOL_DETAILS=1` a real recording holds the owner's home path (which contains their email), user name, prompts and tool inputs.

Answer (user): the builder records it with a short scripted `claude -p` run in a throwaway folder against the receiver, then replaces home paths, email, user name and prompt and tool text with placeholders before committing. The trial checks the committed fixture for leaks.

Q7–Q11: confirmed by the user as written.
