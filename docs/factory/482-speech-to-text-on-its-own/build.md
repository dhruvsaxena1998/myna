# Build

## Round 1

### What changed

- `src-tauri/src/session.rs`: the speech thread (`Session::new`, named `speech`, QoS user-interactive) with `on_speech` (send and wait) and `on_speech_later` (send). The press load, `stop`'s load and run, and a meeting chunk on the dictation model run there. `Loaded` keeps the last-run time; a free `run` helper runs a model, notes the time and frees the slot on a failed run. `load` returns whether it made a model; `ready` warms after a load, and on a key press when the last run is over 60 s old; a failed warm-up is logged and the model made once more (Q5). New `preload`, `launch_load`, `free_meeting`. `schedule_unload` frees the dictation slot only, and not when a run happened while it waited. `busy()` no longer reads a poisoned slot as busy.
- `src-tauri/src/session.rs` tests: the fake gets a warm-up failure, load and warm-up holds, a scripted panic, thread ids and an overlap flag. 18 new tests for AC1, AC2, AC4, AC6 to AC13, AC15 to AC19, AC24 (two) and AC32. The old two-slot test became three (AC21, AC22, AC23). Changed numbers, not what they prove: `long_audio_reaches_apple_speech_in_pieces_and_whisper_whole` now expects the 24,000-sample warm-up before the dictation's and the shared chunk's pieces; `meetings_and_dictation_share_one_loaded_model_while_they_pick_the_same` also checks the meeting slot stays empty (AC20). `transcribe_fails` no longer fails the warm-up, so the job 490 tests keep their counts.
- `src-tauri/src/models.rs`: `UNLOAD_DEFAULT` is `-1`. The two tests that expected 300 expect `-1`, and a new test checks a saved 300 and that reading writes no row (AC25, AC26).
- `src-tauri/src/lib.rs`: `setup` starts a thread that sleeps 3 s and calls `launch_load` (Q4); `model_select` for `stt` and a download that ends well call `preload`.
- `src-tauri/src/meeting_session.rs`: `Mac::idle` calls `free_meeting`, then `schedule_unload`.
- `src-tauri/src/runtime.rs`: the `#[ignore]` measurement test `a_warm_up_speeds_up_the_first_run_after_a_load` (AC28).
- `src/lib/UnloadAfter.svelte`: the text under "Unload model when idle" (Q6).
- `docs/wiki/product/stories/04-dictation.md`, `03-models.md`, `05-meeting-capture.md`, `README.md`: what this job changes (AC29).
- `docs/factory/482-speech-to-text-on-its-own/questions.md`: *Taken for the build* on Q3 to Q6.

### Measurement (AC28, Q2)

Apple M4. `MYNA_MODELS=<a folder holding parakeet-tdt-v3-gguf> cargo test --release --lib -- --ignored --nocapture a_warm_up_speeds_up_the_first_run_after_a_load`, the real `parakeet-tdt-0.6b-v3-Q8_0.gguf` (sha256 checked), the 9 s `two-speakers.wav` fixture. Each process loads three times in turn: no warm-up, warm-up, no warm-up again. The third load has the same in-process head start as the second, so it is the fair comparison for the warm-up.

| Run (fresh process) | Load 1 | First run, no warm-up | Load 2 | Warm-up | First run, after warm-up | Load 3 | First run, no warm-up |
|---|---|---|---|---|---|---|---|
| 1 (first after the release build) | 622 ms | 1401 ms | 72 ms | 79 ms | 263 ms | 45 ms | 364 ms |
| 2 | 266 ms | 4541 ms | 41 ms | 439 ms | 255 ms | 39 ms | 321 ms |
| 3 | 128 ms | 485 ms | 48 ms | 85 ms | 245 ms | 41 ms | 349 ms |

The warm-up makes the first run faster in every run: 245 to 263 ms after it, against 321 to 364 ms on the third load and 485 to 4541 ms on the first. So the warm-up stays. The Metal shader compile was already cached by the gate's Rust tests on this Mac (each library compiled in under 0.1 s), so no run caught the 5 to 12.6 s first-launch compile of #486.

### Defaults taken

- Q3: Does a meeting on a different local model run on the speech thread too?: (a) No, only the dictation slot's work runs on the speech thread.
- Q4: How long after launch does the load start?: (a) 3 s.
- Q5: What happens to the model after a warm-up fails?: (a) Log it, make the model once more without a second warm-up, and keep that one.
- Q6: What does the text under "Unload model when idle" say?: (a) "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds."

### Oath

1. **Architecture:** `Session::new` (`session.rs`) starts the `speech` thread, which raises its QoS and runs boxed jobs from an `mpsc` channel in order. Before: `start` spawned a thread to load; `stop`'s thread locked the dictation slot, loaded and transcribed; a meeting chunk did the same on the meeting's thread. After: `start` sends a job that calls `ready(.., rewarm: true)`; `stop`'s thread stops the mic, shows Writing, reads the voice and rules settings, then waits (`on_speech`) on a job that locks the slot, calls `ready` and runs `dictation::text` through `run`; cleanup, paste and the trace stay on `stop`'s thread. A meeting chunk on the dictation model sends a job through `Session::me` (a `Weak<Session>`) with a copy of the audio; a different model stays on the meeting's thread in `meeting_transcriber`. Entry points that load with no key press: `launch_load` (from a 3 s thread in `setup`, checks `storage::ONBOARDED`) and `preload` (from it, `model_select` for `stt`, and the download thread). State: the dictation slot `Mutex<Loaded>` now holds the last-run `Instant`; the pick stays in the database.
2. **Why this approach:** I kept both slots and their locks and moved only the dictation slot's model work onto the thread, as the design says. I turned down `impl Stt for Arc<Session>`, which would have changed every caller, and took a `Weak` self in its place. For the re-warm I passed a flag to `ready` instead of a second helper. I added a last-run check to the unload timer, so a timer that runs out during a warm-up does not free the model the moment the warm-up ends. I turned down a gen bump in `preload`, because it doesn't cover a meeting chunk.
3. **Assumptions:** (a) `pthread_set_qos_class_self_np` on a thread we made keeps that QoS for the life of the thread. If wrong, the thread runs at the default QoS and only speed is lost. (b) `mpsc::Sender` is `Sync` (Rust 1.72+), so `Session` stays `Sync`; the build would fail if not. (c) Dropping a transcribe.cpp model off the speech thread (the unload timer, `free_meeting`) is safe, as it was before this job. (d) A meeting chunk's audio is small enough to copy once per chunk. (e) The fake's timing tests use 5 ms test seconds and a 100 ms margin; a much slower machine could make AC15 or AC16 flaky.
4. **Races & failure:** The press job, a launch or pick `preload`, `stop`'s job and a shared meeting chunk all queue on one thread, so they never overlap (AC4) and release during a load or warm-up waits behind it (AC10, AC17). The slot lock is held across load, warm-up and run, so the unload timer waits and then finds a recent last run and frees nothing. A panic in a job ends the thread: its reply sender drops, so the waiting `stop` gets "Speech-to-text stopped. Restart Myna." and every later send fails the same way (AC32); the slot lock is poisoned and `busy()` now ignores that. No job waits on another job. A quit before the 3 s launch load just skips it. Stored data: only the default read of `stt_unload_secs` changed and nothing writes it, so an older build reads a user's saved value as before and its own 300 s default when nothing is saved.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib`: 648 passed, 13 ignored. Before the code, against empty stubs, 22 of the new and changed tests failed (`tests red (22 failing)` in `events.md`). The measurement command above prints the table. The gate below.
6. **Blast radius:** Every dictation and every meeting chunk on the dictation model now passes through the speech thread. `busy()` (call offer, update install) is also true during a launch load and a warm-up. The trace's `load_ms` is still release to model ready; the speech-to-text step's `ms` now also counts the bias call, which is microseconds. The unload timer no longer frees a meeting's own model; `Mac::idle` does. Settings shows Never for a user with nothing saved.
7. **Not tested:** The real app was not run by hand: the launch load after 3 s, the pick and download preloads and the AC27 screenshot of Settings were not checked in the app. AC3, AC5, AC14, AC30 and AC31 are checked by reading. The 5 to 12.6 s first-launch Metal compile was not caught by the measurement, since the shader cache was already warm. A real Metal failure in a warm-up I don't know how to cause.

### Gate

- app builds: pass (140 s)
- Rust tests: pass (105 s)
- clippy: pass (30 s), no new warnings (one `type_complexity` in my AC19 test fixed with a local type alias)
- frontend types: pass (7 s)
- unit tests: pass (63 s)
- extension tests: pass (4 s)
- UI tests: `pnpm gate`'s run failed in 3 s because port 1430 was taken by a vite dev server left running from another worktree (`myna.factory-506-…`), which I was not allowed to stop. I ran the same tests with the repo's Playwright config moved to port 1431 (`.scratch/pw-1431.config.ts`): pass, 462 tests in 2.2 min.

Tests before: Rust 627 passed, 12 ignored; unit 66; extension 30; UI 462. After: Rust 648 passed, 13 ignored; unit 66; extension 30; UI 462.

Two timing tests on `main`'s code, `meeting_session::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` and `meeting::a_meeting_takes_the_tab_as_its_source_and_them_lasts_the_whole_meeting`, each failed once in five repeated runs of the Rust tests while the machine was busy. Neither touches `Session`.

<details><summary>Rust tests</summary>

```
test result: ok. 648 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 12.22s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (105s)
```
</details>

<details><summary>clippy</summary>

```
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.63s
clippy: pass (30s)
```
</details>

<details><summary>app builds, frontend types, unit and extension tests</summary>

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 12s
app builds: pass (140s)
COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (7s)
ℹ pass 66
ℹ fail 0
unit tests: pass (63s)
ℹ pass 30
ℹ fail 0
extension tests: pass (4s)
```
</details>

<details><summary>UI tests</summary>

```
gate: UI tests: pnpm test:ui
Error: http://127.0.0.1:1430/settings is already used, make sure that nothing is running on the port/url or set reuseExistingServer:true in config.webServer.
UI tests: fail (3s, exit 1)

(re-run on port 1431)
  ✓  460 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (386ms)
  ✓  461 tests/pill.spec.ts:226:1 › a new dictation clears the question (265ms)
  ✓  462 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (456ms)
  462 passed (2.2m)
```
</details>

### Left running

None. Not started by this job: a vite dev server from the `myna.factory-506-liquid-glass-pill-unreadable-over` worktree still holds port 1430, and the system would not let me stop it.
