---
id: 453
title: Three UI tests fail every night between midnight and 6 a.m.
issue: https://github.com/dhruvsaxena1998/myna/issues/453
created: 2026-12-07
---

## Summary

Every test in `tests/history.spec.ts` and `tests/traces.spec.ts` runs on a fixed clock, 2026-06-15 12:00 local time, so the three "Today" and "Yesterday" tests pass at any hour.
Out: a guard against the same bug in other test files, and any change to the app or to the shared test setup.
Risk tier: low. The diff changes two test files and one wiki page.
7 criteria: 1 `[test]`, 6 `[reading]`.
Q5 is open and non-blocking: what the builder does when its round runs outside 00:00 to 06:00.

## Problem

Three UI tests build their data from the machine's clock and expect a [day label](context.md#glossary). `tests/history.spec.ts:34` and `tests/traces.spec.ts:76` expect "Today" for a dictation 1 hour ago and "Yesterday" for one 30 hours ago. `tests/traces.spec.ts:98` expects "Today" for the dictation 1 hour ago. Between 00:00 and 06:00 local time those times fall on a different day, so the tests fail, and the [gate](context.md#glossary) fails with them. A full `pnpm test:ui` run at 00:10 local on 2026-12-07 failed exactly these three tests, with 410 passing.

Setting `TZ` doesn't help: the browser ignores it. The failure hits whoever runs the gate at night, a person or a factory job.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- Every test in `tests/history.spec.ts` and `tests/traces.spec.ts` sees the same "now" in the page: 2026-06-15 12:00 local time ([Q1](questions.md), [Q3](questions.md)).
- The three tests pass whatever time the machine's clock shows, 00:00 to 06:00 included ([Q4](questions.md)).
- What the tests check stays the same: the same rows, the same "Today" and "Yesterday" labels.
- No other test file, no shared test helper and no app code changes ([Q2](questions.md)).
- The wiki's test coverage page says that these two files run on a fixed clock, and why.

## Must never happen

- The fix weakens a test: an assertion on "Today" or "Yesterday" is removed, loosened or skipped. Criterion: [AC3](#the-fixed-clock). No question: the issue asks for the tests to pass, not to go away.
- The fix changes the setup that all UI tests share, or the app. Criterion: [AC4](#the-fixed-clock). Question: [Q2](questions.md).
- A test in the two files that passed before fails with the fixed clock. Criteria: [AC5](#the-tests-pass-at-any-hour), [AC6](#the-tests-pass-at-any-hour). Question: [Q1](questions.md).

## Acceptance criteria

### The fixed clock

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `tests/history.spec.ts` has one `test.beforeEach` at the top level of the file that calls `page.clock.setFixedTime` with 2026-06-15 12:00 local time, so the clock is fixed in every test of the file before the test's first `page.goto`. |
| AC2 | [reading] | `tests/traces.spec.ts` has one `test.beforeEach` at the top level of the file that calls `page.clock.setFixedTime` with 2026-06-15 12:00 local time, so the clock is fixed in every test of the file before the test's first `page.goto`. |
| AC3 | [reading] | The assertions on `"Slack · Today"` and `"Mail · Yesterday"` in `tests/history.spec.ts` and `tests/traces.spec.ts`, and the `"Today"` lookup in the test that starts at `tests/traces.spec.ts:98`, are all still there and unchanged, and no test in the two files is removed, skipped or marked `fixme`. |
| AC4 | [reading] | The diff changes no file under `src/` or `src-tauri/`, and no test file other than `tests/history.spec.ts` and `tests/traces.spec.ts`. `tests/coverage.ts`, `tests/tauri.ts` and `playwright.config.ts` are unchanged. |

### The tests pass at any hour

| AC | Check | Criterion |
|---|---|---|
| AC5 | [test] | Given the machine's clock between 00:00 and 06:00 local time, when `tests/history.spec.ts` and `tests/traces.spec.ts` run, then every test in both files passes, and `build.md` records the local start time of that run and its passed and failed counts. |
| AC6 | [reading] | The build round's *Gate* in `build.md` shows a full `pnpm test:ui` run with no failed test and at least 413 passed tests (the 410 that passed at 00:10 on 2026-12-07, plus these three). |

### Wiki

| AC | Check | Criterion |
|---|---|---|
| AC7 | [reading] | `docs/wiki/testing/coverage.md` says that `tests/history.spec.ts` and `tests/traces.spec.ts` run on a fixed clock (2026-06-15 12:00 local time) because their day labels otherwise fail between 00:00 and 06:00, with a link to this pack. |

## Out of scope

- A guard that stops other tests from repeating the bug: a check on day-label tests without a fixed clock, or a second suite run on a night clock. Asked as [Q2](questions.md) and turned down.
- A separate test with the clock pinned to 01:00. Asked as [Q4](questions.md), option (b), and turned down: with the clock fixed, the machine's time no longer matters.
- Any change to how the app computes day labels (`when` in `src/lib/trace.ts`, the day heading in `src/lib/meetings.ts`).
- The other test files that use `page.clock` (`tests/calls.spec.ts`, `tests/meeting.spec.ts`).

## Risk

No row of `.claude/skills/trial/risk.md` above *Low* matches: the diff changes two test files under `tests/` and one wiki page, and *Low* covers "tests only" and docs.

Tier: **low**. The panel is architecture, security and evidence, plus standards, because `CODE_STANDARDS.md` has rules under `## Rules`. No ui or ux: the diff touches no `src/routes/`, no `.svelte` file and no `extension/`.
