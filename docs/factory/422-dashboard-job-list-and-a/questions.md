## Open

## Answered

### Q1: Does #421's interview carry over?

This job is child A of #421's split (#421 Q16). #421's pack (branch `factory/421-dashboard-job-list-and-a`) holds the interview (Q1 to Q21), the spec, `prototype.md` and `exhibits/`, and the approved prototype is on branch `prototype/421-dashboard-reading`.

Answer: Yes, in full, for the criteria this child takes. No question is asked again. #421 Q9's gate holds: dashboard only (`pnpm --dir factory/dashboard test`, `check`, `build`), with `build.md` saying why the app checks are skipped. Main has moved since the prototype (#405's usage records), but #405 added only server endpoints, no dashboard UI, so nothing in the approved design is affected. (foreman, from #421's pack and `git diff`)

### Q2: Are #421's acceptance criterion numbers kept?

Answer: Yes. Each criterion keeps its #421 number (gaps where child B, #423, takes the rest), so #421's answers, screenshots and #423 can refer to them unchanged. A criterion this child takes only half of (AC29, AC30, AC31, AC38, AC39, AC40, AC72) keeps its number and says only the old-pack half. (foreman)

### Q3: Do the criteria agree with each other, the prototype and today's code?

Checked against `spec.md`, the prototype's `shell.html` and `factory/dashboard/`.

Answer: seven wording fixes, no behaviour the owner hasn't already chosen. (1) AC1 said a job with an unknown stage is in no section, while its own *Needs you* rule, the prototype and today's `column` all put a waiting one in *Needs you*; the last sentence now excludes only an unknown stage with a null `waiting`, and AC10 says what its stage bar shows. (2) AC9 and AC11 gave the red phrase to any job with `waiting` set, so a done job with a leftover value would ask for something from the *Done* section while AC27 gives it no banner; both now say "in *Needs you* (AC1)". (3) AC7: today's notification fires for any `waiting` value; it now fires only for a job in *Needs you*, for the same reason. (4) AC25: the banner of AC27 comes from `state.md`, so it still shows above the empty-pack line. (5) AC29: a `## Problem` with no paragraph gives no block (the prototype's `problem()`); AC31: a `verify` that is not `<n>/<m>` counts as no count; AC2: a job without `stage_since` sorts last. (6) AC48 counted "the file's" `##` headings, which the multi-file Research tab doesn't have; it keeps today's entries and the rule counts them. (7) AC51 now lists every known difference between the screenshots and the criteria (bell, stalled marker, review chips, Exhibits tab, one Research tab, *Done* folded, the prototype badge and sample jobs). (enrich)

### Q4: Do AC45's rules and AC54's pins hold on the six packs?

AC54's pins were copied from #421 Q18 and not run again. Run here over all 14 trial files, #403's `questions.md`, #258's `build.md` and every `verify.md` and `spec.md` in `docs/factory/`.

Answer: every pin holds: #405 `trial-2.md` 0 blocking with `C20` and `C30` guilty, #405 `trial-1.md` 2, #401 `trial-2.md` 1, #403 Q1 tagged `superseded · Q7` and Q13 not, #258's rounds 4, 3, 2, 1; all six specs have a `## Problem` paragraph; AC31 (b) lists only #258's `AC36, AC37: waiting` and nothing for the other five. #402's `trial-1.md` gives 1, the limit `context.md` records. Two things the rule needed to get there are now written into AC45: `no blocking` is matched ignoring case (every pack writes `No blocking charges`), and the verdict line is plain text, so `**Blocking:**` reads `Blocking:` and the 180-character cut of AC32 shows no `**`. (enrich)

### Q5: Are the flagged cuts from #421 right, and is this one PR?

Answer: yes to both. Each criterion was compared with #421's text: the only differences are the ones `context.md` lists. AC50 matches #421 Q15 (a). AC58's two inputs are the two spec fields this job's Overview reads. `format.md` holds no "`##` is always shown" sentence, so AC72 adds the fold rule and replaces nothing, and its range (AC37 to AC43, AC47) is every fold rule here; AC45 and AC46 are not fold rules. Size: 57 criteria in one PR is what the owner chose in #421 Q16, which named this child's criteria one by one, so no further split is proposed. Risk: no row above Low matches (the same reading as #401's), with ui and ux added for the `.svelte` files. (enrich)

### Q6: How should the Backlog drag and a refused Copy behave? (trial 1, C20)

Trial 1 found the drag from the Backlog never lands: the Backlog dialog's overlay covers *In progress* and takes the drop, so AC16 failed. Copy on the Overview banner did nothing visible when the clipboard write was refused.

Answer: The Backlog closes as soon as a drag starts, so the drop lands on *In progress* in the list; Copy shows `Couldn't copy` the way *Start* shows its failure. AC16 and AC27 updated. (user)

### Q7: Should the `Blocking:` miscount be fixed here? (trial 1, C10)

A full stop inside the verdict's `Blocking:` list (`Blocking: C1 (see x.rs), C2.`) counts 1 where 2 are meant. That is AC45's literal rule. #423 plans a machine-readable `blocking` field in trial frontmatter.

Answer: No. AC45 stays as written; the miscount is an accepted limit until #423 adds the field. (user)

### Q8: May a narrow list hide a row's verify and age? (trial 2, C26/C30)

Round 2 stopped the list scrolling sideways at about 600px by hiding each row's `verify` value and age below a 640px list width. AC8 listed both on every row with no narrow-width exception.

Answer: Yes. AC8 now allows hiding both below a 640px list width; they stay on the Overview. (user)

### Q9: Should *In progress* highlight while an issue is dragged over it? (trial 2, C28)

With the Backlog closing on drag (Q6), nothing marks *In progress* as the drop target during the drag.

Answer: Not in this job. AC16 stays as is; a highlight can be a follow-up. (user)
