# Why Hex transcribes fast: engine and latency path

Sources: Hex at `/tmp/hex-research/hex` (Rust, current) and `/tmp/hex-research/Hex-legacy` (Swift, archived). Paths below are relative to the Hex repo unless they start with `myna/`. Anything not read directly in code or docs is marked **(inferred)**.

## TL;DR

Hex's release-to-text speed comes from four things stacked together:

1. **GPU inference through ggml (transcribe.cpp) on Metal, Q8_0 GGUF.** They measured it against the same ONNX int8 Parakeet path Myna uses and found it about 40% faster per clip, with 40% less memory.
2. **Streaming while the key is held.** Audio feeds a live Parakeet stream during speech, so on release only the last 1–2 s still needs decoding (`/finish` about 44–53 ms for a 13 s clip).
3. **The model is always loaded and warm.** It loads at launch, gets prewarmed on silence (including the stream graph), stays resident by default, and is re-prewarmed if it has been idle more than 60 s.
4. **One dedicated inference thread at `QOS_CLASS_USER_INTERACTIVE`**, with GPU sessions pinned to 1 CPU thread so ggml worker threads don't stall the decoder.

Myna today runs the ONNX int8 encoder on CPU only, does no streaming (the whole clip is transcribed after release), loads the model lazily on the first key press, and unloads it after 5 minutes by default.

---

## How Hex does it

### Runtime and backends

- **The production runtime is `transcribe-cpp =0.4.1`**, a ggml-based C++ library with Rust bindings (`Cargo.toml:73`). It is patched to a fork rev for Parakeet vocabulary rescoring and a "Metal residency heartbeat that sleeps once its keep-alive runs out" (`Cargo.toml:38-46`).
- **Backends:**
  - macOS: Metal. The dictation `Parakeet` loader forces `Backend::Metal` and errors if the device isn't Metal (`src/parakeet.rs:1163-1178`).
  - Linux and Windows x86_64: Vulkan (`Cargo.toml:106`, `Cargo.toml:166-167`). Vulkan builds compile only the shaders for the tensor types their models use (`Cargo.toml:38-39`).
  - The generic loader picks `Backend::Auto` (every GPU) or the CPU. It falls back to the CPU on GPU failure and remembers per-GPU crashes and OOMs (`src/transcription/local_transcriber.rs:85-121`, `:258-320`). If a slow integrated GPU's warm run takes over 300 ms, the CPU may be chosen instead (`local_transcriber.rs:46`, `:295`).
- **ONNX is benchmark-only.** `transcribe-rs` (cjpais, `onnx` feature) sits behind the optional `onnx-benchmark` feature (`Cargo.toml:31`, `:74`; `src/transcription/benchmark.rs:15-34`, labelled `"transcribe-rs-onnx-int8"`). `docs/research/transcription-benchmark.md:153-156` says: "The production runtime has moved to `transcribe.cpp`; ONNX remains available only through the benchmark feature."
- **No CoreML or ANE in the current app.** The legacy Swift Hex used FluidAudio (CoreML Parakeet) and WhisperKit (`Hex-legacy/Hex.xcodeproj/project.pbxproj:19`, `:28`). The Rust rewrite dropped both for ggml.
- **Apple Speech** is also a selectable model (`src/transcription/models.rs:617`). It has no weights to warm (`src/transcription.rs:89-96`).

### Models and quantization

- **Default model:** `TranscriptionModelId::ParakeetUnifiedEnglish` (`src/transcription/models.rs:34-36`). The catalog lists it as "~163x" realtime, WER 1.60, `streams: true` (`models.rs:400-410`).
  - Artifact: `parakeet-unified-en-0.6b-Q8_0.gguf`, 731 MB, from `handy-computer/parakeet-unified-en-0.6b-gguf` (`src/transcription/artifacts.rs:26-33`).
- **Other Parakeets do not stream:** Parakeet v2 is "~55x" and v3 is "~33x", both `streams: false` (`models.rs:412-433`). Note that v3 is Myna's model.
- **All catalog GGUFs are Q8_0.** A test enforces it, because the Vulkan shader subset is built only for f32, f16 and q8_0 (`models.rs:1638-1647`). The one exception is NB-Whisper as q5_0.
- **Silero VAD v6.2 (F32 GGUF)** downloads with every model and is used to skip no-speech audio and chunks (`models.rs:384-396`; `src/transcription/gguf_session.rs:381-390`).

### Load and warm-up strategy

- **Loaded at launch, before any dictation.** `Parakeet::start` creates the `TranscriptionEngine` thread and immediately sends it a `run` job that calls `WarmTranscriber::load()` (`src/parakeet.rs:276-290`).
- **Prewarmed twice during load:**
  1. `load_on` runs `warm_on_silence` (24,000 samples, 1.5 s, of zeros; `local_transcriber.rs:40`, `:400-405`).
  2. `probe_stream` then feeds **8 s of silence** through a live stream and finalizes it, so the GPU compiles every stream-window kernel at launch. The comment explains why: "With a 1 s probe, a new build's first dictation compiled them in its finish step and took 3-4 s on an RTX 5070 Ti" (`gguf_session.rs:17-21`, `:211-276`).
  3. A second silence run times the device (`local_transcriber.rs:409-413`).
- **Kept resident by default.** Idle unload is an opt-in Labs switch, off by default, 15 minutes when on (`src/labs.rs:1062-1066`, test `:1478-1487`). The engine only unloads when nothing is recording (`src/transcription/engine.rs:1040-1080`). Reload happens lazily on the next command while queued audio waits (`engine.rs:1082-1103`).
- **Re-prewarm after 60 s idle.** ggml keeps Metal weights resident only about 3 minutes after a run, after which macOS may compress or swap them. `prewarm()` therefore runs a silent inference unless the session ran within `RECENT_RUN = 60 s` (`src/parakeet.rs:1245-1262`; `gguf_session.rs:126`, `:197-200`). It also runs on model activate and reload (`engine.rs:845-850`).
- **Model memory is mmapped.** 697 of 731 MiB is clean `mmap` wrapped in an `MTLBuffer` (`bytesNoCopy`), so the resident dirty footprint is about 250 MiB (`docs/plans/engine-service.md`, "Measured Spike" table).
- **Measured reload costs** (M5 Max, from `docs/plans/engine-service.md`):

  | Scenario | Time |
  |---|---|
  | Warm in-process reload | 19–25 ms load + 33–39 ms prewarm (+247 ms stream probe) |
  | Cold process start | 387–585 ms |
  | First launch after a new build (Metal shader compile) | 3.7–4.5 s |
  | Same, on M2 Max (`transcription-benchmark.md:101`) | 9.9 s |

### Streaming while the user speaks (the big one)

- **Design statement** (`engine.rs:1-8`): "A capture that the model can stream is fed while the shortcut is held, so release only decodes the last second or two of audio. Every finish carries the complete clip: a stream that failed, stalled, or produced no text is replaced by an offline transcription of that clip."
- **When the stream starts.** It opens once the hold counts as intentional (`MINIMUM_HOLD_DURATION = 300 ms`, `src/dictation.rs:53`). It is fed from the first sample, with a 450 ms mic pre-roll included (`dictation.rs:40`, `:1151-1162`; `src/dictation/audio.rs:857-864`). Streaming happens whether or not on-screen live text is on; live text only controls publishing partials (`engine.rs:85-91`, `:604-608`).
- **Stream parameters.** It uses transcribe.cpp's Parakeet buffered stream with its largest context: 5.6 s left, 1.04 s chunk, 1.04 s right lookahead (`gguf_session.rs:204-210`). The library stitches chunks, publishing a `committed` (stable) and `tentative` text (`src/transcription/engine/streaming.rs:18-40`).
- **GPU only.** Streaming runs only on a GPU, because "a CPU stream re-encodes each overlapping window and would cost several times the offline compute" (`gguf_session.rs:202-203`, `:229-231`). So streaming is not a free win on CPU.
- **Pause handling** with `PauseCap` (`streaming.rs:99+`):
  - Long pauses are trimmed to their first 2.5 s and last 0.3 s, because Parakeet's buffered stream drops the first word after a pause longer than its 5.6 s left context.
  - `PauseCap` checks that the finalized text reaches the end of the heard speech. If not, it fails over to the whole clip (#1101, #841).
- **Finish.** On release, with a 200 ms tail (`dictation.rs:56`), the engine feeds the unseen remainder and finalizes.
  - Deadline: `STREAM_FINISH_DEADLINE = 1.5 s` (`engine.rs:39`). Past it, or on any failure or empty text, the full clip is transcribed offline (`engine.rs:1196-1225`).
  - Measured `/finish` on a 13 s clip: **44 ms over HTTP and 53 ms in-process**, against 106 ms for an offline run of the whole 13 s clip (`engine-service.md`, table rows `/streams` and `POST /transcriptions`).

### Threading and process model

- **One process, one engine thread.** `TranscriptionEngine` owns the model on one named thread, `transcription-engine` (`engine.rs:530-560`). Commands (Begin, Feed, Finish, Foreground, Background, Run, Reload) are handled in order on that thread (`engine.rs:956-1035`). Dictation preempts background work, such as meeting chunks and other apps' `/streams` (`engine.rs:100-125`; `src/transcription/stream.rs:1-13`).
- **A separate engine process is only a plan.** `docs/plans/engine-service.md` is marked "Measured spike … plan ready". Its main finding is a trap to avoid: a background-policy process is clamped to E-cores and runs 1.7–2.1× slower when quiet, and up to 15.7× slower under load. Today the engine runs in-process (`docs/plans/single-process.md`: one long-lived process per user).
- **Inference thread QoS.** `prioritize_inference_thread()` calls `pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE)` (`src/parakeet.rs:280`, `:848-860`). Background chunks drop to `QOS_CLASS_UTILITY` and restore afterwards (`parakeet.rs:910-935`).
- **GPU sessions use `n_threads: 1`.** Only the per-token decoder runs on the CPU, and extra ggml spin-waiting workers stalled it under load (`gguf_session.rs:82-95`, test `:613-616`). CPU sessions keep the library default.
- **Fresh session per run.** The native session is recreated around every run and stream, so scheduler scratch does not outlive the inference that sized it (`gguf_session.rs:1-4`, `:278-300`). The cost is small because the model stays loaded.
- **Pipeline after inference.** Inference, then processor (2 workers), then output/paste, each on bounded channels (`parakeet.rs:258-275`). Paste-side work therefore never blocks the engine.
- **No batching.** Long clips are chunked to the model's max window. Chunks the VAD hears no speech in are skipped (`gguf_session.rs:343-390`).

### Measured numbers

- **ONNX vs ggml** (`docs/research/transcription-benchmark.md:90-120`). M2 Max, 10 clips, 127 s of audio, the same Parakeet v2:

  | Metric | ONNX int8 (transcribe-rs) | transcribe.cpp Metal Q8 |
  |---|---|---|
  | Model load (cached) | 620 ms | 269–277 ms |
  | First clip | 296 ms | 142–150 ms |
  | Median clip | 368 ms | 216–234 ms |
  | p95 clip | 509 ms | 303–356 ms |
  | Peak RSS | 1.73 GB | 1.05 GB |
  | Provisional WER | 8.07% | 9.82% (corpus refs came from ONNX output, so biased toward ONNX) |

- **Engine spike** (`docs/plans/engine-service.md`). M5 Max, Parakeet Unified Q8:
  - Offline transcription: 2.64 s clip in 46 ms, 13.08 s clip in 106 ms.
  - Streaming: `/finish` 44 ms. Loopback IPC adds under 0.5 ms.
- **Harness check** (`transcription-benchmark.md:135-141`): ONNX on an 8.38 s clip, M2 Max, ran at 275 ms median, which is 30× realtime.

---

## How Myna does it

- **Runtimes** (`myna/src-tauri/Cargo.toml:28-29`):
  - `parakeet-rs 0.4.4` with features `cpu` and `load-dynamic`, on a downloaded `libonnxruntime.dylib` 1.28.3 (`myna/models/local.json:4-16`).
  - `whisper-rs 0.16` with `metal`.
  - Apple Speech.
- **Default model:** `parakeet-tdt-v3` ONNX int8: `encoder-model.int8.onnx` (652 MB) plus `decoder_joint-model.int8.onnx` (`myna/models/local.json:25-39`). This is the multilingual v3, which Hex's own catalog rates as its slowest Parakeet ("~33x") and non-streaming.
- **Execution:**
  - ONNX runs on the CPU only (`myna/src-tauri/src/runtime.rs:78-95`, with the comment "shortcut: CPU only, try the Core ML execution provider…").
  - The `ExecutionConfig` is built with parakeet-rs defaults: `intra_threads: 4`, `inter_threads: 1` (`~/.cargo/registry/.../parakeet-rs-0.4.4/src/execution.rs:156-160`).
  - parakeet-rs's own note says CoreML EP is *slower* than CPU for Parakeet because of dynamic shapes (`execution.rs:20-22`), so switching to CoreML would not help.
- **Inference call:**
  - Parakeet: `transcribe_samples(audio.to_vec(), RATE, 1, Some(TimestampMode::Sentences))` on the whole clip after release (`runtime.rs:97-104`).
  - Whisper: `WhisperContextParameters::default()`, greedy, `language = "auto"`, default thread count (`runtime.rs:46-50`, `:106-127`).
- **Load:**
  - Lazy. The first load starts on a spawned thread when the key goes down (`myna/src-tauri/src/session.rs:189-193`). On release the stop path waits on the same mutex (`session.rs:236-241`).
  - Nothing loads at app launch (inferred: no load call found in `lib.rs`).
  - There is no warm-up run, so the first inference after a load pays ORT graph and allocator setup **(inferred: typical ORT first-run cost, not measured in Myna)**.
- **Unload:** after 300 s by default (`myna/src-tauri/src/models.rs:185-193`; `session.rs:117-132`). Users who dictate every few minutes reload the 650 MB model often. ORT holds the weights in its own heap rather than mmapped GPU buffers **(inferred)**, so a reload is a real disk-plus-allocate cost.
- **Mic:**
  - The mic opens on key press: a new cpal stream per recording (`myna/src-tauri/src/dictation.rs:20-55`).
  - There is no pre-roll and no warm mic. The first few hundred ms of device start can clip the first word, and it adds to start latency **(inferred)**.
  - Resampling is a box filter after release (`dictation.rs:77-80`), cheap but serial.
- **Threading:** a fresh `std::thread::spawn` per stop. There is no QoS hint, so the thread gets default QoS (inferred from code; no `pthread_set_qos_class` call found). No streaming and no partials: release-to-text equals the full-clip inference time.
- **Tracing:** Myna already records `load_ms`, the per-step `ms` and `paste_ms` (`session.rs:240`, `:247`, `:263`), so before/after comparisons are cheap.

---

## Ranked opportunities for Myna

### 1. Load the speech model at launch and keep it resident by default

- **What:** Load the active STT model at launch, on a background thread, after onboarding completes. Make "never unload" (or a long timeout) the default, and keep the setting.
- **Why it helps:** It removes `load_ms` from the first dictation after launch and after every 5-minute idle period. Hex does exactly this; its idle unload is an opt-in Lab.
- **Effort:** S. `Session::load` already exists; call it at startup and change `UNLOAD_DEFAULT`.
- **Risk:** Low. Costs about 1 GB+ RSS for ONNX v3 while idle. Must not jitter the UI on launch.

### 2. Warm the model on silence after every load, and re-prewarm on key-down when idle

- **What:** After `runtime::transcriber()` returns, run one `transcribe` on about 1.5 s of zeros. On key press, if the last run was more than about 60 s ago, run another silent pass on the model thread while the user talks.
- **Why it helps:** The first-run cost moves out of the release path. Hex does this at `local_transcriber.rs:400-413` and `parakeet.rs:1245-1262`.
- **Effort:** S.
- **Risk:** Low. The prewarm must finish or yield before the real clip; it already serializes on the transcriber mutex.

### 3. Switch Parakeet from ONNX-CPU to ggml/Metal

- **What:** Use transcribe.cpp (`transcribe-cpp` crate) with Q8_0 GGUF.
- **Why it helps:** Hex measured about 40% lower median and p95 per-clip latency, 2× faster model load, and 40% less memory versus the ONNX int8 path that Myna's stack resembles. It also unlocks GPU streaming (#4) and mmapped weights.
- **Effort:** M–L. It needs a new dependency, a model catalog change (GGUF artifacts from `handy-computer/*-gguf`), a download migration that only adds (per AGENTS.md compatibility), and handling of the first-launch Metal shader compile (3.7–9.9 s once per build). That compile must happen at install or launch time, never on the first dictation.
- **Risk:** Medium.
  - Hex's provisional WER was slightly worse on Metal Q8, though the corpus was biased toward ONNX.
  - The Metal shader compile happens once per app build, so every update pays it.
  - The crate is young (pinned `=0.4.1`, patched fork).
  - Keep the design model-agnostic, per project memory.

### 4. Stream while the key is held

- **What:** Feed audio to a streaming model during the hold and only finalize the tail on release, with a whole-clip offline fallback.
- **Why it helps:** This is the main reason Hex's release-to-text stays near 50 ms regardless of clip length.
- **Effort:** L. It needs a stream-capable model (Parakeet Unified English, Nemotron streaming) and a GPU backend. Hex refuses to stream on CPU because overlapping windows cost several times the offline compute. It also needs pause capping, a text-reaches-speech-end check, and a deadline-based fallback.
- **Risk:** Medium-high. There are subtle failure modes (dropped first word after long pauses, dropped trailing phrases); Hex has a dozen tests for them in `engine.rs:1302+`.
- **A cheaper variant (M, CPU-friendly):** chunk at VAD pauses during the hold and transcribe completed chunks offline in the background, so release only decodes the last segment. Hex does this for `/streams` windows on non-streaming models (`stream.rs:1-13`) **(inferred applicability to Myna dictation)**.

### 5. Consider Parakeet v2 or Unified English as the English default

- **What:** Offer an English-only default when the user's language is English.
- **Why it helps:** Hex's catalog rates v3 at ~33x realtime, v2 at ~55x and Unified at ~163x, with lower WER for the English models (`models.rs:400-433`). These numbers are from their GGUF builds; ONNX ratios may differ **(inferred)**.
- **Effort:** S–M. It is a catalog entry plus language-based default selection. Unified English needs ggml or newer parakeet-rs support; parakeet-rs 0.4.4 has a `parakeet_unified.rs` module, not checked.
- **Risk:** Low–medium. Multilingual users must keep v3.

### 6. Dedicated model thread at user-interactive QoS

- **What:** Own the transcriber on one long-lived thread instead of `thread::spawn` per stop, and set `pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0)` on it.
- **Why it helps:** It keeps inference on P-cores under load. Hex's spike showed E-core clamping costs 1.7–15.7×; that was for process-level background policy, but thread QoS is the same lever **(inferred magnitude for Myna)**.
- **Effort:** S for QoS alone (one FFI call at the top of the stop thread and the load thread); M for a dedicated thread.
- **Risk:** Low.

### 7. Tune ORT and whisper threads while on ONNX

- **What:**
  - Set `with_intra_threads` to the P-core count (parakeet-rs defaults to 4).
  - Enable ORT graph optimization level all, if parakeet-rs exposes it (not checked).
  - For Whisper, set the language from the user's setting instead of `"auto"`, and set `n_threads`.
  - Consider `flash_attn` in `WhisperContextParameters` (default unknown in 0.16; not checked).
- **Why it helps:** It is cheap headroom until #3 lands.
- **Effort:** S.
- **Risk:** Low. Measure with the existing trace `ms`.

### 8. Warm mic with pre-roll

- **What:** Keep the input stream open, or open it faster, and keep a 450 ms ring buffer, as Hex does (`dictation.rs:40`; legacy `RecordingClient.swift` warm capture).
- **Why it helps:** It cuts the clipped first word and start latency. It does not change release-to-text.
- **Effort:** M.
- **Risk:** Medium for privacy and UX. The macOS mic indicator stays on, which is a product decision. Hex suspends warm capture on lock and sleep.

---

## Not checked

- I did not run any Hex or Myna benchmarks. Every number above comes from Hex's docs.
- I did not check whether parakeet-rs 0.4.4's `ParakeetUnified` or `ParakeetEOU` types support streaming on ORT-CPU at acceptable cost.
- I did not read transcribe.cpp's chunk-stitching internals; Hex delegates them to the library.
