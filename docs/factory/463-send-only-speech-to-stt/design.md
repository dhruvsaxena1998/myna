# Design

The write-up of a meeting gets one new step before it cuts the tracks: find the speech. The pieces that go on are the speech ranges instead of the whole track. Everything after that step (the cuts, the uploads, `endpoint.json`, the time of each line) works on positions in the track, as today, so it does not change.

The job writes one new Rust file, changes `write_up`, adds one resource file and changes one line of the meeting page. It adds no dependency: `whisper-rs` 0.16 is already in `src-tauri/Cargo.toml`.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/resources/ggml-silero-v5.1.2.bin` | New. The VAD model, committed to the repo. | AC22, AC23, AC26 |
| `src-tauri/tauri.conf.json` | One entry in `bundle.resources`. | AC26 |
| `src-tauri/src/vad.rs` | New. The real speech check on one window of audio. | AC21 to AC25 |
| `src-tauri/src/meeting.rs` | The speech check as a method of the `Stt` trait; a function that turns one stretch of a track into speech pieces; `write_up` uses it; the note; `sent_ms`; the compile-time assert. | AC1 to AC20, AC27, AC28, AC31 to AC33 |
| `src-tauri/src/meeting_session.rs` | `Mac` calls `vad.rs` for the speech check. | AC21 |
| `src/lib/meetings.ts` | `sent_ms?: number` on the `stt` type of `Page`, and a function that makes the minutes text. | AC29 to AC31 |
| `src/lib/Meeting.svelte` | The minutes in the `Transcribed by` line (line 612). | AC29 to AC31 |
| `tests/meeting.spec.ts` or `tests/meetings.spec.ts` | UI tests for AC29 to AC31, in the file that already mocks a meeting page with an `stt` record. | AC29 to AC31 |
| `README.md` | One line, as AC34 says. Meeting notes are under *Planned* today: put the line where meeting notes are described, and move nothing else. | AC34 |
| `docs/wiki/product/stories/03-models.md`, `05-meeting-capture.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | AC34 |

Not changed: `storage.rs` (no migration), `ai.rs`, `echo.rs`, `speakers.rs`, the `Kept` and `KeptChunk` types, the Models list, Settings, `GLOSSARY.md`, the ADRs.

## Rules for the builder

- **The speech check is a port.** Add it to the `Stt` trait in `meeting.rs` as a method with a default body that says the whole window is speech:

  ```rust
  /// The stretches of `audio` (one window, 16 kHz mono) that hold speech, as sample ranges. Err says why it couldn't tell.
  fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> { Ok(vec![(0, audio.len())]) }
  ```

  The tests in `meeting.rs` and `meeting_session.rs` use tones and constant samples, which are not speech. With the default body, every existing fake keeps its behaviour and the existing tests stay as they are. Only `Mac` (`meeting_session.rs`) overrides it, with the real check. The new tests use a fake that returns the ranges the test gives it, or an error. `write_up` already receives `stt: &dyn Stt`, so no signature changes.
- **Positions, not copies.** A piece is `(who, from, to, private)` in samples of its track, as today. Never build a new track from the speech. This is what keeps the line times and `endpoint.json` right.
- **A failed check means speech.** When `speech` returns `Err` for a window, treat all of that window as speech and keep the first reason for the note. Never drop audio on an error.
- **Keep the `QUIET` rule.** A piece whose samples are all below `QUIET` is still skipped. With a failed check this gives the behaviour of today (AC15, AC16).
- **Locks.** The VAD context sits behind one `Mutex`. Hold it only for the call into `whisper-rs`. Never hold it, or the database lock, while calling code that takes the other (`AGENTS.md`, *Tests*).
- **Compatibility.** `sent_ms` is one more key in the JSON that `write_up` builds with `serde_json::json!`. Rust reads the record back as a `serde_json::Value`, so an old record with no `sent_ms` loads as before. If you turn the record into a struct, the field gets `#[serde(default)]` and the struct has no `deny_unknown_fields`. `endpoint.json` stays as it is.
- **Open questions.** Q8, Q9, Q10 and Q12 are non-blocking. Take the recommended option of each one that is still open, and record it as `format.md` says (*`questions.md`*, *Rounds*). Q11 is blocking: the build starts after its answer.
- Code follows `CODE_STANDARDS.md`. Keep the file's style: short functions with a doc comment that says what, and a `shortcut:` comment where you take one.

## Order of steps

### 1. The model file

Download `ggml-silero-v5.1.2.bin` from the Hugging Face repo `ggml-org/whisper-vad` (`https://huggingface.co/ggml-org/whisper-vad/resolve/main/ggml-silero-v5.1.2.bin`) to `src-tauri/resources/`. Check that it is under 1 MB and that `.gitignore` does not hide it. Add it to `bundle.resources` in `src-tauri/tauri.conf.json`, beside the `extension` entry:

```json
"resources": {
  "../extension": "extension",
  "resources/ggml-silero-v5.1.2.bin": "ggml-silero-v5.1.2.bin"
}
```

Record the file's SHA-256 in `build.md`.

### 2. `vad.rs`: the real check

One public function, for example `pub fn speech(model: &Path, audio: &[f32]) -> Result<Vec<(usize, usize)>, String>`.

- It loads `WhisperVadContext::new(path, WhisperVadContextParams::new())` on first use. The default parameters run the VAD on the CPU (`use_gpu: false`): keep that, so the same audio gives the same ranges on every try (AC12). It keeps the context in a `static` behind a `Mutex`. A failed load is not kept: the next call tries again. The error text names the file (AC21).
- It calls `segments_from_samples` with a `WhisperVadParams` that has the threshold (0.4) and the minimum speech (250 ms) of Q7. Leave the VAD's own padding and minimum silence at their defaults: Myna pads and joins in step 3, where a fake can test it.
- `whisper-rs` documents the segment times as centiseconds (`whisper_vad.rs`: "in centiseconds (10s of milliseconds)"). So a sample position is `time × 160` at 16 kHz. AC22 proves it. If AC22 fails, fix the unit; don't loosen the test.
- Clamp each range to `0..audio.len()` and drop empty ones.
- The model's path follows the pattern of `addon_folder` in `lib.rs`: in a debug build `env!("CARGO_MANIFEST_DIR")` joined with `resources/ggml-silero-v5.1.2.bin`, else `resource_dir()` joined with `ggml-silero-v5.1.2.bin`. `Mac` has the app handle for this.

Tests in `vad.rs` use the file under `CARGO_MANIFEST_DIR` (AC21 to AC23), and the `#[ignore]` test for AC25: 2 hours built by repeating `two-speakers.wav` with silence between, timed with `Instant`. Run it with `cargo test --release --manifest-path src-tauri/Cargo.toml -- --ignored <name>` and a time limit, and write the time in `build.md`. If the time is over the limit of Q10, stop and report it in `build.md`: don't change the design to get under it.

### 3. `meeting.rs`: from a stretch of a track to speech pieces

Named constants beside `CHUNK` and `QUIET`, each with a doc comment: the join gap (2 s), the padding (300 ms), the window (4 minutes, so one `f32` window is about 15 MB) and the window overlap (1 s). The threshold and the minimum speech are constants in `vad.rs`.

A function, for example `fn spoken(stt: &dyn Stt, samples: &[i16]) -> (Vec<(usize, usize)>, Option<String>)`, that returns the speech pieces of one stretch and the reason of the first failed window:

1. Walk the stretch in windows. Each window starts one overlap before the end of the last one, so a short word on a border is whole in one of them (AC14). Convert only the window to `f32` (AC11).
2. Call `stt.speech(&window)`. On `Err`, the range is the whole window, and the reason is kept.
3. Move the ranges to positions in the stretch and sort them. Then, in this order: join the ranges that overlap or have a gap under 2 s (AC6, AC14); widen each joined range by the padding; cut it at the ends of the stretch (AC7, AC8). The join comes before the padding, because joining padded ranges would join gaps of up to 2.6 s.

A stretch with no samples (a missing Them track, an empty run) gets no call to `stt.speech` and gives no piece and no reason.

The joining and padding is a pure function of ranges and a length. Test it alone, as `runs` and `cuts` are tested.

### 4. `write_up`

In the loop that builds `pieces`, between `runs` and `cuts`:

```
for (a, b, private) in runs(…) {
    for (x, y) in spoken(stt, &s[a..b]) {
        pieces.extend(cuts(&s[a + x..a + y], self.chunk) … (who, a + x + …, a + x + …, private))
    }
}
```

- `runs` still comes first, so a speech piece never crosses the border of a possibly-muted stretch, and the padding stops at it (AC4, AC8).
- This runs for both tracks and for every transcriber: Local, Endpoint and Unavailable (AC2, AC3).
- With no speech on a track, the track gives no piece. Check that the progress maths (`steps = pieces.len() + 1`) and the rest of `write_up` hold with zero pieces (AC10).
- The same audio and the same ranges give the same pieces, so the lookup in `kept.chunks` by `(who, from, to)` still finds them on a Retry (AC12). An old `endpoint.json` has other positions: its chunks are not found, and the new pieces are sent (AC13, Q4). When the check fails on one try and works on the next, the pieces differ and the kept chunks are not found: what Myna does then is [Q11](questions.md), which is open and blocking.
- **The note.** Keep the first reason from any stretch. `note` is built new in each write-up, so add `Silence wasn't skipped: <reason>` to it once, joined to a note about voices with ` · `, before `echo_note` adds its part (AC15 to AC20). Check that `echo_note` keeps the part: it drops only the parts that start with its own words.
- **`sent_ms`.** Where `stt_record` is built: the sum of `to - from` over the `used` chunks of `kept`, in ms (`× 1000 / RATE`). Add it to the JSON as `"sent_ms"` (AC28).
- **The assert.** Beside `CHUNK`:

  ```rust
  // OpenRouter refuses a multipart upload over 25 MB; a chunk goes up as one 16-bit WAV.
  const _: () = assert!(44 + CHUNK * 2 <= 25_000_000);
  ```

  Update the doc comment of `QUIET`: it is now the fallback and a last guard, not the speech test.

### 5. The meeting page

- `src/lib/meetings.ts`: add `sent_ms?: number` to `Page["stt"]`, and a small exported function that returns the minutes text or nothing (no `sent_ms`). Unit-test it in `tests/meetings.node-test.mjs` if that file tests such helpers.
- `src/lib/Meeting.svelte`, line 612: put the text between the provider and the cost (Q8, option a). With Q9's recommended option the text is `<n> of <m> min sent`: `n` from `sent_ms`, `m` from `2 × duration_ms`, both rounded to whole minutes, and `<1` for an amount above zero and under one minute. When `duration_ms` is null, show `<n> min sent`.
- UI tests (AC29, AC31) and the two screenshots for AC30 (`meeting-stt-sent-light.png`, `meeting-stt-sent-dark.png` in `exhibits/`).

### 6. Docs

`README.md` and the two wiki pages (AC34). Both wiki pages still hold the not-filled marker: add the entries, and the `###` headings they need, below the marker, and leave the marker in place (`docs/wiki/README.md`, *Page format*).

### 7. Gate

Run the gate of `.claude/factory/config.md`. The diff touches `src/`, so the UI tests run. Rust tests run with a time limit.

## Tests to write

| Test | Where | Criteria |
|---|---|---|
| Joining and padding of ranges | `meeting.rs`, pure | AC6, AC7 |
| Windows and the border | `meeting.rs`, fake check that reports speech by position | AC11 (by reading), AC14, AC17 |
| Write-up with an Endpoint (the existing fake HTTP server, `uploaded()`) | `meeting.rs` | AC1, AC2, AC4, AC5, AC8, AC9, AC10, AC12, AC13, AC15, AC28 |
| Write-up with the Local model (the `Count` fake) | `meeting.rs` | AC3, AC16, AC31 |
| The note | `meeting.rs` | AC15 to AC20 |
| The real model | `vad.rs` | AC21, AC22, AC23, AC25 (`#[ignore]`) |
| The resource | `vad.rs` or `lib.rs` | AC26 |
| The minutes line | Playwright | AC29, AC30, AC31 |
