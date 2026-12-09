# Diagnosis: them.wav test fails some runs (#509)

## 2026-12-09: the cause is in the test, not in Myna

### Result

The test's fake call reads the clock at a different moment from the one Myna uses to start the meeting clock. The gap between those two moments is however long the machine takes to write the fake mic's 4 seconds of sound. When the machine is busy, as it is during the gate, that write takes longer than the test's 50 ms tolerance, and the call's sound lands late in them.wav.

Real meetings are not affected by this. Myna's own placement code did the right thing in every run: when the test gave it a correct time, the sound landed at 2.5 s in all 96 runs.

### The loop

`docs/factory/509-flaky-rust-test-on-main/research/loop.sh [rounds] [test]` runs one test in 16 copies at once, so the machine is as busy as it is during the gate. One copy at a time almost always passes: 15 of 15 passed when the machine was idle, and 15 of 15 passed with every core running `yes`.

The original test, 3 rounds of 16:

```
pass 45 fail 3      (an earlier run of the same command: 22 pass, 26 fail, 40982 to 44343)
```

The deterministic loop is a new ignored test, `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write`, in meeting.rs. It's the same check, but the fake mic waits 200 ms after handing over its sound, like a slow machine:

```
$ loop.sh 1 meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write
16 of 16 red   (not 43488, 43504, 43515, ...)
```

43,500 is 40,000 plus 3,200 samples for the 200 ms wait, plus about 300 for the write itself. It's red until the test is fixed, and it should go green with the fix.

### Minimised repro

To still go red, the repro needs only these parts:

- A mic fake that hands over a long block in one go (4 s), so writing it takes measurable time.
- A call fake that reads `Instant::now()` in `Them::open`, which `start` calls only after the mic's `open` has returned.
- Sound placed relative to that `now`.

The second app, `Google Chrome`, the `deaf()` check and the source_app check can all go: the slow-mic test leaves them out and is still red every time.

### How the time slips

1. `Meetings::start` opens the mic. The fake mic builds its tone and calls `on` with 4 s of samples.
2. `on` sets the meeting origin to `Instant::now() - 4 s`, then writes 64,000 samples to mic.wav and 192,000 to mic.hq.wav. In a debug build on a busy machine, that takes 20 to 400 ms.
3. Only after that does `start` call `Them::open`. The fake `Call` reads its own `Instant::now()` there and places the sound at "now minus 1 s".
4. That "now" is later than the origin's "now" by the whole write, so the sound lands late by the same amount. The tolerance is 800 samples (50 ms). The gate saw 6,340 samples (396 ms) late.

The failures are always late, and only happen under load. Both facts fit this explanation.

Likely reason it used to pass: the 48 kHz listening copy (b585083) made the fake mic's first write about four times bigger (the extra 192,000-sample tone and its write). The gate now also runs more tests at once. Neither was measured on its own.

### Hypotheses

1. **The test's two clock reads drift apart (in the test).** If so, a slow mic write makes the test red every time, and a fake that places the sound against Myna's own origin makes it green every time. **Confirmed.** The slow mic was red 16 of 16 times, at +3,500 samples. A throwaway variant where the fake kept the ear and the test placed the sound at `origin + 3 s` (origin read from `m.active`) passed 96 of 96 times with the same 200 ms slow mic and 16 copies running at once.
2. **`on_clock` or how the origin is backdated is wrong (in Myna).** If so, the error would be the same in every run and would show on an idle machine too. **Ruled out.** All 30 idle and CPU-loaded runs passed, the error grows with load, and hypothesis 1's variant put the sound exactly in place.
3. **`Track::put` pads with the wrong amount of silence (SLACK, padding) (in Myna).** If so, the error wouldn't depend on load, and the exact variant would still fail. **Ruled out** by the same 96 of 96.
4. **Moving the fake's clock read to just before the mic hands over its sound is enough.** If so, the test would be green under load. **Ruled out.** That fix was tried in a throwaway test and passed 95 of 96 times. The one failure was 1,439 samples early, because Myna computes `loudness()` over the 4 s block before it sets the origin. Any fake that reads its own clock keeps a race. Only reading Myna's origin closes it.
5. **Real meetings place call audio late in the same way (in Myna).** Not tested with a loop, only by reading the code. Real taps stamp each buffer with `Instant::now()` as it arrives (`chunks.push(... Instant::now())`, meeting.rs ~224). The mic origin is likewise its first buffer's arrival time minus that buffer's length. Real buffers are a few ms long and each arrival is stamped on its own, so the gap the test hits (one 4 s write between two clock reads) doesn't exist in the app. At most, the two tracks differ by the difference in how quickly macOS delivers each buffer.

### Fix options

- **A. The fake keeps the ear, and the test places the sound against the meeting's origin (recommended).** A `Them` fake that stores the `Ear` it's given. After `start`, the test reads `m.active…origin.get()` and calls the ear with `origin + 3 s`. This is exact, with no tolerance to tune, and it still checks what the test is for: sound heard 1 s before the call opened ends up at 2.5 s on the mic's clock. 96 of 96 passed under load with a 200 ms slow mic. The existing `Call` fake can stay for the other tests, which don't check position this closely. The ignored slow-mic test can then be switched on with the same fake, or deleted.
- **B. Hand the fake call the moment just before the mic sends its sound.** Smaller, but still racy (95 of 96, hypothesis 4).
- **C. Widen the tolerance.** It would hide the problem: the gate has already seen 396 ms of drift, and a tolerance that wide no longer shows that the sound is placed correctly.
- **D. Change Myna to set the origin after the write, or to take the time from the caller.** Not needed. Myna is correct, and the task is not to change product code for a test fake.
