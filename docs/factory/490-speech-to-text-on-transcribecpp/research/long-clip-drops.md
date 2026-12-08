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
