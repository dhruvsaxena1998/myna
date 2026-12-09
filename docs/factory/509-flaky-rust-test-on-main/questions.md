## Open

## Answered

### Q4: Which `### Decisions` list on the meeting capture wiki page?

**Answer:** The one under `## How it works today`. The page has two `### Decisions` lists, and the other one, under `## Plan (history)`, records the plan as it was. AC8, design step 6 and `context.md` now name it. (enrich)

### Q5: The position tolerance in AC3, "within 800" or "fewer than 800"?

**Answer:** Fewer than 800 samples from 40,000, as the assertion on `main` checks (`< RATE as i64 / 20`, strict). AC3 now says so, so it agrees with AC7. (enrich)

### Q6: The test name `loop.sh` takes

**Answer:** The full path, `meeting::tests::<test>`: `loop.sh` runs the test binary with `--exact`, so a bare name matches no test and prints nothing. AC5 and design step 5 now say so. (enrich)

### Q3: Diagnosis: how does the test place the call's sound?

**Answer:** (a) A fake call that keeps the ear it is given, and the test places the sound at the meeting's own start plus 3 s. The slow-mic loop test is switched on with the same fake. (user)

**Blocking:** yes

The diagnosis ([research/diagnosis.md](research/diagnosis.md)) confirmed the cause, and it is in the test only: real meetings place the call's audio right. The fake call reads the time when it opens, which is after the fake mic's 4 s first write. The meeting clock starts before that write, so on a busy machine the sound lands late by the whole write time. With a slow fake mic the loop test fails 16 of 16 runs.

- (a) A fake call that keeps the ear it's given; the test then places the sound at the meeting's own start plus 3 s. Exact, no tolerance to tune: 96 of 96 passed under load with a 200 ms slow mic. The slow-mic loop test is switched on with the same fake.
- (b) Move the fake call's time read earlier, before the mic writes. Smaller change, still racy: 95 of 96.

Recommended: (a), the only one that passed every run.

### Q1: Where the fix goes

**Answer:** (a) Fix the test only, when the diagnosis shows only the test is wrong: the fake mic and the fake call share one start time, so writing the WAV no longer counts. The tolerance stays at ±50 ms. (user)

**Blocking:** yes

Options were (a) fix the test only, (b) widen the tolerance to about ±500 ms, (c) also change how the app sets the meeting clock. (b) would let a real misplacement through. (c) changes app code with no proven fault.

### Q2: Other meeting tests that time against the real clock

**Answer:** (a) Fix this test only, and open a separate issue for any others the diagnosis finds. (user)

**Blocking:** no

Keeping the job to one test keeps it low risk.
