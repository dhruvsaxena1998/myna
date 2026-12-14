## Cycle 20 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows, or on a turn whose end the log can't place (a message typed during a turn included), is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge and changes nothing in the pack or on the branch. Each ledger records the head commit it came from, so an earlier run's ledger that merges is marked stale when the branch moved past it. After a pushed ledger commit, the merge names that commit, so it can't silently squash an older head.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1, Q12, Q16, Q18, Q20, Q34, Q48, Q50, Q54, Q56 and Q59 answered it.

### Gaps

No gaps.

Nothing in the pack changed since cycle 19's commit, so the focused part checked cycle 19's own fix (Q60): A13, *Risk*, AC7, the correctness item's failure state, the design's `turn` rule and `context.md` (Q59 in the decisions, **Turn** in the glossary) agree on the mid-turn message; A4 (`proof.md:64`), A13 (`proof.md:35`) and A21 (`proof.md:99`) point at the lines they name, and `.claude/settings.json` registers `UserPromptSubmit` at line 39 and `Stop` at line 50, as A13 says. The full check that followed found no likely gap at the low tier. The counts in *Summary* hold (24 criteria: 19 by test, 5 by reading), `## Open` is empty, and a `Split into` entry (Q22) is already answered.

### Notes for the builder

- `context.md`'s **Unknown** ("because events are missing") and **Partial** ("whose events are not all recorded") don't cover the mid-turn message, which *Risk* says gives `unknown` and partial "though no line was lost". When you write the `GLOSSARY.md` entries (AC24) and `formats/ledger.md`, say the time is one the log can't place, and that a partial number's events may not all be recorded.
- AC7's mid-turn case happens in normal use: give the AC7 test one log where an owner's `prompt` (origin `human`) comes during a running turn and the turn then ends with one `stop`, and check the time from the turn's start to it is `unknown` and the time after it machine time.
- AC22's merge retry: GitHub updates a PR's head a few seconds after a push, so a retry run at once can fail for the same reason. Before the retry, wait until `gh pr view <pr> --json headRefOid` gives the ledger commit, for up to about 10 s. Also run `gh pr view <pr> --json state` before each retry, so a merge that landed while `gh` reported an error is not run again, and the owner is not told the ledger may be missing when it merged.
- The stale rule reads the PR branch's commits (the commit that last changed `ledger.md` and its parent). The repo squash-merges, so `main` holds none of the branch's hashes; `formats/ledger.md` should say to apply the rule to the PR's commits (`gh pr view <n> --json commits`), not to `main`'s history.
- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- The branch is still one commit behind `origin/main` (1b84a59b, a factory skill change that touches `SKILL.md` and `docs/wiki/factory/stages.md`, which this job edits). Rebase before the build.

## Cycle 19 (full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows, or on a turn whose end the log can't place (a message typed during a turn included), is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge and changes nothing in the pack or on the branch. Each ledger records the head commit it came from, so an earlier run's ledger that merges is marked stale when the branch moved past it. After a pushed ledger commit, the merge names that commit, so it can't silently squash an older head.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show, the stale `head`, `--match-head-commit`, an owner's `!` command, a message typed during a turn), Q12, Q16, Q18, Q20, Q34, Q48, Q50, Q54, Q56 and Q59 answered it.

### Gaps

- A13 and *Risk* against `proof.md` run 2 and Q59's answer (user): A13 still said a message typed during a turn reaches `UserPromptSubmit` only after the turn ends, and *Risk* still allowed that Claude Code fires `Stop` on Esc or an API error; the probe proved both wrong, and the mid-turn message, a normal-use cause of a `prompt` after a `prompt`, was named nowhere in AC7, the correctness item, the design or `context.md`. Fixed in Q60.
- *Assumptions*, A4 and A21: their `file:line` in `proof.md` (26 and 61) pointed at other lines after run 2 was put above run 1. Fixed in Q60.

Cycle 18 found no gap, so this cycle ran full. Apart from the two gaps above, which come from the proof run since cycle 18, the full check found no likely gap at the low tier: the counts in *Summary* hold (24 criteria: 19 by test, 5 by reading), and `## Open` is empty. A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

### Notes for the builder

- AC7's mid-turn case now happens in normal use: give the AC7 test one log where an owner's `prompt` (origin `human`) comes during a running turn and the turn then ends with one `stop`, and check the time from the turn's start to it is `unknown` and the time after it machine time.
- AC22's merge retry: GitHub updates a PR's head a few seconds after a push, so a retry run at once can fail for the same reason. Before the retry, wait until `gh pr view <pr> --json headRefOid` gives the ledger commit, for up to about 10 s. Also run `gh pr view <pr> --json state` before each retry, so a merge that landed while `gh` reported an error is not run again, and the owner is not told the ledger may be missing when it merged.
- The stale rule reads the PR branch's commits (the commit that last changed `ledger.md` and its parent). The repo squash-merges, so `main` holds none of the branch's hashes; `formats/ledger.md` should say to apply the rule to the PR's commits (`gh pr view <n> --json commits`), not to `main`'s history.
- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- The branch is one commit behind `origin/main` (1b84a59b, a factory skill change that touches `SKILL.md` and `docs/wiki/factory/stages.md`, which this job edits). Rebase before the build.

## Cycle 18 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge and changes nothing in the pack or on the branch. Each ledger records the head commit it came from, so an earlier run's ledger that merges is marked stale when the branch moved past it. After a pushed ledger commit, the merge names that commit, so it can't silently squash an older head.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show, the stale `head`, `--match-head-commit`, an owner's `!` command), Q12, Q16, Q18, Q20, Q34, Q48, Q50, Q54 and Q56 answered it.

### Gaps

No gaps.

Nothing in the pack changed since cycle 17's commit, so the focused part checked cycle 17's own fix (Q57) against the pack: AC22, *Summary*, the *holds up a merge* item, the design's 7-merge rule, *One source*, the `stages.md` wiki entry and A4 agree on the merge with `--match-head-commit`; *Risk* and A13 carry Q55; AC4, AC7, AC9, *What changes*, both correctness items, *Out of scope*, AC24, the design's buckets, `context.md` and A21 carry Q56. The full check that followed found no likely gap at the low tier. The seconds of an owner's `!` reply that count as owner wait are a loss the log can't show, named in the owner-wait item and *Out of scope*. The counts in *Summary* hold (24 criteria: 19 by test, 5 by reading), and `## Open` is empty.

### Notes for the builder

- AC22's merge retry: GitHub updates a PR's head a few seconds after a push, so a retry run at once can fail for the same reason. Before the retry, wait until `gh pr view <pr> --json headRefOid` gives the ledger commit, for up to about 10 s. Also run `gh pr view <pr> --json state` before each retry, so a merge that landed while `gh` reported an error is not run again, and the owner is not told the ledger may be missing when it merged.
- The stale rule reads the PR branch's commits (the commit that last changed `ledger.md` and its parent). The repo squash-merges, so `main` holds none of the branch's hashes; `formats/ledger.md` should say to apply the rule to the PR's commits (`gh pr view <n> --json commits`), not to `main`'s history.
- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- The branch is one commit behind `origin/main` (1b84a59b, a factory skill change). Rebase before the build, so the skill files this job edits are current.

## Cycle 17 (focused)

### Gaps

- Q54's answer (user) was not carried: AC22 and the design still merged with a plain `gh pr merge`, which may squash the PR's head from before the ledger push with no error (proof A4). Fixed in Q57 (AC22, *Summary*, the *holds up a merge* item, the design's 7-merge rule and *One source*, the `stages.md` wiki entry, A4).
- Q55's answer (user) was not carried: *Risk* named no known risk for the unproven A13. Fixed in Q57 (*Risk*, A13).
- Q56's answer (user) was not carried: AC7 and the design still put a gap that a `stop` ends in `unknown` and marked it partial. Fixed in Q57 (AC4, AC7, AC9, *What changes*, both correctness items, *Out of scope*, AC24, the design's buckets, `context.md`, A21). The answer also says the reply's turn counts as machine time, but the log has no line where that turn starts, so its seconds fall inside the owner wait; the owner-wait item and *Out of scope* now name this.

The focused part checked the changes since cycle 16's commit: `proof.md` (run 1) and Q53 to Q56 in `questions.md`. Q53 keeps the pack as it was. Because this cycle found gaps, the full check waits for cycle 18.

### Notes for the builder

- AC22's merge retry: run `gh pr view <pr> --json state` before each retry, so a merge that landed while `gh` reported an error is not run again, and the owner is not told the ledger may be missing when it merged.
- The stale rule reads the PR branch's commits (the commit that last changed `ledger.md` and its parent). The repo squash-merges, so `main` holds none of the branch's hashes; `formats/ledger.md` should say to apply the rule to the PR's commits (`gh pr view <n> --json commits`), not to `main`'s history.
- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 16 (final)

No review ran: the owner stopped the spec review at the cycle limit (Q51). This cycle carried Q50's answer into the pack (Q52).

### Gaps

- Q50's answer (user) was recorded but not carried: the pack still promised that every earlier run's ledger that merges is marked stale, by AC23's later-commit rule. Fixed in Q52 (*Summary*, *What changes*, the data-loss item, AC22, AC23, the design, `context.md`).

### Notes for the builder

- The stale rule reads the PR branch's commits (the commit that last changed `ledger.md` and its parent). The repo squash-merges, so `main` holds one commit per PR and none of the branch's hashes; `formats/ledger.md` should say to apply the rule to the PR's commits (`gh pr view <n> --json commits`, or the branch before it is deleted), not to `main`'s history.
- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 15 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge and changes nothing in the pack or on the branch; each ledger records the head commit it came from, so an earlier run's ledger that merges shows itself as stale.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show, the stale `head`), Q12, Q16, Q18, Q20, Q34 and Q48 answered it.

### Gaps

- *The ledger run changes or deletes … a pack file* and AC22, a run that fails while the branch holds an earlier run's `ledger.md`: the pack promises that the earlier ledger's `head` marks it stale, but AC23's rule (a later commit that changes a file other than `ledger.md`) calls it current when no work came after it (run 1 committed, `gh pr merge` failed, run 2 failed), and says nothing when 7.1's rebase rewrote its `head`. Asked in Q50.

The focused part had no change to check since cycle 14's commit, so it checked cycle 14's own fix (Q49) against the pack: the temporary file in `factory/state/<id>/`, AC15's `head`, AC18's new faults, AC19, AC22 and *One source* agree, and AC25 is gone with the counts in *Summary* right (19 by test, 5 by reading). The gap above comes from that check and holds in the full check, which found no other.

### Notes for the builder

- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target and removes it with `recursive: true`, so the ledger's write needs its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>` and `renameSync` into the pack, removing only that file (never recursively) when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 14 (focused)

### Gaps

- Q48's answer (user) was recorded, but no criterion, design step or assumption carried it: AC22 still ran `--remove` and committed a removal after a failed run, AC25 and the design's `--remove` mode were still there, the temporary file still lived in the pack (AC19, the design's step 5), no criterion put the head commit in the ledger or said how a stale ledger shows, and the data-loss item still promised that a failed run's earlier ledger never merges. Fixed in Q49 (*Summary*, *What changes*, the security, data-loss and *holds up a merge* items, AC15, AC18, AC19, AC22, AC23, AC25 removed, *Risk*, A17 to A19 retired, A20, the design, `context.md`'s wiki entries, new ADR and glossary).

The focused part checked Q48 against the whole pack, since it changes the failure path that AC15, AC18, AC19, AC22, AC23, AC25, the data-loss and *holds up a merge* items, *One source* and A17 to A19 rest on. Because this cycle found a gap, the full check waits for cycle 15.

### Notes for the builder

- `writeAtomic` (`scripts/factory-state.mjs:64`) puts its temporary file beside the target, so the ledger's write needs its own two calls: `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>`, then `renameSync` into the pack, removing the temporary file when either throws.
- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 13 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge, and never lets an earlier run's numbers merge as the job's.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show, the `--remove` mode), Q12, Q16, Q18, Q20, Q34, Q43 and Q45 answered it.

### Gaps

- Assumption not listed, *The ledger run changes or deletes a pack file other than `ledger.md`* and AC22's message to the owner, for a run that the Bash tool's time limit ends: `--remove` deletes every `ledger.md.tmp-*` because the run it follows has ended, but nothing proved that the time limit ends the script's `node` process and not only the shell or `pnpm` above it. A run still going could rename a new `ledger.md` into place after the removal, which the foreman's `git add` would then commit while it tells the owner the merge carries no ledger. Fixed in Q47 (A19, probe needed).

The focused part had no change to check: the pack is unchanged since cycle 12's commit, and cycle 12's change (Q46: AC25, the data-loss item's `--remove` failure state, the design's `--remove` mode) holds against AC18, AC19, AC22 and `writeAtomic` (`scripts/factory-state.mjs:64` to `:70`, whose rename onto a folder fails, so AC18's fault exits 1). The gap above comes from the full check.

### Notes for the builder

- `docs/adr/` already has two files numbered `0006`. Give the new ADR the next free number, `0007`.
- `pnpm factory:ledger <id> --remove` passes `--remove` on to the script (pnpm 12.6.0, checked on 2026-12-13), although the tests run the script with `node`.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 12 (focused)

### Gaps

- *The ledger run changes or deletes a pack file other than `ledger.md`*, a run that fails for a folder where `ledger.md` goes (AC18), then the `--remove` that Q45 now runs after every failed run: nothing said what `--remove` does with that folder, so a recursive delete could remove the pack files inside it, and no criterion tested it. Fixed in Q46 (AC25, the data-loss item's `--remove` failure state, the design's `--remove` mode).

The focused part checked cycle 11's change (Q45: AC22, *Summary*, the data-loss failure model and its killed-run failure state, the design's rule and *One source*, the `stages.md` wiki entry, A18) against AC15, AC18, AC19, AC25, the *holds up a merge* item and `.claude/settings.json:16` and `:18`. The killed-run state, an untracked `ledger.md` left by a run whose commit failed, and a removal whose commit or push fails all hold. Because this cycle found a gap, the full check waits for cycle 13.

### Notes for the builder

- On exit 0, stage `ledger.md` by its path, as the removal does, not `docs/factory` whole, so a stale `ledger.md.tmp-<pid>` whose process id a live process reuses is never committed.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 11 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner. A failed run never holds up the merge, and never lets an earlier run's numbers merge as the job's.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show, the `--remove` mode), Q12, Q16, Q18, Q20, Q34 and Q43 answered it.

### Gaps

- *The ledger run changes or deletes a pack file other than `ledger.md`*, a run killed before its rename with no earlier `ledger.md`, then a merge that fails and a return to build: AC22 ran `--remove` only when the branch held an earlier ledger, and AC18's later run removes the file only when it reaches its write, so the build's step commit (`git add docs/factory`) committed the temporary file and the merge could carry it, while the failure state named AC18 and AC22 as covering it. The `stages.md` wiki entry also left out the removal. Fixed in Q45 (AC22, *Summary*, the failure model and its failure state, the design's rule and *One source*, `context.md`'s `stages.md` entry, A18).

The focused part had no change to check: the pack is unchanged since cycle 10's commit, and cycle 10's change (AC25, AC22, AC19, the data loss and *holds up a merge* items, *Summary*, the design's `--remove` mode, rules, *One source* and *Order of steps*, A17) holds against Q43 and `.claude/settings.json:16` and `:18`. The gap above comes from the full check.

### Notes for the builder

- In `--remove`, delete the `ledger.md.tmp-*` files before `ledger.md`, so a delete that fails leaves `ledger.md` in place, as the design's *One source* line says.
- The script finds its worktree from the current folder, so the foreman can run it as `pnpm -C <worktree> factory:ledger <id>` (and `--remove`), which `Bash(pnpm:*)` matches, and stage with the same `git -C <worktree> add` form the other step commits use.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 10 (focused)

### Gaps

- Q43's answer (a) was recorded, but no criterion, design step or assumption carried it: AC22 and the design still had the foreman delete `ledger.md` with no allowed command (*The ledger holds up a merge*), A17 still rested on `rm`, and no criterion tested what `--remove` deletes (*changes or deletes a pack file other than `ledger.md`*, class data loss) or that it works after a run that failed for a missing `state.md`, log or `origin/main`. Fixed in Q44 (AC25, AC22, AC19, the two *Must never happen* items, *Summary*, the design, A17).

The focused part checked Q43's change against AC16 to AC19, AC22, the data loss and *holds up a merge* items, A17 and `.claude/settings.json:16` and `:18`. Because this cycle found a gap, the full check waits for cycle 11.

### Notes for the builder

- `--remove` deletes every `ledger.md.tmp-*`, not only stale ones: the foreman runs it only after the run it follows has ended, so no live run's file is there.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 9 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events the log shows is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims, losses the log can't show), Q12, Q16, Q18, Q20 and Q34 answered it.

### Gaps

- Consistent, ADR 0006 and `format.md` *Job log*: both say the ledger marks the numbers of a lost event partial, and `context.md` said this job keeps that promise, while Q20 leaves the losses the log can't show unmarked; nothing in the pack updated the record. Fixed in Q41 (`context.md`, the new ADR entry, AC23, the design's `format.md` rule).
- *The ledger run changes or deletes a pack file other than `ledger.md`*, a run killed before its rename with no later run: AC22's removal of an earlier `ledger.md` staged `git add docs/factory`, which commits the killed run's `ledger.md.tmp-<pid>`; AC18 covers only a later run. Fixed in Q42 (AC22, the *Must never happen* failure state, the design).
- Design against Q12 (*The ledger holds up a merge*): AC22's removal deletes `ledger.md`, but `.claude/settings.json` allows no `rm`, the same reason the design gives for not using `git rm`, so the delete may stop a job that merges itself at a prompt. Asked in Q43 (blocking); A17 lists the assumption.

The focused part checked Q40's change (*Out of scope*, the *Must never happen* line, A16) against AC7, `scripts/factory-claim.mjs:68` to `:87` and the hook's claim check (`.claude/hooks/factory-log.mjs:76` to `:78`): it holds. A claim of this job that fails at the job's `session` file while another session holds the job leaves the claim line in the log, which AC7 reads as a claim by another session and marks, so that case is not a silent loss. The gaps above come from the full check.

### Notes for the builder

- `spawnSync` git calls should keep `stdio` as pipes (the default) and drop the output of a failed call, so a git error that names the pack path never reaches stderr (AC17).
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 8 (focused)

### Gaps

- *A number shows as complete while events behind it are missing*: Q38 listed only a failed claim of another job, but a claim of this job that fails before its line is written, or after it at the job's `session` file or the session's claim, also removes the session's earlier claim first; the session's later lines reach no log, and its next claim that passes changes nothing under AC7, so the time between counts as machine time with no mark and no *Out of scope* line. Fixed in Q40 (*Out of scope*, the *Must never happen* line, A16).

The focused part checked Q38's and Q39's changes (AC22, *Summary*, the `stages.md` wiki entry, *Out of scope*, the *Must never happen* line, A16) against AC7, AC9, the design's `stages/7-merge.md` rule, `SKILL.md` *Jobs that change no code*, `scripts/factory-claim.mjs` and the hook. Q39's change holds; A16's `file:line` references hold. Because this cycle found a gap, the full check waits for cycle 9.

### Notes for the builder

- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 7 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`, numbers only, about how the job went: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`, reading other jobs' claims), Q12, Q16, Q18 and Q34 answered it.

### Gaps

- *A number shows as complete while events behind it are missing*: a claim of another job that fails before its line is written removes the session's claim first, so the turn's `stop` reaches no log, no other log holds a `claim`, and the session's later claim of this job reads as normal, leaving the stretch as machine time with no mark and no *Out of scope* line. Fixed in Q38 (*Out of scope*, the *Must never happen* line, A16).
- Consistent, AC22 against *Jobs that change no code*: the ledger step ran only after the gate of 7.1 passes, while such a job skips the gate, so the pack allowed two readings (no ledger, or a ledger after 7.1). Fixed in Q39 (AC22, *Summary*, the `stages.md` wiki entry).

The focused part had no change to check: the pack is unchanged since cycle 6's commit, and cycle 6's change (AC7, AC8, AC17 to AC20, the three *Must never happen* items, the design's *The log* and `turn`, A15, the Turn row, AC23 and *Out of scope*) holds against Q34, Q35 and the hook. The gaps above come from the full check.

### Notes for the builder

- Logs are kept after every merge (Q14), so the other jobs' logs grow with each job: read them as a stream or split once per file, and keep only the `claim` lines' `time` and `session` of the sessions that start turns in this job's log.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 6 (focused)

### Gaps

- Q34's answer (a) is recorded, but no criterion, *Must never happen* item, design step or glossary row carries it: a session that turns to another job still counts as machine time with no mark, and the reads of other jobs' logs it adds have no criterion for text, writes, damage or time. Fixed in Q36 (AC7, AC8, AC17 to AC20, the three *Must never happen* items, the design's *The log* and `turn`, A15, the Turn row).
- Q35's answer (a) is recorded, but *Out of scope* and the `formats/ledger.md` rule don't say that tokens and cost leave out the calls of the turn that runs the ledger. Fixed in Q37 (*Out of scope*, AC23, the design's rule).

The pack's only change since cycle 5's commit is the answers to Q34 and Q35 in `questions.md`; both touch AC7, AC23, the *Must never happen* items and the design's `turn`, which are the gaps above.

### Notes for the builder

- Read the other jobs' claims once, before the walk, into one list sorted by `time` and filtered to the sessions that start turns in this job's log; the walk then checks, at each line, whether a claim of the running turn's session falls between the turn's start and that line.
- List `factory/state/` with `readdirSync` and keep only all-digit names other than `<id>`: `agents`, `otel` and `sessions` sit beside the job folders.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 5 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds `ledger.md`: numbers only, about how the job went. Minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered them, and the size of the change without the pack. A number that rests on missing events is a lower bound marked partial, never a guess. With this, the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner.
- **Problem:** Slice 1 logs each job's raw events, but nothing turns them into numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes past Q1 (the run in step 7, the breakdowns, `unknown`), Q12, Q16 and Q18 answered it.

### Gaps

- *A number shows as complete while events behind it are missing*: a `claim` by another session while a turn runs (the earlier session's `Stop` reaches no log) was read as a normal claim, so the whole stretch counted as machine time with no mark. Fixed in Q32.
- Words: AC7 and the design define when a turn starts and when its end is not recorded, and `context.md`'s glossary had no Turn row. Fixed in Q32.
- Assumptions, A2: it said a `claim` line's `time` is taken at its append, while the claim script takes it at its start, before a git call of up to 5 s. Fixed in Q33.
- *A number shows as complete while events behind it are missing*: a session that turns to another job (`SKILL.md` *Claim*) leaves this job's turn open in its log until the session claims it again, so that time counts as machine time with no mark, and the job's log alone can't show it. Asked in Q34.
- *A number shows as complete while events behind it are missing*: the foreman's calls in the turn that runs the ledger, and those of subagent runs still open then, are in no line yet, so tokens and cost miss them with no mark and no *Out of scope* line. Asked in Q35.

The focused part had no change to check: the pack is unchanged since cycle 4's commit, and Q31's change (AC7, *Must never happen*, the design's `turn`) holds against AC4, AC9 and the hook. The gaps above come from the full check.

### Notes for the builder

- Keep each turn's session (the `session` of the `prompt` or `claim` that started it) in the walk's state, to tell a claim by the same session from one by another (Q32).
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 4 (focused, then full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack gains `ledger.md`, numbers only: minutes per stage with the owner wait inside each, owner wait by reason, machine time and `unknown`, tokens and cost in total and per stage, model and subagent type at the job's pinned prices, spec review cycles, build rounds, blocking findings per round, questions by who answered, and the size of the change without the pack. A number that rests on missing events is a lower bound marked partial, never a guess, so the owner can compare jobs and see whether a change to the factory made them faster, cheaper or lighter on the owner.
- **Problem:** Slice 1 logs raw events but nothing turns them into a job's numbers, and step commits carry no stage a script can read.
- **Not asked:** a report across jobs, any UI, ledgers for past or abandoned jobs, deleting the log.
- **Compared with Q1:** no difference. Where the pack goes beyond Q1 (the run in step 7, the breakdowns, `unknown`), Q12, Q16 and Q18 answered it.

### Gaps

- *A number shows as complete while events behind it are missing*, a lost `Stop` in a turn a `claim` started (a new session's first turn, whose `prompt` the hook doesn't log): AC7 and the design made only a `prompt` after a `prompt` `unknown`, so the time from the claim to the next `prompt` counted as machine time with no mark. Fixed in Q31.

The focused part (Q30's change to the data-loss failure model, against AC18, AC19, AC22 and the design's *One source* note) found no gap.

### Notes for the builder

- Capture git's stdout and stderr (`spawnSync`'s default pipes); never inherit them, or a failing git's message reaches the script's stderr (AC17).
- AC18 lowers the git time limit for one test: an environment variable read like `FACTORY_LEDGER_NOW`, used only by tests, is enough.
- AC20: one `git log --name-only -z` over `origin/main..HEAD` gives every commit's paths in one call, instead of a `git diff-tree` per commit.
- `formats/review.md` shows `blocking: [F2]` with a trailing `# …` comment; strip a comment before parsing the flow list, as `field` in `factory-state.mjs` does.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 3 (focused)

### Gaps

- *Must never happen*, the data-loss item, against Q21's answer and AC22: its failure model said a failed run always merges without a ledger, while a failed commit or push of the earlier `ledger.md`'s removal now merges that earlier ledger, with the owner told once. Fixed in Q30.

### Notes for the builder

- The ledger step's push may run from the main checkout or the worktree: both share the branch ref and its remote-tracking ref, so the lease checks the same value. Write the command in `7-merge.md` as `git push --force-with-lease origin <branch>` with no `-C`, so it matches the new allow rule.
- A `Split into` entry (Q22) is already answered, so this cycle adds no split or cut question.

## Cycle 2 (focused)

### Gaps

- AC22, the design and *Risk* against Q21's answer: no `--force-with-lease` push, no allow rule in `.claude/settings.json` among the outputs, and no rule that the merge goes on with the owner told once when the commit or push fails. Fixed in Q29.
- *Out of scope* against Q20's answer: the losses the log can't show were not listed, and AC9 still pointed at an open question. Fixed in Q29.
- AC7, *Must never happen* and the design still called Q19, Q20 and Q21 open, against `questions.md`, where all three are answered. Fixed in Q29.

### Notes for the builder

- With no expected value, `--force-with-lease` compares the remote head with the local remote-tracking ref. Don't fetch the job branch between 7.1's rebase and the ledger push: a fetch moves that ref, and the lease would then overwrite a remote head someone else moved.

## Cycle 1 (full)

### Goal, in my words

- **Goal:** When a factory job merges, its pack holds a record of numbers about how that job went: the time spent in each stage, the time it sat waiting on the owner (and why), the time the machine worked, the tokens and dollars it used, how many review cycles, build rounds, blocking findings and questions it had, and how big the change was. A number that rests on missing records says so and is never guessed, so the owner can compare jobs and see whether a change to the factory made jobs faster, cheaper or lighter on them.
- **Problem:** Slice 1 records each job's raw events, but nothing turns them into numbers, and the step commits carry no stage a script can read, so the owner can't see per-stage time, how long a job waited on them, or what it cost.
- **Not asked:** a report or comparison across jobs, any UI, numbers for jobs that ended before slice 1 or were abandoned, deleting the raw log after the merge.
- **Compared with Q1:** no difference. Where the pack goes beyond Q1 (step 7 rather than "after the PR opens", per model and per subagent type, the question split, `unknown`), Q12, Q16, Q17 and Q18 answered it.

### Gaps

- A lost or never-fired `Stop` (failed hook, Esc, an API error): a `prompt` after a `prompt` with no `stop` between keeps the turn running, so the owner's time away counts as machine time with no mark, and *Assumptions* doesn't say when `Stop` fires. Asked in Q19 (A13 added). [break]
- Lost lines the log can't show (a `prompt` before a `claim`, a restart's `agent-start`, hooks that stop writing, lock-held `tokens: {}` lines moving tokens between stages): no criterion or *Out of scope* line, and AC9's "never more owner wait" clause is false for them (claim example). Asked in Q20 (A14 added). [break] [code]
- The ledger's commit or push fails, or is rejected after 7.1's rebase with no `--force-with-lease` allowed: AC22 doesn't say whether the merge goes on or which `ledger.md` merges. Asked in Q21. [break] [code] [states]
- Sized: 24 criteria and no split proposed. Asked in Q22. [format]
- AC7 against the design: a run that never stops and never starts again was machine time, not unbounded. Fixed in Q23. [code] [states]
- The design: after an `agent-stop` whose start was lost, the time to the next message fell in no bucket. Fixed in Q23. [code]
- AC7 against the hook: a repeat `agent-stop`, normal per #545 Q44 and Q45, was read as a lost start and cut owner wait. Fixed in Q23. [code]
- Security item: `state.md`'s `prices` (`fetched`, model keys, prices) was copied or summed unchecked, with no canary in AC17. Fixed in Q24. [break] [code]
- *The ledger holds up a merge*: no rule for exit codes other than 0 and 1, and no time limit on git calls. Fixed in Q25. [break] [format]
- AC22: `git rm` is not in the allow list, so a self-merging job would stop at a prompt. Fixed in Q25. [code]
- A run killed before its rename leaves `ledger.md.tmp-<pid>`, which `git add docs/factory` would commit. Fixed in Q25. [break]
- One source, the ledger (worktree, branch, remote): no note on where a new ledger takes effect or the order of writes. Fixed in Q25. [break]
- Testable, AC4: no job start or run time, so `unknown` and machine time had no expected numbers. Fixed in Q26. [format]
- Testable, AC8: a line with `v: 2` was skipped by the criterion and kept by the design. Fixed in Q26. [format] [states]
- Testable, AC18: the unreadable log had two outcomes, and no fault named its outcome. Fixed in Q26. [format]
- Testable, AC17 and AC18: "a git command that fails" named no command and no way to force it. Fixed in Q26. [format]
- AC12 against the design: `cost` partial with no priced tokens. Fixed in Q26. [code] [states]
- Complete, empty branch: no commit in `origin/main..HEAD` had no criterion. Fixed in Q26. [states]
- Complete, answers by `other` or with no answer paragraph: no criterion. Fixed in Q26. [states]
- A torn last log line read while a hook appends: unlisted assumption that marked numbers partial with no event missing. Fixed in Q26 (A12 added). [break]
- AC21: the freeze commit of step 3c carried no trailer and would mark the stage minutes partial. Fixed in Q27. [code]
- A7 against *Jobs that change no code*: builder commits can be pack-only. Fixed in Q27. [code]
- One source, the stage (`state.md`, trailer, log line): no note on which wins or the order of writes, and no word on owner wait above a stage's minutes. Fixed in Q27. [break] [states]
- Format: the spec links Job log and Claim to `context.md#glossary`, which had no rows for them. Fixed in Q28. [format]
- Glossary: **Owner wait** in `GLOSSARY.md` says "the owner's next message", against Q9. Fixed in Q28 (AC24). [states]
- Glossary: Stage minutes, Gap (two meanings, wrong ends) and Machine time didn't match the criteria. Fixed in Q28. [states]
- Two readings of the security item: the output line carried the pack folder's name, which holds the issue title. Fixed in Q28. [break]
- Unlisted assumption: git trailer support. Fixed in Q28 (A11 added). [break]

### Notes for the builder

- Run every git command with `-C <worktree root>`, so `-- .` counts the whole diff from any subfolder.
- Use `Number.isSafeInteger` for log counts: `1e300` passes `Number.isInteger`, and the sum becomes `Infinity`, which `JSON.stringify` writes as `null`.
- `field` (`scripts/factory-state.mjs`) cuts a value at ` #`, so a `prices` JSON string with ` #` no longer parses: `prices: none` and a partial cost, safe but worth knowing.
- Stage minutes can take every commit's paths in one `git log --reverse --name-only -z --format=… origin/main..HEAD` instead of one `git diff-tree` per commit, which keeps AC20's 200 commits well inside 5 s.
- Run `git diff --numstat -z` with `--no-renames`: a rename prints an empty path field and two paths under `-z`.
- `writeAtomic` already removes its temporary file on a failed write or rename (scripts/factory-state.mjs:64-72); the top-level handler only needs it after a crash outside that call.
- A merge or empty commit has no paths from `git diff-tree -r`; treat a commit with no paths as not pack-only.
- A subagent whose `agent_type` is literally `foreman` would merge into the foreman's row; consider mapping it to `other`.
