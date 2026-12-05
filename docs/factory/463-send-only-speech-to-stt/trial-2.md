---
tier: high
blocking: [C200]
charges:
  C1: acquitted
  C140: acquitted
  C60: acquitted
  C200: guilty
  C210: guilty
  C211: guilty
---
## Verdict

High tier. Blocking: C200. C211 went to the owner as a spec change (Q26, option a).

- C200: the wiki said a lone short word is missed at "about -30 dB"; the real check already misses it at -25 dB.

The round 1 blockers C1, C140 and C60 are fixed (acquitted). C210 is quality: a comment claimed the panic handling holds in release builds, which abort.

## Tier

High, as in trial 1. Retrial: steps 4 to 7 on the round 1 blocking charges and the diff of build rounds 2 and 3 (`2019fb5..1ae6a4c`).

Panel: Evidence, correctness, standards. Standards filed no charges.

## Testimony

Author witness: `build.md`, *Round 2* and *Round 3*, `### Oath`. No fresh witness in a retrial.

## Charges

### Round 1 blocking charges, re-examined

### C1: a panic in one upload worker hangs the write-up forever, holding the `job` lock
- evidence (Evidence, round 2): with `catch_unwind` removed, the C1 test times out at 10 s; restored, it passes. `Meetings::send` made to panic on chunk 2: the write-up ended at once with `Err("Transcription incomplete (3 of 4): Myna crashed sending chunk 2")`, the `job` lock was free and not poisoned, `endpoint.json` kept the 3 finished chunks.
- correctness (reading): the fix answers the round 1 ruling.

### C140: the AC42 test can't fail (`None < Some`)
- evidence (Evidence, round 2): with the in-loop `report(checked - waiting)` removed, the AC42 test fails with "progress above 0".
- correctness (reading): both positions are unwrapped with `.expect`.

### C60: the bundled VAD model isn't pinned to its SHA-256 (owner ruled it blocks, Q23)
- evidence (Evidence, round 2): one byte flipped in the model makes the AC26 test fail with a hash mismatch; the hash matches build.md.

### New charges

### C200: the wiki says a lone short word is missed at "about -30 dB", but the check already misses it at -25 dB
- prosecutor: evidence
- class: correctness
- where: docs/wiki/product/stories/05-meeting-capture.md:20
- evidence: The page says "a lone short word much quieter than speech (about -30 dB) is missed". With the AC49 test's gain changed: -20, -21, -22, -23 and -24 dB pass; -25 dB and -30 dB give `the word was missed: []`. The cliff is between -24 and -25 dB, 5 dB louder than the page says. Its decision line 52 ("Why not a lower threshold so the word passes at -30 dB too") reads as if everything above -30 dB passes. Low weight: the fix is wording ("at about -25 dB and quieter"), or an assert at -25 dB in the AC49 test so the limit is pinned.
- experiment: none
### C210: In release builds the `catch_unwind` around the upload does nothing: `panic = "abort"` ends the app at the panic, so the new comment and the "Myna crashed sending chunk n" answer describe something a shipped Myna never does
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting.rs:661-662 (with src-tauri/Cargo.toml:62)
- evidence: reading. `[profile.release]` sets `panic = "abort"`. Under abort, `catch_unwind` never returns Err: the process aborts inside `send`. So in the installed app, a panicking upload kills Myna mid-write-up (the meeting stays `transcribing` until `resume` at the next launch). That is the same as before #463, and the C1 hang could only happen in dev and test builds. The fix is right for those builds and answers C1. But the comment "A panic answers its chunk too: the write-up waits for every answer" reads as a guarantee for users, and the error string can never reach a meeting page. No behaviour is wrong. The record overstates what the fix does.
- experiment: none. Optional: build `--release` with `if n == 1 { panic!() }` in `Meetings::send` and confirm the process aborts rather than writing `Myna crashed sending chunk 1` into the failure.

### C211: The second sentence of AC49 ("the same word at -30 dB is missed") has no test, yet verify.md marks AC49 proved
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting.rs:3073 (`a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough`); docs/factory/463-send-only-speech-to-stt/spec.md:112
- evidence: reading. AC49 is a `[test]` row with two parts: the word is found at -20 dB, and it is missed at -30 dB, "a known limit". The test asserts only the -20 dB part. The -30 dB part is a comment. build.md Round 3 point 2 gives the reason: asserting the miss would lock in a limit. That is defensible, but then the row isn't proved as written. Either the spec row should say the -30 dB miss is recorded, not tested, or verify.md should mark AC49 as proved in part.
- experiment: none
- spec-change: yes

Charge count: 2 (C210, C211). Neither is a correctness defect in behaviour.

## Rebuttals

- C1, C140, C60: no rebuttal needed; the evidence above is the builder's answer.
- C200: no rebuttal.
- C210: no rebuttal. build.md Round 2 oath, question 3, already says release builds use `panic = "abort"`, so `catch_unwind` does nothing there and the hang was in dev and test builds.
- C211: build.md Round 3 gives the builder's reason for not asserting the -30 dB miss (see the file). No test evidence.

## Rulings

### Round 1 charges

C1: acquitted
- why: fixed. meeting.rs:662 runs `send` under `catch_unwind` and answers a panic with `Err("Myna crashed sending chunk {n}")`, so `work` gets an answer for every chunk. The test `an_upload_that_panics_answers_its_chunk_and_the_others_go_on` (meeting.rs:3112) times out at 10 s without the `catch_unwind` and passes with it. The `send` panic experiment ended at once with the lock free and the 3 finished chunks kept. This holds in dev and test builds. Release builds abort on a panic (C210).
- next: none

C140: acquitted
- why: fixed. meeting.rs:3339-3340 unwraps both positions with `.expect`, and the evidence shows the test fails with "progress above 0" when the in-loop `report(checked - waiting)` is removed.
- next: none

C60: acquitted
- why: fixed. vad.rs:98 asserts the model's SHA-256 is `29940d98…a2cf`, and the evidence shows a one-byte flip fails the test with a hash mismatch. This answers the owner's Q23 ruling.
- next: none

### New charges

C200: guilty
- why: the gain sweep in the AC49 test misses the word at -25 dB (`the word was missed: []`) and passes from -20 to -24 dB. The wiki says a lone short word is missed at "about -30 dB" (05-meeting-capture.md:20), and the decision at line 52 reads as if the word passes at any level above -30 dB. AGENTS.md (*Shipping*) makes a wrong wiki page block. There is no rebuttal.
- next: reword line 20 to "at about -25 dB and quieter", and line 52 to match, citing the sweep. The spec's statement (missed at -30 dB) stays true, so the spec doesn't change.

C210: guilty
- why: Cargo.toml:62 sets `panic = "abort"`, and under abort `catch_unwind` never catches, so the comment at meeting.rs:661 ("A panic answers its chunk too") doesn't hold in a shipped build. The rebuttal agrees (build.md Round 2, oath 3). No behaviour is wrong. The record overstates what the fix does. Class quality: this doesn't block.
- next: make the comment say this is for dev and test builds, and that a release build aborts and `resume` picks up the meeting at the next launch. One line.

C211: guilty, escalated
- why: spec.md:112 makes AC49 a `[test]` row that includes "the same word at -30 dB is missed", the owner's Q24 answer asks for "a test with a lone short word at -30 dB", and the test (meeting.rs:3073-3087) asserts only the -20 dB case. verify.md:14 still marks AC49 `pass`. build.md Round 3 point 2 gives the builder's reason, but no evidence. The charge carries `spec-change: yes`, so it goes to the user.
- next: the user picks one. (a) Assert the -30 dB miss in the test (or at -25 dB, which also pins C200's limit). AC49 is then proved as written and the spec doesn't change. A later threshold change that gets the word back updates the assert along with AC49. (b) Reword AC49 so the -30 dB miss is recorded, not tested, and have verify.md say so. Recommended: (a). It is one assert and matches what the owner asked for in Q24.
- spec-change: yes

### Remarks
- C200 and C211 overlap: an assert at -25 dB in the AC49 test settles C211 under (a) and pins the limit that C200's wiki fix states.

### Owner's ruling on the escalation

- C211: option (a), the AC49 test asserts the miss at -25 dB (Q26).

## Retro

None. C210 (a comment that claims more than the code does) is covered by R10, proposed in trial 1.
