Run 2: 2 probes and 2 carried; all 4 hold, 0 wrong, 0 unproven. Nothing needs the owner. In the running app, the recorded stop sound ends 110 to 150 ms after the stop, inside the 250 ms stop-sound window, and the hop to the main thread adds under 0.25 ms. With the real speech check, a first reading that waits for the window's end never drops speech still going on.

## Run 2

All probes ran on 2026-12-12 on the same MacBook Air (macOS 27.0), with its built-in mic and speakers (output volume 63, not muted). Run 2 probes A2 and A10, whose text changed after Q35 to Q40, and carries A1 and A3, whose text did not change. The probe module, `src-tauri/src/probe483.rs`, and its one-line hook in `lib.rs` are deleted.

### A1: The stop sound, heard by the mic in the tail, turns into no words in any installed dictation model, and the speech check finds no speech in it

**Result:** holds (carried from Run 1, unchanged)

### A2: The speech check tells, on a window of the latest audio, whether speech runs to the window's end, and answers in well under 40 ms, so a reading every 40 ms ends a 250 to 650 ms tail on time

**Result:** holds

- Probe: `two-speakers.wav` with 2 s of silence before and after, as in Run 1. The speech ends at 10,970 ms (the last 10 ms frame above -45 dBFS).
  - `vad::speech` runs on 1 s windows whose end slides by 40 ms from 480 ms before the speech's end to 800 ms after it, and each call is timed.
  - Then the design's tail (`design.md` step 2, item 4) runs on this audio with the real speech check: readings at 250, 290, … 610 ms after the stop, `TAIL_QUIET` 160 ms, a cap at 650 ms. With sounds on, a reading whose audio ends before stop + 250 ms checks nothing, and a range that ends before stop + 250 ms is dropped. The stop falls 100 ms after the speech's end, or from 0 to 800 ms before it. The mic's audio is 0, 10 or 20 ms behind the clock.
- Command: `cargo test --lib probe483::tests::probe_a2 -- --ignored --nocapture`, run twice (Bash timeout 10 min, 11 s each)
- Output, timing:
  - `A2 timing over 33 windows: min 447.875µs, median 470.875µs, max 649.916µs` (run 1)
  - `min 500.25µs, median 771.917µs, max 6.63375ms` (run 2)
  - The first call also loads the model: `A2 first call (load+run) 115.6715ms` (run 1), `49.825542ms` (run 2).
- Output, ranges, the same in both runs: every window that ends up to 160 ms after the speech's end has a range that runs to the window's end (`last range gap to window end Some(0) ms`). At +200 ms the gap is 106 ms; at +280 ms it is 202 ms.
- Output, the tail, sounds on, with the audio 20 ms behind (AC2's case):
  - `speech until stop+0 ms: tail 290 ms  [@250:skip @290:[]]`
  - `speech until stop+100 ms: tail 330 ms  [@250:skip @290:[270] @330:[]]`
  - `speech until stop+300 ms: tail 570 ms  [@250:skip @290:[270] @330:[310] … @490:[470] @530:[404] @570:[380]]`
  - `speech until stop+400 ms: tail 650 ms  [@250:skip @290:[270] … @610:[590]]`
- Output, the tail, sounds on, no lag: `speech until stop+0 ms: tail 250 ms  [@250:[]]`, `speech until stop+300 ms: tail 570 ms`, `speech until stop+500 ms: tail 650 ms`.

Every reading of speech still going on has a range that ends at its window's end, past the stop-sound window, so it is never dropped. A reading takes under 7 ms, so the readings keep to the 40 ms steps.

Two notes for the build, neither against A2:
- The real check holds a range open about 100 ms past the speech's end. So with it, a tail ends about 260 to 270 ms after the speech ends, not 160 ms: speech until stop + 300 ms gives 570 ms. AC2's 460 to 560 ms uses the fake check, which has no such hold, so it isn't touched.
- With sounds on, speech that ends 50 ms after the stop has a range that ends inside the stop-sound window, so it is dropped and the tail stays 250 ms. The clip still holds that speech whole.

### A3: A new mic recording can open while the old one is still in its tail or closing

**Result:** holds (carried from Run 1, unchanged)

### A10: The stop sound, as the mic records it, ends within the stop-sound window: 250 ms after the stop's sample position

**Result:** holds

- Probe: the debug build of the app (`src-tauri/target/debug/myna`), launched with a probe thread that starts 8 s after setup. The new `stop` is not built yet, so the thread does what design step 2 does at a stop, through the app's real `session::Mac`:
  - `Mac::sound(Sound::Start)`, then a cpal input stream on the default mic that counts its frames;
  - after 1.3 s, the stop: the frame count, as 16 kHz samples, is the stop's position (the design's `heard`). At once, `Mac::sound(Sound::Stop)` and `Mac::show(Pill::Writing)`, so the sound takes the main-thread hop of `session.rs:687`;
  - 700 ms later, the stream closes. The hop is timed with a `run_on_main_thread` closure sent just before the sound.
  - Onset: where `stop.wav`, resampled to 16 kHz, correlates best. Envelope: each 10 ms frame from the stop, in dB over the 500 ms before it. End: the first frame after the peak under 6 dB over that floor. The speech check runs on the 1 s windows that end 250, 290, … 610 ms after the stop.
- Command: `MYNA_PROBE483=<out file> src-tauri/target/debug/myna`, three launches of 12 trials each (Bash timeout 3 to 6.5 min). Each launch exits with code 134 after its last trial: `GGML_ASSERT([rsets->data count] == 0)` in ggml's Metal teardown at `app.exit`, while the speech model loaded at launch is still in memory.
- Output, typical: `A10app 2: rate 48000 ch 1; main-thread hop Some(153µs); xcorr onset 97 ms; … dB over floor per 10 ms from stop: … 80:6 90:20 100:22 110:13 120:3 130:2 …`
- Output, all 36 trials:
  - Main-thread hop: 97 to 223 µs.
  - Onset: 91 to 108 ms after the stop. The first stop sound of each launch was not late (96, 104 and 101 ms), because the start sound played first, as it does in a dictation with sounds on.
  - The sound falls under 6 dB over the floor at 110 to 150 ms after the stop: 120 ms or 130 ms in 30 trials.
  - Sounds that rose later in some trials are the room's, not the stop sound: they start after the sound has fallen, at 140 ms or later, and last past 390 ms.
- Output, the speech check: no range in 35 trials. In one (launch 2, trial 6), `@250:Ok([250]) @290:Ok([184]) @330:Ok([160]) … @570:Ok([176]) @610:Ok([])`. That trial's envelope is under 1 dB from 130 ms on, so the range came from audio before the stop joined to the sound; the probe kept no record of that audio. Under the design, that range runs to the first reading's end and is kept, and then is dropped at 290 ms: the tail ends at 290 ms, not 250 ms.

The recorded stop sound ends about 100 ms before the window's end, so 250 ms covers it. The main-thread hop needs no margin. The one range seen in the window lengthened a tail by one 40 ms step and did not make it grow.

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
