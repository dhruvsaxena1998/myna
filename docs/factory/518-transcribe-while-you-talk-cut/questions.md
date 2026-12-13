## Open

## Answered

### Q8: The switch's help text, while the pill shows no words yet

**Answer:** Keep it simple, in the words of the switch's name: the description is "Transcribes while you talk." It makes no promise about the pill, so #517 needn't change it. (user)

**Blocking:** no — wording only, and a later change is one string.

The issue's help text is "Shows your words in the pill as you talk, and adds them faster when you let go." This slice sends the words to the pill but doesn't draw them; #517 does. Until #517 ships, the first half isn't true.

- (a) "Adds your words faster when you let go." #517 changes it to the issue's text when the pill draws the words.
- (b) The issue's text now.

Recommendation: (a). The help text says what the switch does in this build.

### Q7: Do the 20 s and 30 s limits count from a chunk's start or from its first speech?

**Answer:** (a) The 20 s and the 30 s count from the chunk's first speech. Recommendation taken. (user)

**Blocking:** no — it changes only where a cut falls after a long silence, and the change is one line in the cut.

A stretch with no speech joins the next chunk, so a chunk can start with a long silence. Say you hold the key, think for 25 s, then talk for 12 s with no pause:

- (a) The limits count from the chunk's first speech. The chunk is the 25 s of silence plus the 12 s of speech, and it ends at the first pause after the speech. A chunk over 30 s still reaches the model in pieces of at most 30 s, because the loaded model sits behind today's cut (`runtime.rs:148`).
- (b) The limits count from the chunk's start. The chunk is past 20 s when the speech starts, so it looks for the first pause up to 30 s, and cuts hard inside the speech at 30 s, 5 s after the speech began.

Recommendation: (a). With (b), a silence before you talk leads to the cut inside speech that Q6 asked to avoid.

### Q5: Today's path already cuts long audio at 30 s

**Answer:** (c) Rewrite #519 as the Q6 change to today's cut: past 30 s with no pause, look on for the first pause, up to 40 s. The spec calls the fallback "today's path: the cut at pauses of at most 30 s" and drops the issue's claim that it loses sentences. (user)

Since #490 (2026-12-08), Myna cuts audio over 30 s at pauses into pieces of at most 30 s before Parakeet GGUF reads it (`runtime::with_cut`). The measurement's "one go" fed the whole 5:40 to the model in one call. That isn't what the app does, so "today's path drops a sentence" may not be true for the app. #519 ("cut long dictations at pauses at release") may already be done.

- (a) Keep the design. The spec calls the fallback "today's path (cut at 30 s pauses)", not "one go", and drops the claim that it loses sentences. The real-model test measures both paths as the app runs them. I comment on #519 that #490 may already cover it.
- (b) Keep the issue's wording.

Recommendation: (a). The pack must describe the code as it is. The real-model test settles the accuracy question with numbers.

**Probe, 2026-12-13** ([research/todays-cut-on-the-long-recording.md](research/todays-cut-on-the-long-recording.md)): on the 5:40 recording, the app's path (14 pieces cut at pauses, 15.8 to 29.1 s) keeps the 2:00 sentence and waits 5.4 s; one call drops it and waits 6.1 s. So today's path loses no sentence here, and the gain of this job is the wait. The options after the probe:

- (a) The spec calls the fallback "today's path: the cut at pauses of at most 30 s", and says it keeps the sentence on this recording. The issue's "one go drops a sentence" goes from the spec. I close #519 as done by #490, with a comment that links the probe.
- (b) As (a), but #519 stays open.

Recommendation: (a). #519 asks for exactly what #490 built, and the probe shows it working on the recording #519 was filed for.

After Q6 (the owner asked to never cut mid-word), a third option:

- (c) Rewrite #519 as the change to today's cut that Q6 settles: never cut inside speech at 30 s, look on for the next pause. The spec still calls the fallback "today's path: the cut at pauses of at most 30 s".

Recommendation now: (c), when Q6 is (a). #519's old premise is gone, and its number already sits in the plan for long dictations with the switch off.

### Q6: Never cut in the middle of speech

**Answer:** (a) At the cap with no pause, look on for the first pause, up to a hard limit, and cut hard only there. Chunks: past 20 s, up to 30 s, in slice 1. Today's cut: past 30 s, up to 40 s, in #519. Recommendation taken. (user)

The owner asked: cut only at a pause, never mid-word, even past the cap. Both cuts already look for a pause first. A pause is any gap of 140 ms or more between the speech check's ranges (`vad.rs:16`). A cut lands inside speech only when there is no such gap at all:

- Today's cut (#490, `runtime::pieces`): the longest pause 15 to 30 s into the piece, else 5 to 30 s, else a hard cut at 30 s. On the 5:40 recording, all 13 cuts fell in pauses, and the longest piece was 29.1 s.
- This job's chunk cut (the issue): the first 0.6 s pause after 2 s, else at 20 s the longest pause in the last 10 s, else a hard cut at 20 s.

So a hard cut needs 25 s (today) or 10 s (chunks) with no 140 ms gap. People breathe, so this happens with steady noise the speech check hears as speech (TV, music, a café), not with someone talking fast.

Not unlimited: #490's research (`research/long-clip-drops.md`) saw GGUF Parakeet drop 29 words from a 48 s clip in one call. The longer the piece, the higher the risk.

- (a) At the cap with no pause, look on for the first pause, up to a hard limit, and cut hard only there. Chunks: past 20 s, up to 30 s. Today's cut: past 30 s, up to 40 s. The chunk rule goes in slice 1. Today's cut changes in #519 (Q5 (c)).
- (b) Keep the caps as they are: a hard cut is rare, and only in steady noise.

Recommendation: (a). It costs no model time (the same audio is read either way, and the pauses are already found). The only cost: in a long run with no pause, a chunk's text reaches the pill up to 10 s later, and a last chunk of up to 30 s takes about 0.45 s at release, not 0.3 s.

### Q1: The goal, in my words

**Answer:** Corrected by the owner: with Parakeet TDT v3 GGUF active and the new switch on (on by default), a dictation of any length pastes about as soon after the release as a short one, and it never loses words it heard. While the key is held, Myna sends out the text of each finished chunk as data, so the pill rework (#517) can show it; drawing it in the pill is not this job. (user)


- **Goal:** with Parakeet TDT v3 GGUF active and a new switch on (on by default), a dictation of any length pastes about as soon after the release as a short one, and it never loses words it heard. The pill shows the finished text while the key is held.
- **Problem:** today Myna transcribes only after the release, so the wait grows with the length of the recording: about 3 s after a 3-minute dictation. Until the end, the pill shows only Listening, so the user can't see if Myna hears them.
- **Not asked:** meetings (#515), true streaming (#267), the switch on other models (#516), live text in the app, LLM cleanup during the hold, and long dictations with the switch off (#519).
- **Unsure:** "wait about the same for any length" now includes the release tail (#541, merged today): see Q3.

### Q2: Slice into tickets?

**Answer:** (b) Two slices. Slice 1 (this job) and slice 2 as proposed; slice 3, the lines in the pill, moves into #517. Slice 1 keeps the logic slice 3 needs: the dictation id on `Listening` and the lines event (id, the last three chunk texts, `more`), sent but not drawn. (user) The owner asked why the issue has 40+ stories: most are edge cases of one small change (Esc, a second press, a model change, a cold model, a meeting, each way of starting); the owner sees the change as risky but small to medium.


Every size signal is true. The issue has 40+ stories, so far more than 10 criteria. It changes several features: dictation, the pill, Voice settings, the trace and Stats for nerds. The pill lines need #517, which is still open. The cut and fallback are high risk, and the stats are low risk.

1. **Chunks while you hold the key.** The switch and its model check, the model pinned at the press, one token per dictation, the cut during the hold, the last chunk at release and the joined text. Any chunk that fails, comes back empty with speech heard, or a failed speech check sends the dictation to today's path on the whole recording. Myna waits for queued chunks with no deadline. The trace gets `path`, `reason` and `model_ms`, and Stats for nerds reads `model_ms`. High risk. Blocked by nothing.
2. **A faster fallback, and the real-model test.** The 1.5 s deadline, the fallback at the front of the speech queue, and a rerun of only the chunks with no text, so chunks with text keep it. Also the `#[ignore]` real-model test with the 5:40 fixture. High risk. Blocked by 1.
3. **Lines in the pill.** The lines event, the dictation id on `Listening`, and the card with three lines and the dots. Medium risk. Blocked by 1 and #517.

- (a) These three slices; this job builds slice 1.
- (b) A change to them (merge, split, reorder).
- (c) One job after all.

Recommendation: (a). Slice 1 ships on its own: faster pastes, and today's path catches every failure, so no words are lost. Slice 2 makes the fallback cheaper, and slice 3 waits for the pill rework.

### Q3: The release tail now exists

**Answer:** (a) Keep the tail with the switch on. The tail's audio is part of the last chunk, queued when the tail ends; a press during the tail works as today; `load_ms` and the deadline count from the end of the tail. Recommendation taken. (user)


The issue says "No release tail, that is #483". #483 merged today (#541): after the release, the mic records 250 ms more, up to 650 ms while it still hears speech. A press during the tail ends it, and the old dictation still pastes its own words first.

- (a) Keep the tail with the switch on. The tail's audio is part of the last chunk, which is queued when the tail ends. The wait after release is the tail plus the last chunk, so about 0.35 to 0.95 s on Parakeet. A press during the tail works as today: the old dictation queues its last chunk and pastes first. The trace's `load_ms` and the deadline count from the end of the tail.
- (b) No tail with the switch on: the last chunk is queued at the key-up.

Recommendation: (a). The tail exists to catch the last word, and chunks don't change that risk. Its wait is one every dictation already has.

### Q4: Quit during a chunked dictation

**Answer:** (a) As a quit today: the dictation is lost, nothing pastes, no trace is saved. Recommendation taken. (user)


A quit while the key is held, or while chunks are queued after the release.

- (a) As a quit today: the dictation is lost, nothing pastes, and no trace is saved. Chunk texts live only in memory.
- (b) Save the chunk texts so far to history on quit.

Recommendation: (a). Nothing new is stored, so nothing can be left half-written.
