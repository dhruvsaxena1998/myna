---
status: proposed
---

# Local speech-to-text runs on transcribe.cpp, and whisper-rs leaves

Parakeet v3 as a GGUF file on transcribe.cpp with Metal was about 1.8 times as fast as ONNX Parakeet on the CPU and used a third of the memory (#486). transcribe.cpp and `whisper-rs` each link their own copy of ggml under the same symbol names, so one binary can't hold both. We moved Whisper and the speech check onto transcribe.cpp in the same change and removed `whisper-rs` (job 490).

ONNX Runtime and `parakeet-rs` stay for Sortformer, custom ONNX models and the ONNX Parakeet files users already have, until #491 moves those users to the GGUF file.

## Consequences

- A model that can't load on Metal loads on transcribe.cpp's CPU backend, so a dictation still gets its text (job 490, Q3).
- transcribe.cpp doesn't join speech ranges less than 200 ms apart, as whisper.cpp did. `vad.rs` joins them itself, so an Endpoint still gets the speech by the same ranges (job 463).
