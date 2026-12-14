## Open

### Q61: Keep the spec review's fix since Q58?

**Blocking:** yes — the review step before the proof (factory step 3, *On pass*).

**Impact:** a fix the owner disagrees with gets built into the ledger — the owner — normal use — a changed answer reruns the spec review.

Since Q58 the spec review made one fix: Q60, which writes proof run 2 and Q59 into A13, *Risk*, AC7 and the design (a message typed during a turn, Esc, and an API error all give `unknown` and partial), and corrects two line citations into `proof.md`. What AC7 computes is unchanged.

- (a) Keep it.
- (b) Overturn it.

Recommendation: (a).

## Answered

### Q60: Proof run 2 and Q59 carried into the pack

**Answer:** Proof run 2 found A13 wrong in part and the owner kept AC7 as it is (Q59), but the pack still said a mid-turn message reaches `UserPromptSubmit` only after the turn ends, and that Claude Code may fire `Stop` on Esc or an API error. A13 is now settled on `proof.md` run 2 with what is true instead and Q59's answer; *Risk* says an Esc fires no `Stop`, an API error only an unlogged `StopFailure`, and that a message typed during a turn makes the time up to it `unknown` and partial every time; AC7's clause, the correctness item's failure state, the design's `turn` rule and `context.md` (Q59 in the decisions, the glossary's **Turn**) name the mid-turn message as one more cause of a `prompt` after a `prompt`. What AC7 computes does not change. Run 2 also moved run 1's lines in `proof.md`, so A4 now cites `proof.md:64` and A21 `proof.md:99`. No criterion was added or removed. (enrich)

### Q59: A message typed during a turn (proof run 2, A13 wrong in part)

**Answer:** (a) Keep AC7 as it is: the time from the first `prompt` to the second is `unknown`, and owner wait and machine time are marked partial, also when the owner typed during a turn. Recommendation taken. (user)

The probe (`proof.md`, run 2) found that a message sent while a turn runs reaches `UserPromptSubmit` inside that turn, before its one `Stop`. The log then shows a `prompt` after a `prompt` with no `stop` between, the same pattern as a turn stopped with Esc (no `Stop` fires then; an API error fires `StopFailure`, which no hook records). AC7 counts it as `unknown` and partial. Q55 accepted this for Esc; the probe shows it also happens every time the owner types mid-turn.

- (a) Keep AC7 as it is: the time from the first `prompt` to the second is `unknown`, and owner wait and machine time are marked partial. Owner wait stays a lower bound.
- (b) Read a `prompt` after a `prompt` as a message typed during the turn: the turn keeps running, as machine time, with no mark. A turn stopped with Esc then counts the owner's time away after it as machine time, unmarked.

Recommendation: (a). The `unknown` is usually the few minutes the turn ran on, and it never hides a long wait after an Esc as machine time.

### Q58: Keep the spec review's fix since Q53?

**Answer:** Keep it. (user)

Q53 kept the fixes up to Q52. Since then the spec review made one: Q57, which carries Q54 to Q56 into the pack, with two notes: an Esc followed by a `!` command can count the wait after the Esc as machine time with no mark (in *Risk*), and the few seconds of a `!` command's reply count as owner wait, since the log can't place them.

- (a) Keep it.
- (b) Overturn it.

Recommendation: (a).

### Q57: Q54 to Q56 carried into the pack

**Answer:** The owner's answers to Q54, Q55 and Q56 were recorded but no criterion, design step, risk or assumption carried them. Q54: AC22 now has 7.2 merge with `--match-head-commit <sha>` after a pushed ledger commit, run once more when it fails, then without the flag with the owner told once that the merge may not carry the new ledger; the *holds up a merge* item, *Summary*, the design's 7-merge rule, *One source* and the `stages.md` wiki entry say so, and A4 is settled on the protection probe and `gh pr merge --help`. Q55: *Risk* names A13 as an accepted known risk and says what each outcome does to the numbers, and A13 says it was accepted. Q56: a gap that a `stop` ends, with no `prompt` or `claim` since the last `stop`, is owner wait with the earlier `stop`'s reason and stage and marks nothing (AC4 gains a case, AC7 loses its `stop` clause, AC9 leaves out the drops that look like an owner's command, the design's buckets, *What changes*, the two correctness items, *Out of scope*, AC24's **Owner wait** entry, `context.md`'s glossary, and new A21). The log has no line where the reply's turn starts, so "the turn it closes counts as machine time" can't be computed: its few seconds fall inside the owner wait, which the owner-wait item and *Out of scope* now name. No criterion was added or removed. (enrich)

### Q56: A `!` command of the owner's shows as a `stop` with no `prompt`

**Answer:** (a) A `stop` with no `prompt` or `claim` since the last `stop` ends the gap as owner wait at that `stop`'s time, with the reason the earlier `stop` gave; the turn it closes counts as machine time. Recommendation taken. (user)

#547's own log shows it twice: an owner's `!` command (such as `! zed .`) fires no `UserPromptSubmit`, but its turn ends with a `Stop`. The log then has a `stop` right after a `stop`. The design reads that as a turn whose message was lost, so the wait before it becomes `unknown` and partial.

- (a) A `stop` with no `prompt` or `claim` since the last `stop` ends the gap as owner wait at that `stop`'s time, with the reason the earlier `stop` gave: the owner typed the command. The turn it closes is a few seconds and counts as machine time.
- (b) Keep it `unknown` and partial.

Recommendation: (a). A `!` command is always the owner's, and a lost `prompt` line (a failed hook) is the rarer cause.

### Q55: `Stop` on Esc or an API error (proof A13 unproven)

**Answer:** (a) Accept it as a known risk, named in *Risk*: the design gives an honest number either way. Recommendation taken. (user)

The probe stopped at Claude Code's folder trust prompt, which only the owner can accept (`proof.md`, A13).

- (a) Accept it as a known risk, named in *Risk*: the design gives an honest number either way.
- (b) The owner runs the probe: start `claude` in a scratch folder with logging hooks, accept the trust prompt, press Esc mid-turn, and read which hooks fired.

Recommendation: (a). Both outcomes already give a number that is right or marked partial.

### Q54: A push right before the merge (proof A4 unproven)

**Answer:** (a) Merge with `--match-head-commit <sha of the ledger commit>`; on a refusal run the same merge once more, and if that is refused too, merge without the flag and tell the owner once. Recommendation taken. (user)

`main` has no protection and no rulesets, so no check holds the merge (`proof.md`, A4). Whether `gh pr merge` right after a push always merges the pushed commit needs a throwaway PR on the repo, which the proof doesn't make.

- (a) Merge with `gh pr merge <pr> --squash --delete-branch --match-head-commit <sha of the ledger commit>`. GitHub then refuses a merge whose head is not the pushed commit; on a refusal, the foreman runs the same merge once more, and if that is refused too, merges without the flag and tells the owner once.
- (b) Accept it as a known risk, named in *Risk*.
- (c) Run the probe: a throwaway PR on the repo, pushed and merged at once, then closed and its branch deleted.

Recommendation: (a). It makes the case impossible rather than unlikely, at the cost of one flag.

### Q53: Keep the spec review's fixes?

**Answer:** Keep them all. (user)

The spec review settled these from the recorded answers, without asking: Q23 to Q33, Q36 to Q41, Q49 and Q52 (Q42 to Q47 were superseded by Q48).

- (a) Keep them all.
- (b) Overturn the ones named.

Recommendation: (a).

### Q52: Q50's answer carried into the pack

**Answer:** Q50 was answered (a), but the pack still promised that every earlier run's ledger that merges is marked stale, with AC23's rule of a later commit that changes another file. Now the stale rule is: a ledger is stale when its `head` is not the parent of the commit that last changed `ledger.md` (a rebase or a later commit), or when a commit after that one changes a file other than `ledger.md`. An earlier run's ledger committed with no work after it (a merge that failed, then a run that failed) is not marked, its numbers miss only the time after its `computed`, and the foreman tells the owner once that the merge carries an earlier run's ledger. *Summary*, *What changes*, the data-loss item and its failure states, AC22, AC23, the design's step 7 text, `formats/ledger.md` rule and *One source*, and `context.md`'s Q list, new ADR, `pack.md` and `stages.md` wiki entries and the glossary's Ledger say "stale when the branch moved past it". No criterion was added or removed. (enrich)

### Q51: Stop the spec review here?

**Answer:** (a) Stop. One last cycle carries Q50 into the pack, fixes only, and returns `pass`; any gap left goes to the builder as a note. (user)

- (a) Stop. One last cycle carries Q50 into the pack, fixes only, and returns `pass`; any gap left goes to the builder as a note.
- (b) Run 5 more cycles.

Recommendation: (a). The open gaps are rare ones, none is a likely data loss or security failure, and the tier is low.

### Q50: An earlier ledger that the stale rule doesn't mark

**Answer:** (a) A ledger is stale when its `head` is not the parent of the commit that last changed `ledger.md`, or when a later commit changes another file; the no-new-work case is not marked stale, and the pack says "stale when the branch moved past it". (user)

AC22, *What changes* and the data-loss item promise that an earlier run's ledger that merges after a failed run is marked stale by its `head`. AC23's rule marks a ledger stale only when the merged PR has a commit after its `head` that changes a file other than `ledger.md`. Two cases break the promise:

- No new work: run 1 passes and its commit (which changes only `ledger.md`) is pushed, `gh pr merge` fails, the job comes back to step 7, `main` has not moved, and run 2 fails. No commit after run 1's `head` changes another file, so the rule calls the earlier ledger current, though it lacks the time from its `computed` to the merge. Git can't tell this case from a ledger that ran right before a merge that passed.
- A rebase: 7.1 rebases the branch when `main` moved, so the earlier ledger's `head` is no longer one of the PR's commits, and the rule doesn't say whether a commit is then "after" it.

- (a) The rule marks a ledger stale when its `head` is not the parent of the commit that last changed `ledger.md` (a rebase or a later commit), or when a commit after that changes a file other than `ledger.md`. In the no-new-work case the earlier ledger is not marked stale: its numbers miss only the time after its `computed`, which the file shows, and the foreman tells the owner once that the merge carries an earlier run's ledger. AC22, *What changes*, the data-loss item, AC23, the design's *Rules* and *One source*, the glossary's Ledger and the `pack.md` and `stages.md` wiki entries say "stale when the branch moved past it".
- (b) As (a), and the foreman also writes a PR comment on a failed run saying the merged ledger is an earlier run's, so the merged PR keeps the record of the no-new-work case.
- (c) Also mark a ledger stale when its `computed` is more than a set time before the merge. This needs a threshold and the merge time, which the ledger doesn't hold.

Recommendation: (a). It keeps Q48's design with no new step, and it says plainly the one case git can't show.

### Q49: Q48's answer carried into the pack

**Answer:** Q48 was answered, but no criterion, design step or assumption carried it: the pack still had the `--remove` mode, AC25, the temporary file in the pack, and the removal, commit and push after a failed run. Now the temporary file is `factory/state/<id>/ledger.md.tmp-<pid>`, renamed into the pack only when the ledger is whole (AC19, the design's step 5, A20); a failed run stages, commits, pushes and deletes nothing, and the foreman tells the owner once which ledger the merge carries (AC22); the frontmatter has `head`, the full hash of `HEAD` at the run, beside `computed` (AC15, the design's *The file*); `formats/ledger.md` gives the stale rule, a ledger whose merged PR has a later commit that changes another file (AC23). AC18 tests `factory/state/<id>/` read-only and a killed run's file there. AC25 is gone, with no other id changed, and *Summary* says 24 criteria, 19 by test. The security and data-loss items, the *holds up a merge* item, *What changes*, *Risk*, the design's *Rules*, *One source* and *Order of steps*, the `pack.md` and `stages.md` wiki entries, the new ADR and the glossary's Ledger say the same. A17 to A19 backed the removal and are no longer used; Q42 to Q47 are superseded by Q48. (enrich)

### Q48: Simplify what step 7 does when a ledger run fails?

**Answer:** (a) Simplify: the temporary file lives in `factory/state/<id>/` and is renamed into the pack only when the ledger is ready; a failed run touches nothing in the pack or on the branch, and the foreman merges and tells the owner once; each ledger records the head commit and the time it was computed, so an earlier run's ledger shows itself as stale. The `--remove` mode, AC25 and the clean-up rules of Q42 and Q44 to Q47 go. (user)

Since cycle 9, five fixes in a row (Q42, Q44, Q45, Q46, Q47) patched one promise: a failed or killed ledger run never lets an old or half-written ledger merge. Each fix opened the next case: a temporary file left in the pack, how `--remove` is allowed, when it runs, a folder where `ledger.md` goes, a late rename after a timeout. The cause is the design: the temporary file lives in the pack, and a failed run deletes an earlier committed ledger, so every failure path has to clean up git.

- (a) Simplify. The script writes its temporary file in `factory/state/<id>/` in the main checkout, outside the pack, and renames it into the pack only when the whole ledger is ready. A failed run touches nothing in the pack or on the branch; the foreman merges and tells the owner once. Each ledger records the head commit and the time it was computed, so an earlier run's ledger shows itself as stale (its head is not the merged branch's). The `--remove` mode, AC25 and the clean-up rules of Q42 and Q44 to Q47 go.
- (b) Diagnose first: a subagent lists every failure state of the promise as a matrix and checks the current spec against it, then proposes a fix.
- (c) Keep the current design and let the spec review go on.

Recommendation: (a). It removes the failure paths instead of patching them, and an earlier ledger that merges is labelled stale rather than hidden.

### Q47: The run the Bash tool's time limit ends [superseded by Q48]

**Answer:** AC22 counts the Bash tool's time limit as a failed run and then runs `--remove`, which deletes every `ledger.md.tmp-*` on the ground that the run it follows has ended. Nothing in the pack proved that the time limit ends the script's `node` process and not only the shell or `pnpm` above it. A run still going could rename its file into place after the removal, and the foreman would then commit that `ledger.md` while telling the owner the merge carries no ledger. A19 now lists the assumption, with a probe. No criterion changes. (enrich)

### Q46: `--remove` after a run that failed for a folder at `ledger.md` [superseded by Q48]

**Answer:** Since Q45, the foreman runs `--remove` after every failed run, and AC18 lists a folder where `ledger.md` goes as one cause of a failed run. Nothing said what `--remove` does with that folder: a recursive delete would remove the files inside it, which are pack files other than `ledger.md` (the data-loss item, class data loss), and no test covered it. AC19 already says `--remove` deletes only the `ledger.md` and `ledger.md.tmp-*` files, and the design treats a delete that fails as exit 1, which AC22 handles by telling the owner once. So AC25 now tests a folder named `ledger.md` that holds a file: one fixed line, exit 1, the folder and its file unchanged; the data-loss item's `--remove` failure state names it, and the design's `--remove` mode deletes files only. (enrich)

### Q45: A killed run's temporary file after a return to build [superseded by Q48]

**Answer:** The data-loss item listed a killed run's `ledger.md.tmp-<pid>`, which a later `git add docs/factory` would commit, as covered by AC18 and by AC22 when no run comes after it. But AC22 ran `--remove` only when the branch held an earlier `ledger.md`, and AC18's later run removes the file only when it gets to its write. With no earlier ledger, the file stayed in the worktree; after a merge that failed and a return to build, the build's step commit committed it before any later run, and the merge could carry it. AC22 now runs `--remove` after every failed run, and stages, commits and pushes the removal only when the branch holds an earlier `ledger.md`; *Summary*, the failure model and its failure state, the design's rule and *One source*, and the `stages.md` wiki entry say the same. A18 lists that `git add <path>` stages a deleted file's removal. (enrich)

### Q44: Q43's removal mode in the criteria and the design [superseded by Q48]

**Answer:** Q43 chose `pnpm factory:ledger <id> --remove`, but AC22, AC19, the design and A17 still had the foreman delete `ledger.md` with no allowed command, and no criterion tested what the new mode deletes. AC25 (new, by test) now covers it with AC18's checks, the outputs Q43 (a) names, and a run with `state.md`, the log and `origin/main` missing, since a removal follows a run that may have failed for any of them. AC22 calls `--remove`, and a removal that fails goes on to 7.2 with the owner told once, as Q21 does for a commit or push. AC19, the data loss and *holds up a merge* items, *Summary* (25 criteria, 20 by test), the design's script, rules, *One source* and *Order of steps* say the same. A17 is settled: `Bash(pnpm:*)` and `Bash(git add:*)` are allowed. (enrich)

### Q43: How does step 7 delete an earlier `ledger.md` with no permission prompt? [superseded by Q48]

**Answer:** (a) A `pnpm factory:ledger <id> --remove` mode, allowed by `Bash(pnpm:*)`, removes the earlier `ledger.md`. (user)

When a run fails and the branch holds an earlier `ledger.md`, AC22 has the foreman delete the file before it commits the deletion. The design picked `git add` over `git rm` because `git rm` is not in `.claude/settings.json`'s allow list and a prompt would stop a low-risk job that merges itself. But `rm` is not in that list either, so deleting the file asks for permission the same way, unless the factory's permission mode allows it (A17, probe needed). The merge then waits on the owner, which Q12 rules out.

- (a) The script deletes it: `pnpm factory:ledger <id> --remove` deletes the pack's `ledger.md` and any `ledger.md.tmp-*` there, and nothing else, prints one line and exits 0, or 1 when it can't. `Bash(pnpm:*)` already allows it. AC22 calls it in place of the delete, and a test covers it with AC18's checks (no other file changes).
- (b) A new allow rule for `rm` of the ledger in a job's worktree. Allow rules match a command's prefix, so the rule would have to name the worktree's absolute path, which differs per job, or allow `rm` of more than the ledger.
- (c) Keep the delete as written, and accept a prompt at step 7 when a run fails after an earlier one wrote a ledger. This is rare (a second step 7 and a failed run), but it holds the merge until the owner answers.

Recommendation: (a). It needs no new permission, keeps every write of the ledger in one script that the tests check, and removes a killed run's temporary file in the same call.

### Q42: A killed run's temporary file at the ledger's removal [superseded by Q48]

**Answer:** AC22 staged the removal of an earlier `ledger.md` with `git add docs/factory`. When the run that failed was killed (a signal, the Bash tool's time limit) after writing its `ledger.md.tmp-<pid>` and before its rename, no handler removes that file and no later run comes before the merge to remove it (AC18 covers only a later run), so `git add docs/factory` committed it and the merge carried it. AC22, the *Must never happen* failure state and the design now stage `docs/factory/<id>-<slug>/ledger.md` alone. (enrich)

### Q41: Lost lines and ADR 0006

**Answer:** ADR 0006 (factory numbers from hooks) says the ledger marks the numbers of a lost event partial, and `format.md`'s *Job log* rule *A failed hook* says the ledger reads a gap as partial numbers, while `context.md` said this job keeps that promise. Q20's answer leaves the losses the log can't show unmarked (*Out of scope*). `context.md` now says so, the new ADR records that it narrows ADR 0006's consequence, and AC23 and the design have `format.md`'s rule say which losses are marked. (enrich)

### Q40: A failed claim of this job

**Answer:** Q38 listed a failed claim of another job, but a claim of this job fails the same way: before its line is written (a failed append, an unreadable `state.md`), or after it, when writing the job's `session` file or the session's claim fails (`scripts/factory-claim.mjs:68` to `:87`). Each removes the session's earlier claim first, so the hooks write the session's later events to no log, and the session's next claim that passes reads as a claim by the session that started the turn, which AC7 says changes nothing: the time between counts as machine time with no mark. No log shows this loss, so, as Q20 and Q38 answer, *Out of scope*, the *Must never happen* line for such losses and A16 now name it. (enrich)

### Q39: The ledger in a job that changes no code

**Answer:** AC22, the *Summary* and the `stages.md` wiki entry ran the ledger step only after the gate of 7.1 passes, while a job that changes no code skips that gate (`SKILL.md`, *Jobs that change no code*), so the pack allowed two readings: no ledger for such a job, or a ledger after 7.1. Q1 asks for a ledger for each factory job, and *Out of scope* already describes the ledger of a job that changes no code, so the step now runs after 7.1 also when the gate is skipped. (enrich)

### Q38: A failed claim of another job

**Answer:** When the session whose line started the running turn claims another job and that claim fails before its `claim` line is written, `pnpm factory:claim` has already removed the session's earlier claim (A16), so the turn's `stop` reaches no log, no other job's log holds a `claim` for AC7 to find, and the job's log shows only the session's later claim of this job, which AC7 reads as a normal claim: the time between counts as machine time with no mark. No log shows this loss, so, as Q20 answers for the losses the log can't show, *Out of scope* now lists it, and the *Must never happen* line for such losses names it. (enrich)

### Q37: Q35's answer carried into the pack

**Answer:** Q35 was answered (a), but *Out of scope* and the design's `formats/ledger.md` rule did not say so yet. *Out of scope* now lists the calls of the turn that runs the ledger, and of subagent runs still open then, as left out of tokens and cost with no mark, and AC23 and the design's `formats/ledger.md` rule say the format states it. (enrich)

### Q36: Q34's answer carried into the pack

**Answer:** Q34 was answered (a), but no criterion, *Must never happen* item or design step said so yet. AC7 and the design's `turn` now read each other job's log for that session's `claim` lines: such a claim, after the turn's start, ends the turn's record, and the whole stretch, from the turn's start to the next `prompt` or `claim` of the job's own log (or the ledger run), is `unknown`, apart from what a subagent run with a start and a stop covers, with owner wait and machine time partial. This is the stretch Q34 describes, prompt to return, so the session's time on other jobs never counts as owner wait or machine time (Q13). An other job's log that is there but can't be read, or a damaged line of it, may hide such a claim, so it marks owner wait and machine time partial (AC8), as Q13 asks for a number that rests on missing events. As Q34 said, the data-loss item and AC18 cover those logs, AC17 puts a canary in one, AC19 opens them for reading only, AC20 times the run with two of them, A15 records that the session hash is the same in every log, and `context.md`'s Turn row says so. (enrich)

### Q35: The calls of the turn that runs the ledger

**Answer:** (a) Accept it, and say so in *Out of scope* and `formats/ledger.md`. Recommendation taken. (user)

The hooks count the foreman's calls only at the `stop` that ends its turn, and a subagent's only at its `agent-stop` (.claude/hooks/factory-log.mjs:125 to 144, 109 to 122). The ledger runs inside a turn, so the foreman's calls since its last `stop`, and the calls of any subagent run still open, are in no line yet, and the tokens and cost show as complete. In most jobs this is the few calls of step 7 since the last turn ended; it is more when the foreman runs several steps in one turn.

- (a) Accept it and say so: tokens and cost count the lines logged before the run; the calls of the turn that runs the ledger, and of subagent runs still open then, are not in them and mark nothing. *Out of scope* and `formats/ledger.md` say so.
- (b) Mark `tokens` and `cost` partial in every ledger, since every run happens inside a turn. The mark then says nothing about a job.
- (c) The script also counts the running turn's calls: it reads the session's transcript from the offset the `Stop` hook recorded in `sessions/<hash>/main.json`, in memory and for numbers only, as the hook does, and writes nothing. More code, and the script reads a transcript that holds text.

Recommendation: (a). The missing calls are few in most jobs, they are the same part of every job, so jobs stay comparable, and (b) and (c) cost more than they tell.

### Q34: A turn left open when the session turns to another job

**Answer:** (a) The script also reads every `factory/state/*/log.jsonl`, read only, for that session's claims of other jobs, and counts the stretch as `unknown`, marked partial. Recommendation taken. (user)

The factory skill tells the foreman to claim each time it turns to another job in the same session (`SKILL.md`, *Every step*, *Claim*). When the owner types `/factory 548` in the session that holds job 547, the hook logs that `prompt` in 547's log, the claim moves the session to 548, and the turn's `stop` goes to 548's log. When the session comes back with `/factory 547`, its `prompt` goes to 548's log and only its `claim` reaches 547's. So 547's log shows a `prompt`, then, hours or days later, a `claim` by the same session, with no `stop` between. The design counts that whole time as machine time with no `partial` mark, so machine time is no longer a lower bound (Q13, Q18). 547's log alone can't tell this from a normal claim in the turn the owner's message started.

- (a) The ledger also reads every `factory/state/*/log.jsonl` in the main checkout, for read only, and keeps only the `claim` lines' times and session hashes. A `claim` of another job by the session whose line started this job's running turn ends that turn's record: the time from the turn's start to that `claim` is `unknown`, except where a subagent run with a start and a stop covers it, with owner wait and machine time partial, as Q19 answers. The data-loss item and AC18 cover those logs too.
- (b) Change `pnpm factory:claim` to append a line to the job the session held before when it claims another one, so the job's own log shows where its turn's record ends. This grows the job into slice 1's code, as Q20's option (b) would have.
- (c) Accept it: list it under *Out of scope* as a loss the job's log can't show, as Q20 answers for the others. Machine time then counts the time the session spent on other jobs.

Recommendation: (a). It needs no change to slice 1, the script still only reads, and every number keeps Q13's meaning.

### Q33: When a `claim` line's time is taken

**Answer:** A2 said every line's `time` is taken at its append, citing scripts/factory-claim.mjs:24. The claim script takes its `time` when it starts (scripts/factory-claim.mjs:24), before its git call, which may take up to 5 s, and its append (scripts/factory-claim.mjs:71). A2 now says so; its probe already counts every line whose `time` is lower than the line before, `claim` lines included. (enrich)

### Q32: A `claim` by another session while a turn runs

**Answer:** When another session claims the job while a turn runs, the earlier session no longer holds the job, so the hook writes its `Stop` to no log (.claude/hooks/factory-log.mjs:76 to 78). The log shows a turn's start, then another session's `claim`, with no `stop` between, and the design read it as a normal claim and counted the whole time as machine time with no mark. As Q19 and Q31 answer for a turn whose end the log didn't record, the time from the turn's start to that `claim` is now `unknown`, apart from what a subagent run with a start and a stop covers, with owner wait and machine time partial, and the `claim` starts a new turn. A `claim` by the session whose line started the turn stays normal. The `session` field tells them apart. AC7, *Must never happen*, the design and `context.md`'s new Turn row say so. (enrich)

### Q31: A lost `Stop` in a turn a claim started

**Answer:** Q19's rule now covers a turn that a `claim` started. A new session's first turn logs no `prompt`, since the hook logs only for a session that holds the claim (.claude/hooks/factory-log.mjs:76 to 79), so the turn starts at the claim. When its `Stop` is lost, the log shows a `claim` and then a `prompt` with no `stop` between, and the design counted that time as machine time with no mark. A turn now starts at the first `prompt` or `claim` after the last `stop`, and the time from that start to a later `prompt` with no `stop` between is `unknown`, apart from what a subagent run with a start and a stop covers, with owner wait and machine time partial, as Q19 and Q18 answer. AC7, *Must never happen* and the design say so. (enrich)

### Q30: The data-loss failure model carries Q21's answer

**Answer:** The failure model of *Must never happen* "The ledger run changes or deletes the job log, `state.md` or a pack file other than `ledger.md`" said the foreman always merges without a ledger after a failed run. Under Q21's answer, a failed commit or push of the earlier `ledger.md`'s removal lets that earlier ledger merge, with the owner told once. The failure model now says so, as AC22 and its failure-state line already do. (enrich)

### Q29: The pack carries the answers to Q19, Q20 and Q21

**Answer:** AC7, AC9, AC22, *Must never happen* and the design no longer call Q19, Q20 and Q21 open. AC22 and the design push the ledger commit, and the commit that removes an earlier ledger, with `git push --force-with-lease origin <branch>`; when a commit or push of the step fails, the job goes on to 7.2 and the owner is told once that the merge carries no ledger, or an earlier run's. The design's outputs add `.claude/settings.json` with `Bash(git push --force-with-lease origin factory/:*)`, *Risk* names it, and the `stages.md` wiki entry says so. *Out of scope* lists the four losses the log can't show (Q20). (enrich)

### Q22: Split into: the ledger script, and the trailer with step 7?

**Answer:** (b) Keep one job. Recommendation taken. (user)

The spec has 24 criteria, more than about 15.

- (a) Split into two jobs. Child 1, the script and its format: AC1 to AC20 and AC23. Child 2, the `Factory-Stage` trailer rule, the step 7 wiring and the docs: AC21, AC22 and AC24, based on child 1.
- (b) Keep one job. The criteria are facets of one script, the trailer and step 7 are a few lines of rules, and neither half is useful alone: the script without step 7 never runs, and the trailer without the script is read by nothing.

Recommendation: (b). A split adds a job and a PR for a few lines of rules, and child 2 would wait on child 1 anyway.

### Q21: The ledger's commit or push fails

**Answer:** (a) Push the job branch with `--force-with-lease` in the ledger step, with a new allow rule `Bash(git push --force-with-lease origin factory/:*)`. When the commit or the push still fails, merge anyway and tell the owner once that the merge carries no ledger, or an earlier run's. Recommendation taken. (user)

Step 7.1 rebases onto `origin/main` when `main` moved, and nothing pushes that rebase today: `gh pr merge` squashes the remote branch. A plain `git push` of the ledger commit after such a rebase is rejected, and `.claude/settings.json` allows no `--force-with-lease`. A push can also fail on the network. The spec says nothing about either, so the job may merge an earlier run's `ledger.md` as its numbers, or merge with none and say nothing.

- (a) Push the job branch with `--force-with-lease` in the ledger step (a new allow rule, `Bash(git push --force-with-lease origin factory/:*)`), so a rebase can't reject it. When the commit or the push still fails, merge anyway (Q12) and tell the owner once that the merge carries no ledger, or an earlier run's.
- (b) As (a), but when the push fails and the remote branch holds an earlier `ledger.md`, stop before the merge and ask the owner, so old numbers never merge. This can hold up a merge, against Q12.
- (c) No new permission: on a rejected push, skip the ledger and merge, telling the owner once.

Recommendation: (a). The factory owns the job branch, the lease keeps the push from overwriting anyone else's work, and a failed push is shown to the owner rather than hidden.

### Q20: Lost lines the log can't show

**Answer:** (a) Accept them: list them under *Out of scope* as losses the log can't show, and keep AC9's "never more owner wait" clause only for drops the ledger can see. Recommendation taken. (user)

Some losses leave no trace the ledger can see:

- a `prompt` line lost just before a `claim`: the gap ends at the claim a minute later, so owner wait grows by that minute with no mark (AC9's last clause, as written, is false for this);
- a restart's `agent-start` lost: the agent's next stop looks like a repeat stop, so the gap runs on as owner wait;
- hooks that stop writing with no error: the log just ends, and the time after its last line counts as the turn that the ledger run is part of;
- a `Stop` or `SubagentStop` that finds the hook's lock held writes `tokens: {}`, and its calls are counted on a later line, maybe in a later stage, so the totals stay whole but the split per stage moves (A14).

- (a) Accept them: list them under *Out of scope* as losses the log can't show, and keep AC9's "never more owner wait" clause only for drops the ledger can see (a `stop`, an `agent-stop`, an agent's only `agent-start`).
- (b) Make them visible: change slice 1's hook to number each session's lines, so the ledger can see a missing line and mark the numbers partial. This grows the job into slice 1's code.

Recommendation: (a). The cases are rare, each moves a number by little, and (b) needs a change to the hook and its tests. AC9 follows (a) until this is answered.

### Q19: A turn whose end the log didn't record

**Answer:** (a) The time from the first `prompt` to the next one is `unknown`, except where a subagent run with a start and a stop covers it, and owner wait and machine time are marked partial. Recommendation taken. (user)

When the foreman's turn ends with no `Stop` line, the log shows a `prompt` and then another `prompt` with no `stop` between. That happens when the `Stop` hook fails or is killed (it quits after 3 s), and, if Claude Code fires no `Stop` then (A13, probe needed), every time you stop a turn with Esc or an API error ends it. Today's design keeps the turn running until the next message, so the time you spent away after the turn stopped counts as machine time with no `partial` mark, and machine time is no longer a lower bound (Q13, Q18).

- (a) The time from the first `prompt` to the next one is `unknown`, except where a subagent run with a start and a stop covers it, and owner wait and machine time are marked partial. Every turn you stop with Esc then makes those two numbers partial.
- (b) Count that time as machine time with no mark, as if the turn ran until your next message.
- (c) Count it as machine time up to the last line the log has from that turn (a subagent's stop, a claim), and as `unknown`, marked partial, after that.

Recommendation: (a). It is Q18's rule for time the log can't place, it is simple, and the `partial` mark tells the truth when a turn was cut short. AC7 and the design follow (a) until this is answered.

### Q23: A run with no stop, a lost start, and a repeat stop

**Answer:** The design now follows AC7: a run whose `agent-start` has no later `agent-stop` of the same agent is unbounded even when no later start comes, found before the walk. An `agent-stop` of an agent with no `agent-start` in the log ends a gap as `unknown` and starts the next one, so every moment lands in a bucket. An `agent-stop` of an agent that had a run and has none open is a repeat stop, which #545 Q44 and Q45 make normal: it closes nothing, changes no bucket and marks nothing. (enrich)

The design marked a run unbounded only when the same agent started again, left the time after an orphan stop in no bucket, and read every repeat stop as a lost start, which cut owner wait for an ordinary event.

### Q24: The pinned prices are checked

**Answer:** A `prices` value whose `fetched` is not a `YYYY-MM-DD` date counts as no prices; a model key that is not a name is dropped; a price that is not a finite number of at least 0 is no price for that field. AC12 and AC17 test them, the canary included. As `scripts/factory-prices.mjs` already checks when it reads `prices.md`. (enrich)

### Q25: Step 7's failures, and the run's leftovers

**Answer:** Any exit code other than 0 is a failed run, with the printed line or the exit code shown once. An earlier `ledger.md` is removed by deleting it and `git add docs/factory`, since `git rm` is not allowed and a prompt would stop a job that merges itself. Each git call has a 30 s limit and counts as a failed git command past it. A run removes a `ledger.md.tmp-<pid>` a killed run left, so no later `git add docs/factory` commits it. The design names where a new ledger takes effect (the push before `gh pr merge`) and the order of the writes. AC18 and AC22 say so. (enrich)

### Q26: Criteria with one pass or fail

**Answer:** AC4 gives the job start (09:30), the ledger run (12:30) and the expected whole job, machine time and `unknown`. AC8 reads a line with any integer `v` of at least 1, as the log only adds fields, and treats an unreadable log as a missing one. AC12 marks `cost` partial only when a priced count is above 0, as the design does. AC13 counts `other` answers and answered entries with no answer paragraph. AC16 fails a branch with no commit. AC17 and AC18 force `git diff` to fail with a `git` on `PATH`, and AC18 gives each fault one outcome. (enrich)

### Q27: The trailer on every foreman commit, and jobs with no code

**Answer:** The trailer goes on every commit the foreman makes on the job branch, the freeze of step 3c included, so a freeze commit doesn't mark the stage minutes partial. In a job that changes no code, a builder commit of its artefact is pack-only and marks the stage minutes partial: that is listed under *Out of scope*, since the numbers stay a lower bound, and A7 now says "in a job that changes code". The design names `state.md` as the one source of the stage, and the order of `state.md`, the commit and the `stop`. (enrich)

### Q28: Words and the output line

**Answer:** `context.md`'s glossary gains Job log and Claim, and its Stage minutes, Gap and Machine time rows match the criteria; the spec calls `spec-review.md`'s items entries, not gaps. AC24 updates `GLOSSARY.md`'s **Owner wait** to Q9's "a message the owner typed". The script prints `ledger: wrote ledger.md for job <id>`, without the pack folder's name, which holds the issue title. A11 to A14 list the git version, a half-written last line, when `Stop` fires and the lock-held token lines. (enrich)

### Q18: What does machine time show when owner wait is partial?

**Answer:** (b) Machine time is the time the log places as machine time: the foreman's turns, subagent runs with a start and a stop, and gaps that end with a message the owner didn't type. Time the log can't place goes in a third number, `unknown`. Owner wait, machine time and `unknown` add up to the whole job, and both `partial` numbers are lower bounds. Recommendation taken. (user)

Q9 makes machine time the whole job minus owner wait. Q13 makes every `partial` number a lower bound. When the log has a gap that can't be bounded (a subagent run with no stop, a lost message line, a log that starts late), owner wait adds nothing for it and is a lower bound. Machine time then gets that time, so it is an upper bound, and its `partial` mark means the opposite of what Q13 says.

- (a) Keep Q9's rule: machine time is the whole job minus owner wait. When owner wait is `partial`, machine time is marked `partial` too, and the ledger says that for machine time this mark means "at most".
- (b) Machine time is the time the log shows as machine time: the foreman's turns, the subagent runs with a start and a stop, and the gaps that end with a message the owner didn't type. Time the log can't place goes in neither number but in a third one, `unknown`. Then owner wait, machine time and `unknown` add up to the whole job, and both `partial` numbers are lower bounds. With no gap in the log, `unknown` is 0 and the result is the same as (a).

Recommendation: (b). Every `partial` number keeps the one meaning Q13 gave it, and `unknown` shows how much of the job the log missed. The spec's criteria AC4, AC7, AC8 and AC9 follow (b) until this is answered.

### Q8: How does the script tell which stage a step commit belongs to?

**Answer:** (a) A `Factory-Stage: <stage>` git trailer on every step commit, the stage `state.md` says right after the step; the job was in that stage until the next step commit. Commits without it make the stage minutes `partial`. Recommendation taken. (user)

Step commits today have free subjects ("factory 545: spec review cycle 3, 11 fixed"), so a script can't read the stage from them.

- (a) A git trailer on every step commit, `Factory-Stage: <stage>`, the stage `state.md` says right after the step. The job was in that stage from that commit until the next one. The factory skill's *Commit and push* rule adds it.
- (b) A fixed subject, `factory <id> <stage>: <what happened>`.
- (c) No change to commits: take the stage times from the `stage` field of the job log's lines.

Recommendation: (a). The subject stays free for people, the trailer is easy to parse, and the times stay in git, which survives a lost or partial log. Commits without the trailer (this job's first ones, and every job before this merges) make the stage minutes `partial`.

### Q9: Which gaps are owner wait, and what is machine time?

**Answer:** (a) A gap (the foreman's turn ended, no subagent of the job running) is owner wait when it ends with a message the owner typed or with a claim; its reason is the `waiting` at the `stop` that started it, or `none` when that was `null`. Any other gap is machine time. Machine time is the whole job, intake to the ledger run, minus owner wait. Recommendation taken. (user)

#546 says owner wait counts only while the foreman's turn has ended and no subagent of the job runs. A gap like that ends with the next message, which is the owner's or not (a finished background command, a subagent's report), or with a claim from a new session.

- (a) A gap is owner wait when it ends with a message the owner typed or with a claim. Its reason is the `waiting` value at the `stop` that started it, or `none` when that was `null` (the owner left without being asked anything). A gap that ends with a message the owner didn't type is machine time, since the factory was waiting on its own work (the gate in the background). Machine time is then the whole job, from intake to the ledger run, minus owner wait.
- (b) Count only gaps whose `waiting` is set (questions, tests, approve, and so on). Gaps with `waiting: null` that end with the owner's message are a third number, "idle".
- (c) Machine time is only the time the foreman's turn or a subagent ran, and every other gap is either owner wait or idle.

Recommendation: (a). It needs no third bucket, every minute of the job lands in one of two numbers, and `none` shows the time the owner was away without being asked.

### Q10: Do the stage minutes include the owner wait in that stage?

**Answer:** (a) Each stage row shows its minutes from git and, beside them, the owner wait inside that stage from the log. Recommendation taken. (user)

- (a) Each stage row shows its minutes from git (owner wait included) and, beside them, the owner wait inside that stage from the log. Working minutes are the difference.
- (b) Stage minutes from git only, with owner wait as one separate total.

Recommendation: (a). A stage with 2 days of minutes is a slow stage or a weekend of waiting; the row should say which.

### Q11: What does `ledger.md` look like?

**Answer:** (a) YAML frontmatter with every number and `v: 1`, then tables made from the same numbers. A later version only adds keys. Recommendation taken. (user)

- (a) YAML frontmatter with every number and `v: 1`, then tables for people, made from the same numbers. A later version only adds keys.
- (b) Tables only, with the version in a first line.
- (c) A `ledger.json` beside a short `ledger.md`.

Recommendation: (a). One file, a parser reads the frontmatter, a person reads the tables, and the frontmatter is where the add-only rule applies.

### Q12: When does the ledger run, and what if it fails?

**Answer:** (a) Once, in step 7, after the gate of 7.1 passes and right before `gh pr merge`: commit `ledger.md` to the PR branch, push, merge. A job that goes back to build runs it again at the next merge and replaces the file. A script that exits 1 doesn't stop the merge; the foreman shows the owner its line once. Abandoned jobs get no ledger. Recommendation taken. (user)

- (a) Once, in step 7, after the gate of 7.1 passes and right before `gh pr merge`. The foreman commits `ledger.md` to the PR branch, pushes, then merges. When the job goes back to build from 7.1, the next merge runs it again and replaces the file. When the script exits 1, the foreman merges without a ledger and shows the owner the line it printed, as for a failed claim (#545 Q35). Abandoned jobs get no ledger.
- (b) As (a), and also once when the PR opens, so the owner sees the numbers so far while reviewing.
- (c) As (a), but a failed script stops the merge until it is fixed.

Recommendation: (a). One run, final at the merge, and the numbers never hold up a working change.

### Q13: What does a number with missing events show?

**Answer:** (a) The sum of what was recorded, marked `partial`: a lower bound, never a guess. A gap that can't be bounded adds nothing and marks the number `partial`. Recommendation taken. (user)

Gaps the script can see: no log at all, a log that starts after intake, a subagent start with no stop, commits with no trailer, a model with no price, `prices: none`.

- (a) The sum of what was recorded, marked `partial`. A lower bound, never a guess. A gap that can't be bounded (a subagent that started and never stopped, so the wait after it is unknown) adds nothing and marks the number `partial`.
- (b) No number at all, only `partial`.

Recommendation: (a). A lower bound still tells the owner something, and the mark says not to trust it as a total.

### Q14: Keep or delete the job log after the merge?

**Answer:** (a) Keep `factory/state/<id>/log.jsonl` after the merge. Recommendation taken. (user)

- (a) Keep `factory/state/<id>/log.jsonl`. It is local, small, holds no text, and lets a fixed script compute a ledger again.
- (b) Delete it once the ledger is committed.

Recommendation: (a). Nothing reads it after the merge, but nothing grows from keeping it, and the rest of `factory/state/<id>/` stays too.

### Q15: How is the size of the change counted?

**Answer:** (a) Files changed, lines added and lines removed in the PR's diff against `main`, without the job's own pack. Recommendation taken. (user)

- (a) Files changed, lines added and lines removed in the PR's diff against `main`, without the job's own pack.
- (b) The same, with the pack included.
- (c) The same as (a), split into code and docs.

Recommendation: (a). The pack's size says how much the factory wrote about the change, not how big the change is.

### Q16: Break tokens and cost down further than by stage?

**Answer:** (b) Total, per stage, per model and per subagent type. Recommendation taken. (user)

- (a) Total and per stage only, as the issue says.
- (b) Also per model and per subagent type.

Recommendation: (b). Prices differ by model, so the model split explains the cost, and the subagent split shows which agent cost most.

### Q17: How are questions counted?

**Answer:** (a) Questions in total, split by who answered (the owner or the spec review), plus open ones and superseded answers. Recommendation taken. (user)

- (a) Questions in total, split by who answered (the owner or the spec review), plus open ones and superseded answers.
- (b) One total and the superseded count.

Recommendation: (a). Questions the spec review settled itself and questions that waited on the owner tell different stories.

### Q1: The goal, in my words

**Answer:** After each factory job's PR opens, a script computes `ledger.md` in the job's pack, and the foreman commits it before the merge. The ledger holds numbers only: minutes per stage, spec review cycles, build rounds, blocking findings per round, questions and superseded answers, the size of the change, tokens and cost in total and per stage at the prices the job pinned at its start, owner wait by reason, and machine time. Stage times come from the job branch's step commits, by author date; waits and tokens from slice 1's job log; counts from the pack. Where events are missing, the number is marked `partial`, never guessed. The problem: slice 1 writes raw events, but nothing turns them into a job's numbers, so nobody can tell whether a change to the factory made jobs faster, cheaper or lighter on the owner. Not asked: a report across jobs, ledgers for past or abandoned jobs, any UI. (user)

### Q2: No text in the ledger

**Answer:** No prompt text, message text or tool content is stored or shown. The ledger holds numbers only. (from #546)

### Q3: Owner wait, by reason

**Answer:** Owner wait is any time the factory waits on the owner, whatever its length, broken down by reason: questions, test sign-off, PR approval. (from #546)

### Q4: Owner wait while a subagent runs

**Answer:** Owner wait counts only while the foreman's turn has ended and no subagent of the job is running. (from #546)

### Q5: A failed hook

**Answer:** A hook that fails exits 0 in silence, and the ledger marks its numbers `partial`. (from #546)

### Q6: Prices

**Answer:** Prices come from models.dev, fetched at most once a day. Each job keeps the prices of its start day. (from #546)

### Q7: Which jobs

**Answer:** Metrics start with the first job after slice 1 merges. Past jobs get no log or ledger. (from #546)
