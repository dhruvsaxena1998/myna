# What transcribe-cpp needs to run inside Myna

Answers issue #484 for map #262.

Sources:

- transcribe.cpp upstream at `handy-computer/transcribe.cpp`, cloned at tag `v0.5.2` and `main` (6 Dec 2026). Paths with no prefix are in this repo.
- Hex's fork at `anomalyco/transcribe.cpp`, rev `762cd9f9`. Paths start with `fork:`.
- Hex at `anomalyco/hex`, `main`. Paths start with `hex:`.
- whisper-rs-sys 0.15.0, the version Myna's `Cargo.lock` resolves for `whisper-rs 0.16`, from the local cargo registry. Paths start with `whisper-rs-sys:`.
- crates.io API and GitHub releases, as linked.

I did not build or run transcribe.cpp. Anything not read in code, docs or metadata is marked **(inferred)**.

## TL;DR

- **It can ship, but not beside `whisper-rs`.** Both crates link their own static ggml under the same symbol names. The versions differ: ggml 0.9.5 in whisper-rs-sys and ggml 1.1.0 in transcribe.cpp. The link fails with duplicate symbols, or two ggml copies mix at run time. transcribe.cpp runs Whisper, and it loads Myna's own `ggml-silero-v5.1.2.bin` VAD file. So the clean path removes `whisper-rs`.
- **Licence is MIT**, for the crate, ggml, miniz and Silero VAD. The latest version is 0.5.2 (29 Nov 2026). It had 29 releases in 6 months and 2 breaking-change migration guides.
- **Build needs** a C++ toolchain and cmake 3.16 or later. No libclang, no Xcode app for the default build. Upstream's own macOS Metal build is about 9.4 MB of dylibs.
- **Metal shader compile.** The crate embeds the shader source and compiles it at run time, on the first model load. Each kernel's pipeline then compiles on its first use. macOS keeps the result across launches, but each new app build compiles again. Hex measured 3.7 to 9.9 s. A prebuilt `default.metallib` is possible, but it needs a build flag, the Metal toolchain at build time, and a file in the app bundle.
- **Streaming** is `Session::stream`, then `feed`, then `finalize`, with `committed` and `tentative` text. Only Parakeet Unified English and Nemotron Labs Unified stream in the Parakeet family. Hex adds a lot around it: GPU-only gating, a silence prewarm, pause trimming, coverage checks and an offline fallback with a 1.5 s deadline.
- **Models.** Parakeet TDT v2 and v3, Unified English and 11 more Parakeet variants run, all offline except Unified. Whisper, Canary, Nemotron streaming, Moonshine, Voxtral, Qwen3-ASR and others run as well. There is also a GGUF Sortformer diarizer.
- **Hex's fork** adds Parakeet vocabulary rescoring, a Metal idle fix, a Fluid Speech Pro block, a padding fix and a Vulkan shader subset. Myna needs only the Metal idle fix, and only if it keeps a model loaded while idle.

---

## Version, release pace, licence and Hex's fork

### Version and pace

- The latest version is **0.5.2**, published 29 Nov 2026 (crates.io API, `https://crates.io/api/v1/crates/transcribe-cpp`).
- **Releases:**
  - 29 versions from 0.0.0 on 9 Jun 2026 to 0.5.2. That is about one a week.
  - 0.4.1 was published 22 Oct, 0.4.2 on 12 Nov, 0.5.0 on 26 Nov, 0.5.1 on 27 Nov and 0.5.2 on 29 Nov.
  - The repo had commits on 6 Dec 2026, a week after 0.5.2.
- **Breaking changes happen on minor versions.**
  - `docs/migrating-to-0.2.md` and `docs/migrating-to-0.4.md` exist.
  - In 0.4, for example, Sortformer moved from the ASR API to a separate diarize role (`docs/migrating-to-0.4.md:9-14`).
  - The crate README still says "Status: in development" (`bindings/rust/transcribe-cpp/README.md:7`).
- **Minimum Rust.** 0.4.1 declares Rust 1.74. 0.5.x needs Rust 1.82 (`Cargo.toml:16-18`).
- **Crate layout:**
  - `transcribe-cpp` is the safe wrapper.
  - `transcribe-cpp-types` holds the plain data types. The wrapper pins it to an exact version (`bindings/rust/transcribe-cpp/Cargo.toml:47-54`).
  - `transcribe-cpp-sys` carries the whole C++ tree, ggml included. It is a 5.2 MB crate.

### Licence

- **The crate is MIT** (`LICENSE:1`, and `license = "MIT"` in both crate manifests).
- **Bundled third-party code:** ggml, miniz and Silero VAD, each listed with its licence in `THIRD-PARTY-LICENSES.md:29`, `:59`, `:97`. All three are MIT.
- Myna already ships the Silero licence as `resources/silero-vad-LICENSE.txt` (`src-tauri/tauri.conf.json:146`).
- **Model weights have their own licences.** For example, the Parakeet docs say CC-BY-4.0 for some variants (`docs/models/parakeet.md:36`). These are separate from the code licence.

### Why Hex pins `=0.4.1` on a fork

- **The pin and the patch:**
  - Hex depends on `transcribe-cpp = "=0.4.1"` (`hex:Cargo.toml:114`).
  - It patches both crates to `anomalyco/transcribe.cpp` rev `762cd9f9` (`hex:Cargo.toml:56-58`).
  - The comment says: "Drop this once a transcribe.cpp release carries them" (`hex:Cargo.toml:46-55`).
- The fork has 26 commits on top of `v0.4.1` (`git log v0.4.1..762cd9f9`). They fall into 5 groups.

| Patch | What it fixes | Fork commits | In upstream 0.5.2? | Does Myna need it? |
|---|---|---|---|---|
| Vulkan shader subset | Builds only the Vulkan shaders for f32, f16, q8_0 and q5_0, to cut build time and size | `caf6b22b` | No | No. Myna is macOS only. |
| Parakeet vocabulary rescoring | Boosts custom terms after the greedy decode, with "sounds like" and exact spellings | `3a2c1b30` to `762cd9f9` | Upstream has its own phrase boosting from 0.5.0 (`35d86179`, #221) | Only if Myna adds custom vocabulary for Parakeet. Then it can use upstream's `RunOptions::vocabulary`. |
| Metal residency heartbeat | ggml's heartbeat thread woke every 5 ms for as long as the device lived. That is 200 wake-ups a second while a model sits idle. The patch makes it sleep after the keep-alive ends. | `2778ae4b` | No. `ggml/src/ggml-metal/ggml-metal-device.m:989`, `:1004-1018` still loop every 5 ms. | Yes, if Myna keeps a model loaded while idle, as Hex does. It costs battery. **(inferred)** |
| Fluid Speech Pro pre-block | Runs the extra Conformer block of one third-party Parakeet model | `295c7e60` | No | No |
| NeMo padding frame | Drops a padding frame before the encoder (Parakeet, Canary) | `60bed89d` | Yes, from 0.4.2 (`869f03bc`, #252) | Comes with any version 0.4.2 or later |

- The heartbeat runs only on macOS 15 and later on Apple Silicon (`ggml-metal-device.m:19-25`, `:1003`). Myna's minimum macOS is 14.2 (`src-tauri/tauri.conf.json:155`), so users on macOS 14 do not have this thread.
- **Recommendation (inferred).** Start on upstream 0.5.2 with no fork. Carry the one-file heartbeat patch only if idle wake-ups show up in Myna's energy use.

## Build needs on macOS

- **cmake.**
  - The `-sys` crate builds the vendored C++ through the `cmake` crate (`bindings/rust/sys/build.rs:1-8`).
  - The top `CMakeLists.txt` needs cmake 3.16 or later (`CMakeLists.txt:1`). Myna's pinned cmake 4.4.5 (`mise.local.toml:2`) is enough.
- **Toolchain.**
  - A C++ toolchain and cmake are enough. "No prebuilt download and no environment variables on the happy path" (`bindings/rust/transcribe-cpp/README.md:20-25`).
  - The generated bindings are committed, so libclang is not needed (`bindings/rust/sys/README.md:17-20`).
- **Xcode.**
  - With the `metal` feature, `build.rs` forces `GGML_METAL_EMBED_LIBRARY=ON` (`bindings/rust/sys/build.rs:179-185`). The shader source goes into the binary as text, and the build needs no `xcrun metal` **(inferred from `ggml/src/ggml-metal/CMakeLists.txt:79-146`)**.
  - A prebuilt metallib does call `xcrun metal` (`ggml/src/ggml-metal/CMakeLists.txt:208-216`). That needs the Metal toolchain from Xcode **(inferred)**.
- **CPU floor.** macOS builds set `GGML_NATIVE=OFF`, so an M2 build does not crash on an M1 (`bindings/rust/sys/build.rs:188-192`).
- **Prebuilt option.**
  - Setting `TRANSCRIBE_DIR` to an installed prefix skips the C++ build (`bindings/rust/sys/build.rs:10-14`, `:95-114`).
  - Upstream publishes `transcribe-native-0.5.2-macos-arm64-metal.tar.gz` with each release.
- **Size.**
  - That release archive holds the shared build: `libtranscribe.dylib` 1.7 MB, `libggml-metal.dylib` 6.0 MB, `libggml-cpu.dylib` 0.9 MB, `libggml-base.dylib` 0.7 MB and `libggml.dylib` 0.1 MB. That is about 9.4 MB.
  - Myna's static link would add about this much to the binary, less the code the linker drops **(inferred)**.
  - Removing whisper-rs would take back its own ggml copy, so the net change is smaller **(inferred)**.
- **Build time:** not measured (see *Not checked*).

## Linking next to whisper-rs, and replacing it

### The two ggml copies clash

- **whisper-rs-sys links ggml statically under the plain names.**
  - It emits `static=whisper`, `static=ggml`, `static=ggml-base`, `static=ggml-cpu` and, on macOS, `static=ggml-blas` (`whisper-rs-sys:build.rs:311-319`).
  - Myna's release build of `libggml-base.a` exports 517 global `_ggml_*` functions, `_ggml_init` among them (`nm -g` on `src-tauri/target/release/build/whisper-rs-sys-*/out/lib/libggml-base.a`).
- **transcribe-cpp-sys also links its ggml statically by default.**
  - The `shared` feature is off by default (`Cargo.toml:72-75`), and ggml follows the same switch (`CMakeLists.txt:365-372`).
  - The link libraries come from the installed `ggml` and `ggml-base` archives (`cmake/transcribe-install.cmake:9-13`; `bindings/rust/sys/build.rs:426-450`).
- **Neither crate renames or hides ggml's symbols at static link time.**
  - transcribe.cpp sets hidden visibility (`CMakeLists.txt:65-68`), but that limits only what a shared library exports.
  - It does not stop two static archives from clashing in one binary **(inferred)**.
  - Cargo does not catch it: the `links` keys differ, `whisper` (`whisper-rs-sys:Cargo.toml:18`) and `transcribe` (`Cargo.toml:26`).
- **The two ggml versions differ.**
  - whisper-rs-sys vendors ggml 0.9.5 (`whisper-rs-sys:whisper.cpp/ggml/CMakeLists.txt:5-7`). transcribe.cpp vendors ggml 1.1.0 with 6 local patches (`ggml/CMakeLists.txt:6-8`, `ggml/UPSTREAM`).
  - `ggml.h` has 2,724 lines against 2,862, and 99 against 106 `GGML_OP_` lines. `diff -rq` on the two `src/` trees lists 1,094 differences.
  - The embedded Metal source symbols also differ: `_ggml_metallib_start` in 0.9.5 (`whisper-rs-sys:whisper.cpp/ggml/src/ggml-metal/CMakeLists.txt:52-54`) against `_ggml_metallib_<kind>_start` in 1.1.0 (`ggml/src/ggml-metal/CMakeLists.txt:130-136`).
- **What happens, then.**
  - The link fails with duplicate `ggml_*` symbols. Or, if the linker drops duplicates, one library's code calls the other's ggml, with a different struct layout and op list **(inferred)**.
  - Other projects hit this exact case:
    - whisper.cpp with llama.cpp in one Xcode project gave "533 duplicate symbols" (https://github.com/ggml-org/whisper.cpp/issues/1887).
    - `whisper-rs-sys` with `llama-cpp-sys-2` in one Rust library gave 20 or more duplicate `ggml_backend_*` symbols. Its authors chose to split the two into separate dynamic libraries (https://github.com/DevelopersCoffee/airo/issues/1546).
- **The `shared` feature could keep both (inferred, not tried).** It builds transcribe.cpp's ggml as separate dylibs, and macOS's two-level namespace binds `libtranscribe.dylib` to its own `libggml*.dylib`. Two problems remain:
  - Both crates name their link libraries `ggml` and `ggml-base`. One is static and one is dynamic, so which file `-lggml-base` finds depends on search-path order.
  - The app must ship and sign 5 more dylibs.

### transcribe.cpp can replace whisper-rs

- **Whisper runs.** All 12 OpenAI checkpoints and Breeze ASR are listed (`README.md`, family table; `docs/models/whisper.md`).
- **Myna's whisper.cpp `.bin` files load as they are.**
  - `src/arch/whisper/bin_load.cpp:1` is a "legacy whisper.cpp .bin adapter". `transcribe_model_load_file` picks it by the file's magic bytes (`src/arch/whisper/bin_load.h:1-9`).
  - This adapter is in 0.4.1 as well.
- **Myna's VAD file loads.**
  - `docs/vad.md:7-8` says `transcribe_model_load_file` "also accepts whisper.cpp's `ggml-silero-v5.1.2.bin` and `ggml-silero-v6.2.0.bin`". The 0.4.1 docs say the same.
  - That is the file Myna bundles (`src-tauri/src/vad.rs:9`; `src-tauri/tauri.conf.json:145`).
  - The Rust API is `VadSession::run(pcm, &VadOptions)`, with `stream_feed` and `stream_flush` for live audio (`bindings/rust/transcribe-cpp/src/vad.rs:123`, `:152`, `:168`).
  - Its segments match Silero's `get_speech_timestamps` "sample for sample" (`docs/vad.md:41-43`).
- **Whisper options.** Language, task (translate), prompt and Whisper's temperature, threshold and seed settings are in `RunOptions` and `WhisperRunOptions` (`bindings/rust/transcribe-cpp-types/src/session.rs:14-40`, `family.rs:24-35`). Myna uses only greedy decoding with `language = "auto"`, so these cover it **(inferred)**.
- **Hex has no `whisper-rs`.** It runs Whisper GGUF and whisper.cpp files through transcribe.cpp (`hex:.cargo/config.toml`, comment on NB-Whisper and KB-Whisper `.bin` files).

**Conclusion.** Replace `whisper-rs` with `transcribe-cpp`, for both Whisper and the VAD, in the same change that adds it. Moving `vad.rs` to `VadSession` keeps Myna's bundled file.

### parakeet-rs and Sortformer

- parakeet-rs runs on ONNX Runtime, loaded at run time from a separate dylib (`load-dynamic`, `src-tauri/Cargo.toml:29`). ONNX Runtime has no ggml, so it does not clash with either crate **(inferred)**.
- Keeping parakeet-rs for Sortformer (`src-tauri/src/runtime.rs:77-80`) costs nothing in linking.
- transcribe.cpp has its own Sortformer: `diar_streaming_sortformer_4spk-v2.1`, behind the diarize role (`README.md`, diarization table; `docs/diarize.md`).
  - It is a different checkpoint from Myna's `nemotron3_diar_v3.onnx` (`models/local.json:175-187`).
  - Swapping it in would be a separate model change, not a link change.

## Metal shader compile

- **When it happens.** Two stages:
  1. **Library compile.** With the embedded library, `ggml_metal_library_init` compiles the shader source with `newLibraryWithSource`. It compiles each kernel group in parallel at `QOS_CLASS_USER_INITIATED` (`ggml/src/ggml-metal/ggml-metal-device.m:469-491`, `:313-354`). This runs when the Metal device is first set up, which is during the first model load **(inferred from `:1312`)**.
  2. **Pipeline compile.** Each kernel's pipeline compiles on its first use, through `newComputePipelineStateWithFunction`, and is kept in a per-process cache (`ggml-metal-device.m:182`, `:724-788`). So the first run of each new graph shape, a stream window for example, compiles more.
     - Hex runs 8 s of silence through a stream at load. Without that, "a new build's first dictation compiled them in its finish step and took 3-4 s on an RTX 5070 Ti" (`hex:src/transcription/gguf_session.rs:20-24`). That GPU runs on Vulkan, not Metal (inferred from `hex:Cargo.toml:145`, `:216`).
- **How long.**
  - Hex measured 3.7 to 4.5 s on an M5 Max and 9.9 s on an M2 Max for the first launch after a new build. A warm process start took 387 to 585 ms (from Hex's `docs/plans/engine-service.md` and `docs/research/transcription-benchmark.md:101`, as recorded in `hex/01-engine-speed.md`).
  - Hex's `docs/perf.md:59-66` says that with no shader cache, "a dictation spent 4.6 to 5.3 s of each 6 s run in the driver's compiler".
- **Caching across launches.**
  - ggml keeps nothing on disk. Its caches are in memory only (`ggml-metal-device.m:182`).
  - The macOS GPU driver keeps the compiled shaders across launches. Hex: "Each variant keeps the GPU driver's compiled shaders across its own launches", and "a first launch after an install or a driver update" compiles again (`hex:docs/perf.md:59-66`).
- **Caching across app updates.** Hex sees the compile again after each new build (`hex:docs/perf.md:161-163`). So every Myna update pays it once on each Mac. The driver keys its cache per app build **(inferred: Apple does not document the key, and ggml does not control it)**.
- **A precompiled `.metallib`:**
  - If `GGML_METAL_EMBED_LIBRARY` is off, ggml looks for `default.metallib` in the bundle of the code that contains ggml, then next to the executable, and loads it with `newLibraryWithURL` (`ggml-metal-device.m:410-440`, `:505-519`). For a statically linked app, that bundle is `Myna.app` **(inferred)**.
  - This removes stage 1, the source compile. Stage 2 still runs: the precompiled library holds AIR, and the driver turns AIR into GPU code at pipeline creation **(inferred)**.
  - Turning embedding off needs these changes:
    - Pass `-DGGML_METAL_EMBED_LIBRARY=OFF` through `TRANSCRIBE_CMAKE_ARGS`. It is applied after the feature defines (`bindings/rust/sys/build.rs:244-249`).
    - Have the Metal toolchain at build time.
    - Copy `default.metallib` (and `ggml-tensor.metallib` for the macOS 26 tensor API, `ggml/src/ggml-metal/CMakeLists.txt:188-193`, `:225-251`) into the bundle's resources.
  - How much of the 3.7 to 9.9 s each stage takes was not measured.
- **What Myna should do (inferred).** Load and prewarm the model at launch, in the background, as Hex does. Run a silent stream too if Myna streams. Then the compile never lands on a dictation, with or without a metallib.

## The streaming API

- **Shape** (`bindings/rust/transcribe-cpp/src/session.rs:220`, `:480-606`):
  - `session.stream(&RunOptions, &StreamOptions)` returns a `Stream<'_>`. The stream borrows the session mutably, so the session can do nothing else until the stream is dropped.
  - `feed(&[f32])` takes 16 kHz mono audio and returns a `StreamUpdate`.
  - `finalize()` returns the last `StreamUpdate`. `reset()` starts over.
  - `text()` returns a `StreamText`, `snapshot()` returns a full `Transcript`, and `state()` returns `Idle`, `Active`, `Finished` or `Failed`.
- **Text** (`bindings/rust/transcribe-cpp-types/src/streaming.rs:50-71`):
  - `full` is the model's current hypothesis. It "may rewrite anywhere".
  - `committed` is "the append-only, flicker-free display/input prefix".
  - `tentative` is the part after it that can still change.
  - `display()` joins `committed` and `tentative`.
- **StreamUpdate** (`streaming.rs:24-48`) has:
  - `revision`, `is_final`, `committed_changed` and `tentative_changed`;
  - `input_received_ms`, `audio_committed_ms` and `buffered_ms`, the audio still held inside the model.
- **Commit policy** (`bindings/rust/transcribe-cpp-types/src/types.rs:180-190`):
  - `Auto` is the default.
  - `OnFinalize` commits nothing until the end.
  - `StablePrefix` commits after `stable_prefix_agreement_n` hypotheses agree. The default is 3.
- **Buffered Parakeet stream.**
  - `StreamExtension::ParakeetBuffered { left_ms, chunk_ms, right_ms }` (`bindings/rust/transcribe-cpp-types/src/family.rs:59-70`, `:130-139`).
  - The model's own default is `(70, 13, 13)` frames, which is 2.08 s of lookahead. The shortest is `(70, 1, 1)`, 160 ms (`docs/models/parakeet.md:178-184`).
  - Hex uses the largest left context: 5.6 s left, 1.04 s chunk and 1.04 s right (`hex:src/transcription/gguf_session.rs:320-333`).
- **What a caller must handle,** from what Hex does:
  - **Stream only on a GPU.** "A CPU stream re-encodes each overlapping window and would cost several times the offline compute" (`hex:gguf_session.rs:320-321`, `:344-345`).
  - **Probe first.** Hex streams 8 s of silence at load (`STREAM_PREWARM_SAMPLES`, `gguf_session.rs:24`, `:466-478`). This prewarms the shaders and checks that the requested geometry works. If the model rejects the geometry, Hex falls back to `StreamOptions::default()` (`gguf_session.rs:440-465`).
  - **Long pauses.** The buffered stream can drop the first word after a pause longer than its 5.6 s left context. Hex keeps only the first 2.5 s and the last 0.3 s of each pause (`PauseCap`, `hex:src/transcription/engine/streaming.rs:202-207`, `:243-255`).
  - **Check what the text covers.** Hex compares the stream's token times with the speech it heard. Speech more than 0.3 s past the text's end means a dropped phrase. Speech before the text's start, with 1.2 s of slack for buffered Parakeet, means a lost opening. Either one makes the whole clip decide (`streaming.rs:209-227`, `:243-254`).
  - **Deadline and fallback.**
    - `finalize` gets 1.5 s (`hex:src/transcription/engine.rs:61`).
    - At most 0.25 s of audio fed past the clip's end is kept (`engine.rs:67`).
    - On a timeout, an error or empty text, Hex transcribes the whole clip offline.
  - **Read `full` at the end.** Hex takes `text().full` after `finalize`. It shows `committed` and `tentative` only for live text (`streaming.rs:30-48`).
- **Which models stream.**
  - Buffered: `parakeet-unified-en-0.6b` and `nemotron-labs-unified-asr-0.6b` (`docs/models/parakeet.md:178-184`).
  - Their own streaming path: the cache-aware Nemotron streaming models, Moonshine Streaming and Voxtral Realtime.
  - "Other Parakeet variants run offline only" (`docs/models/parakeet.md:184`). That includes v2 and v3.

## Model families

From the family table in `README.md` (0.5.2):

- **Parakeet:**
  - Variants: `parakeet-tdt-0.6b-v2` (English, 730 MB Q8_0, 1.69% WER), `parakeet-tdt-0.6b-v3` (25 languages, 740 MB, 1.94%) and `parakeet-unified-en-0.6b` (English, 731 MB, 1.60%, streaming). Also the CTC, RNN-T and TDT 1.1B variants, `parakeet-tdt_ctc-110m`, `parakeet-ultra`, `parakeet-primeline`, `orukeet` and `phonon-2` (`docs/models/parakeet.md:65-82`).
  - `nemotron-labs-unified-asr-0.6b` is a 25-language unified model that streams (`docs/models/parakeet.md:82`).
- **Other ASR families:** Whisper (12 checkpoints and Breeze ASR), Canary, Canary-Qwen 2.5B, Cohere Transcribe, Fun-ASR-Nano, GigaAM, Granite Speech 4, 4.1 and 5.0, MedASR, Moonshine, Moonshine Streaming, MOSS-Transcribe-Diarize, Multitalker Parakeet Streaming, Nemotron 3.5 and Nemotron Speech streaming, Qwen3-ASR, SenseVoice, Voxtral and Voxtral Realtime.
- **Other roles:**
  - Diarization: Streaming Sortformer 4spk v2.1.
  - Language ID: VoxLingua107 ECAPA-TDNN.
  - VAD: Silero v6.2.
  - End of turn: SAVA and Smart Turn v3.2.
- **Format.** Models are GGUF from the `handy-computer` Hugging Face organisation. Whisper and Silero also load from whisper.cpp `.bin` files.
  - Myna's Parakeet v3 is an ONNX int8 export (`models/local.json:25-39`). Moving it to transcribe.cpp means a new GGUF download, a new catalog entry and a download migration that only adds.
- **Version changes.** 0.5.x adds `sava` and `smart_turn` to 0.4.1's architectures (`git ls-tree v0.4.1 src/arch`). The Parakeet, Whisper, Silero VAD and Sortformer architectures are in both.

---

## Not checked

- I did not build transcribe-cpp or link it next to whisper-rs. The clash follows from the code and from 2 reports of the same case. A 10-minute test crate with both dependencies would confirm the exact error.
- Build time: I did not measure the time to build the C++ tree.
- I did not measure the size the static link adds to Myna's binary. The 9.4 MB figure is upstream's shared build.
- I did not time the Metal compile on a Mac, and I did not split it into the library stage and the pipeline stage.
- I did not try a precompiled `default.metallib` with a statically linked app bundle.
- Whether macOS's shader cache survives an update that leaves ggml unchanged. Hex's docs say "a new build", and Apple does not document the cache key.
- Accuracy of transcribe.cpp's Parakeet v3 GGUF against Myna's ONNX int8 export.
- Whether the `shared` feature really avoids the clash with whisper-rs present.
