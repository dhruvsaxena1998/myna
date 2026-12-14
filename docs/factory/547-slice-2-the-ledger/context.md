# Context

## Decisions and ADRs

- [questions.md](questions.md) Q1: the confirmed goal. Q8: stage times from a `Factory-Stage` trailer on each step commit. Q9: which gaps are owner wait, and machine time as the rest. Q10: owner wait beside each stage's minutes. Q11: the file's form and its add-only version. Q12: one run in step 7, a failed run doesn't stop the merge. Q13: a lower bound marked partial, never a guess. Q14: the log stays. Q15: the size without the pack. Q16: tokens and cost per stage, model and subagent type. Q17: the question counts. Q18: time the log can't place is `unknown`, apart from owner wait and machine time. Q48: a failed run changes nothing in the pack or on the branch, and each ledger records its head commit, so an earlier run's shows itself as stale. Q50: stale when the branch moved past it; an earlier ledger with no work after it is not marked. Q54: the merge names the pushed ledger commit with `--match-head-commit`, retried once, then merged without it and the owner told. Q55: A13 accepted as a known risk. Q59: a message the owner types during a turn is `unknown` and partial up to it, as AC7 says. Q56: a `stop` with no `prompt` or `claim` since the last `stop` (an owner's `!` command) ends the gap as owner wait. Q2 to Q7: the shared decisions of #546.
- [#546](https://github.com/dhruvsaxena1998/myna/issues/546) *Shared decisions*: the rules both slices keep: no text, owner wait by reason, only while no subagent of the job runs, a failed hook makes numbers partial, prices pinned per job.
- [`docs/adr/0006-factory-numbers-from-hooks-and-transcripts.md`](../../adr/0006-factory-numbers-from-hooks-and-transcripts.md): slice 1's decision. Its *Consequences* promise that the ledger marks numbers partial for a lost event; this job keeps that promise for every loss the log shows, and, as [Q20](questions.md) answers, a loss the log can't show changes a number with no mark (spec *Out of scope*), which the new ADR records ([Q41](questions.md)).
- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): the factory this job changes; step 7 and the pack committed with the job.
- [Slice 1's pack](../545-factory-record-each-jobs-numbers/design.md), *One source for each value*: a prompt's origin from a later `stop`, else its `owner` value; a claim ends an owner wait. [questions.md Q43 to Q45](../545-factory-record-each-jobs-numbers/questions.md): origins, an agent that stops more than once, and a run as one start to the next stop. [proof.md A17](../545-factory-record-each-jobs-numbers/proof.md): the model names match the price keys.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: keys are added, never renamed or given a new meaning; `ledger.md` keeps this with `v: 1`.

## Glossary terms from `GLOSSARY.md`

- **Job log**, **Claim**, **Owner wait** and **Event** (`## Factory`): the ledger reads the job log's events and computes owner wait as Q9 defines it, until a message the owner typed, a claim or the `stop` of an owner's `!` command (Q56); AC24 updates the **Owner wait** entry to say so.
- **Step**: a dictation's step, whose `_Avoid_` line names stage. The new entry *step commit* names a factory step and keeps it apart.
- **Agent**: the coding-agent CLI Myna runs. The ledger's *subagent type* is the type of a subagent the foreman starts, as the **Event** entry says.

## Code

- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md), *Runtime state* and *Job log*: the shape of `prices` and of each log line, the contract the script reads. *Pack* gains `ledger.md`.
- [`.claude/hooks/factory-log.mjs`](../../../.claude/hooks/factory-log.mjs): how `tokens` and `above` are summed (lines 285 to 293) and when `time` is taken (line 152).
- [`scripts/factory-claim.mjs`](../../../scripts/factory-claim.mjs): the `claim` line, which ends an owner wait.
- [`scripts/factory-prices.mjs`](../../../scripts/factory-prices.mjs): writes the pinned `prices` line the cost reads.
- [`scripts/factory-state.mjs`](../../../scripts/factory-state.mjs): `mainCheckout`, `frontmatter`, `field`, `STAGES`, `WAITING`, `NAME` and `writeAtomic`, which the script reuses.
- [`tests/factory-log-fixtures.mjs`](../../../tests/factory-log-fixtures.mjs): the temporary repository with a linked worktree that the new tests can reuse.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md), *Every step*, *Commit and push*: where the trailer rule goes.
- [`.claude/skills/factory/stages/7-merge.md`](../../../.claude/skills/factory/stages/7-merge.md): where the ledger step goes, between the gate of 7.1 and `gh pr merge`.
- [`.claude/skills/factory/formats/`](../../../.claude/skills/factory/formats/): `spec-review.md`, `build.md`, `review.md` and `questions.md` give the headings and frontmatter the pack counts read; `ledger.md` is new.
- [`package.json`](../../../package.json): `test:unit` runs `tests/*.node-test.mjs`; gains `factory:ledger`.
- [`.githooks/pre-push`](../../../.githooks/pre-push): gates only pushes to `main`, so the push of the ledger commit to the PR branch runs no gate.

## New ADR

- A factory job's numbers are a committed ledger computed at the merge: `ledger.md` in the pack, made once in step 7 from the step commits' `Factory-Stage` trailers, the job log and the pack, with every number from missing events a lower bound marked partial, the head commit it was computed from, so an earlier run's ledger that merges after a failed run is marked stale when the branch moved past it, and a format whose keys are only added; chosen over a ledger at PR time, a `ledger.json`, stage times from the log, and removing an earlier ledger when a run fails, because git keeps the times when the log is lost and one final file per job merges with the change; a lost line the log can't show changes a number with no mark, which narrows the consequence of ADR 0006 (factory numbers from hooks) that the ledger marks every lost event partial (Q8, Q11, Q12, Q13, Q20, Q41, Q48, Q50).

## Wiki pages

- `docs/wiki/factory/overview.md`: under *How it works today*, a line after the job log line that each job's numbers become a ledger, `ledger.md` in its pack, at the merge. Under *Decisions*, an entry for the committed ledger with why (Q8, Q12, Q13) and why not a run when the PR opens or a ledger that stops the merge.
- `docs/wiki/factory/pack.md`: under *How it works today*, `ledger.md` in the pack list and what it holds, with the head commit it was computed from and the rule that tells a stale one: stale when the branch moved past it (Q48, Q50). Under *Requirements*, that the ledger holds numbers only, marks a number from missing events partial, and only adds keys (Q2, Q11, Q13). Under *Decisions*, the entry "No `events.md`" stays true, and a new entry: the stage times come from step commit trailers, why not from the log (Q8).
- `docs/wiki/factory/stages.md`: under *How it works today*, that every step commit carries a `Factory-Stage` trailer, and that step 7 runs `pnpm factory:ledger <id>` after the gate passes, or is skipped in a job that changes no code, and commits the ledger before the merge with `git push --force-with-lease`, and that the merge goes on when the script, the commit or the push fails, with the owner told once which ledger the merge carries; after a pushed ledger commit, the merge names that commit with `--match-head-commit`, runs once more when it fails, then runs without the flag and tells the owner once (Q54); a failed run changes nothing in the pack or on the branch, so an earlier run's ledger can merge, and its `head` marks it stale when the branch moved past it (Q8, Q12, Q21, Q48, Q50).

## Glossary

| Word | Meaning |
|---|---|
| Job log | A factory job's local record of events, `factory/state/<id>/log.jsonl` in the main checkout (`GLOSSARY.md`). The ledger reads it and never changes it. |
| Claim | The foreman's statement that its session works on a job, `pnpm factory:claim <id>`, which writes a `claim` line; a claim ends an owner wait (`GLOSSARY.md`). |
| Ledger | A factory job's numbers, `ledger.md` in its pack: minutes per stage, owner wait, machine time, tokens and cost, pack counts and the size of the change. Computed by `pnpm factory:ledger <id>` in step 7 and committed before the merge. Numbers only, with the head commit it was computed from; stale when the branch moved past it: its head is not the parent of the commit that last changed `ledger.md`, or a later commit changes another file. New in `GLOSSARY.md`. |
| Step commit | A commit the foreman makes on the job branch after a factory step, with the pack and a `Factory-Stage: <stage>` trailer. Builder, test-writer and diagnosis commits are not step commits. Not a **Step** of a dictation. New in `GLOSSARY.md`. |
| Stage minutes | The minutes from a trailer commit (a commit whose `Factory-Stage` trailer names a stage) to the next one, by author date, and from the last one to the ledger run, added up per stage named in the earlier commit's trailer. |
| Turn | The foreman's turn: from the first `prompt` or `claim` after a `stop` to the next `stop`. Its end is not recorded when a `prompt` (a message typed during the turn included, Q59), or a `claim` by another session, comes before that `stop`, or when the session that started it claims another job (Q19, Q31, Q32, Q34). |
| Gap | A stretch of a job in which the foreman's turn has ended and no subagent run of the job is open. It ends with the next message, claim, subagent start, or `stop` (an owner's `!` command, Q56), or, when events were lost, with a subagent stop whose start the log lacks, or the ledger run. Not an entry of `spec-review.md`. |
| Owner wait | A gap that ends with a message the owner typed, with a claim, or with the `stop` of an owner's `!` command (Q56), with its reason and stage from the `stop` that started it (`GLOSSARY.md`). |
| Machine time | The time of a job the log shows as the factory's own work: the foreman's turns, the subagent runs with a start and a stop, and the gaps that end with a message the owner didn't type or a subagent start. With Q18 settled option (b). New in `GLOSSARY.md`. |
| Unknown | Time of a job the log can't place in owner wait or machine time, because events are missing. |
| Whole job | From the author date of the job branch's oldest commit to the ledger run. |
| Partial | A mark on a ledger number whose events are not all recorded: the number is the sum of what was recorded, a lower bound, never a guess. New in `GLOSSARY.md`. |
| Subagent type | The `agent_type` of an `agent-stop` line, such as `factory-builder`; `foreman` in the ledger for the foreman's own `stop` lines, `other` when it is not a name. |
| Subagent run | One `agent-start` of a subagent to its next `agent-stop` (#545 Q45). |
| Origin | The transcript's `turnOrigin` of a prompt, from a later `stop` line: `human` when the owner typed it (#545 Q43). |
| Pinned prices | The `prices` line of a job's `state.md`, copied at intake; the ledger's cost uses only these. |
| Price tier | A higher price a model has above a prompt size; a line's `above` counts the calls above each tier. |
| Stage | A factory stage, the `stage` of `state.md`. Not a **Step**. |
| Main checkout | The repository's first worktree, which holds `factory/state/`. |
