# 03: Model catalog and downloads

Tracked in GitHub: [milestone “03 · Models”](https://github.com/dhruvsaxena1998/myna/milestone/2) and [#39](https://github.com/dhruvsaxena1998/myna/issues/39); related: [milestone “Speech-to-text catalog”](https://github.com/dhruvsaxena1998/myna/milestone/30), [milestone “Quality of life”](https://github.com/dhruvsaxena1998/myna/milestone/27).
**GitHub:** milestone "03 · Models"
**Spec stories:** 13, 14, 39, 61, 65
**Depends on:** 01 (the Endpoint option for meeting speech-to-text needs 10)

One place to see, download, verify, pick and delete the on-device models for each task, and to choose where meeting speech-to-text runs. LLMs are not here: Myna runs none (story 10).

## How it works today

- Settings lists the speech-to-text models Myna offers, each with its maker and download size: Parakeet TDT v3, marked Recommended, Apple Speech, Desert Ant Voz, and Whisper small, medium, large-v3, large-v3-turbo and Hinglish (Apex). ([commit](https://github.com/dhruvsaxena1998/myna/commit/f15fcb890fa042e11cc6582346353f4cf491008e), [commit](https://github.com/dhruvsaxena1998/myna/commit/b67b93237170fc689b9d0269ab3643b24799eeae), [commit](https://github.com/dhruvsaxena1998/myna/commit/3e7feecfc3779449a2c80978d346182e2006afdb), [spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md))
- Parakeet TDT v3 is a 740 MB GGUF file, and it and the Whisper models run on [transcribe.cpp](../../../factory/490-speech-to-text-on-transcribecpp/context.md#glossary) on the Mac's GPU (Metal). A model that can't load on Metal runs on the CPU, and the log says so. When a loaded model fails while it transcribes, Myna drops it, and the next dictation or meeting chunk loads it again, on Metal or else the CPU. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md), [Q3](../../../factory/490-speech-to-text-on-transcribecpp/questions.md), [Q28](../../../factory/490-speech-to-text-on-transcribecpp/questions.md), [#486](https://github.com/dhruvsaxena1998/myna/issues/486))
- Parakeet TDT v3 (ONNX) and Parakeet Unified (English) (ONNX) are in the list only while their files are on disk. They still run, can be picked and can be removed, and can't be downloaded again. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md), [Q10](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- A user whose voice typing or meeting notes model is Parakeet TDT v3 (ONNX), saved or by default, gets the GGUF Parakeet TDT v3 downloaded in the background about 30 s after launch, with no prompt. The row shows the download while Settings is open. When it ends, Myna loads the model once as a check. Until the next launch, both keep running on the ONNX model. A download or check that fails shows nothing outside the row, and Myna tries again at each launch. ([spec](../../../factory/491-move-parakeet-users-to-gguf/spec.md), [Q2](../../../factory/491-move-parakeet-users-to-gguf/questions.md), [Q5](../../../factory/491-move-parakeet-users-to-gguf/questions.md), [Q6](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- At the first launch after the check passed, before any model loads, each saved pick of Parakeet TDT v3 (ONNX) becomes the GGUF one, and a user with no pick gets the GGUF one as the default. Another saved pick stays. ([spec](../../../factory/491-move-parakeet-users-to-gguf/spec.md), [Q4](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- After that switch, while the ONNX files are on disk, the voice typing and meeting notes lists show one line at the top: "Parakeet v3 now runs on the faster engine. Delete the older version to free 710 MB?" with Delete and Keep. The size counts ONNX Runtime only when nothing else needs it. Either button closes the line for good. The ONNX row reads "Older version · 670 MB", can still be picked, and its button reads Delete, which asks first. Onboarding's list shows neither. ([spec](../../../factory/491-move-parakeet-users-to-gguf/spec.md), [Q7](../../../factory/491-move-parakeet-users-to-gguf/questions.md), [Q8](../../../factory/491-move-parakeet-users-to-gguf/questions.md), [Q9](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- A model downloads only when you press Download, with a progress bar, a stop button, and Retry after a failure. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f15fcb890fa042e11cc6582346353f4cf491008e))
- Remove asks first, with Keep or Delete. When the removed model was in use, Myna picks another, the recommended one first. ([commit](https://github.com/dhruvsaxena1998/myna/commit/c8c3c095a79c41ec787041aba6ac2290587996e0), [commit](https://github.com/dhruvsaxena1998/myna/commit/bb6161fd7e699c406469a23f389f88d84caf3c0c))
- Apple Speech is built into macOS 26 and later and listens in the Mac's language. macOS downloads its files, so its row has no stop button and no Remove. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d18d67ecb4b704e7bad014c0c938d94c64f3b357))
- Desert Ant Voz and Desert Ant Who need macOS 15 or later, and their own SDK downloads and checks them. ([commit](https://github.com/dhruvsaxena1998/myna/commit/b8eb4831dfa0cedd4867ebaed6ea95bc5c486e7f), [commit](https://github.com/dhruvsaxena1998/myna/commit/cb65004ed281c8fb6acb6ca30f9f8a5cca42f649))
- Sortformer and a Parakeet or Sortformer model added under Advanced bring ONNX Runtime with their first download, one copy for all, shown in one combined size. Parakeet TDT v3 and Whisper never download it. It goes when you remove the last model on disk that needs it, the ONNX Parakeet entries included. ([commit](https://github.com/dhruvsaxena1998/myna/commit/085a75f645fcfcd9ec394b18e2fe2fb1cd8e4265), [commit](https://github.com/dhruvsaxena1998/myna/commit/4fa67155e799108e2aa5d6c1156f0cfc460699d8), [spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md))
- The speech-to-text list has a search box that finds a model through typos, and the chosen model always stays in the list. ([commit](https://github.com/dhruvsaxena1998/myna/commit/95fbe34d7fc2e266e4dc929f9434bde7ca71ec21), [commit](https://github.com/dhruvsaxena1998/myna/commit/581911ede3b73450c5c7f5bab530a22e8f9292d5))
- Voice typing and meeting notes each pick their own speech-to-text model from the same downloads. Meeting notes uses the voice typing model until you pick another. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038))
- The speaker diarization list offers Desert Ant Who, marked Recommended, and Sortformer. A meeting uses a downloaded Sortformer when Who can't load. ([commit](https://github.com/dhruvsaxena1998/myna/commit/cb65004ed281c8fb6acb6ca30f9f8a5cca42f649))
- Advanced, under each model list, adds your own Whisper, Parakeet or Sortformer model from a path on this Mac or a Hugging Face repo. A model that won't load says why and can't be picked. ([commit](https://github.com/dhruvsaxena1998/myna/commit/83e9e904e7c9ccc3e082f614df83b333229c6b18), [commit](https://github.com/dhruvsaxena1998/myna/commit/8d2add6e283947abfb1984698c75eeaad35186e4))
- Meeting notes can send its audio to an [Endpoint](../../../../GLOSSARY.md#ai) after the meeting in place of the local model. The Endpoint's model must first pass a Test on a 5 s clip and send back timestamps. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447), [commit](https://github.com/dhruvsaxena1998/myna/commit/fc0c7356382e607960caccf52bf47d6b304751cf))
- Transcribe with, in Settings › Meeting notes, is the default for new meetings. The saved Endpoint is kept while the default is the Local model, and the pill offers it after each meeting; changing the default back to Endpoint needs no new Test. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q1](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q8](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- The Endpoint row shows whenever a provider that takes audio exists, also while the default is the Local model. A Test that passes saves the Endpoint and leaves the default as Transcribe with says, and its words say which. Remove deletes the saved Endpoint and puts the Local model back. While an Endpoint is saved, the row carries its label, such as "Sends audio off this Mac", also while the default is the Local model. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q10](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q11](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- An Endpoint for meeting speech-to-text gets only the speech of each track, and a meeting it transcribed says how many minutes went out of the audio of both tracks: `34 of 240 min sent`. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q5](../../../factory/463-send-only-speech-to-stt/questions.md), [Q8](../../../factory/463-send-only-speech-to-stt/questions.md), [Q9](../../../factory/463-send-only-speech-to-stt/questions.md))
- The VAD model that finds the speech (Silero VAD, under 1 MB) is inside the app with its MIT licence notice. It has no download and no row in the Models list. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q2](../../../factory/463-send-only-speech-to-stt/questions.md), [Q12](../../../factory/463-send-only-speech-to-stt/questions.md))
- When an Endpoint leaves a meeting's transcription incomplete after its retries, the meeting offers Try again and Transcribe locally, and keeps the parts that worked. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447))

### Requirements

- A download that fails or that you stop leaves nothing in the models folder. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f15fcb890fa042e11cc6582346353f4cf491008e))
- Remove never deletes a model of your own that lives elsewhere on this Mac. ([commit](https://github.com/dhruvsaxena1998/myna/commit/83e9e904e7c9ccc3e082f614df83b333229c6b18))
- A missing or broken ONNX Runtime shows as an error, never as a crash. ([commit](https://github.com/dhruvsaxena1998/myna/commit/085a75f645fcfcd9ec394b18e2fe2fb1cd8e4265))
- An older Myna keeps working on the models folder and database after this one ran: Parakeet TDT v3 adds one model id and one folder, and no ONNX file is deleted unless you press Remove on its row. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md))
- Myna never deletes the ONNX Parakeet files or ONNX Runtime by itself, also after the move to GGUF: only Delete on the line or on the row removes them, and ONNX Runtime only when no other model needs it. The move adds one setting key per pair, `model_move_<ONNX id>`, which an older Myna never reads. ([spec](../../../factory/491-move-parakeet-users-to-gguf/spec.md))
- The model in use never changes during a launch because of the move. The background step doesn't start the move when its hold would change a model in use at once: the GGUF file is already on disk, voice typing with no pick is on it, and meeting notes' pick is the ONNX model. ([spec](../../../factory/491-move-parakeet-users-to-gguf/spec.md), [build](../../../factory/491-move-parakeet-users-to-gguf/build.md))
- The speech check gives the same ranges on transcribe.cpp as it gave on whisper.cpp, since an Endpoint gets only the speech by them. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md), [Q11](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- An Endpoint transcribes a meeting only after it ends, never while it runs. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447), [note](../../local-ai/issues/13-cloud-stt-endpoint.md))
- The mic's possibly-muted stretches never go to an Endpoint. Myna transcribes them on this Mac. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447))
- A chunk sent to an Endpoint stays under OpenRouter's 25 MB upload limit: the build fails if the chunk length grows past it. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md))
- An older Myna on the same data must see an Endpoint only while the default is Endpoint: `meeting_stt_endpoint` holds one only then, and the saved Endpoint lives in `meeting_stt_offer`. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q8](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- When you remove the Endpoint's provider, new meetings wait, say so and upload nothing. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447))

### Decisions

- **With no saved pick, Apple Speech is the model in use until Parakeet TDT v3 is downloaded.** Why: a new user can dictate without waiting for a download. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d18d67ecb4b704e7bad014c0c938d94c64f3b357))
- **With no saved pick, Parakeet TDT v3 (ONNX) on disk comes before Apple Speech until the GGUF Parakeet TDT v3 is downloaded, and Parakeet Unified (English) (ONNX) on disk does not.** Why: nobody's model changes with the update, and Myna saves nothing for it. Why not Parakeet Unified too: it was never the default, so it would change the model of a user who never chose it. ([Q8](../../../factory/490-speech-to-text-on-transcribecpp/questions.md), [Q21](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- **The GGUF model takes over at the next launch after its download is checked, not during the launch that downloads it.** Why: a model is never swapped while it is loaded or in use, and it fits loading the model at launch (#482). Why not at once: a dictation under way would finish on one model and the next start on another, mid-launch. ([Q4](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- **The move runs once per pair.** Why: a user who picks the ONNX model again afterwards keeps it. Why not at every launch: it would undo that pick each time. ([Q3](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- **The move is built for a pair of models, ONNX to GGUF, and ships the Parakeet v3 pair.** Why: Parakeet Unified (English) moves the same way once its GGUF file exists (#503), by adding one row. Why not move Unified users to GGUF Parakeet v3 now: that swaps a model they chose for another, with no prompt. ([Q1](../../../factory/491-move-parakeet-users-to-gguf/questions.md))
- **The ONNX Parakeet path stays, hidden, for the ONNX Parakeet entries on disk and for custom Parakeet models, and goes in a later release.** Why: a user who downloaded ONNX Parakeet keeps dictating with it until #491 moves them to the GGUF file. Why not remove it now: their model would stop working with the update. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md), [#491](https://github.com/dhruvsaxena1998/myna/issues/491))
- **A loaded model that fails while it transcribes is dropped, so the next dictation or meeting chunk loads it again.** Why: a failed Metal run leaves the model broken until it is made again, so every later dictation would fail. Why not leave it to the idle unload: with unload set to never, it would never come back. ([Q28](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- **Whisper moved from whisper.cpp to transcribe.cpp in the same change that added GGUF Parakeet.** Why: each library links its own ggml under the same names, so one app can't hold both. Why not keep whisper-rs beside it: the build fails to link or mixes the two copies at run time. ([#486](https://github.com/dhruvsaxena1998/myna/issues/486), [spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md))
- **ONNX Runtime is a download, not part of the app.** Why: only Parakeet and Sortformer use it, so people on Whisper or Apple Speech never get it. Why not link it into the app: it was 12.6 MiB of the 27 MiB app binary. ([commit](https://github.com/dhruvsaxena1998/myna/commit/085a75f645fcfcd9ec394b18e2fe2fb1cd8e4265), [plan](#plan-history))
- **ONNX Runtime comes from Microsoft's package on NuGet, pinned by sha256.** Why: that package is Microsoft's own and does not change. Why not Microsoft's GitHub release: its download URL started to answer 404. ([commit](https://github.com/dhruvsaxena1998/myna/commit/4fa67155e799108e2aa5d6c1156f0cfc460699d8))
- **Meeting notes with no pick of its own uses the voice typing model.** Why: installs from before the split keep working, with no database change. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038))
- **Transcribe with offers no [Agent](../../../../GLOSSARY.md#ai).** Why: an Agent takes no audio. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2d625bb899e99587efdfc338f12d20b30dc3fa3f))
- **Settings keeps a default for new meetings beside the saved Endpoint.** Why: the user still sets what a meeting nobody picks for uses. Why not every meeting starting on Local: a user who wants the Endpoint most of the time would click on every meeting. ([Q1](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **The saved Endpoint gets its own setting key, and `meeting_stt_endpoint` keeps meaning the default.** Why: an older build reads that key as the transcriber of every meeting. Why not a new key for the default: an older build would then send every meeting to the cloud. ([Q8](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **A passing Test leaves the default as Transcribe with says.** Why: nothing goes to the cloud by default unless the row says Endpoint. Why not always make it the default, as before: a Test for the pill would change every meeting. ([Q10](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **Remove on the Endpoint row, with no confirmation.** Why: one Test brings it back. Why not no button: the only way to stop the question would be removing the provider. ([Q11](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **The VAD model is bundled in the app.** Why: it is always there, with no download screen and no failure state for a missing file. Why not a download in the Models list: that adds both for a file under 1 MB. ([Q2](../../../factory/463-send-only-speech-to-stt/questions.md))
- **The meeting page shows the minutes sent to an Endpoint.** Why: the owner can see why a bill is high. Why not the AI log: it is not where the owner looks for this. ([Q5](../../../factory/463-send-only-speech-to-stt/questions.md))
- **There is no setting to turn silence skipping off.** Why: a check that can't run already transcribes as before, and Transcribe again with the local model skips the check. ([Q6](../../../factory/463-send-only-speech-to-stt/questions.md), [Q24](../../../factory/463-send-only-speech-to-stt/questions.md))
- **Whisper medium and large-v3 download as q5_0 files.** Why: these files are a third of the full size. ([commit](https://github.com/dhruvsaxena1998/myna/commit/b67b93237170fc689b9d0269ab3643b24799eeae))
- **Whisper Hinglish (Apex) is told to transcribe in English.** Why: it then writes Hindi in Latin letters, as its model card says. ([commit](https://github.com/dhruvsaxena1998/myna/commit/3e7feecfc3779449a2c80978d346182e2006afdb))

## Plan (history)

### Stories
- As a user, I want a curated list per task (speech-to-text: Parakeet, Voz, Whisper; diarization: Who, Sortformer) with size, speed and quality labels.
- As a user, I want downloads with progress, cancel and retry, verified by checksum, so that a corrupt download fails loudly.
- As a user, I want to pick the active model per task and delete ones I don't use.
- As an advanced user, I want a custom model path or Hugging Face repo for the same runtime.
- As a user, I want meeting speech-to-text to run locally by default, or on an Endpoint I choose after the meeting (never live, never for Dictation).

### Decisions (detail in the linked tickets)
- Default speech-to-text is Parakeet TDT 0.6B v3 (ONNX via parakeet-rs), as in the spec. Voz is the same weights on Core ML (macOS 15+): [Uhm, Voz and cloud STT endpoints](../../local-ai/issues/05-stt-models-and-endpoints.md).
- Custom path or Hugging Face repo ships in Phase 1 under Advanced, as in the spec.
- "Meetings speech-to-text: Local model / Endpoint": Groq and Together presets, any other Endpoint must pass a word-timestamp Test; 10-minute FLAC chunks per track, possibly-muted mic spans never uploaded, failed chunks offer Retry or Transcribe locally, off-device pill and per-minute cost: [Speech-to-text through an Endpoint](../../local-ai/issues/13-cloud-stt-endpoint.md).

### Done when
- [ ] Models page lists the catalog on a fresh install with an empty models folder
- [ ] Download, cancel, retry, delete; checksum failure shown
- [ ] Active model per task persists
- [ ] Meeting speech-to-text on a Groq Endpoint transcribes a real meeting, with the pill shown and the Endpoint recorded in the meeting inspector
- [ ] Checked on the real app from a fresh install

### Tickets
1. Catalog and model rows on AI & privacy: bundled catalog (Parakeet, Whisper, Sortformer; Voz and Who listed), size/accuracy/speed, Installed or Download, active model per task saved in SQLite
2. Download manager: Hugging Face download with progress, cancel, retry, sha256 check, atomic move into `models/`, delete
3. Runtimes: `Transcriber` / `Diarizer` behind a fake; Parakeet and Sortformer via parakeet-rs, Whisper via whisper-rs; one slow test per backend on a 10 s fixture
4. Desert Ant via the Swift bridge: Voz and Who through swift-rs (macOS 15+), their SDK fetches weights; attribution on About while one is enabled
5. Advanced: custom model path or Hugging Face repo for the same runtime
6. Meeting speech-to-text on an Endpoint (Groq, Together, Test for others), blocked by stories 05 and 10
7. Fresh-install check (human)
8. Apple Speech: Apple's built-in speech-to-text as a speech-to-text model on macOS 26+, so a user can dictate without downloading Parakeet (detail below)
9. ONNX Runtime on demand: ship without it, download it with the first model that needs it (detail below)
10. Whisper small, medium and large-v3 (#124); 11. Parakeet Unified English (#125)
12. Find a model in a long list: speech-to-text models grouped by provider, Sort by (Recommended, Accuracy, Speed, Size) inside each provider, fuzzy search on the name; the chosen model never searches out of sight (map: the issue “Find a model in a long list: group by provider, sort, filter, search” (milestone 03 · Models))

### 03.8 Apple Speech

Settled with the user on 2026-11-03. Spike on macOS 27 (headless CLI, `say` audio plus `two-speakers.wav`): no Speech Recognition prompt, fillers and stutters kept ("um", "uh", "we should, we should"), the fixture word for word with punctuation, 9 s of audio in 0.16 s, 45 languages, English variants preinstalled.

- **API:** SpeechTranscriber (SpeechAnalyzer), macOS 26+. Below 26 the row shows "Needs macOS 26", like Voz. No SFSpeechRecognizer fallback.
- **Bridge:** this ticket adds the swift-rs Swift package (the spec's Swift bridge; 03.4 reuses it). `@_cdecl` functions: transcribe 16 kHz f32 to segments with times; the language and whether it's installed; download its assets. The deployment target stays 14.2 behind `#available(macOS 26, *)`.
- **Row:** "Apple Speech", vendor Apple, "Built into macOS. Listens in <language>." from the Dictation language (Language you speak on Voice typing, pre-filled from the Mac's language; `supportedLocale(equivalentTo:)`), per the rules cleanup map (the issue “Rules on non-English dictation” (milestone Rules cleanup)). No size. Installed when the language is in `installedLocales` (not `AssetInventory.status`, which says "supported" for preinstalled English). Otherwise Download through `AssetInventory`, with progress and no Cancel (unverified: English is preinstalled on the dev Mac). No Remove: macOS owns the assets. An unsupported language shows "Needs a language Apple supports" and can't be picked.
- **Ratings:** placeholder Accuracy 4, Speed 5. A prototype measures them against Parakeet later.
- **Active model:** the saved pick if it runs here; else Parakeet if installed; else Apple Speech if it runs here; else Parakeet ("Download Parakeet…"). Parakeet stays the recommended model, and downloading it takes over from an Apple Speech that was never picked explicitly.
- **Shared:** one speech-to-text slot for Dictation and Meetings, as today.
- **Permissions:** no Speech Recognition row and no Info.plist key. If macOS refuses anyway, its message shows on the pill.
- **Not here:** Words to remember (SpeechTranscriber has no documented vocabulary option; rules cleanup respells after it, story 04 ticket 5), the language picker (story 04 ticket 10).
- **Tests:** active-model rule and catalog in `models.rs`; Apple Speech row states in Playwright; one slow test on `two-speakers.wav` (macOS 26+).

### Open questions for you
- none

### 03.9 ONNX Runtime on demand

ONNX Runtime is 12.6 MiB of the 27 MiB app binary (cargo-bloat on 0.0.1-beta1), and only Parakeet and Sortformer use it. Someone on Whisper or Apple Speech should never get it.

- **Build:** parakeet-rs without default features, with `load-dynamic` (plus `cpu`, `api-28`, `sortformer`), so `ort` loads `libonnxruntime.dylib` at runtime instead of linking it.
- **Download:** the runtime is a download dependency of the models that need it. Downloading Parakeet or Sortformer fetches it first (once, shared) through the existing download manager: progress, cancel, retry, sha256, atomic move into the app data folder. The row shows one combined size.
- **Version:** pinned to the ONNX Runtime release `ort` 2.0.0-rc.15 expects, from Microsoft's GitHub release for macOS arm64, sha256 in the catalog.
- **Load:** `ort::init_from(path)` once, before the first Parakeet or Sortformer session. Missing or broken runtime is a clear error on the model row ("Runtime missing, Download again"), never a crash.
- **Delete:** the runtime goes when the last model that needs it is deleted.
- **Signing:** a downloaded dylib loaded into a hardened, notarized app needs library validation off (`com.apple.security.cs.disable-library-validation`) or Microsoft's signature to pass. Check this before story 14 signs the app.

Done when: a build without Parakeet has no ONNX Runtime in it (binary about 12 MiB smaller); downloading Parakeet fetches the runtime and dictation works; Whisper-only use never downloads it; command-layer test with a fake download covers "first ONNX model fetches the runtime, second doesn't, deleting the last one removes it".

