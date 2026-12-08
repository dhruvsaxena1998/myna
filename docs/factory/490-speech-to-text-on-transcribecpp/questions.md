## Open

## Answered

### Q28: When a loaded model fails at run time, what does Myna do?

**Answer:** (a) Fix it in this job. When a loaded local model's run fails (after the one retry of a piece), Myna drops it from its slot, so the next dictation or meeting chunk loads it again through Metal, then the CPU. (user)

From trial 2, charge C4: ggml's Metal backend keeps an error state after a failed command buffer until it is created again (`ggml-metal-context.m:271-301, 474-477` in transcribe-cpp-sys 0.5.2), and Myna kept the failed model in its slot, so every later dictation and every remaining meeting chunk failed until the model unloaded. Q3 covered only a failed load. With #482 keeping the model loaded by default, it would never recover. The other option was to leave it to #482. New criterion: AC53.

### Q27: The speech check on transcribe.cpp differs by one Silero frame. Change the limit?

**Answer:** (a) Allow 672 samples, and update the meeting test of the quiet word and the -25 dB line on `docs/wiki/product/stories/05-meeting-capture.md` to what transcribe.cpp finds. (user)

On the AC10 clip, transcribe.cpp gives the same 16 ranges as whisper.cpp. One range end is 576 samples away, and Q11 allows 512. The other 31 starts and ends are within 64 samples. The cause is one Silero frame: whisper.cpp scored it 0.2456, just under the 0.25 that ends speech, and transcribe.cpp scored it 0.4391. The same difference makes the meeting test `a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough` find a word at -25 dB that whisper.cpp missed.

- (a) Allow 672 samples (one frame plus whisper.cpp's rounding to hundredths of a second), and update the meeting test and the -25 dB line on `docs/wiki/product/stories/05-meeting-capture.md` to what transcribe.cpp finds.
- (b) Keep the speech check on whisper.cpp. Not possible: one binary can't hold two copies of ggml (#486).
- (c) Patch transcribe.cpp. Out of scope.

Recommendation: (a). The difference is one frame at the edge of a range, and the new engine hears a quiet word the old one missed.

### Q24: Bring the spec and the design in line with the answers to Q21 to Q23

**Answer:** Done. Q21: AC51 is new, and AC45 and AC48 name it. Q22: AC29 holds a last piece of at least 1 s, and AC30 and AC31 name the moved cut as their one exception. Q23: AC34 is rewritten, AC49 and AC50 are new, and the summary, *Problem*, *What changes*, *Must never happen* item 2, AC47, `design.md` and `context.md` no longer say "every local model". The spec has 52 criteria. (enrich)

The pack was written for Q7 and with Q21 and Q22 open. No criterion was removed, and no id changed.

### Q25: How is a model marked as reading short windows?

**Answer:** By its engine, in one function in `runtime.rs`: yes for `whisper` and `voz`, no for every other engine, the ones the function does not know included. A custom model follows its engine, so a custom Whisper model is not cut and a custom Parakeet model is. Nothing is stored. (enrich)

Q23 says a model added later is cut unless it is marked. `design.md` forbids a new field on `Model`, because custom models save `Model` whole as JSON and a new field would be stored data (`AGENTS.md`, *Compatibility*). `runtime::engine` already gives one name per model, the catalog's and the custom ones. A user cannot mark a custom model: that is in *Out of scope*.

### Q26: Does Whisper still read 30 s windows itself on transcribe.cpp?

**Answer:** Yes. transcribe.cpp 0.5.2 sets the feature `LONG_FORM` for Whisper (`transcribe-cpp-sys-0.5.2/src/arch/whisper/capabilities.cpp`, line 27): the model handles audio longer than its window in one run. AC52 checks it on each catalog Whisper model in the slow tests. (enrich)

Q23 gives whisper.cpp as the reason Whisper is not cut, and this job moves Whisper off whisper.cpp. Were the new engine to read only the first 30 s, a meeting chunk of 4 min would lose text with no error.

### Q23: Does the cut skip a model that already reads short windows?

**Answer:** (b) The wrapper skips a model that reads short windows itself: Desert Ant Voz and Whisper. Every other local model gets the cut: Parakeet GGUF, ONNX Parakeet, custom Parakeet models and Apple Speech. A model added later is cut unless it is marked as reading short windows. (user)

Q13 (`research/long-clip-drops.md`, *Desert Ant Voz*): Voz whole dropped nothing on the 5 long inputs. Cut at 30 s, it lost a stretch it had whole in clip04 (8 words) and in chunk A (6 words). Voz reads 15 s windows inside its Core ML model (`window_seconds` in its `meta.json`). Whisper reads 30 s windows inside whisper.cpp. Parakeet GGUF and ONNX read the whole clip in one call, and that is where the drops were.

- (a) Keep Q7: cut in front of every local model.
- (b) The wrapper skips a model that reads short windows itself: Voz and Whisper. Every other local model gets the cut: Parakeet GGUF, ONNX Parakeet, custom Parakeet models and Apple Speech.
- (c) Cut only Parakeet models.

Recommendation: (b). The cut fixes the models that read the whole clip, and the measurement shows it hurts Voz. A model added later is cut unless it says it reads short windows, so the default stays safe.

### Q21: With no saved pick, does ONNX Parakeet Unified (English) on disk come before Apple Speech too?

**Answer:** (a) Only ONNX `parakeet-tdt-v3` on disk comes before Apple Speech, so nobody's model changes. (user)

Q8 keeps a user on the model they dictate with: ONNX Parakeet v3, which was the catalog default. Its answer says "an ONNX Parakeet model on disk", which also covers `parakeet-unified-en`. A user with only Parakeet Unified (English) on disk and no saved pick does not dictate with it today. They get Apple Speech, or below macOS 26 the error that asks them to download Parakeet v3. The state is rare: a user reaches it by removing the model they had picked.

- (a) Only `parakeet-tdt-v3`. Nobody's model changes with this build. AC45 is written for this.
- (b) Both legacy entries, `parakeet-tdt-v3` first. A user with only Parakeet Unified (English) on disk moves to it from Apple Speech. It hears English only.

Recommendation: (a). It is the user Q8 asked about, and (b) would change the model of a user who never chose Parakeet Unified.

### Q22: How short may the last piece of the cut be?

**Answer:** (b) At least 1 s. When less than 1 s is left after a cut, the cut moves back to 1 s before the end. (user)

A recording of 30.01 s with no pause is cut at 30 s, and the last piece is 0.01 s long. Nobody measured what each local model does with a piece that short. When the model fails on it twice, the whole dictation fails with no text (Q12). The meeting path can already send a short last chunk today (`cuts` in `meeting.rs`), and dictation drops only audio under 0.25 s.

- (a) Any length. The rule stays as Q7 and Q9 give it: a cut at exactly 30 s.
- (b) At least 1 s. When less than 1 s is left after a cut, the cut moves back to 1 s before the end. Every piece is still at most 30 s, and every sample is still sent once. The piece before the last one is then up to 1 s shorter than 30 s, and the cut may fall outside a pause.

Recommendation: (b). A dictation of just over 30 s is common, and a failed last piece would lose all of it. AC29 then also holds "the last piece is at least 1 s", and AC30 and AC31 name the moved cut as their one exception.

### Q14: Bring the spec and the design in line with the answers to Q8 to Q12

**Answer:** Done. Q8: AC45 and AC46 are new, and the rule sits in `models::list` between the installed catalog default and Apple Speech. Q9 and Q12: AC35 is a fault matrix with the cut every 30 s, the one retry and the second failure, and AC32 holds when no call fails. Q10: AC12 names the id and the name, and AC44 is new for the two legacy names. Q11: AC10 gives the limit of 512 samples. The lines that called Q8 and Q9 open are gone from `spec.md`, `design.md` and `context.md`. (enrich)

The spec was written before these answers. A retried piece must not be in the result twice, because that would break *Must never happen* item 2, so AC35 checks that each piece's segments are there once.

### Q15: Does the retry of Q12 cover audio of 30 s or less?

**Answer:** No. Q12 names a piece of the cut, and audio of 30 s or less is not cut. It gets one call, as before this job. (enrich)

`design.md`, *The cut*, says so. AC28 is unchanged.

### Q16: A pause that reaches past 30 s

**Answer:** Only the part of a pause inside the window counts, for its length and for its middle. (enrich)

The rule in `design.md` cut in the middle of the longest pause 15 s to 30 s ahead. A pause from 25 s to 40 s has its middle at 32.5 s, which gives a piece longer than 30 s and breaks AC29.

### Q17: Can a custom Whisper model that failed to load still be picked?

**Answer:** Yes. `spec.md`, *What changes*, said the row "can't be picked". It now says what AC26 and the code do: the row shows the error, the saved pick stays, and each dictation with that model ends with the error until the user picks another. (enrich)

A load that fails during a dictation sends the `failed` state to Settings and stores nothing (`World::transcriber` in `session.rs`). Only a failed check while adding or downloading marks a model as one that can't be picked (`mark_broken`). AC26 was already written this way. Marking the model on a failed load would drop the user's pick without a word and use the default model.

### Q18: Which wiki pages record the cut and the answer to Q8?

**Answer:** `04-dictation.md` and `05-meeting-capture.md` for the cut, and `03-models.md` for Q8. `context.md` names them under *Wiki pages*, and AC47 and AC48 check them. (enrich)

`AGENTS.md`, *Shipping*, asks for the page of each feature whose behaviour changes. `03-models.md` has the decision "With no saved pick, Apple Speech is the model in use until Parakeet TDT v3 is downloaded", which Q8 changes. `04-dictation.md` says a dictation is one model call with no chunking.

### Q19: The test behind "Myna deletes a file that a model on disk still needs"

**Answer:** AC24 is now a fault matrix: Remove keeps ONNX Runtime while a legacy entry is on disk, while a custom ONNX model is on disk, and while a model that needs it is downloading. (enrich)

The item is of class data loss, so it needs a test across its failure states. The states are the ones `download::remove` reads.

### Q20: Two notes the design lacked

**Answer:** `design.md` now says where the model in use is decided (`models::list`, with no second copy stored), and that the cut's speech check only places the cuts and never leaves audio out. (enrich)

A meeting already runs the speech check to send only speech (job 463). The cut runs it again on a chunk longer than 30 s, for the cut points only. *Transcribe again* with the local model still transcribes all audio.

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

### Q11: How close must the speech check's ranges be to the ranges of the `whisper-rs` build? [superseded by Q27]

**Answer:** (a) The same number of ranges, and each start and end within 512 samples (32 ms, one Silero frame) of the recorded value. (user)

The issue asks for the same ranges as before on a fixed clip. `whisper-rs` gives times in hundredths of a second, and transcribe.cpp gives samples, so the two can differ by rounding.

- (a) The same number of ranges, and each start and end within 512 samples (32 ms, one Silero frame) of the recorded value.
- (b) Equal to the sample after rounding to hundredths of a second.

Recommendation: (a). When the ranges differ by more, the builder stops and reports the difference in `build.md`.

### Q7: Which models does the 30 s pause cut apply to? [superseded by Q23]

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
