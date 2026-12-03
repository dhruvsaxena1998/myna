# Which public STT models Myna could offer

Ticket: the issue “Which public STT models Myna could offer” (milestone Speech-to-text catalog). Researched 2026-11-06. Voz, Apple Speech and cloud endpoints are out of scope ([earlier findings](../../local-ai/research/05-stt-models-and-endpoints.md)).

## Summary

- Many models run on Myna's existing runtimes with no new runtime. Whisper tiny to large-v3-turbo and distil-large-v3.5 run on whisper.cpp (`whisper-rs`, Metal). Parakeet TDT v2 and v3, Parakeet CTC 0.6B, and several newer NVIDIA and third-party Parakeet derivatives run on ONNX Runtime through `parakeet-rs` 0.4.4. Most of those ONNX exports are fp32 and about 2.5 GB. Only the `istupakov` repos (v2, v3, CTC) have int8 files near 650 MB.
- One new runtime would unlock most of the rest. `transcribe.cpp` (MIT, ggml, Metal on Apple Silicon) loads GGUF files for 16 model families, including Qwen3-ASR, Granite Speech, Nemotron 3.5, Canary, Cohere Transcribe, Moonshine, SenseVoice and Voxtral. Its public catalog gives LibriSpeech WER and Apple M4 speed for every variant, measured by one team on one pipeline. It is a young project (first Hugging Face uploads in April 2026). It is also a second ggml copy next to whisper.cpp, which may clash at link time. Nobody has checked that.
- The best new models by published accuracy are Cohere Transcribe (5.42 mean English WER, Apache 2.0, 14 languages, no timestamps), IBM Granite Speech 4.1 and 5.0 TurboCTC (Apache 2.0, about 5.5 mean WER), Qwen3-ASR 1.7B (Apache 2.0, 30 languages) and Parakeet Ultra (CC BY 4.0, the v3 architecture, so it runs wherever v3 runs). Parakeet TDT v3 is 6.34 on the same eight English sets, per its card.
- Speed on Apple Silicon splits the field. On an M4 with Metal, the Parakeet and Nemotron 0.6B models run 50x to 100x realtime on an 11 s clip. Whisper large-v3-turbo runs 10x, Whisper large-v3 6.6x, and the 2B to 4B audio-LLM models (Granite 2B, Qwen3-ASR 1.7B, Cohere 2B) run 13x to 30x. Voxtral Mini 3B and 4B Realtime run 2x to 4x. All figures come from the `transcribe.cpp` catalog.
- Licenses that block a catalog entry are few. Canary 1B (CC BY-NC 4.0), the `-nc` Granite 5.0 build (CC BY-NC-SA 4.0) and the non-English Moonshine models (non-commercial community license) cannot ship in a commercial app. Orukeet is CC BY-SA 4.0. Everything else read here allows commercial use. The two NVIDIA license families (OpenMDW-1.1 and the NVIDIA Open Model License) say "commercial use" on the cards, and I did not read every clause.
- Dropped as impractical on a Mac: Voxtral Small 24B (14 GB at Q4), Nemotron 3.5 Transcribe 30B-A4B (18.7 GB at its smallest community quant), Granite Speech 3.3 8B, Omnilingual LLM 7B (31 GB `.pt`), and Phi-4-multimodal (5.6B, 40 s audio guidance, no maintained GGUF found).

## What "accuracy" means in this file

I could not read the Open ASR Leaderboard results. The CSV datasets behind the Space (`hf-audio/open-asr-leaderboard-results`) return "Invalid username or password" without a token, and the Space only renders them ([Space source](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard/blob/main/init.py)). Two kinds of numbers appear instead.

- **Catalog numbers.** LibriSpeech test-clean WER, Whisper-style normalizer, run by the `transcribe.cpp` team on an Apple M4 for every variant and quantization. Same pipeline for every model, so they compare fairly, but test-clean is the easiest English set and saturates near 1.3% to 2%. Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db), generated 2026-10-22 (`meta` table).
- **Card numbers.** Mean WER over the leaderboard's English sets (AMI, Earnings-22, GigaSpeech, LibriSpeech clean and other, SPGISpeech, TED-LIUM, VoxPopuli) as printed on each vendor's model card. These are vendor claims. Different cards use different dates and sometimes different dataset subsets, so only compare rows from the same card. The Cohere card prints a nine-model table dated 2026-03-26 that I use for cross-vendor comparison: [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).

Speed numbers are the catalog's `xrt_compute` on the 11 s `jfk` clip, Metal backend, Q8_0, Apple M4, expressed as times realtime. Short clips favor transducer models. Whisper always encodes a 30 s window, so an 11 s clip understates its long-audio throughput. On the catalog's 35 s `dots` clip, Whisper large-v3-turbo on M4 scores 15x against 10x. Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).

## Runtimes

| Runtime | In Myna today | Notes | Source |
|---|---|---|---|
| ONNX Runtime via `parakeet-rs` 0.4.4 | Yes (`cpu`, `sortformer`, `load-dynamic`, `api-28` features) | The crate's README lists CTC 0.6B, TDT v3, Parakeet Ultra, Orukeet, EOU 120M, Nemotron streaming (English and 3.5), both Unified models, Multitalker, Cohere Transcribe and Nemotron-3 diarization. Cohere and Multitalker sit behind cargo features Myna has not enabled. It says CTC and TDT take "up to about 4 to 5 minutes" per call. Its table lists v3 only for TDT. TDT v2 has the same architecture, but I did not find the crate saying it loads v2. | [parakeet-rs README](https://github.com/altunenes/parakeet-rs/blob/master/README.md), Myna `src-tauri/Cargo.toml` on `origin/main` |
| whisper.cpp via `whisper-rs` 0.16, Metal | Yes | Runs every `ggml-*.bin` in `ggerganov/whisper.cpp` and the distil-whisper ggml builds. | [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp), [distil-large-v3.5-ggml](https://huggingface.co/distil-whisper/distil-large-v3.5-ggml) |
| Swift bridge, Core ML | Yes (Apple Speech, Voz) | WhisperKit (MIT) and FluidAudio (Apache 2.0) are Swift packages with ready Core ML models. Both need adding to the bridge. | [argmax-oss-swift](https://github.com/argmaxinc/argmax-oss-swift), [FluidAudio](https://github.com/FluidInference/FluidAudio) |
| `transcribe.cpp` | No | New C library on ggml. MIT. Metal enabled automatically on Apple Silicon. Clean C API, GGUF files published under `handy-computer` on Hugging Face. | [README](https://github.com/handy-computer/transcribe.cpp/blob/main/README.md) |
| `NeMo-Speech.cpp` | No | NVIDIA's own ggml runtime (Apache 2.0) for Nemotron 3.5, Parakeet TDT v3, Parakeet CTC 1.1B and the 30B Transcribe model. Metal is a build option. NVIDIA's benchmark page has no Apple numbers. | [README](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/README.md), [BENCHMARK.md](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/BENCHMARK.md) |
| sherpa-onnx | No | Apache 2.0, macOS arm64 builds. Runs Parakeet TDT v2 int8, Whisper, Moonshine, SenseVoice and many Zipformer models on ONNX Runtime. Adds a second ONNX Runtime wrapper next to `parakeet-rs`, and ONNX Runtime allows one environment per process. | [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx), [parakeet-rs notes on one environment](https://github.com/altunenes/parakeet-rs/blob/master/README.md) |
| MLX | No | Kyutai, Voxtral and Qwen3-ASR have MLX ports. Needs Python or an MLX Swift binding. No MLX path exists in Myna. | [kyutai/stt-2.6b-en-mlx](https://huggingface.co/kyutai/stt-2.6b-en-mlx), [mlx-community/Qwen3-ASR-0.6B-8bit](https://huggingface.co/mlx-community/Qwen3-ASR-0.6B-8bit) |

## Comparison

Columns. "Size" is the download for the file named. "WER" is either "LS" (catalog LibriSpeech test-clean, own runs) or "mean" (card, vendor, English sets). "M4 speed" is x realtime. "Stream" is native streaming support. "Word ts" is word-level timestamps the model or its runtime emits. Per-model notes below carry the URLs.

### Runs on a runtime Myna already ships

| Model | License | Format and size | Languages | WER | M4 speed | Stream | Word ts | Runtime |
|---|---|---|---|---|---|---|---|---|
| Parakeet TDT 0.6B v3 (current) | CC BY 4.0 | ONNX int8, 670 MB (`istupakov`) | 25 European | mean 6.34 (card); LS 1.95 | 76x | No (buffered only) | Yes (token) | `parakeet-rs` |
| Parakeet TDT 0.6B v2 | CC BY 4.0 | ONNX int8, 661 MB | English | mean 6.05 (card); LS 1.68 | 85x | No | Yes | `parakeet-rs` (v2 loading unconfirmed) |
| Parakeet CTC 0.6B | CC BY 4.0 | ONNX int8, 653 MB | English | LS 1.87 | 99x | No | Yes | `parakeet-rs` |
| Parakeet Ultra (moondream) | CC BY 4.0 | ONNX fp32, about 2.5 GB (`altunenes`). GGUF Q8_0 740 MB. Core ML 632 MB | 25 European | mean 5.80 on 7 sets vs 6.26 for v3 (card, vendor); LS 1.80 | 80x | No | Yes | `parakeet-rs` (fp32 only) |
| Parakeet Unified 0.6B (English) | NVIDIA Open Model License | ONNX fp32, about 2.5 GB | English | LS 1.59 | 81x | Yes (buffered, from 160 ms) | Yes | `parakeet-rs` |
| Nemotron-Labs Unified ASR 0.6B | OpenMDW-1.1 | ONNX fp32, about 2.5 GB | 25 European | not extracted | not in catalog | Yes (buffered) | not stated | `parakeet-rs` |
| Nemotron Speech Streaming EN 0.6B | NVIDIA Open Model License | ONNX fp32, about 2.5 GB | English | mean 6.93 at 1.12 s chunks, 8.43 at 80 ms (card); LS 2.31 | 83x | Yes (cache-aware) | Yes (token) | `parakeet-rs` |
| Nemotron 3.5 ASR Streaming 0.6B | OpenMDW-1.1 | ONNX fp32, about 2.6 GB | 40 locales (32 usable) | FLEURS mean 8.84 to 10.38 on 19 locales (card) | 52x | Yes (cache-aware) | Yes (token) | `parakeet-rs` |
| Cohere Transcribe 03-2026 | Apache 2.0 | ONNX q4, about 2.1 GB (`onnx-community`) | 14 | mean 5.42 (card); LS 1.26 | 30x (GGUF) | No | No | `parakeet-rs` with the `cohere` feature |
| Orukeet (TDT fine-tune) | CC BY-SA 4.0 | ONNX int8, 672 MB | 25 European | LS 1.86 | 77x (GGUF) | No | Yes | `parakeet-rs` (TDT code) |
| Whisper tiny | Apache 2.0 | ggml 78 MB (q5_1 32 MB) | 99 | LS 7.48 | 150x | No | Yes | whisper.cpp |
| Whisper base | Apache 2.0 | ggml 148 MB (q5_1 60 MB) | 99 | LS 5.10 | 94x | No | Yes | whisper.cpp |
| Whisper small | Apache 2.0 | ggml 488 MB (q5_1 190 MB) | 99 | LS 3.33 | 35x | No | Yes | whisper.cpp |
| Whisper medium | Apache 2.0 | ggml 1.53 GB (q5_0 539 MB) | 99 | LS 2.63 | 12x | No | Yes | whisper.cpp |
| Whisper large-v3 | Apache 2.0 | ggml 3.10 GB (q5_0 1.08 GB) | 100 | mean 7.44 (Cohere card); LS 1.81 | 6.6x | No | Yes | whisper.cpp |
| Whisper large-v3-turbo (current) | MIT | ggml 1.62 GB (q8_0 874 MB, q5_0 574 MB) | 100 | mean 7.30 short-form OOD (distil card); LS 2.01 | 10x | No | Yes | whisper.cpp |
| Distil-large-v3.5 | MIT | ggml 1.52 GB | English | mean 7.08 short-form OOD (card) | not in catalog | No | Yes (via whisper.cpp) | whisper.cpp |

The `.en` Whisper variants (tiny, base, small, medium) exist as separate English-only ggml files and score better than the multilingual same-size file on LS for tiny, base and small (tiny.en 5.78 vs 7.48, base.en 4.13 vs 5.10, small.en 2.97 vs 3.33) and slightly worse for medium (2.73 vs 2.63).

### Needs a new runtime

| Model | License | Format and size | Languages | WER | M4 speed | Stream | Word ts | Runtime needed |
|---|---|---|---|---|---|---|---|---|
| Qwen3-ASR 1.7B | Apache 2.0 | GGUF Q8_0 2.19 GB, Q4_K_M 1.32 GB | 30 languages and 22 Chinese dialects | mean 5.76 (Cohere card); LS 1.62 | 13x | No | No (separate aligner) | `transcribe.cpp` |
| Qwen3-ASR 0.6B | Apache 2.0 | GGUF Q8_0 850 MB, Q4_K_M 590 MB | same | LS 2.12 | 29x | No | No | `transcribe.cpp` |
| Granite Speech 4.1 2B | Apache 2.0 | GGUF Q8_0 2.56 GB, Q4_K_M 1.60 GB | 6 (card says 7) | mean 5.52 for Granite 4.0 1B (Cohere card); LS 1.31 | 24x | No | No (the `-plus` variant has them) | `transcribe.cpp` |
| Granite Speech 4.1 2B plus | Apache 2.0 | GGUF Q8_0 2.35 GB | 5 | LS 1.49 | 22x | No | Yes, plus diarization | `transcribe.cpp` |
| Granite Speech 5.0 470M TurboCTC | Apache 2.0 (the `-nc` build is CC BY-NC-SA 4.0) | GGUF Q8_0 506 MB, Q4_K_M 279 MB | 7 per card; catalog lists 1 | mean 5.51 English (card, vendor); LS 1.34 | 113x | No | No | `transcribe.cpp` |
| Canary 1B v2 | CC BY 4.0 | GGUF Q8_0 1.14 GB, Q4_K_M 735 MB. ONNX int8 1.03 GB (`istupakov`) | 25 European | mean 7.15 (card); LS 1.92 | 47x | No | Yes | `transcribe.cpp` (ONNX route unconfirmed in `parakeet-rs`) |
| Canary 1B flash | CC BY 4.0 | GGUF Q8_0 1.05 GB | 4 (en, de, es, fr) | mean 6.35 (computed from the card's per-set row); LS 1.62 | 52x | No | Yes | `transcribe.cpp` |
| Canary 180M flash | CC BY 4.0 | GGUF Q8_0 218 MB, Q4_K_M 139 MB | 4 | LS 1.94 | 89x | No | Experimental | `transcribe.cpp` |
| Canary-Qwen 2.5B | CC BY 4.0 | GGUF Q8_0 2.80 GB, Q4_K_M 1.74 GB | English | mean 5.63 (card); LS 1.63 | 15x | No | No | `transcribe.cpp` |
| Parakeet TDT 1.1B | CC BY 4.0 | GGUF Q8_0 1.27 GB | English | LS 1.39 | 58x | No | Yes | `transcribe.cpp` |
| Parakeet RNNT 1.1B | CC BY 4.0 | GGUF Q8_0 1.27 GB | English | LS 1.45 | 56x | No | Yes | `transcribe.cpp` |
| Parakeet CTC 1.1B | CC BY 4.0 | GGUF Q8_0 1.26 GB (also NVIDIA's own GGUF, 1.18 GB) | English | LS 1.85 | 61x | No | Yes | `transcribe.cpp` or `NeMo-Speech.cpp` |
| Moonshine streaming tiny, small, medium | MIT | GGUF Q8_0 50 MB, 199 MB, 296 MB | English | mean 12.01, 7.84, 6.65 (card); LS 4.52, 2.54, 2.16 | 140x, 62x, 39x | Yes | No | `transcribe.cpp` |
| Moonshine v1 tiny, base (English) | MIT | GGUF Q8_0 35 MB, 77 MB | English | LS 4.60, 3.26 | 106x, 61x | No | No | `transcribe.cpp`, or ONNX through sherpa-onnx |
| SenseVoice Small | FunASR Model License (not read) | GGUF Q8_0 253 MB | 5 (zh, yue, en, ja, ko) | LS 3.13 | 120x | No | No | `transcribe.cpp`, sherpa-onnx, FluidAudio Core ML |
| Voxtral Mini 3B (2507) | Apache 2.0 | GGUF Q4_K_M 2.99 GB, Q8_0 5.0 GB | 8 | LS 1.88 | 4.0x | No | No | `transcribe.cpp` |
| Voxtral Mini 4B Realtime (2602) | Apache 2.0 | GGUF Q4_K_M 2.83 GB, Q8_0 4.73 GB | 13 | mean 7.68 (Cohere card); LS 2.08 | 2.3x | Yes (80 ms to 2.4 s delay) | No | `transcribe.cpp` |
| Kyutai STT 1B en/fr | CC BY 4.0 | safetensors 1.98 GB plus 385 MB codec | English, French | not published here | not published | Yes (0.5 s delay) | Yes (offset by delay) | MLX or Moshi (community GGUF exists) |
| Kyutai STT 2.6B en | CC BY 4.0 | safetensors 5.23 GB plus 385 MB codec | English | mean 6.40 (Cohere card) | not published | Yes (2.5 s delay) | Yes | MLX or Moshi |

### Core ML (Swift bridge, Neural Engine)

| Model | License | Format and size | Languages | WER | Speed | Stream | Word ts | Runtime |
|---|---|---|---|---|---|---|---|---|
| Parakeet TDT v3 Core ML (FluidAudio) | CC BY 4.0 weights, Apache 2.0 SDK | about 480 MB default (FluidAudio doc); repo holds several encoders | 25 European | LS 2.27 (vendor, FluidAudio) | 149x to 152x on M5 Pro (vendor) | Sliding window | Yes | FluidAudio |
| Parakeet Ultra Core ML | CC BY 4.0 | 632 MB repo | 25 European | LS 2.13 (vendor) | same as v3 (vendor) | Sliding window | Yes | FluidAudio |
| Parakeet Unified 0.6B Core ML | CC BY 4.0 weights (card says NVIDIA Open Model License) | int8 encoder 596 MB | English | avg 2.15 LS (vendor) | 123x on M5 Pro (vendor) | Yes | Yes | FluidAudio |
| WhisperKit large-v3 turbo | MIT | 626 MB (`v20240930_626MB`), 632 MB (`turbo_632MB`), 1.6 GB uncompressed | 99 | not published by Argmax in the files read | not published here | Yes (WhisperKit CLI `--stream`) | Yes | WhisperKit |

### Dropped

| Model | Why |
|---|---|
| Canary 1B (v1) | CC BY-NC 4.0. |
| Whisper large-v1, large-v2 | Superseded by large-v3 and turbo in the same repo. |
| Voxtral Small 24B | GGUF Q4_K_M is 14.3 GB. Only M4 Max speed is published, 2.5x. |
| Nemotron 3.5 Transcribe 30B-A4B | 67.5 GB in BF16, community GGUF from 18.7 GB. Needs a 32 GB or larger Mac at the least, and NVIDIA lists only data-center GPUs. Its best use is as an encoder (see notes). |
| Granite Speech 3.3 2B and 8B | Replaced by Granite 4.x and 5.0. |
| Phi-4-multimodal | 5.6B, safetensors only from Microsoft, speech guidance capped at 40 s, one unofficial GGUF found. |
| Omnilingual ASR 7B | 31 GB `.pt`. The 300M and 1B CTC builds are small, with Core ML, MLX and ONNX ports on Hugging Face, but they target 1,600 languages, not Myna's languages. Not examined further. |
| sherpa-onnx Zipformer models | Mostly 2023 releases for Chinese and small devices. No Open ASR Leaderboard results found. |

## Per-model notes

### Parakeet TDT 0.6B v3 and v2 (NVIDIA)

- Both are CC BY 4.0, ungated, 600M parameters. v3 covers 25 European languages with auto language detection. v2 is English only. Sources: [v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), [v2 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2).
- Cards state word and segment timestamps, punctuation and capitalization. Audio up to 24 minutes with full attention (A100 80 GB) or up to 3 hours with local attention. Source: [v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3).
- `parakeet-rs` says CTC and TDT "take up to about 4 to 5 minutes of audio", so Myna's chunking has to stay in place. Source: [parakeet-rs README](https://github.com/altunenes/parakeet-rs/blob/master/README.md).
- Card WER on eight English sets: v3 6.34, v2 6.05 (vendor). Source: both cards.
- Cohere's table (leaderboard values) omits Parakeet, so v3 and Cohere sit on different dates and may differ in normalization. Source: [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).
- ONNX int8 files, pinned in Myna's catalog: encoder 652 MB plus decoder 18 MB (v3), encoder 652 MB plus decoder 9 MB (v2). Sources: [istupakov v3](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx), [istupakov v2](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx).
- NVIDIA also ships a Q8_0 GGUF of v3 (714 MB) in its own repo, for `NeMo-Speech.cpp`. Source: [file listing](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/tree/main).

### Parakeet derivatives (Ultra, Unified, Orukeet) and Parakeet CTC

- **Ultra.** moondream post-trained v3 with the same architecture. CC BY 4.0. Card claims 5.80 against 6.26 for v3 on seven English sets and 9.55 against 11.62 on 25-language FLEURS, scored with the leaderboard's pipeline as of September 2026. Its numbers come from moondream's own Photon runtime on an NVIDIA GPU, so they are vendor numbers. Sources: [moondream/parakeet-ultra](https://huggingface.co/moondream/parakeet-ultra), [FluidAudio's Ultra comparison](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/Models.md). `parakeet-rs` lists it and hosts fp32 ONNX files of about 2.5 GB, not int8. Source: [altunenes/parakeet-rs](https://huggingface.co/altunenes/parakeet-rs).
- **Unified.** One FastConformer-RNNT checkpoint for offline and buffered streaming, 160 ms minimum latency. English: [parakeet-unified-en-0.6b](https://huggingface.co/nvidia/parakeet-unified-en-0.6b) (NVIDIA Open Model License). 25 languages: [nemotron-labs-unified-asr-0.6b](https://huggingface.co/nvidia/nemotron-labs-unified-asr-0.6b) (OpenMDW-1.1). The cards say the pipeline supports buffered streaming only.
- **Orukeet.** CC BY-SA 4.0 TDT fine-tune with a 672 MB int8 ONNX export that `parakeet-rs` runs on its TDT code. Share-alike applies to the weights. Whether it reaches the app is a legal question I did not resolve. Sources: [oruk/orukeet](https://huggingface.co/oruk/orukeet), [parakeet-rs README](https://github.com/altunenes/parakeet-rs/blob/master/README.md).
- **CTC 0.6B and 1.1B.** English, CC BY 4.0, token timestamps. Catalog LS WER 1.87 and 1.85. Sources: [parakeet-ctc-0.6b](https://huggingface.co/nvidia/parakeet-ctc-0.6b), [parakeet-ctc-1.1b](https://huggingface.co/nvidia/parakeet-ctc-1.1b), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db). `istupakov` has a 653 MB int8 CTC 0.6B ONNX: [istupakov/parakeet-ctc-0.6b-onnx](https://huggingface.co/istupakov/parakeet-ctc-0.6b-onnx).
- **TDT 1.1B, RNNT 1.1B.** English, CC BY 4.0, 4.28 GB `.nemo`. No ONNX int8 found. Run on `transcribe.cpp` GGUF at 1.27 GB (Q8_0). Catalog LS WER 1.39 and 1.45, the lowest in the catalog among non-LLM models. Sources: [parakeet-tdt-1.1b](https://huggingface.co/nvidia/parakeet-tdt-1.1b), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).

### Nemotron streaming (NVIDIA)

- **Nemotron Speech Streaming EN 0.6B.** Cache-aware FastConformer-RNNT, English, chunk sizes 80 ms to 1.12 s. Card WER on eight sets by chunk size: 6.93 (1.12 s), 7.07 (0.56 s), 7.67 (0.16 s), 8.43 (0.08 s). NVIDIA Open Model License. ONNX fp32 on `altunenes` for `parakeet-rs`. Sources: [card](https://huggingface.co/nvidia/nemotron-speech-streaming-en-0.6b), [parakeet-rs README](https://github.com/altunenes/parakeet-rs/blob/master/README.md).
- **Nemotron 3.5 ASR Streaming 0.6B.** 40 locales in one model, 32 transcribe out of the box, 8 need fine-tuning. Language-ID prompt or `auto`. Card FLEURS mean over the 19 best-supported locales is 8.84 at 1.12 s chunks and 10.38 at 80 ms. Its second tier of 13 locales averages 23 to 26 (the card's second table). OpenMDW-1.1, released 2026-06-04. Sources: [card](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b).
- NVIDIA benchmark on an RTX 4090 and a CPU only. No Apple number from NVIDIA. Source: [BENCHMARK.md](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/BENCHMARK.md). The `transcribe.cpp` catalog has M4 figures of 52x (3.5) and 83x (English).

### Whisper family (OpenAI) and distil-whisper

- Licenses: tiny to large-v3 Apache 2.0, large-v3-turbo MIT. Sources: [whisper-tiny](https://huggingface.co/openai/whisper-tiny), [whisper-large-v3](https://huggingface.co/openai/whisper-large-v3), [whisper-large-v3-turbo](https://huggingface.co/openai/whisper-large-v3-turbo).
- The turbo model is large-v3 with decoder layers cut from 32 to 4. Source: [turbo card](https://huggingface.co/openai/whisper-large-v3-turbo).
- ggml sizes (`ggerganov/whisper.cpp`, revision `5359861c`, MIT). tiny 77.7 MB, base 148 MB, small 488 MB, medium 1,534 MB, large-v3 3,095 MB, turbo 1,625 MB. q5 and q8 files exist for each. Core ML encoder zips exist too (for example `ggml-large-v3-turbo-encoder.mlmodelc.zip`, 1.17 GB), which need whisper.cpp's Core ML build option, off in Myna today. Source: [file listing](https://huggingface.co/ggerganov/whisper.cpp/tree/main).
- Accuracy. Cohere's table gives Whisper large-v3 a mean of 7.44. The distil card gives turbo 7.30 on short-form and 10.25 on long-form (out-of-distribution sets). Sources: [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026), [distil-large-v3.5 card](https://huggingface.co/distil-whisper/distil-large-v3.5).
- Distil-large-v3.5 is English only, MIT, 756M parameters, 1.46x the speed of turbo on the card's relative scale, short-form WER 7.08 and long-form 11.39. ggml file 1.52 GB. Sources: [card](https://huggingface.co/distil-whisper/distil-large-v3.5), [ggml repo](https://huggingface.co/distil-whisper/distil-large-v3.5-ggml).
- Whisper works on 30 s windows and whisper.cpp chunks longer audio. Segment and word timestamps come from whisper.cpp. Whisper is the only family here with 99 or more languages and translation to English. Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).

### Cohere Transcribe 03-2026

- 2B conformer encoder-decoder, 14 languages (en, fr, de, it, es, pt, el, nl, pl, zh, ja, ko, vi, ar), Apache 2.0, released March 2026. Source: [card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).
- The official repo is gated (`auto`), so Myna cannot download it without a user token. The `onnx-community` and `handy-computer` mirrors are ungated. Sources: [CohereLabs repo](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026), [onnx-community ONNX](https://huggingface.co/onnx-community/cohere-transcribe-03-2026-ONNX), [handy-computer GGUF](https://huggingface.co/handy-computer/cohere-transcribe-03-2026-gguf).
- Card, as of 2026-03-26: mean English WER 5.42, the first row of a nine-model table (Granite 4.0 1B 5.52, Canary-Qwen 5.63, Qwen3-ASR 1.7B 5.76, Kyutai 2.6B 6.40, Whisper large-v3 7.44, Voxtral Mini 4B Realtime 7.68). Vendor-published. Source: [card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).
- Limits the card states. No timestamps, no diarization, no language detection, weak on code-switching, and it transcribes noise unless a VAD gates the audio. Long audio splits into chunks inside the processor. Source: [card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).
- Sizes. ONNX: encoder q4 about 2.0 GB plus decoder q4 109 MB, or fp16 about 3.8 GB plus 338 MB. GGUF Q8_0 2.41 GB, Q4_K_M 1.56 GB. The `parakeet-rs` README says Cohere's fp32 export is about 8.4 GB in memory, so memory use on 16 GB Macs needs checking. Sources: [ONNX listing](https://huggingface.co/onnx-community/cohere-transcribe-03-2026-ONNX/tree/main/onnx), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db), [parakeet-rs README](https://github.com/altunenes/parakeet-rs/blob/master/README.md).
- Cohere published an Arabic fine-tune in July 2026 (`cohere-transcribe-arabic-07-2026`). Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).

### IBM Granite Speech

- Granite Speech 4.0 1B, 4.1 2B (autoregressive and non-autoregressive), 4.1 2B plus, and 5.0 470M TurboCTC are all Apache 2.0. Sources: [granite-4.0-1b-speech](https://huggingface.co/ibm-granite/granite-4.0-1b-speech), [granite-speech-4.1-2b](https://huggingface.co/ibm-granite/granite-speech-4.1-2b), [granite-speech-5.0-470m-turboctc](https://huggingface.co/ibm-granite/granite-speech-5.0-470m-turboctc).
- There is also a `granite-speech-5.0-470m-turboctc-nc` repo under CC BY-NC-SA 4.0. Do not mix the two. Source: [the -nc repo](https://huggingface.co/ibm-granite/granite-speech-5.0-470m-turboctc-nc).
- 5.0 TurboCTC. The card (updated 2026-10-21) says 7 languages (en, fr, de, es, pt, it, ja), punctuation, 5.51% mean English WER on the leaderboard datasets against 5.78% for the earlier English-only release, 153,000 training hours, non-autoregressive CTC. The vendor's WER chart is an image, so I read only the stated mean. The catalog lists one language for its GGUF, so the GGUF may be the earlier English-only revision. Sources: [card](https://huggingface.co/ibm-granite/granite-speech-5.0-470m-turboctc), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- 4.1 2B. LS WER 1.31 (catalog). The card shows leaderboard results as images, so I read no mean. Sources: [card](https://huggingface.co/ibm-granite/granite-speech-4.1-2b), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- Safetensors only from IBM, so a runtime needs the GGUF from `handy-computer`. Source: [granite-speech-4.1-2b-gguf](https://huggingface.co/handy-computer/granite-speech-4.1-2b-gguf).

### Qwen3-ASR (Alibaba Qwen)

- Qwen3-ASR 1.7B and 0.6B, Apache 2.0, released January 2026. 30 languages plus 22 Chinese dialects, language ID built in. Source: [card](https://huggingface.co/Qwen/Qwen3-ASR-1.7B).
- Timestamps need a separate `Qwen3-ForcedAligner-0.6B` (11 languages, up to 5 minutes). Source: [card](https://huggingface.co/Qwen/Qwen3-ASR-1.7B). FluidAudio converted that aligner and rejected it as too large for on-device use. Source: [FluidAudio Models.md](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/Models.md).
- Cohere's table gives the 1.7B a mean of 5.76. Qwen's own card claims state of the art among open models without a per-set table in the text I read. Sources: [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026), [Qwen card](https://huggingface.co/Qwen/Qwen3-ASR-1.7B).
- The Open ASR repo's cost table lists Qwen3-ASR 1.7B, so it runs on the leaderboard. Source: [open_asr_leaderboard README](https://github.com/huggingface/open_asr_leaderboard/blob/main/README.md).
- GGUF per-language FLEURS WER from the `transcribe.cpp` card: English 3.23, German 4.25, Spanish 3.31, French 4.52, Hindi 7.84, Hungarian 32.84, Greek 29.22. Source: [handy-computer/Qwen3-ASR-1.7B-gguf](https://huggingface.co/handy-computer/Qwen3-ASR-1.7B-gguf).

### Canary (NVIDIA)

- Canary 1B v2 (CC BY 4.0, 25 European languages, 978M parameters, translation, word and segment timestamps). Card mean WER 7.15 on eight English sets, 749x RTFx on a GPU. Source: [card](https://huggingface.co/nvidia/canary-1b-v2). Long audio uses dynamic chunking with 1 s overlap. `istupakov` has an int8 ONNX (encoder 859 MB plus decoder 170 MB), but `parakeet-rs` does not list Canary. Source: [istupakov/canary-1b-v2-onnx](https://huggingface.co/istupakov/canary-1b-v2-onnx).
- Canary 1B flash (CC BY 4.0, 883M, en, de, es, fr, word timestamps): [card](https://huggingface.co/nvidia/canary-1b-flash). Mean 6.35 is my arithmetic over the card's eight per-set values (13.11, 9.85, 1.48, 2.87, 12.79, 1.95, 3.12, 5.63).
- Canary 180M flash (CC BY 4.0, 182M, four languages, "experimental" word timestamps): [card](https://huggingface.co/nvidia/canary-180m-flash). Catalog LS WER 1.94 at 218 MB.
- Canary-Qwen 2.5B (CC BY 4.0, English, 5.63 mean, 418x RTFx on a GPU). The card says training audio was capped at 40 s and longer input may degrade. Source: [card](https://huggingface.co/nvidia/canary-qwen-2.5b).
- Canary 1B v1 is CC BY-NC 4.0: [card](https://huggingface.co/nvidia/canary-1b).

### Moonshine (Useful Sensors / Moonshine AI)

- Moonshine Streaming (tiny 34M, small 123M, medium 245M), English, MIT. Card mean WER 12.01, 7.84, 6.65 on the leaderboard's eight sets. A sliding-window encoder with 80 ms lookahead. Sources: [medium card](https://huggingface.co/moonshine-ai/moonshine-streaming-medium).
- Medium at 6.65 beats Whisper large-v3 (7.44 in Cohere's table) at 296 MB (Q8_0 GGUF) against 3.1 GB. The card warns the decoder is autoregressive and can hallucinate or repeat on noise. Sources: [card](https://huggingface.co/moonshine-ai/moonshine-streaming-medium), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- The repo README says every model is MIT except the legacy non-English non-streaming models, which stay under the non-commercial Moonshine Community License. Source: [moonshine README](https://github.com/moonshine-ai/moonshine/blob/main/README.md). The Hugging Face license field reads `other` for `moonshine-base-ja`. Source: [moonshine-base-ja](https://huggingface.co/moonshine-ai/moonshine-base-ja).
- The original ONNX files (v1 tiny and base, with 4-bit and int8 variants, 20 MB to 80 MB) are in `UsefulSensors/moonshine`. Source: [file listing](https://huggingface.co/UsefulSensors/moonshine/tree/main).

### Kyutai STT

- `stt-2.6b-en` (English, 2.5 s delay) and `stt-1b-en_fr` (English and French, 0.5 s delay, semantic VAD). Weights CC BY 4.0. Streaming by design. The card says it works on audio up to 2 hours without changes. Word timestamps come from subtracting the fixed delay. Source: [card](https://huggingface.co/kyutai/stt-2.6b-en).
- Weights are 5.23 GB (2.6B) and 1.98 GB (1B) plus a 385 MB audio codec, all bf16 safetensors, with an MLX copy. Sources: [stt-2.6b-en](https://huggingface.co/kyutai/stt-2.6b-en), [stt-1b-en_fr](https://huggingface.co/kyutai/stt-1b-en_fr), [stt-2.6b-en-mlx](https://huggingface.co/kyutai/stt-2.6b-en-mlx).
- Mean English WER 6.40 for the 2.6B in Cohere's table. I found no mean for the 1B and no Apple Silicon speed. Source: [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026).
- Community GGUF builds exist (`cstr/kyutai-stt-1b-GGUF`, `cstr/kyutai-stt-2.6b-en-GGUF`), but they are not in the `transcribe.cpp` catalog and I did not check them. Source: [Hugging Face search](https://huggingface.co/models?search=kyutai%20stt%20gguf).

### Mistral Voxtral

- Voxtral Mini 3B (2507): Apache 2.0, 8 languages, 32k context with up to 30 minutes for transcription. Source: [card](https://huggingface.co/mistralai/Voxtral-Mini-3B-2507). The catalog's GGUF is 4.68B parameters including the audio tower, Q4_K_M 2.99 GB, LS WER 1.88, but only 4.0x on M4. Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- Voxtral Mini 4B Realtime (2602): Apache 2.0, 13 languages, natively streaming with configurable delay from 80 ms to 2.4 s, 480 ms recommended. Cohere's table gives it a mean of 7.68. M4 speed is 2.3x on the 11 s clip at Q8_0, so it is marginal as a live model. Sources: [card](https://huggingface.co/mistralai/Voxtral-Mini-4B-Realtime-2602), [Cohere card](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- Voxtral Small 24B: Apache 2.0, 48.5 GB safetensors, GGUF Q4_K_M 14.3 GB. Dropped. Source: [Voxtral-Small-24B-2507](https://huggingface.co/mistralai/Voxtral-Small-24B-2507).
- Neither card lists word timestamps. The catalog's capability list shows none. Source: [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).

### WhisperKit (Argmax) and FluidAudio

- WhisperKit lives in `argmax-oss-swift`, MIT, macOS 14 or later. Core ML weights are in `argmaxinc/whisperkit-coreml` (MIT). Argmax recommends `large-v3-v20240930_626MB` (large-v3-turbo compressed, 626 MB) for accuracy. Sizes in the repo folders: large-v3 turbo 632 MB, small 216 MB, distil-large-v3 594 MB and 1.5 GB. Streaming is in the CLI (`--stream`). The README publishes no WER or speed. Sources: [README](https://github.com/argmaxinc/argmax-oss-swift/blob/main/README.md), [file listing](https://huggingface.co/argmaxinc/whisperkit-coreml/tree/main).
- FluidAudio is Apache 2.0, macOS and iOS, models on the Neural Engine. It ships Parakeet TDT v2 and v3 (CC BY 4.0 in `FluidInference/*-coreml`), Parakeet Ultra (632 MB repo), Unified, Nemotron streaming, Cohere, SenseVoice, Paraformer and others. Its docs say v3 is about 480 MB and 149x to 152x realtime on LibriSpeech test-clean on an M5 Pro with 2.27% WER, and Ultra measures 2.13%. Vendor numbers. Sources: [Models.md](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/Models.md), [Benchmarks.md](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/Benchmarks.md), [v3 Core ML repo](https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml), [Ultra Core ML repo](https://huggingface.co/FluidInference/parakeet-ultra-coreml).
- FluidAudio's v3 repo holds many encoder variants (3.6 GB total), so a pinned download needs a file subset. Source: [repo listing](https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/tree/main).
- This is the same weights as Voz (a Parakeet v3 Core ML build, per the [earlier note](../../local-ai/research/05-stt-models-and-endpoints.md)), under permissive licenses and without Desert Ant's license terms.

### sherpa-onnx and k2

- Apache 2.0. Runs on macOS arm64. Supported models include Parakeet TDT v2 int8, Whisper, Moonshine, SenseVoice and Zipformer (transducer and CTC) in English, Chinese, Korean, French and other languages. Source: [README](https://github.com/k2-fsa/sherpa-onnx/blob/master/README.md).
- The English Zipformer models are from 2023. I found no leaderboard row for them. They are small (the README lists a 20M streaming one for Cortex A7), so they would only be a low-end choice. Source: [README](https://github.com/k2-fsa/sherpa-onnx/blob/master/README.md).
- SenseVoice Small: HF license field is `other` ("model-license", FunASR). I did not read it. Fun-ASR-Nano says Apache 2.0 on Hugging Face while the catalog lists `other`, which needs a look before any use. Sources: [SenseVoiceSmall](https://huggingface.co/FunAudioLLM/SenseVoiceSmall), [Fun-ASR-Nano-2512](https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512), [catalog.db](https://github.com/handy-computer/transcribe.cpp/releases/latest/download/catalog.db).
- sherpa-onnx's value for Myna is small. Every model it runs that matters here also runs through `parakeet-rs`, whisper.cpp or `transcribe.cpp`.

### `transcribe.cpp` and `NeMo-Speech.cpp`

- `transcribe.cpp` README: "16 model families and 60+ variants, streaming and batch", with a `catalog.db` carrying license, languages, quantization sizes, WER and per-machine speed for each variant. Metal on by default on Apple Silicon. Machines in the catalog are M4, M4 Max and a Ryzen 4750U. Source: [README](https://github.com/handy-computer/transcribe.cpp/blob/main/README.md).
- GGUF files are ungated and licensed per model (the Hugging Face cards inherit the upstream license). The ones I checked: Parakeet and Canary v2 CC BY 4.0, Whisper turbo MIT, Qwen3-ASR, Granite and Cohere Apache 2.0, Nemotron 3.5 `other` (OpenMDW-1.1 upstream). Sources: [handy-computer on Hugging Face](https://huggingface.co/handy-computer), the individual model pages named above.
- `NeMo-Speech.cpp` is NVIDIA's own ggml runtime, Apache 2.0, with prebuilt macOS releases and a local OpenAI-compatible server. It supports fewer models (Nemotron 3.5 ASR, Nemotron Speech Streaming, Parakeet TDT v3, Parakeet CTC 1.1B, the 30B Transcribe model). Its GGUF files sit in NVIDIA's own repos (Parakeet TDT v3 Q8_0 714 MB, Nemotron 3.5 ASR Q8_0 742 MB, Nemotron EN Q8_0 700 MB). Sources: [README](https://github.com/NVIDIA/NeMo-Speech.cpp/blob/main/README.md), [parakeet-tdt-0.6b-v3 files](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/tree/main), [nemotron-3.5-asr-streaming-0.6b files](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b/tree/main).

### Nemotron 3.5 Transcribe 30B-A4B

- NVIDIA's speech-LLM for complete recordings up to one hour, 40 languages, word timestamps and speaker labels, OpenMDW-1.1, released October 2026. 67.5 GB BF16, FP8 and NVFP4 variants. Card claims 4.71 mean English WER on nine public sets (against 4.94 for Qwen3-ASR 1.7B) and 10.98 on long-form (against 13.37 for Parakeet TDT v3), vendor figures dated 2026-10-12. Source: [card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B).
- Listed hardware is data-center GPUs only. Community GGUF quants range from 18.7 GB (MXFP4) to 65.9 GB (BF16). Source: [prithivMLmods GGUF](https://huggingface.co/prithivMLmods/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B-GGUF).
- FluidAudio ships "Nemotron 3.5 Transcribe Lite", the model's roughly 600M encoder plus CTC timestamp head without the 30B language model. It reports a 49.5-minute meeting in 5.5 s on an M5 Pro, 26.4% WER on AMI (a hard meeting set). Source: [FluidAudio Models.md](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/Models.md).

## Open questions

1. **Does `transcribe.cpp` link next to whisper.cpp?** Both bundle ggml. `whisper-rs` pins one ggml version, `transcribe.cpp` another. Two copies of the same symbols can collide. A spike has to build both into the Tauri binary. If they collide, the options are replacing `whisper-rs` with `transcribe.cpp`'s own Whisper (it supports Whisper models and reports the same LS WER) or using `NeMo-Speech.cpp` for Nemotron only.
2. **How stable is `transcribe.cpp`?** First Hugging Face uploads date from April 2026, and the repo is a few months old (2,140 stars). I did not read its release tags, API stability notes or changelog. Source for the star count: [GitHub API](https://api.github.com/repos/handy-computer/transcribe.cpp).
3. **Does `parakeet-rs` load TDT v2?** The README's table lists v3 only. v2 has the same architecture, and `istupakov` ships int8 files for both. Quick to test.
4. **Can `parakeet-rs` run int8 for the newer Parakeet derivatives?** `altunenes/parakeet-rs` hosts fp32 (about 2.5 GB) for Ultra, Unified and both Nemotron models. Only Orukeet and the `istupakov` repos have int8. Someone has to export int8 or test fp32 memory use on a 16 GB Mac.
5. **Which accuracy label will Myna print?** The Open ASR Leaderboard CSVs are not public, so any "leaderboard WER" in `local.json` is copied from vendor cards. The alternatives are the catalog's LibriSpeech WER (comparable but easy) or Myna's own run on meeting audio. The map's fog item on this is still open.
6. **Maximum audio per call.** The catalog marks Qwen3-ASR, Granite, Cohere and Canary as "hard-cap" long-form without publishing the cap, and `parakeet-rs` limits TDT to 4 to 5 minutes. Myna's chunker needs a per-model limit. I did not read the per-model docs under `transcribe.cpp/docs/models/`.
7. **Memory on small Macs.** No source here gives resident memory for any model on Apple Silicon, only download size. Cohere's 8.4 GB fp32 note is the one warning. The 2B audio-LLM class (Granite, Qwen3-ASR 1.7B, Cohere) needs a measurement before anyone calls it fine on an 8 GB Mac.
8. **Licenses to read in full.** NVIDIA Open Model License sections 2 and 3, OpenMDW-1.1, FunASR Model License (SenseVoice), the Moonshine Community License, and CC BY-SA 4.0 for Orukeet. I read the NVIDIA license's opening statement that models are commercially usable and derivatives may be distributed, and nothing past that. Source: [NVIDIA Open Model License](https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/).
9. **Granite 5.0 TurboCTC language count.** The card says 7 languages (updated 2026-10-21), the catalog says 1. Check which revision the GGUF holds before listing it as multilingual.
10. **Diarization pairing.** Models without word timestamps (Cohere, Qwen3-ASR, Granite 4.1 2B, Voxtral, Moonshine) cannot align to Myna's diarizers by themselves. Meeting transcription would need a forced aligner or segment-level matching. Whisper, Parakeet, Canary and Nemotron give timestamps.
