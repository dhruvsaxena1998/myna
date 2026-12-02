# Apple's built-in speech-to-text for dictation

Researched 2026-11-03 from Apple's DocC JSON (the data behind developer.apple.com/documentation/speech) and two WWDC session pages. Nothing was run on the Mac. Claims marked (unverified) have no primary source.

## Short answer

- SpeechAnalyzer, SpeechTranscriber and DictationTranscriber are macOS 26+. Myna's 14.2 floor means they need a runtime availability check and a fallback.
- SFSpeechRecognizer with on-device recognition works from macOS 10.15, so it covers the whole floor. Custom language models (SFCustomLanguageModelData) are marked macOS 14.0+.
- Vocabulary support is weak on the new SpeechTranscriber (no documented mechanism). It exists on DictationTranscriber and on SFSpeechRecognizer.
- Whether fillers are kept or dropped is not documented anywhere I could reach. It needs a test on a real Mac.

## Availability

| API | macOS | Source |
|---|---|---|
| SpeechAnalyzer, SpeechTranscriber, DictationTranscriber, AssetInventory, AnalysisContext | 26.0 | DocC pages for each type |
| SFSpeechRecognizer, `requiresOnDeviceRecognition`, `contextualStrings`, `supportsOnDeviceRecognition` | 10.15 | DocC |
| SFCustomLanguageModelData, SFSpeechLanguageModel | 14.0 (iOS 17) | DocC |

SpeechTranscriber has `isAvailable` and `supportedLocales`. DocC says to disable the feature or use DictationTranscriber when the device does not support it. `supportedLocales` is empty on unsupported hardware. WWDC25 277 says SpeechTranscriber has "certain hardware requirements" and does not give them.

## Models and download

- DocC (AssetInventory): the models are "machine-learning models downloaded from Apple's servers and managed by the system". The system keeps them updated, shares them across apps, and may drop an app's subscription if unused.
- WWDC25 277: models live in system storage, outside the app's memory, and add nothing to app size.
- Myna does not host or ship the model, but the first use triggers an Apple download. Flow: `AssetInventory.status(forModules:)`, then `assetInstallationRequest(supporting:)`, then `downloadAndInstall()`, which exposes a `progress`. It can finish at once if the assets are preinstalled or another app already fetched them. Download size is not published (unverified).
- An app gets a limited number of locale reservations (`maximumReservedLocales`, varies with free storage). `reserve(locale:)` and `release(reservedLocale:)` manage them.
- DictationTranscriber and SFSpeechRecognizer on-device use the same models as system dictation (DocC, DictationTranscriber). Those come with the OS, or with the user's dictation language setting (unverified for the install path).
- WWDC25 277 says DictationTranscriber users "don't need to enable Siri or keyboard dictation in Settings".

## Languages and detection

- The list is not in the docs. Query `SpeechTranscriber.supportedLocales` at runtime. WWDC25 277 says "more to come".
- You pass a locale explicitly. I found no language-detection API in the transcribers. `supportedLocale(equivalentTo:)` maps an arbitrary locale to a supported one and can return a near match with a different region ("color" vs "colour").
- `SFSpeechRecognizer(locale:)` also needs a locale. If it is unsupported it falls back to the keyboard dictation language, then returns nil.
- DictationTranscriber supports the same locales as on-device SFSpeechRecognizer and not locales that need the network (DocC).
- Parakeet TDT v3 covers 25 European languages with automatic detection. That is outside these sources (secondary, from the prior finding), so Apple loses on detection.

## Punctuation, casing, fillers

- DictationTranscriber has `TranscriptionOption` values `punctuation`, `emoji` and `etiquetteReplacements`. SpeechTranscriber has only `etiquetteReplacements` (expletives become asterisks). Punctuation and casing behaviour of SpeechTranscriber is not documented. WWDC25 277 shows punctuated sentences but never states it.
- Fillers (um, uh) and stutters: no primary source says whether they are kept or dropped. Not in the DocC pages, not in WWDC25 277. Treat as unknown. If Apple drops them, Myna's filler rule becomes a no-op. If Apple keeps them, the rule still works. Either is safe for the pipeline, but only a test tells which.
- Apple does publish no comparison with Parakeet or Whisper. WWDC25 277 compares only against the older SFSpeechRecognizer ("faster, more flexible", good for long-form and distant audio).

## Custom vocabulary

- SpeechTranscriber: no documented option. Its initializer takes only transcription, reporting and attribute options.
- `AnalysisContext.contextualStrings` (macOS 26): a dictionary of tag to phrases, set on the analyzer through `context` or its initializer. The DocC text says "With the DictationTranscriber module, you can use this property". It does not claim it works with SpeechTranscriber. Forum posts say people use it with SpeechTranscriber (secondary, forum, not Apple staff confirmation). Limits: about 100 phrases total across tags, one or two words each, speakable without a pause.
- DictationTranscriber: supports `contextualStrings` and a `ContentHint.customizedLanguage(modelConfiguration:)` for a full custom model. Other hints: `shortForm`, `farField`, `atypicalSpeech`.
- SFSpeechRecognizer: `contextualStrings` array, same 100-phrase guidance (DocC). `customizedLanguageModel` on the request uses an SFSpeechLanguageModel.
- Custom language model path (SFCustomLanguageModelData, macOS 14.0+): `PhraseCount(phrase:count:)` weights phrases. `CustomPronunciation(grapheme:phonemes:)` takes X-SAMPA phonemes and ignores unsupported symbols or terms already in the vocabulary. There are also templates, `export(to:)`, then `SFSpeechLanguageModel.prepareCustomLanguageModel(...)`. The model is bound to one locale. Preparation "has significant latency", so run it off the main thread. No numeric data limit is published ("limited amount of data"). Per WWDC23 10101, customized requests must set `requiresOnDeviceRecognition`, otherwise customization is skipped, and customization data never leaves the device.
- Which locales support custom language models: not stated in the sources I read (unverified).

For "Words to remember": a short list (under about 100 one or two word terms) maps onto contextualStrings. A longer list or tricky spellings needs the custom language model path, which means DictationTranscriber (macOS 26) or SFSpeechRecognizer (14+), not SpeechTranscriber.

## Limits

- Duration: no limit is published for on-device use. WWDC25 277 describes the model as good for long-form audio such as lectures and meetings. The old per-request limits in the SFSpeechRecognizer overview are about the network service.
- The analyzer takes one input sequence at a time. Audio must be converted to `bestAvailableAudioFormat(compatibleWith:)`.
- `volatileResults` gives fast provisional text, then a final result per audio range.
- Latency numbers: none published (unverified).

## Permissions

- `SFSpeechRecognizer.requestAuthorization` prompts the user and shows `NSSpeechRecognitionUsageDescription`. DocC says to call it before any Speech framework work.
- Whether SpeechAnalyzer / SpeechTranscriber also trigger that prompt is not stated in the docs I read (unverified). Microphone access is separate, and Myna already handles it.
- Sandbox: the docs say nothing about entitlements. Myna is unsandboxed, so no entitlement issue is expected. Hardened runtime still needs the audio-input entitlement it already has for the mic (unverified).

## Fit with the swift-rs bridge

No Apple page covers this. SpeechAnalyzer is Swift-concurrency based (an actor with AsyncSequence input and results), and the API is Swift-only. It can be wrapped behind `@_cdecl` C functions in the existing static library, with the caller feeding PCM buffers and reading results through a callback or polling. That is an inference from the API shape, not a documented pattern. The Swift package must build against the macOS 26 SDK with a weak or `#available(macOS 26, *)` guard to keep the 14.2 deployment target.

## Unknowns to settle with a spike on the user's Mac (macOS 27)

1. Are um/uh and stutters kept by SpeechTranscriber and DictationTranscriber?
2. Does `contextualStrings` actually bias SpeechTranscriber?
3. Does SpeechAnalyzer show the Speech Recognition prompt?
4. Model download size and time per locale.
5. Latency and accuracy against Parakeet.
6. Whether macOS 27 changed anything. I found no WWDC26 or macOS 27 material.

## Sources

- https://developer.apple.com/documentation/speech/speechtranscriber (and /preset, /transcriptionoption, /reportingoption, /supportedlocales, /supportedlocale(equivalentto:), /isavailable)
- https://developer.apple.com/documentation/speech/dictationtranscriber (and /contenthint, /transcriptionoption, /preset)
- https://developer.apple.com/documentation/speech/speechanalyzer
- https://developer.apple.com/documentation/speech/analysiscontext/contextualstrings
- https://developer.apple.com/documentation/speech/assetinventory
- https://developer.apple.com/documentation/speech/sfcustomlanguagemodeldata (and /phrasecount, /custompronunciation)
- https://developer.apple.com/documentation/speech/sfspeechlanguagemodel
- https://developer.apple.com/documentation/speech/sfspeechrecognitionrequest/requiresondevicerecognition
- https://developer.apple.com/documentation/speech/sfspeechrecognitionrequest/contextualstrings
- https://developer.apple.com/documentation/speech/sfspeechrecognizer (init(locale:), supportedLocales(), requestAuthorization)
- https://developer.apple.com/documentation/speech/asking-permission-to-use-speech-recognition
- https://developer.apple.com/videos/play/wwdc2025/277/
- https://developer.apple.com/videos/play/wwdc2023/10101/
- Secondary (forum): https://developer.apple.com/forums/thread/790108
