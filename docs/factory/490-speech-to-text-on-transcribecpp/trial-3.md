---
tier: high
blocking: []
charges:
  C80: acquitted
  C70: guilty
---
## Verdict

Tier high. No blocking charges. Trial 2's C1, C2 and C4 are closed. C70 (quality) is guilty and was fixed after the ruling: `FakeModel::drop` takes a poisoned lock (`unwrap_or_else(|e| e.into_inner())`). With the meeting drop turned off, the AC53 meeting test now fails with a summary (`111 passed; 1 failed`, panicked at `session.rs:1349`) instead of aborting the binary; restored, `cargo test --lib` gives 627 passed, 0 failed, 12 ignored.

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

## Rebuttal

- **C80:** P4. AC53 (spec.md:132) pins the trigger as any failed run, with no error kind; Q28 (questions.md:7) chose it; `session.rs:329-333` and `409-413` clear the slot on any `Err`, matching that wording. The charge's own experiment shows every silent or short input to GGUF Parakeet, Whisper small and Apple Speech returned `Ok`, so the case was not observed. When it fires, the cost is a reload, which Q28 accepted; the pick is not marked broken (design.md:30). Unverified: Voz and the ONNX models on silent audio.
- **C70:** no rebuttal. `session.rs:1347-1348` asserts on a guard that lives through the assert, which fits the `PoisonError` at `session.rs:612` and the SIGABRT. It matters only when the test fails. The dictation test at `session.rs:1327-1331` has the same pattern.

## Ruling

Judge agent, verbatim.

### C1: closed
- reason: `a_model_that_fails_to_load_sends_its_failed_state_with_the_error` bites, and the event is sent in `Session::load` under the slot lock (callers at session.rs:270, 320-321, 406), so P6 holds.
- fix: none

### C2: closed
- reason: the new leg goes red under mutation R4 (Verify: red at download.rs:353).
- fix: none

### C4: closed
- reason: under the mutation `freed` is empty. Restored, the slot reloads (`loaded ["apple-speech", "apple-speech"]`, session.rs:1331) and both meeting slots do the same (1347-1348). The race test (4 threads, three runs) showed no panic, no deadlock and one model in the slot. The lost call where Metal fails is what Q28 (questions.md:5-9) accepted.
- fix: none

### C80: acquitted
- reason: AC53 (spec.md:132) and Q28 make any failed run the trigger, and session.rs:330-332 and 410-412 match that wording (P4). The charge's own experiment found no error on silent or short audio from GGUF Parakeet, Whisper small or Apple Speech, so the harm it describes was never seen.
- fix: none

### C70: guilty
- reason: the cause is session.rs:1347-1348 (and 1328, 1331). `assert_eq!(mac.0.lock().unwrap()...)` holds the guard while it panics, which poisons the lock. Then `FakeModel::drop` (session.rs:612) unwraps the poisoned lock while the stack unwinds, and Rust aborts (observed: `non-unwinding panic`, SIGABRT). This only happens when the test fails.
- fix: copy `loaded` and `freed` out of the lock before each assert in both AC53 tests, or make `FakeModel::drop` use `lock().unwrap_or_else(|e| e.into_inner())`.

### Remarks
- C80: nobody has checked Voz or the ONNX models on silent audio. If one of them returns `Err` on silence, every quiet dictation reloads it. That costs time but does no harm to correctness.

### Precedents

P4 applied by the acquittal of C80 (hit counted). No new precedent.

## Retro

### R11: A test fake whose `Drop` takes a lock uses `lock().unwrap_or_else(|e| e.into_inner())`, so a failing assert that held the lock can't abort the test binary
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: an `unwrap()` on a poisoned lock during unwinding is a panic in a panic, which aborts every test and hides their results
- from: C70
- decision: pending
