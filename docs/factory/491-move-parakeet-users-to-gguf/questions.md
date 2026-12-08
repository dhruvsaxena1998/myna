## Open

### Q2: Who counts as a user on ONNX Parakeet v3?

**Blocking:** no — the issue says "a user whose dictation or meeting model is" ONNX v3, and the model in use includes the fallback.

- (a) Anyone whose dictation or meeting model in use is ONNX v3: a saved pick, or no pick and ONNX v3 on disk (the fallback #490 kept, its Q8).
- (b) Only a saved pick of ONNX v3.

Recommendation: (a). Most users never picked a model and got ONNX v3 as the old default, so (b) misses most of them. The code check behind it: `models::list` picks a downloaded default over the ONNX v3 fallback, and the session asks `models::list` at each load (`session.rs:198`). So a user with no pick moves to GGUF as soon as its files are on disk, mid-launch, unless the move holds them on ONNX v3 until the next launch ([Q4](#q4-when-does-the-gguf-model-take-over)).

### Q3: Does the move run once, or on every launch?

**Blocking:** no — only (a) respects a choice the user makes after the move.

After the move, ONNX v3 is still listed in Speech models while its files are there, and the user can pick it again.

- (a) Once. A setting records that the move is done, and a later pick of ONNX v3 stays.
- (b) On every launch where ONNX v3 is in use and GGUF is downloaded.

Recommendation: (a). With the switch at launch ([Q4](#q4-when-does-the-gguf-model-take-over)), (b) would undo the user's pick at every launch.

### Q5: When does the background download start?

**Blocking:** no — a default, and a later change is cheap.

The GGUF Parakeet v3 is 739 MB.

- (a) At launch, in the background, after a short delay.
- (b) After the first dictation of the launch.

Recommendation: (a). It is simpler, and Myna is idle at launch.

### Q6: How long does Myna keep trying after a failed download?

**Blocking:** no — a default, and a failed try shows nothing.

- (a) Once per launch, with no limit, until the move is done, or until ONNX v3 is no longer in use.
- (b) Give up after 3 launches.

Recommendation: (a). A failed try costs nothing the user sees.

### Q7: Which size does the Delete line name?

**Blocking:** no — wording of one line.

The line: "Parakeet v3 now runs on the faster engine. Delete the older version to free <size>?"

- (a) What Delete frees: ONNX v3 (670 MB), and ONNX Runtime (39 MB) too when nothing else needs it.
- (b) The ONNX v3 files only.

Recommendation: (a). The number matches the space the user gets back.

### Q8: Does Delete on the "Older version" row ask first?

**Blocking:** no — a small UI detail, and a later change is one line of the row.

Today a row's Remove opens a step with Keep and Delete. After the switch the row's button reads Delete, as the issue has it. The ONNX files can't be downloaded again.

- (a) The row's Delete opens the same Keep or Delete step as Remove does today.
- (b) The row's Delete removes the files at once.

Recommendation: (a). The files can't come back, and the step is already there. The line at the top needs no second step: its two buttons are the question.

### Q9: Which lists show the line?

**Blocking:** no — a small UI detail, and a later change is cheap.

The issue says "the top of Settings › Speech models". Settings has two speech-to-text lists, one for voice typing and one for meeting notes, and both list the same models.

- (a) Both lists. A choice in one closes the line in both.
- (b) The voice typing list only.

Recommendation: (a). A user who has ONNX v3 only for meeting notes opens the meeting notes list.

## Answered

### Q1: What happens to a user on ONNX Parakeet Unified (English)?

**Answer:** Unified users move to GGUF Parakeet Unified (English) in the same release as v3 users, with the same rules: they keep ONNX until the GGUF one is downloaded and checked, and switch on the next launch. No feature of the move to ggml ships in a release unfinished, so the GGUF Unified model (#503) is in that release too. This job builds the move for a pair of models, ONNX to GGUF, and ships the Parakeet v3 pair; #503 adds the Unified pair to the same move. (user)

There is no GGUF Parakeet Unified (English) yet: #490 cut it to #503. Parakeet Unified (English) on ONNX is 2.5 GB.

- (a) Leave them on ONNX. #503 moves them once a GGUF Unified exists, and this job covers Parakeet v3 only.
- (b) Move them to GGUF Parakeet v3 (multilingual, 739 MB) now.
- (c) Do #503 first, then move both in this job.

Recommendation: (a). (b) swaps a model the user chose for another one that may be worse in English, with no prompt.

### Q4: When does the GGUF model take over?

**Answer:** On the first launch after the GGUF download is done and checked. During the launch that downloads it, dictation and meeting write-ups keep running on ONNX v3. (user)

The user asked how an update reaches a Mac. In Auto mode the update downloads in the background, and it installs only on Restart (`update_restart`, which waits for a dictation to end). So a user runs the old build until they restart, and the new build starts clean. The GGUF download can start only in the new build, since the old one doesn't know the GGUF model. Switching on a later launch means a model is never swapped while it is loaded or in use, and it fits #482, which loads the model at launch. The cost: the user stays on the slower engine until Myna next launches, which can be days.

Options were: (a) switch at once, and a run under way finishes on ONNX; (b) switch on the next launch. The user chose (b).
