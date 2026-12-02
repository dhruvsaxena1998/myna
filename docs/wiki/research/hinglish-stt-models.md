# Best Hugging Face model for Hinglish (round 2)

Researched 2026-11-18. This follows `hinglish-stt.md` and corrects it where noted. Four agents worked on it: a Hugging Face Hub sweep, a benchmark and dataset search, a check of Myna's runtimes, and a local test on 30 real code-switched clips. Code-switched numbers come from model authors or single third parties unless stated. Anything marked (inferred) is a reading, not a published claim.

## Answer

| Use | Model | Why |
|---|---|---|
| Best open model for Hinglish | [Trelis/tara](https://huggingface.co/Trelis/tara) (Whisper large-v3 fine-tune, Apache-2.0, Jul 2026) | Only model whose output matches the mixed style (Hindi in Devanagari, English in Latin). Best in our local test: 12.7 WER on 29 MUCS code-switched clips |
| Best that Myna runs today | Whisper Hinglish (Apex), already shipped | Best whisper.cpp model in our test on script-independent scoring (21 WER / 8 CER after transliteration), and the fastest (3.1x realtime on 6 s clips) |
| Free win, no new model | whisper-large-v3-turbo with language pinned to `hi` | `auto` wrote Urdu script for 8 of 30 clips. Pinning `hi` cut WER from 44.6 to 31.7 |
| Don't add | ARTPARK whisper-large-v3-vaani-hindi | Writes English words in Devanagari ("प्रॉब्लम स्टेटमेंट"), 52.7 WER, slowest |
| Best cloud | ElevenLabs Scribe v2 | Top or near top on every independent Hinglish source (below) |

## Local test

Setup: 30 clips (186 s, 23 speakers) from the MUCS 2021 Hindi-English blind test ([dianavdavidson/mucs-hinglish-blindtest](https://huggingface.co/datasets/dianavdavidson/mucs-hinglish-blindtest), CC BY 4.0). Every clip has 15-70% English words. References are mixed script. whisper.cpp 1.8.4 with Metal. Tara ran in PyTorch with a hand-written greedy decoder. Scripts and outputs are in `/tmp/hinglish-eval`.

| Model | Language | Output script | WER | Translit WER / CER | Speed |
|---|---|---|---|---|---|
| large-v3-turbo q5_0 | auto | Devanagari 62% / Latin 20% / Urdu 18% | 44.6 | 37.6 / 26.3 | 2.5x |
| large-v3-turbo q5_0 | hi | Devanagari / Latin | 31.7 | 25.9 / 10.4 | 2.5x |
| Apex q8_0 | hi (en and auto are the same) | Latin | 71.8 | **21.1 / 8.0** | 3.1x |
| vaani-hindi q5_0 | hi | Devanagari | 52.7 | 43.0 / 18.2 | 0.9x |
| Tara fp16 | hi + `<\|mixedcode\|>` | Devanagari / Latin | **12.7** (29 clips) | 10.6 / 6.3 | not comparable |

Notes:
- Apex's plain WER is high only because it writes Hindi in Latin letters. Read its translit columns.
- Tara got stuck repeating a phrase on one clip (98 insertions), which gives 38.7 WER on all 30. Our decoder had no repetition guard. whisper.cpp's fallback would likely prevent this (inferred).
- The transliteration score is a rough sound-based skeleton. It favors Apex's style. Use it to rank, not as an absolute number.
- 30 read-aloud tutorial clips is a small sample, and it is not meeting speech.

One example clip, REF `schematics का उपयोग करके इस problem statement को परिभाषित करते हैं`:
- turbo hi: `स्केमाटिक्स का उप्योग करके इस problem statement को परिवाशित करते हैं`
- Apex: `Iske matics ka upyog karke is problem statement ko paribhaashit karte hain.`
- vaani: `स्कैमेटिक्स का उपयोग करके इस प्रॉब्लम स्टेटमेंट को परिभाषित करते है`
- Tara: `schematics का उपयोग करके इस problem statement को परिभाषित करते हैं।`

## Published code-switched evidence

Rows that use different sets or metrics can't be compared.

| Model | Result | Source |
|---|---|---|
| Scribe v2 | 8.45 OI-WER on Voice Arena Hindi (code-mixed phone calls); CoSHE 12.43, CS-FLEURS 7.57, HiACC adult 16.98 WER; 8.1 WER on Specific bench-1 | [Open ASR Leaderboard](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard), [Trelis card](https://huggingface.co/Trelis/whisper-hinglish-preview), [Specific Labs](https://www.withspecific.com/benchmarks/speech-to-text) |
| Sarvam Saaras v3 (codemix) | CoSHE 11.47, CS-FLEURS 16.47, HiACC adult 14.44 | Trelis card |
| Trelis Tara / hinglish-preview | Tara: CS-FLEURS 8.37, CoSHE-500 14.41. Preview: CoSHE 13.67, CS-FLEURS 10.19 | [Tara card](https://huggingface.co/Trelis/tara), preview card |
| IndicConformer 600M | 8.78 OI-WER, Voice Arena | Leaderboard |
| Qwen3-ASR 1.7B / 0.6B | 12.74 / 18.57 OI-WER, Voice Arena | Leaderboard |
| Nemotron 3.5 streaming 0.6B | 14.18 OI-WER, Voice Arena; 42.09 WER on 487 MUCS clips | Leaderboard, [addyo07](https://huggingface.co/addyo07/nemotron-3.5-0.6b-hinglish) |
| Nemotron 3.5 Transcribe 30B-A4B | 19.28 WER on MUCS 2021 Hindi-English | [card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B) |
| Whisper large-v3 / turbo | 29.86 / 41.55 OI-WER, Voice Arena; large-v3 at 28-34 WER on the four Trelis sets | Leaderboard, Trelis card |
| ARTPARK vaani-hindi | CoSHE 73.96 WER | Trelis card |
| Oriserve Apex | none published; only our local test | — |

## Runtime fit for Myna

| Model | Loads today? | Work |
|---|---|---|
| Apex | yes | shipped (`models/local.json`, `language: "en"`) |
| Oriserve Prime | yes, whisper.cpp | catalog entry; only third-party GGMLs with no downloads (BuilderHelm q8_0, 1.66 GB) |
| Tara | **no** | 51,904-token vocab. whisper.cpp reads the language count from vocab size, so the special-token ids shift. There is also no way to insert `<\|mixedcode\|>`. Options: patch whisper.cpp (vocab handling plus an extra prompt token), or use another runtime (CoreML [jatsharma](https://huggingface.co/jatsharma/whisper-hinglish-tara-coreml), MLX [mayank-dubey-ai](https://huggingface.co/mayank-dubey-ai/tara-mlx), sherpa-onnx int8 [mtr1920](https://huggingface.co/mtr1920/sherpa-onnx-whisper-tara-int8)) |
| Nemotron 3.5 streaming 0.6B | yes, parakeet-rs 0.4.4 already includes it | about 30 lines: a `Transcriber` wrapper in `runtime.rs`, an `ENGINES` entry in `models.rs`, a catalog entry (2.6 GB fp32), `set_target_lang("hi")` |
| IndicConformer 600M | no | AI4Bharat's split-graph ONNX, its own Python decoder, gated. Hundreds of lines |
| Indic-Transcribe Flex / Core (Canary) | no | parakeet-rs has no Canary loader. Custom share-alike license, gated |
| SraVaani 1.0 (430M FastConformer, MIT, gated) | unknown | ships as TorchScript; parakeet-rs's export scripts might handle it, unchecked |
| Qwen3-ASR, Voxtral | no | llama.cpp mtmd binding, which llama.cpp calls "highly experimental" |
| Apple SpeechTranscriber `hi-IN` | Swift | locale follows the Mac's language (`AppleSpeech.swift:27-30`). Needs a locale argument from Rust |

## Corrections to `hinglish-stt.md`

1. The "MUCS" numbers for IndicWhisper (12.0), ARTPARK (14.6) and Tara (10.79) are on Vistaar's MUCS Hindi test. That test is plain Devanagari Hindi: 0 of 300 sampled rows contain Latin. They are not code-switched scores. The real code-switched blind test has English words in Latin in most rows.
2. Code-switched numbers now exist for Scribe v2, Saaras v3, Nova-3, Whisper, Nemotron and Qwen3-ASR (table above). Apex is still the only gap, and our local test is the only data on it.
3. Indic-Transcribe Flex has mixed and romanized output modes. Only Core writes English in Devanagari.
4. The Nemotron streaming repo moved to [nvidia/nemotron-3.5-asr-streaming-0.6b](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b).
5. The per-model `language` field exists since 3e7feec (`models.rs:74-76`, `runtime.rs:161`), so step 1 of the old recommendation is partly done.

## Recommendation

1. **Now:** set `"language": "hi"` on the Whisper catalog entries, or expose a language setting, for users who speak Hindi. It is one field and it removed the Urdu-script failure in our test. Keep Apex as the Hinglish default for users who want Latin output.
2. **Next, if mixed script matters:** Tara. It is the only model tested that writes `schematics का उपयोग` the way people read Hinglish. The cheapest path is a whisper.cpp patch for its vocabulary and the `<|mixedcode|>` token, then a GGML conversion we host. Run it on a real Myna meeting recording first, and check timestamps, because its card examples use `<|notimestamps|>`.
3. **Benchmark, don't ship blind:** Nemotron 3.5 0.6B through parakeet-rs. It is cheap to wire up and scores 14.18 on the leaderboard, but it got 42% on MUCS clips in a third-party test.
4. **Cloud:** Scribe v2 via OpenRouter (the earlier note's plan stands).

## Not checked

- No model was run on Myna's own meeting audio or on chunks longer than about 6 s.
- Timestamps for Tara, Apex and Nemotron on long audio.
- Whether Tara's MLX or CoreML builds keep the `<|mixedcode|>` mode.
- Myna's full-precision turbo file. The test used a q5_0 copy from another app.
- Phi-4-multimodal, Gemma 3n audio and Dolphin model cards.
