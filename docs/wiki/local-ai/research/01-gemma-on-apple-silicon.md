# Gemma on Apple Silicon

Ticket: [`docs/wiki/local-ai/issues/01-gemma-on-apple-silicon.md`](../issues/01-gemma-on-apple-silicon.md). Researched 2026-10-31. Benchmark figures marked "vendor-reported" come from Google's model cards. Figures marked "community" come from third-party repos and are not controlled comparisons.

## Current Gemma variants

Gemma 4 is the current family. Gemma 3 and 3n are listed as previous releases. [Gemma core docs](https://ai.google.dev/gemma/docs/core)

| Variant | Size | Context | Image | Audio | License |
|---|---|---|---|---|---|
| E2B | 2B effective | 128K | yes | yes | Apache 2.0 |
| E4B | 4.5B effective (8B with embeddings) | 128K | yes | yes | Apache 2.0 |
| 12B | 11.95B dense | 256K | yes | yes | Apache 2.0 |
| 26B A4B | 25.2B MoE, 3.8B active | 256K | yes | no | Apache 2.0 |
| 31B | 31B dense | 256K (not confirmed on the 31B card) | yes | no | Apache 2.0 |

Sources: [E4B card](https://huggingface.co/google/gemma-4-E4B-it), [12B card](https://huggingface.co/google/gemma-4-12B-it), [26B A4B card](https://huggingface.co/google/gemma-4-26B-A4B-it), [Gemma core docs](https://ai.google.dev/gemma/docs/core). The 31B row comes from the core docs table and the HF repo metadata, not from reading its card.

- Audio input is limited to 30 seconds per clip. Video is accepted as frames, up to 60 seconds at 1 frame per second (E4B card).
- Thinking mode turns on with a `<|think|>` token at the start of the system prompt (E4B and 12B cards).
- Google recommends temperature 1.0, top_p 0.95, top_k 64 (E4B card).
- The E4B card names the image token budgets as 70, 140, 280, 560 or 1120 per image.
- Vendor-reported instruction-tuned scores (MMLU Pro): E4B 69.4%, 12B 77.2%, 26B A4B 82.6% (the three model cards above).
- Gemma 3 quantised GGUFs from Google exist for 1B, 4B, 12B and 27B ([HF search](https://huggingface.co/api/models?author=google&search=gemma-4)). I did not check Gemma 3's license or specs.

## Memory and download size

Google's estimate for loading weights, including about 20% overhead, excluding KV cache and runtime ([Gemma core docs](https://ai.google.dev/gemma/docs/core)):

| Model | BF16 | 8-bit | Q4_0 |
|---|---|---|---|
| E2B | 11.4 GB | 5.7 GB | 2.9 GB |
| E4B | 17.9 GB | 8.9 GB | 4.5 GB |
| 12B | 26.7 GB | 13.4 GB | 6.7 GB |
| 26B A4B | 57.7 GB | 28.8 GB | 14.4 GB |
| 31B | 69.9 GB | 34.9 GB | 17.5 GB |

The 26B A4B must load all 25B parameters even though it activates 3.8B per token (core docs).

Actual file sizes on Hugging Face, read from the repo file listings via the [HF API](https://huggingface.co/api/models/google/gemma-4-E4B-it-qat-q4_0-gguf?blobs=true):

| Format | E2B | E4B | 12B | 26B A4B | 31B |
|---|---|---|---|---|---|
| Google QAT Q4_0 GGUF | 3.35 GB | 5.15 GB | 6.98 GB | 14.44 GB | 17.65 GB |
| Vision projector (mmproj) file, extra | 0.99 GB | 0.99 GB | 0.18 GB | 1.19 GB | 1.20 GB |
| mlx-community 4-bit safetensors | 3.55 GB | 5.15 GB | 6.74 GB | 15.34 GB | 18.42 GB |

The mlx-community sizes are the sums of the shards in repos `mlx-community/gemma-4-{e2b,e4b,12b,26b-a4b,31b}-it-4bit` ([E4B example](https://huggingface.co/mlx-community/gemma-4-e4b-it-4bit)). The model cards state the QAT claim as "preserving similar quality to bfloat16" ([QAT E4B card](https://huggingface.co/google/gemma-4-E4B-it-qat-q4_0-gguf)), which is vendor-reported.

Ollama lists larger sizes for its default tags (E4B 6.6 to 9.5 GB, 26B 16 to 19 GB), and its page shows image input but no audio for any tag ([Ollama gemma4](https://ollama.com/library/gemma4)).

KV cache size at long context was not measured in any source I read. It is the main gap for the RAM question.

## Official and community repos

- Google, Apache 2.0, ungated: `google/gemma-4-{E2B,E4B,12B,26B-A4B,31B}-it` (safetensors), and `google/gemma-4-*-it-qat-q4_0-gguf` (GGUF plus mmproj). Source: [HF API listing](https://huggingface.co/api/models?author=google&search=gemma-4).
- Google also publishes `*-qat-w4a16-ct`, `*-qat-mobile-*` and `*-assistant` (speculative decoding drafter) repos, same listing.
- MLX: `mlx-community/gemma-4-{e2b,e4b,12b,26b-a4b,31b}-it-4bit`, plus QAT collections ([mlx-community QAT collection](https://huggingface.co/collections/mlx-community/gemma-4-qat)). The 12B 4-bit repo has no license field in its metadata, and the E2B and E4B repos carry `license: gemma` rather than `apache-2.0`, although Google's source cards say Apache 2.0. Check before shipping those repos.
- Other GGUF: `ggml-org/gemma-4-26B-A4B-it-GGUF`, `unsloth/gemma-4-*-it-GGUF`, `lmstudio-community/gemma-4-E4B-it-GGUF` ([HF GGUF search](https://huggingface.co/api/models?search=gemma-4&filter=gguf&sort=downloads&limit=15)).

## Speed on M1 to M4

No source gives Gemma 4 tokens per second across M1 to M4. What exists:

- Community, M4 Max, short chat, 128 tokens, greedy, median of 3 (undated). Decode tok/s, with peak memory in parentheses ([john-rocky/apple-silicon-llm-bench](https://github.com/john-rocky/apple-silicon-llm-bench)):

| Model | mlx-swift (Q4) | llama.cpp (Q4_K_M) |
|---|---|---|
| E2B | 185.4 (2.8 GB) | 119.2 (3.2 GB) |
| E4B | 113.5 (4.4 GB) | 80.5 (5.2 GB) |

- The same repo gives a separate 2026-07-19 M4 Max run for E2B: MLX PTQ 4-bit 177.8, MLX QAT OptiQ 149.5, llama.cpp Q4_K_M 127.1. It warns not to mix the two tables.
- Community, M3 Max, E4B Q4_K_M under llama.cpp, 72.9 tok/s decode, and a claim that llama.cpp beat mlx-lm on E2B there (108 vs 50 tok/s). These came from a search summary of a third-party page, not a page I opened, so treat them as unverified.
- Community, M5 Max, E4B Q4_K_M, llama.cpp tg128 93.63 tok/s ([gist](https://gist.github.com/selfup/8954c1850d9103dce94e8d191f57a119)). Also read through a search summary only.
- Chip scaling baseline, not Gemma. llama.cpp's Llama 7B Q4_0 table (tg128, tok/s) from [discussion 4167](https://github.com/ggml-org/llama.cpp/discussions/4167): M1 14.2, M2 21.9, M3 21.3, M4 24.1 for the base chips. Pro chips run 31 to 51, and Max chips 54 to 83. Decode speed tracks memory bandwidth, so base M1 to M4 decode is about 2 to 4 times slower than a Max.
- Where MLX beats llama.cpp, the margin in the table above is 1.4 to 1.6 times on decode for M4 Max. The M3 Max note above points the other way, so the ranking depends on the setup.

## Runtimes

### MLX through Rust: mlx-rs

- Crate `mlx-rs` 0.33.0, updated 2026-10-28, 275,734 downloads, described as an "Unofficial rust wrapper" ([crates.io](https://crates.io/api/v1/crates/mlx-rs), [repo](https://github.com/oxiglade/mlx-rs)). MIT and Apache 2.0. The README says the project is in active development.
- The repo's `mlx-lm` crate supports Llama and Qwen3 only, and is `publish = false` ([mlx-lm README](https://github.com/oxiglade/mlx-rs/blob/main/mlx-lm/README.md)). There is no Gemma model implementation. Running Gemma 4 here means porting its architecture (PLE, sliding window, MoE) to Rust.
- MLX itself needs macOS 14.0 or newer and Xcode 15 or newer to build ([MLX install docs](https://github.com/ml-explore/mlx/blob/main/docs/src/install.rst)).

### MLX through Swift: mlx-swift-lm and the swift-rs bridge

- `mlx-swift-lm` 3.32.3 (2026-09-30), MIT ([repo](https://github.com/ml-explore/mlx-swift-lm)). It ships Gemma, Gemma2, Gemma3Text, Gemma3nText, Gemma4 and Gemma4Text under MLXLLM, and Gemma3 and Gemma4 under MLXVLM ([MLXLLM models](https://github.com/ml-explore/mlx-swift-lm/tree/main/Libraries/MLXLLM/Models), [MLXVLM models](https://github.com/ml-explore/mlx-swift-lm/tree/main/Libraries/MLXVLM/Models)). The README does not list Gemma 4 itself, and I did not run it.
- It is a SwiftPM package. The `mlx-swift` README says the SwiftPM command line cannot build the Metal shaders and "the ultimate build has to be done via Xcode" or `xcodebuild` ([mlx-swift README](https://github.com/ml-explore/mlx-swift)). That constrains a swift-rs build, which I did not test.
- The README gives no minimum macOS for the core package.
- This is the path behind the 113.5 and 185.4 tok/s numbers above, per the bench repo, which names the runtime "mlx-swift".

### MLX Python servers: mlx_lm.server and mlx_vlm.server

- `mlx_lm` 0.32.2 (2026-10-16), MIT. `mlx_lm.server` exposes `/v1/chat/completions` and `/v1/models`, and downloads the model from Hugging Face on first use. Its docs call it "not recommended for production" because it "only implements basic security checks" ([SERVER.md](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/SERVER.md), [repo](https://github.com/ml-explore/mlx-lm)).
- Its Gemma 4 loader strips the vision and audio towers by default (`sanitize` in [gemma4.py](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/models/gemma4.py), `keep_vision_config` in [utils.py](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/utils.py)). `server.py` has image-handling code ([server.py](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/server.py)), but I did not confirm that Gemma 4 images work through `mlx_lm.server`.
- `mlx-vlm` (MIT) has a Gemma 4 docs page and `mlx_vlm.server` on port 8080 with `/v1/chat/completions`, `/v1/responses`, continuous batching, prefix caching, an optional bearer key, and `input_image` and `input_audio` content parts ([mlx-vlm](https://github.com/Blaizzy/mlx-vlm)). The repo reports (vendor-reported by the project) up to 3.94 times speedup from Gemma 4 MTP drafters on 26B-A4B at batch size 4.
- Both are Python. Shipping them means bundling a Python environment, which is what the spec already plans for Laya (app-owned uv environment, localhost child process).

### llama.cpp through Rust: llama-cpp-2

- `llama-cpp-2` 0.1.160 (2026-10-15), 1.79M downloads, Apache 2.0 or MIT ([crates.io](https://crates.io/api/v1/crates/llama-cpp-2), [repo](https://github.com/utilityai/llama-cpp-rs)). Features include `metal`, and `mtmd` for multimodal; the source has `mtmd.rs` ([Cargo.toml](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-2/Cargo.toml)). The crate compiles llama.cpp from a git submodule, so the build needs CMake and submodule checkout.
- llama.cpp lists Gemma 4 E2B, E4B, 26B-A4B and 31B for vision, and audio input for E2B and E4B only. The 12B is not in that list ([multimodal.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/multimodal.md)). That page was captured by an automated summary and may predate the 12B.
- The `mtmd` feature in the crate does not mention Gemma. Whether it runs Gemma 4 images was not tested.

### llama.cpp server: llama-server

- Pure C++ HTTP server with OpenAI-compatible chat completions, continuous batching, parallel slots (`-np`), `-c` context, `-ngl` GPU layers, `-hf` downloads, and `--mmproj` for images. Multimodal is marked experimental. When loading with `-hf`, the projector downloads automatically ([server README](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md)).
- Google's QAT card tells users to run `llama serve -hf google/gemma-4-E4B-it-qat-q4_0-gguf:Q4_0` ([QAT card](https://huggingface.co/google/gemma-4-E4B-it-qat-q4_0-gguf)). The latest llama.cpp release is v0.8.0, per its [releases page](https://github.com/ggml-org/llama.cpp/releases/latest). I could not identify its macOS arm64 asset names.

### Managed local server

- Ollama has `gemma4` tags (E2B to 31B, 128K or 256K context) and separate `-mlx` tags ([Ollama](https://ollama.com/library/gemma4)). The page does not say what the `-mlx` label means.
- Under the glossary, a server the user runs themselves is an Endpoint. A server that Myna installs and starts would be a new category. Laya in the spec is the only managed sidecar so far. Nothing in these sources says Ollama or LM Studio can be redistributed or silently installed by another app. I did not check their licenses.

## How Meetily runs its local LLM

The project is Meetily (the ticket says Meetly): [Zackriya-Solutions/meetily](https://github.com/Zackriya-Solutions/meetily), Tauri with a Rust backend and Next.js frontend ([README](https://github.com/Zackriya-Solutions/meetily)).

- The README recommends Ollama for local summaries. It also lists Claude, Groq, OpenRouter, OpenAI, and any OpenAI-compatible endpoint.
- The repo also has a built-in engine. A separate Rust binary `llama-helper` depends on `llama-cpp-2 = "=0.1.146"` with `metal`, `cuda` and `vulkan` features ([Cargo.toml](https://raw.githubusercontent.com/Zackriya-Solutions/meetily/main/llama-helper/Cargo.toml)). The app spawns it as a child process and talks to it with JSON messages over stdin and stdout ([main.rs](https://raw.githubusercontent.com/Zackriya-Solutions/meetily/main/llama-helper/src/main.rs), [sidecar.rs](https://raw.githubusercontent.com/Zackriya-Solutions/meetily/main/frontend/src-tauri/src/summary/summary_engine/sidecar.rs)). It uses an idle timeout of 300 seconds and a default of 4096 output tokens.
- The model list ([models.rs](https://raw.githubusercontent.com/Zackriya-Solutions/meetily/main/frontend/src-tauri/src/summary/summary_engine/models.rs)) downloads GGUF files from Hugging Face. The first entry is the default. Qwen 3.5 2B Q4_K_M (1,221 MiB, 32K context) and Qwen 3.5 4B Q4_K_M (2,614 MiB, 32K context) come first. Gemma 3 4B Q4_K_M (2,374 MiB) and Gemma 3 1B Q8_0 are marked "legacy". The code comment says Gemma 3 is "retained for users who prefer Gemma output."
- So Meetily's own model route is llama.cpp via llama-cpp-2 in a child process, not MLX. It does not run Gemma 4.

## What this means for the decision

- Gemma 4 is Apache 2.0 across all sizes on Google's own repos, ungated, so Myna can download them from Hugging Face without a click-through. A few mlx-community repos carry a different license tag.
- For Rust-native MLX, no Gemma implementation exists in mlx-rs. Swift (mlx-swift-lm) has Gemma 4 LLM and VLM code and fits the existing swift-rs bridge, but the Metal shader build needs Xcode, and nobody in these sources shows it working through swift-rs.
- llama-cpp-2 has Metal, an `mtmd` feature, and a proven in-app child-process pattern (Meetily). It loads Google's own QAT GGUFs. Image support for Gemma 4 through the crate is untested.
- On the one M4 Max benchmark found, MLX decoded faster than llama.cpp by about 1.4 to 1.6 times. That is community data on one chip. Nothing covers M1 to M3 for Gemma 4, and one M3 Max report points the other way.
- Python MLX servers (mlx_lm, mlx_vlm) give an OpenAI-compatible endpoint and image input (mlx_vlm). They require a managed Python environment like Laya.
- Smallest practical download for Gemma 4 is E2B at about 3.4 GB (Q4_0 GGUF) plus 1 GB for vision. E4B is 5.2 GB plus 1 GB. The 26B A4B is 14.4 GB, and Google's weight estimate for it is 14.4 GB before KV cache, so a 16 GB Mac cannot reasonably host it.
- Gaps to close if the decision needs them. KV cache memory per context length. Gemma 4 speeds on M1 to M3. Whether image input works end to end in llama-cpp-2 `mtmd`, mlx-swift-lm, and `mlx_lm.server` for Gemma 4.
