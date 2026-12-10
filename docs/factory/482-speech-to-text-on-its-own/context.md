# Context: speech-to-text on its own fast thread

What the job relies on, each with one line on why.

## Decisions and rules

- [Issue #482](https://github.com/dhruvsaxena1998/myna/issues/482): its *Done when* list is the agreed scope, and its notes give the memory and CPU cost of a loaded model.
- [`questions.md`](questions.md): Q1 one long-lived thread at the user-interactive priority, as Hex does; Q2 the builder measures on the real GGUF file.
- [`docs/wiki/research/hex/01-engine-speed.md`](../../wiki/research/hex/01-engine-speed.md): what Hex does and where (load at launch, 1.5 s silence warm-up, `RECENT_RUN = 60 s`, the inference thread's priority). The job copies these four and nothing else from it.
- [`AGENTS.md`, *Compatibility*](../../../AGENTS.md#compatibility-a-users-data-outlives-the-build): a settings key is never renamed or reused. It is why only the default read of `stt_unload_secs` changes.
- [`AGENTS.md`, *Tests*](../../../AGENTS.md#tests): no test holds a lock while it calls code that takes it, and Rust tests run with a time limit. A new thread and channel make both rules matter here.
- [ADR 0005](../../adr/0005-speech-to-text-on-transcribe-cpp.md): local speech-to-text runs on transcribe.cpp with Metal. The warm-up and the 60 s rule exist because of how ggml keeps Metal weights.
- [Job 490](../490-speech-to-text-on-transcribecpp/spec.md), its Q28: a run that fails may leave a Metal model broken, so the slot is freed and the next run loads again. Rule 9 of the design follows it for a failed warm-up.
- Issue #486: the shader compile times and the idle cost of a loaded ggml model. Issue #502: the idle CPU wake-ups, left to that job.
- [ADR 0004](../../adr/0004-software-factory.md): the factory this pack belongs to.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the tier.

## Code

- [`src-tauri/src/session.rs`](../../../src-tauri/src/session.rs): `Session`, its two slots (`transcriber`, `meeting_transcriber`), `load`, `start` (the press-time load thread), `stop` (the per-dictation thread), `schedule_unload`, `busy`, `impl meeting::Stt for Session`, and the tests' `FakeMac`, `FakeModel` and `Log`.
- [`src-tauri/src/models.rs`](../../../src-tauri/src/models.rs): `UNLOAD_CHOICES`, `UNLOAD_DEFAULT`, `unload_after`, `set_unload_after`, and the two tests that pin the 5-minute default.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): `setup` (where `Session` is made and onboarding is read), `model_select`, the download thread in `model_download`, `stt_unload_get` and `stt_unload_set`. `busy()` is read by the call offer and the update install.
- [`src-tauri/src/meeting_session.rs`](../../../src-tauri/src/meeting_session.rs): `idle`, called when a meeting's transcript ends, and `impl Stt for Mac`, which forwards chunks to `Session`.
- [`src-tauri/src/runtime.rs`](../../../src-tauri/src/runtime.rs): the `Transcriber` trait, `transcriber`, `with_cut`, `RATE`, and the `#[ignore]` tests on real model files that the measurement sits beside.
- [`src-tauri/src/storage.rs`](../../../src-tauri/src/storage.rs): the `ONBOARDED` switch and `read_text`, read only.
- [`src/lib/UnloadAfter.svelte`](../../../src/lib/UnloadAfter.svelte): the "Unload model when idle" row and its text.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: under *How it works today*, the model loads at launch, is warmed after each load and again after 60 idle seconds, runs on one fast thread, and Never is the default of "unload after"; the decision and why, with Hex as the source
- `docs/wiki/product/stories/03-models.md`: a model picked or downloaded as the dictation model loads at once, and the "unload after" text and default
- `docs/wiki/product/stories/05-meeting-capture.md`: a meeting on a different local model frees it when the transcript is done, and "unload after" no longer applies to it

## Glossary

Words of [`GLOSSARY.md`](../../../GLOSSARY.md) keep their meaning there: Dictation session, Meeting session, Trace, Step.

| Word | Meaning |
|---|---|
| Dictation model | The speech-to-text model in use for voice typing: what `Session::active_stt` returns. |
| Dictation slot | `Session::transcriber`: the loaded dictation model, kept between dictations. Meeting notes on the same model use it too. |
| Meeting slot | `Session::meeting_transcriber`: meeting notes' model when it is a local model other than the dictation model. |
| Speech thread | The one long-lived thread, at the user-interactive priority, that does every load, warm-up and speech-to-text run in the dictation slot. |
| User-interactive priority | macOS's top quality-of-service class, `QOS_CLASS_USER_INTERACTIVE`. It keeps a thread on the fast cores. |
| Load | Making a `Transcriber` for a model through `World::transcriber` and putting it in a slot. |
| Launch load | The load of the dictation model a few seconds after launch, with no key press. |
| Warm-up | One speech-to-text run on 1.5 s of silence (24,000 zero samples at 16 kHz) whose text is dropped. It makes Metal compile and page in what a real run needs. |
| Re-warm | A warm-up on a key press, when the loaded model's last run was more than 60 s ago. |
| Last run | The end of the latest `transcribe` call on a loaded model: a dictation, a meeting chunk or a warm-up. |
| Unload after | The setting `stt_unload_secs`: how long the dictation model stays loaded after its last use. One of 0, 60, 300, 900, 3600 or -1 (Never). |
| Freed | A slot set to empty, which drops the model and gives its memory back. |
| Fake transcriber | `FakeModel` in `session.rs`'s tests: it returns scripted words, fails as scripted, and records each call. |
| Hex | The dictation app whose engine this job copies four things from. Its source was read for the research note. |
