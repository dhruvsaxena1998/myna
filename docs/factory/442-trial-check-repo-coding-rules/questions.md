## Open

## Answered

### Q1: Where does the rules file live?

**Answer:** `CODE_STANDARDS.md` at the repo root, next to `AGENTS.md` and `CLAUDE.md`. It is committed. (user)

The foreman proposed `.claude/trial/rules.md`, outside the trial skill because the rules belong to this repo and the skill holds only the procedure. The user chose a root file, so that people see it beside the other repo-wide documents.

### Q2: Is there a local `CODE_STANDARDS.local.md`?

**Answer:** No. There is one file for the whole repo and no local override. (user)

With a local file, a change could fail a trial on one machine and pass it on another.

### Q3: Who checks the rules?

**Answer:** A new prosecutor in the trial that checks only these rules. (user)

The other option was to add the rules to the architecture prosecutor's brief. The foreman recommended a new prosecutor: one narrow job per prosecutor finds more, and the architecture prosecutor already has a long hunt list. The foreman also recommended that the prosecutor sits on the panel at every tier, but only when the file has at least one rule, and that it reads but does not run anything. The user accepted these points.

### Q4: Does a broken rule block the merge?

**Answer:** It depends on the rule. Each rule has a severity, `must` or `should`. A guilty charge against a `must` rule blocks. A guilty charge against a `should` rule is recorded, fixed if cheap, and never blocks. A new charge class, `standards`, carries these charges. (user)

The user said coding standards keep the code quality up, so a broken rule can block when nobody fixes it.

### Q5: Which lines are charged?

**Answer:** Only the lines that the diff adds or changes. Old violations in a touched file are not charged. (user)

### Q6: What is the form of a rule?

**Answer:** The same form as a precedent: `### R<n>: <rule>`, then `- severity: must | should`, `- paths: <globs>` and an optional `- why:` line. A rule id is never used again, so old trial records still point to the right rule. (user)

`paths` stops a Rust rule from being checked against a Svelte diff.

### Q7: Does the builder follow the rules too?

**Answer:** Yes. `factory-builder` reads `CODE_STANDARDS.md` when it starts, so that its code follows the rules from the first round. (user)

### Q8: What does `CODE_STANDARDS.md` hold on day one?

**Answer:** A starter set of rules, drafted from patterns the codebase already follows, which the user approves. (user)

The other option was the format and one example, with no real rules.

### Q9: Does `AGENTS.md` point to the file?

**Answer:** Yes. `AGENTS.md` gets one line saying that code follows `CODE_STANDARDS.md`, so every agent and session that writes code follows it, not only the factory builder. `CODE_STANDARDS.md` also joins the list of text for people under *Writing* in `AGENTS.md`. (user)

### Q10: What happens to a rule that a tool can enforce?

**Answer:** The same promote rule as precedents. When a formatter, linter or test can enforce a rule, that tool takes it over and the rule is deleted from the file. The file has no cap on the number of rules. (user)

The file holds only what a person or an agent must judge. There is no cap because the file is the team's law, not case law.

### Q11: Can a trial propose new rules?

**Answer:** Yes. A trial can propose a new rule, and the user decides to keep it or drop it. The proposals come at the end, as a retro. (user)

The foreman recommended that only the user writes rules, because precedents already catch recurring patterns. The user wants the trial to propose rules too. How the retro works is in Q14.

### Q12: A rule against the style of the code around it

**Answer:** The rule wins. New and changed lines follow the rule, even when the rest of the file does not. (user)

Mixed style in a file is the cost of moving toward the rule. Q5 leaves the old lines alone.

### Q13: Who settles a disputed reading of a rule?

**Answer:** When the judge cannot tell what a `must` rule means for a charge, it escalates the charge to the user. The user decides, and the rule's text is made clearer in the same job, so that the next trial reads it the same way. (user)

### Q14: How does the rule retro work?

**Answer:** As the foreman proposed. (user)

- **What can be proposed:** a guilty `quality` charge about style or idiom. Patterns that are bugs or races stay precedents. A rule says how code is written here; a precedent says what broke here before.
- **When:** at the end of the trial, after the verdict, in a `## Retro` section of the record. Each proposal has a draft rule (id, severity, paths, why) and the charge it came from.
- **Blocking:** a proposal never blocks a merge. In a factory job the foreman asks the user about the proposals after the merge report, because a low tier job merges itself.
- **Keep:** the foreman adds the rule to `CODE_STANDARDS.md` and pushes it straight to `main` as an ad-hoc docs commit. The record says `kept` or `dropped` for each proposal.

### Q15: Which starter rules go into `CODE_STANDARDS.md`?

**Answer:** R1 to R9 from `research/starter-rules.md`, as drafted. R5 is narrowed: the prosecutor charges only a new `.unwrap()` on input that can fail. R10 and R11 are dropped. (user)

R10 (design tokens instead of literal hex colours) is dropped because the ui prosecutor already charges a colour hard-coded instead of a token (`.claude/skills/trial/prosecutors/ui.md`, *Themes*). R11 (quotes and semicolons) is dropped because its evidence is weak and, under Q10, a formatter should own it. A formatter is a separate job. The user's own example was "no semicolons", while the code uses semicolons, so that choice stays open for the formatter job.

### Q16: How does a factory job stop for a disputed `must` rule?

**Answer:** (a) Reuse `spec-change`. The foreman shows the charge to the user, the decision goes to `questions.md`, and the builder fixes the code or makes the rule's text clearer in its next round. (user)

Q13 says that when the judge can't tell what a `must` rule means for a charge, the user decides and the rule's text is made clearer in the same job. In factory mode the job has to stop for that, and `state.md` `waiting` has a fixed list of values. None of the answers say which one, or who then edits the rule's text.

- **(a) Reuse `spec-change`.** The foreman shows the charge and asks the user to rule, as it does for a charge with `spec-change: yes`. The decision goes to `questions.md`, and the builder gets it in the next round, as it gets spec-change rulings today: it fixes the code if the user ruled guilty, and makes the rule's text clearer either way. No new `waiting` value, so `format.md`, the push notification's need lines and the dashboard stay as they are. The cost: the need line reads "A fix would change the spec, rule on it", which is close but not exact.
- **(b) A new `waiting` value, `rule-reading`.** Exact, but it adds a value to `format.md`, a need line to the factory skill's *Notify* rule, and possibly dashboard handling.
- **(c) `questions`.** The foreman writes the reading as an open entry in `questions.md`. The need line ("1 open questions") fits, but the job then takes the spec-stage path for a review-stage stop.

Recommendation: (a). The judge's `spec-change: yes` already means "the fix would change the scope", and making a rule clearer in the job's diff is a change of scope. It reuses the path that already hands the user's ruling to the builder.

### Q17: What happens to a rule proposal the user doesn't answer?

**Answer:** (a) The proposal stays `pending`, and `/factory status <id>` asks the user about it later. (user)

Q14 says the foreman asks about the proposals after the merge report. The job is `done` by then, so if the session ends or the user moves on, nothing asks again.

- **(a) It stays `pending`, and `/factory status <id>` asks.** The record keeps `decision: pending`. *Status of one job* asks about any `pending` proposals of a `done` job, as it already reconciles a done job's `waiting` rows.
- **(b) It counts as dropped.** No answer is a no. Simple, but a proposal can be lost to a closed session.
- **(c) It stays `pending`, and nothing asks again.** The user finds it in the record.

Recommendation: (a). It loses nothing, and *Status of one job* already pushes a done job's pack to `main`.

### Q18: Which text of R1 to R9 does AC1 check?

**Answer:** The text in `design.md`, *`CODE_STANDARDS.md`*. AC1 now points there, not at the research file alone. (enrich)

AC1 said "R1 to R9 of `research/starter-rules.md`", but `design.md` gives R5 the narrowed text Q15 asks for, folds R3's note into its `why`, and words R8 as "A new Rust module or Svelte component", which fits Q5 (only new lines are charged). A builder following AC1 to the letter would have copied the research text and broken AC2.

### Q19: How does Q16's answer reach the spec and the design?

**Answer:** AC16 and `design.md` now say it directly: the job stops with `waiting: spec-change`, the decision goes to `questions.md`, and the next build round makes the rule's text clearer, fixing the code when the user ruled guilty. That round runs even when the ruling leaves no blocking charge. (enrich)

Q13 says the rule's text is made clearer in the same job. Step 5 of the factory skill goes to the PR when no blocking charge is left, so without that last sentence an acquitted charge would skip the clarifying round. The `design.md` fallback for an unanswered Q16 or Q17 is removed.

### Q20: How does Q17's answer reach the spec and the design?

**Answer:** A new criterion, AC29, and a `design.md` edit to the factory skill's *Status of one job*: for a `done` job, it asks about each proposal still `pending`, handles answers as step 7 does, and leaves an unanswered one `pending`. Trial records without a `## Retro` have nothing to ask. (enrich)

No criterion covered Q17 before, and `design.md` pointed at the answer instead of saying it.

### Q21: Can `decision` read `kept as R<m>`?

**Answer:** Yes. AC20 now lists `kept as R<m>` with `pending`, `kept` and `dropped`. (enrich)

AC21 and `design.md` write `kept as R<m>` when a kept rule's id changed on `main`, but AC20 allowed only the three plain values.

### Q22: Can a retrial propose the same rule again?

**Answer:** No. The retro skips a rule already proposed in an earlier `## Retro` of the same job. (enrich)

Each round's trial writes its own record, and an unfixed `quality` charge can come back in the next round. Without the skip, the user would be asked about the same draft rule twice.

### Q23: The step 7.1 gate failed on a Rust test this job doesn't touch. Back to build, or rerun?

**Answer:** File the flaky test as an issue, run the gate once more, and merge if it passes. (user)

`meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed (4 refreshes, expected 3) while another job's gate ran on the same machine. This job changes no Rust, the same tree passed the full gate 10 minutes earlier, and the test passed 15 of 15 runs alone. The factory's rule would have sent the job to its last build round to change unrelated Rust. Filed as #460.
