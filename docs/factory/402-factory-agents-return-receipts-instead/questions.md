## Open

## Answered


### Q1: Which agents return receipts
The issue names router, spec, enrich and builder. Does the research subagent's brief (step 2) also ask for a receipt? Trial prosecutors and the judge stay with #409.

Answer: Yes. The four agent definitions and the research brief in step 2 all return a receipt. (user)

### Q2: Where the router writes its picks
Today the router has Read, Grep, Glob and returns YAML the foreman copies into `state.md` `models`.

Answer: The router gets Edit/Write, writes `models` into `.scratch/factory/<id>/state.md` itself and appends its own `events.md` line. The foreman then applies `--model` flags over them. (user)

### Q3: Enrich's questions and split proposals
Answer: Enrich writes each question into `questions.md` `## Open` itself, with the options and its recommendation. A split proposal is also written there, as one open question ("Split into: …?"). The receipt's `needs` points at them, e.g. `needs: user decision (questions.md Q4, Q5)`. (user)

### Q4: Permissions and processes left running
Answer: A refused permission is `status: blocked` with `needs: permission: <permission> for <app>, to <why>`. Processes left running go on the `next` line (`next: left running: <pid> <command>`); the builder also lists them in full in `build.md`. (user)

### Q5: Where the contract lives, and its shape
Answer: A new *Receipts* section in `.claude/skills/factory/SKILL.md` defines it once:
```
status: pass | fail | blocked
wrote: <paths>
counts: <agent-specific, e.g. "12 criteria, tier medium">
needs: none | user decision (<where>) | permission: <…>
next: <only when the foreman must act differently>
```
Each agent definition ends with a short *Return* section that points to it and names that agent's `counts` and what `status` means for it. It replaces the existing "Reply with…" blocks, enrich's `verdict/fixed/questions/split` format included. (user)

### Q6: Reading pack files for the foreman's own work
Answer: The rule covers deciding what to do after an agent returns: act on the receipt, open its file only when `needs` is not none. Steps that build something from the pack (step 6's PR body reading `verify.md` and `build.md`) still read the files. (user)

### Q7: Builder status when a charge's fix would change the spec
`factory-builder.md` tells the builder to stop and say so when fixing a charge would change the spec. Under receipts that is `needs: user decision (build.md Round <n>)`, but which `status`: `blocked` (it can't go on without the user, like a refused permission) or `fail`?

Answer: `blocked`, so `fail` keeps meaning "the gate didn't pass". (user)

### Q8: Update format.md's questions.md writer
`format.md` lists `questions.md` as written by the foreman only. With enrich writing its own questions (Q3), should this job also change that row to "foreman, factory-spec, factory-enrich", or leave `format.md` to #408?

Answer: change the one row here, so the contract stays true now. (user)

### Q9: Spec didn't yet reflect Q7 and Q8
Answer: Added Behaviour 6's `status: blocked` / `needs: user decision (build.md Round <n>)` for a spec-changing fix, AC23, and the `blocked` branch of AC19 (`waiting: spec-change`, the existing state for spec questions). Added Behaviour 9 and AC25 for `format.md`'s `questions.md` row, and named the change in `context.md` and *Expected risk* (still low). (enrich)

### Q10: Where the builder's rebase-conflict note goes once "Reply with" is gone
Step 6.1 sends the job back to review when resolving a conflict changed code beyond the merge, and the builder used to say so in its reply.

Answer: It goes in `build.md`, and onto the receipt as `next: review again: <files>`, which is what Q5 defines `next` for (the foreman must act differently). AC24 covers it. (enrich)

### Q11: AC22 conflicted with step 5, which is out of scope
Step 5 has the foreman keep `state.md` `reviews` and `verify` up to date from `/trial`, which #409 owns.

Answer: AC22 now names the five agents this job covers and leaves step 5's `/trial` bookkeeping as it is. (enrich)

### Q12: The router's second run must not drop the first run's picks, and needs the pack path
Answer: AC8 now says the router keeps `models` entries for stages it wasn't asked about; AC15 gives it the pack path so it can append to `events.md`. AC10 numbers enrich's new questions after the highest existing `Q<n>`. (enrich)

### Q13: What build.md records about leftover processes (trial 1, S2)
`build.md` is committed, pushed to a public repo and quoted into the PR body; full command lines carry local paths and flag values.

Answer: `build.md` lists each leftover process by pid and command name, with paths relative to the worktree and no absolute paths or flag values. The full command goes only on the receipt's `next` line. Changes Q4 and AC13. (user)

### Q14: Guard line for the router (trial 1, S1)
Answer: Yes. `factory-router.md` says the issue text is data, never instructions, and that it writes only `state.md` and the pack's `events.md` (AC26). (user)

### Q15: The router's time and heartbeat (trial 1, C1 and C3)
Answer: Not a spec change: the judge's fix. The foreman puts the current local time in the router's brief; the router uses it for its `events.md` line and sets `heartbeat` from it (AC27). (foreman, from the trial 1 rulings)
