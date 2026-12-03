# How the factory runs a job

This diagram shows the path of one `/factory` job, from request to merged PR. The rules are in `.claude/skills/factory/SKILL.md`. The reasons are in `docs/adr/0004-software-factory.md`. If this diagram and the skill do not agree, the skill is correct.

```mermaid
flowchart TD
  start(["/factory request or issue"]) --> intake

  intake["1 Intake<br/>issue, worktree, state.md<br/>router picks spec models"] --> spec
  spec["2 Spec<br/>foreman interviews the user<br/>factory-spec writes spec.md, context.md"] --> enrich
  spec -. "research or prototype" .-> spec
  enrich["3 Enrich<br/>factory-enrich checks the pack"]

  enrich -- "user decision" --> wq{{"waiting: questions"}} --> enrich
  enrich -- "split approved" --> split(["child issues, this job abandoned"])
  enrich -- "pass, router picks build models" --> risk{"high risk?"}
  risk -- yes --> whr{{"waiting: high-risk-start"}} --> build
  risk -- no --> build

  build["4 Build<br/>factory-builder, test-first<br/>local gate"]
  build -- "gate fails" --> build
  build -- "fix changes the spec" --> wsc{{"waiting: spec-change"}}
  build -- pass --> review

  review["5 Review<br/>/trial: Evidence, prosecutors, judge"]
  review -- "manual checks" --> wv{{"waiting: verify"}} --> review
  review -- "spec-change charge" --> wsc
  wsc -- "user rules" --> build
  review -- "blocking charges" --> build
  review -- "after 3 rounds" --> wre{{"waiting: rounds-exhausted"}}
  review -- clean --> pr

  pr["6 PR<br/>rebase, gate, PR body, gh pr create"]
  pr -- "rebase touched reviewed files" --> review
  pr -- "low risk" --> merge
  pr -- "medium or high" --> wa{{"waiting: approve"}} -- "/factory approve" --> merge

  merge["7 Merge<br/>gate, squash merge<br/>gate on main, remove worktree"] --> done(["done, next job suggested"])

  classDef wait fill:#fff3cd,stroke:#b58900,color:#000
  class wq,whr,wsc,wv,wre,wa wait
```

The yellow boxes are the `waiting` values in `state.md`. At each yellow box, the job stops until the user acts. The dashboard shows these jobs under **Needs you**. One `waiting` value is not in the diagram: `permission`. It can occur at any step, when an app needs a permission that the user must give.

## What occurs at every step

- The foreman updates `factory/state/<id>/state.md` in the main checkout. This file is local and is not committed.
- The foreman adds a line to the pack's `events.md`, then commits and pushes the pack (`docs/factory/<id>-<slug>/`) on the job branch.
- The foreman writes `handoff.md` at each change of stage, so that a new session can continue the job.
- Each subagent writes its output to the pack and gives back only a short receipt.

## Who does what

| Role | Runs in | Does |
|---|---|---|
| Foreman | The user's session | Talks to the user, starts each subagent and `/trial`, keeps the files correct |
| `factory-router` | Subagent (haiku) | Picks the model for each stage |
| `factory-spec` | Subagent | Writes `spec.md` and `context.md` from the interview |
| `factory-enrich` | Subagent | Checks the pack and fixes it, or asks the user |
| `factory-builder` | Subagent, in the job's worktree | Writes the code and runs the gate |
| `/trial` | Agents that the foreman starts | Proves each acceptance criterion and files charges; a judge rules |
| Dashboard | `pnpm factory:dash`, `localhost:4317` | Reads the job files and shows the board; it does not change a job |
