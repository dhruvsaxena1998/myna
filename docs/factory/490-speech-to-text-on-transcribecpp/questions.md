## Open

## Answered

### Q12: Retry a piece that fails?

**Answer:** Yes. When the model fails on one piece of the cut, the wrapper transcribes that piece once more. When the retry fails too, the whole call fails with the error, as AC35 says. (user)

A failed piece loses up to 30 s of text. One retry covers a passing error, such as the GPU being busy. A second failure is a real fault, and the call fails as a failed call does today.

### Q13: Measure Desert Ant Voz on the same clips

**Answer:** Yes. Run the Q6 measurement on Desert Ant Voz too, next to GGUF v3 and ONNX v3: speed, dropped stretches whole and cut at 30 s. The result goes to `research/long-clip-drops.md`. It informs the spec and does not block enrich. (user)

Voz is the same Parakeet v3 weights on the Neural Engine. Q7 puts the cut in front of it either way; the numbers show whether Voz drops text on long clips and how fast it is against the two other setups.

### Q8: Which model does a user with ONNX Parakeet v3 and no saved pick get after the update?

**Answer:** (a) With no saved pick, an ONNX Parakeet model on disk is used before Apple Speech, until the GGUF entry is downloaded. Nothing is written to the database. (user)

Today the rule that picks the model in use (`models.rs`, `list`) takes the saved pick first, then the catalog default when it is downloaded, then Apple Speech, then the catalog default not downloaded. A user who never picked a model and has ONNX Parakeet v3 runs it because it is the default and is downloaded. This job makes the GGUF entry the default. For that user the GGUF entry is not downloaded, so the rule moves on. On macOS 26 and later they get Apple Speech. On an older macOS they get the GGUF entry that is not downloaded, and dictation fails until they download it.

The issue's answer to this was the saved v3 choice on first launch, and Q1 moved it to #503. #491 moves these users to GGUF later. Between this build and those two, the gap is open.

- (a) With no saved pick, an ONNX Parakeet model on disk is used before Apple Speech, until the GGUF entry is downloaded. Nothing is written to the database.
- (b) On the first launch of this build, save `parakeet-tdt-v3` as the pick of a user who has it on disk and never picked. This is the item of #503, brought back into this job.
- (c) Change nothing. These users get Apple Speech, or a failing dictation below macOS 26, until they download the GGUF entry.

Recommendation: (a). The user keeps the model they dictate with, this build stores nothing new, and #491 and #503 can still move them later.

### Q9: What does the cut do when the speech check fails?

**Answer:** (a) Cut every 30 s with no pause search, and write a log line. (user)

The cut finds its pauses with the speech check. The speech check can fail: the bundled model file is missing, or the model does not load. Q7 settles the case with no pause, a cut at 30 s. It does not settle a speech check that returns an error.

- (a) Cut every 30 s with no pause search, and write a log line. Every piece is still at most 30 s. A word at a cut can be split.
- (b) Send the audio whole in one call, and write a log line. This is what happens before this job. A long clip can lose a stretch of text.
- (c) Fail the dictation or the chunk with the error.

Recommendation: (a). It keeps the 30 s limit that stopped the measured drop, and the user gets their text.

A model that fails on one piece makes the whole call fail with that error, as a failed call does today (`spec.md`, AC35). Say so if a partial text should be kept.

### Q10: The id and the names of the two Parakeet v3 rows

**Answer:** (a) Id `parakeet-tdt-v3-gguf`. The GGUF row is named "Parakeet TDT v3". A legacy row gets " (ONNX)" after its name. (user)

The issue gives no id for the GGUF entry. The id is also the folder name in the models folder and the value saved in the database, so it stays as chosen once a release has it. While the ONNX files are on disk, the list shows two Parakeet v3 rows.

- (a) Id `parakeet-tdt-v3-gguf`. The GGUF row is named "Parakeet TDT v3". A legacy row gets " (ONNX)" after its name: "Parakeet TDT v3 (ONNX)", "Parakeet Unified (English) (ONNX)".
- (b) Id `parakeet-tdt-v3-gguf`. Both rows keep the name "Parakeet TDT v3", told apart by size and the Recommended mark.

Recommendation: (a). Two rows with one name can't be told apart in the pill or in Stats for nerds.

### Q11: How close must the speech check's ranges be to the ranges of the `whisper-rs` build?

**Answer:** (a) The same number of ranges, and each start and end within 512 samples (32 ms, one Silero frame) of the recorded value. (user)

The issue asks for the same ranges as before on a fixed clip. `whisper-rs` gives times in hundredths of a second, and transcribe.cpp gives samples, so the two can differ by rounding.

- (a) The same number of ranges, and each start and end within 512 samples (32 ms, one Silero frame) of the recorded value.
- (b) Equal to the sample after rounding to hundredths of a second.

Recommendation: (a). When the ranges differ by more, the builder stops and reports the difference in `build.md`.

### Q7: Which models does the 30 s pause cut apply to?

**Answer:** Every local speech-to-text model, not only GGUF Parakeet. The cut is one wrapper in front of the `Transcriber`: audio longer than 30 s is cut at a pause into pieces of at most 30 s, each piece is transcribed, and the texts are joined, with segment times moved by each piece's start. It applies to dictation and to meeting chunks. It covers Whisper, Desert Ant Voz, Apple Speech, custom models under Advanced and the hidden ONNX Parakeet path. Cloud transcription is not covered. (user)

The owner's reason: a model may drop text on long clips whether or not anyone measured it. Voz is the same Parakeet v3 weights as GGUF v3 and was not measured. With the cut in front of every model, the drop is handled before audio reaches any model. Q6 measured the drop and the fix on GGUF v3 and ONNX v3 only (`research/long-clip-drops.md`).

### Q6: Ship GGUF v3 after reading the two clips that differ most? [superseded by Q7]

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
