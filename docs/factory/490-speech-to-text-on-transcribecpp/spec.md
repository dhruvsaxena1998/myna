---
id: 490
title: "03.12 Speech-to-text on transcribe.cpp (ggml on Metal)"
issue: https://github.com/dhruvsaxena1998/myna/issues/490
created: 2026-12-08
---

## Summary

- Whisper models, the [speech check](context.md#glossary) and a new Parakeet v3 GGUF model run on [transcribe.cpp](context.md#glossary) on the Mac's GPU. `whisper-rs` leaves in the same change. The GGUF model replaces ONNX Parakeet v3 as the [catalog default](context.md#glossary).
- Audio longer than 30 s is [cut](context.md#glossary) at a pause into pieces of at most 30 s before a local speech-to-text model transcribes it, for dictation and for meeting chunks. Whisper and Desert Ant Voz [read short windows](context.md#glossary) themselves and get the audio whole ([Q23](questions.md)).
- Out: Parakeet Unified English as GGUF and the recommendation by language (#503), moving users from ONNX to GGUF (#491), load at launch (#482), idle Metal wake-ups (#502).
- Risk tier: high (*Names a build looks up*, *Concurrency*).
- 53 criteria: 43 by test, 10 by reading. No question is open.

## Problem

Parakeet runs on ONNX Runtime on the CPU, and Whisper runs on whisper.cpp through `whisper-rs`. On an M4, Parakeet v3 on transcribe.cpp with Metal was about 1.8 times as fast and used a third of the memory (#486).

transcribe.cpp cannot ship beside `whisper-rs`. Each crate links its own copy of [ggml](context.md#glossary) under the same symbol names, and the two versions differ. One binary with both either fails to link or mixes the two copies at run time (#486).

A model can drop a stretch of text when it gets a long clip in one call. GGUF Parakeet v3 dropped 29 words of a 48 s clip, and ONNX Parakeet v3 dropped 10 words of a 32 s clip. The same GGUF clip cut at a pause lost nothing ([research](research/long-clip-drops.md)). Desert Ant Voz dropped nothing on the same clips whole, and lost text in two of them when cut. Voz and Whisper read a long clip in short windows themselves. So the cut goes in front of every local model that reads the whole clip in one call ([Q23](questions.md)).

## What changes

How the builder does it: [design.md](design.md).

- **Engine.** Every Whisper model in the catalog, and a Whisper model added under Advanced, loads its existing `.bin` file with transcribe.cpp. The speech check loads the bundled `ggml-silero-v5.1.2.bin` with transcribe.cpp and gives the ranges it gave before. The app has no `whisper-rs` in it.
- **New model.** Settings › Speech models lists Parakeet v3 as a Q8_0 GGUF file of 739,508,576 bytes, marked Recommended. Its download fetches no ONNX Runtime. Onboarding offers it as the recommended model, and Apple Speech covers the wait, as today.
- **ONNX Parakeet.** Parakeet TDT v3 and Parakeet Unified (English) on ONNX are [legacy entries](context.md#glossary). A legacy entry is in the list only while its files are [on disk](context.md#glossary). Its name ends with " (ONNX)", and the GGUF row has the name "Parakeet TDT v3" ([Q10](questions.md)). It still runs, can be picked and can be removed. A custom ONNX Parakeet model under Advanced works as before.
- **ONNX Runtime.** Only Sortformer or a custom ONNX model downloads it. Myna removes it only when no model on disk needs it, legacy entries included.
- **Metal failure.** When a model can't load on Metal, Myna loads it on the CPU backend of transcribe.cpp and writes one log line. The dictation still gives its text ([Q3](questions.md)).
- **A custom Whisper model that won't load.** A model that is being added is not added. For a model added by an earlier build, its row shows the load error, and each dictation with it ends with that error. Myna deletes nothing and keeps the saved pick, and the user can pick another model ([Q4](questions.md), [Q17](questions.md)).
- **Meeting notes.** With no pick of its own, meeting notes still uses the dictation model ([Q5](questions.md)).
- **The cut.** A dictation or a meeting chunk longer than 30 s goes to the model as pieces of at most 30 s, cut at a pause. The texts come back joined in order, and each segment keeps its time in the whole audio. This holds for every local model that does not [read short windows](context.md#glossary) itself: GGUF Parakeet, both legacy entries, a custom Parakeet model and Apple Speech. Whisper models, a custom Whisper model included, and Desert Ant Voz get the audio whole, as before this job ([Q23](questions.md)). Audio sent to an Endpoint is not cut ([Q7](questions.md)). When the speech check fails, the cut is every 30 s ([Q9](questions.md)). A piece that fails is transcribed once more, and a second failure fails the whole call ([Q12](questions.md)).
- **An existing user with no saved pick.** With ONNX Parakeet v3 on disk, they keep it, also where Apple Speech is usable, until the GGUF entry is downloaded. Myna writes nothing to the database for this ([Q8](questions.md)).

## Must never happen

1. **An older Myna stops working on the models folder or the database after this build ran** (data loss). This build adds one model id and one folder, and changes nothing an older build reads. Criteria: [AC36 to AC40](#compatibility). Rules: `AGENTS.md`, *Compatibility*.
2. **The cut loses, repeats or reorders audio** (data loss). The pieces cover every sample once, in order, for any audio and any result of the speech check. A model that reads short windows itself gets every sample in one call ([Q23](questions.md)). Criteria: [AC28 to AC35, AC49, AC50, AC52](#the-cut). The failure model: a missing pause gives a cut at 30 s ([Q6](questions.md)), a speech check that fails gives a cut every 30 s ([Q9](questions.md)), and a piece that fails twice fails the whole call with no text ([Q12](questions.md)). The speech check only places the cuts here. It never decides what is transcribed.
3. **Two copies of ggml in one binary** (correctness). Criteria: [AC2](#the-engine). Source: #486.
4. **Myna deletes a file that a model on disk still needs** (data loss). ONNX Runtime stays while a legacy entry, Sortformer or a custom ONNX model on disk needs it. This build deletes no ONNX model file unless the user presses Remove on its row. Criteria: [AC22 to AC24](#onnx-runtime), [AC39](#compatibility).
5. **A dictation ends with no text and no error because Metal failed** (correctness). Criteria: [AC7 to AC9](#metal-failure). Decision: [Q3](questions.md).
6. **The speech check gives different ranges than before** (data loss and privacy). Job 463 sends only the speech of a meeting to an Endpoint, by these ranges. Criteria: [AC10, AC11](#the-speech-check).

No item is of class security. The new download uses the existing download path, which checks the pinned revision and the SHA-256 of the catalog ([AC12](#the-catalog)).

## Acceptance criteria

The slow tests are the `#[ignore]` tests of `runtime.rs`. They need the model files, so the gate does not run them. The builder runs them and records the output ([design.md](design.md#slow-tests)).

### The engine

| AC | Check | Criterion |
|---|---|---|
| AC1 | [reading] | `src-tauri/Cargo.toml` has `transcribe-cpp` at the exact version `=0.5.2` with the `metal` feature and without the `shared` feature. |
| AC2 | [test] | `src-tauri/Cargo.lock` has no package named `whisper-rs` or `whisper-rs-sys`. A test reads the file and fails when either name is there. |
| AC3 | [test] | Slow test. Each Whisper model of the catalog (`whisper-small`, `whisper-medium`, `whisper-large-v3-turbo`, `whisper-large-v3`, `whisper-hinglish-apex`) loads from the `.bin` file that the catalog names today and transcribes `two-speakers.wav` with a word error rate under 0.2. |
| AC4 | [test] | Slow test. On `two-speakers.wav`, a Whisper model returns at least one segment, and every segment has `0 <= start < end <= ` the length of the audio in seconds, with starts in ascending order. |
| AC5 | [reading] | The Whisper path passes the words to remember to transcribe.cpp as the prompt when `bias` got a text that is not empty, and passes the model's `language`. When the field is empty it passes no language, and transcribe.cpp detects it. |
| AC6 | [test] | With an empty models folder, loading each catalog speech-to-text model that has files gives an error that starts with `Couldn't load <model name>`, and the test process does not crash. The new GGUF model and both legacy entries are in the test. |

### Metal failure

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | Given a load on Metal that fails and a load on the CPU backend that works, loading the model gives a transcriber, and one log line names the model and says it runs on the CPU. |
| AC8 | [test] | Given a load on Metal that works, the CPU backend is not tried and no fallback line is logged. |
| AC9 | [test] | Given a load that fails on Metal and on the CPU backend, the result is the error `Couldn't load <model name>: <reason of the CPU load>`. Nothing panics. |

### The speech check

| AC | Check | Criterion |
|---|---|---|
| AC10 | [test] | On a fixed clip of at least 60 s that has at least 3 pauses, the speech check gives the ranges that the `whisper-rs` build gave. The expected ranges are recorded from the `whisper-rs` build before the swap and written in the test. The check gives the same number of ranges, and each start and each end is within 672 samples of the recorded value ([Q11](questions.md), [Q27](questions.md)). The meeting test of the quiet word expects what transcribe.cpp finds, and `docs/wiki/product/stories/05-meeting-capture.md` says the same ([Q27](questions.md)). |
| AC11 | [test] | The tests that `vad.rs` has today pass with their assertions unchanged: a missing model file is an error that names the file, 30 s of silence gives no range and no error, speech placed at 10 s is found there, and the bundled model file has the same SHA-256. |

### The catalog

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | `models/local.json` has one new speech-to-text entry with repo `handy-computer/parakeet-tdt-0.6b-v3-gguf`, revision `d8d8c32cb2017c57e5307767343e97870f8a7f53`, one file `parakeet-tdt-0.6b-v3-Q8_0.gguf` of 739,508,576 bytes with SHA-256 `5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7`, `default` true and `runtime` false or absent. Its id is `parakeet-tdt-v3-gguf` and its name is "Parakeet TDT v3" ([Q10](questions.md)). |
| AC13 | [test] | Exactly one speech-to-text entry of the catalog has `default` true, and it is the new GGUF entry. |
| AC14 | [test] | The entries `parakeet-tdt-v3` and `parakeet-unified-en` keep their ids, repos, revisions, files, sizes and SHA-256 values. |
| AC15 | [test] | With an empty models folder, the lists for voice typing and for meeting notes hold the new GGUF entry and neither legacy entry. |
| AC16 | [test] | With the files of `parakeet-tdt-v3` and ONNX Runtime on disk, the lists hold `parakeet-tdt-v3` as installed, picking it succeeds, and it loads through the ONNX Parakeet path. The same holds for `parakeet-unified-en`. |
| AC17 | [test] | Given a saved pick of `parakeet-tdt-v3` with its files on disk, the model in use after this build starts is `parakeet-tdt-v3`, for voice typing and for meeting notes. |
| AC18 | [test] | Removing a legacy entry deletes its folder, drops it as a saved pick, and takes it out of the lists. |
| AC19 | [test] | With no saved pick and the GGUF entry downloaded, the model in use is the GGUF entry. With no saved pick, nothing downloaded and Apple Speech usable, the model in use is Apple Speech. |
| AC20 | [test] | With no pick saved for meeting notes, meeting notes uses the voice typing model, also when that model is the GGUF entry. |
| AC44 | [test] | The name of `parakeet-tdt-v3` is "Parakeet TDT v3 (ONNX)", and the name of `parakeet-unified-en` is "Parakeet Unified (English) (ONNX)" ([Q10](questions.md)). |
| AC45 | [test] | With no saved pick, `parakeet-tdt-v3` installed (its files and ONNX Runtime on disk) and the GGUF entry not downloaded, the model in use is `parakeet-tdt-v3`, for voice typing and for meeting notes, with Apple Speech usable and with Apple Speech not usable ([Q8](questions.md)). What holds for `parakeet-unified-en`: AC51. |
| AC46 | [test] | After the list of AC45 is read, the `active_model` table has no row ([Q8](questions.md)). |
| AC51 | [test] | With no saved pick, `parakeet-unified-en` installed, `parakeet-tdt-v3` not on disk and the GGUF entry not downloaded, the model in use is Apple Speech when it is usable, and the GGUF entry when it is not. It is never `parakeet-unified-en` ([Q21](questions.md)). |
| AC21 | [test] | Slow test. The GGUF entry loads from its downloaded file, transcribes `two-speakers.wav` with a word error rate under 0.2, and returns segments with `0 <= start < end <= ` the length of the audio in seconds, with starts in ascending order. |

### ONNX Runtime

| AC | Check | Criterion |
|---|---|---|
| AC22 | [test] | Downloading the GGUF entry or a Whisper model with no ONNX Runtime on disk fetches that model only. ONNX Runtime is not fetched. |
| AC23 | [test] | Downloading Sortformer, or a custom ONNX model, with no ONNX Runtime on disk fetches ONNX Runtime first, then the model. |
| AC24 | [test] | Fault matrix on what Remove does to ONNX Runtime. Removing Sortformer keeps ONNX Runtime in each of these states: the files of a legacy entry are on disk, a custom ONNX model is on disk, a model that needs ONNX Runtime is downloading. Removing the GGUF entry or a Whisper model never removes ONNX Runtime. Removing the last model on disk that needs ONNX Runtime, with none downloading, removes it. |

### Custom models

| AC | Check | Criterion |
|---|---|---|
| AC25 | [test] | Adding a Whisper file on this Mac that transcribe.cpp can't load fails with the load error, and the model is not added. The file is still there. |
| AC26 | [test] | Given a custom Whisper model that an earlier build saved as loaded, and that transcribe.cpp can't load: when a load fails, the Settings window gets the model's `failed` state with the error, the file and the saved entry stay, and picking another model succeeds. |
| AC27 | [test] | `ENGINES` holds the same four ids as before, each with the same task. A custom model with the engine `parakeet-tdt`, `parakeet-unified` or `sortformer` loads through ONNX Runtime. |

### The cut

A piece is one part of the audio that goes to the model in one call. 30 s is 480,000 samples at 16 kHz.

| AC | Check | Criterion |
|---|---|---|
| AC28 | [test] | Under the cut, audio of 30 s or less goes to the model whole, in one call, and the speech check does not run for it. |
| AC29 | [test] | Property test. For any audio length over 30 s and any list of speech ranges, the empty list included: the first piece starts at sample 0, each piece starts where the one before ends, the last piece ends at the last sample, no piece is empty, no piece is longer than 30 s, and the last piece is at least 1 s (16,000 samples) long ([Q22](questions.md)). |
| AC30 | [test] | When the speech ranges leave a pause inside the window that the cut rule of [design.md](design.md#the-cut) allows, the cut is inside that pause: no speech range holds the cut sample. The one exception is a cut that would leave less than 1 s: it is at 1 s before the end of the audio ([Q22](questions.md)). |
| AC31 | [test] | When the speech ranges leave no pause in the 30 s after a piece starts, that piece is exactly 30 s long. The one exception is a cut that would leave less than 1 s: the piece ends 1 s before the end of the audio ([Q22](questions.md)). |
| AC32 | [test] | When no call fails, the model is called once per piece, in order. The result holds every segment of every piece in that order, and each segment's start and end are moved by its piece's start in seconds. |
| AC33 | [test] | The words given to `bias` reach the model under the cut. |
| AC34 | [reading] | One wrapper holds the cut, and one function says whether a model reads short windows. Dictation and the meeting path both get their transcriber at one place, which puts the wrapper in front of every model for which that function says no. The path that sends audio to an Endpoint does not go through it. |
| AC35 | [test] | Fault matrix on the wrapper, with a fake model and a fake speech check. For each of these, the result is as stated. The speech check returns an error: the audio is cut every 30 s, the result holds the segments of every piece, and one log line says that the speech check failed ([Q9](questions.md)). The speech check returns no range: the audio is cut every 30 s. The model fails once on the first, a middle or the last piece and works on the second try: the model is called twice for that piece and once for each other piece, and the result holds the segments of each piece once, in order ([Q12](questions.md)). The model fails twice on the first, a middle or the last piece: the call returns the second error and no text, and no later piece goes to the model. |

| AC49 | [test] | The function that says whether a model reads short windows says yes for Desert Ant Voz, for each Whisper model of the catalog and for a custom model with the engine `whisper`. It says no for the GGUF entry, both legacy entries, Apple Speech, a custom model with the engine `parakeet-tdt` or `parakeet-unified`, and a model whose engine it does not know ([Q23](questions.md)). |
| AC50 | [test] | With a fake model and a fake speech check, for audio longer than 30 s: a model that reads short windows is called once with every sample, and the speech check does not run. A model that does not is called once per piece ([Q23](questions.md)). |
| AC52 | [test] | Slow test. Each Whisper model of the catalog, loaded with transcribe.cpp, reports the feature `LongForm` (it handles audio longer than its 30 s window in one run). |
| AC53 | [test] | When a loaded local model's run fails, after the one retry of a piece when the audio is cut, Myna drops that model from its slot (the dictation slot or the meeting slot). The next dictation or meeting chunk loads the model again, through the Metal-then-CPU load of AC7 to AC9. With a fake model that fails from one call on: the failing dictation shows its error, and the next dictation loads the model again; the same for two meeting chunks ([Q28](questions.md)). |

### Compatibility

| AC | Check | Criterion |
|---|---|---|
| AC36 | [reading] | The diff adds no migration, no table, no column and no setting key, and changes no Keychain name and no path in the models folder that exists today. The `migrations_only_add` test is unchanged. The only new stored values are the new model id in `active_model.model_id` and the folder `models/<new id>/`. |
| AC37 | [test] | Fault matrix on the rule that picks the model in use. For a saved pick whose id is not in the lists, in each of these states, the rule returns a model of the list or none, and never an error: ONNX Parakeet v3 on disk, no model on disk, Apple Speech usable, Apple Speech not usable. |
| AC38 | [reading] | In the release `v0.0.2-beta.28`, `models::list` of `src-tauri/src/models.rs` does the same for a saved id it does not know: it uses another model and returns no error. The reading names the lines. |
| AC39 | [test] | Given the files of `parakeet-tdt-v3` and ONNX Runtime on disk, downloading the GGUF entry leaves every one of those files in place with the same size. |
| AC40 | [test] | A custom model saved by this build has no field that the `Model` struct of `v0.0.2-beta.28` lacks, or each new field has `#[serde(default)]` and the saved JSON still loads into a struct without it. |

### Docs

The pages are the ones [context.md](context.md#wiki-pages) names.

| AC | Check | Criterion |
|---|---|---|
| AC41 | [reading] | `docs/wiki/product/stories/03-models.md` says, under *How it works today*, what the list offers and what downloads ONNX Runtime after this job, in the page format, each item with its source link. |
| AC42 | [reading] | The same page has, under *Decisions*, that the ONNX Parakeet path stays hidden for models on disk and custom models, and is removed in a later release, with its why. |
| AC43 | [reading] | `README.md` names Parakeet v3 as running on the Mac's GPU, and its build notes say that the transcribe.cpp build needs CMake. |
| AC47 | [reading] | `docs/wiki/product/stories/04-dictation.md` and `docs/wiki/product/stories/05-meeting-capture.md` each say, under *How it works today*, that audio longer than 30 s is cut at a pause into pieces of at most 30 s before a local model transcribes it. `04-dictation.md` has, under *Decisions*, the cut in front of every local model except Whisper and Desert Ant Voz, which read short windows themselves ([Q23](questions.md)), the cut every 30 s when the speech check fails ([Q9](questions.md)) and the one retry of a failed piece ([Q12](questions.md)), each with its why and its source link. |
| AC48 | [reading] | In `docs/wiki/product/stories/03-models.md`, the decision on the model in use with no saved pick says that ONNX Parakeet v3 on disk comes before Apple Speech until the GGUF entry is downloaded, and that Parakeet Unified (English) on disk does not, with its why and links to [Q8](questions.md) and [Q21](questions.md). |

## Out of scope

- Parakeet Unified English as GGUF, its licence and NOTICE, the recommendation by the Mac's language, and the saved v3 choice on first launch: #503 ([Q1](questions.md)).
- Moving a user from ONNX Parakeet to the GGUF file, the "Older version" row and the offer to delete the old files: #491.
- Loading the model at launch, keeping it warm and the speech-to-text thread: #482. This job leaves when a model loads and unloads as it is.
- The idle wake-ups of a loaded model on Metal: #502.
- A new engine under Advanced for a custom GGUF model, and Whisper files that are not `.bin`.
- Sortformer on transcribe.cpp. Sortformer stays on ONNX Runtime.
- Cutting audio that goes to an Endpoint ([Q7](questions.md)).
- A way for the user to mark a custom model as one that reads short windows. A custom model follows its engine ([Q23](questions.md)).
- A fork or a patch of transcribe.cpp.
- A hand check of the texts before the merge. The owner read them in the interview ([Q2](questions.md), [Q6](questions.md)).

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Names a build looks up (high) | A new folder in the models folder, and a new model id that the database saves. |
| Concurrency (high) | The speech check keeps its model behind a `Mutex`, the cut runs inside the dictation and meeting session lifecycle, and the cut calls the speech check from the thread that holds the transcriber's lock. |
| Stored data (high) | Only if a field is added to `Model`, which custom models save as JSON. The design avoids it. |
| Background work (medium) | Model loading and downloads change. |
| Shared frontend state (medium) | Only if `src/lib/models.ts` changes. |

The **ui** and **ux** prosecutors join only if the diff touches a `.svelte` file or `src/routes/`.
