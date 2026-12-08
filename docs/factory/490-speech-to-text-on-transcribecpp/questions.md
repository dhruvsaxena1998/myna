## Open

## Answered

### Q6: Ship GGUF v3 after reading the two clips that differ most?

**Answer:** (d) Go ahead, and cut any audio longer than 30 s at a pause into pieces of at most 30 s before GGUF Parakeet transcribes it, for dictation and for meeting chunks. A test checks the cut. (user)

The owner chose (b) on 2026-12-08: measure first. The measurement writes `research/long-clip-drops.md`; the answer follows from it.

Result (`research/long-clip-drops.md`): the drop is the same on every run, for both engines. ONNX drops too. On GGUF v3, the one drop (29 words, clip08 whole) came back when the clip was cut at 30 s, and no GGUF cut run dropped a stretch. Two 4 min chunks dropped nothing on GGUF. The sample is small: 5 long inputs.

- (d) Go ahead, and cut any audio longer than 30 s at a pause into pieces of at most 30 s before GGUF Parakeet transcribes it, for dictation and for meeting chunks. A test checks the cut.
- (e) Go ahead with no cut. Dictation clips over 30 s are rare, and meetings showed no drop.

Recommendation: (d). The cut stopped every GGUF drop measured, cost no measurable time, and the app already has the Silero speech check to find the pause.

In the 48.0 s clip of #486 (clip08), GGUF v3 dropped one stretch of about 25 words that ONNX kept. In the 32.1 s clip (clip04, Hindi and English mixed), GGUF v3 kept more words than ONNX. In two short clips (clip06, clip09), ONNX dropped words that GGUF v3 kept.

- (a) Go ahead. A criterion checks that a long clip loses no stretch of text against ONNX on the same audio.
- (b) Measure first: run the 12 clips again on GGUF v3 with long clips cut at 30 s, to see if the drop comes from long single calls.
- (c) Go ahead with no extra check.

Recommendation: (b). It is a short run on the spike branch, and its result decides whether the spec needs a chunk limit for dictation.

The owner plans live dictation text next (#280, #479): chunks transcribed during the hold, cut at pauses. The cut built here is meant to be the base for it.

### Q1: Split the job to cut how much it changes at once?

**Answer:** (a) Split. #490 does the engine swap: transcribe-cpp in, `whisper-rs` out, Whisper, the Silero speech check and GGUF Parakeet v3 on ggml, and GGUF v3 replaces ONNX v3 as the catalog default. The Parakeet Unified English GGUF entry, the recommendation by the Mac's language and the saved v3 choice on first launch go to #503. (user)

The engine swap can't be split, because `whisper-rs` must leave in the same change (#486: two ggml copies in one binary). The recommendation is product behaviour on top of the engine. Splitting it out lowers the number of criteria and keeps a regression traceable to one cause.

### Q2: Read the differing clips before the build?

**Answer:** (a) Read them now, before the spec is written. (user)

The issue asked for the read before the merge. Reading now rules out a build that is thrown away when GGUF reads worse. The result is Q6.

### Q3: What happens when Metal can't start?

**Answer:** (a) Fall back to the CPU backend of transcribe.cpp, with a log line. The dictation still gives its text. (user)

Hex does the same: it falls back to the CPU on a GPU failure (`docs/wiki/research/hex/01-engine-speed.md`).

### Q4: A Whisper model added under Advanced that transcribe.cpp can't load

**Answer:** (a) The row shows the load error, as a bad custom model does today. Nothing is deleted, and the user can pick another model. (user)

### Q5: The meeting notes default

**Answer:** (a) Meeting notes keep following the dictation model unless the user picked one (`models.rs:201`). (user)

One model in memory, which fits the decision on #284 to keep the dictation model loaded.
