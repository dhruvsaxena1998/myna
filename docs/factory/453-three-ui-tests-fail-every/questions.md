## Open

### Q5: What if the build round runs outside 00:00 to 06:00?

**Blocking:** no — it changes only when AC5 is proved, not what is built, and the fix makes the machine's clock irrelevant.

**Taken for the build:** (a) The builder records its run in `build.md`; round 2's runs started at 00:39 local, inside the window.

Q4 asks for a run while the machine's clock is between 00:00 and 06:00. The builder can't set the machine's clock (it needs `sudo`), and the browser ignores `TZ`. A round that starts at, say, 14:00 has no window to run in.

- (a) The builder records the run it made outside the window in `build.md`, marks AC5 not proved yet, and the job waits for a run in the next window before it merges. Anyone (the foreman, the owner) can make that run and add its time and result to `build.md`.
- (b) The builder waits until the next 00:00 to run, then records it.
- (c) Accept a daytime run in its place: with the clock fixed, the machine's time no longer matters.

Recommendation: (a). It keeps Q4's proof without holding the builder idle for hours.

## Answered

### Q1: Freeze the clock for the whole file, or only the three tests?

**Answer:** (a) The whole file: a `beforeEach` in `tests/history.spec.ts` and `tests/traces.spec.ts` fixes the clock for every test in them. (user)

- (a) The whole file: a new test added there can't bring the bug back.
- (b) Only the three failing tests: smallest change, but the next "Today" test in these files has the same trap.

Recommendation: (a). It costs the same one line per file, and the other tests in these files only build their data from "now", so a fixed "now" doesn't change them.

### Q2: Add a guard so new tests elsewhere can't repeat this?

**Answer:** (a) No guard. Fix the three tests and stop. (user)

- (a) No guard: the gate catches a return of the bug at night, as it did this time.
- (b) A guard (a check on "Today"/"Yesterday" tests without a fixed clock, or a second suite run on a nightly clock): more work, and it touches `tests/coverage.ts`, which all 413 UI tests share.

Recommendation: (a). The issue asks for the three tests, and the shared setup carries more risk than this bug is worth. A run of the full UI suite at 00:10 local on 2026-12-07 failed only these three tests, with 410 passing.

### Q3: Which fixed time?

**Answer:** (a) Noon local time on a fixed date, 2026-06-15 12:00. (user)

- (a) A fixed date and time: 1 hour ago is always Today, 30 hours ago always Yesterday, and every run is the same.
- (b) Noon today: a different date every day.

Recommendation: (a), a failure is easy to reproduce.

### Q4: How is "passes between midnight and 6 a.m." proven?

**Answer:** (a) The builder runs the three tests while the machine's clock is between 00:00 and 06:00 and records the time and result in `build.md`. (user)

- (a) A run inside the window, recorded.
- (b) Also a test with the clock pinned to 01:00.

Recommendation: (a). With the clock pinned, the machine's time no longer matters, so (b) would only repeat the fix.
