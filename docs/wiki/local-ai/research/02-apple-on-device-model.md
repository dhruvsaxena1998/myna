# Apple's on-device model (Foundation Models framework)

Ticket: [`docs/wiki/local-ai/issues/02-apple-on-device-model.md`](../issues/02-apple-on-device-model.md). Researched 2026-10-31.

Claims cite Apple's documentation or a named source. Items marked "measured here" come from a test I ran on this Mac (macOS 27.0, Apple silicon, Command Line Tools SDK 27.0). They are not from Apple's docs. Items marked "not verified" were not confirmed against a primary source or a test.

## Minimum OS and hardware

- The FoundationModels framework starts at macOS 26.0 (also iOS, iPadOS, Mac Catalyst and visionOS 26.0). Source: https://developer.apple.com/documentation/foundationmodels
- The framework needs a device that supports Apple Intelligence. Source: https://developer.apple.com/documentation/foundationmodels
- For Macs, Apple lists "Mac with M1 or later". It lists no Intel Macs. Source: https://support.apple.com/en-us/121115
- Model availability also depends on the region supporting Apple Intelligence. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel
- Apple Intelligence needs up to 14 GB of free storage on Macs with M3 or later and at least 12 GB of unified memory, and up to 8 GB on other supported Macs. Source: https://support.apple.com/en-us/121115
- The user's device language and Siri language must match for Apple Intelligence. Source: https://support.apple.com/en-us/121115
- Apple Intelligence features "will not currently work" on devices purchased in mainland China. Source: https://support.apple.com/en-us/121115
- The model is downloaded by the system, not by the app. Apple says models "are downloaded automatically based on factors like network status, battery level, and system load." Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/availability-swift.enum/unavailablereason/modelnotready

## Model versions and size

- Apple describes the on-device model as about 3 billion parameters, built for Apple silicon, with 2-bit quantization-aware training. Source: https://machinelearning.apple.com/research/apple-foundation-models-tech-report-2025
- The model version follows the OS version. There are three versions today: macOS 26.0 to 26.3, macOS 26.4, and macOS 27.0. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel
- Apple updates the model in routine OS updates. It recommends testing prompts against each version and branching on `#available(macOS 26.4, *)` when output differs. Source: https://developer.apple.com/documentation/foundationmodels/updating-prompts-for-new-model-versions
- macOS 27 adds a `SystemLanguageModel.Variant` property with two values, `core3` ("AFM 3 Core") and `coreAdvanced3` ("AFM 3 Core Advanced"). Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/variant-swift.struct
- Measured here on macOS 27.0: the default model reported variant "AFM 3 Core Advanced". The docs do not say which Macs get which variant, so treat the variant as not verified for other hardware.

## Context window

- Apple's context-window article states the on-device model has "a context window of 4096 tokens per session." Source: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- The window covers prompts, instructions, tool definitions, `Generable` schemas, and all model responses in the session. Source: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- In English, a token is typically three to four characters. In Chinese, Japanese, Korean and Vietnamese it is typically one character. Source: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- Apple's own table for the Private Cloud Compute (PCC) comparison lists the on-device context as 4K. Source: https://developer.apple.com/documentation/foundationmodels/adding-server-side-intelligence-with-private-cloud-compute
- `SystemLanguageModel.contextSize` returns the maximum size at runtime. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/contextsize
- Measured here on macOS 27.0: `contextSize` returned 8192, which differs from the documented 4096. Read `contextSize` at runtime and do not hard-code 4096.
- When a session exceeds the window, it throws a context-size error and stops responding. On macOS 26 the error is `GenerationError.exceededContextWindowSize`, and on macOS 27 it is `LanguageModelError.contextSizeExceeded`. Sources: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window and https://developer.apple.com/videos/play/wwdc2025/301/
- `tokenCount(for:)` counts tokens before sending. It is documented as available from macOS 26.4. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/tokencount(for:)
- For input larger than the window, Apple's documented approach is to split the text into chunks, summarize each chunk in a separate session (passing the previous chunk's summary forward), then summarize the combined summaries. Source: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- Apple's server model on PCC has a 32K context and "a limit per day". It needs a managed entitlement and the app must be eligible. Source: https://developer.apple.com/documentation/foundationmodels/adding-server-side-intelligence-with-private-cloud-compute
- A PCC request leaves the Mac, so it would count as Off-device in Myna's glossary terms. This is my reading of the glossary, not an Apple claim.

## Image input

- Image input exists only on macOS 27.0 and later. The `Attachment` type is documented as introduced at 27.0 on all platforms. Source: https://developer.apple.com/documentation/foundationmodels/attachment
- Supported image sources are `CGImage`, `CIImage`, `CVPixelBuffer`, and image URLs. The framework scales and converts the image itself. Source: https://developer.apple.com/documentation/foundationmodels/analyzing-images-with-multimodal-prompting
- Apple's example sends two attachments in one prompt. Source: https://developer.apple.com/documentation/foundationmodels/analyzing-images-with-multimodal-prompting
- Apple names image classification into fixed labels as a supported use, using a `@Generable` enum. It recommends greedy sampling for that. Source: https://developer.apple.com/documentation/foundationmodels/analyzing-images-with-multimodal-prompting
- Apple does not document a maximum image count or a per-image token cost. Each image presumably consumes context window, but that is an inference. Not verified.
- Before macOS 27, the framework is text only. The `SystemLanguageModel` page describes it as "the on-device text foundation model" and `Attachment` does not exist before 27.0. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel
- The `LanguageModelCapabilities` type, which lets code ask what a model supports, is also macOS 27.0 and later. Source: https://developer.apple.com/documentation/foundationmodels/languagemodelcapabilities
- Apple's tech report says its model family supports "understanding images". The tech report does not tie that to a specific OS version or the on-device model. Source: https://machinelearning.apple.com/research/apple-foundation-models-tech-report-2025

## Guided generation and classification

- `@Generable` on a struct or enum makes the model return an instance of that Swift type. The framework uses constrained sampling, which "prevents the model from producing malformed output." Source: https://developer.apple.com/documentation/foundationmodels/generating-swift-data-structures-with-guided-generation
- Supported basic types include `Bool`, `Int`, `Float`, `Double`, `Decimal`, and `Array`. Enums with associated values and nested `Generable` types also work. Source: https://developer.apple.com/documentation/foundationmodels/generating-swift-data-structures-with-guided-generation
- `@Guide` constrains values: ranges, `anyOf`, regex patterns, and `.minimumCount` and `.maximumCount` on arrays. Sources: https://developer.apple.com/videos/play/wwdc2025/301/ and https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- The framework generates properties in declaration order. Source: https://developer.apple.com/documentation/foundationmodels/generating-swift-data-structures-with-guided-generation
- The `Generable` schema is sent to the model as JSON schema, so types and `@Guide` descriptions use context window. Apple advises keeping property names short and using `@Guide` only where needed. Source: https://developer.apple.com/documentation/foundationmodels/managing-the-context-window
- A fixed-label classifier is a `@Generable` enum with `GenerationOptions(samplingMode: .greedy)`. Apple's image example shows the shape. Source: https://developer.apple.com/documentation/foundationmodels/analyzing-images-with-multimodal-prompting
- A separate content-tagging use case exists (`SystemLanguageModel(useCase: .contentTagging)`). It returns short lowercase tags for topics, actions, objects and emotions. It is for tagging, not a general classifier. Source: https://developer.apple.com/documentation/foundationmodels/categorizing-and-organizing-data-with-content-tags
- Reasoning is not supported on the on-device model. Source: https://developer.apple.com/documentation/foundationmodels/adding-server-side-intelligence-with-private-cloud-compute
- `Generable` expands via a Swift macro. The macro plugin (`FoundationModelsMacros`) was missing from a Command Line Tools-only setup. Compiling `@Generable` failed there with "plugin for module 'FoundationModelsMacros' not found". Measured here. A build that uses `@Generable` likely needs full Xcode. Not verified against Xcode, which is not installed on this Mac.

## Guardrails and refusals

- Guardrails check both the input prompt and the model output. A failure throws `guardrailViolation`. Source: https://developer.apple.com/documentation/foundationmodels/improving-the-safety-of-generative-model-output
- The on-device model can also refuse. For a `String` response, it returns text that begins like "Sorry, I can't help with that...". Source: https://developer.apple.com/documentation/foundationmodels/improving-the-safety-of-generative-model-output
- `Guardrails.permissiveContentTransformations` stops `guardrailViolation` errors for `String` responses that transform text (Apple's example is summarizing a news article). The model can still refuse. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/guardrails/permissivecontenttransformations
- For non-`String` responses, including `Generable` types, the permissive mode behaves like the default mode and still throws `guardrailViolation`. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/guardrails/permissivecontenttransformations

## Languages

- `supportedLanguages` and `supportsLocale(_:)` report language support at runtime. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/supportedlanguages
- Unsupported input throws `unsupportedLanguageOrLocale`. Source: https://developer.apple.com/videos/play/wwdc2025/301/
- Apple Intelligence lists these languages: English, Danish, Dutch, French, German, Italian, Norwegian, Portuguese, Spanish, Swedish, Turkish, Vietnamese, Chinese (simplified and traditional), Japanese, Korean. Source: https://support.apple.com/en-us/121115
- Measured here on macOS 27.0, `supportedLanguages` returned da, de, en (plus AU, GB, IN), es, fr, it, ja, ko, nb, nl, pt, sv, tr, vi, and zh. Hindi was not in the list, which matters if Myna users take meetings in Hindi.

## Rate and usage limits

- On-device usage is unlimited. Apple's comparison table lists "Unlimited" for `SystemLanguageModel` and "Limit per day" for PCC. Source: https://developer.apple.com/documentation/foundationmodels/adding-server-side-intelligence-with-private-cloud-compute
- On macOS 26, a rate-limit error occurs "only if your app is running in the background and exceeds the system defined rate limit." Source: https://developer.apple.com/documentation/foundationmodels/languagemodelsession/generationerror/ratelimited(_:)
- On macOS 27 the replacement error `LanguageModelError.rateLimited` says it "can happen if you make too many requests in a short window" and that the fix is to space requests or reduce system load. Source: https://developer.apple.com/documentation/foundationmodels/languagemodelerror/ratelimited(_:)
- The docs do not give a number for the background rate limit. Not verified. Myna is a menubar app, so it will often run without a foreground window.
- Measured here: one trivial prompt took 6.5 seconds on a cold start, which includes loading the model. Treat this as a single sample, not a benchmark.

## Checking availability at runtime

- `SystemLanguageModel.default.availability` returns `.available` or `.unavailable(reason)`. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel
- The unavailable reasons are `deviceNotEligible` (the device does not support Apple Intelligence), `appleIntelligenceNotEnabled`, and `modelNotReady` (the model is not downloaded yet). Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/availability-swift.enum/unavailablereason
- `isAvailable` is a Boolean shortcut for `.available`. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel/isavailable
- Apple's example switches on those cases to choose which UI to show. Source: https://developer.apple.com/documentation/foundationmodels/systemlanguagemodel
- All of the above is macOS 26.0 and later. On an older macOS the types do not exist, so the check must sit behind `if #available(macOS 26.0, *)`. Apple's version-check example for the framework uses that form, and says "the availability of the FoundationModels framework starts at 26.0". Source: https://developer.apple.com/documentation/foundationmodels/updating-prompts-for-new-model-versions
- Images and the macOS 27 error types need a second guard, `#available(macOS 27.0, *)`. Apple's own note on `LanguageModelError` shows the two-branch pattern with a fallback to `GenerationError`. Source: https://developer.apple.com/documentation/foundationmodels/languagemodelerror

## Weak linking and older macOS

- Measured here: a Swift static library built with `-target arm64-apple-macosx14.2` that imports FoundationModels, then linked into a C executable at the same target, produced `LC_LOAD_WEAK_DYLIB` for `/System/Library/Frameworks/FoundationModels.framework`. No `-weak_framework` flag was needed. The static library's own autolink entries only say `-framework FoundationModels`, and the linker made it weak.
- Apple's older guide describes the same rule: when the deployment target is lower than the SDK, "the compiler would weakly link any interfaces that were introduced" after the deployment target. Source: https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPFrameworks/Concepts/WeakLinking.html
- The same guide says a missing weak symbol has its address set to NULL and the process continues "as long as it does not reference the symbol". Using it unchecked "may generate a runtime binding error and terminate the corresponding process". Source: https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPFrameworks/Concepts/WeakLinking.html
- That guide dates from the 10.2 to 10.3 era and covers symbols. It does not describe a whole weak-linked framework missing at launch, and it does not cover Swift types. I did not test on macOS 14 or 15, which this Mac cannot run. What happens at launch on macOS 14.2 to 25 is therefore not verified.
- The safe pattern is to put every FoundationModels reference (including stored properties and function signatures that mention its types) inside `@available(macOS 26.0, *)` code, called only after an `#available` check. My test library did this and compiled with a 14.2 target.
- Measured here: with the guard in place, the exported C function returned -1 for "not supported" on the older-OS branch and 0 for "available" on this Mac. The older-OS branch itself did not run.

## Calling it from Rust through swift-rs

- swift-rs 1.0.9 is the current release in its repository. Source: https://github.com/Brendonovich/swift-rs/blob/master/Cargo.toml
- A build script calls `SwiftLinker::new(<min macOS>).with_package(<name>, <path>).link()`. The minimum version must match the one in `Package.swift`. Source: https://github.com/Brendonovich/swift-rs/blob/master/README.md
- Each exported Swift function needs `@_cdecl("name")`, and the Rust side declares it with the `swift!` macro. Source: https://github.com/Brendonovich/swift-rs/blob/master/README.md
- Strings cross the boundary as `SRString` and arrays as `SRArray<T>`. Source: https://github.com/Brendonovich/swift-rs/blob/master/README.md
- The README does not document async functions or callbacks. `@_cdecl` cannot export an `async` function, so a call to `respond` needs a blocking wrapper (a semaphore around a `Task`) or a callback. Neither is provided by swift-rs. The `@_cdecl` restriction is a Swift language rule I did not re-verify here.
- swift-rs's build script has special handling for Xcode 27. It promotes `@_cdecl` symbols back to global with `llvm-objcopy` because Xcode 27's SwiftPM makes them local in static products. It warns if `llvm-objcopy` is missing and tells you to run `rustup component add llvm-tools`. Source: https://github.com/Brendonovich/swift-rs/blob/master/src-rs/build.rs
- The SDK at build time must contain FoundationModels, which means building with Xcode 26 or later. The deployment target can stay at 14.2 because the framework is weak-linked, as measured above.

## What this means for the decision

- Apple's model is available only on macOS 26 or later, on an M1-or-newer Mac with Apple Intelligence on, in a supported region and language. Myna's macOS 14.2 floor can stay if the Swift bridge guards every use with `#available(macOS 26.0, *)` and the Rust side treats "unsupported" as a normal result.
- Offering it "only on Macs that support it" maps to three runtime states: not macOS 26, `deviceNotEligible`, and `appleIntelligenceNotEnabled` or `modelNotReady`. The last two are fixable by the user (enable Apple Intelligence, wait for the download), so the Models page can show them differently from "not supported here".
- The documented 4096-token window cannot hold a long meeting transcript. Summaries need the chunk-then-combine approach Apple documents. One macOS 27 machine reported 8192, so the code should read `contextSize` and not assume a number.
- Image input is macOS 27 only. Screenshots in AI cannot work through Apple's model on macOS 26.x, and the image-support check can use "is macOS 27 or later" for this provider.
- `@Generable` enums with greedy sampling are a documented way to build a classifier, so Apple's model can act as a Decision provider candidate. Guardrails still apply to `Generable` output, and meeting text with sensitive content can throw `guardrailViolation`.
- Usage is unlimited on-device, so no cost tracking is needed for this provider. Background use has an undocumented rate limit, so menubar-only operation needs a retry or backoff path.
- Hindi was missing from `supportedLanguages` on the test Mac, and the Apple Intelligence language list matches. Meetings in unsupported languages throw an error instead of degrading.
- swift-rs gives synchronous C calls only, so the bridge needs a design for async generation and for streaming results back to Rust. This is the largest implementation question left.
- The build needs Xcode, not just Command Line Tools, because of the `@Generable` macro plugin (likely, not confirmed) and the swift-rs Xcode 27 workaround. Check CI images and contributor setup.
- Untested items: launch behavior on macOS 14.2 to 25, the real background rate limit, image count and token cost, and which Macs get which model variant and context size.
