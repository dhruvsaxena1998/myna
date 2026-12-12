# Today's cut on the long recording (Q5)

**Answer:** the app's path today, the cut at pauses of at most 30 s (#490), keeps the 26-word sentence at 2:00 that one call to the model drops. It still waits about 5.4 s after the release on 5:40 of audio, because every piece runs after the release.

| Path | Model time after release | Word error | Longest run of missing words |
|---|---|---|---|
| One call on the whole 5:40 | 6.1 s | 7.9% | 26 words at 2:00 ("it reminded me of something my first manager used to say…") |
| The app's path: `runtime::with_cut`, 14 pieces of 15.8 to 29.1 s | 5.4 s | 4.6% | 1 word ("uh") |

## How it ran

- 2026-12-13, Parakeet TDT v3 GGUF on Metal, on `src-tauri/tests/fixtures/long-dictation.wav` (16 kHz mono, 340.4 s), against `long-dictation.txt`.
- A throwaway `#[ignore]` test in `runtime.rs`, deleted after the run. It loaded the model, warmed it on 1.5 s of silence, ran one call on the whole recording, then `with_cut(model, the bundled speech check)` on it, and timed each.
- Pieces, in seconds: 0–15.8, 15.8–40.0, 40.0–68.6, 68.6–95.9, 95.9–116.9, 116.9–141.6, 141.6–168.5, 168.5–190.6, 190.6–217.5, 217.5–246.6, 246.6–266.3, 266.3–294.4, 294.4–316.5, 316.5–340.4.
- Word error: word-level edit distance on lower-case letters and digits, no rules run, so a number written as words or as digits counts as an error. The figures don't compare with the issue's measurement (5.6% and 1.9%), which didn't count those.

## Limits

- One recording, one run of each path.
