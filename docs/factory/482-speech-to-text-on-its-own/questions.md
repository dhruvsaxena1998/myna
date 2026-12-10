## Open

### Q3: Does a meeting on a different local model run on the speech thread too?

**Blocking:** no — it keeps today's behaviour for that slot, and moving it later is one call site.

**Taken for the build:** (a) No. Only the dictation slot's work runs on the speech thread; a different meeting model stays on the meeting's own thread.

The issue says the thread does "voice typing's" model work, and that a different meeting model "loads in the meeting slot, as today". Q1's option (a) says "meeting chunks all go through it".

- (a) No. Only the dictation slot's work (dictations, and meeting chunks on the dictation model) runs on the speech thread. A different meeting model stays on the meeting's own thread, as today, so a dictation never waits for its chunk.
- (b) Yes. Every local speech-to-text run goes through the one thread. A dictation then waits for the chunk in progress of a meeting on another model, which it does not today.

Recommendation: (a). It is what the issue's text says, and (b) can make a dictation wait on a slow meeting model.

### Q4: How long after launch does the load start?

**Blocking:** no — a default, and a later change is one number.

**Taken for the build:** (a) 3 s.

The issue says "a few seconds after launch".

- (a) 3 s.
- (b) 5 s.

Recommendation: (a). The load is off the main thread, so it only needs to stay clear of the first window opening.

### Q5: What happens to the model after a warm-up fails?

**Blocking:** no — the user sees the same result either way in the cases the issue lists, and a later change is a few lines.

**Taken for the build:** (a) Log it, make the model once more without a second warm-up, and keep that one.

The issue says a failed warm-up is logged and the dictation still gives its text. Job 490 (Q28) found that a failed run can leave a Metal model broken until it is made again.

- (a) Log it, make the model once more without a second warm-up, and keep that one.
- (b) Log it and keep the model as it is. If it is broken, the next dictation fails with its error and the one after loads again.

Recommendation: (a). The dictation that follows gets a model that has not failed, at the cost of one more load only when a warm-up fails.

### Q6: What does the text under "Unload model when idle" say?

**Blocking:** no — wording only, and a later change is one string.

**Taken for the build:** (a) "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds."

Today: "Loading it again takes a few seconds." The issue asks that the text says what Never costs: memory and battery.

- (a) "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds."
- (b) "Never is fastest. Pick a time to save memory and battery."

Recommendation: (a). It names both sides of the trade and keeps today's sentence.

## Answered

### Q1: One long-lived speech thread, or the fast priority on the threads we already start?

**Answer:** (a), as Hex does it: speech-to-text runs on its own long-lived thread at the user-interactive priority (Hex `parakeet.rs:848-860`). (user)

The issue asks for one long-lived thread that does every load, warm-up and speech-to-text run. Today `session.rs` starts a short thread for each load (on key press), each stop and each unload timer, and meeting chunks run on the meeting's own thread. The speed gain comes from two things: the user-interactive priority, and the model already being loaded and warm. Neither needs one thread.

- (a) One long-lived thread with a job queue, as the issue says. Load, warm-up, dictation and meeting chunks all go through it. A large rewrite of `session.rs` and the meeting path.
- (b) Keep today's threads. Each thread that loads or runs the model sets the user-interactive priority first. The launch load, the warm-up after each load and the 60 s re-warm are added in `Session::load` and `start`. A small change.

Recommendation: (b). Same speed, much smaller change, and the slot locks already keep runs one at a time.

### Q7: Log lines are checked by reading, not by a test

**Answer:** AC8, AC9 and AC18 now assert only what the fake Mac sees, and the new AC30 checks the `eprintln!` lines by reading. AC9 asserts the model's "failed" event in place of the log line. (enrich)

The three criteria were tagged `[test]` and said a failure "is logged" or "logs no error". The design logs with `eprintln!`, which a test can't see, so those parts had no pass or fail.

### Q8: The calls from `lib.rs` and `meeting_session::Mac` are checked by reading

**Answer:** New AC31 checks by reading that `model_select`, the download thread and `Mac::idle` make the calls. The onboarding check moves from `setup` into `Session::launch_load` (design rule 13), so AC6 and AC8 test it. (enrich)

AC11 and AC22 are tests on `Session` with the fake Mac. Nothing checked that the app calls what they test. AC8 was a test of a check the design put in `setup`, which no test reaches.

### Q9: The panic promise of *Must never happen* 1 gets a criterion

**Answer:** New AC32: a panic in the fake transcriber ends that dictation and the next on an Error pill, never on Writing. (enrich)

Item 1 promised it and design rule 3 builds it, but no criterion tested it.

### Q10: No warm-up in the meeting slot

**Answer:** Design rule 8 now warms loads into the dictation slot only. The meeting slot loads as today. (enrich)

The design warmed both slots. The issue says a different meeting model "loads in the meeting slot, as today", AC12 names the dictation slot only, and no criterion asks for a warm-up there. It also keeps the meeting-slot tests of job 490 as they are.

### Q11: Where a change of the dictation model takes effect

**Answer:** `design.md` has a new *One source* section: the database pick is the source, the write order is database then `preload`, and every use of the slot reads the pick again. (enrich)

The pick is in the database and the loaded model's id is in memory. The code already reads the pick on every use (`active_stt`, then `load`); the design did not say so.

### Q12: Wording made exact

**Answer:** AC5 says 3 s (Q4's recommended option) in place of "a few seconds". A test sets its own test second. AC29 names the README line. The design says that existing tests' call counts change with the warm-up, and that `busy()` is true during a launch load and a warm-up. (enrich)

With a fixed 1 ms test second, AC7 would sleep 3.6 s and AC15's 60 ms window would be flaky.

### Q2: Who measures the first dictation with and without the warm-up?

**Answer:** (a), the builder measures on the real GGUF Parakeet v3 file; numbers go in the PR body. (user)

- (a) The builder: a test run on the real GGUF Parakeet v3 file, timing a fresh load, then speech-to-text of the same clip with and without the warm-up first. Numbers go in the PR body.
- (b) You, in the running app, from the trace's step times.

Recommendation: (a). It needs no manual step, and the same `Transcriber` code runs.

### Q13: Preload when "Unload model when idle" is "Right after each use" (trial 1, C11)
**Answer:** (a) No preload when the saved time is 0: the launch load, the pick and the download skip it, and AC6 gets that exception (user)

With the saved time at 0, a preload loads and warms the model and then frees it at once. That is a few seconds of CPU at every launch, pick and download, for a user who asked not to keep the model in memory.

### Q14: Restart to update while the model loads (trial 1, C12)
**Answer:** (a) Only a recording, or a dictation already let go and still being turned into text, blocks the restart; a load or warm-up does not (user)

Before this answer, `busy()` read the slot lock, so a launch load showed "Finish recording first" with nothing recording. This answer replaces design.md item 5's choice that the update counts a load as a dictation.

### Q15: The recurring C4/C21 charge: diagnose first, or take the judge's fix? (trial 2)
**Answer:** Skip the diagnosis and build round 3 with the judge's fix (user, `/factory approve 482` after being offered "skip it")

C21 is the half of C4 that round 2 didn't fix, so the factory started a fault-matrix diagnosis. Its `cargo test` run hung for almost 14 hours with no result, and was stopped. The judge's fix for C21 is one line: `deleted` also preloads when the unload time is Never. Round 3 also has to find out whether that hang came from a mistake in the test or from a real stall in the product.
