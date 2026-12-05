---
tier: high
blocking: [C1, C140, C60]
charges:
  C1: guilty
  C20: guilty
  C21: guilty
  C22: guilty
  C40: guilty
  C41: guilty
  C42: guilty
  C43: guilty
  C60: guilty
  C80: guilty
  C100: guilty
  C101: guilty
  C102: guilty
  C103: acquitted
  C140: guilty
---
## Verdict

High tier. Blocking: C1, C140, C60. C100 changes the spec (Q24, AC48, AC49).

- C1: a panic in one upload worker hangs the write-up forever and keeps the `job` lock.
- C140: the AC42 test can't fail, because `None < Some(_)` is true.
- C60: the bundled VAD model isn't pinned to its SHA-256. The owner ruled that it blocks (Q23).

Not blocking: quality charges C20, C21, C22, C40, C41, C42, C80, C101 and C102 (C80 and C102 are one defect). C43 is architecture debt, filed as an issue. C103 is acquitted.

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

## Charges

### C1: A panic in one upload worker hangs the write-up forever, holding the `job` lock, where the old `upload` ended it
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting.rs:1261 (with 1353-1375)
- evidence: proven by experiment (see result). Reading: a worker that panics in `self.send` drops its `tx` clone without answering its chunk. The write-up then blocks in `while answers.len() < sent && let Ok((i, r)) = back.recv()` (1261) waiting for that answer. `recv` returns `Err` only when every `tx` is gone, but the other `PARALLEL - 1` workers still hold theirs: they sit in `queue.lock().unwrap().recv()` (1363), which returns only when `jobs` is dropped, and `jobs` is dropped only after `work` returns (`drop(jobs)` after `work(&jobs, &back)`). Nothing can move, so the thread never exits and `thread::scope` never gets to pass the panic on. `_one = self.job.lock()` (1093) stays held, so every later `transcribe` and `check_echo` blocks too, and the meeting stays "transcribing" until the app quits. Before the change, workers stopped when `next` ran past `chunks.len()`, so `for (i, r) in rx` ended and `scope` passed the panic on. (A panic on the write-up thread itself does not hang: `drop(jobs)` moves `jobs` into the scope closure, so unwinding drops it and the workers stop.)
- experiment: in a scratch copy, add `if n == 1 { panic!("x") }` at the top of `Meetings::send`. Run an Endpoint write-up that queues 2 or more chunks (e.g. the AC47 or AC39 fixture), with a 60 s limit (Bash `timeout`). Expected: it hangs on this branch. On b127b44, the same injection in `upload`'s worker panics the test and does not hang.
- result: In the Evidence worktree at 4b16ad0, added `if n == 1 { panic!("x") }` at the top of `Meetings::send` and ran the built test binary under a 60 s SIGALRM (`perl -e 'alarm 60; exec @ARGV'`). `both_tracks_are_checked_and_each_sends_only_its_own_speech` (2 chunks) and `an_endpoint_gets_only_the_padded_speech_of_a_noisy_track` (1 chunk) each printed `panicked at src/meeting.rs:1381:21: x` and then hung until killed at 60 s, with no test result. On b127b44, the same injection in `upload`'s worker (`if i == 0 { panic!("x") }`) made `an_endpoint_gets_each_track_in_chunks_and_its_times_are_shifted_by_each_chunks_offset` fail in 0.07 s with `a scoped thread panicked`. Proven: a worker panic now hangs the write-up, even with one chunk queued. Tree restored.

**Rebuttal:**
- rebuttal: no rebuttal. Evidence's experiment shows the hang. Reading agrees: the other workers block in `queue.lock().unwrap().recv()` (src-tauri/src/meeting.rs:1363) until `jobs` is dropped, and the write-up blocks in `back.recv()` (meeting.rs:1261) first.

### C20: The comment that documents the stored shape of `meeting.stt` still lists `{provider, model, off, cost}` and omits the new `sent_ms`
- prosecutor: compatibility
- class: quality
- where: src-tauri/src/storage.rs:56
- evidence: `// meeting.stt: the Endpoint that transcribed it (#45), {provider, model, off, cost} as JSON; NULL is the Local model.` The diff writes `"sent_ms": sent_ms` into that record (src-tauri/src/meeting.rs:1297) and leaves this comment, the one place in storage.rs that records what the column holds, unchanged. The next person who adds to or reads `stt` works from a wrong schema.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal. src-tauri/src/storage.rs:56 still reads `{provider, model, off, cost}`, while meeting.rs:1297 writes `sent_ms`.

### C21: The doc comment on `SttEndpoint::send` still gives the AI-log step as "chunk 3/8", which the diff changed to "chunk n"
- prosecutor: compatibility
- class: quality
- where: src-tauri/src/ai.rs:592
- evidence: `step ("chunk 3/8") is for the AI log`, while meeting.rs:1381 now builds `format!("chunk {n}")`. Nothing parses the step (`AiLog.svelte:92` only joins it into a label, and older log entries keep their old text), so this is a stale comment, not a data break.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal. src-tauri/src/ai.rs:592 still says `("chunk 3/8")`, while `Meetings::send` builds `format!("chunk {n}")`.

### C22: The `Kept` doc comment still promises Retry and Transcribe locally "never resend one", which Q4 and Q11 no longer hold
- prosecutor: compatibility
- class: quality
- where: src-tauri/src/meeting.rs:499
- evidence: `kept in its folder so Retry and Transcribe locally never resend one.` Q4 accepts resends across the update, and Q11 accepts them when the check's failure comes or goes between tries, because chunks are matched by exact `(who, from, to)` (meeting.rs:1233) and the piece positions now depend on the check. The behaviour matches the spec (P4); only the comment overstates the guarantee.
- experiment: none
- precedent: P4

**Rebuttal:**
- rebuttal: no rebuttal. src-tauri/src/meeting.rs:500 (the line has moved by one) still says "never resend one", and spec Q4/Q11 accept resends.

### C40: The `Stt` trait's default `speech` makes the speech check opt-out by omission, and its "all speech" answer is not the old behaviour
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:457
- evidence: The default returns `Ok(vec![(0, audio.len())])` with `failed = false`. `piece` drops any range under `MIN_PIECE` unless it failed, so an `Stt` that doesn't override `speech` loses a stretch under 1 s, which the old build transcribed, and gets no `Silence wasn't skipped` note either. Only the production impl `Mac` (meeting_session.rs:382) and the test fake `Ears` override it. `Scripted`, `Count` and `Script` take the default without saying so. The speech check is also a separate job from transcription. The codebase already gives the separate model job of diarization its own seam (`Voices`), and the speech check is pushed onto `Stt` because a default lets the change skip editing the fakes.
- experiment: Through `write_up`, transcribe a 0.6 s loud mic stretch with `Count` as the `Stt`, on the Local model. Before the change it reached `transcribe`; now it doesn't. Make `speech` a required method (one line in each of the three fakes), or make the default an `Err` so that "no check" takes the fallback path the spec defines (AC15/AC16).
- result: Added a test that writes a 0.6 s loud mic track (`wave(true, 0.6)`, no Them track) and runs `transcribe` with `Count` as the `Stt` on `Transcriber::Local(None)`. On b127b44: `Count` got one call of 9600 samples (0.6 s), test passes. On 4b16ad0: `Count` got no call and the note is `None` (no `Silence wasn't skipped`), test fails. Also checked: with 5 s of zeros on each side (a 10.6 s track) the branch does transcribe it (24800 samples), because the default `speech` returns the whole window and the piece is the whole stretch. So the loss needs a stretch under 1 s (a whole track, or an unmuted run between muted ones). Proven for that case. Only test fakes take the default; `Mac` overrides it.

**Rebuttal:**
- rebuttal: no rebuttal on the design point. This narrows its reach without refuting it: the only `Stt` impl outside tests is `Mac`, and it overrides `speech` (src-tauri/src/meeting_session.rs:382, `grep -rn "impl Stt for" src-tauri/src` lists `Mac` plus the test fakes `Scripted`, `Count`, `Script` and `Ears`). The 0.6 s loss that Evidence proved happens only through test fakes, never in the app.

### C41: The new walk in `write_up` is a five-level nested loop inside an immediately-called closure inside the `uploading` callback, with six shared mutable counters
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1216
- evidence: `write_up` is now 171 lines. Its walk nests `for track`, `for runs`, `loop Spoken::next`, `for parts` and `for cuts`, inside `(|| -> Result<(), String> { ... })()`, inside the `uploading` closure. It mutates `answers, used, sent, waiting, checked, silence, got` and `kept`, and the IIFE exists only so that `?` can return early while the code after it still drains the answers. The per-chunk decision (skip quiet, reuse from `endpoint.json`, queue, transcribe locally) is a self-contained step that is about 20 lines deep at the innermost level, and progress bookkeeping is mixed into it (`waiting -= got[i].2 - got[i].1` appears twice, in the `try_iter` drain and the `recv` drain). Move the per-chunk step into a method, and give the drain one helper that both drains call. That shrinks the walk to the two loops the design describes and leaves the `usize` arithmetic of `checked - waiting` (lead L5) in one place.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal.

### C42: `uploading` spawns `PARALLEL` threads only to echo an unavailable Endpoint's error, and keeps an unreachable `None => break`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1366
- evidence: Workers are spawned only when `e.is_some()` (`0..if e.is_some() { PARALLEL } else { 0 }`), so the worker's `None => break` arm never runs. For `Some(Err(why))` the old code mapped each chunk to `Err(e.clone())` with no threads. Now four threads start, pull from the queue behind a `Mutex` and send back `why.clone()`. Because of that, the `Option<Result<&SttEndpoint, &String>>` parameter makes `uploading` take three cases where one would do: spawn workers only for `Some(Ok)`, and let the walk record the error directly for `Some(Err)`.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal. Workers are spawned only for `e.is_some()`, so the `None => break` arm at meeting.rs:1366 can't run.

### C43: `vad::model_path` repeats `addon_folder`'s rule for where a bundled resource lives (source folder in debug, `resource_dir` in release)
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/vad.rs:21
- evidence: Its own doc comment says "as `addon_folder` in `lib.rs`". lib.rs:770-775 holds the same `cfg!(debug_assertions)` / `CARGO_MANIFEST_DIR` / `resource_dir()` split, and so does `vad.rs`. A third bundled resource would copy it again, and lead L4 (the release path is untested) applies to every copy. Deeper fix: one `resource(app, relative) -> Result<PathBuf, String>` helper in lib.rs that both callers use, tested once.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal. src-tauri/src/vad.rs:21-26 repeats the rule in lib.rs:770-775.

### C60: The bundled VAD model is a third-party binary parsed by whisper.cpp's native loader, and nothing pins its bytes to the SHA-256 that build.md records
- prosecutor: security
- class: security
- where: src-tauri/src/vad.rs:93 (`the_model_and_its_licence_are_bundled` checks only size < 1 MB); src-tauri/src/vad.rs:36 (`WhisperVadContext::new` loads it in-process)
- evidence: `shasum -a 256 src-tauri/resources/ggml-silero-v5.1.2.bin` gives `29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf`, the same as build.md, so today's file matches its source (`ggml-org/whisper-vad`). The boundary: a file from Hugging Face goes into the signed app and is parsed by C/C++ GGML code inside the process that holds the mic, meeting audio and Keychain access. A later commit could swap it (an "update the model" change, or a bad copy) for a crafted GGML file, and no test or load-time check would notice. The size test passes for any file under 1 MB. Severity is low: the file is committed and code-signed, and an attacker with write access to the bundle could swap the binary itself.
- experiment: none. The fix is one assert in the existing test that the file's SHA-256 equals the value in build.md, so any change to the model shows up in a reviewed diff with a failing test.

**Rebuttal:**
- rebuttal: no rebuttal. The prosecutor's own `shasum` shows today's file matches the hash in build.md. Nothing in the code pins it: `the_model_and_its_licence_are_bundled` (src-tauri/src/vad.rs) checks only `len() < 1_000_000`.

### C80: The `Transcribed by` line breaks inside the phrase "34 of 240 min sent", leaving "sent" orphaned at the start of the second line
- prosecutor: ui
- class: quality
- where: src/lib/Meeting.svelte:612 (exhibits meeting-stt-sent-light.png, meeting-stt-sent-dark.png)
- evidence: Both exhibits show line 1 ending "· 34 of 240 min" and line 2 reading "sent · $0.12". The browser breaks at any space, so the one phrase splits across lines and line 2 starts with a verb that has no subject. The wording and placement are pinned by Q8 and Q9 (P4), but where the line breaks isn't: joining the words of each segment with U+00A0 in `sentText`, or putting each `·` segment in a `white-space: nowrap` span, keeps the AC text and makes the break fall only at a `·`. The AC43 to AC45 tests compare strings, so they would need ` `, or a check of the rendered text.
- experiment: In the 400 px transcript panel with the AC30 fixture (whisper-large-v3 · OpenRouter · 34 of 240 min sent · $0.12), screenshot light and dark before and after the nowrap or NBSP fix, and confirm the second line starts with a whole segment ("34 of 240 min sent · $0.12" or "$0.12").
- precedent: P4 (checked: the fix leaves the AC30 wording and the Q8 placement as they are)
- result: Playwright (webkit, 1280 px viewport, transcript panel 368 px wide) on the AC30 fixture, with the rendered lines read back per character through `Range.getBoundingClientRect`. Before, light and dark: line 1 `Transcribed by whisper-large-v3 · OpenRouter · 34 of 240 min `, line 2 `sent · $0.12`. With `sentText` joining its words with U+00A0 (temporary patch, reverted): line 1 `Transcribed by whisper-large-v3 · OpenRouter · `, line 2 `34 of 240 min sent · $0.12`, light and dark. Screenshots: `.scratch/trials/463/exhibits/c80-meeting-stt-{before,after-nbsp}-{light,dark}.png` (the line) and `c80-meeting-stt-page-*.png` (the page). Proven: the break falls inside the phrase today, and the NBSP fix moves it to a `·`.

**Rebuttal:**
- rebuttal: no rebuttal. Evidence's Playwright result shows the line breaking inside "34 of 240 min sent".

### C100: Speech the check misses is lost without a word to the user, and there's no way to get it back
- prosecutor: ux
- class: quality
- where: src-tauri/src/vad.rs:10 (threshold 0.4, 250 ms minimum speech), src-tauri/src/meeting.rs:1218 (only `Spoken` parts are transcribed), src/lib/Meeting.svelte:589
- evidence: no loss reproduced (see result). Reading the code: a window the check runs on returns only its ranges. Audio outside them goes to no model, local or Endpoint (Q1), and there's no note. Transcribe again (Meeting.svelte:604) runs the same check, so a missed sentence stays missed, and Q6 rules out a setting. When the check finds nothing, the page says "Nobody said anything Myna could hear in this meeting.", and the person reads that as true. Before this change the Local model got all non-quiet audio, so quiet speech was at least tried. This is lead L3.
- experiment: run `vad::speech` on `src-tauri/tests/fixtures/two-speakers.wav` turned down by 20 dB and by 30 dB (a far or quiet mic), with a short lone word, and compare the words the Local model writes for the check's pieces with the words it writes for the whole clip. Then confirm that Transcribe again on that meeting, with the Local model picked, gives the same lines.
- precedent: P4. Escalation, not reversal: Q6 ("The fallback in Q3 covers a VAD that fails") only weighs a check that can't run. The owner didn't weigh a check that runs and misses speech, where the cost-saving rule now drops words on the free Local model too, and Transcribe again can't recover them.
- spec-change: yes. For example, Transcribe again with the Local model could skip the check, or the page could say that silence was skipped when it shows "Nobody said anything".
- result: Release build, a throwaway `#[ignore]` test in `meeting::tests`: an `Stt` whose `transcribe` is the downloaded Parakeet TDT v3 and whose `speech` is either `vad::speech` with the bundled model (`check`) or the whole window (`whole`, what the Local model got before). Track: 3 s of zeros, `two-speakers.wav` (9.2 s) at 0, -20, -30, -40 and -45 dB (peaks 29177, 2917, 922, 291, 164), 3 s of zeros, through `Meetings::transcribe` on `Transcriber::Local(None)` with `m.chunk = CHUNK`, then transcribed again. The VAD found speech at 0-1.6, 1.76-4.19 and 4.87-9.05 s. From 0 to -40 dB, `check` and `whole` gave every word of the script (`The quarterly report is ready. Sales grew in every region except the north. Thanks. Let's review the numbers on Monday and plan the next steps.`). At -45 dB, just above the `QUIET` floor of 160: `check` wrote `step` for `steps`, `whole` wrote `record` for `report`. The second write-up gave the same lines as the first every time. Not proven on this fixture: the check lost no words down to -40 dB. Not run: a short lone word (the fixture has no isolated word with known times), and noisy or accented real meetings (L8).

**Rebuttal:**
- rebuttal: Evidence's own experiment (the `- result:` line under C100 in ux.md) did not reproduce the loss. The real VAD went through `Meetings::transcribe` with Parakeet TDT v3 on `two-speakers.wav` at 0, -20, -30, -40 and -45 dB. From 0 to -40 dB, the check path gave every word of the script, the same as transcribing the whole window. At -45 dB, both paths made one wrong word each, and neither path lost words outright. Transcribe again gave the same lines. The thresholds are named constants set to the values chosen in Q7 (src-tauri/src/vad.rs:10-13). What stays unrebutted: a short lone word, and noisy or accented real meetings. Neither was tested.

### C101: The "Silence wasn't skipped" note shows a raw error with a file path and no next step
- prosecutor: ux
- class: quality
- where: src-tauri/src/vad.rs:34, src-tauri/src/vad.rs:36, src-tauri/src/vad.rs:43, src-tauri/src/meeting.rs:1326
- evidence: AC21's test asserts that the reason names the file (`no model at /nowhere/ggml-silero-v5.1.2.bin`). On a real install the meeting page (Meeting.svelte:495) would read `Silence wasn't skipped: no model at /Applications/Myna.app/Contents/Resources/ggml-silero-v5.1.2.bin`, or `Silence wasn't skipped: couldn't load …: <whisper-rs error>`, or `Silence wasn't skipped: the speech check failed: …`. Those are an internal file name and library text. They don't tell the person why the bill is higher or what to do, such as reinstall or Transcribe again. The note also stays on the meeting.
- experiment: make `vad::speech` fail with a missing path and with an unreadable file, write up a meeting, and screenshot the note on the meeting page.
- precedent: P4 checked. Q3 pins only the form `Silence wasn't skipped: <reason>`, and AC15 uses a fake reason, so the wording of the reason is free to change.
- result: A throwaway test in `vad::tests` called `speech` with three bad models. A missing file gives `no model at /Applications/Myna.app/Contents/Resources/ggml-silero-v5.1.2.bin`. A junk file and a real model with mode 000 both give `couldn't load <path>: Whisper returned a null pointer.` Playwright put each note, prefixed `Silence wasn't skipped: `, on the meeting page (light and dark): `.scratch/trials/463/exhibits/c101-note-{missing,unreadable}-{light,dark}.png`. The page shows `Silence wasn't skipped: couldn't load /Applications/Myna.app/Contents/Resources/ggml-silero-v5.1.2.bin: Whisper returned a null pointer.` under the meeting's date, wrapped over two lines, with no next step. Proven.

**Rebuttal:**
- rebuttal: partial. The file path in the reason is what the spec requires: AC21 (spec.md:101) says the error "names the file", and `a_missing_model_is_an_error_that_names_the_file` (src-tauri/src/vad.rs) asserts it. The `Silence wasn't skipped: <reason>` form is pinned by Q3 (spec.md:39). No rebuttal for the missing next step, or for the raw `Whisper returned a null pointer.` text.

### C102: The minutes text wraps in the middle, "34 of 240 min / sent"
- prosecutor: ux
- class: quality
- where: src/lib/Meeting.svelte:612
- evidence: in exhibit meeting-stt-sent-light.png the transcript panel breaks the line between "min" and "sent", so the count is split from what it counts. At the panel's normal width a longer model name (`openai/gpt-4o-transcribe`) would break it in more places.
- experiment: screenshot the page with `model: "openai/gpt-4o-mini-transcribe"` and the panel at its narrowest width, in light and dark.
- result: Playwright at the main window's minWidth (720 px viewport; the panel stays 368 px), model `openai/gpt-4o-mini-transcribe`, light and dark: line 1 `Transcribed by openai/gpt-4o-mini-transcribe · OpenRouter · 34 `, line 2 `of 240 min sent · $0.12`. The number is split from what it counts. With the NBSP patch from C80, line 2 is `34 of 240 min sent · $0.12`. Screenshots: `.scratch/trials/463/exhibits/c102-meeting-stt-720-{before,after-nbsp}-{light,dark}.png`. Proven.

**Rebuttal:**
- rebuttal: no rebuttal. Evidence's Playwright result at a 720 px viewport shows the line breaking between "34" and "of 240 min sent".

### C103: A short meeting reads "<1 of <1 min sent"
- prosecutor: ux
- class: quality
- where: src/lib/meetings.ts:125
- evidence: reading `sentText`: with `sent_ms` 15 000 and `duration_ms` 20 000, both numbers go through `min`, so the result is `<1 of <1 min sent`. That is awkward and tells the person nothing. AC43 pins `<1` only for the amount sent.
- experiment: `sentText(15000, 20000)` in tests/meetings.node-test.mjs.
- result: node: `sentText(15000, 20000)` gives `"<1 of <1 min sent"`. Also `sentText(15000, 29000)` gives `"<1 of <1 min sent"` and `sentText(15000, 31000)` gives `"<1 of 1 min sent"`. Proven: any meeting under 30 s with some audio sent reads `<1 of <1 min sent`.

**Rebuttal:**
- rebuttal: no rebuttal. Node gives `sentText(15000, 20000)` = `"<1 of <1 min sent"`, which follows from `min` in src/lib/meetings.ts:125-128.

### C140: AC42's test can't fail when progress above 0 never arrives before the second window's check
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs, test `the_local_model_gets_a_windows_speech_before_the_next_window_is_checked_and_progress_moves_on`
- evidence: the test compares two `Option`s (`position("progress") < rposition("check")`); `None < Some(_)` is true. Removing the in-loop `report(checked - waiting)` left all of `meeting::tests` green. The same assertion with `.expect(...)` passes on the job's code and goes red under that mutation.
- experiment: none

**Rebuttal:**
- rebuttal: no rebuttal. `Option` ordering makes `None < Some(_)` true, and Evidence's mutation of the test stayed green.

## Rebuttals

### C1
- rebuttal: no rebuttal. Evidence's experiment shows the hang. Reading agrees: the other workers block in `queue.lock().unwrap().recv()` (src-tauri/src/meeting.rs:1363) until `jobs` is dropped, and the write-up blocks in `back.recv()` (meeting.rs:1261) first.

### C20
- rebuttal: no rebuttal. src-tauri/src/storage.rs:56 still reads `{provider, model, off, cost}`, while meeting.rs:1297 writes `sent_ms`.

### C21
- rebuttal: no rebuttal. src-tauri/src/ai.rs:592 still says `("chunk 3/8")`, while `Meetings::send` builds `format!("chunk {n}")`.

### C22
- rebuttal: no rebuttal. src-tauri/src/meeting.rs:500 (the line has moved by one) still says "never resend one", and spec Q4/Q11 accept resends.

### C40
- rebuttal: no rebuttal on the design point. This narrows its reach without refuting it: the only `Stt` impl outside tests is `Mac`, and it overrides `speech` (src-tauri/src/meeting_session.rs:382, `grep -rn "impl Stt for" src-tauri/src` lists `Mac` plus the test fakes `Scripted`, `Count`, `Script` and `Ears`). The 0.6 s loss that Evidence proved happens only through test fakes, never in the app.

### C41
- rebuttal: no rebuttal.

### C42
- rebuttal: no rebuttal. Workers are spawned only for `e.is_some()`, so the `None => break` arm at meeting.rs:1366 can't run.

### C43
- rebuttal: no rebuttal. src-tauri/src/vad.rs:21-26 repeats the rule in lib.rs:770-775.

### C60
- rebuttal: no rebuttal. The prosecutor's own `shasum` shows today's file matches the hash in build.md. Nothing in the code pins it: `the_model_and_its_licence_are_bundled` (src-tauri/src/vad.rs) checks only `len() < 1_000_000`.

### C80
- rebuttal: no rebuttal. Evidence's Playwright result shows the line breaking inside "34 of 240 min sent".

### C100
- rebuttal: Evidence's own experiment (the `- result:` line under C100 in ux.md) did not reproduce the loss. The real VAD went through `Meetings::transcribe` with Parakeet TDT v3 on `two-speakers.wav` at 0, -20, -30, -40 and -45 dB. From 0 to -40 dB, the check path gave every word of the script, the same as transcribing the whole window. At -45 dB, both paths made one wrong word each, and neither path lost words outright. Transcribe again gave the same lines. The thresholds are named constants set to the values chosen in Q7 (src-tauri/src/vad.rs:10-13). What stays unrebutted: a short lone word, and noisy or accented real meetings. Neither was tested.

### C101
- rebuttal: partial. The file path in the reason is what the spec requires: AC21 (spec.md:101) says the error "names the file", and `a_missing_model_is_an_error_that_names_the_file` (src-tauri/src/vad.rs) asserts it. The `Silence wasn't skipped: <reason>` form is pinned by Q3 (spec.md:39). No rebuttal for the missing next step, or for the raw `Whisper returned a null pointer.` text.

### C102
- rebuttal: no rebuttal. Evidence's Playwright result at a 720 px viewport shows the line breaking between "34" and "of 240 min sent".

### C103
- rebuttal: no rebuttal. Node gives `sentText(15000, 20000)` = `"<1 of <1 min sent"`, which follows from `min` in src/lib/meetings.ts:125-128.

### C140
- rebuttal: no rebuttal. `Option` ordering makes `None < Some(_)` true, and Evidence's mutation of the test stayed green.

## Rulings

C1: guilty
- why: the experiment hangs both tests for 60 s after a panic in `Meetings::send`. On b127b44 the same panic fails in 0.07 s. The cited code agrees: the idle workers block in `queue.lock().unwrap().recv()` (meeting.rs:1363) until `drop(jobs)`, which runs only after `work` returns, while `work` blocks in `back.recv()` (meeting.rs:1261). There is no rebuttal.
- next: make a worker panic end the write-up. One way is to answer every chunk even when it panics: wrap `self.send` in `catch_unwind` and send back `Err`. Another is to drop `jobs` before the drain, or drain with a check that the workers are still alive. Add a test with an `Stt`/Endpoint that panics, run under a time limit, that fails today and passes after the fix.

C20: guilty
- why: storage.rs:56 still lists `{provider, model, off, cost}`, while meeting.rs:1297 writes `sent_ms` into the same record. There is no rebuttal.
- next: add `sent_ms` (#463) to the comment at storage.rs:56.

C21: guilty
- why: ai.rs:592 says `("chunk 3/8")`, while `Meetings::send` builds `format!("chunk {n}")` (meeting.rs:1381). There is no rebuttal.
- next: change the example in the comment to `"chunk 3"`.

C22: guilty
- why: meeting.rs:500 promises "never resend one", which Q4 and Q11 no longer hold. The behaviour matches the spec. Only the comment overstates it.
- next: reword the comment so it says Retry and Transcribe locally reuse a chunk whose `(who, from, to)` is unchanged.

C40: guilty
- why: the experiment shows the default `speech` (meeting.rs:457) drops a 0.6 s stretch that b127b44 transcribed, with no `Silence wasn't skipped` note. The rebuttal narrows the reach to test fakes (`Mac` overrides it, meeting_session.rs:382) but doesn't disprove the design point: a new `Stt` gets the check's behaviour silently.
- next: make `speech` a required trait method and add a one-line override to `Scripted`, `Count` and `Script`, or make the default an `Err` so the Q3 fallback applies.

C41: guilty
- why: the walk at meeting.rs:1216 nests five loops inside an immediately-called closure inside the `uploading` callback, and `waiting -= got[i].2 - got[i].1` is written twice (the `try_iter` drain and meeting.rs:1262). There is no rebuttal.
- next: move the per-chunk step into a method, and give both drains one helper, which keeps the `checked - waiting` arithmetic in one place.

C42: guilty
- why: meeting.rs:1361 spawns workers only when `e.is_some()`, so `None => break` at meeting.rs:1366 can't run. `Some(Err)` starts `PARALLEL` threads only to echo `why`. There is no rebuttal.
- next: spawn workers only for `Some(Ok)`, record the error directly in the walk for `Some(Err)`, and remove the unreachable arm.

C43: guilty
- why: vad.rs:21-26 repeats the debug and release resource-path rule of lib.rs:770-775, and its own doc comment says so. There is no rebuttal.
- next: write one `resource(app, relative)` helper in lib.rs, used by `addon_folder` and `vad::model_path`. Architecture debt: the author may fix it here or file a ticket.

C60: escalated → guilty (user, Q23: blocks)
- why: guilty on the evidence: `the_model_and_its_licence_are_bundled` (vad.rs:94) checks only `len() < 1_000_000`, so any file under 1 MB passes. Today's file matches the SHA-256 in build.md. This is a security charge found guilty at the high tier, so it goes to the user. Severity is low: the file is committed and code-signed.
- next: suggested fix: assert in that test that the file's SHA-256 equals the value in build.md (one line). The user decides whether this blocks the merge.

C80: guilty
- why: Playwright at the AC30 fixture renders line 2 as `sent · $0.12` in light and dark. With U+00A0 inside the segment, the break falls at a `·` and the AC30 wording is unchanged, so P4 doesn't apply. There is no rebuttal.
- next: join the words of each `·` segment with U+00A0 (or put each segment in a `white-space: nowrap` span), update the AC43 to AC45 string tests to match, and attach screenshots in light and dark.

C100: escalated → guilty, spec-change (user, Q24: option b)
- why: the charge has `spec-change: yes`. The evidence doesn't reproduce a loss: from 0 to -40 dB on `two-speakers.wav`, the check path wrote every word, and at -45 dB both paths made one error each. Untested: a short lone word, and noisy or accented real meetings. The user's question is whether Q6 ("no setting") also holds when the check runs but misses speech, so that Transcribe again with the Local model can't recover it.
- next: the user decides whether to (a) keep it as is, (b) skip the check when Transcribe again runs on the Local model, or (c) make the "Nobody said anything" page say that silence was skipped. To settle the facts: a fixture with an isolated short word ("Yes." at -30 dB between silences), run through `vad::speech` and compared with the whole window.
- spec-change: yes

C101: guilty
- why: the experiment puts `Silence wasn't skipped: couldn't load /Applications/…/ggml-silero-v5.1.2.bin: Whisper returned a null pointer.` on the meeting page with no next step (exhibits c101-note-*). The rebuttal covers only the file path, which AC21 requires (spec.md:101). Q3 pins only the form, so the rest of the reason's wording is the builder's choice.
- next: keep the file name (AC21) but replace the raw library text with plain words, and add a next step, for example "Myna's speech check is missing or damaged. Reinstall Myna, then Transcribe again." Show the screenshot in light and dark.

C102: guilty
- why: at the 720 px minimum width with `openai/gpt-4o-mini-transcribe`, line 2 starts `of 240 min sent · $0.12` (exhibits c102-*), so the number is split from what it counts. With the C80 fix it reads `34 of 240 min sent · $0.12`. There is no rebuttal.
- next: the C80 fix covers it. Add the 720 px screenshots to the same check.

C103: acquitted
- why: Q9's chosen answer gives the rule for both numbers: "Both numbers are whole minutes, rounded, and an amount above zero and under one minute shows as `<1`" (questions.md:41). So `sentText(15000, 20000)` = `<1 of <1 min sent` (meetings.ts:127-128) follows the spec. The charge shows no case the user didn't foresee, so it is acquitted under P4.
- next: none

C140: guilty
- why: the evidence's mutation (removing the in-loop `report(checked - waiting)`) left `meeting::tests` green, because `position("progress") < rposition("check")` compares two `Option`s and `None < Some(_)` is true. With `.expect` the test goes red under that mutation. There is no rebuttal.
- next: unwrap both positions with `.expect(...)` in `the_local_model_gets_a_windows_speech_before_the_next_window_is_checked_and_progress_moves_on`, and confirm it fails under the mutation.

### Remarks
- C80 and C102 are one defect with one fix.
### Owner's rulings on the escalations

- C60: blocks; fix in round 2 (Q23).
- C100: option (b), Transcribe again with the Local model skips the speech check, plus the lone-word test (Q24, AC48, AC49). The owner notes the Local model handles Hinglish poorly, so this is a fallback.
- C43: filed as #470 (https://github.com/dhruvsaxena1998/myna/issues/470).

## Retro

### R10: When a change alters a format, a field list or a text that a comment describes, the same change updates the comment
- severity: should
- paths: src-tauri/src/**/*.rs, src/**/*.ts, src/**/*.svelte
- why: three comments here went stale (`sent_ms` missing, `chunk 3/8`, "never resend one").
- from: C20, C21, C22
- decision: pending

### R11: A Rust function nests at most three levels of loops and closures; move a deeper step into a named function
- severity: should
- paths: src-tauri/src/**/*.rs
- why: the write-up walk nested five loops in a closure and repeated its arithmetic.
- from: C41
- decision: pending

### R12: A UI phrase that must stay on one line (a number with what it counts) joins its words with U+00A0 or sits in a `white-space: nowrap` span
- severity: should
- paths: src/**/*.svelte, src/**/*.ts
- why: "34 of 240 min sent" wrapped after "34".
- from: C80, C102
- decision: pending

### R13: An error shown to the user is plain words with a next step, never a library's raw message
- severity: should
- paths: src-tauri/src/**/*.rs, src/**/*.svelte
- why: the silence note showed "Whisper returned a null pointer".
- from: C101
- decision: pending

Skipped: C40 (a trait default that changes behaviour silently is a design bug, not style) and C42 (dead code a lint could flag; a one-off).
