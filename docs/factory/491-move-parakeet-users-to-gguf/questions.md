## Open

### Q2: Who counts as a user on ONNX Parakeet v3?

**Blocking:** no — the issue says "a user whose dictation or meeting model is" ONNX v3, and the model in use includes the fallback.

**Taken for the build:** (a) anyone whose dictation or meeting model in use is ONNX v3, saved pick or fallback.

- (a) Anyone whose dictation or meeting model in use is ONNX v3: a saved pick, or no pick and ONNX v3 on disk (the fallback #490 kept, its Q8).
- (b) Only a saved pick of ONNX v3.

Recommendation: (a). Most users never picked a model and got ONNX v3 as the old default, so (b) misses most of them. The code check behind it: `models::list` picks a downloaded default over the ONNX v3 fallback, and the session asks `models::list` at each load (`session.rs:198`). So a user with no pick moves to GGUF as soon as its files are on disk, mid-launch, unless the move holds them on ONNX v3 until the next launch ([Q4](#q4-when-does-the-gguf-model-take-over)).

### Q3: Does the move run once, or on every launch?

**Blocking:** no — only (a) respects a choice the user makes after the move.

**Taken for the build:** (a) once; a later pick of ONNX v3 stays.

After the move, ONNX v3 is still listed in Speech models while its files are there, and the user can pick it again.

- (a) Once. A setting records that the move is done, and a later pick of ONNX v3 stays.
- (b) On every launch where ONNX v3 is in use and GGUF is downloaded.

Recommendation: (a). With the switch at launch ([Q4](#q4-when-does-the-gguf-model-take-over)), (b) would undo the user's pick at every launch.

### Q5: When does the background download start?

**Blocking:** no — a default, and a later change is cheap.

**Taken for the build:** (a) at launch, in the background, after 30 s.

The GGUF Parakeet v3 is 739 MB.

- (a) At launch, in the background, after a short delay.
- (b) After the first dictation of the launch.

Recommendation: (a). It is simpler, and Myna is idle at launch.

The spec takes 30 s for the short delay (`MOVE_DELAY` in design.md). A later change is one constant.

### Q6: How long does Myna keep trying after a failed download?

**Blocking:** no — a default, and a failed try shows nothing.

**Taken for the build:** (a) once per launch, with no limit.

- (a) Once per launch, with no limit, until the move is done, or until ONNX v3 is no longer in use.
- (b) Give up after 3 launches.

Recommendation: (a). A failed try costs nothing the user sees.

With (a), a check that fails keeps the GGUF files and runs again at each later launch with no new download (AC4). On a Mac where the GGUF model never loads, that is one model load of about 739 MB each launch, 30 s in, which the user does not see.

### Q7: Which size does the Delete line name?

**Blocking:** no — wording of one line.

**Taken for the build:** (a) what Delete frees, ONNX Runtime included when nothing else needs it.

The line: "Parakeet v3 now runs on the faster engine. Delete the older version to free <size>?"

- (a) What Delete frees: ONNX v3 (670 MB), and ONNX Runtime (39 MB) too when nothing else needs it.
- (b) The ONNX v3 files only.

Recommendation: (a). The number matches the space the user gets back.

### Q8: Does Delete on the "Older version" row ask first?

**Blocking:** no — a small UI detail, and a later change is one line of the row.

**Taken for the build:** (a) the row's Delete opens the same Keep or Delete step.

Today a row's Remove opens a step with Keep and Delete. After the switch the row's button reads Delete, as the issue has it. The ONNX files can't be downloaded again.

- (a) The row's Delete opens the same Keep or Delete step as Remove does today.
- (b) The row's Delete removes the files at once.

Recommendation: (a). The files can't come back, and the step is already there. The line at the top needs no second step: its two buttons are the question.

### Q9: Which lists show the line?

**Blocking:** no — a small UI detail, and a later change is cheap.

**Taken for the build:** (a) both lists.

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

### Q10: What if the background step can't write `started`?

**Answer:** It asks for no download, and logs the error. The next launch tries again. (enrich)

The spec's failure model says a failed database write leaves the state where it was so nothing switches. In the background step, a download that went ahead after a failed write would land the GGUF files with no state, and `list` would then switch a user with no saved pick during the launch (*Must never happen* 2). AC2 now has this case, and design.md piece 3 and *One source and the order of writes* say so.

### Q11: Is an unknown state the same as no state?

**Answer:** For reading, yes: it is not held and gives no offer. For writing, no: no step writes over it, since a newer Myna wrote it. (enrich)

design.md said an unknown value "reads as no row", while AC2 and AC11 say the steps leave it alone. Read as no row, the background step would have written `started` over a newer build's value. AC27 and design.md *The state* now keep the two apart.

### Q12: Does onboarding's list show the line?

**Answer:** No. Only the two speech-to-text lists of Settings show the line and the "Older version" row, as the spec says. When `model_moves` fails, the list reads as today. (enrich)

`ModelList.svelte` also draws onboarding's speech-to-text list (`src/routes/onboarding/+page.svelte`), so a rule keyed on the task alone would show the line there. AC18 and design.md *Rules* now say so.

### Q13: Which write comes first, and which lock is let go?

**Answer:** design.md has a new section, *One source and the order of writes*, with the order of each piece's writes and what a quit between them leaves. The background step lets the database lock go before it calls `model_download`, which takes the same lock. (enrich)

### Q14: Which fault-matrix test covers *Must never happen* 3?

**Answer:** AC14. Its part (a) now also checks that `models::is_installed` is true for ONNX v3 and ONNX Runtime after every event, which is what an older Myna sees, and item 3 links to it. (enrich)

### Q15: Does the offer count ONNX Runtime when it isn't on disk?

**Answer:** No. `frees` adds the ONNX Runtime file only when that file is on disk and no other model needs it. (enrich)
