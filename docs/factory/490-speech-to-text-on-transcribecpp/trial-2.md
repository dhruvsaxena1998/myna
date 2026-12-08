## Tier

High. Target `9352b70..HEAD` on `factory/490-speech-to-text-on-transcribecpp`.

| Row | Tier | Matched by |
|---|---|---|
| Names a build looks up | high | `models/local.json`: new entry `parakeet-tdt-v3-gguf`, a new folder in the models folder; `src-tauri/src/download.rs` changes what is downloaded and removed there |
| Concurrency | high | `src-tauri/src/session.rs`: `Session::load` now wraps every model in `runtime::with_cut`, which calls `vad::speech` (takes the `VAD` lock) while the transcriber slot `Mutex<Loaded>` is held; this is the dictation and meeting session lifecycle |
| Background work | medium | `download.rs`, `runtime.rs`: model loading and downloads |

Points the coordinator was asked to examine: the 140 ms join of speech ranges that the builder added in `vad.rs` on its own, and the meeting test that asserts a miss at -26 dB (does it depend on the machine?).

## Testimony

### Author witness

The builder's oath in `build.md`, Round 2 (tests and docs only) and Round 1 (the whole change). Not repeated here; read `build.md`, `### Oath` of each round.

### Fresh witness

Answered from the code, the issue, `spec.md` and `questions.md`; it did not read `build.md` or `design.md`, and ran nothing.

1. **Architecture.** `runtime::transcriber()` sends the engines `whisper` and the new `parakeet-gguf` (mapped from the id `parakeet-tdt-v3-gguf`) to `transcribe_cpp::Model::load_with(..).session()` through `metal_or_cpu()`, which tries Metal, then the CPU, with one `eprintln!` on the fallback. The model is wrapped in `Ggml { session, whisper, language, prompt }`, replacing `whisper_rs` `WhisperContext`/`WhisperState`. `Ggml::transcribe` calls `session.run(audio, RunOptions{language, prompt})`, converts ms to s and clamps times to the audio length; `bias` sets the prompt for Whisper only; an empty language is now `None`, not `"auto"`. The cut: `reads_short_windows(m)` is true only for `whisper` and `voz`; `with_cut(m, t, check)` wraps every other model in `Cut`. `Cut::transcribe` sends audio of 30 s or less through; longer audio goes through the speech check (an error logs one line and uses `[]`), then `pieces(len, &speech)`, then one call per piece with one retry, times shifted by the piece's start. `pieces()` cuts in the middle of the longest pause 15 to 30 s ahead, else 5 to 30 s ahead, else at 30 s, and clamps the cut to `len - 1 s`. `Session::load` is the one place that wraps (`runtime::with_cut(&m, world.transcriber(..)?, world.speech_check())`); `World` gains `speech_check()`, and `Mac::speech_check` resolves the VAD model path from the resource dir once, at load. `Session::load` is reached by dictation (the `transcriber` slot) and by `meeting::Stt for Session::transcribe` (the shared slot or `meeting_transcriber`); meeting chunks are 4 min, so they are cut. The Endpoint path does not go through `Session::load`. `vad.rs`: the static `VAD: Mutex<Option<(PathBuf, VadSession)>>` holds a transcribe.cpp `VadSession` on `Backend::Cpu`; times come in samples, not centiseconds; ranges less than `JOIN_GAP` (140 ms) apart are joined by hand. Catalog: new `parakeet-tdt-v3-gguf`, `default: true`, no `runtime`; the two ONNX entries get " (ONNX)" and lose `default`; `models::list` drops `legacy()` entries (`runtime && engine.is_empty()`) unless on disk; a new step `usable(id == "parakeet-tdt-v3" && installed)` sits before Apple Speech. State: `active_model`, `models/<id>/`, the session slots, the static `VAD`. `Cargo.toml`: `whisper-rs 0.16` out, `transcribe-cpp =0.5.2` with `metal` in, no `shared`.
2. **Why this approach.** whisper-rs and transcribe.cpp can't share one binary (#486). Cut only models that read the whole clip (Q23: Voz lost text when cut). Cut at pauses (research). ONNX entries hidden but usable, migration is #491. One wrap at `Session::load` for dictation and meetings (AC34). Endpoint not cut (Q7). Other alternatives, such as one shared VAD per call or the cut inside `Ggml`: don't know.
3. **Assumptions.** (a) Metal fails at load: `metal_or_cpu` covers only `load_with(..).session()`; a Metal failure inside `session.run` gets no CPU retry, and the cut's retry runs the same backend. (b) `language: None` auto-detects as `"auto"` did: rests on a code comment only. (c) transcribe.cpp loads every `.bin` whisper.cpp loaded: odd custom files may fail; AC26 covers what the user sees. (d) `JOIN_GAP` = 140 ms reproduces whisper.cpp's merge: checked on one synthetic 84 s clip (six copies of one fixture). Real meetings could give different ranges, and job 463 sends only speech ranges to an Endpoint (privacy and data). (e) The resource dir and VAD model exist in the bundled app; if not, every long clip is cut every 30 s, logged once per call. (f) `legacy()` = `runtime && engine.is_empty()` also matches any future catalog stt entry with `runtime: true`. (g) Times clamped with `.min(len)`: a segment starting at or after `len` becomes zero-length.
4. **Races and failure.** `Cut::transcribe` holds the session slot and takes the global `VAD`; `meeting_session.rs:585` takes `VAD` too. `vad::speech` is a leaf, so no deadlock, but long dictations, meeting chunks on another slot and the meeting speech filter now serialize on `VAD`, and each meeting chunk over 30 s runs the VAD a second time. A piece that fails twice drops the pieces already done: no text for the whole dictation. Nothing is persisted by the cut. Older Myna: an unknown id in `active_model` (AC38 checked by reading the old code, not run); the GGUF folder is ignored; an old build where only GGUF was downloaded sees ONNX Parakeet not installed and falls back to Apple Speech or asks for a download. No migration, no new `Model` field (AC40). ONNX Runtime removal stays keyed on `runtime`.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml`, including `the_app_links_one_copy_of_ggml`, the `metal_or_cpu` tests (AC7 to AC9), `only_whisper_and_voz_read_short_windows`, `the_pieces_cover_every_sample_once_in_order_for_any_audio_and_ranges` (200 seeded cases), `a_cut_falls_in_the_longest_pause_15_to_30_s_ahead_else_5_to_30_else_at_30`, the cut fault-matrix tests (AC32, 33, 35, 50), `the_ranges_are_the_ones_the_whisper_rs_build_gave`, `a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough`, `long_audio_reaches_apple_speech_in_pieces_and_whisper_whole` (`[30s, 30s, 15s]`, and `[75s]` for Whisper), the `models::tests` catalog and fallback tests, `download::tests` AC22 to AC24 and AC39. Slow: `cargo test ... -- --ignored parakeet_transcribes whisper_transcribes whisper_hinglish_transcribes onnx_parakeet_transcribes --nocapture`, expecting WER under 0.2 and `LongForm` per Whisper model. In the app: Settings › Speech models shows "Parakeet TDT v3" Recommended at 739.5 MB, its download fetches no ONNX Runtime, and a dictation over 30 s gives the full text. It ran none of these.
6. **Blast radius.** `Session::load`: every dictation and meeting chunk, "Transcribe again" included; every non-Whisper, non-Voz local model is cut, Apple Speech included. `vad::speech`: new backend and merge, used by `meeting_session.rs` `Mac::speech`, which job 463 uses to decide which audio goes to an Endpoint, and by the meeting silence and piece logic. `models::list`: Settings, onboarding (GGUF is now the recommended default), the model in use for both tasks; display names and error strings with `m.name` change. Downloads: only Sortformer and ONNX models fetch ONNX Runtime. Whether `src/lib/models.ts` hardcodes `parakeet-tdt-v3`: don't know.
7. **Not tested.** Real Metal-to-CPU fallback; a Metal failure at run time; Whisper auto-detect with `language: None`; real long-clip quality through the cut on GGUF in the app (the slow test calls `transcriber()`, not `with_cut`); `Mac::speech_check`'s resource path in a bundled release; VAD parity beyond one synthetic clip, and whether the recorded ranges were really captured before the swap; VAD latency, memory and contention on long inputs; custom `.bin` files whisper.cpp loaded and transcribe.cpp rejects (only a garbage file is tested); the Settings window receiving `failed` (AC26); old-build fallback (AC38, reading only); slow tests are skipped by the gate.

## Leads

| Oath question | Result | Lead |
|---|---|---|
| 1 Architecture | agree | Both describe one wrap at `Session::load`, the slot lock held across `vad::speech`, and the engine dispatch. |
| 2 Why | agree | |
| 3 Assumptions | lead L1 | Author: Metal "fails cleanly with an `Err`" at load. Witness: a Metal failure inside `session.run` gets no CPU fallback, and the cut's retry hits the same backend (AC7 promise "the dictation still gives its text"). |
| 3 Assumptions | lead L2 | Witness: `language: None` auto-detect rests on a comment; author changed AC5's wording for it. Untested. |
| 3 Assumptions | lead L3 | The 140 ms `JOIN_GAP` the builder added on its own (not in the spec) is checked on one synthetic clip, and `vad::speech` decides which audio job 463 sends to a cloud Endpoint. A change in ranges changes what leaves the Mac. |
| 3 Assumptions | lead L4 | Author: the -26 dB miss holds on any Mac because the check runs on the CPU. Seen on one machine only; a test that asserts a miss at a float edge may fail on other CPUs. |
| 3 Assumptions | lead L5 | `legacy()` = `runtime && engine.is_empty()` also hides any future catalog entry with `runtime: true`. |
| 3 Assumptions | lead L6 | `.min(len)` clamp can give zero-length segments. |
| 4 Races | lead L7 | Author: "no lock order to break". Witness agrees on no deadlock, but names contention on the global `VAD` (dictation, meeting chunk on another slot, the meeting speech filter) and a second VAD pass per meeting chunk. |
| 4 Races | lead L8 | Old-build behaviour (AC38) is by reading only, on both sides. An old build where only the GGUF file was downloaded falls back to Apple Speech or asks for a download. |
| 5 Proof | agree | |
| 6 Blast radius | lead L9 | Whether `src/lib/*` or the frontend hardcodes `parakeet-tdt-v3` (the default moved). |
| 7 Not tested (author) | lead L10 | Real Metal failure; Unified on ONNX not run; Apple Speech slow test; the `failed` event; the real app; long real dictations through the cut on GGUF. |
| 7 Not tested (witness) | lead L11 | No slow test runs a real model through `with_cut`; Whisper prompt wording differs from `set_initial_prompt` (author Q3) and is unmeasured; the bundled resource path of the VAD model. |

## Charges

### Phase zero: Verify

52/52 proved, none failing (`verify.md`, Round 2). Evidence filed three charges on weak proofs and one deviation:

### C1: AC26's `failed` event to the Settings window is proved by reading, not by a test
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/session.rs:526-534 (`Mac::transcriber`); test src-tauri/src/models.rs `a_custom_whisper_model_that_no_longer_loads_keeps_its_file_and_entry_and_another_can_be_picked`
- evidence: the spec tags AC26 `[test]`. The test checks the load error, that the file and saved entry stay, and that another model can be picked. It went red when the load error named the id instead of the name. No test checks `model_event(&self.0, id, "failed", json!({ "error": e }))`. That code is unchanged by this diff, and build.md says "AC26 reading: the `failed` event comes from `Mac::transcriber`".
- experiment: none

### C2: AC24's "removing the GGUF entry or a Whisper model never removes ONNX Runtime" leg can't go red
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/download.rs `onnx_runtime_stays_while_any_model_on_disk_or_downloading_needs_it`
- evidence: Sortformer is installed in every state of the test before GGUF and Whisper are removed, so ONNX Runtime always counts as needed. Mutation R4 set the GGUF entry to `"runtime": true` and the AC24 test stayed green; only the AC22 and AC12 tests went red. The guarantee holds today through AC12's `!m.runtime` assert. The custom-ONNX-on-disk leg does bite (R3: "a custom ONNX model on disk, left: false").
- experiment: none

### C3: AC5 passes no language to transcribe.cpp where the spec says `auto`
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/runtime.rs, `transcriber` (`let language = (!m.language.is_empty()).then(|| m.language.clone());`)
- evidence: transcribe.cpp rejects `"auto"`: `transcribe-cpp-sys-0.5.2/src/arch/whisper/model.cpp:1442-1466` returns `TRANSCRIBE_ERR_INVALID_ARG` for a code not in the model's table, and detects the language when none is given. So `None` does what `"auto"` did on whisper.cpp. The behaviour is right and the spec's wording is out of date. Evidence asks for it to be ruled a deviation, not a defect.
- experiment: none

Evidence's other notes: 624 passed, 0 failed, 12 ignored after every mutation was restored; the #499 flake failed once in an untouched file and passed 3 of 3 alone; clippy has no warning in a changed line; slow tests pass (GGUF WER 0.000, Whisper 0.000 to 0.040 with `LongForm`, ONNX v3 0.000; Unified not on disk). AC10: turning off the join gives 24 ranges, red; moving the speech threshold 0.4 to 0.3 stays within 672 samples on that clip (the quiet-word test goes red). The expected ranges were not re-recorded from `f4be48d`; all are multiples of 160, which fits whisper-rs centiseconds.
