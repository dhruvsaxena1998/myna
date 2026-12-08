# Context: speech-to-text on transcribe.cpp

What the job relies on, each with one line on why.

## Decisions and rules

- [`AGENTS.md`, *Compatibility*](../../../AGENTS.md#compatibility-a-users-data-outlives-the-build): an older Myna must work on the models folder and database after this build. It is why ids and folders only add.
- [`questions.md`](questions.md): Q1 scope, Q3 Metal fallback, Q4 custom Whisper error, Q5 meeting default, Q8 the user with no saved pick, Q9 a speech check that fails, Q10 the id and the names, Q11 how close the ranges must be, Q12 one retry of a failed piece, Q21 only ONNX Parakeet v3 comes before Apple Speech, Q22 a last piece of at least 1 s, Q23 which local models get the cut (it replaces Q7).
- [`research/long-clip-drops.md`](research/long-clip-drops.md): the measured drop, the cut rule that stopped it, and Desert Ant Voz on the same clips (Q13), which is why Q23 leaves Voz and Whisper uncut.
- Issue #486: the measurements, and the proof that `whisper-rs` and transcribe.cpp can't share a binary.
- [transcribe-cpp research](https://github.com/dhruvsaxena1998/myna/blob/research/transcribe-cpp/docs/wiki/research/transcribe-cpp.md): build needs, the `.bin` adapter for Whisper and the VAD file, the Metal shader compile.
- [Job 463](../463-send-only-speech-to-stt/spec.md): only speech goes to an Endpoint, by the speech check's ranges. It is why the ranges must not change.
- [ADR 0004](../../adr/0004-software-factory.md): the factory this pack belongs to.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the tier.
- Issues #491, #503, #482, #502: the work this job leaves out and must not block.

## Code

- [`src-tauri/src/runtime.rs`](../../../src-tauri/src/runtime.rs): the `Transcriber` trait, `engine`, `transcriber`, the Whisper and Parakeet runtimes, `ort`, and the slow tests.
- [`src-tauri/src/vad.rs`](../../../src-tauri/src/vad.rs): the speech check on `whisper-rs` today, its constants and tests.
- [`src-tauri/src/models.rs`](../../../src-tauri/src/models.rs): the catalog, `list` with the rule that picks the model in use, `ENGINES`, custom models saved as JSON, `mark_broken`.
- [`src-tauri/src/download.rs`](../../../src-tauri/src/download.rs): `install` fetches ONNX Runtime for a model with `runtime`, `remove` deletes it with the last such model.
- [`src-tauri/src/session.rs`](../../../src-tauri/src/session.rs): `Session::load`, `World::transcriber`, the dictation thread and `impl meeting::Stt`, where both paths get their transcriber.
- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs): `CHUNK` of 4 min and the `Stt` trait a meeting chunk goes through.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): the download and remove commands, `model_event`.
- [`models/local.json`](../../../models/local.json): the catalog.
- [`src/lib/ModelList.svelte`](../../../src/lib/ModelList.svelte), [`src/lib/models.ts`](../../../src/lib/models.ts): the list and the Recommended mark. Expected to stay unchanged.
- `origin/spike/ggml-bench-486`, `spike/ggml-bench/src/main.rs`: the only code in the repo that calls transcribe.cpp.

## Wiki pages

- `docs/wiki/product/stories/03-models.md`: the engine and the new Parakeet v3 entry under *How it works today*, what downloads ONNX Runtime, and the decision that the ONNX Parakeet path stays hidden and is removed in a later release; the decision on the model in use with no saved pick (Q8, Q21)
- `docs/wiki/product/stories/04-dictation.md`: the cut of audio longer than 30 s under *How it works today*, and its decisions (Q23, Q9, Q12)
- `docs/wiki/product/stories/05-meeting-capture.md`: the cut of a meeting chunk longer than 30 s under *How it works today*

## Glossary

Words of [`GLOSSARY.md`](../../../GLOSSARY.md) keep their meaning there: Endpoint, Dictation session, Meeting session, Word to remember.

| Word | Meaning |
|---|---|
| transcribe.cpp | The C++ speech-to-text library that runs Whisper, Parakeet and Silero VAD files on ggml. Myna uses it through the Rust crate `transcribe-cpp`. |
| ggml | The tensor library inside transcribe.cpp and whisper.cpp. Each links its own copy. |
| GGUF | The model file format of ggml. The new Parakeet v3 file is a GGUF file with Q8_0 weights. |
| Metal | The Mac's GPU API. transcribe.cpp runs a model on it by default. |
| CPU backend | transcribe.cpp running a model on the CPU, used when Metal can't load it. |
| Speech check | The bundled Silero VAD model that finds the speech in audio, as sample ranges (`vad.rs`). |
| Pause | A gap between two speech ranges, or between a speech range and an end of the audio. |
| The cut | Splitting audio longer than 30 s at pauses into pieces of at most 30 s, before a local model that does not read short windows transcribes it. |
| Reads short windows | A model that splits a long clip into short windows inside itself: Whisper (30 s) and Desert Ant Voz (15 s). It gets the audio whole and is not cut. Every other local model reads the whole clip in one call. |
| Piece | One part of cut audio, sent to the model in one call. |
| Local model | A speech-to-text model that runs on this Mac: GGUF Parakeet, Whisper, Desert Ant Voz, Apple Speech, ONNX Parakeet, a custom model. Not an Endpoint. |
| Catalog | `models/local.json`, the models Myna offers. |
| Catalog default | The catalog entry with `default` true. Its row says Recommended, and it is the model in use once downloaded when no pick is saved. |
| Saved pick | The model id a user chose, in the `active_model` table. |
| Model in use | The model `models::list` returns as `active` for a task. |
| ONNX Parakeet path | The code that runs a Parakeet model on ONNX Runtime through `parakeet-rs`. |
| Legacy entry | A catalog entry that runs on the ONNX Parakeet path: `parakeet-tdt-v3` and `parakeet-unified-en`. It can't be downloaded any more. |
| On disk | Every file of a catalog entry is in `models/<id>/` at its catalog size (`models::is_installed`). |
| Custom model | A model the user added under Advanced, from a path on this Mac or a Hugging Face repo. |
| Older Myna | A build released before this job, `v0.0.2-beta.28` for the readings. |
| Slow test | An `#[ignore]` test of `runtime.rs` that needs real model files. The gate does not run it. |
