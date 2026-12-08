## Tier

High, as trial 2 (retrial). Target: the round 3 diff `07f02a1..87a1ad3` (`session.rs`, `download.rs`, `meeting_session.rs`), and whether it fixes trial 2's blocking charges C1, C2 and C4.

## Testimony

Author: `build.md` Round 3 `### Oath`. Fresh witness: trial 2's, with its rebuttal below.

## Charges

### Verify

53/53 proved, none failing (`verify.md`, Round 3). Re-proved: AC53 dictation (drop off at `session.rs:331`: red, "dropped from its slot"), AC53 meeting chunks (drop off at `session.rs:411`: red at `session.rs:1348`), AC26 (emit removed at `session.rs:219`: red, no events), AC24 (R4: red at `download.rs:353`), AC5 by reading, AC34 and AC50 rerun. `cargo test --lib`: 627 passed, 0 failed, 12 ignored.

### Trial 2's charges

- **C1:** closed. `a_model_that_fails_to_load_sends_its_failed_state_with_the_error` bites. The event is sent in `Session::load` under the slot lock (callers at `session.rs:270`, `320-321`, `406` all hold it), so P6 holds.
- **C2:** closed. The new leg goes red under R4.
- **C4:** closed for the slot. Under the mutation, `freed` is empty; restored, the next dictation loads again (`loaded ["apple-speech", "apple-speech"]`); the same for both meeting slots. Race test: 4 threads of 50 meeting chunks and 20 dictations with failures toggled, three runs, no panic, no deadlock, one model in the slot at the end. What Q28 accepted remains: the retry within a call uses the same model, so the call where Metal fails is lost.

### C80: The run-failure drop fires on any `Err` from a run, so if an engine errors on valid audio with no speech, a healthy model is unloaded and the next dictation waits a full reload
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/session.rs:329-333 (dictation), src-tauri/src/session.rs:409-413 (meeting chunk)
- evidence: by reading, empty audio and a cancelled dictation never reach a run. Evidence's experiment, release build, `MYNA_MODELS=/tmp/f490-models`, macOS 27.0:
  ```
  C80 parakeet-tdt-v3-gguf a 0.3 s zeros: Ok([])
  C80 parakeet-tdt-v3-gguf b 0.3 s low noise: Ok([Segment { start: 0.0, end: 0.16, text: "Okay." }])
  C80 parakeet-tdt-v3-gguf c 2 s zeros: Ok([])
  C80 whisper-small a 0.3 s zeros: Ok([Segment { start: 0.0, end: 0.3, text: "you" }])
  C80 whisper-small b 0.3 s low noise: Ok([Segment { start: 0.0, end: 0.3, text: "you" }])
  C80 whisper-small c 2 s zeros: Ok([Segment { start: 0.0, end: 2.0, text: "you" }])
  C80 apple-speech a 0.3 s zeros: Ok([])
  C80 apple-speech c 2 s zeros: Ok([])
  ```
  No call returned an error. Voz and the ONNX models were not tested.
- experiment: done (above)

### C70: A failure in the AC53 meeting-chunk test aborts the whole test binary and hides every other result
- prosecutor: evidence
- class: quality
- where: src-tauri/src/session.rs:1347-1348
- evidence: with the meeting drop turned off, the assert fails while holding the fake app's lock; the fake model's drop then fails on the poisoned lock (`session.rs:612:29: PoisonError`) and Rust aborts: `thread caused non-unwinding panic. aborting.`, `signal: 6, SIGABRT`. Fix: copy `loaded` and `freed` out of the lock before asserting.
- experiment: none
