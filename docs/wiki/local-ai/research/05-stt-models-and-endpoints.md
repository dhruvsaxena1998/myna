# Uhm, Voz and cloud STT endpoints

Ticket: [`docs/wiki/local-ai/issues/05-stt-models-and-endpoints.md`](../issues/05-stt-models-and-endpoints.md). Researched 2026-10-31. Every number comes from the vendor's own page, so benchmarks are vendor-reported unless stated.

## Desert Ant Labs: shared SDK facts

- Voz and Uhm ship in one Swift package, `https://github.com/Desert-Ant-Labs/desert-ant-core.git`, `from: "4.2.2"`. Add the `Voz` or `Uhm` product to the target. Source: https://huggingface.co/desert-ant-labs/voz, https://huggingface.co/desert-ant-labs/uhm
- Apple requirements are iOS 18+, macOS 15+, and Swift 6.2+ (Xcode 26). The README says older OS versions cannot load the Core ML models. The Uhm model card separately says Core ML needs macOS 14 or newer. The two pages disagree, so the README's macOS 15 is the safer floor. Source: https://github.com/Desert-Ant-Labs/desert-ant-core
- Models download from Hugging Face on first use, with no account or token. Each SDK version pins one model revision and verifies every download. Files go to the platform cache by default, or to a `directory` you choose. Existing files there are used without a download. `isDownloaded()` and `download()` (with progress) exist. Source: https://github.com/Desert-Ant-Labs/desert-ant-core
- The README does not say whether static linking or embedding the SDK is supported. It does not carry a "beta" label on Voz or Uhm. Source: https://github.com/Desert-Ant-Labs/desert-ant-core
- License is the Desert Ant Labs Source-Available License. It is free for most apps, and a commercial license is required at scale. The Uhm card gives the threshold as 100,000 MAU (per the search summary of that card; the fetched card text says only "at scale"). Contact is (address removed). Source: https://huggingface.co/desert-ant-labs/uhm, https://license.desertant.com/
- The Swift SDK is Apple-only for Uhm. Voz also runs on Android, Linux, Windows and web, which does not matter for Myna. Source: https://github.com/Desert-Ant-Labs/desert-ant-core

## Voz

**What it is.** The Voz card says it is NVIDIA's Parakeet TDT 0.6B v3, converted and compressed, with the weights otherwise unchanged. The Parakeet weights are CC BY 4.0. Source: https://huggingface.co/desert-ant-labs/voz

**Swift API.**

```swift
import Voz
let voz = try await Voz()
let result = try await voz.transcribe(url)
result.text
result.words.first?.start   // seconds, 80ms resolution
result.realtimeFactor
```

- Input is a URL, or raw mono samples at `voz.sampleRate`. The card says any sample rate and mono or stereo works, and the SDK converts it.
- Output is `text`, `words` and `realtimeFactor`. Word starts are marked directly. The SDK estimates word ends, so ends are less precise. Timestamps sit on 80 ms frames.
- Vocabulary hints (names, jargon) exist on Swift and Kotlin.
- Voz does not detect language. The card points to a separate library, Ear.
- Create one instance and reuse it.
- The README does not document options, streaming or hints. It refers to `docs/models/voz.md` in the repo, which I did not read. Streaming support is unknown.

Source: https://huggingface.co/desert-ant-labs/voz, https://github.com/Desert-Ant-Labs/desert-ant-core

**Size.** 337 MB on device (the card lists Whisper large-v3-turbo at 1.6 GB). Apple files are `encoder.mlmodelc`, `mel.mlmodelc`, `decoder.mlmodelc` plus metadata and vocab. Recompiling to `.mlpackage` makes load take 28 s instead of 0.13 s. Source: https://huggingface.co/desert-ant-labs/voz

**Languages.** 25 European languages: Bulgarian, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Greek, Hungarian, Italian, Latvian, Lithuanian, Maltese, Polish, Portuguese, Romanian, Russian, Slovak, Slovenian, Spanish, Swedish, Ukrainian. Unsupported languages return wrong text with no error. Source: https://huggingface.co/desert-ant-labs/voz

**Vendor-reported accuracy.**

- 6.43% WER across six Open ASR Leaderboard datasets, against 7.00% for Whisper large-v3-turbo.
- 2.48% on 5.4 hours of audiobook chapters.
- Meetings, earnings calls and podcasts land at 8 to 11%. The card says Voz is about four points better than Whisper large-v3-turbo on meetings.
- FLEURS per language: Italian 5.05%, Greek 36.60%.
- Word timestamps: starts off by 80 ms and ends off by 77 ms on average against a forced aligner.

Source: https://huggingface.co/desert-ant-labs/voz

**Vendor-reported speed.** Realtime factor on 10 minutes of audio, Neural Engine, best of three runs after load: M3 Ultra 828x, M6 718x, iPhone 18 Pro 615x, M5 520x. Source: https://huggingface.co/desert-ant-labs/voz. No M1, M2 or M4 figure is given for Voz.

**Voz versus Parakeet TDT v3.** The card gives no Parakeet benchmark and no head-to-head. Since the weights are Parakeet's, accuracy should match the original apart from conversion and compression effects. The card does not quantify those. The practical differences are the runtime (Core ML on the Neural Engine versus ONNX Runtime in parakeet-rs), the speed on Apple Silicon, the SDK's word timestamps, and the license (Desert Ant source-available terms around CC BY 4.0 weights). I found no independent benchmark of Voz against parakeet-rs on a Mac. Source: https://huggingface.co/desert-ant-labs/voz

## Uhm

- Filler-word detector. It finds "uh", "um" and "hmm" spans at 20 ms frame resolution and needs no transcript. Weights are v1.2.0. Trained on English, with transfer to Spanish, French, German and Dutch, unmeasured per language. Source: https://huggingface.co/desert-ant-labs/uhm
- Fine-tuned from `ntu-spml/distilhubert` (Apache 2.0) on the AMI Meeting Corpus IHM split (CC BY 4.0). Source: https://huggingface.co/desert-ant-labs/uhm

**Swift API.**

```swift
import Uhm
let uhm = Uhm()
let result = try await uhm.analyze(audioPath: "interview.m4a")
for filler in result.fillers { print(filler.start, filler.end, filler.confidence) }
```

- Other inputs: `analyze(audioURL:)`, `analyze(bytes:)`, `analyze(samples:sampleRate:)`. Any AVFoundation-readable format works. The SDK decodes to 16 kHz mono.
- `Uhm.Options(bias:minDurationSec:)`. `bias` is `.precision` (0.75), `.balanced` (0.65, default) or `.recall` (0.50). `minDurationSec` defaults to 0.12 s. `includeTypes: false` skips the SoundAnalysis-based type labeler.
- Returns `fillers` (each with `start`, `end` in seconds, `confidence` 0 to 1, `type` of `.uh`, `.um`, `.hmm`, `.and`, `.other`), plus `audioDuration` and `phaseTimings.inferenceSec`.
- `analyze(audioPath:)` takes a `progressHandler`. Cancel the enclosing task to stop.
- The model reads windows of up to 30 s. The SDK handles longer files.

**Size.** Core ML fp16 is 45 MB. Core AI build (iOS 27 and macOS 27, preferred by the SDK there) is also 45 MB. Source: https://huggingface.co/desert-ant-labs/uhm

**Vendor-reported speed.** iPhone 17 Pro 296x, iPad Pro M4 279x, iPhone 15 Pro 169x, from the previous export. The current export reaches 188x on an M1 versus 115x before. Source: https://huggingface.co/desert-ant-labs/uhm

**Accuracy.** The card publishes no precision, recall or F1. The only number is 99.7 to 100% per-frame agreement between the LiteRT and ONNX fp32 builds, which says nothing about filler accuracy. Limits listed: quality drops with background music, laughter or overlapping speakers, and type labels are less reliable than detection. Source: https://huggingface.co/desert-ant-labs/uhm

Uhm returns time spans only. It does not remove audio or edit text, so Myna's dictation pipeline would need its own step to cut those spans before STT.

## Cloud STT endpoints

Prices are list prices on the cited pages on 2026-10-31.

| Service | Base URL | Models | Upload limit | Duration limit | Word timestamps | $/min |
|---|---|---|---|---|---|---|
| OpenAI | `api.openai.com/v1/audio/transcriptions` | `gpt-transcribe`, `gpt-4o-transcribe`, `gpt-4o-mini-transcribe`, `gpt-4o-transcribe-diarize`, `whisper-1` | 25 MB | not stated | `whisper-1` only | 0.0045 / 0.006 / 0.003 / 0.006 / 0.006 |
| Groq | `api.groq.com/openai/v1/audio/` | `whisper-large-v3`, `whisper-large-v3-turbo` | 25 MB free, 100 MB dev, URL input above that | not stated | yes, `verbose_json` | 0.00185 / 0.00067 (from $0.111 and $0.04 per hour) |
| Together | `api.together.ai/v1/audio/transcriptions` | `openai/whisper-large-v3`, `nvidia/parakeet-tdt-0.6b-v3`, Nemotron ASR, Deepgram Nova-3 (dedicated only) | 80 MB, 1 GB by URL | 4 hours | yes, `verbose_json` | 0.0015 (Whisper v3 and Parakeet v3) |
| Fireworks | not confirmed | `whisper-v3`, `whisper-v3-turbo` | not found | not found | separate alignment API | 0.0015 / 0.0009 (launch post, Dec 2024) |

### OpenAI

- Accepts mp3, mp4, mpeg, mpga, m4a, wav, webm, plus flac and ogg per the API reference. Upload limit is 25 MB. Larger files must be compressed or split. The guide states no duration cap. Source: https://developers.openai.com/api/docs/guides/speech-to-text, https://developers.openai.com/api/reference/resources/audio/subresources/transcriptions/methods/create
- `timestamp_granularities[]` (`word`, `segment`) needs `response_format=verbose_json` and works only for `whisper-1`. Word timestamps add latency, segment timestamps do not. `verbose_json` returns `duration`, `language`, `text`, `segments` and `words`, where each word has `word`, `start`, `end`. Source: same two pages.
- `gpt-4o-transcribe` and `gpt-4o-mini-transcribe` return `json` only, so no timestamps. `gpt-4o-transcribe-diarize` returns `diarized_json` with speaker, start, end per segment, needs `chunking_strategy` above 30 s, and does not take `prompt`. Source: same two pages.
- The guide recommends `gpt-transcribe`. It supports `prompt`, `keywords` and `languages`. The reference does not state its `response_format` options, so I could not confirm whether it returns timestamps. Source: https://developers.openai.com/api/docs/guides/speech-to-text
- The guide says `whisper-1`, `gpt-4o-transcribe`, `gpt-4o-mini-transcribe` and `gpt-4o-transcribe-diarize` shut down on February 26, 2027. The pricing page shows no such notice. Sources: https://developers.openai.com/api/docs/guides/speech-to-text, https://developers.openai.com/api/docs/pricing
- Prices per minute: `gpt-transcribe` $0.0045, `gpt-4o-transcribe` $0.006, `gpt-4o-mini-transcribe` $0.003, `gpt-4o-transcribe-diarize` $0.006, Whisper $0.006. Source: https://developers.openai.com/api/docs/pricing

### Groq

- Documented as OpenAI-compatible, base URL `https://api.groq.com/openai/v1/audio/`. Accepts flac, mp3, mp4, mpeg, mpga, m4a, ogg, wav, webm. Audio is downsampled to 16 kHz mono. Only the first track of a multi-track file is transcribed. Source: https://console.groq.com/docs/speech-to-text
- Limit is 25 MB on the free tier and 100 MB on the dev tier. Above 25 MB you can pass a URL. Requests under 10 s bill as 10 s. Source: https://console.groq.com/docs/speech-to-text
- `segment` and `word` granularities need `verbose_json`. Source: https://console.groq.com/docs/speech-to-text
- Price is $0.111 per hour for large-v3 and $0.04 per hour for large-v3-turbo. Dev-plan rate limits are 200K and 400K "ASH" at 300 and 400 RPM. The page does not expand "ASH", which presumably means audio seconds per hour. Source: https://console.groq.com/docs/models
- Groq's own page lists WER as 10.3% (large-v3) and 12% (turbo), vendor-reported. Source: https://console.groq.com/docs/speech-to-text

### Together

- Hosts Whisper Large v3 and NVIDIA Parakeet TDT 0.6B v3, the same model as Voz. Uploads cap at 80 MB (HTTP 413 above), URLs up to 1 GB, 4 hours per request. Formats are WAV, MP3, M4A, WebM, FLAC, OGG, Opus, AAC. Source: https://docs.together.ai/docs/speech-to-text
- `timestamp_granularities="word"` with `response_format="verbose_json"` returns `response.words` with start and end. Optional diarization via `diarize=true` returns `speaker_segments`. The page does not say which models support these. Every example uses Whisper. Source: https://docs.together.ai/docs/inference/transcription/features.md
- Price is $0.0015 per audio minute for Whisper Large v3 and Parakeet TDT 0.6B v3. The page notes its structured data disagrees with the visible tables on other rows. Source: https://www.together.ai/pricing
- The docs I read use Together's own SDK and curl. They do not claim OpenAI SDK compatibility, though the path matches `/v1/audio/transcriptions`. I did not test it. Source: https://docs.together.ai/docs/speech-to-text

### Fireworks

- Serverless whisper-v3-large at $0.0015 and whisper-v3-large-turbo at $0.0009 per audio minute, from the December 2024 launch post, which also said serverless was free for two weeks. Word timestamps come from a separate alignment API, not `verbose_json`. The post does not say it is OpenAI-compatible and gives no size limits. The 2024 price may be stale. The model page example posts to `audio-turbo.us-virginia-1.direct.fireworks.ai/v1/audio/transcriptions`. Sources: https://fireworks.ai/blog/audio-transcription-launch, https://app.fireworks.ai/models/fireworks/whisper-v3-turbo
- The docs.fireworks.ai reference URL I tried returned 404, so limits and compatibility are unconfirmed.

### Mistral

- Voxtral Mini Transcribe 2 posts to `/v1/audio/transcriptions` and is deprecated as of October 31, 2026. Voxtral Mini Transcribe 3 is the recommended replacement. The docs page states no limits, compatibility or price. Search snippets gave $0.003 per minute and word-level timestamps for Transcribe 2, and one request supports one `timestamp_granularities` value. Treat those as unconfirmed, because they came from a launch post and a gateway doc, not Mistral's API reference. Sources: https://docs.mistral.ai/models/voxtral-mini-transcribe-26-02, https://mistral.ai/news/voxtral-transcribe-2

### Not verified

- Deepgram: I found no primary pricing or compatibility page. Together lists Nova-3 as dedicated-only. Deepgram's own API is not known to me as OpenAI-shaped, and I did not check.
- AssemblyAI, ElevenLabs, Cloudflare and any self-hosted OpenAI-shaped server (whisper.cpp server, speaches, LocalAI): not researched.
- Gateways such as OpenRouter and Requesty: not researched beyond a search snippet.

## What this means for the decision

- Voz is Parakeet TDT 0.6B v3 on Core ML, so choosing it changes the runtime and SDK, not the model. Myna's default (parakeet-rs, ONNX) and the Voz slot would transcribe with the same weights.
- Voz's 828x on an M3 Ultra and 520x on an M5 are vendor numbers on a 10-minute clip. No M1 to M4 figure exists for Voz, and no independent comparison against parakeet-rs exists. If speed on common Macs matters, Myna has to measure it.
- Voz gives word starts at 80 ms resolution and estimated ends, which is enough for diarization alignment but less precise at word ends.
- Voz needs macOS 15+ and Swift 6.2+. Check this against Myna's minimum macOS before making Voz or Uhm a default.
- Uhm publishes no precision or recall. It returns spans only. The "experimental only" label in the spec matches the evidence.
- Word timestamps are the discriminator among cloud STT Endpoints. OpenAI's newer models (`gpt-4o-*`) return none, only `whisper-1` takes `timestamp_granularities`, and `whisper-1` is scheduled to shut down on 2027-02-26. Groq and Together return word timestamps via `verbose_json`.
- Upload limits are small (25 MB OpenAI and Groq free tier, 80 MB Together). A 1-hour meeting track can exceed 25 MB at common bitrates, so the chunked post-meeting pass needs to split to the smallest limit, which also fits the "chunked pass only" scope.
- Price spread is about 10x. Together is $0.0015 per minute for either Whisper v3 or Parakeet v3, Groq turbo is about $0.0007, OpenAI is $0.003 to $0.006. A one-hour meeting costs roughly $0.04 to $0.36 on those lists.
- Together hosting Parakeet v3 makes a like-for-like cloud route for the same model, if the user wants cloud speed without changing transcription behavior. Whether its `verbose_json` returns words for Parakeet is unconfirmed.
- Because the OpenAI-shaped fields vary (granularity support, `response_format`, size caps), the Endpoint config likely needs a per-preset capability record rather than assuming one schema.
