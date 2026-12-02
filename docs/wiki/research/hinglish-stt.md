# Hinglish speech-to-text for Myna

Researched 2026-11-18. Primary sources only (model cards, vendor docs, papers, the AI4Bharat/Josh Talks benchmark). Vendor numbers are vendor-reported unless stated. Anything marked (inferred) is my reading, not a published claim. Nothing was downloaded or run except a one-line Swift probe of `SpeechTranscriber.supportedLocales` on this Mac.

## TL;DR

1. **Try first, no new model.** Myna's Whisper runs with `language = "auto"` (`src-tauri/src/runtime.rs:160`). whisper.cpp detects the language once per `full()` call from the first 30 s of audio (`whisper.cpp/src/whisper.cpp:6812-6815` in `whisper-rs-sys-0.15.0`), so each 4-minute meeting chunk (`meeting.rs:375`) is locked to whichever language its first 30 s sounded like (inferred). Two cheap changes are worth testing on a real Hinglish recording. Pin the language to `hi` instead of `auto`. Add a romanized Hinglish sentence to the initial prompt, which already comes from the user's vocabulary (`runtime.rs:165-167`). OpenAI's guide lists "selecting a preferred writing system for a language" as a use of the prompt ([OpenAI STT guide](https://developers.openai.com/api/docs/guides/speech-to-text)). A user can test the prompt half today by putting a Hinglish sentence in Vocabulary (inferred).
2. **Local model to add: Oriserve Whisper-Hindi2Hinglish-Apex.** It is a fine-tune of Whisper large-v3-turbo (809M params), Apache-2.0, and writes Hinglish in Latin script. Its card reports FLEURS 29.8 / Common Voice 36.0 / IndicVoices 47.6 WER against 50.8 / 61.9 / 82.6 for large-v3, scored against transliterated references ([card](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex)). It has the same architecture as the turbo model Myna ships, and whisper.cpp GGML conversions already exist (q5_0 is 574 MB). Adding it is a `models/local.json` entry plus a per-model language setting. The catch is that nobody has published a code-switched (MUCS) number for it, and its timestamps are untested.
3. **Cloud: try ElevenLabs Scribe v2 through OpenRouter first, then build a Sarvam adapter.** On the independent Voice of India benchmark, Hindi OI-WER is Sarvam Audio 5.0, Saarika 2.5 6.2, Scribe v2 7.7, Deepgram Nova-3 13.0, GPT-4o Transcribe 34.0 ([Voice of India](https://voiceofindiablogs.ai.joshtalks.com/)). `elevenlabs/scribe-v2` is listed on OpenRouter's `/audio/transcriptions` at about $0.22/h ([OpenRouter models](https://openrouter.ai/api/v1/models?output_modalities=transcription)), so Myna's existing Endpoint path may already work with it. Whether OpenRouter returns `segments` for it is not documented, and Myna's Endpoint test reports exactly that failure. Sarvam's `saaras:v3`/`v4` has the best output for meeting notes (a `codemix` mode with English words in Latin and Hindi in Devanagari) but is not OpenAI-compatible, so it needs its own adapter.

## Comparison

WER is not comparable across rows: benchmarks, normalization and reference script differ. "OI-WER" accepts valid spelling and transliteration variants.

| Model | Where it runs | Hindi accuracy (benchmark) | Code-switched number | Hinglish output script | Timestamps | Size | License | Myna fit |
|---|---|---|---|---|---|---|---|---|
| Whisper large-v2 | whisper.cpp | FLEURS 21.5, CV9 21.9 WER ([paper](https://ar5iv.labs.arxiv.org/html/2212.04356) T11, T13) | none | auto-detected, one language per call | segment | 1.55B | MIT | shipped as v3 |
| Whisper large-v3-turbo | whisper.cpp | no per-language figure on [card](https://huggingface.co/openai/whisper-large-v3-turbo) | none | same | segment | 809M | MIT | shipped |
| Oriserve Hindi2Hinglish-Apex | whisper.cpp (GGML exists) | FLEURS 29.8, CV 36.0, IndicVoices 47.6 WER vs romanized refs ([card](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex)) | none | Latin (romanized) | Whisper segments, untested | 809M, q5_0 574 MB | Apache-2.0 | catalog entry + language pin |
| ARTPARK whisper-large-v3-vaani-hindi | whisper.cpp (GGML exists) | Kathbath 8.85, FLEURS 11.2, MUCS 14.6 WER ([card](https://huggingface.co/ARTPARK-IISc/whisper-large-v3-vaani-hindi)) | MUCS 14.6 (the card does not say which MUCS split) | Devanagari (inferred from `language="hi"`) | Whisper segments | 1.54B, q5_0 1.08 GB | Apache-2.0 | catalog entry + language pin |
| AI4Bharat IndicWhisper (Vistaar) | HF Transformers, no GGML found | Kathbath 10.3, FLEURS 11.4, MUCS 12.0 WER ([Vistaar](https://github.com/AI4Bharat/vistaar)) | MUCS 12.0 | Devanagari (inferred) | not stated | medium (inferred from path) | MIT | needs conversion |
| AI4Bharat IndicConformer 600M | ONNX via `trust_remote_code` | Vaani 13.2 WER ([card](https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual)); VoI 8.2 OI-WER | none | native script | not stated | 600M | MIT, gated | new runtime glue |
| Indic-Transcribe core (Bodhan/AI4Bharat) | NeMo / Transformers | VoI Hindi 3.5 OI-WER ([card](https://huggingface.co/bodhan-ai/indic-transcribe-core)) | handles code-mix | Devanagari only, English words too | not stated | 1.2B, 4.6 GB | Indic Open Model License, gated | Canary arch, not in parakeet-rs |
| NVIDIA Nemotron 3.5 ASR Streaming Multilingual | ONNX via parakeet-rs (supported) | FLEURS 6.8-8.2 WER (LangID), 8.2-11.5 (auto); Vaani 20.2 ([card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-ASR-Streaming-Multilingual-0.6b)) | none; a third-party test puts it at 42% on conversational Hinglish ([addyo07](https://huggingface.co/addyo07/nemotron-3.5-0.6b-hinglish)) | Devanagari (inferred) | not stated | 600M | OpenMDW-1.1 | export to ONNX, loader exists |
| Parakeet TDT v3 / Canary-1b-v2 | shipped | no Hindi (25 European languages) | n/a | n/a | yes | 600M | CC BY 4.0 | no |
| Apple SpeechTranscriber | macOS | none published | none | Latin, per a third-party test (unverified) | yes | system | system | shipped; `hi-IN` supported |
| Meta Omnilingual ASR | fairseq2/PyTorch | VoI 13.7 (7B) / 14.9 (1B) OI-WER | none | native script (inferred) | not mentioned | 300M-7.8B | Apache-2.0 | new runtime |
| Meta MMS-1b-all, SeamlessM4T v2 | PyTorch | none for Hindi | none | native script (inferred) | no | 1B / 2.3B | CC-BY-NC 4.0 | non-commercial, skip |
| Sarvam saaras:v3/v4 | cloud | IndicVoices ~19% avg over 10 languages ([blog](https://sarvam.ai/blogs/asr)); Saarika 2.5 VoI 6.2 | none published | choose: Devanagari, Latin, or codemix | chunk-level | n/a | API | needs adapter |
| ElevenLabs Scribe v2 | cloud, also on OpenRouter | VoI 7.7 OI-WER; Scribe v1 FLEURS 5.5 ([vendor](https://elevenlabs.io/speech-to-text/hindi)) | none | per-language script ([docs](https://elevenlabs.io/docs/capabilities/speech-to-text)) | words | n/a | API | maybe via OpenRouter |
| Deepgram Nova-3 `multi` | cloud, also on OpenRouter | VoI 13.0 OI-WER | none | not documented | words | n/a | API | maybe via OpenRouter |
| AssemblyAI STT-3.7 / Universal | cloud | VoI 19.3 (Universal) | none | Devanagari in docs example | words | n/a | API | own REST |
| OpenAI gpt-4o-transcribe / mini | cloud | VoI 34.0 / 19.6 OI-WER | none | not documented | none (`json` only) | n/a | API | no segments, unusable |
| Groq / OpenRouter Whisper large-v3 | cloud | as Whisper | none | as Whisper | segments | n/a | API | works today |

## 1. Local candidates

### Whisper as shipped

- The Whisper paper reports Hindi WER of 21.5 on FLEURS and 21.9 on Common Voice 9 for large-v2, and 26.8 / 31.5 for medium (Tables 11 and 13, [paper](https://ar5iv.labs.arxiv.org/html/2212.04356)). Small is 38.4 / 43.6. Myna's `whisper-small` is a poor Hindi choice on these numbers.
- OpenAI publishes no per-language table for large-v3 or turbo in text form. The turbo card says turbo cut decoder layers from 32 to 4 with "a minor quality degradation" and gives no per-language figure ([card](https://huggingface.co/openai/whisper-large-v3-turbo)). ElevenLabs lists large-v3 at 33.3% Hindi FLEURS WER, a competitor's number ([ElevenLabs](https://elevenlabs.io/speech-to-text/hindi)).
- On Voice of India, Whisper large-v3-turbo output an English phrase ("I m not a cent") for a Hindi utterance ([Voice of India](https://voiceofindiablogs.ai.joshtalks.com/)). That matches the failure `auto` invites when the first 30 s of a chunk sound English (inferred).
- whisper.cpp picks one language per `full()` call from offset 0 (`whisper.cpp:6812-6815`). Code-switching inside a chunk is never re-detected (inferred from the code).

### Hindi and Hinglish Whisper fine-tunes

- **Oriserve Hindi2Hinglish family**, all Apache-2.0. Apex is the turbo fine-tune (809M, Oct 2025). Prime is a large-v3 fine-tune (about 2B in F32 per its card, FLEURS 28.7, CV 32.4, IndicVoices 60.8). Swift is a whisper-base fine-tune (73M). The Apex card says it transcribes Hindi speech into Latin script and that WER was computed against transliterated Hinglish references. That is why the large-v3 baselines look so bad (50 to 80%): large-v3 writes Devanagari. Sources: [Apex](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex), [Prime](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Prime), HF API for Swift's base model and param count.
- The Prime card's usage example sets `language="en"` ([Prime](https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Prime)). Myna's `auto` would likely detect `hi` and fight the fine-tune, so the catalog needs a per-model language (inferred).
- Conversions on Hugging Face (all third-party, near-zero downloads): GGML for Apex at `Marquestra/Whisper-Hindi2Hinglish-Apex-GGML` (fp16 1,624,555,275 bytes, q8_0 874 MB, q5_0 574 MB), `voquill/...-apex-ggml` (q5_1 624 MB), and others; CoreML/WhisperKit at `kumargaurav9013/whisper-hindi2hinglish-apex-coreml`; ONNX at `onnx-community/Whisper-Hindi2Hinglish-Apex-ONNX`. The fp16 file is the same byte size as Myna's `ggml-large-v3-turbo.bin`, consistent with an unchanged architecture. Source: HF model tree API.
- **ARTPARK-IISc whisper-large-v3-vaani-hindi**, Apache-2.0, about 718 h of Hindi from Vaani, Gramvaani, IndicVoices, FLEURS, IndicTTS and Common Voice. WER: Kathbath 8.85, FLEURS 11.20, MUCS 14.60, CV 13.84, Vaani 24.66 ([card](https://huggingface.co/ARTPARK-IISc/whisper-large-v3-vaani-hindi)). The card's model tree says `openai/whisper-small` while the text says large-v3; the 1.54B parameter count matches large-v3. GGML q5_0 exists (`JoaoZaokk/whisper-large-v3-vaani-hindi-ggml`, 1,081,140,203 bytes). This is the best published Hindi Whisper, but it writes Devanagari, and it runs at large-v3 speed, not turbo.
- **AI4Bharat IndicWhisper** (Vistaar): Hindi WER Kathbath 10.3, FLEURS 11.4, CV 15.0, MUCS 12.0, Gramvaani 26.8, against 18.6 average for NVIDIA's large Hindi conformer and 23.9 for Google STT ([Vistaar](https://github.com/AI4Bharat/vistaar)). MIT. Shipped as a zip of an HF checkpoint, base model probably medium (inferred from the example path). No GGML found.
- **collabora** has whisper tiny through large-v2 Hindi fine-tunes and faster-whisper (CTranslate2) builds, no published WER read here. Source: HF search API.
- **MUCS 2021** is the Hindi-English code-switching benchmark: 89.85 h train, 6.24 h blind test, baseline 32.45 WER for the code-switch subtask across both pairs ([Diwan et al., Interspeech 2021](https://www.isca-archive.org/interspeech_2021/diwan21_interspeech.pdf)). A later paper reports a 25.53 Hindi-English baseline and 21.77 for its wav2vec 2.0 system ([arXiv 2203.16578](https://arxiv.org/pdf/2203.16578)). None of the Hinglish-specific models above report MUCS.

### Conformer and NeMo models

- **NVIDIA Nemotron 3.5 ASR Streaming Multilingual 0.6B** lists `hi-IN` among its 19 "transcription-ready" locales. English is `en-US` and `en-GB` only. Hindi FLEURS WER is 6.81 to 8.13 with a language ID given, 8.23 to 11.47 on auto-detect, and 20.2 on Vaani. The card does not address code-switching within an utterance. OpenMDW-1.1, commercial use allowed. Released 2026-06-04 ([card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-ASR-Streaming-Multilingual-0.6b)).
- parakeet-rs already loads Nemotron 3.5 multilingual and exposes a target-language setting ([parakeet-rs](https://github.com/altunenes/parakeet-rs)). Myna pins `parakeet-rs = 0.4.4` (`src-tauri/Cargo.toml:29`), so whether that version has the loader needs checking.
- A third-party Hinglish fine-tune measured the base Nemotron 3.5 at 42.09% WER on clean conversational Hinglish and 25.10% on conversational Hindi (sherpa-onnx INT8). Its own fine-tune reached 35.83% and was rejected by its QA audit ([addyo07](https://huggingface.co/addyo07/nemotron-3.5-0.6b-hinglish)). That is one small private test set, but it is the only code-switched number found for any local model.
- **IndicConformer 600M** (AI4Bharat): hybrid CTC/RNNT, 22 languages, MIT, gated. Hindi 13.2 WER on Vaani; runs through `trust_remote_code` with ONNX Runtime underneath ([card](https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual)). 8.2 Hindi OI-WER on Voice of India. Its graph and tokenizer are not a parakeet-rs format, so Myna would need new glue (inferred).
- **Indic-Transcribe core**: Canary-1b-v2 fine-tune, 1.2B, 4.6 GB, 3.5 Hindi OI-WER on Voice of India against 10.7 for Saaras V3 averaged over 25 languages. It handles code-mixed speech but writes English words in Devanagari. Custom license that needs sign-off to host as an API, gated ([card](https://huggingface.co/bodhan-ai/indic-transcribe-core)). parakeet-rs does not list Canary.
- **Parakeet TDT v3 and Canary-1b-v2** cover 25 European languages and no Hindi (`models/local.json` description; [Voz card](https://huggingface.co/desert-ant-labs/voz) lists the 25).

### Meta and Apple

- **Omnilingual ASR**: 300M to 7B CTC and LLM variants, Apache-2.0, fairseq2 runtime, no timestamps mentioned ([card](https://huggingface.co/facebook/omniASR-LLM-7B)). Voice of India Hindi: 13.7 (7B) and 14.9 (1B) OI-WER. Worse than IndicConformer and needs a new runtime.
- **MMS-1b-all** and **SeamlessM4T v2** are CC-BY-NC 4.0 ([MMS](https://huggingface.co/facebook/mms-1b-all), [Seamless](https://huggingface.co/facebook/seamless-m4t-v2-large)). Non-commercial, so skip.
- **Apple SpeechTranscriber** on this Mac (macOS 27) reports 45 supported locales including `hi-IN` and `en-IN`. Only the English locales are installed (probe of `SpeechTranscriber.supportedLocales` / `installedLocales`). Myna picks the transcriber locale from `Locale.current` (`src-tauri/swift/Sources/MynaSwift/AppleSpeech.swift:27-30`), so a Mac set to English never uses `hi-IN`. Apple documents no code-switching and publishes no Hindi accuracy. A third-party comparison says Apple returned Latin transliteration for Hindi ([whispernotes](https://whispernotes.app/pl/blog/apple-speech-vs-whisper)), not verified here.

## 2. Cloud options

Myna's Endpoint posts 4-minute WAV chunks to `{url}/audio/transcriptions` with `model`, `response_format=verbose_json` and `timestamp_granularities[]=segment`, Bearer auth, and fails if the reply has no `segments` (`src-tauri/src/ai.rs:421-440`). It sends no `language` or `prompt`.

| Service | Hindi (Voice of India OI-WER) | Code-switching claim | Script control | Works with Myna's Endpoint today | Price per hour |
|---|---|---|---|---|---|
| Sarvam saaras:v3/v4 | Saarika 2.5: 6.2; Sarvam Audio: 5.0 | yes, `codemix` mode | `transcribe`, `translit`, `codemix` | no: `/speech-to-text`, 30 s REST limit, batch job API for long files | Rs 0.49/min, about Rs 29.4/h (about $0.33, inferred) |
| ElevenLabs Scribe v2 | 7.7 | v3 takes expected languages | each language in its own script | maybe, via OpenRouter `elevenlabs/scribe-v2` | $0.20 direct, $0.22 on OpenRouter |
| Deepgram Nova-3 `multi` | 13.0 | "handles mid-sentence language switches" | not documented | maybe, via OpenRouter `deepgram/nova-3` | $0.31 direct multi, $0.26 on OpenRouter |
| AssemblyAI STT-3.7 | Universal: 19.3 | English-Hindi code switching | Devanagari in docs example | no: `/v2/transcript` | $0.21 |
| Google Chirp 3 | not on VoI | `auto` picks the most prevalent language | none | maybe, via OpenRouter `google/chirp-3` | $0.96 standard, $0.18 dynamic batch |
| OpenAI gpt-4o-transcribe / mini | 34.0 / 19.6 | none | none | no, returns no segments | $0.36 / $0.18 |
| OpenAI gpt-transcribe | not on VoI | `languages[]` for code-switching | none | segments not documented | $0.27 |
| Groq / OpenRouter Whisper large-v3 | not on VoI | no | prompt only | yes | $0.11 Groq, about $0.03 OpenRouter |

Sources for this table follow.

- **Voice of India** is a 536-hour benchmark of unscripted telephone conversations in 15 languages from Josh Talks with AI4Bharat and IIT Madras. OI-WER scores against a lattice of valid spellings and transliterations. There is no code-mixed score ([Voice of India](https://voiceofindiablogs.ai.joshtalks.com/), [OI-WER code](https://github.com/AI4Bharat/OIWER-Orthographically-Informed-Benchmarking-for-ASR/tree/master)). It is the only benchmark found that scores most of these providers on Hindi with one method.
- **Sarvam.** `POST https://api.sarvam.ai/speech-to-text`, multipart with `file`, `model` (`saaras:v4` default, `saaras:v3`), `mode`, `language_code` (`hi-IN`, `en-IN`, `unknown`), `with_timestamps` for chunk-level `timestamps.start_time_seconds`/`end_time_seconds`. REST is for audio under 30 s. The batch API takes files up to 2 hours with diarization for up to 20 speakers, and you poll a job ([transcribe API](https://docs.sarvam.ai/api-reference-docs/speech-to-text/transcribe), [batch](https://docs.sarvam.ai/api-reference-docs/speech-to-text/apis/batch)). The docs' Hindi example in each mode: `transcribe` gives "मेरा फोन नंबर है 9840950950", `translit` "mera phone number hai 9840950950", `codemix` "मेरा phone number है 9840950950" ([Saaras docs](https://docs.sarvam.ai/api-reference-docs/getting-started/models/saaras)). Bearer auth is accepted ([auth](https://docs.sarvam.ai/api-reference-docs/authentication)), but no `/audio/transcriptions` route is documented and OpenRouter does not list Sarvam. Pricing is Rs 0.49/min real-time or batch, Rs 0.59/min with diarization, Rs 100 free credit ([pricing](https://www.sarvam.ai/api-pricing)). Saaras V3 averages about 19% WER on IndicVoices; Sarvam names GPT-4o Transcribe, Gemini 3 Pro, Nova-3 and Scribe v2 as beaten but prints no competitor numbers ([blog](https://sarvam.ai/blogs/asr)). Sarvam Audio, the 5.0 VoI entry, has a "normalized code-mixed" style and diarization up to 60 minutes but is "available soon" with no API name ([blog](https://sarvam.ai/blogs/sarvam-audio)).
- **ElevenLabs.** `POST /v1/speech-to-text`, `xi-api-key` header, word timestamps, no segments ([API](https://elevenlabs.io/docs/api-reference/speech-to-text/convert)). Hindi is in the 5 to 10% WER tier for Scribe v2 ([capabilities](https://elevenlabs.io/docs/capabilities/speech-to-text)). $0.20/h ([pricing](https://elevenlabs.io/pricing/api)).
- **Deepgram.** Hindi is in both the monolingual list and the 55-language `multi` list ([languages](https://developers.deepgram.com/docs/models-languages-overview), [changelog 2026-10-23](https://developers.deepgram.com/changelog/2026/10/23)). Mid-sentence switching claim from [language prompting](https://developers.deepgram.com/docs/nova-3-language-prompting). $0.0043/min mono, $0.0052/min multi ([pricing](https://deepgram.com/pricing)). Deepgram's Hinglish post suggests a separate transliteration step for romanized text ([blog](https://deepgram.com/blog/hinglish-voice-ai-speech-recognition)).
- **AssemblyAI.** Code-switching docs show English plus Hindi with Hindi in Devanagari; Universal-2 needs `language_detection_options.code_switching=true` ([docs](https://www.assemblyai.com/docs/pre-recorded-audio/code-switching)). $0.21/h STT-3.7, $0.15/h Universal-2 ([pricing](https://www.assemblyai.com/pricing)).
- **Google Chirp 3.** `hi-IN` and `en-IN` GA; `language_codes=["auto"]` picks the most prevalent language; batch word timestamps "some transcription degradation is expected" ([Chirp 3](https://docs.cloud.google.com/speech-to-text/v2/docs/chirp_3-model), [pricing](https://cloud.google.com/speech-to-text/pricing)).
- **OpenAI.** Only `whisper-1` returns `timestamp_granularities`; `gpt-4o-transcribe` and mini return `json` only. `gpt-transcribe` takes a `languages` array that helps with code-switching ([guide](https://developers.openai.com/api/docs/guides/speech-to-text), [gpt-transcribe](https://developers.openai.com/api/docs/models/gpt-transcribe), [pricing](https://developers.openai.com/api/docs/pricing)). `whisper-1` and the gpt-4o transcribe models shut down 2027-02-26 (same source).
- **OpenRouter.** `/api/v1/audio/transcriptions` takes OpenAI multipart and supports `language`, `response_format` and `timestamp_granularities`. `prompt` is accepted and ignored. Providers without structured output reject `verbose_json` with a 400, and `segments` fields "vary by provider". Upstreams time out after 60 s per request ([OpenRouter STT](https://openrouter.ai/docs/guides/overview/multimodal/stt)). Prices above are from the models list's per-second `prompt` price times 3600 ([models](https://openrouter.ai/api/v1/models?output_modalities=transcription)).
- **Groq.** OpenAI-compatible, `verbose_json` segments, $0.111/h large-v3, `prompt` up to 224 tokens ([Groq](https://console.groq.com/docs/speech-to-text)).

## 3. Which script

- Models differ in what they let you choose. Sarvam is the only one with an explicit switch (`transcribe` / `translit` / `codemix`). Sarvam Audio adds a romanized style. Whisper can be nudged with a prompt in the target script ([OpenAI guide](https://developers.openai.com/api/docs/guides/speech-to-text)). Oriserve's models always write Latin. Indic-Transcribe and IndicConformer always write native script, English words included. Scribe writes each language in its own script. The rest do not document it.
- For Myna's meeting notes, codemix (Hindi in Devanagari, English in Latin) is the most useful output (inferred). English product names, numbers and jargon stay searchable as typed, and Hindi keeps one spelling. Myna searches "what was said" (commit c3da400), and romanized Hindi has many valid spellings: Voice of India found 48 valid variants of one Hindi name. That makes search for Hindi words in romanized text unreliable (inferred from [Voice of India](https://voiceofindiablogs.ai.joshtalks.com/)).
- Romanized Hinglish is the second choice (inferred). It is readable by people who do not read Devanagari and it keeps English terms intact. Devanagari-only output is the worst choice for Hinglish meetings: English terms come back transliterated ("डेडलाइन"), which breaks search and is harder to read (inferred).
- The summary LLM reads all three. The script choice matters for the transcript the user reads and searches, not for the recap (inferred).

## 4. Recommendation for Myna

### Step 1: tweak the Whisper path (hours)

- Let the user pin the Whisper language. `runtime.rs:160` hard-codes `"auto"`. A Settings value passed to `set_language` stops a chunk from being locked to English by an English opening (inferred).
- Test a romanized Hinglish line in the initial prompt, for example "Haan, toh next sprint mein hum login flow fix karenge, theek hai?". That steers Whisper towards romanized output with English words kept (inferred from the OpenAI guide's writing-system note). Myna's prompt is the vocabulary, so a user can try this with no code change.
- Steer Hindi speakers off `whisper-small`: its Hindi FLEURS WER is 38.4 against 21.5 for large-v2 ([paper](https://ar5iv.labs.arxiv.org/html/2212.04356)).

### Step 2: add Whisper-Hindi2Hinglish-Apex to `models/local.json` (a day)

- Runtime fit is exact: whisper.cpp GGML, turbo architecture, same speed as `whisper-large-v3-turbo` (inferred from identical fp16 size).
- Convert the pinned Oriserve revision with whisper.cpp's converter and host it in a repo Myna controls, or pin a third-party GGML by revision and sha256 as the catalog already does. The third-party repos have no track record. q5_0 is 574 MB, q8_0 874 MB.
- The catalog needs a per-model language field (`en` per the Oriserve usage example, to be checked against `hi`), read in `runtime.rs` instead of `"auto"`.
- Test segment timestamps on a long recording before shipping. Fine-tunes trained without timestamp tokens can lose them (inferred).
- If Devanagari is preferred, ARTPARK's vaani-hindi large-v3 has the best published Hindi numbers among GGML-ready models (FLEURS 11.2, MUCS 14.6) but runs at large-v3 speed.
- Worth a benchmark, not a default: Nemotron 3.5 multilingual through parakeet-rs with `hi-IN`. It is fast and has good Hindi FLEURS numbers, but the one code-switched test found puts it at 42% WER on Hinglish.

### Step 3: cloud

- Zero code: add an OpenRouter Endpoint with `elevenlabs/scribe-v2` and run Myna's Endpoint test. If it returns segments, that is the best Hindi accuracy Myna can reach without new code (7.7 OI-WER, $0.22/h). If OpenRouter rejects `verbose_json` for it, Myna's test shows "is not compatible with this model" (`ai.rs:1216-1221`).
- `deepgram/nova-3` and `google/chirp-3` on OpenRouter are worth the same test. Nova-3 is weaker on Hindi (13.0).
- Best investment: a Sarvam adapter using the batch API (whole meeting up to 2 h, diarization, chunk timestamps, `mode=codemix`, `language_code=unknown` or `hi-IN`). The 30 s REST limit rules out Myna's 4-minute chunk path. Sarvam returns `timestamps.words` with parallel start/end arrays, not `segments`, so the adapter maps them.
- Skip `gpt-4o-transcribe` (no segments, 34.0 OI-WER) and do not rely on Groq Whisper for Hinglish: it is the same model Myna already runs locally.

### What was not verified

- No model was run on Hinglish audio. No published MUCS or code-switched number exists for Apex, Scribe, Nova-3 or Saaras.
- Whether parakeet-rs 0.4.4 includes the Nemotron 3.5 loader.
- Whether OpenRouter returns `segments` for Scribe v2, Nova-3 or Chirp 3.
- Apple `hi-IN` output script and quality (would need the locale asset download).
