## Open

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
