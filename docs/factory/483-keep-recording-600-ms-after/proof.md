4 probes: 3 hold, 1 wrong, 0 unproven. A10 needs the owner. The stop sound reaches the mic about 90 to 145 ms after the stop and ends about 120 to 170 ms after it, so the 112 ms stop-sound window misses most of it. A1 shows that the speech check doesn't hear the sound in the first place.

## Run 1

All probes ran on 2026-12-12 on a MacBook Air (macOS 27.0), with its built-in mic and speakers (output volume 63, not muted). They lived in a throwaway test module, `src-tauri/src/probe483.rs`, and were run with `cargo test --lib probe483::<name> -- --ignored --nocapture` (debug build, Bash timeout of 5 to 6.5 min). The mic delivered real audio: loudness 0.03 to 0.35 in every A3 recording, never 0. The probe module is deleted.

### A1: The stop sound, heard by the mic in the tail, turns into no words in any installed dictation model, and the speech check finds no speech in it

**Result:** holds

- Probe: a cpal input stream on the default mic counts its frames. The stop is the frame count, converted to 16 kHz, at the moment `NSSound` plays `stop.wav` (built as `session.rs:683` builds it). There were two kinds of trial:
  - 5 trials of the stop sound alone after 0.8 s of room noise;
  - 6 trials of a sentence made with `say -o … --data-format=LEI16@48000 "Please send the final report to the whole team by Friday afternoon."` and played through the speakers with `NSSound`, with the stop at the speech's end or 200 ms before it. Four of these play the stop sound; two are controls without it.

  Each clip, cut at the stop and at stop + 600 ms (the longest tail), goes through each installed dictation model: Parakeet TDT v3 GGUF (the active one) and Apple Speech, through `runtime::transcriber` and `dictation::text`. The tail's readings are simulated with `vad::speech` on the 1 s window that ends at stop + 200, 240, … 600 ms.
- Command: `cargo test --lib probe483::probe_a1_a10 -- --ignored --nocapture` (54 s)
- Output, the stop sound alone, all 5 trials:
  - `A1 stop-only 0 speech-check range ends (ms from stop) per tail reading: @200:[] @240:[] @280:[] … @600:[]` (the same in all 5)
  - `A1 stop-only 0 clip(stop+600) [parakeet-tdt-v3-gguf] text: Ok("")` and `[apple-speech] text: Ok("")` (the same in all 5)
- Output, the sentence then the stop. Both models give `Ok("Please send the final report to the whole team by Friday afternoon.")` for every clip, with the sound and without it, cut at the stop and at stop + 600 ms. No extra word in any of them. The speech check's range ends with the sound are as without it:
  - with the sound, at the speech's end: `@200:[94] … @560:[38] @600:[]`
  - without the sound: `@200:[94] … @560:[-26] @600:[-50]`

AC9 therefore sends the clip to speech-to-text whole: no model writes a word for the stop sound.

### A2: The speech check tells, on a 1 s window, whether speech runs to the window's end, and answers in well under 40 ms

**Result:** holds

- Probe: `two-speakers.wav` with 2 s of silence before and after. The speech's end is the last 10 ms frame above -45 dBFS, at 10,970 ms. `vad::speech` runs on 1 s windows whose end slides by 40 ms from 480 ms before that end to 800 ms after it, and each call is timed.
- Command: `cargo test --lib probe483::probe_a2 -- --ignored --nocapture`, run twice
- Output, timing:
  - `A2 timing over 33 windows: min 475.709µs, median 524µs, max 1.063291ms` (run 1)
  - `min 685.542µs, median 720.666µs, max 1.325583ms` (run 2)
  - The first call of the process also loads the model: `A2 first call (load+run) … 118.875416ms` (run 1), `48.950083ms` (run 2).
- Output, ranges, the same in both runs:
  - Every window that ends at or before the speech's end has a range ending at the window's end (`gap to window end Some(0) ms`).
  - Silero's hangover keeps the range open to the window's end up to +160 ms after the speech's end.
  - At +200 ms the range closes at +94 ms (gap 106 ms). The first window with at least 160 ms of quiet ends 280 ms after the speech's end: `A2 first window with >=160 ms quiet ends 280 ms after the energy end`.

A tail that starts as the speech ends therefore ends about 280 ms after the stop, well inside 600 ms. A reading takes about 1 ms. Only a first reading that also loads the model can take longer (49 to 119 ms), and the recv_timeout of Q9 covers that.

### A3: A new mic recording can open while the old one is still in its tail or closing

**Result:** holds

- Probe: `dictation::record()`, a second `dictation::record()` 100 ms later, `finish` on the first 600 ms after that (a tail), and `finish` on the second 400 ms later. Three rounds per run.
- Command: `cargo test --lib probe483::probe_a3 -- --ignored --nocapture`, run twice
- Output, run 1 (run 2 gave the same lengths: 586/661/661 and 1024/1024/1045 ms):
  - `A3 round 0: first 586 ms of audio over 749 ms open, loudness 0.065; second 1013 ms of audio over 1104 ms open, loudness 0.167`
  - `A3 round 1: first 661 ms of audio over 750 ms open, loudness 0.308; second 1024 ms of audio over 1120 ms open, loudness 0.298`
  - `A3 round 2: first 661 ms of audio over 764 ms open, loudness 0.207; second 1045 ms of audio over 1117 ms open, loudness 0.349`

Both streams return real audio of the expected length. The roughly 90 to 160 ms difference is the mic's opening time plus the `finish` call, the same for one stream and for two.

### A10: The stop sound, as the mic records it, ends within 112 ms of the stop's sample position

**Result:** wrong

- Probe: 12 trials of the stop sound alone, recorded as in A1.
  - Onset: where `stop.wav`, resampled to 16 kHz, correlates best with the recording.
  - Envelope: the loudness of each 10 ms frame from the stop, in dB over the 0.5 s floor before it.
  - End: the last frame at least 6 dB over the floor.
- Command: `cargo test --lib probe483::probe_a10_envelope -- --ignored --nocapture`, run twice (6 trials each), plus the 9 trials with a sound in the A1 run
- Output, typical: `A10e 3: xcorr onset 95 ms; last 10 ms frame >= 6 dB over floor ends at Some(120) ms; dB over floor per 10 ms from stop: … 80:4 90:21 100:23 110:14 120:3 …`
- Output, the first sound of each process: `A10e 0: xcorr onset 144 ms; … ends at Some(170) ms; … 140:16 150:16 160:6 170:-5` (run 1) and `A10e 0: xcorr onset 147 ms; … ends at Some(170) ms` (run 2)
- Output, all 12 envelope trials:
  - Onset 95 to 147 ms after the stop.
  - End 120 ms in 8 trials; 130, 170, 170 and 200 ms in the others (200 ms in a trial with room noise around 170 to 190 ms).
- Output, the A1 run's sound trials: onsets of 93 to 160 ms after the stop.

What is true instead:
- The recorded stop sound starts about 90 to 150 ms after the stop's sample position and ends about 120 to 170 ms after it. The first sound after loading takes the longest.
- The 112 ms window holds at most the sound's first 20 ms, and none of it on a first play.
- The app adds one more delay that this probe doesn't have: `World::sound` sends the sound to the main thread first (`session.rs:687`). The real end is therefore later still.
- To cover the sound, the window would have to reach at least 170 ms after the stop. Add a margin for the main-thread hop, which nobody measured.

What it touches:
- AC8, whose "stop-sound window, the first 112 ms after the stop" holds no stop sound.
- *Must never happen* 6, failure state "speech found only in the stop-sound window".
- The `STOP_SOUND` constant (112 ms, 1792 samples) in `design.md`.
- The glossary's stop-sound window.

A1 bears on what to do. In every trial, the speech check found no speech in the stop sound, alone or after a sentence. The sound never grew the tail, whether or not a window drops it. So the owner can choose a wider window, such as 200 to 250 ms, or no window at all.
