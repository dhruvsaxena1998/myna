---
tier: low
blocking: [C2]
charges:
  C1: guilty
  C2: guilty
---

## Verdict

Low tier. Blocking: C2.

- C2 (correctness, guilty): the fixed time `"2026-06-15T12:00:00"` is parsed in Node's `TZ` while WebKit labels days in the system zone, so with `TZ` exported to a far zone two of the tests fail again.

C1 (quality, guilty) is the same defect seen from the source; it doesn't block, and the C2 fix closes it. No manual checks, no issues filed. One precedent proposed (below), waiting for the owner.

## Tier

Low. The diff changes two Playwright test files (`tests/history.spec.ts`, `tests/traces.spec.ts`: one `beforeEach` line each), one paragraph of `docs/wiki/testing/coverage.md`, and the job's pack. No row of `risk.md`'s High or Medium tables matches: no app code, IPC, stored data, extension or shared frontend state. Low row matched: "tests only", "docs".

Panel: architecture, security, evidence. Security's brief: neither *Agent sandbox* nor *Permissions & signing* matched. Standards: `CODE_STANDARDS.md` has rules, but none has `paths` matching `tests/**` or `docs/**` (R1–R9 cover `src/**` and `src-tauri/**`), so it has no rule to apply and files no charges. Precedent P4 (`paths: **`) applies to every prosecutor.

## Testimony

### Author witness

From `build.md`, Round 1, *Oath*.

1. **Architecture:** only two Playwright test files change. Before, `ROWS` (`tests/history.spec.ts`) and `SAMPLES` (`tests/traces.spec.ts`) built dictation times from the page's `Date.now()`, and `when` in `src/lib/trace.ts` turned them into "Today" or "Yesterday" against the page's `new Date()`, both on the machine's clock. Now a `beforeEach` fixes `Date` in the page before `fakeTauri` and `page.goto`, so both read 2026-06-15 12:00 local. No app code, no shared helper (`tests/coverage.ts`, `tests/tauri.ts`), no `playwright.config.ts` changed.
2. **Why this approach:** `page.clock.install` would fake the timers too, and the tests would need `runFor`; `setFixedTime` leaves the timers real. A number or a `Z` time would be a UTC instant, so the local hour would depend on the machine's zone; a string with no offset is local time. `TZ` doesn't reach WebKit. A fix in `tests/coverage.ts` or a guard was turned down (Q2).
3. **Assumptions:** that `setFixedTime` called before navigation holds across `page.goto` and reloads in WebKit (the history test "coming back to the window" reloads data, and it passed). That nothing in the two files needs time to move: the design checked for `waitForTimeout`, timers and time moving forward, and all 31 tests pass. If either were wrong, a test in these files would fail, not pass falsely.
4. **Races and failure:** none new. Timers stay real, so the waits behave as before. The job stores no data, so older Myna builds are not affected.
5. **Proof:** `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` before the fix, at 00:22 local: 3 failed (`history.spec.ts:34`, `traces.spec.ts:76`, `traces.spec.ts:98`), 28 passed. The same command after the fix, started at 00:23 local: 31 passed, 0 failed. `pnpm gate`: every check passes, UI tests 413 passed.
6. **Blast radius:** the 31 tests of the two files, which now all see a fixed "now". The test "rebuilding the cleaned text from raw + edits" takes no `page`, so the `beforeEach` opens a blank page for it; it still passes. Nothing else imports these files.
7. **Not tested:** a run at another hour of the window, or with the machine in another time zone. With `Date` fixed in the page, neither changes what the tests see, but I didn't run them.


### Fresh witness

From the code only; it ran nothing.

1. **Architecture:** Both specs build fixtures in the fake backend (`ago = h => Date.now() - h*3600e3`), injected by `fakeTauri` (`tests/tauri.ts`) through `addInitScript` and computed in the page when `traces_list` is invoked. `when(ms, now = new Date())` in `src/lib/trace.ts:49` labels a trace by comparing local-midnight day numbers on the real clock and zone. Between 00:00 and 06:00, `ago(1)` can land on the day before and `ago(30)` two days back. After: `page.clock.setFixedTime` runs before `page.goto`, so `Date.now()` and `new Date()` read 2026-06-15 12:00 local and timers keep running. `ago(1)` is 15 June 11:00 (Today), `ago(30)` 14 June 06:00 (Yesterday), `ago(50)` 13 June 10:00, `ago(60)` 13 June 00:00. All state is in the page; the Rust backend is not involved.
2. **Why this approach:** Alternatives it infers: change `src/lib/trace.ts` (product code for a test problem), set `TZ` (ignored by the browser), pick safer fixture hours (still fails at some hours), `page.clock.install` (controls timers, risks stalling waits). `setFixedTime` pins only the wall clock. It doesn't know the author's reasons.
3. **Assumptions:** `"2026-06-15T12:00:00"` has no offset and is parsed as local time; if it were UTC, the local hour would shift and the fix would fail in zones from about UTC-12 to UTC-6 and UTC+12 to UTC+18. "Fairly sure it is local." Playwright `^1.64.1` supports `setFixedTime`; `expect` polling runs in Node. Any page `Date.now()` is constant (`history.spec.ts:103`'s new trace). No DST change on 14–15 June in usual zones. No assertion depends on the real date.
4. **Races & failure:** `beforeEach` runs before `fakeTauri` and `goto`: no race. Nothing persistent is written. No stored data, so older builds are unaffected. The `coverage` fixture (`tests/coverage.ts`) doesn't touch the clock.
5. **Proof:** `pnpm test:ui tests/history.spec.ts tests/traces.spec.ts`, all passing; for the window, a run at 02:00 or before and after the fix. It didn't run them. Assertions: `history.spec.ts:40-41`, `traces.spec.ts:84,86,98`.
6. **Blast radius:** Only the tests of the two files and the wiki line. Other callers of `when` not grepped. The wiki link's target not checked (it was told not to read `docs/factory/`).
7. **Not tested:** It ran nothing: not the window, not other zones, not the local-time parsing of the string against Playwright's behaviour. Other specs not checked for the same flaw.

## Leads

| Oath question | Result |
|---|---|
| 1. Architecture | agree |
| 2. Why this approach | agree |
| 3. Assumptions | **L1:** the fresh witness is only "fairly sure" the offset-free string is local time; the author asserts it. Where is it parsed: in Node (`TZ` applies) or in the page (WebKit, system zone)? If in Node, a run with `TZ` exported would put Node and WebKit in different zones and could break the fix. |
| 4. Races & failure | agree |
| 5. Proof | agree (the author ran it in the window; the witness didn't run anything) |
| 6. Blast radius | **L2:** the wiki line's link target is unchecked by the witness. |
| 7. Not tested | **L3:** both: no run in another time zone or at another hour of the window (covered by L1's experiment). **L4:** the witness: other specs not checked for the same flaw (the 00:10 full-suite run in `questions.md` Q2 answers this; no charge expected). |

## Charges

Phase zero (Evidence, *Verify*): 7/7 criteria proved, no charges; matrix in `verify.md`. Phase one: security, no charges (no new input path, nothing logged, no secret or private data in the diff or pack); architecture, C1. Standards: no rule matches the diff, no charges. Phase two: Evidence ran C1's experiment, which proved it, and filed C2.

Leads: L1 is covered by C1 and C2. L2: no charge, the link target exists (architecture, Evidence). L3: the zone half is covered by C1 and C2; the hour half is moot with `Date` fixed in the page. L4: no charge, P4: Q2 answered "no guard", and the 00:10 full-suite run failed only these three tests.

### C1: The fixed clock's "local" is Node's zone, but day labels use the browser's zone
- prosecutor: architecture
- class: quality
- where: tests/history.spec.ts:28, tests/traces.spec.ts:51
- evidence: Playwright 1.64.1 source (coreBundle.js:13085-13092): `setFixedTime("2026-06-15T12:00:00")` goes through `parseTime`, which runs `new Date(string)` in the Node process, so an offset-free string is local to Node's zone (`TZ` applies). The page compares day numbers in the browser's zone (`when` in src/lib/trace.ts). Evidence's experiment (C2) confirms: with `TZ` exported the instant moves and two tests fail.
- experiment: run with `TZ=Pacific/Kiritimati` and `TZ=Etc/GMT+12` (done, see C2)
- precedent: none (Q1–Q4 decided file-wide scope, no guard and noon on 2026-06-15, not how the zone is pinned)

### C2: The fixed clock depends on Node's TZ, so the day-label tests fail when TZ is exported
- prosecutor: evidence
- class: correctness
- where: tests/history.spec.ts:28, tests/traces.spec.ts:51
- evidence: system zone IST (Asia/Kolkata). `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts`: TZ unset, 31 passed; `TZ=Pacific/Kiritimati`, 2 failed, 29 passed; `TZ=Etc/GMT+12`, 2 failed, 29 passed. Failing in both: `history.spec.ts:36` and `traces.spec.ts:78`. Kiritimati failure: `Expected substring: "Mail · Yesterday"`, `Received string: "Send the deck to Priya before lunch. Mail · 13 Jun 21:30"`. A probe spec (deleted) showed WebKit's `Intl` zone is Asia/Kolkata in every run (it ignores `TZ`), while `Date.now()` in the page is 1781524800000 (15 Jun 17:30 IST) with TZ unset, 1781474400000 (15 Jun 03:30 IST) under Kiritimati, 1781568000000 (16 Jun 05:30 IST) under Etc/GMT+12. The suite passes only when Node's TZ matches the browser's zone.
- experiment: none (done)

## Rebuttal

No author session: the author witness is `build.md`'s oath, written before the charges. Its answer 3 assumed the fixed time is local to the page and offered no evidence on Node's zone. **C1:** no rebuttal. **C2:** no rebuttal.


## Ruling

The judge's rulings, verbatim.

C1: guilty
- why: tests/history.spec.ts:28 and tests/traces.spec.ts:51 pass the offset-free string "2026-06-15T12:00:00" to `setFixedTime`. The charge cites Playwright's `parseTime` (coreBundle.js:13085-13092), which reads that string in Node's zone. C2's run reproduces the problem: the page's instant moves with `TZ`, while WebKit's `Intl` stays on Asia/Kolkata. No rebuttal was filed.
- next: make Node's zone and the page's zone agree. Either set `timezoneId` in the Playwright config and give the fixed time a matching explicit offset, or build the fixed instant from the zone the page uses. Then rerun with `TZ=Pacific/Kiritimati` and `TZ=Etc/GMT+12`. This duplicates C2, so one fix closes both.

C2: guilty
- why: the evidence includes command output. With `TZ` unset, 31 pass. Under `TZ=Pacific/Kiritimati` and under `TZ=Etc/GMT+12`, history.spec.ts:36 and traces.spec.ts:78 fail, and Kiritimati shows `Expected "Mail · Yesterday"`, `Received "… Mail · 13 Jun 21:30"`. The probe shows the page's `Date.now()` moving by up to 14h while the browser's zone stays fixed. No rebuttal was filed: the author's testimony assumed the fixed time is local to the page and offered no evidence.
- next: the C1 fix. Add a run with `TZ` set to a zone far from the machine's (Kiritimati and GMT+12) to the job's verification, and record the 31/31 pass. This keeps issue #453's goal that the tests stop depending on the machine. It is not a spec change.

Remarks: none.

### Precedent proposed

**Playwright clock times without an offset are read in Node's zone, not the page's.** detect: `page.clock.setFixedTime`, `install({ time })` or `setSystemTime` given a date string with no `Z` or offset, in a test whose assertions depend on the page's local day or hour; paths: `tests/**/*.spec.ts`. From C1 and C2. Waiting for the owner's approval (`precedents.md`).

## Retro

None. C1 is the only guilty quality charge, and it is a bug, not a matter of style: it went to the precedent proposal above.
