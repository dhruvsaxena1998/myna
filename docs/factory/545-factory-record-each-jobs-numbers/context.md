# Context

## Decisions and ADRs

- [questions.md](questions.md) Q9: the confirmed goal of this slice. Q2: two slices, and this is the job log. Q3: token counts come from transcripts read in memory, numbers only. Q4: owner wait counts only while no agent of the job runs, so the log needs agent starts and stops. Q5, Q8: prices from models.dev, once a day, in `factory/state/prices.md`, pinned per job in `state.md`. Q6: a failed hook is silent and writes nothing. Q7: a prompt is kept only as `owner` true or false.
- [#546](https://github.com/dhruvsaxena1998/myna/issues/546) *Shared decisions*: the rules both slices keep. [#547](https://github.com/dhruvsaxena1998/myna/issues/547): slice 2, the ledger that reads this log.
- [research/hook-token-usage.md](research/hook-token-usage.md): the hook inputs, the transcript usage fields, the `message.id` dedupe, the 5-minute and 1-hour cache writes, the background-agent gap and the price table.
- [research/session-id.md](research/session-id.md): the hook and a Bash command see the same session id across `/clear` and `/compact`; the models.dev shape.
- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): the factory this job changes. Its *Consequences* record that the clean-up removed the usage records; this job adds numbers back without a dashboard or receiver.
- [`docs/factory/384-network-calls-in-factory-scripts/`](../384-network-calls-in-factory-scripts/spec.md): the network rules the prices fetch follows.
- [`docs/factory/405-record-each-jobs-usage-through/`](../405-record-each-jobs-usage-through/spec.md): the earlier attempt through an OpenTelemetry receiver, removed in the clean-up. Why this job does not use a receiver ([Q3](questions.md)).
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: fields are added, never renamed. The log and `prices.md` keep that rule with a format version. *Worktrees*: `factory/state/` is in the main checkout only.

## Glossary terms from `GLOSSARY.md`

None apply. `GLOSSARY.md` has no factory terms yet. Its **Trace** and **AI log** are app records; this job's log is neither, and the new entries keep the words apart. Its **Agent** is the coding-agent CLI Myna runs, not a subagent the foreman starts, so the new entries say subagent. Its **Step** avoids the word stage, which the factory uses for a job's stage, and its **Add-on event** is the browser add-on's, so the new entries keep both apart. Its first line and **Transcript tools** use transcript for a meeting's text, while this job reads Claude Code's transcript files, so the pack and the new entries say which one they mean (Q54). Its **Dictation session** and **Meeting session** are parts of the app, while this job's session is a Claude Code session, so the new entries say Claude Code session (Q56).

## Code

- [`.claude/hooks/factory-resume.sh`](../../../.claude/hooks/factory-resume.sh): the model for the new hook. It finds the main checkout from a worktree, reads `state.md` frontmatter and always exits 0.
- [`tests/factory-resume.node-test.mjs`](../../../tests/factory-resume.node-test.mjs): the model for the new tests. It runs a hook in a temporary git repository with a space in its path.
- [`.claude/settings.json`](../../../.claude/settings.json): where the four hook entries go, next to `SessionStart`; its `Bash(pnpm:*)` permission covers the new scripts.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md), *Commands* and *Every step*: where the claim rule goes.
- [`.claude/skills/factory/stages/1-intake.md`](../../../.claude/skills/factory/stages/1-intake.md): step 3 writes `state.md`; the claim and the prices run after it.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md), *Ids* and *Runtime state*: the contract slice 2 reads; gains the log, the job's `session` file, `prices.md`, the sessions folder, the agents folder and the `prices` field (AC22).
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): gains `## Prices`, the rule and the source only.
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md), *Network calls*: the timeout, retries and `caffeinate -i` guard the prices script uses.
- [`package.json`](../../../package.json): `test:unit` runs `tests/*.node-test.mjs`; gains `factory:claim` and `factory:prices`.
- [`.gitignore`](../../../.gitignore): `factory/state/` is already ignored, so the log, the sessions folder and `prices.md` are never committed.

## New ADR

- Factory job numbers come from Claude Code hooks that read transcripts for numbers only: a session claims its job, hooks append to a local log per job, and no prompt, reply or tool text is stored; chosen over an OpenTelemetry receiver, which needs a process running, and over the foreman's own reports, which have no split by model or cache (Q3, Q7).

## Wiki pages

- `docs/wiki/factory/overview.md`: under *How it works today*, a line that each job writes a job log of numbers through hooks, with the claim and the day's prices, and the line "Since the clean-up of 2026-12-12 the factory has no dashboard, usage records, …" no longer says usage records are gone without naming the job log. Under *Decisions*, the entry "No dashboard, usage records, notifications, `ask` or trial" says that numbers came back in #545 without a dashboard or a receiver, and a new entry for the hooks-and-transcripts choice with why (Q3, Q7) and why not OpenTelemetry.
- `docs/wiki/factory/pack.md`: under *How it works today*, the job log `factory/state/<id>/log.jsonl`, the job's `factory/state/<id>/session`, `factory/state/prices.md`, `factory/state/sessions/`, `factory/state/agents/` (each agent's start record and counted calls, [Q47](questions.md)), and the `prices` field of `state.md`. Under *Requirements*, that the log holds no text and its fields are only added.
- `docs/wiki/factory/stages.md`: under *How it works today*, that intake claims the job and pins the day's prices, and that `/factory <id>` and `/factory approve <id>` claim the job first.

## Glossary

| Word | Meaning |
|---|---|
| Job log | A factory job's local record of events, `factory/state/<id>/log.jsonl` in the main checkout: one JSON line per event with numbers, times and names, never text. New in `GLOSSARY.md`. |
| Claim | The foreman's statement that its session works on a job, made with `pnpm factory:claim <id>`. Until a session claims a job, the hooks write nothing for it. A claim of another job moves the session: its calls from then on count for the new job. One session holds a job at a time: a claim takes the job from every other session that claimed it. New in `GLOSSARY.md`. |
| Owner wait | Time a factory job waits on the owner: the foreman's turn has ended and no agent of the job runs, until the owner's next message or a claim. Broken down by reason, the job's `waiting` value (#546 *Shared decisions*). Slice 2 computes it from the job log. New in `GLOSSARY.md`. |
| Event | One line of the job log: `claim`, `stop`, `prompt`, `agent-start` or `agent-stop`. New in `GLOSSARY.md`, apart from a **Trace**, whose entry avoids the word, and from an **Add-on event**. |
| Stage | A factory stage, the `stage` of a job's `state.md`: `spec`, `enrich`, `proof`, `tests`, `build`, `review`, `pr`, `done` or `abandoned`. Not a **Step** of `GLOSSARY.md`, whose entry avoids the word. |
| Session | A Claude Code session, known by its session id. Not a **Dictation session** or **Meeting session** of `GLOSSARY.md`. |
| Session hash | The first 8 hex characters of the SHA-256 of a Claude Code session id. The log never holds the full id. |
| Transcript | A Claude Code transcript: the JSONL file in which Claude Code records a session's or an agent's messages and API calls, which the hooks read in memory for numbers only. Not a meeting's transcript, the text Myna makes from a recording (`GLOSSARY.md`, **Transcript tools**). |
| Subagent | An agent the foreman starts with Claude Code's Agent tool, such as the builder or a reviewer. Its hook events are `SubagentStart` and `SubagentStop`. Not an **Agent** of `GLOSSARY.md`, the coding-agent CLI Myna runs. The pack says agent for short. |
| Agent hash | The same for an agent id. |
| Agent run | One `SubagentStart` of an agent to its next `SubagentStop`. A finished agent can start again with the same id, when its background command finishes or the foreman sends it a message, so one agent can have several runs, each with its own `agent-start` and `agent-stop` line ([Q45](questions.md)). |
| Origin | The transcript's `turnOrigin` of a prompt: `human` when the owner typed it, `peer`, `task_notification` or `scheduled` otherwise. Written into a later `stop` line, because it is not in the transcript yet when `UserPromptSubmit` runs ([Q43](questions.md)). |
| Token counts | Per model, the sums of an API call's `input`, `output`, `cache_read`, 5-minute and 1-hour cache writes, and the number of calls, each `message.id` counted once. |
| Price tier | A higher price a model has above a prompt size, such as Haiku 5.5 above 100,000 tokens. Calls above it are summed apart as `above`. |
| Day's prices | `factory/state/prices.md`: the Anthropic prices fetched from models.dev, at most once a day, with the fetch date. |
| Pinned prices | The `prices` field of a job's `state.md`: the day's prices copied at intake, so a later price change doesn't change that job's cost. |
| Main checkout | The repository's first worktree, which holds `factory/state/`. |
| Foreman | The session that runs a job and talks to the owner (factory skill). |
