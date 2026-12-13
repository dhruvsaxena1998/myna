---
tier: high
blocking: []
findings:
  F1: dropped
  F2: dropped
---

## Verdict

High. No blocking findings. No follow-up issue: both findings were dropped.

Reviewed `94317dc2..21ac4d0c`, the pack excluded. The tier comes from these rows of `risk.md`:

- **Concurrency (high):** the reader thread, `Live.cut`, `Live.runs`, `Pins` and the release job in `src-tauri/src/session.rs`, and the mic and stream locks in `src-tauri/src/dictation.rs`.
- **Stored data (high):** the `voice_live` setting key (`src-tauri/src/voice.rs`), the trace step `settings` keys `path`, `reason` and `model_ms` (`src-tauri/src/session.rs`), and `Model.live` (`src-tauri/src/models.rs`).
- **IPC (medium):** the `dictation-lines` event and the `id` on the `listening` payload (`src-tauri/src/pill.rs`).
- **Shared frontend state (medium):** `src/lib/models.ts`.

## Frozen tests

```
59 frozen tests unchanged
```

## Spec

No findings. Every criterion traces to code, and every changed file traces to a criterion. The reading criteria hold:

- **AC48:** no change under `src/routes/pill/`.
- **AC52:** the record callback is untouched, and `new_audio` resamples on the caller's thread.
- **AC56:** `storage.rs` is untouched. `Voice.live` has a serde default, `Model.live` is skipped when false, and no `deny_unknown_fields` was added.
- **AC58:** the lock nesting matches design *Locks*.
- **AC60:** `GLOSSARY.md`, `README.md`, `04-dictation.md` and ADR 0006 are present and agree with the spec.

One nit, not a finding: `models::list` computes `live` for every task, which is harmless because no diarization model uses the `parakeet-gguf` engine.

## Standards

No `CODE_STANDARDS.md` rule is broken on the changed lines.

### F1: `pill::lines` may be speculative generality

- axis: standards
- where: `src-tauri/src/pill.rs` (`lines`, `lines_payload`)
- failure: the event is sent while the pill doesn't draw it (#517).
- source: smell 9 (should)
- ruling: dropped. AC45 to AC47 and Q2 ask for the event in this slice.

### F2: the default `true` for `live` sits in both Rust and Svelte

- axis: standards
- where: `src/lib/VoiceShortcut.svelte` (`voice.live ?? true`), `src-tauri/src/voice.rs`
- failure: the two defaults could drift apart.
- source: smell 2 (should)
- ruling: dropped. AC5 and design step 3 pin the `?? true` for a saved value that is missing.

## Correctness

No findings. `cargo test --lib session::`: 210 passed, 0 failed, 30 s. The reviewer checked:

- the lock order;
- the reader against the release;
- Esc, discard and a second press;
- the pinned model against downloads, deletes, the unload timer and meeting chunks;
- stored data compatibility;
- the `dictation-lines` event, which goes to the pill window only.

One residual, not a finding: the unload timer checks `pins` and drops the lock before it takes `transcriber`, as it already does for `recording`. A press in that gap leads to a reload, not lost audio.

## Manual checks

- AC6: waiting for the owner.
