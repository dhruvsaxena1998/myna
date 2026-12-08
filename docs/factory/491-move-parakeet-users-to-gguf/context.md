# Context: move Parakeet users from ONNX to the GGUF files

What the job relies on, each with one line on why.

## Decisions and rules

- [`questions.md`](questions.md): Q1 the move is built for a pair and ships the v3 pair, Q2 who counts as a user on ONNX v3, Q3 the move runs once, Q4 the switch on the next launch, Q5 when the download starts, Q6 a try at each launch with no limit, Q7 the size in the line, Q8 the confirm step of the row's Delete, Q9 which lists show the line.
- [`AGENTS.md`, *Compatibility*](../../../AGENTS.md#compatibility-a-users-data-outlives-the-build): an older Myna must work on the models folder and the database after this build. It is why no ONNX file is deleted by Myna itself, and why the setting key only adds.
- [ADR 0005](../../adr/0005-speech-to-text-on-transcribe-cpp.md): speech-to-text runs on transcribe.cpp, and the ONNX Parakeet path stays for models on disk until users are moved. This job is that move.
- [Job 490](../490-speech-to-text-on-transcribecpp/spec.md): the GGUF entry, the legacy entries and the rule for a user with no saved pick (its Q8 and Q21), which this job holds during the move.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the tier.
- Issues #262 (the map), #487 (its decisions), #503, #482, #502: the work this job leaves out and must not block.

## Code

- [`src-tauri/src/models.rs`](../../../src-tauri/src/models.rs): `list` decides the model in use, with the ONNX v3 fallback after the installed catalog default. `legacy`, `is_installed`, `forget`, `runtime`. An unknown saved id falls back there.
- [`src-tauri/src/session.rs`](../../../src-tauri/src/session.rs): `active_for` (line 198) calls `models::list` at every load. It is why a user with no saved pick would switch during a launch without the hold. Expected to stay unchanged.
- [`src-tauri/src/download.rs`](../../../src-tauri/src/download.rs): `install` and `fetch` download and check the SHA-256, and `sweep` clears a download cut by a quit. `remove` deletes ONNX Runtime with the last model that needs it.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): `model_download` and its thread, `model_delete`, the map of running downloads, `model_event`, and the setup block where `Session::new` is called.
- [`src-tauri/src/runtime.rs`](../../../src-tauri/src/runtime.rs): `check` loads a model once and lets it go. It is the check of this job. Today only a model added under Advanced gets it after its download.
- [`src-tauri/src/storage.rs`](../../../src-tauri/src/storage.rs): `read_text` and `write_text` for the `setting` table, and the rules for its keys.
- [`src-tauri/src/update.rs`](../../../src-tauri/src/update.rs), `update_restart` in `lib.rs`: an update installs only on Restart, so the new build always starts with a launch.
- [`models/local.json`](../../../models/local.json): the catalog, with `parakeet-tdt-v3` (670,479,942 bytes), `parakeet-tdt-v3-gguf` (739,508,576 bytes) and the ONNX Runtime file (39,345,168 bytes on disk; its `size` of 139 MB is the archive).
- [`src/lib/ModelList.svelte`](../../../src/lib/ModelList.svelte), [`src/lib/models.ts`](../../../src/lib/models.ts): the list, its row and its Remove step, used for voice typing, meeting notes and diarization.
- [`src/routes/settings/+page.svelte`](../../../src/routes/settings/+page.svelte): the `models` and `mmodels` views that show the two speech-to-text lists.
- [`tests/meeting-model.spec.ts`](../../../tests/meeting-model.spec.ts): how a UI test fakes `models_list` and `model_delete`.

## Wiki pages

- `docs/wiki/product/stories/03-models.md`: the background download, the switch on the next launch, the "Older version" row and the line under *How it works today*; that Myna never deletes the ONNX files by itself under *Requirements*; the decisions of Q1, Q3 and Q4 under *Decisions*

## Glossary

Words of [`GLOSSARY.md`](../../../GLOSSARY.md) keep their meaning there: Dictation session, Meeting session. The words of [job 490's glossary](../490-speech-to-text-on-transcribecpp/context.md#glossary) that this job uses are repeated here.

| Word | Meaning |
|---|---|
| The move | What this job builds: taking a user from the ONNX model of a pair to its GGUF model, with the download, the check, the switch and the offer. |
| Pair | An ONNX catalog id and the GGUF catalog id that replaces it. This job ships one: `parakeet-tdt-v3` to `parakeet-tdt-v3-gguf`. |
| State | Where the move of one pair is: no state, `started`, `ready`, `moved` or `closed`. One row of the `setting` table for each pair ([design.md](design.md#the-state)). |
| Held | A pair whose state is `started` or `ready`. While the v3 pair is held, a user with no saved pick stays on ONNX v3 even when the GGUF files are on disk. |
| Checked | A GGUF model whose download passed the SHA-256 check and which then loaded once (`runtime::check`). |
| Launch step | The part of the move that runs at the start of a launch, before any model loads. It is the only place that switches a user. |
| Background step | The part of the move that runs about 30 s after launch, off the main thread, and starts the download when the ONNX model of a pair is the model in use. |
| The switch | The launch step's change from the state `ready` to `moved`: each saved pick of the ONNX id becomes the GGUF id, and the hold ends. |
| Offer | What Settings gets for a pair after the switch while the ONNX files are on disk: the name, the size that Delete frees, and whether the line is still open. |
| The line | The one line above a speech-to-text list that offers Delete or Keep for the older files. |
| GGUF | The model file format of ggml, which transcribe.cpp runs. |
| ONNX Runtime | The library that runs ONNX models. A download of its own, shared by the models that need it, in `models/onnxruntime/`. |
| ONNX Parakeet path | The code that runs a Parakeet model on ONNX Runtime through `parakeet-rs`. |
| Legacy entry | A catalog entry that runs on the ONNX Parakeet path: `parakeet-tdt-v3` and `parakeet-unified-en`. It is listed only while its files are on disk, and it can't be downloaded again. |
| Catalog | `models/local.json`, the models Myna offers. |
| Catalog default | The catalog entry with `default` true: the GGUF Parakeet v3. It is the model in use once downloaded when no pick is saved. |
| Saved pick | The model id a user chose for a task, in the `active_model` table. |
| Model in use | The model `models::list` returns as `active` for a task: the saved pick, or a fallback when none is saved. |
| On disk | Every file of a catalog entry is in `models/<id>/` at its catalog size (`models::is_installed`). |
| Custom model | A model the user added under Advanced, from a path on this Mac or a Hugging Face repo. |
| Older Myna | A build released before this job, `v0.0.2-beta.28` for the readings. |
