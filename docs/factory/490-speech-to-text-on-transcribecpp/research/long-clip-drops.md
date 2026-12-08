# Long clips: does GGUF v3 drop text, and does cutting at 30 s stop it

Question Q6 of job 490. Measured 2026-12-08 on the spike from #486. The clips are real meetings, so this page has counts only, no text.

## Answer

- **Cutting at 30 s stopped the drop.** The 48.0 s clip (clip08) lost one stretch of 29 words on GGUF v3 when run whole. Cut into 2 pieces (25.8 s and 22.2 s), the same setup kept it, plus 40 words in total. Across the 3 clips longer than 30 s, GGUF v3 whole dropped 1 stretch and GGUF v3 cut dropped 0.
- **It is deterministic.** 3 separate runs per setup on the 3 long clips gave byte-identical text each time, for both ONNX v3 int8 and GGUF v3 Q8_0.
- **ONNX drops too.** ONNX v3 whole dropped 10 words in clip04 (32.1 s) and 6 words in one 4 min meeting chunk. The cut text brought the clip04 stretch back. On clip08, ONNX lost 11 words that its whole run had, and 2 stretches (12 and 9 words) that GGUF cut had.
- **At meeting size the drop did not show on GGUF.** Two 4 min chunks (240 s each, 213 s of speech by VAD), the size `CHUNK` in `src-tauri/src/meeting.rs` sends: GGUF v3 whole dropped 0 stretches that ONNX had by pure omission. It had 1 stretch of 5 words that differed in wording, not omitted. ONNX whole dropped 1 stretch (6 words) that GGUF had. With each chunk cut at 30 s, both setups dropped 0.
- So one 48 s clip is the only GGUF drop seen, in 5 long inputs. That is too few to say how often it happens. The cut fixes it in every case measured, and it costs nothing measurable (see timing).

## Table

A dropped stretch is a run of 5 or more consecutive words (lowercase, no punctuation) that the other setup has in the same mode and this one lacks. Alignment is `difflib.SequenceMatcher` on words. "Pure" means the other side has no word at that spot (a true omission). The rest are rewordings or misheard names that happen to span 5 or more words. Cells: stretches (of which pure), longest in words.

| Input | Length | Setup | Words whole | Words cut | Dropped whole | Dropped cut |
|---|---|---|---|---|---|---|
| clip04 | 32.1 s | ONNX v3 | 19 | 30 | 1 (1), 10 | 1 (0), 13 |
| clip04 | 32.1 s | GGUF v3 | 31 | 31 | 0 | 1 (0), 8 |
| clip08 | 48.0 s | ONNX v3 | 123 | 116 | 0 | 2 (2), 12 |
| clip08 | 48.0 s | GGUF v3 | 96 | 137 | 1 (1), 29 | 0 |
| clip12 | 52.8 s | ONNX v3 | 113 | 113 | 0 | 0 |
| clip12 | 52.8 s | GGUF v3 | 113 | 113 | 0 | 0 |
| chunk A | 240 s | ONNX v3 | 653 | 648 | 0 | 0 |
| chunk A | 240 s | GGUF v3 | 662 | 642 | 1 (0), 5 | 0 |
| chunk B | 240 s | ONNX v3 | 650 | 647 | 1 (1), 6 | 1 (0), 28 |
| chunk B | 240 s | GGUF v3 | 672 | 685 | 0 | 0 |

Totals, long clips only (clip04, clip08, clip12): whole 2 pure drops (1 per setup), cut 2 pure drops (both ONNX, clip08). GGUF alone: whole 1, cut 0. 4 min chunks: whole 1 pure (ONNX), cut 0 pure.

Cut against its own whole text, same setup (stretches of 5 or more words, pure in brackets):

| Input | Setup | Whole has, cut lacks | Cut has, whole lacks |
|---|---|---|---|
| clip04 | ONNX v3 | 0 | 2 (1), longest 9 |
| clip04 | GGUF v3 | 0 | 0 |
| clip08 | ONNX v3 | 1 (1), 11 | 0 |
| clip08 | GGUF v3 | 0 | 1 (1), 40 |
| clip12 | both | 0 | 0 |
| chunk A | ONNX v3 | 2 (0), longest 7 | 0 |
| chunk A | GGUF v3 | 1 (1), 7 | 0 |
| chunk B | ONNX v3 | 1 (0), 26 | 1 (1), 6 |
| chunk B | GGUF v3 | 0 | 0 |

The clip04 and chunk B cells with a long non-pure stretch are the aligner merging nearby wording differences, not an omission. In clip04 cut, the differences are names and technical terms heard differently.

## Method

1. Whole clips: clip04, clip08, clip12 (the 3 of 12 longer than 30 s) run 3 times per setup, each a fresh process of the spike's `bench` command. The text per clip was compared by hash across the 3 runs. `bench` runs each clip 5 times inside one run as well. The text kept is the last one.
2. Cut: Silero VAD (Myna's bundled `ggml-silero-v5.1.2.bin`, through the spike's `speech` command) gives speech spans. From the piece start, the cut goes to the middle of the longest pause that lies 15 to 30 s ahead (5 to 30 s if none; a hard cut at 30 s if no pause). Pieces: clip04 2 (19.9, 12.2 s), clip08 2 (25.8, 22.2 s), clip12 3 (22.3, 15.9, 14.6 s). Each piece ran alone. The texts are joined in order with a space.
3. Meeting size: the raw `mic.wav` of 2 meetings (6246 s and 6052 s) was split on 240 s boundaries, as `CHUNK` does. The 240 s window with the most VAD speech was taken from each (213 s of speech both; chunks 23 and 24). Each ran whole, then cut the same way as step 2 (11 pieces each, 3.9 to 29.5 s). The meeting speech spans came from the earlier VAD run in `/tmp/ggml-bench/speech/`.
4. Count: the rule above, in a throwaway script outside the repo (`/tmp/q6tools/`). Not added to `compare.py`.

## Versions

- Spike: branch `spike/ggml-bench-486`, commit d9ba267. transcribe.cpp 0.5.2 (crate `transcribe-cpp`), Metal on Apple M4, macOS 27.0.
- GGUF: `parakeet-tdt-0.6b-v3-Q8_0.gguf`, SHA-256 5859f779...cc7 (matches the spike README). The load log says "full-attention checkpoint; using local attention [256, 256]".
- ONNX: Myna's `parakeet-tdt-v3` int8 model, `parakeet-rs` 0.4.4, the `libonnxruntime.dylib` in Myna's models folder, CPU.

## Timing, for the record

GGUF median per 240 s chunk 4.3 s (55x real time). ONNX 11.2 s (21x). Cut pieces: GGUF 62x to 69x, ONNX 39x to 42x, so cutting does not slow either setup.

## Not measured

- Only 3 clips longer than 30 s and 2 meeting chunks. One GGUF drop in 5 long inputs; the rate is unknown.
- No reference transcript. "Dropped" means the other setup had it. A stretch both setups lack is not counted. A stretch the other setup invented would be counted as a drop here.
- Both chunks are one speaker's microphone with little silence. A call with overlapping speakers, the "them" track, or long silences was not run.
- Cut pieces were run once each. Cut points were chosen by one rule; other rules (for example, 20 s pieces) were not tried.
- Why the drop happens (the local attention window of 256, the length, the sound at that spot) was not investigated.
- Parakeet Unified GGUF was not part of this question.
- Cutting changes text at the joins (a word at a cut can be split or lost). Not counted separately.

## Desert Ant Voz (Q13)

Question Q13 of job 490. Measured 2026-12-08 on the same inputs, cut points and counting rule as Q6. Counts only, no text.

### Answer

- **Voz whole did not drop text.** On the 5 long inputs (clip04, clip08, clip12, chunk A, chunk B) it lacked 0 stretches that GGUF v3 whole had, and 0 pure omissions against ONNX v3 whole (1 stretch of 6 words in chunk A, a wording difference). It has the 29-word stretch that GGUF whole lost in clip08, and the 10-word stretch ONNX whole lost in clip04.
- **Cutting did not fix anything for Voz, and cost a little text once.** In clip04, Voz cut lacks 8 words that Voz whole has, in the first piece. Chunk A cut lacks 1 stretch of 6 words that Voz whole has. Voz cut also lacks 1 pure stretch that GGUF cut has in each of clip08 (8 words) and chunk A (6 words). So Voz does not need the cut. Its Core ML model reads 15 s windows (`window_seconds` in its `meta.json`), so a long input is already handled in pieces inside Voz.
- **Voz is the fastest of the three.** A 240 s chunk takes 2.2 s and 2.3 s (103x to 109x real time). GGUF v3 takes 4.3 s (55x) and ONNX v3 11.2 s (21x). Voz is 0.52x the GGUF time and 0.2x the ONNX time. Cut into pieces Voz runs at 79x to 83x on the chunks, a little slower than whole, and still faster than GGUF cut (62x to 69x).
- **It is deterministic.** Every input and every cut piece (43 files) gave byte-identical text in 3 runs in one process.
- Voz is the only setup here that dropped nothing whole. That is 5 long inputs, too few to give a rate.

### Table

Same rule as above. Cells: stretches (of which pure), longest in words. "Voz lacks" is what the other setup has and Voz does not. "Other lacks" is what Voz has and the other does not. A dash is 0.

Words:

| Input | Length | Voz whole | Voz cut |
|---|---|---|---|
| clip04 | 32.1 s | 52 | 31 |
| clip08 | 48.0 s | 129 | 129 |
| clip12 | 52.8 s | 115 | 112 |
| chunk A | 240 s | 637 | 626 |
| chunk B | 240 s | 677 | 683 |

Whole:

| Input | Voz lacks vs ONNX | Voz lacks vs GGUF | ONNX lacks vs Voz | GGUF lacks vs Voz |
|---|---|---|---|---|
| clip04 | - | - | 2 (0), 31 | 3 (1), 8 |
| clip08 | - | - | - | 1 (1), 33 |
| clip12 | - | - | - | - |
| chunk A | 1 (0), 6 | - | - | - |
| chunk B | - | - | 1 (1), 6 | - |

Cut:

| Input | Voz lacks vs ONNX | Voz lacks vs GGUF | ONNX lacks vs Voz | GGUF lacks vs Voz |
|---|---|---|---|---|
| clip04 | 2 (0), 9 | - | 1 (0), 14 | - |
| clip08 | - | 1 (1), 8 | 1 (1), 12 | - |
| clip12 | - | - | - | - |
| chunk A | 1 (0), 8 | 1 (1), 6 | 2 (2), 6 | 1 (1), 7 |
| chunk B | - | - | 1 (1), 28 | - |

Totals, pure drops by Voz: whole 0 against both. Cut 0 against ONNX and 2 against GGUF (clip08, chunk A). For comparison from Q6, pure drops whole: GGUF 1 (clip08), ONNX 2 (clip04, chunk B) against each other.

Cut against its own whole text, Voz (pure in brackets):

| Input | Whole has, cut lacks | Cut has, whole lacks |
|---|---|---|
| clip04 | 4 (1), longest 8 | - |
| clip08 | - | - |
| clip12 | - | - |
| chunk A | 1 (1), 6 | - |
| chunk B | - | - |

Speed, median of 3 warm runs in one process, whole:

| Input | Voz ms | Voz x real time |
|---|---|---|
| clip04 (32.1 s) | 586 | 55x |
| clip08 (48.0 s) | 618 | 78x |
| clip12 (52.8 s) | 491 | 108x |
| chunk A (240 s) | 2195 | 109x |
| chunk B (240 s) | 2325 | 103x |

Cut pieces, sum of the piece medians: chunk A 2898 ms (83x), chunk B 3049 ms (79x). The 12 short clips (2.9 s to 20 s) took 68 ms to 242 ms each. Voz load took 8.6 s, measured once (it includes the online licence check and the Core ML load).

### Method

1. Harness: a throwaway `#[ignore]` test in a scratch worktree of `main`, never committed. It loads `crate::voz::Voz` from the installed app's `models/voz` folder (already downloaded, so no download) and calls `transcribe` on each WAV. Segment texts are joined with a space.
2. Inputs: the 12 clips from `/tmp/ggml-bench/clips`, the two 4 min chunks and the already cut pieces of Q6 (`q6/cut`, `q6/chunkcut`). So the cut points are exactly the Q6 ones, not recomputed.
3. Each file ran 3 times in one process. Time is the median. Text equality was checked across the 3 runs.
4. Count: the Q6 rule and script (`difflib.SequenceMatcher` on lowercase words, 5 or more words, pure means the other side has no word there), applied to Voz against the Q6 ONNX and GGUF texts.

### Versions

- Voz through `desert-ant-core` 4.3.0 (Swift package pinned in `src-tauri/swift/Package.swift`), Core ML on Apple M4, macOS 27.0. Myna's own bridge (`src-tauri/src/voz.rs`), debug build of the test.
- The Voz model files were the ones already in the installed app's models folder. Their version was not checked.

### Not measured

- Same limits as Q6: 3 long clips and 2 chunks, no reference transcript, one speaker's microphone, no overlapping speech, one cut rule.
- "Voz lacks" counts only what ONNX or GGUF had. The clip04 words that Voz cut lost are caught here only because Voz whole had them. Both other setups also lack them in their cut text.
- Voz cut was not scored against Voz whole beyond the table above, and the cut joins were not counted separately.
- Voz has no timing for load on a second launch, and no memory figure.
- Why Voz cut lost words in clip04 (a piece boundary, or the 15 s window) was not investigated.
- Whether a Voz drop can happen on a longer or noisier input is unknown. The inputs were 52.8 s at most whole, plus 240 s chunks.
