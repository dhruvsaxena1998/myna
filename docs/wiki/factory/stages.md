# Factory stages

A factory job goes from intake to merge in fixed stages. This page says what each stage does, how agents report back to the foreman, and when a job stops for the owner.

## How it works today

- Intake resolves or creates the issue, makes the worktree `factory/<id>-<slug>` and writes the job's first files. ([factory skill, step 1](../../../.claude/skills/factory/SKILL.md))
- Intake refuses a `wontfix` issue and any issue with a `wayfinder:` label, and writes nothing to the tracker for it. ([factory skill, step 1](../../../.claude/skills/factory/SKILL.md), [#404 Q2, Q3](../../factory/404-vendor-the-wayfinder-skills-refuse/questions.md))
- The foreman interviews the owner, records each answer in `questions.md`, then starts `factory-spec`, which writes the spec pack. ([factory skill, step 2](../../../.claude/skills/factory/SKILL.md))
- `factory-enrich` reads the pack fresh, fixes what it can and writes the questions only the owner can answer. ([factory skill, step 3](../../../.claude/skills/factory/SKILL.md))
- Each open question is labelled blocking or non-blocking. Enrich passes when no blocking question is open, and the foreman lists the non-blocking ones with their recommended options. ([factory skill, step 3](../../../.claude/skills/factory/SKILL.md), [#455 Q1, Q3, Q10](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- The builder takes the recommended option of each non-blocking question still open, and `build.md` and the PR body list the defaults taken. ([factory-builder](../../../.claude/agents/factory-builder.md), [#455 Q5](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- An owner's answer that differs from a default taken, given before the merge, sends the job back to build as a `spec-change: yes` charge. This holds for a question the owner moved to blocking after its default was taken; its `**Taken for the build:**` line stays as the record. ([factory skill, *An overridden default*](../../../.claude/skills/factory/SKILL.md), [#455 Q7](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- `factory-builder` builds the spec test-first in the worktree, updates the job's wiki pages and runs the gate. ([factory skill, step 4](../../../.claude/skills/factory/SKILL.md), [factory-builder](../../../.claude/agents/factory-builder.md))
- `/trial` reviews the build in factory mode. Blocking charges go back to the builder for the next round. ([factory skill, step 5](../../../.claude/skills/factory/SKILL.md), [trial](trial.md))
- The PR step rebases on `main`, runs the gate again and opens the PR with the acceptance matrix first. ([factory skill, step 6](../../../.claude/skills/factory/SKILL.md))
- A low tier PR merges itself, unless it has defaults taken. A medium or high PR, and a PR with defaults taken, waits for `/factory approve <id>`. ([config.md, *Merge*](../../../.claude/factory/config.md), [#455 Q9](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- After each merge the foreman runs the gate on `main` and files a `needs-triage` issue when it fails. ([factory skill, step 7](../../../.claude/skills/factory/SKILL.md), [ADR 0004](../../adr/0004-software-factory.md))
- After the merge report, the foreman asks the owner to keep or drop each rule proposal from the job's trials (step 7.7). A kept rule is pushed to `CODE_STANDARDS.md` on `main`; an unanswered one stays `pending` for `/factory status <id>`. ([factory skill, step 7](../../../.claude/skills/factory/SKILL.md), [trial](trial.md), [#442 Q14, Q17](../../factory/442-trial-check-repo-coding-rules/questions.md))
- Each agent writes its output into the job's files and returns a receipt of at most five lines. The foreman decides the next step from the receipt alone. ([factory skill, *Receipts*](../../../.claude/skills/factory/SKILL.md), [#402 Q5, Q6](../../factory/402-factory-agents-return-receipts-instead/questions.md))
- At every stage change or stop, the foreman replaces `factory/state/<id>/handoff.md` with what only the chat knows. A new or compacted session reads it to carry on. ([factory skill, *Handoff*](../../../.claude/skills/factory/SKILL.md), [#403 Q7, Q11](../../factory/403-foreman-hands-a-job-to/questions.md))
- When a job starts to wait on the owner, the foreman sends one push notification with the job, the reason and the command that resumes it. ([factory skill, *Every step*](../../../.claude/skills/factory/SKILL.md), [#386 spec](../../factory/386-push-notify-the-owner-when/spec.md))
- Enrich gets at most 3 cycles and the build at most 3 rounds. After that the job waits for the owner. ([config.md, *Merge*](../../../.claude/factory/config.md), [ADR 0004](../../adr/0004-software-factory.md))
- At the enrich cap with a blocking question open, the job offers two ways on: answer the questions, or approve the `Cut scope: …?` question, whose dropped part becomes a new `needs-triage` issue (or the one an earlier session already filed, so a resumed job files no second one). Either way enrich gets a fresh set of cycles. ([factory skill, step 3](../../../.claude/skills/factory/SKILL.md), [#455 Q2, Q8, Q18](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- A job that changes no code skips the gate and builds an artefact for review. A step that publishes or can't be undone runs only after the owner approves it, at `waiting: apply`. ([factory skill, *Jobs that change no code*](../../../.claude/skills/factory/SKILL.md), [#258 Q11](../../factory/258-move-scratch-tracker-to-github/questions.md))
- A script a job writes gives each network call a timeout, bounded retries and a safe re-run, and runs under `caffeinate -i`. ([factory-builder](../../../.claude/agents/factory-builder.md), [#384 spec](../../factory/384-network-calls-in-factory-scripts/spec.md))

### Requirements

- A build never starts while a blocking question is open, and never because the enrich cap was reached. ([#455 spec](../../factory/455-enrich-only-blocking-questions-stop/spec.md), [#455 Q2](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- A job only runs while its foreman session is open. ([ADR 0004](../../adr/0004-software-factory.md))
- A builder's fix that would change the spec stops the job for the owner's ruling. ([factory skill, step 4](../../../.claude/skills/factory/SKILL.md), [#402 Q7](../../factory/402-factory-agents-return-receipts-instead/questions.md))
- A handoff never makes a job wait, and it is never committed. ([factory skill, *Handoff*](../../../.claude/skills/factory/SKILL.md), [#403 Q7](../../factory/403-foreman-hands-a-job-to/questions.md))
- A re-run of a job script never makes the same thing twice. ([#384 Q1, Q6](../../factory/384-network-calls-in-factory-scripts/questions.md))

### Decisions

- **The gate runs locally, not in CI.** Why: GitHub's macOS runners queue for long and then fail. ([ADR 0004](../../adr/0004-software-factory.md))
- **Agents return receipts, not reports.** Why: the full output is already in the job's files, and a short receipt keeps the foreman's context small. ([#402 Q5](../../factory/402-factory-agents-return-receipts-instead/questions.md))
- **A builder's spec-changing fix is `blocked`, not `fail`.** Why: `fail` keeps one meaning, that the gate did not pass. ([#402 Q7](../../factory/402-factory-agents-return-receipts-instead/questions.md))
- **The handoff is refreshed at every boundary and nothing waits on it.** Why: auto-compact stays the only way the context shrinks. Why not a trigger that asks the owner to start a fresh session: it gave two ways to shrink the context and made jobs wait. ([#403 Q7](../../factory/403-foreman-hands-a-job-to/questions.md))
- **The foreman sends the push notification itself, with the `PushNotification` tool.** Why: it sets `waiting` in the same step. ([#386 Q1](../../factory/386-push-notify-the-owner-when/questions.md))
- **A notification goes out on each new `waiting` value, also from one value to another.** Why: each new value is a new thing the owner must do. ([#386 Q2](../../factory/386-push-notify-the-owner-when/questions.md))
- **No notification while the owner is at the terminal, and no switch to turn one job's notifications off.** Why: the owner already sees the session. ([#386 Q4](../../factory/386-push-notify-the-owner-when/questions.md))
- **Network rules have defaults a spec may change with a reason.** Why: most scripts need the same numbers. Why not move the defaults to `config.md`: the owner kept them in the two agent files. ([#384 Q1, Q8](../../factory/384-network-calls-in-factory-scripts/questions.md))
- **Every run of a job script goes under `caffeinate -i`, started by the script itself.** Why: the foreman, not the builder, runs it at `waiting: apply`. ([#384 Q3, Q4](../../factory/384-network-calls-in-factory-scripts/questions.md))
- **The agent labels each question, and the owner can move one to blocking.** Why: the owner does not confirm labels one by one. Why not have the owner confirm every label: it stops the build on wording questions again. ([#455 Q3](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **A PR with defaults taken waits for the owner at every tier.** Why: the owner gets the review an override relies on. Why not let a low tier PR merge itself: the owner might never see the defaults before the merge. ([#455 Q9](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **The enrich cap stays, with a scope cut as the second way on.** Why: enrich can't loop forever, and the job can get smaller. Why not cut in chat only: a `Cut scope: …?` question keeps the record in the pack. ([#455 Q2, Q8](../../factory/455-enrich-only-blocking-questions-stop/questions.md))
- **Intake refuses every `wayfinder:` issue, the map included.** Why: a decision ticket is resolved with `/wayfinder`, not built. ([#404 Q2](../../factory/404-vendor-the-wayfinder-skills-refuse/questions.md))
