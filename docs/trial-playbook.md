# Trial: a portable playbook for adversarial code review

Draft, 2026-12-01. The skill that runs it lives in `.claude/skills/trial/`. This document is the project-independent version: what to copy, and what a new project has to supply.

## The idea

A code review is a trial: the code is the evidence, the agents that explain it are witnesses, the agents that attack it are prosecutors, and a judge rules on each charge. A convincing explanation is testimony, not proof. Only evidence counts: a test or command a prosecutor ran itself, a test seen failing without the change, or the running software.

The playbook is built against one failure mode: the agent that wrote a change reviews it and waves through its own mistakes. So the author may testify but never judges, the reviewers never see the author's reasoning chain, and nothing is accepted on argument alone.

| Role | Who | Sees | Never does |
| --- | --- | --- | --- |
| Coordinator | The session that runs the trial | Everything; keeps the record | Drops, merges or softens a charge |
| Author witness | The session that wrote the change, if still alive | Its own reasoning | Judges, or edits its testimony after the fresh witness speaks |
| Fresh witness | A new agent | The diff and the ticket only | Runs anything; guesses presented as fact |
| Prosecutors | One new agent per charge area | Diff, both testimonies, leads, their brief, matching precedents | Fixes code (a fixer defends its fix) |
| Evidence | The one prosecutor that executes | Every experiment request | Works in the author's checkout |
| Judge | The human at high risk, else a new agent | Charge blocks and rebuttals only | Files new charges; sees the prosecutors' reasoning |

Every role except the coordinator and the author is a fresh agent, never a fork of the author's session: a fork inherits the author's story, and with it the author's blind spots.

## The procedure

Eight steps, each ending on a condition the coordinator can check. Everything said is appended to one trial record, kept out of version control.

```mermaid
flowchart LR
  T[1 Tier] --> W[2 Testimony] --> L[3 Leads] --> C[4 Charges<br/>readers, then Evidence]
  C --> R[5 Rebuttal] --> U[6 Ruling] --> V[7 Verdict] --> B{Blocking?}
  B -- no --> X[Close the trial]
  B -- yes --> F[8 Fix, then retrial] -- at most twice --> C
```

1. **Tier.** Match the changed lines (not file names) against the project's risk table. The highest row matched sets the tier; the record lists every row and the line that matched it. Only the judge can lower it.
    - Done when: the record shows the tier and the rows behind it.
2. **Testimony.** The author witness answers the oath first and its answers are frozen. Then a fresh witness answers the same oath from the code alone. With no author, the record says so.
    - Done when: both testimonies (or "no author testimony") are in the record.
3. **Leads.** Compare the two testimonies question by question. Every disagreement is a lead: the code doesn't say what the author meant, or the author is rationalizing. Both witnesses' "not tested" answers are leads too.
    - Done when: every oath question is marked "agree" or with its lead.
4. **Charges.** Phase one: the reading prosecutors run in parallel and file charges, each with an optional experiment request. Phase two: Evidence runs every request plus its own checks, in its own isolated workspace.
    - Done when: every lead is a charge or "no charge" with a reason, and every experiment has a result or a reason it couldn't run.
5. **Rebuttal.** The author (or, with none, the fresh witness) answers each charge with evidence only. Argument alone counts as no rebuttal.
    - Done when: every charge has a rebuttal, a concession, or "no rebuttal".
6. **Ruling.** Each charge is guilty, unproven or acquitted. At high risk the human rules; otherwise a judge agent that sees only charge blocks and rebuttals. Out-of-scope architecture debt is filed as issues; recurring patterns are proposed as precedents.
    - Done when: every charge has a ruling, debt is filed, precedents are updated or proposed.
7. **Verdict.** Blocking: guilty correctness, compatibility or security charges, and at high risk any unproven charge. Quality charges and architecture debt never block.
    - Done when: the human has the tier, the blocking charges, the manual checks, the issues filed and the record's path.
8. **Retrial.** The author fixes the blocking charges; prosecutors never fix. Steps 4 to 7 rerun on those charges and the new diff only. After two retrials, anything still open goes to the human.
    - Done when: nothing blocks, or the human has ruled on what's left.

Closing: remove the Evidence workspace and list every process still running.

## Porting it to another project

The procedure, the roles, the oath, the charge schema and the judge's rules port unchanged. What changes is the law the court enforces and the tools Evidence uses; a new project supplies five things, and the playbook is only as sharp as they are.

| What the project supplies | Why the trial needs it | Myna's answer |
| --- | --- | --- |
| A risk table: patterns in changed lines mapped to high, medium, low | Sets depth and the roster; keyed on what lines touch, not file names | Migrations and stored settings, locks and threads, the agent sandbox, deleting user files, signing and updates (`.claude/skills/trial/risk.md`) |
| The compatibility law: what must survive across versions | The compatibility prosecutor charges under it | `AGENTS.md`: migrations only add, serde defaults, names a build looks up |
| Domain docs: glossary, ADRs, design rules | The architecture prosecutor charges drift from them | `GLOSSARY.md`, `docs/adr/`, `DESIGN.md` |
| Evidence commands: tests, type check, lint, how to run the app, what can't be automated | Evidence reruns proofs, mutates code, drives the app | `cargo test`, clippy, `pnpm check`, Playwright with a faked backend, a dev build run in the background, with its log and a screenshot |
| An isolated workspace and a time limit per run | Evidence must never touch the author's checkout; a hung test is a finding | worktrunk worktrees; background runs with a deadline |

Two project facts change the roster, so find them before the first trial:

- **Where the tests lie.** If UI tests fake the backend (Myna's do), passing UI tests prove nothing about the backend. Evidence must check each fake against the real interface, and backend claims need the real app or a manual checklist.
- **What only a human can check.** Hardware, OS permissions, payment providers, production data. Those charges stay unproven until the human signs off, so list them up front.

The security prosecutor's brief is the most project-specific: write it against the project's own trust boundaries (Myna's is the agent sandbox ADR). If the project has no stated boundaries, writing them down is the first finding.

## Templates to copy

These port word for word. Myna's live copies: `.claude/skills/trial/` (`SKILL.md`, `oath.md`, `judge.md`, `risk.md`, `prosecutors/`, `precedents.md`).

**The oath.** Both witnesses answer all seven, concretely (files, functions, commands); "don't know" beats a guess.

1. Architecture: which components changed, and how data flows through them before and after.
2. Why this approach: which alternatives existed, and why not them.
3. Assumptions: which could be wrong, and what breaks if they are.
4. Races and failure: interleavings; a crash or quit partway; an older build reading the data.
5. Proof: exact commands, tests or app steps, with expected output.
6. Blast radius: what else calls, reads or depends on the changed code.
7. Not tested: what's left unverified, and why.

**The charge.** The only thing the judge ever sees from a prosecutor:

```markdown
### C<n>: <one-line claim>
- prosecutor: correctness | compatibility | evidence | architecture | security
- class: correctness | compatibility | security | quality | architecture-debt
- where: file:line
- evidence: repro, test or command output, or "none yet"
- experiment: what Evidence should run to prove or disprove it, or "none"
- precedent: P<n>, if one applies
```

**The judge's rules.** Guilty needs reproducible evidence: a failing test, command output, or a concrete input leading to a wrong output along a cited code path, checked by reading the cited lines. Unproven means plausible but unsettled, and comes back with the experiment that would settle it. Acquitted means the rebuttal disproves it with evidence. The judge files no new charges and escalates conflicting evidence to the human.

**A prosecutor's brief.** One page: its job in one line ("find where this change does the wrong thing"), the law it charges under (a pointer, never a copy), a hunt list of 4 to 6 concrete patterns, and the instruction that every lead in its area ends as a charge or "no charge" with a reason. Myna's roster: correctness and races, compatibility, security, architecture and quality, Evidence.

**The record.** One markdown file per trial, sections 1 to 8 matching the steps, kept out of version control. A short summary goes to the human in chat; the record holds everything.

## Precedents: getting better with every trial

Precedents are case law: patterns earlier trials found, which every later trial charges first. They are how the codebase improves over time instead of each review starting from zero. Left alone, such a file grows with every PR until no one reads it, so five rules keep it small:

- **Capped at 25 active entries**, each three lines: the pattern, how to detect it, the paths it applies to, a hit count and the last-hit date. Past the cap, a new one comes in only by retiring or merging an old one.
- **Loaded by path.** A prosecutor gets only the precedents whose paths match the diff, so context cost stays flat however long the project runs.
- **Approved by the human.** A trial only proposes; nothing becomes case law without the judge's sign-off.
- **Promoted out.** Once a precedent can be a test, a lint or a written project rule, it becomes one and leaves the file. The file holds only what nothing enforces yet.
- **Archived when quiet.** No match in the last 20 trials moves it to an archive file that isn't loaded.

Architecture debt follows the same idea: a problem the change exposes but didn't cause is filed as an issue, never fixed inside the trial and never blocking. Each trial leaves the issue tracker a little more honest about the codebase.

The first trial proposed two precedents: a write that follows an unlocked wait must check that the state it read is unchanged; a non-main thread holding a lock must not call UI-framework APIs that hop to the main thread.

## Scale and cost

A high-risk trial runs at most 7 agents; the first one cost about 690k subagent tokens and 30 minutes of wall time, more than half of it spent by Evidence on a cold build.

| Tier | Prosecutors | Judge | Agents |
| --- | --- | --- | --- |
| Low | architecture, Evidence | agent | 4 with the fresh witness |
| Medium | correctness, architecture, Evidence | agent | 5 |
| High | correctness, compatibility, architecture, Evidence, + security when trust boundaries are touched | human | up to 7 |

Where the first trial (high tier, 1,100-line release) spent it:

| Agent | Tokens | Wall time | Output |
| --- | --- | --- | --- |
| Evidence | 110k | 18.5 min | 3 new charges, 7 experiments proven, 1 not runnable |
| Correctness | 113k | 4.1 min | 5 charges |
| Architecture | 104k | 3.0 min | 8 charges |
| Fresh witness (testimony + rebuttal) | 126k | 2.6 min | 14 leads, then 15 concessions |
| Compatibility | 54k | 1.1 min | 2 charges |
| Security | 67k | 1.0 min | 0 charges |

The reading prosecutors run in parallel, so phase one costs about as long as the slowest of them. Evidence runs alone after them and dominates the wall time.

Levers if the cost is too high on another project:

- **Keep Evidence's build warm.** A persistent workspace with a built target cuts most of its 18 minutes.
- **Lighter Evidence at medium tier:** the witness's proofs and the requested experiments only, no mutation sweep.
- **Don't trial releases.** A per-PR trial is smaller, testimony is sharper, and the author session is still alive to testify.

## Case study: the first trial

The first trial put a shipped release on the stand and found 7 distinct defects that the release's own 447 passing tests had missed, 5 of them proven by tests written during the trial. Target: Myna v0.0.2-beta.25 to beta.26, 7 commits, 31 files, +1,111/−161, tried on 2026-12-01 ([issue #256](https://github.com/dhruvsaxena1998/myna/issues/256)).

| Defect | Charges | How it was settled | Ruling (recommended) |
| --- | --- | --- | --- |
| A changed path-ownership check moves a user's old notes, edited ones too, and deletes their folder | C2, C7, C13 | Unit test: the old folder gone, the edited file moved | Guilty |
| Downgrading to the previous release duplicates filed notes | C1 | The previous release's own logic, copied verbatim, run against new data | Guilty |
| A late background answer overwrites the user's dismissal | C6, C11 | Unit test: hint back after dismiss | Guilty |
| Lock held while waiting on the main thread: possible deadlock | C12 | Lock order confirmed in code and framework source; not reproduced | Unproven, manual check |
| New behaviour no test catches | C16, C17 | Removed the code, tests stayed green | Unproven (blocks at high tier) |
| Folder moves on a thread nothing retries; `.DS_Store` blocks cleanup | C14, C15 | Unit tests | Guilty, not blocking |
| Design drift: hidden side effect in a port, logic duplicated across Rust and Svelte, stale docs and README, a new lint warning | C3–C5, C8–C10, C18 | Code, test-fake inspection, clippy | Guilty, not blocking |

What the run showed about the playbook itself:

- **Independent prosecutors converge on real bugs.** Three found the path-ownership defect without seeing each other's work; that agreement is a strong signal and should be shown to the judge as one finding.
- **Prosecutors disagree, usefully.** Correctness rebutted two architecture charges (what "copy last dictation" copies; the summary's wait), and Evidence's experiment sided with correctness on one. The judge needs those disagreements surfaced, not buried.
- **The witness was wrong twice, and the court caught it.** Its claims that the model picker starts a CLI and that a timed sweep leaves the menu stale were both disproved. Testimony really is only testimony.
- **Mutation (the Bite check) finds what reading can't.** Two behaviours had tests that never fail; only removing the code showed it.
- **No author, no contradictions.** With the authoring sessions gone, every lead came from the witness's own doubts. Trials work best per PR, while the author is still around.

## Open questions

Seven decisions stand between this draft and a stable playbook; the first two change every trial.

- [ ] Add a step that groups duplicate charges into one finding before the judge, keeping each prosecutor's charge number visible?
- [ ] Should a pure test gap (the Bite check) block at high tier, or be its own non-blocking class?
- [ ] With no author witness: ask the human the "why" questions, or treat commit messages and tickets as the author's testimony?
- [ ] One charge numbering across prosecutors, assigned by the coordinator at filing time?
- [ ] Does testimony go into the record word for word, or may the coordinator condense it?
- [ ] A lighter Evidence pass at medium tier, and a kept-warm build workspace?
- [ ] Should the playbook live as a standalone repo or template, so a new project copies the fixed parts and fills in the five project-specific ones?
