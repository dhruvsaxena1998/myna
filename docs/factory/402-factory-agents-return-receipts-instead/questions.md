## Open

### Q7: Builder status when a charge's fix would change the spec
`factory-builder.md` tells the builder to stop and say so when fixing a charge would change the spec. Under receipts that is `needs: user decision (build.md Round <n>)`, but which `status`: `blocked` (it can't go on without the user, like a refused permission) or `fail`?

Recommendation: `blocked`, so `fail` keeps meaning "the gate didn't pass".

### Q8: Update format.md's questions.md writer
`format.md` lists `questions.md` as written by the foreman only. With enrich writing its own questions (Q3), should this job also change that row to "foreman, factory-spec, factory-enrich", or leave `format.md` to #408?

Recommendation: change the one row here, so the contract stays true now.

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
