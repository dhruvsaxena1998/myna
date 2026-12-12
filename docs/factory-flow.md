# How the factory runs a job

This diagram shows the path of one `/factory` job, from request to merged PR. The rules are in `.claude/skills/factory/SKILL.md`. The reasons are in `docs/adr/0004-software-factory.md`. If this diagram and the skill do not agree, the skill is correct.

```mermaid
flowchart TD
  start(["/factory request or issue"]) --> intake

  intake["1 Intake<br/>issue, worktree, state.md<br/>models from config.md"] --> spec
  spec["2 Spec<br/>restate the goal, user corrects it (Q1)<br/>interview + coverage list + assumptions<br/>factory-spec writes the pack"] --> enrich
  spec -. "research or prototype" .-> spec
  enrich["3 Spec review (enrich)<br/>factory-enrich, one cycle per run<br/>restate goal, checks, try to break it"]

  enrich -- "gap fixed, nothing to ask" --> enrich
  enrich -- "questions" --> wq{{"waiting: questions"}} --> enrich
  enrich -- "split approved" --> split(["child issues, this job abandoned"])
  enrich -- "a cycle with no gap" --> proof

  proof["3b Proof<br/>factory-prover probes each assumption<br/>proof.md"]
  proof -- "wrong or unproven" --> wq
  proof -- "all hold" --> tests

  tests["3c Tests first<br/>factory-test-writer: one red test per criterion<br/>tests.md"]
  tests -- "criterion can't be tested" --> wq
  tests -- "medium or high" --> wt{{"waiting: tests<br/>(sign-off; high also confirms the start)"}} --> freeze
  tests -- "low: fresh agent checks the table" --> freeze
  freeze["freeze: tests.md frozen: sha"] --> build

  build["4 Build<br/>factory-builder makes the frozen tests pass<br/>local gate"]
  build -- "gate fails" --> build
  build -- "frozen test wrong, or fix changes the spec" --> wsc{{"waiting: spec-change"}}
  build -- pass --> review

  review["5 Review<br/>frozen-test check<br/>spec, standards, correctness reviewers"]
  review -- "manual checks" --> wv{{"waiting: verify"}} --> review
  review -- "spec-change finding" --> wsc
  wsc -- "user rules" --> build
  review -- "blocking, round 1" --> build
  review -- "blocking, round 2" --> wre{{"waiting: rounds-exhausted"}}
  review -- clean --> pr

  pr["6 PR<br/>rebase, gate, PR body, gh pr create"]
  pr -- "rebase touched reviewed files" --> review
  pr -- "low risk" --> merge
  pr -- "medium or high" --> wa{{"waiting: approve"}} -- "/factory approve" --> merge

  merge["7 Merge<br/>gate, squash merge<br/>gate on main, remove worktree"] --> done(["done, next job suggested"])

  classDef wait fill:#fff3cd,stroke:#b58900,color:#000
  class wq,wt,wsc,wv,wre,wa wait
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
| Foreman | The user's session | Talks to the user, starts each subagent and the reviewers, keeps the files correct |
| `factory-spec` | Subagent | Writes `spec.md`, `design.md` and `context.md` from the interview |
| `factory-enrich` | Subagent | The spec review: finds gaps, fixes what the answers settle, asks the rest |
| `factory-prover` | Subagent, in the job's worktree | Runs a throwaway probe for each assumption, writes `proof.md` |
| `factory-test-writer` | Subagent, in the job's worktree | Writes a failing test per criterion, writes `tests.md` |
| `factory-builder` | Subagent, in the job's worktree | Makes the frozen tests pass and runs the gate |
| Reviewers | Three agents that the foreman starts | Spec, standards and correctness findings on the changed lines |
| Dashboard | `pnpm factory:dash`, `localhost:4317` | Reads the job files and shows the board; it does not change a job |
