## Open

## Answered

### Q1: Does #421's interview carry over?

This job is child A of #421's split (#421 Q16). #421's pack (branch `factory/421-dashboard-job-list-and-a`) holds the interview (Q1 to Q21), the spec, `prototype.md` and `exhibits/`, and the approved prototype is on branch `prototype/421-dashboard-reading`.

Answer: Yes, in full, for the criteria this child takes. No question is asked again. #421 Q9's gate holds: dashboard only (`pnpm --dir factory/dashboard test`, `check`, `build`), with `build.md` saying why the app checks are skipped. Main has moved since the prototype (#405's usage records), but #405 added only server endpoints, no dashboard UI, so nothing in the approved design is affected. (foreman, from #421's pack and `git diff`)

### Q2: Are #421's acceptance criterion numbers kept?

Answer: Yes. Each criterion keeps its #421 number (gaps where child B, #423, takes the rest), so #421's answers, screenshots and #423 can refer to them unchanged. A criterion this child takes only half of (AC29, AC30, AC31, AC38, AC39, AC40, AC72) keeps its number and says only the old-pack half. (foreman)
