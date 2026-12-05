# Design

The write-up of a meeting walks each track in windows. For each window it finds the speech, and the pieces that are final go to the transcriber at once, while the later windows are still to be checked ([Q10](questions.md), [Q17](questions.md)). The pieces are speech ranges instead of the whole track. Everything after that (the cuts, `endpoint.json`, the time of each line) works on positions in the track, as today.

The pieces are the same ones that checking a whole track first would give. Only the order of the work changes, so a Retry finds its kept chunks (AC12).

The job writes one new Rust file, changes `write_up` and `upload`, adds two resource files and changes one line of the meeting page. It adds no dependency: `whisper-rs` 0.16 is already in `src-tauri/Cargo.toml`.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/resources/ggml-silero-v5.1.2.bin` | New. The VAD model, committed to the repo. | AC22, AC23, AC26 |
| `src-tauri/resources/silero-vad-LICENSE.txt` | New. Silero VAD's MIT licence notice. | AC46 |
| `src-tauri/tauri.conf.json` | Two entries in `bundle.resources`. | AC26, AC46 |
| `src-tauri/src/vad.rs` | New. The real speech check on one window of audio. | AC21 to AC25 |
| `src-tauri/src/meeting.rs` | The speech check as a method of the `Stt` trait; a function that turns one stretch of a track into speech pieces; `write_up` and `upload` work window by window; the minimum piece length; the note; `sent_ms`; the compile-time assert. | AC1 to AC20, AC27, AC28, AC31 to AC33, AC35 to AC42 |
| `src-tauri/src/meeting_session.rs` | `Mac` calls `vad.rs` for the speech check. | AC21 |
| `src/lib/meetings.ts` | `sent_ms?: number` on the `stt` type of `Page`, and a function that makes the minutes text. | AC29 to AC31, AC43 to AC45 |
| `src/lib/Meeting.svelte` | The minutes in the `Transcribed by` line (line 612). | AC29 to AC31 |
| `tests/meeting.spec.ts` or `tests/meetings.spec.ts` | UI tests for AC29 to AC31, in the file that mocks a meeting page. | AC29 to AC31 |
| `tests/meetings.node-test.mjs` | Unit tests of the minutes text. | AC43 to AC45 |
| `README.md` | One line, as AC34 says. Meeting notes are under *Planned* today: put the line where meeting notes are described, and move nothing else. | AC34 |
| `docs/wiki/product/stories/03-models.md`, `05-meeting-capture.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | AC34 |

Not changed: `storage.rs` (no migration), `ai.rs`, `echo.rs`, `speakers.rs`, the `Kept` and `KeptChunk` types, the Models list, Settings, `GLOSSARY.md`, the ADRs.

## Rules for the builder

- **The speech check is a port.** Add it to the `Stt` trait in `meeting.rs` as a method with a default body that says the whole window is speech:

  ```rust
  /// The stretches of `audio` (one window, 16 kHz mono) that hold speech, as sample ranges. Err says why it couldn't tell.
  fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> { Ok(vec![(0, audio.len())]) }
  ```

  The tests in `meeting.rs` and `meeting_session.rs` use tones and constant samples, which are not speech. With the default body, every existing fake keeps its behaviour and the existing tests stay as they are. One exception: an existing test whose track has a run shorter than the minimum piece length loses that run. Make that test's audio longer, and name each test you changed this way in `build.md`. Only `Mac` (`meeting_session.rs`) overrides it, with the real check. The new tests use a fake that returns the ranges the test gives it, or an error. `write_up` already receives `stt: &dyn Stt`, so no signature changes.
- **Positions, not copies.** A piece is `(who, from, to, private)` in samples of its track, as today. Never build a new track from the speech. This is what keeps the line times and `endpoint.json` right.
- **A failed check means speech.** When `speech` returns `Err` for a window, treat all of that window as speech and keep the first reason for the note. Never drop audio on an error: the minimum piece length does not apply to a piece that holds audio of a failed window (AC37).
- **The same pieces in any order of work.** What is final after a window must be exactly what joining and padding all the windows' ranges together gives. Never let the pipeline change where a piece starts or ends.
- **Keep the `QUIET` rule.** A piece whose samples are all below `QUIET` is still skipped. With a failed check this gives the behaviour of today (AC15, AC16).
- **Locks.** The VAD context sits behind one `Mutex`. Hold it only for the call into `whisper-rs`. Never hold it, or the database lock, while calling code that takes the other (`AGENTS.md`, *Tests*).
- **Compatibility.** `sent_ms` is one more key in the JSON that `write_up` builds with `serde_json::json!`. Rust reads the record back as a `serde_json::Value`, so an old record with no `sent_ms` loads as before. If you turn the record into a struct, the field gets `#[serde(default)]` and the struct has no `deny_unknown_fields`. `endpoint.json` stays as it is.
- **Open questions.** Q22 is open and non-blocking. Take its recommended option, and record it as `format.md` says (*`questions.md`*, *Rounds*).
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

Add `src-tauri/resources/silero-vad-LICENSE.txt` with Silero VAD's MIT licence text, and list it in `bundle.resources` the same way (`"resources/silero-vad-LICENSE.txt": "silero-vad-LICENSE.txt"`). Before you copy the text, check the licence on the model's Hugging Face page (`ggml-org/whisper-vad`) and on `snakers4/silero-vad` (Q12, AC46). If either one is not MIT, stop and report it.

### 2. `vad.rs`: the real check

One public function, for example `pub fn speech(model: &Path, audio: &[f32]) -> Result<Vec<(usize, usize)>, String>`.

- It loads `WhisperVadContext::new(path, WhisperVadContextParams::new())` on first use. The default parameters run the VAD on the CPU (`use_gpu: false`): keep that, so the same audio gives the same ranges on every try (AC12). It keeps the context in a `static` behind a `Mutex`. A failed load is not kept: the next call tries again. The error text names the file (AC21).
- It calls `segments_from_samples` with a `WhisperVadParams` that has the threshold (0.4) and the minimum speech (250 ms) of Q7. Leave the VAD's own padding and minimum silence at their defaults: Myna pads and joins in step 3, where a fake can test it.
- `whisper-rs` documents the segment times as centiseconds (`whisper_vad.rs`: "in centiseconds (10s of milliseconds)"). So a sample position is `time × 160` at 16 kHz. AC22 proves it. If AC22 fails, fix the unit; don't loosen the test.
- Clamp each range to `0..audio.len()` and drop empty ones.
- The model's path follows the pattern of `addon_folder` in `lib.rs`: in a debug build `env!("CARGO_MANIFEST_DIR")` joined with `resources/ggml-silero-v5.1.2.bin`, else `resource_dir()` joined with `ggml-silero-v5.1.2.bin`. `Mac` has the app handle for this.

Tests in `vad.rs` use the file under `CARGO_MANIFEST_DIR` (AC21 to AC23), and the `#[ignore]` test for AC25: one window of 4 minutes built by repeating `two-speakers.wav` with silence between, timed with `Instant`. Run it with `cargo test --release --manifest-path src-tauri/Cargo.toml -- --ignored <name>` and a time limit, and write the command and the time in `build.md`. There is no limit to pass (Q10). Don't turn the GPU on to make it faster (Q15).

### 3. `meeting.rs`: from a stretch of a track to speech pieces, window by window

Named constants beside `CHUNK` and `QUIET`, each with a doc comment: the join gap (2 s), the padding (300 ms), the minimum piece length (0.9 s, Q16 and Q25) and the window overlap (1 s). The window is as long as the chunk length (`self.chunk`: 4 minutes in the app, so one `f32` window is about 15 MB; a test that sets a short `chunk` gets short windows). The threshold and the minimum speech are constants in `vad.rs`.

A small type that walks one stretch, for example `struct Spoken` with a method `next(&mut self, stt: &dyn Stt, samples: &[i16]) -> Option<Vec<(usize, usize)>>`. Each call checks one window and returns the parts that became final, as positions in the stretch. It keeps the reason of the first failed window.

1. Each window starts one overlap before the end of the last one, so a short word on a border is whole in one of them (AC14). Convert only the window to `f32` (AC11).
2. Call `stt.speech(&window)`. On `Err`, the range is the whole window, the reason is kept, and the range is marked as failed.
3. Move the ranges to positions in the stretch and add them to the ranges held from the windows before. Join the ranges that overlap or have a gap under 2 s (AC6, AC14).
4. A joined range is **final** when no later window can change it: it ends at least the join gap plus the overlap before the end of the window just checked, or the stretch has no more windows. The last range, when it ends later than that, is **held** for the next window.
5. For each final range, in this order: widen it by the padding; cut it at the ends of the stretch (AC7, AC8); drop it when it is shorter than the minimum piece length and holds no audio of a failed window (AC35 to AC37). The join comes before the padding, because joining padded ranges would join gaps of up to 2.6 s (Q13).
6. A held range can grow over many windows (one person talking, or a check that fails on every window). So that it does not wait for its end, give up its full chunks early: once the held range, padded at its start, is longer than the chunk length, `cuts` on what is held returns more than one part, and every part but the last is final. `cuts` works from the start and reads only the samples before each cut, so these are the same chunks that cutting the whole piece at once gives (AC9, AC15, AC40). The rest stays held, and it is not padded or measured against the minimum again at its start.

A stretch with no samples (a missing Them track, an empty run) gets no call to `stt.speech` and gives no piece and no reason (Q14).

The joining, the padding and the minimum are a pure function of ranges and a length. Test it alone, as `runs` and `cuts` are tested. Test the walk with a fake check: the final parts of all calls together equal what the pure function gives for all the ranges at once.

### 4. `write_up`

Today `write_up` builds all `pieces`, then loops over them, then uploads `todo`. Now one loop does the three things per window:

```
for each track (Me, Them):
    for (a, b, private) in runs(…):
        for each window of s[a..b]:                       // step 3
            for each final part (x, y):
                for each chunk of cuts(&s[a + x..a + y], self.chunk):   // (who, from, to, private), as today
                    all below QUIET          → skip
                    found in kept.chunks     → use it (Retry)
                    for the Endpoint         → hand it to the upload workers now
                    else                     → stt.transcribe now, on this thread
            progress(…)
wait for the uploads, write endpoint.json, then go on as today
```

- `runs` still comes first, so a speech piece never crosses the border of a possibly-muted stretch, and the padding stops at it (AC4, AC8).
- This runs for both tracks and for every transcriber: Local, Endpoint and Unavailable (AC2, AC3).
- The rules for one chunk are the ones of today's loop: private or `local` goes to the Local model, a kept chunk is used, the rest goes to the Endpoint. Only when they run changes.
- **The uploads (Q22, recommended option).** Change `upload` so that its `PARALLEL` workers take chunks from a queue instead of a finished list: wrap the loop above in the `std::thread::scope`, let the workers read `(index, who, from, to)` from a channel behind a `Mutex`, and let this thread feed the channel as windows become final. The workers send `(index, result)` back as today; this thread reads the results between windows (`try_recv`) and all of them after the last window. The retries and the backoff stay as they are. The step text of the AI log (`chunk i/n`) can no longer name `n`: write `chunk i`. Hold no lock while calling `stt.speech`, `stt.transcribe` or `e.send`.
- **A failed chunk does not stop the others.** Every Endpoint chunk of the meeting is tried, as today, and the failure text stays `Transcription incomplete (<done> of <all>): <why>`, where `<all>` counts every Endpoint chunk of the meeting. The existing tests of this text stay as they are.
- **An error of the Local model.** Today `stt.transcribe(…)?` returns before anything is uploaded. Now chunks may be uploaded already. On this error: feed no more chunks, let the workers finish what they hold, write `endpoint.json`, and then return the error (AC41). `endpoint.json` is written at one place, before any return that follows an upload.
- With no speech on a track, the track gives no chunk. Check that the rest of `write_up` holds with zero chunks (AC10).
- The same audio and the same ranges give the same chunks, so the lookup in `kept.chunks` by `(who, from, to)` still finds them on a Retry (AC12). An old `endpoint.json` has other positions: its chunks are not found, and the new ones are sent (AC13, Q4). When the check fails on one try and works on the next, the chunks differ and the kept ones are not found: they are sent again, which Q11 accepts.
- **Progress.** The number of chunks is not known at the start, so `steps = pieces.len() + 1` goes. Count audio instead: after each window, and as each upload ends, report `0.95 × dealt / all`, where `all` is the samples of both tracks and `dealt` is the samples of the windows checked minus the samples of the chunks that still wait for the Endpoint. Never report a value lower than the last one. The step for the voices reports 0.95. With no audio at all, report 0 (AC42, Q19).
- **The note.** Keep the first reason from any stretch. `note` is built new in each write-up, so add `Silence wasn't skipped: <reason>` to it once, joined to a note about voices with ` · `, before `echo_note` adds its part (AC15 to AC20). Check that `echo_note` keeps the part: it drops only the parts that start with its own words.
- **`sent_ms`.** Where `stt_record` is built: the sum of `to - from` over the `used` chunks of `kept`, in ms (`× 1000 / RATE`). Add it to the JSON as `"sent_ms"` (AC28).
- **The assert.** Beside `CHUNK`:

  ```rust
  // OpenRouter refuses a multipart upload over 25 MB; a chunk goes up as one 16-bit WAV.
  const _: () = assert!(44 + CHUNK * 2 <= 25_000_000);
  ```

  Update the doc comment of `QUIET`: it is now the fallback and a last guard, not the speech test.

### 5. The meeting page

- `src/lib/meetings.ts`: add `sent_ms?: number` to `Page["stt"]`, and a small exported function that takes `sent_ms` and `duration_ms` and returns the minutes text, or nothing when there is no `sent_ms`. Unit-test it in `tests/meetings.node-test.mjs`, which already tests the helpers of this file (AC43 to AC45).
- The text is `<n> of <m> min sent` (Q8, Q9): `n` from `sent_ms`, `m` from `2 × duration_ms`. Each number is `Math.round(ms / 60000)`, and `<1` for an amount above zero and under one minute. `m` is always in minutes: don't use `length`, which turns 240 minutes into hours. When `duration_ms` is null, the text is `<n> min sent`. A write-up always sets `duration_ms`, so this form is only a guard.
- `src/lib/Meeting.svelte`, line 612: put the text between the provider and the cost. With no text, the line is as today (AC29).
- UI tests (AC29, AC31) and the two screenshots for AC30 (`meeting-stt-sent-light.png`, `meeting-stt-sent-dark.png` in `exhibits/`).

### 6. Docs

`README.md` and the two wiki pages (AC34). On this branch both wiki pages still hold the not-filled marker; `main` filled them in #467. Bring the branch up to `main` first. A page that has no marker gets the entries under its `## How it works today`, `### Requirements` and `### Decisions`. A page that still has the marker gets the entries, and the `###` headings they need, below the marker, and the marker stays (`docs/wiki/README.md`, *Page format*).

### 7. Gate

Run the gate of `.claude/factory/config.md`. The diff touches `src/`, so the UI tests run. Rust tests run with a time limit.

## Tests to write

| Test | Where | Criteria |
|---|---|---|
| Joining, padding and the minimum length of ranges | `meeting.rs`, pure | AC6, AC7, AC35 to AC37 |
| Windows, the border, and final parts equal to the pure function | `meeting.rs`, fake check that reports speech by position | AC11 (by reading), AC14, AC17 |
| Write-up with an Endpoint (the existing fake HTTP server, `uploaded()`) | `meeting.rs` | AC1, AC2, AC4, AC5, AC8, AC9, AC10, AC12, AC13, AC15, AC28, AC35 |
| Write-up with the Local model (the `Count` fake) | `meeting.rs` | AC3, AC16, AC31, AC36 |
| The order of work: a fake check that records when it is called, or waits (5 s at most, then fails the test) until the fake server has a request | `meeting.rs` | AC38 to AC42 |
| The note | `meeting.rs` | AC15 to AC20 |
| The real model | `vad.rs` | AC21, AC22, AC23, AC25 (`#[ignore]`) |
| The resources | `vad.rs` or `lib.rs` | AC26, AC46 |
| The minutes text | `tests/meetings.node-test.mjs` | AC43 to AC45 |
| The minutes line | Playwright | AC29, AC30, AC31 |
