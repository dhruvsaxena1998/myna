# Context

- [Issue #442](https://github.com/dhruvsaxena1998/myna/issues/442): the job. It asked for a rules file that works like `config.md` and `config.local.md`; Q2 drops the local file.
- [`questions.md`](questions.md): the authority. Q1 and Q2 place the file, Q3 makes the prosecutor, Q4 sets the severities, Q5 and Q12 say which lines are charged, Q6 the rule form, Q7 and Q9 who follows the rules, Q8 and Q15 the starter rules, Q10 the promote rule, Q11 and Q14 the retro, Q13 and Q16 a disputed reading, Q17 an unanswered rule proposal.
- [`research/starter-rules.md`](research/starter-rules.md): the drafted rules R1 to R11 and the evidence for each. R1 to R9 go in; R10 and R11 don't (Q15).
- [ADR 0004: Software factory](../../adr/0004-software-factory.md): the review is `/trial`; a judge agent rules at every tier in factory mode, and the job stops for the user only on spec changes and high-tier security or compatibility charges. This job adds a third stop, the disputed `must` rule.
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md): the trial's steps. Step 4 holds the briefs and the charge schema, step 6 the precedents, step 7 the blocking rule, *Factory mode* the record and ruling rules this job extends.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the tier rows and the *Roster*, where the standards prosecutor is added. No row matches this job's diff.
- [`.claude/skills/trial/judge.md`](../../../.claude/skills/trial/judge.md): the rulings and when to escalate.
- [`.claude/skills/trial/precedents.md`](../../../.claude/skills/trial/precedents.md): the model for a rule's form (Q6) and for the promote rule (Q10). Precedents keep bugs and races; rules take style and idiom (Q14).
- [`.claude/skills/trial/prosecutors/architecture.md`](../../../.claude/skills/trial/prosecutors/architecture.md) and [`ui.md`](../../../.claude/skills/trial/prosecutors/ui.md): the shape a prosecutor file takes. `architecture.md` charges style that no rule covers as `quality`; `ui.md` already charges hard-coded colours, which is why R10 is dropped.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the job-file contract. Only added to: *`trial-<n>.md`* gains `## Retro`, and the `state.md` `reviews` example gains `standards`.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): step 5 (review stops) and step 7 (merge, where the rule proposals are asked about). *Status of one job* already pushes the pack of a `done` job straight to `main`.
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): *Read first*, where `CODE_STANDARDS.md` is added (Q7).
- [`AGENTS.md`](../../../AGENTS.md): *Writing* (the list of text for people, Q9), *Worktrees* (work with no ticket goes straight to `main`, which is how a kept rule lands), *Review*. *Compatibility* doesn't apply: the job stores no app data.
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): `CHIPS`, the only place in the dashboard that names prosecutors. [`pack.mjs`](../../../factory/dashboard/pack.mjs) `trialStatus` reads only a trial's frontmatter and charge-id headings, never a class.
- [`.claude/skills/writing-for-humans/SKILL.md`](../../../.claude/skills/writing-for-humans/SKILL.md) and [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): `CODE_STANDARDS.md` is text for people (Q9); the skill, prosecutor and agent edits are read by agents.
- `GLOSSARY.md`: has no factory or trial terms. The words below come from the trial and factory skills.

## Wiki pages

- `docs/wiki/factory/trial.md`: the standards prosecutor, `CODE_STANDARDS.md`, `must` versus `should` blocking, the escalation of an unclear `must` rule, the retro and factory step 7.7
- `docs/wiki/factory/stages.md`: the rule proposals asked about after the merge (step 7.7)

## Glossary

| Word | Meaning |
|---|---|
| Rule | One entry of `CODE_STANDARDS.md`: `### R<n>: <rule>` with a severity, paths and an optional why. Says how code is written in this repo. |
| Rules file | `CODE_STANDARDS.md` at the repo root. One file for the whole repo, with no local override. |
| Severity | `must` or `should`. A guilty charge against a `must` rule blocks the merge; one against a `should` rule never blocks. |
| Paths | The globs a rule applies to. A rule is checked only against a diff that changes a file its paths match. |
| Retired | A rule that left `## Rules`, usually because a tool now enforces it. Its id stays under `## Retired` and is never used again. |
| Promote | Hand a rule (or a precedent) to a formatter, linter or test, then take it out of the file. |
| Trial | The review run by `/trial`: witnesses testify, prosecutors file charges, a judge rules. |
| Prosecutor | An agent in a trial that looks for one kind of problem and files charges. |
| Standards prosecutor | The new prosecutor that checks a diff against the rules in its brief. It reads and runs nothing. |
| Panel | The prosecutors a trial runs, set by tier in `risk.md`, *Roster*. |
| Charge | A prosecutor's claim, in the schema of the trial skill's step 4. |
| Class | A charge's kind: `correctness`, `compatibility`, `security`, `quality`, `architecture-debt`, and now `standards`. The class decides whether a guilty charge blocks. |
| Blocking | A charge the job must fix before it merges. Listed in the trial record's `blocking`. |
| Added or changed line | A line the diff adds, or a line it changes. The only lines the standards prosecutor charges. |
| Escalate | The judge sends a charge to the user instead of ruling on it. |
| Precedent | Case law in `precedents.md`: a bug or race pattern that earlier trials found. |
| Retro | The trial's last step and the record's last section, `## Retro`: rule proposals drawn from the trial's charges. |
| Rule proposal | A draft rule in `## Retro`, with the charge it came from and a `decision` of `pending`, `kept` or `dropped`. |
| Trial record | `trial-<n>.md` in a factory pack, or `.scratch/trials/…` for a trial run by hand. |
| Foreman | The session that runs a factory job and talks to the user. |
| Merge report | What the foreman tells the user at the end of step 7, after the merge. |
| Ad-hoc docs commit | A commit with no ticket, pushed straight to `main` (`AGENTS.md`, *Worktrees*). |
| Review chip | The small label per prosecutor on a job in review on the dashboard, read from `state.md` `reviews`. |
