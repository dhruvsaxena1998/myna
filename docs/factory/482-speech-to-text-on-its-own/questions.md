## Open

### Q3: Does a meeting on a different local model run on the speech thread too?

**Blocking:** no — it keeps today's behaviour for that slot, and moving it later is one call site.

The issue says the thread does "voice typing's" model work, and that a different meeting model "loads in the meeting slot, as today". Q1's option (a) says "meeting chunks all go through it".

- (a) No. Only the dictation slot's work (dictations, and meeting chunks on the dictation model) runs on the speech thread. A different meeting model stays on the meeting's own thread, as today, so a dictation never waits for its chunk.
- (b) Yes. Every local speech-to-text run goes through the one thread. A dictation then waits for the chunk in progress of a meeting on another model, which it does not today.

Recommendation: (a). It is what the issue's text says, and (b) can make a dictation wait on a slow meeting model.

### Q4: How long after launch does the load start?

**Blocking:** no — a default, and a later change is one number.

The issue says "a few seconds after launch".

- (a) 3 s.
- (b) 5 s.

Recommendation: (a). The load is off the main thread, so it only needs to stay clear of the first window opening.

### Q5: What happens to the model after a warm-up fails?

**Blocking:** no — the user sees the same result either way in the cases the issue lists, and a later change is a few lines.

The issue says a failed warm-up is logged and the dictation still gives its text. Job 490 (Q28) found that a failed run can leave a Metal model broken until it is made again.

- (a) Log it, make the model once more without a second warm-up, and keep that one.
- (b) Log it and keep the model as it is. If it is broken, the next dictation fails with its error and the one after loads again.

Recommendation: (a). The dictation that follows gets a model that has not failed, at the cost of one more load only when a warm-up fails.

### Q6: What does the text under "Unload model when idle" say?

**Blocking:** no — wording only, and a later change is one string.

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

### Q2: Who measures the first dictation with and without the warm-up?

**Answer:** (a), the builder measures on the real GGUF Parakeet v3 file; numbers go in the PR body. (user)

- (a) The builder: a test run on the real GGUF Parakeet v3 file, timing a fresh load, then speech-to-text of the same clip with and without the warm-up first. Numbers go in the PR body.
- (b) You, in the running app, from the trace's step times.

Recommendation: (a). It needs no manual step, and the same `Transcriber` code runs.
