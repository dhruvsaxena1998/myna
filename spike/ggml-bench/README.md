# ggml-bench: spike for issue #486

A throwaway benchmark. It compares Parakeet TDT v3 on ONNX Runtime (CPU), as Myna runs it today, with Parakeet v3 and Parakeet Unified English as Q8_0 GGUFs on transcribe.cpp with Metal. This branch is never merged. The results are on issue #486.

It is a standalone Cargo project with its own `target/`. It is not part of Myna's build.

## What you need

- cmake and a C++ toolchain, for `transcribe-cpp-sys` and `whisper-rs-sys`.
- ffmpeg, to cut the clips.
- Myna's ONNX model and runtime in `~/Library/Application Support/Myna/models/`. The bench only reads them.
- The two GGUFs, in a folder of your own:

```sh
mkdir -p /tmp/ggml-bench/models && cd /tmp/ggml-bench/models
curl -LO https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf/resolve/d8d8c32cb2017c57e5307767343e97870f8a7f53/parakeet-tdt-0.6b-v3-Q8_0.gguf
curl -LO https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf/resolve/843b1b175ace04f5a89d379c79e2518c0d065b25/parakeet-unified-en-0.6b-Q8_0.gguf
shasum -a 256 *.gguf
# 5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7  v3
# 4b50b6dd862bf6e346929aaf4f5eaacec003bfa3f56462d6c874b41ef2f38795  Unified
```

## Clips

`cut_clips.py` cuts 2 s to 60 s clips at pauses from 16 kHz mono s16 WAVs, such as a meeting's `mic.wav`. It finds the pauses with Silero VAD (the `speech` command, on Myna's bundled VAD file), keeps clips that are at least 75% speech, and writes 16 kHz mono f32 WAVs. Keep the clips and texts off GitHub: they are private speech.

```sh
VAD=../../src-tauri/resources/ggml-silero-v5.1.2.bin
target/release/ggml-bench speech $VAD path/to/mic.wav > /tmp/ggml-bench/spans1.txt
python3 -I cut_clips.py /tmp/ggml-bench/clips path/to/mic.wav /tmp/ggml-bench/spans1.txt [more.wav more-spans.txt ...]
```

## Run

```sh
cargo build --release
B=target/release/ggml-bench C=/tmp/ggml-bench/clips G=/tmp/ggml-bench/models
M="$HOME/Library/Application Support/Myna/models"

/usr/bin/time -l $B ort "$M/parakeet-tdt-v3" "$M/onnxruntime/libonnxruntime.dylib" $C /tmp/ggml-bench/text-ort.tsv
/usr/bin/time -l $B gguf $G/parakeet-tdt-0.6b-v3-Q8_0.gguf $C /tmp/ggml-bench/text-v3.tsv
/usr/bin/time -l $B gguf $G/parakeet-unified-en-0.6b-Q8_0.gguf $C /tmp/ggml-bench/text-unified.tsv

# Word differences per clip. The texts go side by side into texts.md (local only).
python3 -I compare.py /tmp/ggml-bench/texts.md onnx=/tmp/ggml-bench/text-ort.tsv v3=/tmp/ggml-bench/text-v3.tsv unified=/tmp/ggml-bench/text-unified.tsv
```

Each `bench` run prints the load time, the first clip after load (the middle clip), and then, after one warm-up pass over every clip, the median of 3 runs per clip, and the median and p95 over all runs.

Other commands:

- `idle <model.gguf> <clip.wav> <secs>` loads a model, runs one clip and then sleeps, for counting idle wakeups with `top -l 0 -s 5 -pid <pid> -stats pid,idlew,cpu`.
- `vad <ggml-silero-v5.1.2.bin> <clip.wav>` runs Myna's VAD file on transcribe.cpp.
- `whisper-bin <ggml-*.bin> <clip.wav>` runs a whisper.cpp model on transcribe.cpp.
- `link <model.gguf> <vad.bin> <clip.wav> [whisper.bin]` makes one whisper-rs call and one transcribe-cpp call in the same binary. Build it with `--features whisper`, and add `shared` for transcribe.cpp's shared build:

```sh
cargo build --release --features whisper --target-dir target/link
cargo build --release --features whisper,shared --target-dir target/shared
# The shared build needs its dylibs found at run time:
DYLD_LIBRARY_PATH=$(dirname $(find target/shared/release/build -name 'libtranscribe.*.dylib' | head -1)) target/shared/release/ggml-bench link ...
```

## Shader compile

Copy the binary to a path it has never run from, then run the `gguf` command from there twice. The first run's load includes the Metal compile. The second run gets it from the macOS shader cache. A rebuilt binary at the same path reused the cache on this Mac, so copy it to a new path to see a cold compile.
