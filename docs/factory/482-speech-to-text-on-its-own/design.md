# Design: speech-to-text on its own fast thread

The smallest change that meets [spec.md](spec.md): the two slots and their locks stay, and the model work in the dictation slot moves onto one thread. Nothing else in `Session` is restructured.

## Outputs

| File | Change |
|---|---|
| `src-tauri/src/session.rs` | The speech thread and its job queue; `load` warms after a load; the slot keeps its last-run time; `start` sends "load, or re-warm" to the thread; `stop` and `impl meeting::Stt` run their model work there; `preload`; `schedule_unload` frees the dictation slot only; a way to free the meeting slot. New tests. |
| `src-tauri/src/models.rs` | `UNLOAD_DEFAULT` is `-1`. The two tests that expect 300 change to expect `-1`. |
| `src-tauri/src/lib.rs` | The launch load in `setup`; `preload` after `model_select` for task `stt` and when a download ends well. |
| `src-tauri/src/meeting_session.rs` | `Mac::idle` frees the meeting slot, then calls `schedule_unload`. |
| `src-tauri/src/runtime.rs` | One `#[ignore]` test for the measurement. |
| `src/lib/UnloadAfter.svelte` | The text under "Unload model when idle" ([Q6](questions.md)). |
| `docs/wiki/product/stories/04-dictation.md`, `03-models.md`, `05-meeting-capture.md`, `README.md` | As [context.md](context.md#wiki-pages) lists. |

No new crate (`libc` is already a dependency). No migration, no new setting key, no new command, no new event.

## Rules

### The speech thread

1. `Session::new` starts one thread, named `speech`, that lives as long as the process. Its first statement sets the priority: `libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0)`, under `#[cfg(target_os = "macos")]`. A failed call is logged and the thread goes on.
2. The thread reads jobs from an `std::sync::mpsc` channel and runs them in order. A job is a boxed `FnOnce() + Send`. The thread must not hold an `Arc<Session>` between jobs (jobs carry their own), so tests that drop the session end the thread when the sender is dropped.
3. `Session` gets one helper that sends a job and waits for its result on a reply channel, and one that sends a job and does not wait. When the send or the reply fails (the thread is gone), the waiting helper returns `Err("Speech-to-text stopped. Restart Myna.")` and the caller shows it as it shows a load error today. It never blocks forever.
4. A job never sends a job and waits for it. That would deadlock the thread. `load` and the warm-up are plain functions the jobs call.
5. The slots stay `Mutex<Loaded>`. A job takes the slot lock as the code does today, so `busy()` keeps working: the lock is held during a load, a warm-up and a run.
6. What stays off the speech thread: stopping the mic, the sounds, the rules, LLM cleanup, the paste, saving the trace, the level loop, the unload timer's sleep. `stop` keeps its short thread for these and waits on the speech thread only for "lock the slot, load, bias, transcribe". This keeps today's behaviour that a second dictation can transcribe while the first one's LLM cleanup runs.

### Load and warm-up

7. `Loaded` gains the time of the model's last run: `Option<(String, Box<dyn Transcriber>, Instant)>`. Every `transcribe` in the dictation slot (a dictation, a meeting chunk, a warm-up) sets it when the run ends.
8. `Session::load`, after it puts a newly made transcriber in a slot, runs the warm-up: `transcribe(&[0.0; 24_000])`, result dropped. Both slots get it, since both load here. The warm-up names no model.
9. A warm-up that fails is logged with `eprintln!`. Then the model is made once more through `World::transcriber` and `with_cut`, without a second warm-up, and kept ([Q5](questions.md)). So `load` returning `Ok` still means the slot holds a model.
10. Re-warm: the job `start` sends on a key press calls `load` for the dictation model. When `load` found the model already there and its last run is more than `60 * self.second` ago, the job runs the warm-up. A failed re-warm is handled as rule 9.
11. `stop`'s job queues behind the press job, so release waits for the load or the warm-up with the Writing pill already showing. `load_ms` in the trace keeps its meaning: the wait from release until the model is ready.

### Load at launch, on pick, on download

12. `Session::preload()`: sends, without waiting, a job that calls `active_stt()` and `load` for the dictation slot, then `schedule_unload()`. Any error is logged with `eprintln!` and nothing is shown. `load` already sends the model's "loaded" or "failed" event to Settings; that stays.
13. Launch: in `setup` in `lib.rs`, after `Session` is managed, a short thread sleeps 3 s ([Q4](questions.md)) and calls `preload()` when the `storage::ONBOARDED` switch is on. `active_stt()` already fails when the model is not on disk, which `preload` treats as "nothing to do": it logs nothing for that case.
14. `model_select` with task `stt` calls `preload()` after a successful select. The download thread in `model_download` calls `preload()` after a download ends well. `preload` loads the dictation model only, so a download of another model is a no-op.
15. With a saved "unload after" of 0, `preload` loads and the timer frees the model at once. That is accepted: the Metal shader compile still happens at launch.

### Unload

16. `UNLOAD_DEFAULT` is `-1`. `unload_after` and `set_unload_after` are otherwise unchanged. Nothing writes the setting on read.
17. `schedule_unload` frees `transcriber` only. The line that frees `meeting_transcriber` goes.
18. `Session` gets a method that frees the meeting slot. `meeting_session::Mac::idle` calls it, then `schedule_unload()` as today. `idle` already runs when a transcript ends, with a result or an error. A second transcript running at that moment loads its model again on its next chunk; the slot lock keeps that safe.

### Meeting chunks

19. `impl meeting::Stt for Session`, shared slot (the meeting model is the dictation model): the load, bias and `transcribe` run as one job on the speech thread, and the caller waits. Different model: the code stays as it is, on the meeting's thread, in the meeting slot ([Q3](questions.md)).

## Order of steps

1. Tests first, red: the criteria of [spec.md](spec.md) as tests in `session.rs` and `models.rs`. Extend `Log` with what the fake needs: the thread id of each `transcriber` and `transcribe` call, a scripted failure for the silence run only (audio of 24,000 zeros), and a gate that holds a load open so a test can press and release during it.
2. The speech thread and the two helpers (rules 1 to 5). Move the press load and `stop`'s model work onto it (rule 6). Existing tests stay green.
3. Last-run time, the warm-up and the re-warm (rules 7 to 11).
4. `preload` and its three callers (rules 12 to 15).
5. The default, the unload timer and the meeting slot (rules 16 to 19).
6. The Settings text, the screenshot for AC27.
7. The measurement, then the wiki pages and `README.md`.

A test must never hold the `db` lock or a slot lock while it calls code that takes the same lock, and must never wait on the speech thread while holding a slot lock ([`AGENTS.md`, *Tests*](../../../AGENTS.md#tests)). Run Rust tests with a time limit: a run that hits it has a hung test.

## Measurement

One `#[ignore = "slow: needs the downloaded GGUF Parakeet model"]` test in `runtime.rs`, next to `parakeet_transcribes`, using the same fixture clip:

1. Load `parakeet-tdt-v3-gguf` with `runtime::transcriber`. Time the load. Transcribe the clip. Time it: "first run, no warm-up". Drop the model.
2. Load again. Time the load. Transcribe 24,000 zeros. Time it: "warm-up". Transcribe the clip. Time it: "first run, after warm-up".
3. Print the five numbers. Run it three times, in a fresh process each time, and report all three sets.

Run it once before anything else has loaded the model in that build, to catch the Metal shader compile, and say which run that was. The numbers and the Mac's chip go in `build.md` and the PR body.

When the first run after a warm-up is not faster than the first run without one, stop. Write the numbers in `build.md`, and report to the foreman that the issue says to remove the warm-up and keep the thread change. That is a spec change (AC12 to AC19 change), so the foreman takes it to the owner; do not remove the warm-up on your own.

## Scripts

- `cargo test --manifest-path src-tauri/Cargo.toml session::` and `models::` while building.
- `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture <the measurement test>` for the numbers.
- Before reporting done: the Rust tests, `pnpm check`, clippy with no new warnings.
