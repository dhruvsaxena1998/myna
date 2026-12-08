# Design: speech-to-text on transcribe.cpp

How the builder carries out [spec.md](spec.md). The spec says what must hold. This file gives the outputs, the rules, the order and the commands.

## Outputs

| File | Change |
|---|---|
| `src-tauri/Cargo.toml`, `Cargo.lock` | `whisper-rs` out. `transcribe-cpp = { version = "=0.5.2", features = ["metal"] }` in. `parakeet-rs` stays as it is. |
| `src-tauri/src/vad.rs` | The speech check on `transcribe_cpp::Model::vad_session`. `speech` keeps its signature. |
| `src-tauri/src/runtime.rs` | Whisper on transcribe.cpp, a GGUF Parakeet engine, the Metal fallback, the cut wrapper. |
| `src-tauri/src/models.rs` | Legacy entries leave the lists unless on disk. The rule of Q8. |
| `src-tauri/src/download.rs`, `lib.rs` | Only what AC22 to AC24 need. Read first: the code may already hold. |
| `models/local.json` | The new entry `parakeet-tdt-v3-gguf`, `default` moved to it. " (ONNX)" added to the names of the two legacy entries (Q10). The tests that assert `Couldn't load Parakeet TDT v3: …` follow the new name. |
| `docs/wiki/product/stories/03-models.md`, `04-dictation.md`, `05-meeting-capture.md`, `README.md` | AC41 to AC43, AC47, AC48. |

Expect no change under `src/`. The lists are filtered in Rust, and `ModelList.svelte` reads `default` for the Recommended mark.

## Rules

- **Read the crate, not this file, for its API.** The spike used `Model::load(path)`, `model.session()`, `session.run(pcm, &RunOptions::default())`, `model.backend()`, `model.vad_session()`, `vad.run(pcm, &VadOptions::default())` with `start_sample` and `end_sample` (`git show origin/spike/ggml-bench-486:spike/ggml-bench/src/main.rs`). The names for the CPU backend, the prompt, the language and the segment times are in the crate source under `~/.cargo/registry/src/*/transcribe-cpp-0.5.2/` and `transcribe-cpp-types-0.5.2/`.
- **No `unsafe impl Send`.** `Transcriber` is `Send`. If a transcribe.cpp type is not `Send`, stop and write the fact in `build.md` for the foreman.
- **No new field on `Model`.** A legacy entry is a catalog speech-to-text model with `runtime` true and an empty `engine`. Derive it in one function. Custom models save `Model` whole as JSON, so a new field would be stored data.
- **A new engine name stays out of `ENGINES`.** `runtime::engine` maps the new id to an internal name such as `parakeet-gguf`. `ENGINES` is the list that Advanced offers, and a custom GGUF model is out of scope.
- **`models::find` and `models::get` still return a legacy entry.** Only `list` and `task_models` leave it out, and only while its files are not on disk. On disk means `models::is_installed`: every catalog file in `models/<id>/` at its catalog size. A legacy entry with files on disk and no ONNX Runtime keeps today's row, which offers Download for the runtime.
- **The speech check stays on the CPU**, as the comment in `vad.rs` says, so the same audio gives the same ranges. Keep `THRESHOLD` 0.4 and `MIN_SPEECH_MS` 250. Set every other VAD option to the value whisper.cpp used by default. Read those in `~/.cargo/registry/src/*/whisper-rs-sys-0.15.0/whisper.cpp/include/whisper.h` and `src/whisper.cpp` (`whisper_vad_default_params`) before `whisper-rs` leaves the lock file.
- **No lock held across a lock.** The cut calls `vad::speech`, which locks `VAD`, from a thread that holds the transcriber slot. `vad::speech` must not take the slot or the database. A test must not hold the database `Mutex` while it calls code that takes it (`AGENTS.md`, *Tests*).
- **Storage rules:** `AGENTS.md`, *Compatibility*. Do not edit `migrations_only_add`.
- **AC10 that does not hold.** When the ranges differ from the recorded ones by more than Q11 allows, stop and report the difference in `build.md`. Do not widen the limit and do not record the ranges again on the new engine.
- **One source.** The model in use is decided in one place, `models::list`, from the saved pick and the files on disk, each time it is asked. This job stores no second copy of it: Q8's rule writes nothing, and a legacy entry is derived from the catalog and the disk. The loaded transcriber in the session's slot is keyed by the model id and is loaded again when `list` names another id, as today.

## Order of steps

1. **Record the ranges first.** On the unchanged code, write the AC10 test: build a clip of at least 60 s from `two-speakers.wav` and silence with at least 3 pauses, print `vad::speech` on it, and write the ranges into the test as the expected value. Run it green. Commit. This is the only proof of "as before", and it is gone once `whisper-rs` is.
2. **Swap the crate.** Remove `whisper-rs`, add `transcribe-cpp`. Port `vad.rs`, then Whisper in `runtime.rs`. The AC10 and AC11 tests are the check. Add the AC2 test on `Cargo.lock`.
3. **Metal fallback.** One load function that takes the two loads as closures, Metal first, then CPU, and the log as a third, so AC7 to AC9 run with fakes and no model file. Log with `eprintln!`, as the file does today.
4. **GGUF Parakeet.** The engine, the catalog entry, the `default` flag. Map the result's segments to `Segment` in seconds.
5. **Lists and ONNX Runtime.** The legacy rule in `models.rs`. Then read `download::install`, `download::remove` and their callers in `lib.rs` (lines 202 to 244): `remove` gets `models::everything`, which must still hold the legacy entries so that AC24 holds.
6. **The cut.** See below.
7. **Q8's rule.** In `list`, between the catalog default that is installed and Apple Speech: `parakeet-tdt-v3` when it is installed, and only that id. `parakeet-unified-en` on disk changes nothing (Q21, AC51). The fallback of meeting notes to the voice typing model stays in front of it. Write nothing to `active_model`.
8. **Slow tests, docs, gate.**

## The cut

Two parts, so the rule is tested without a model.

**A pure function** from the audio length and the speech ranges to the pieces, as sample ranges. The rule is the one measured in [research/long-clip-drops.md](research/long-clip-drops.md), *Method*, step 2:

1. Audio of 30 s or less is one piece.
2. From the start of a piece, look at the pauses that lie 15 s to 30 s ahead. A pause is a gap between two speech ranges, or between a range and an end of the audio. Only the part of a pause inside the 15 s to 30 s window counts, for its length and for its middle, so a cut is never more than 30 s ahead. Cut in the middle of the longest one.
3. With no pause there, look 5 s to 30 s ahead in the same way.
4. With no pause there, cut at exactly 30 s.
5. Q22: when less than 1 s (16,000 samples) is left after a cut, move the cut back to 1 s before the end.
6. Repeat from the cut until 30 s or less is left. That is the last piece.

AC29 is a property test on this function: use the `proptest` crate if `Cargo.toml` has it, otherwise a loop over lengths and ranges from a seeded generator of your own. Add no dependency for it.

**A wrapper** that implements `Transcriber` around any `Box<dyn Transcriber>` and a speech check passed in as a closure. `transcribe` returns the inner result for audio of 30 s or less. Otherwise it runs the speech check once on the whole audio, gets the pieces, calls the inner model once per piece in order, moves each segment's `start` and `end` by the piece's start in seconds, and returns all segments. `bias` goes to the inner model.

- **The speech check returns an error (Q9):** the pieces come from the pure function with an empty list of ranges, which gives a cut every 30 s. One `eprintln!` line says so.
- **A piece fails (Q12):** call the inner model once more for that piece, at once. Keep only the segments of the call that worked, so a piece is never in the result twice. When the second call fails too, return its error, send no later piece, and return no text.
- **Audio of 30 s or less** is not a piece of the cut: it gets one call and no retry, as before this job (Q15).
- **The speech check only places the cuts.** Every sample goes to the model, also in *Transcribe again* with the local model, which skips the meeting's own speech check (job 463, Q24). A meeting chunk that the meeting's speech check already cut is checked once more here when it is longer than 30 s.

**Which models get the wrapper (Q23).** One function in `runtime.rs` says whether a model reads short windows itself, from `runtime::engine(m)`: yes for `whisper` and `voz`, no for every other engine, the ones it does not know included. So a model added later is cut until someone adds its engine there. A custom model follows its engine: `whisper` is not cut, `parakeet-tdt` and `parakeet-unified` are. Add no field to `Model` for it. The wrapper goes in front of a model only when the function says no. AC49 tests the function, and AC50 tests the place that applies it with a fake model. AC52 is one more assertion in the slow Whisper tests: the crate's capability probe gives `Feature::LongForm` (`transcribe-cpp-types-0.5.2/src/types.rs`). When it does not, stop and write the fact in `build.md`.

Put the wrapper where both paths get their transcriber: `Session::load` calls `World::transcriber` (`session.rs`, about line 207 and line 522), and the meeting path reaches the same slot through `impl meeting::Stt for Session`. The app's `World` has the resource folder for `vad::model_path`. The tests' fake `World` passes a fake speech check. The Endpoint path does not use `Transcriber`, so it is not cut.

## Slow tests

The `#[ignore]` tests of `runtime.rs` prove AC3, AC4, AC21 and AC52. They read the models folder named by `MYNA_MODELS`, or the app's own.

```sh
cargo test --release --manifest-path src-tauri/Cargo.toml -- --ignored whisper_transcribes whisper_hinglish_transcribes parakeet_transcribes --nocapture
```

- Change `parakeet_transcribes` to run the GGUF entry. Keep one ignored test for the legacy entries.
- A model that is not on the Mac is downloaded into a folder of its own, with the revision and SHA-256 of the catalog, and `MYNA_MODELS` points there. Never write into `~/Library/Application Support/Myna/models`.
- Run with the Bash tool's time limit, or in the background with a deadline.
- Paste the last lines of the output under `### Gate` in `build.md`, one line per model. A model that could not be downloaded is named there as not run.

## Gate

The rows of `.claude/factory/config.md`, *Gate*, through `pnpm gate`. The first build compiles transcribe.cpp with cmake, pinned in `mise.local.toml`. If the app build passes its 15 min deadline on a clean `target/`, record the time in `build.md` and run it again.
