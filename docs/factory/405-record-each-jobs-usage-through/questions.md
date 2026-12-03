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

### Q14: Does the spec reflect Q12 and Q13?

It still listed the worktree copies as out of scope and open, and AC28 didn't say how the fixture is recorded.

Answer: folded in (enrich). Q12 is *Behaviour* steps 23 to 25 and AC37, AC38. Q13 is AC28, AC29, AC35 and AC36: recorded with a scripted `claude -p` run in a throwaway folder against a receiver from this branch that stores into a temporary folder, redacted before the first `git add`, with a test and the trial both checking for leaks. Because that run has no `factory-builder` agent, AC19 now names the fixture's own custom agent.

### Q15: The receiver makes the dashboard write files. ADR 0004 says it is read-only.

ADR 0004: "The dashboard is read-only except for starting a job from the backlog."

Answer: the spec now says it changes this on purpose and amends the sentence (step 26, AC39) (enrich, from #393 and Q2, where the user chose the dashboard server as the receiver and `.scratch/factory/otel/` as the store). The dashboard still writes no job file and sends nothing to a running job.

### Q16: What happens to a line cut short by a crash, and to a body with no records?

Answer: each line is written whole, the analytics reader skips a line that doesn't parse and counts the rest (step 13, AC34), and a valid body with no log record gets `200` and stores nothing (step 3, AC33) (enrich, from Q2: keep what was received, never fail the export).

### Q17: Which agents get a row, and which parent counts?

AC20 makes `subagents` equal the sum of the steps' `agents`, but step 16 counted every agent in a step, with or without request records. `parent_agent_id` can also differ between an agent's records (it is the agent that spawned or last resumed it).

Answer: an agent is counted and gets a row only when it has a request record that counts for the job; its parent is the `parent_agent_id` of its earliest record that has one (steps 15 and 16) (enrich, from AC20 and the export's docs).

### Q18: Smaller wording fixes

Answer (enrich): a record's session is read from the record, or else its resource (context.md, OTLP note). `application/json; charset=utf-8` is accepted (AC1). A session that answers a job's questions in free text also appends its id to `sessions` (step 9, AC10; `SKILL.md` *Commands* lets free text act on a job). `wall_ms` ends at a `done` or `abandoned` entry (AC14, from step 13). The cost sum in AC12 allows 0.000001 of rounding. AC25 names the routes and a marker string to check.

### Q19: Is the tier still low now that the change touches the worktree scripts and commits recorded data?

Answer: yes, low (enrich, from `risk.md`). No row matches `scripts/worktree-setup.sh`, `.config/wt.toml`, ADR 0004 or a committed fixture: *User data loss* names the app's data and nothing is deleted, and *Permissions & signing* names `scripts/release.sh` only. Security sits on the low roster, and its brief in *Expected risk* now names the fixture, including every commit on the pushed branch (AC35).

### Q20: Does the PR merge itself at low tier?

The PR commits a redacted recording of a real Claude Code session and amends ADR 0004.

Answer (user): no. Whatever tier the trial sets, the PR waits for the owner's review of the fixture and `/factory approve 405`, like the factory's other steps that publish and can't be undone.

### Q21: Does the Host check cover the existing board listener too?

Trial 1 found (C10) that the new receiver accepts any `Host`, so a DNS-rebinding page can reach it; the board on the dashboard port has the same gap, and its `POST /api/start` opens Terminal running `claude`.

Answer (user): yes, fix both listeners in round 2 with one shared check (spec change: AC40, AC41). Also add precedent P3 for localhost listeners.
