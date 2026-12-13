# Proof

4 probes: 4 hold, 0 wrong, 0 unproven. Nothing needs the owner.

The settled items A4 to A17 and A19 were read at their `file:line`, and the code says what each says.

## Run 1

All four probes were one throwaway module, `src-tauri/src/probe518.rs`, with `mod probe518;` added to `lib.rs` while it ran. Both were removed after the run. Its `Cutter` follows `design.md` step 2 as written: ranges joined across gaps under 140 ms and never deleted, then rules 1 to 4 with the constants of *Constants*. Commands ran from `src-tauri/`, on an Apple M4.

### A1: The speech check on 0.5 s reads, each with the 1 s before it, finds the same pauses of 0.6 s or more, within a few, as one run on the whole audio, so the cuts fall in the same places

**Result:** holds

- Probe: `vad::speech` on `tests/fixtures/long-dictation.wav` (340.4 s), run once on the whole file and once per 0.5 s read on that read's window: its new audio plus the 1 s before it. Both sets of ranges go through the same `Cutter` in 0.5 s reads. The whole-file ranges are clipped to each read's window, as AC20 feeds them. The probe compares the pauses of 0.6 s or more and the cuts, and checks whether any streamed cut falls inside a speech range of the whole-file run.
- Command: `mise exec -- cargo test --lib probe518::probe_a1_streamed_reads_find_the_same_pauses -- --exact --ignored --nocapture`, run twice. Both runs gave the same output.
- Output:
  ```
  ranges: whole 86 / streamed 82
  pauses >= 0.6 s: whole 49 / streamed 44
  chunks: whole-ranges 49 / streamed 48
  streamed cuts within 0.1 s of a whole-range cut: 37 of 48
  streamed cuts inside a whole-audio speech range: 0 []
  streamed chunk lengths: shortest 2.17 s, longest 17.88 s
  streamed checks: 507.743791ms in total, slowest read 3.839167ms
  ```
- The two runs find 44 and 49 pauses, 5 apart. 46 of the 47 streamed cuts fall within 0.42 s of a whole-file cut, and most are within 0.1 s. Three cuts differ: the streamed run has no cut at 9.23 s or 316.39 s, and has an extra cut at 277.69 s. None of the streamed cuts falls inside speech the whole-file run found. The cuts do differ a little, so AC20 has to stay on the fake speech check, as the spec has it, for its exact equality.

### A2: The stream resampler run on the reader's thread, plus the rest `finish` adds, gives exactly `to_16k_mono` of the same input, also with the tail cut in place

**Result:** holds

- Probe: the design's stream, step 1, simulated on `dictation::To16k`. Raw frames arrive in 10 ms buffers. Every 0.5 s, `new_audio` copies the frames from `taken` up to `min(frames, limit)` and pushes them through one `To16k`. Then comes the tail cut: some later audio is kept, the limit is set, and the audio delivered after it is dropped, as `keep` drops it. The clip is `given`, then a `push` of `taken..limit`, then `finish`. It is compared with `to_16k_mono` of the input up to the limit. The cases: 48 kHz stereo, 44.1 kHz mono, 44.1 kHz stereo and 48 kHz mono; lengths of 0.3 s, 1 s, 3.33 s, 7.77 s and 30 s; no cut, or a cut 0.25 s or 0.6 s after the last read; three read phases.
- Command: `mise exec -- cargo test --lib probe518::probe_a2_streamed_and_rest_equal_the_whole_clip -- --nocapture`, run twice.
- Output: `test probe518::probe_a2_streamed_and_rest_equal_the_whole_clip ... ok`. All 180 cases print `max diff 0e0` with equal lengths, for example `44100 Hz x1 30 s tail Some(26460) phase 22049: clip 470400 want 470400 max diff 0e0`.
- The output is bit-identical, not just within 1e-5: `To16k` buffers its input to 1024-sample blocks, so the call boundaries never reach the FFT. The limit can never fall below `taken`, because `cut` sets it to the frames already in the buffer, and `new_audio` never copies past those. So the probe never reached the design's "limit below `taken`" branch, which truncates `given`.

### A3: Many small model calls of Parakeet TDT v3 GGUF on the speech thread cost about the same total model time as today's pieces

**Result:** holds

- Probe: Parakeet TDT v3 GGUF (`parakeet-tdt-0.6b-v3-Q8_0.gguf`) on Metal, loaded behind `runtime::with_cut` as the session loads it, and warmed on 1.5 s of silence. It transcribes the fixture three ways and times only the model calls. First, the 48 streamed chunks from A1, one `dictation::text` call each. Second, the 14 pieces `runtime::pieces` gives on the whole-file ranges. Third, today's path: one `dictation::text` call on the whole clip through the cut, with its speech check included. Each way runs twice in one load. The word error is computed against `long-dictation.txt`, as in `research/todays-cut-on-the-long-recording.md`. The test build is unoptimised Rust, the same for all three ways.
- Command: `mise exec -- cargo test --lib probe518::probe_a3_chunk_calls_cost_about_what_the_pieces_cost -- --exact --ignored --nocapture`, run twice (4 rounds). The log has 155 `sched buffer MTL0` lines and no `runs on the CPU`.
- Output:
  ```
  round 1: chunks 48 calls (longest 17.88 s) model time 5.538799335s, last chunk 91.4185ms, WER 0.044 | pieces 14 calls model time 5.167071041s, WER 0.046 | today's with_cut on the whole 5.228572667s, WER 0.046
  round 2: chunks 48 calls (longest 17.88 s) model time 5.563508668s, last chunk 90.835083ms, WER 0.044 | pieces 14 calls model time 5.141764584s, WER 0.046 | today's with_cut on the whole 5.276418833s, WER 0.046
  round 1: chunks 48 calls (longest 17.88 s) model time 5.768472084s, last chunk 94.106291ms, WER 0.044 | pieces 14 calls model time 5.219048003s, WER 0.046 | today's with_cut on the whole 5.224851458s, WER 0.046
  round 2: chunks 48 calls (longest 17.88 s) model time 5.602302169s, last chunk 96.638583ms, WER 0.044 | pieces 14 calls model time 5.170648041s, WER 0.046 | today's with_cut on the whole 5.275821166s, WER 0.046
  ```
- The 48 chunk calls take 5.54 to 5.77 s of model time, and the 14 pieces 5.14 to 5.22 s: 7 to 11% more. The word error is 4.4% on chunks and 4.6% on pieces. The last chunk, 6.05 s long, takes about 0.09 s after the release, where today's path takes 5.2 s.

### A18: A loaded Parakeet TDT v3 GGUF model keeps transcribing after its files are deleted

**Result:** holds

- Probe: the probe made an APFS clone (`cp -c`) of the installed model file, so the installed model was never touched. It loaded the clone through `runtime::transcriber`, with `Model.path` set to the clone, and transcribed the first 10 s of the fixture. Then it deleted the clone's folder with `remove_dir_all`, as a model delete does, and transcribed the same 10 s and a second clip, 20 to 30 s.
- Command: `mise exec -- cargo test --lib probe518::probe_a18_a_loaded_model_runs_after_its_files_are_deleted -- --exact --ignored --nocapture`, run twice.
- Output:
  ```
  parakeet: weights memory-mapped: 705.0 MiB in MTL0_Mapped
  folder exists after delete: false
  before: "Last Tuesday morning, I walked into the office at around 9 15 carrying a"
  after delete: Ok("Last Tuesday morning, I walked into the office at around 9 15 carrying a")
  after delete, another clip: Ok("Report, review three pull request and join a call with the design team at 2:30 in the afternoon. Of course nothing.")
  test probe518::probe_a18_a_loaded_model_runs_after_its_files_are_deleted ... ok
  ```
- The weights are memory-mapped. A deleted file stays readable while it is mapped, so the loaded model keeps working until it is freed.
