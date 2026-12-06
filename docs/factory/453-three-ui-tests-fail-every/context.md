# Context

- [Issue #453](https://github.com/dhruvsaxena1998/myna/issues/453): the job, in the milestone *Test coverage* (part of #437). It names the three tests, the 00:00 to 06:00 window, `TZ` being ignored by the browser, and `page.clock` as the fix.
- [`questions.md`](questions.md): the authority. Q1 fixes the clock for every test of both files. Q2 rules out a guard elsewhere. Q3 gives the time, 2026-06-15 12:00 local. Q4 gives the proof, a run in the window recorded in `build.md`. Q5 is open and non-blocking.
- [`tests/history.spec.ts`](../../../tests/history.spec.ts): `ROWS` (line 4) builds the rows with `ago(h)` from `Date.now()`. The test at line 34 checks "Slack · Today" and "Mail · Yesterday".
- [`tests/traces.spec.ts`](../../../tests/traces.spec.ts): `SAMPLES` (line 8) builds the traces with `ago(h)`. The test at line 76 checks "Slack · Today" and "Mail · Yesterday"; the test at line 98 finds the opened trace's line by "Today".
- [`src/lib/trace.ts`](../../../src/lib/trace.ts): `when` (line 49) turns a time into the day label from the page's `new Date()`. It doesn't change; it is why a fixed `Date` fixes the label.
- [`tests/coverage.ts`](../../../tests/coverage.ts): the `test` that every UI test imports, shared by all of them. Q2 keeps it unchanged.
- [`tests/calls.spec.ts`](../../../tests/calls.spec.ts) and [`tests/meeting.spec.ts`](../../../tests/meeting.spec.ts): the only tests that use `page.clock` today, with `install` and `runFor` because they move timers. This job needs only a fixed `Date`.
- [`playwright.config.ts`](../../../playwright.config.ts): the UI tests run in headless WebKit, with no `timezoneId`. It doesn't change.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md), *Gate*: the checks of a build round; the UI tests row runs because the diff touches `tests/`.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): only *Low* matches (tests only, docs), so the tier is low.
- [`AGENTS.md`](../../../AGENTS.md), *Tests* (run the gate in the background) and *Shipping* (the wiki page changes in the same commit). *Compatibility* doesn't apply: the job stores nothing.
- [`docs/wiki/README.md`](../../wiki/README.md): the index, where `testing/coverage.md` is the one page under *Testing*.
- No ADR relates to the UI tests. [`GLOSSARY.md`](../../../GLOSSARY.md) defines *Trace* and *Stats for nerds*, which the two test files cover; the job adds no term.

## Wiki pages

The milestone is *Test coverage*. No feature page or factory area page covers the UI tests; the coverage page is the wiki's page on them.

- `docs/wiki/testing/coverage.md`: under *UI*, a line that `tests/history.spec.ts` and `tests/traces.spec.ts` run on a fixed clock, 2026-06-15 12:00 local time, so their "Today" and "Yesterday" checks pass between 00:00 and 06:00

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Day label | The word before the time on a row of Voice typing history or Stats for nerds: "Today", "Yesterday", or a date such as "13 Jun". `when` in `src/lib/trace.ts` makes it. |
| Fixed clock | Playwright's `page.clock.setFixedTime`: `Date` and `Date.now()` in the page always return the time given, while timers keep running on real time. |
| Night window | 00:00 to 06:00 local time on the machine that runs the tests: the hours when "1 hour ago" or "30 hours ago" falls on a different day. |
| Gate | The checks a build round must pass, the rows of `.claude/factory/config.md` *Gate*, run with `pnpm gate`. |
| Trace | As in [`GLOSSARY.md`](../../../GLOSSARY.md): the record of one dictation. The fixtures of both test files are traces. |
