# Which GGUF speech models Myna can download for transcribe.cpp

Ticket: [#485](https://github.com/dhruvsaxena1998/myna/issues/485), part of [#262](https://github.com/dhruvsaxena1998/myna/issues/262). Researched 2026-12-07. Sources are Hugging Face model pages and their API file lists, the `transcribe.cpp` model pages, and NVIDIA's model cards. Anything I did not read directly in a source is marked (inferred). I downloaded no model files.

## TL;DR

- **Parakeet Unified English is published.** The file is `parakeet-unified-en-0.6b-Q8_0.gguf`, 731,357,568 bytes (731 MB), in [`handy-computer/parakeet-unified-en-0.6b-gguf`](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf). It is the same file Hex ships ([Hex findings](hex/01-engine-speed.md)). It streams in `transcribe.cpp`. Licence: NVIDIA Open Model License.
- **Parakeet TDT v3 and v2 are published** in [`handy-computer/parakeet-tdt-0.6b-v3-gguf`](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf) (Q8_0 740 MB) and [`handy-computer/parakeet-tdt-0.6b-v2-gguf`](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v2-gguf) (Q8_0 730 MB). Both are CC BY 4.0. Neither streams in `transcribe.cpp`. NVIDIA also publishes its own v3 file, `parakeet-tdt-0.6b-v3.q8_0.gguf` (714 MB), for `NeMo-Speech.cpp` ([file list](https://huggingface.co/api/models/nvidia/parakeet-tdt-0.6b-v3)).
- **Every model the catalog research named has a `handy-computer` GGUF.** All repos are ungated. Most have F32, F16, Q8_0, Q6_K, Q5_K_M and Q4_K_M files. Moonshine has F32, F16 and Q8_0 only. Whisper large-v3 and large-v3-turbo have no F32 file.
- **Accuracy and speed come from one team.** Each `handy-computer` card carries LibriSpeech test-clean WER per quantization, FLEURS WER per language, and speed on an Apple M4 Max and a Ryzen 4750U. Q8_0 WER is within 0.05 points of F32 for the three Parakeets.
- **A Silero VAD GGUF is published, but it is a newer model.** [`handy-computer/silero-vad-v6.2-gguf`](https://huggingface.co/handy-computer/silero-vad-v6.2-gguf) holds one file, `silero-vad-v6.2-F32.gguf` (1.24 MB, MIT). It is Silero VAD v6.2, from `silero-vad==6.2.3`. Myna's `ggml-silero-v5.1.2.bin` is v5.1.2. `transcribe.cpp` loads `ggml-silero-v5.1.2.bin` too, so Myna can keep the file it bundles ([model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/silero-vad-v6.2.md)).
- **Downloads only add files.** Every GGUF has a new file name, so a GGUF download does not change the ONNX or ggml files already on disk (inferred from the file names in this page and in `models/local.json`).

## How to read the numbers

- **Size** is the byte count from the Hugging Face API (`?blobs=true`), shown in decimal MB. Example: [Unified file list](https://huggingface.co/api/models/handy-computer/parakeet-unified-en-0.6b-gguf?blobs=true).
- **LS WER** is LibriSpeech test-clean, all 2,620 utterances, batch size 1, run by the `transcribe.cpp` team. It is the easiest English set ([Unified model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/parakeet-unified-en-0.6b.md)).
- **FLEURS en** is the FLEURS English test WER at Q8_0, from the `transcribe_cpp` block at the top of each card.
- **Speed** is the card's `rtf_m4_max.metal`: times realtime on an Apple M4 Max with Metal. For Unified, the model page gives 187.72x on an 11 s clip and 228.39x on a 35 s clip. The card's 208.06 is their mean, so `rtf_m4_max` is the mean of the two clips (inferred). The [earlier catalog research](stt-catalog/01-stt-model-candidates.md) used M4 (not Max) numbers from `catalog.db`, so its speeds are lower.
- **Card WER** is the mean WER over the Open ASR Leaderboard English sets, as printed on NVIDIA's card. These are vendor numbers.
- **Streams** is the card's `streaming` field. It says whether `transcribe.cpp` runs the model on live audio.

## Parakeet Unified English 0.6B

| Item | Value | Source |
|---|---|---|
| Repo | `handy-computer/parakeet-unified-en-0.6b-gguf`, revision `843b1b175ace04f5a89d379c79e2518c0d065b25` | [API](https://huggingface.co/api/models/handy-computer/parakeet-unified-en-0.6b-gguf?blobs=true) |
| Q8_0 file | `parakeet-unified-en-0.6b-Q8_0.gguf`, 731,357,568 bytes, SHA-256 `4b50b6dd862bf6e346929aaf4f5eaacec003bfa3f56462d6c874b41ef2f38795` | [API](https://huggingface.co/api/models/handy-computer/parakeet-unified-en-0.6b-gguf?blobs=true) |
| Other files | F32 2,473 MB, F16 1,239 MB, Q6_K 602 MB, Q5_K_M 541 MB, Q4_K_M 477 MB | [API](https://huggingface.co/api/models/handy-computer/parakeet-unified-en-0.6b-gguf?blobs=true) |
| Licence | NVIDIA Open Model License. The card says "ready for commercial/non-commercial use". Section 3.1 says a redistributor gives recipients a copy of the agreement and a "Notice" text file. The repo has both files. | [NVIDIA card](https://huggingface.co/nvidia/parakeet-unified-en-0.6b), [LICENSE](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf/blob/main/LICENSE), [NOTICE](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf/blob/main/NOTICE) |
| Languages | English | [card](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf) |
| Streams | Yes, buffered. Default window 5.6 s left, 1.04 s chunk, 1.04 s right, so 2.08 s lookahead. Lookahead goes down to 160 ms. Offline runs use full attention up to 120 s and local attention past that. Token timestamps. | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/parakeet-unified-en-0.6b.md) |
| LS WER | F32 1.59, Q8_0 1.60, Q6_K 1.61, Q5_K_M 1.58, Q4_K_M 1.62. NVIDIA reports 1.63 on the same split. | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/parakeet-unified-en-0.6b.md) |
| FLEURS en | 3.99 (Q8_0) | [card](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf) |
| Card WER | Offline 5.91. Streaming 6.14 at 2.08 s latency, 6.29 at 1.12 s, 8.44 at 0.16 s. v2 scores 6.04 offline on the same table. | [NVIDIA card](https://huggingface.co/nvidia/parakeet-unified-en-0.6b) |
| Speed | M4 Max Metal 208x, CPU 37x. Q8_0: 59 ms for an 11 s clip, 155 ms for a 35 s clip. Hex's catalog says about 163x. | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/parakeet-unified-en-0.6b.md), [Hex findings](hex/01-engine-speed.md) |

## Parakeet TDT 0.6B v3 and v2

| Item | v3 | v2 | Source |
|---|---|---|---|
| Repo | `handy-computer/parakeet-tdt-0.6b-v3-gguf`, revision `d8d8c32cb2017c57e5307767343e97870f8a7f53` | `handy-computer/parakeet-tdt-0.6b-v2-gguf`, revision `58239cf6d0ecb0af921e7936c1e5e0a8dba91dbb` | [v3 API](https://huggingface.co/api/models/handy-computer/parakeet-tdt-0.6b-v3-gguf?blobs=true), [v2 API](https://huggingface.co/api/models/handy-computer/parakeet-tdt-0.6b-v2-gguf?blobs=true) |
| Q8_0 file | `parakeet-tdt-0.6b-v3-Q8_0.gguf`, 739,508,576 bytes, SHA-256 `5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7` | `parakeet-tdt-0.6b-v2-Q8_0.gguf`, 729,574,912 bytes, SHA-256 `f0d0e99cebb6d3b83f1f7069b82b5d3c2e39a54545b0da039cb4bafd9c4e5caa` | same |
| Other files | F32 2,508 MB, F16 1,256 MB, Q6_K 610 MB, Q5_K_M 549 MB, Q4_K_M 485 MB | F32 2,472 MB, F16 1,237 MB, Q6_K 600 MB, Q5_K_M 539 MB, Q4_K_M 475 MB | same |
| NVIDIA's own GGUF | `parakeet-tdt-0.6b-v3.q8_0.gguf`, 713,975,456 bytes, for `NeMo-Speech.cpp` | None. The repo has only the `.nemo` file. | [v3 API](https://huggingface.co/api/models/nvidia/parakeet-tdt-0.6b-v3), [v2 API](https://huggingface.co/api/models/nvidia/parakeet-tdt-0.6b-v2) |
| Licence | CC BY 4.0, "ready for commercial/non-commercial use" | CC BY 4.0, same words | [v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), [v2 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) |
| Languages | 25 European, with language detection | English | [v3 card](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf), [v2 card](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v2-gguf) |
| Streams | No. Token timestamps. | No. Token timestamps. | same cards |
| LS WER | F32 1.95, Q8_0 1.94, Q4_K_M 1.98 | F32 1.68, Q8_0 1.69, Q4_K_M 1.72 | same cards |
| FLEURS en | 4.83 (Q8_0) | 4.11 (Q8_0) | same cards |
| Card WER | 6.34 | 6.05 | [v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), [v2 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) |
| Speed | M4 Max Metal 199x, CPU 37x. Hex's catalog says about 33x. | M4 Max Metal 224x, CPU 38x. Hex's catalog says about 55x. | same cards, [Hex findings](hex/01-engine-speed.md) |

The `transcribe.cpp` M4 Max numbers put v2, v3 and Unified within 15% of each other. Hex's catalog gives a five-to-one spread for the same three models. I did not find how Hex measured its figures, so the two sets cannot be compared.

## Other models from the catalog research

All repos are under `huggingface.co/handy-computer/`. Each cell comes from that repo's API file list and the `transcribe_cpp` block of its card. "Q4" is Q4_K_M. Speed is M4 Max Metal, times realtime.

### Parakeet and Nemotron (NVIDIA and derivatives)

| Model | Repo | Q8_0 | Q4 | Licence | Languages | Streams | LS WER | FLEURS en | Speed |
|---|---|---|---|---|---|---|---|---|---|
| Parakeet Ultra | [parakeet-ultra-gguf](https://huggingface.co/handy-computer/parakeet-ultra-gguf) | 740 MB | 486 MB | CC BY 4.0 | 25 European | No | 1.80 | 4.26 | 189x |
| Orukeet | [orukeet-gguf](https://huggingface.co/handy-computer/orukeet-gguf) | 740 MB | 485 MB | CC BY-SA 4.0 | 25 European | No | 1.86 | 4.43 | 204x |
| Parakeet CTC 0.6B | [parakeet-ctc-0.6b-gguf](https://huggingface.co/handy-computer/parakeet-ctc-0.6b-gguf) | 722 MB | 469 MB | CC BY 4.0 | English | No | 1.87 | 5.53 | 272x |
| Parakeet CTC 1.1B | [parakeet-ctc-1.1b-gguf](https://huggingface.co/handy-computer/parakeet-ctc-1.1b-gguf) | 1,260 MB | 818 MB | CC BY 4.0 | English | No | 1.85 | 5.61 | 170x |
| Parakeet TDT 1.1B | [parakeet-tdt-1.1b-gguf](https://huggingface.co/handy-computer/parakeet-tdt-1.1b-gguf) | 1,267 MB | 825 MB | CC BY 4.0 | English | No | 1.38 | 4.24 | 158x |
| Parakeet RNNT 1.1B | [parakeet-rnnt-1.1b-gguf](https://huggingface.co/handy-computer/parakeet-rnnt-1.1b-gguf) | 1,267 MB | 825 MB | CC BY 4.0 | English | No | 1.46 | 4.45 | 154x |
| Nemotron Speech Streaming EN 0.6B | [nemotron-speech-streaming-en-0.6b-gguf](https://huggingface.co/handy-computer/nemotron-speech-streaming-en-0.6b-gguf) | 730 MB | 475 MB | NVIDIA Open Model License | English | Yes | 2.31 | 6.43 | 216x |
| Nemotron 3.5 ASR Streaming 0.6B | [nemotron-3.5-asr-streaming-0.6b-gguf](https://huggingface.co/handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf) | 751 MB | 496 MB | OpenMDW-1.1 | 28 listed on the card | Yes | 3.05 | 7.90 | 141x |
| Nemotron-Labs Unified ASR 0.6B | [nemotron-labs-unified-asr-0.6b-gguf](https://huggingface.co/handy-computer/nemotron-labs-unified-asr-0.6b-gguf) | 740 MB | 485 MB | Card says `other` with no name, and the repo has no LICENSE or NOTICE file. Upstream is OpenMDW-1.1 per the [catalog research](stt-catalog/01-stt-model-candidates.md). | 25 European | Yes | 1.69 | 4.74 | 205x |

Nemotron-Labs Unified was uploaded on 2026-12-03, after the other repos (2026-10-16). Its missing licence files may mean the upload is not finished (inferred).

### Other families

| Model | Repo | Q8_0 | Q4 | Licence | Languages | Streams | LS WER | FLEURS en | Speed |
|---|---|---|---|---|---|---|---|---|---|
| Cohere Transcribe 03-2026 | [cohere-transcribe-03-2026-gguf](https://huggingface.co/handy-computer/cohere-transcribe-03-2026-gguf) | 2,411 MB | 1,558 MB | Apache 2.0 | 14 | No | 1.27 | 5.08 | 76x |
| Qwen3-ASR 1.7B | [Qwen3-ASR-1.7B-gguf](https://huggingface.co/handy-computer/Qwen3-ASR-1.7B-gguf) | 2,185 MB | 1,320 MB | Apache 2.0 | 30 | No | 1.62 | 3.23 | 41x |
| Qwen3-ASR 0.6B | [Qwen3-ASR-0.6B-gguf](https://huggingface.co/handy-computer/Qwen3-ASR-0.6B-gguf) | 850 MB | 590 MB | Apache 2.0 | 30 | No | 2.11 | 4.23 | 69x |
| Granite Speech 4.1 2B | [granite-speech-4.1-2b-gguf](https://huggingface.co/handy-computer/granite-speech-4.1-2b-gguf) | 2,560 MB | 1,603 MB | Apache 2.0 | 6 | No | 1.32 | 4.14 | 78x |
| Granite Speech 4.1 2B plus | [granite-speech-4.1-2b-plus-gguf](https://huggingface.co/handy-computer/granite-speech-4.1-2b-plus-gguf) | 2,346 MB | 1,490 MB | Apache 2.0 | 5 | No | 1.50 | 4.46 | 92x |
| Granite Speech 5.0 470M TurboCTC | [granite-speech-5.0-470m-turboctc-gguf](https://huggingface.co/handy-computer/granite-speech-5.0-470m-turboctc-gguf) | 506 MB | 279 MB | Apache 2.0 | English on this card | No | 1.33 | 4.61 | 356x |
| Canary 1B v2 | [canary-1b-v2-gguf](https://huggingface.co/handy-computer/canary-1b-v2-gguf) | 1,144 MB | 735 MB | CC BY 4.0 | 25 European | No | 1.91 | 4.47 | 98x |
| Canary 1B flash | [canary-1b-flash-gguf](https://huggingface.co/handy-computer/canary-1b-flash-gguf) | 1,048 MB | 677 MB | CC BY 4.0 | 4 | No | 1.62 | 4.75 | 112x |
| Canary 180M flash | [canary-180m-flash-gguf](https://huggingface.co/handy-computer/canary-180m-flash-gguf) | 218 MB | 139 MB | CC BY 4.0 | 4 | No | 1.93 | 5.98 | 153x |
| Canary-Qwen 2.5B | [canary-qwen-2.5b-gguf](https://huggingface.co/handy-computer/canary-qwen-2.5b-gguf) | 2,798 MB | 1,738 MB | CC BY 4.0 | English | No | 1.63 | 3.58 | 42x |
| Moonshine streaming tiny | [moonshine-streaming-tiny-gguf](https://huggingface.co/handy-computer/moonshine-streaming-tiny-gguf) | 50 MB | none | MIT | English | Yes | 4.52 | 18.18 | 176x |
| Moonshine streaming small | [moonshine-streaming-small-gguf](https://huggingface.co/handy-computer/moonshine-streaming-small-gguf) | 199 MB | none | MIT | English | Yes | 2.54 | 8.55 | 94x |
| Moonshine streaming medium | [moonshine-streaming-medium-gguf](https://huggingface.co/handy-computer/moonshine-streaming-medium-gguf) | 296 MB | none | MIT | English | Yes | 2.16 | 7.87 | 61x |
| Moonshine tiny | [moonshine-tiny-gguf](https://huggingface.co/handy-computer/moonshine-tiny-gguf) | 35 MB | none | MIT | English | No | 4.60 | 14.13 | 141x |
| Moonshine base | [moonshine-base-gguf](https://huggingface.co/handy-computer/moonshine-base-gguf) | 77 MB | none | MIT | English | No | 3.26 | 12.25 | 86x |
| SenseVoice Small | [SenseVoiceSmall-gguf](https://huggingface.co/handy-computer/SenseVoiceSmall-gguf) | 253 MB | 146 MB | FunASR model licence (`other`) | 5 | No | 3.13 | 7.14 | 267x |
| Voxtral Mini 3B 2507 | [Voxtral-Mini-3B-2507-gguf](https://huggingface.co/handy-computer/Voxtral-Mini-3B-2507-gguf) | 5,000 MB | 2,985 MB | Apache 2.0 | 8 | No | 1.87 | 3.89 | 13x |
| Voxtral Mini 4B Realtime 2602 | [Voxtral-Mini-4B-Realtime-2602-gguf](https://huggingface.co/handy-computer/Voxtral-Mini-4B-Realtime-2602-gguf) | 4,732 MB | 2,830 MB | Apache 2.0 | 13 | Yes | 2.07 | 6.27 | 6.6x |
| Whisper large-v3-turbo | [whisper-large-v3-turbo-gguf](https://huggingface.co/handy-computer/whisper-large-v3-turbo-gguf) | 886 MB | 536 MB | MIT | 100 | No | 2.01 | 4.38 | 44x |
| Whisper large-v3 | [whisper-large-v3-gguf](https://huggingface.co/handy-computer/whisper-large-v3-gguf) | 1,669 MB | 997 MB | Apache 2.0 | 100 | No | 1.82 | 4.03 | 17x |
| Whisper medium | [whisper-medium-gguf](https://huggingface.co/handy-computer/whisper-medium-gguf) | 832 MB | 504 MB | Apache 2.0 | 99 | No | 2.64 | 4.64 | 33x |
| Whisper small | [whisper-small-gguf](https://huggingface.co/handy-computer/whisper-small-gguf) | 270 MB | 172 MB | Apache 2.0 | 99 | No | 3.33 | 6.51 | 89x |

`handy-computer` also has GGUFs for Whisper tiny, base, large and large-v2, the `.en` Whisper models, Canary 1B v1, Parakeet RNNT 0.6B, Parakeet TDT-CTC 110M and 1.1B, Granite 4.0 1B, GigaAM, Fun-ASR, Breeze-ASR-25, MedASR, Voxtral Small 24B, and the non-English Moonshine models. I did not read their cards ([author listing](https://huggingface.co/api/models?author=handy-computer&limit=200)).

## Silero VAD

| Item | `handy-computer` GGUF | Myna's file | Source |
|---|---|---|---|
| Repo | `handy-computer/silero-vad-v6.2-gguf`, revision `a9b2d61c20ae4ddf3644edb34969e8185a485448` | `ggml-org/whisper-vad` | [API](https://huggingface.co/api/models/handy-computer/silero-vad-v6.2-gguf?blobs=true), [API](https://huggingface.co/api/models/ggml-org/whisper-vad?blobs=true) |
| File | `silero-vad-v6.2-F32.gguf`, 1,241,056 bytes, SHA-256 `0d871a800c420fdd5d1b17a3aea4296d1c39608f0ff4a9295eb76457eb1c88e6` | `ggml-silero-v5.1.2.bin`, 885,098 bytes, SHA-256 `29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf` | same |
| Model version | Silero VAD 6.2, weights from `silero-vad==6.2.3` | Silero VAD 5.1.2 | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/silero-vad-v6.2.md), file name |
| Precision | F32 only. The model has 309K parameters. | Mixed F16 and F32 | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/silero-vad-v6.2.md) |
| Licence | MIT | MIT | [card](https://huggingface.co/handy-computer/silero-vad-v6.2-gguf), [API](https://huggingface.co/api/models/ggml-org/whisper-vad) |
| Streams | Yes, per 32 ms frame | Not checked for whisper.cpp | [card](https://huggingface.co/handy-computer/silero-vad-v6.2-gguf) |
| Speed | 0.059 ms per 32 ms frame, 5.8 ms for an 11 s clip, one M4 CPU thread | Not checked | [model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/silero-vad-v6.2.md) |

The two files are not the same model. They are two releases of Silero VAD, 5.1.2 and 6.2. The `transcribe.cpp` loader also accepts `ggml-silero-v5.1.2.bin` and `ggml-silero-v6.2.0.bin` from `ggml-org/whisper-vad`, and expands their F16 weights to F32 at load ([model page](https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/silero-vad-v6.2.md)). Myna bundles its VAD file in the app, from `ggml-org/whisper-vad` ([#463 build notes](../../factory/463-send-only-speech-to-stt/build.md)). So Myna does not have to download a VAD GGUF. The model page says the CPU backend is the default, because Metal's half-precision staging can change the probabilities.

## Not checked

- I did not run any model. Every WER and speed number is from the `transcribe.cpp` team or from NVIDIA.
- I did not check that `transcribe.cpp` loads NVIDIA's own `parakeet-tdt-0.6b-v3.q8_0.gguf`.
- I did not find how Hex measured its "~163x", "~55x" and "~33x" figures.
- I read the NVIDIA Open Model License for its redistribution clause only. I did not read OpenMDW-1.1, the FunASR licence or CC BY-SA 4.0 in full.
- I did not read the cards of the models listed after the "Other families" table.
- I did not compare Silero VAD 5.1.2 and 6.2 accuracy.
