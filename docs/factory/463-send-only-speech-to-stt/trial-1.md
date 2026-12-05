## Tier

High. Target: `b127b44..HEAD` on `factory/463-send-only-speech-to-stt`.

Rows matched (`.claude/skills/trial/risk.md`):

- **High, Concurrency:** `meeting.rs` adds an upload queue: `let (jobs, queue) = channel::<(usize, usize, &'a [i16])>();`, `let queue = Mutex::new(queue);` and `queue.lock().unwrap().recv()` in the upload threads. The change is in the meeting write-up.
- **High, Stored data:** `meeting.rs` writes a new field in the saved `stt` record: `serde_json::json!({ ..., "sent_ms": sent_ms })`.
- **Medium, Background work:** a new model (`vad.rs`, `ggml-silero-v5.1.2.bin`) is loaded during the write-up.

Panel: correctness, compatibility, architecture, security, evidence, ui and ux (the diff touches `src/lib/Meeting.svelte`), standards (`CODE_STANDARDS.md` has rules R1 to R9).

## Testimony

### Author witness

The builder's oath: `build.md`, *Round 1*, `### Oath`.

### Fresh witness

1. **Architecture.** Entry `Meetings::transcribe` (meeting.rs ~1092) takes the `self.job` lock and calls `write_up`. Before: `write_up` built 4-min `pieces` from both whole tracks (`runs` + `cuts`), transcribed or reused each, skipped all-`QUIET` chunks, then sent all `todo` chunks through `upload`. After: for each track and each `runs` stretch, a `Spoken` walker (`Spoken::next`) turns one window into `f32` (`CHUNK` + 1 s `OVERLAP`) and calls `Stt::speech`; on error the window counts as speech, flagged `failed`. Ranges closer than `JOIN` merge (`join`) and stay in `held` until no later window can change them, then `piece` pads them by `PAD` (300 ms) and drops pieces under `MIN_PIECE` unless `failed`. A long piece gives up its full `cuts` chunks early (`from`). Each part goes through `cuts` and the `QUIET` guard, then is reused from `endpoint.json`, queued to the Endpoint, or sent to `stt.transcribe` inline. `upload` became `uploading`: `std::thread::scope` runs `PARALLEL` workers pulling `(index, n, samples)` from an mpsc channel behind `Mutex<Receiver>`, calling `send` (same retries), returning `(index, Answer)`; the write-up drains with `try_iter` between windows and `recv` after the walk, also after a Local model error. Answers are sorted by index into `got`. `endpoint.json` is written if `sent > 0`. `stt` gains `sent_ms` (sum of `to - from` over used chunks). The first check failure gives the note `Silence wasn't skipped: <why>`, joined with ` · `. `Mac::speech` (meeting_session.rs:382) calls `vad::speech(vad::model_path(resource_dir))`; `vad.rs` keeps a static `Mutex<Option<(PathBuf, WhisperVadContext)>>`, loaded lazily, a failed load not cached; centiseconds to samples (`PER_CS` = 160). The trait default `speech` returns the whole window. Model and licence bundled via `bundle.resources`. Frontend: `meetings.ts` adds `sentText` and `Page.stt.sent_ms?`; `Meeting.svelte` joins the line with `.filter(Boolean).join(" · ")`.
2. **Why this approach.** From questions.md and design.md: Q22 (a) queue over (b) one window at a time; Q4/Q11 (a) accept resends over (b) storing first-try pieces; Q2 bundled model; Q6 no setting; Q8/Q9 minutes against both tracks; window-by-window checking gets the first chunk out sooner and avoids a whole-track `f32` copy (Q10/Q17, AC11). Don't know which other VAD libraries were considered.
3. **Assumptions.** whisper-rs VAD times are centiseconds (AC22 tests it). `WhisperVadContextParams::new()` runs on the CPU and is deterministic although the crate is built with `metal`: don't know if that default is really CPU; if not, a Retry may resend chunks. Threshold 0.4 and 250 ms catch quiet or short speech; if not, words are lost silently, with no fallback. `cuts` decides each cut only from samples before it (holds for today's `cuts`, meeting.rs:667). `resource_dir()` holds the `.bin` in a release bundle; if not, every window falls back with the note. In debug builds the path is `CARGO_MANIFEST_DIR`, so a debug binary run away from the source tree falls back. The trait default `speech` treats everything as speech with `failed=false`, so an `Stt` that doesn't override it (test fakes such as `Scripted`) loses tracks under 1 s to `MIN_PIECE`. Old `endpoint.json` positions are resent after the update (Q4).
4. **Races and failure.** Workers and the write-up thread overlap; the queue lock is held only during `recv`; the VAD mutex is held during inference, but write-ups are serialised by `self.job`. `report` computes `checked - waiting` on `usize`: no underflow if sent chunks are disjoint and inside checked audio, which the drain rule `r.1+JOIN+OVERLAP <= end` seems to ensure. Not proven. Local model error: the write-up waits for every queued answer, saves `endpoint.json`, returns the error (AC41). A worker panic propagates through `thread::scope`. Crash or quit: `endpoint.json` is written only at the end, as before. Older builds read `stt` as `serde_json::Value`; `Kept`/`KeptChunk` unchanged; no migration.
5. **Proof.** Not run. `cargo test` with the new tests listed by AC in `vad.rs` (AC21, AC22, AC23, AC26/AC46) and `meeting.rs` (AC1 to AC20, AC28, AC31, AC33, AC35 to AC42, AC47); the ignored release timing test for AC25; `pnpm test:unit` (4 `sentText` tests); Playwright in `tests/meetings.spec.ts` (AC29 to AC31); `pnpm check` and clippy. App step: write up a long, mostly silent meeting with an Endpoint; the line reads `Transcribed by <model> · <provider> · n of m min sent · <cost>` with n much smaller than m.
6. **Blast radius.** `Stt` trait gained a defaulted method (impls `Mac`, `Scripted`, `Count`, `Script`, `Ears`). `upload` removed; `uploading` and `send` have one caller. AI log step text `chunk i/n` → `chunk n`. Progress values are now a fraction of audio dealt with, capped at 0.95 before diarization. `ai::tests::request` is `pub(crate)`. A static VAD context lives for the process. The bundle grows by ~885 KB plus the licence (signing and packaging). `meeting.stt` gains `sent_ms`. Diarization and echo still read whole tracks. Frontend: `Page` type in `meetings.ts` and the line in `Meeting.svelte`.
7. **Not tested.** VAD accuracy on real meetings (noise, typing, quiet or accented speech). CPU determinism under the `metal` build, and so whether a Retry really reuses chunks with the real model (retry tests use a fake check). `model_path` in a packaged release build. Real OpenRouter uploads and the 25 MB limit at runtime. Memory and time on multi-hour meetings. `pnpm tauri dev` against the Myna Dev folder. Crash or quit during a write-up. Older builds opening this build's data (argued, not run). Whether each test asserts exactly what its AC promises.

## Leads

- **Q1 Architecture:** agree.
- **Q2 Why:** agree.
- **Q3 Assumptions:**
  - L1: the author says the VAD runs on the CPU and is deterministic; the fresh witness doesn't know whether `WhisperVadContextParams::new()` is CPU when whisper-rs is built with `metal`. If not, Retries resend chunks.
  - L2: the trait's default `speech` treats all audio as speech with `failed=false`, so `MIN_PIECE` drops a track under 1 s for any `Stt` that doesn't override it. The author doesn't mention this.
  - L3: a VAD miss loses words silently, with no fallback and no note (both witnesses).
  - L4: the debug model path is `CARGO_MANIFEST_DIR`; the release path `resource_dir()` is untested (both).
- **Q4 Races:**
  - L5: `checked - waiting` on `usize` in `report` may underflow; the fresh witness calls it not proven. The author doesn't mention it.
  - L6: what a worker panic does to the write-up and to `endpoint.json`. The author doesn't mention it.
- **Q5 Proof:** agree.
- **Q6 Blast radius:** L7: progress values now mean a fraction of audio dealt with, capped at 0.95; the author doesn't list the progress change.
- **Q7 Not tested (both):** L8 real VAD accuracy; L9 release bundle path; L10 multi-hour meetings; L11 very short windows with the real model; L12 real OpenRouter uploads; L13 whether each test asserts what its AC promises.
