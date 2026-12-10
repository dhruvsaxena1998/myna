# Build

## Rebase on main

`src-tauri/src/session.rs` conflicted with #505 (modifier-only shortcuts, double tap to lock) in two of this job's commits, and `tests/tauri.ts` in one. Both sides are kept:

- `session.rs`, the session: #505's `live` flag, `run(Do)`, `recording()`, `take()` and `end()` stay as they are. #482's speech thread, `writing` count, `busy()` (recording or `writing` above 0) and release-order queueing in `stop()` stay as well. `stop()` clears `live`, takes the recording, then counts it in `writing` before it lets go of the slot. #505 removed the Esc shortcuts, so `stop()` no longer has an `esc` to give back.
- `session.rs`, the tests: #482's tests use #505's helpers: `session()` and `session_timed(..)` with no mode, and `run(Do::Start { clean: false })` and `run(Do::Stop)` in place of `key(true, false)` and `key(false, false)`. They test the same things.
- `tests/tauri.ts`: #505's `permissions_state` (with `input`) and `permission_ask` lines, and #482's `stt_unload_get` of `-1`.

Gate: pass. Rust 720 passed, 13 ignored (655 before, on the old main); unit 66; extension 30; UI 493 (462 before). Clippy: 9 warnings on the lib, 13 on the lib tests, none in the lines this job changed.

## Round 3

### What changed

- `src-tauri/src/session.rs`, `stop` (C20): the speech thread waits at most `MIC_WAIT` (10 s, counted from when the job starts) for a let-go dictation's audio. After that the job ends with nothing, that dictation fails on the `STOPPED` path, and the next job runs. `STOPPED`'s comment says so.
- `src-tauri/src/session.rs`, `deleted` (C21): it also preloads when the saved unload time is Never (`Ok(-1)`), whatever the slot holds. The judge's fix, as Q15 chose.
- `src-tauri/src/session.rs`, `preload` (C22): a failed read of the unload time loads nothing (`unwrap_or(0) == 0`). A key press loads the model when it's needed.
- `src-tauri/src/session.rs` tests: new `a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit` (C20; about 10 s, since the limit is the app's own). New `a_delete_leaves_the_pick_loaded_under_never_and_the_slot_as_it_was_under_a_time`: the bounded delete matrix (C21, C40), 12 cells. The last block of `deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over` saves 60 s first and drains twice (C40).
- `docs/wiki/product/stories/03-models.md`: under Never, deleting any model also loads the voice typing model when it isn't loaded. `04-dictation.md`: a mic that hasn't stopped 10 s after you let go fails its own dictation, and later ones don't wait on it.

### The diagnosis's hang

The fault-matrix test (`/tmp/482-fault-matrix.diff`) hung because of a mistake in the test, not a stall in `Session`. The line `let before = (mac.0.lock().unwrap().loaded.len(), freed(&mac));` keeps the guard of the fake Mac's log alive to the end of the `let` statement, and `freed` locks the same log on the same thread, so the thread waits on itself. The first cell (an empty slot) reaches that line, so no cell ever printed. Checked by running it again with the diff applied: no cell printed in 60 s, and `sample` showed the test thread at session.rs:1855 (that line), inside `freed`, in `__psynch_mutexwait`. The speech thread was idle, waiting on its channel for the next job. The run was then stopped and the diff reverted. The bounded matrix below takes each lock in its own statement and runs in well under a second.

### Defaults taken

- Q3: Does a meeting on a different local model run on the speech thread too?: (a) No, only the dictation slot's work runs on the speech thread.
- Q4: How long after launch does the load start?: (a) 3 s.
- Q5: What happens to the model after a warm-up fails?: (a) Log it, make the model once more without a second warm-up, and keep that one.
- Q6: What does the text under "Unload model when idle" say?: (a) "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds."

### Oath

1. **Architecture:** Changed: `Session::stop`'s queued job, `Session::deleted` and `Session::preload` in `session.rs`. Before, a dictation's job on the speech thread waited on `inputs.recv()` with no limit for `stop`'s thread to send the audio, model id and prompt. After, it waits with `recv_timeout(MIC_WAIT)` and returns `None` on a timeout, so `heard.recv()` on `stop`'s thread gives `STOPPED` and the speech thread takes the next job. `deleted` runs on the speech thread: it reads whether the slot held the deleted id (one lock), then reads the unload time (another lock), and sends `preload` when either says so. `preload` returns early on a saved 0 or a read error. State is where it was: the pick and the unload time in the database, the model in the dictation slot.
2. **Why this approach:** C20: the ruling's `recv_timeout` on the speech thread, not a limit on `Recording::finish` itself, which would need a thread or a channel in `dictation.rs` for the same result on the speech thread. I first scaled the limit with the test `second` so the test would be short; many tests use a 1 ms or 10 µs second, which would have made the limit 10 ms or less and failed dictations under load. So the limit is a fixed 10 s and its test takes 10 s. C21: the judge's fix (Q15), not a narrower "the slot doesn't hold the pick" check: under Never a reload goes against no one's choice, and `preload` doesn't load again when the pick is already in the slot. C40: a saved 60 s in the old test's last block, so that block still checks "a delete of a model that isn't loaded loads nothing"; Never is in the matrix.
3. **Assumptions:** (a) A real mic stops well within 10 s; a Bluetooth mic takes 0.5 to 2 s (trial 2). If one takes longer, that dictation fails with "Speech-to-text stopped. Restart Myna.", whose words are wrong for that case (it isn't stopped). (b) `models::unload_after` returns `Ok(-1)` only for Never; a read error isn't Never, so `deleted` doesn't preload on it, and `preload` wouldn't load on it anyway.
4. **Races & failure:** A dictation whose `finish` never returns: its job ends after 10 s and the speech thread runs the rest. Its own `stop` thread stays in `finish`, so `writing` stays up and `busy()` stays true until the mic lets go (the ruling's remark; the test checks `busy()` goes false once it does). If the audio arrives after the timeout, `give.send` fails silently, the dictation shows `STOPPED`, and nothing pastes. A delete under Never while a dictation is queued: the preload is queued after it and finds the model already in the slot. Nothing stored changed in this round, so an older Myna reads the same data.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- session::tests::a_delete_leaves session::tests::a_mic_that_never session::tests::deleting_the_loaded` before the code: 2 failed (the matrix: "2 of 12 cells fail: slot None, Whisper the pick true/false, unload -1: want Some(\"apple-speech\"), got None"; C20: "the chunk ran: Timeout"), 1 passed. After: all pass. Mutation R3c (`deleted` with `if true {`): both delete tests fail ("slot None ..., unload 60: want None, got Some(\"apple-speech\")"). `session::` tests: 138 passed, and `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed once and passed alone (the flaky meeting clock test round 2 and trial 2 name). The gate below.
6. **Blast radius:** Every dictation's speech job now has a 10 s limit on its wait for the mic. A delete under Never now loads the pick into an empty slot or one holding another model, so it uses memory the same as Never always does. A failed read of the unload time no longer preloads at launch, on a pick, a download or a delete. `lib.rs` calls `deleted` and `downloaded` as before; no caller changed.
7. **Not tested:** The real app was not run: no real mic was made to hang, and no model was deleted by hand. The `Err` path of C22 has no test (the ruling left it to the builder: one token on an existing guard). A delete with Right after each use saved while the slot still holds the deleted model (from before the setting changed) keeps that model in the slot until the next dictation loads the pick. That's not a charge, and the matrix leaves 0 out.

### Gate

- app builds: pass (17 s)
- Rust tests: pass (48 s)
- clippy: pass (15 s), no new warnings: 10 on the lib and 13 on the lib tests, as in rounds 1 and 2
- frontend types: pass (5 s)
- unit tests: pass (31 s)
- extension tests: pass (0 s)
- UI tests: pass (104 s), on port 1430, which was free

Tests before (round 2): Rust 653 passed, 13 ignored; unit 66; extension 30; UI 462. After: Rust 655 passed, 13 ignored; unit 66; extension 30; UI 462.

<details><summary>Rust tests</summary>

```
test result: ok. 655 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 15.39s
     Running unittests src/main.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (48s)
```

</details>

<details><summary>clippy</summary>

```
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.59s
clippy: pass (15s)
```

</details>

<details><summary>app builds, frontend types, unit, extension, UI</summary>

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.96s
app builds: pass (17s)
COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
ℹ pass 66
ℹ fail 0
unit tests: pass (31s)
ℹ pass 30
ℹ fail 0
extension tests: pass (0s)
  462 passed (1.7m)
UI tests: pass (104s)
gate passed
```

</details>

### Left running

None.

## Round 2

### What changed

- `src-tauri/src/session.rs`, `stop` (C1): the speech job of a dictation is sent on release, on the releasing thread, and waits on a channel for the audio, model id and rules prompt that `stop`'s thread reads. Dictations now run in the order they were let go, whatever the first one's mic takes to stop (AC4 by construction). If `stop`'s thread ends before speech-to-text (a tap, an error), the channel closes and the job ends at once. New `on_speech_queued` (send now, receive later); `on_speech` uses it.
- `src-tauri/src/session.rs`, `preload`, new `downloaded(id)` and `deleted(id)` (C3, C5, C4, Q13): `downloaded` preloads only when `id` is the dictation model. `deleted` preloads only when `id` is the model in the dictation slot, so deleting another model never reloads a model a saved time freed. `preload` frees the dictation slot when no dictation model is on disk (it was deleted), and loads nothing when "Unload model when idle" is saved as 0.
- `src-tauri/src/session.rs`, `busy` (C6, C12, Q14): reads a new `writing` counter, raised in `stop` before the recording lock is let go and lowered when the dictation ends, in place of the slot lock. A launch load, a preload or a warm-up is no longer busy. The doc comment says so.
- `src-tauri/src/session.rs`, constants (C8, C9): `STOPPED` says release builds abort on a panic. `WARM_UP` (`3 * runtime::RATE / 2`) and `REWARM_AFTER` (60) replace the bare `24_000` and `60`. The fake's `silent` and `warm_ups` use `WARM_UP`.
- `src-tauri/src/session.rs` tests: new `dictations_paste_in_the_order_they_were_let_go` (AC4, C1: the first recording's `finish` is held so the second release's thread used to win), `a_download_of_another_model_loads_nothing_into_an_empty_slot` (AC11, C3, C5), `deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over` (C4, with and without a model to take over; a delete of a model that isn't loaded loads nothing), `with_unload_right_after_each_use_the_launch_a_pick_and_a_download_load_nothing` (AC6, Q13), `only_a_recording_or_a_dictation_let_go_is_busy` (Q14: during a launch load `busy()` is false and `update::can_install` is `Ok`; true while recording and after release until the paste). AC11's test calls `downloaded` where a download does. AC15 and AC16 (C1, C13) move the slot's last run back with a new `age` helper and a 1 s test second, in place of sleeping against a 300 ms "minute". AC24's test expects no launch load for a saved 0 (Q13). The fake recording can hold `finish` behind a lock (`finish_gate`).
- `src-tauri/src/lib.rs`: the download thread calls `downloaded(&m.id)` (C3, C5). `model_delete` takes the `Session` state and calls `deleted(&m.id)` after the pick is forgotten (C4).
- `src-tauri/src/meeting_session.rs`: the comment at `w.idle()` says it frees the meeting slot (C7). No code change.
- `src-tauri/src/runtime.rs`: the measurement test warms with `crate::session::WARM_UP` (C9).
- `src/lib/UnloadAfter.svelte`: the description gets a `title` with the same Q6 text (C10).
- `tests/tauri.ts`: the default fake of `stt_unload_get` returns -1 (C2).
- `exhibits/settings-understand-unload-880x520-{dark,light}.png`: AC27 retaken at the Settings window's default size, on a fresh database (Never). Taken with a throwaway spec and a scratch Playwright config on port 1437 (`.scratch/`, not committed); the spec checks the `title` holds the full text, since a native tooltip doesn't show in a headless screenshot.
- `README.md`, `docs/wiki/product/stories/03-models.md`, `04-dictation.md`: a saved 0 loads nothing before a key press (Q13); a download of another model loads nothing and deleting the model frees it (C3, C4); a load never holds back Restart to update or a call offer (Q14); dictations run in the order they were let go.

### Stress run (C1, C13)

The ruling's proof: 500 runs of the `session::` filter (137 tests, `meeting_session::` included), four workers in parallel, while a cold `cargo build --lib` into a scratch target ran for 16 min and clippy ran for part of the time. Each run took 26 to 40 s under this load, against 6 s on a quiet Mac, so the load was heavier than trial 1's.

- `two_dictations_in_a_row_paste_in_order_and_never_run_at_once` (AC4): 0 failures. `dictations_paste_in_the_order_they_were_let_go` (AC4): 0. `a_key_press_warms_the_model_again_after_a_minute_without_a_run` (AC15): 0.
- `a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` (AC16): 3, each at `session.rs:861`, the fake's 1 s wait in `dictate` timing out. None was a wrong warm-up count. Every session test waits through the same helper.
- Older tests, all at 1 s waits or sleeps, not touched in this round: `a_dictation_during_the_idle_time_restarts_the_wait` 8, `the_model_is_never_freed_mid_dictation` 4, `tap_mode_stops_and_pastes_on_its_own_at_the_limit` 3, `the_model_is_freed_after_the_idle_time_unless_never` 2, `the_model_is_never_freed_during_a_warm_up` 1. In `meeting_session::`, untouched by this job: `after_the_write_up_play_is_ready_and_the_listening_copy_is_kept_small` 177 (its 4 s wait for compacting) and `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` 108 (the trial's remark).

### Defaults taken

- Q3: Does a meeting on a different local model run on the speech thread too?: (a) No, only the dictation slot's work runs on the speech thread.
- Q4: How long after launch does the load start?: (a) 3 s.
- Q5: What happens to the model after a warm-up fails?: (a) Log it, make the model once more without a second warm-up, and keep that one.
- Q6: What does the text under "Unload model when idle" say?: (a) "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds."

### Oath

1. **Architecture:** Changed: `Session::stop`, `preload`, new `downloaded` and `deleted`, `busy`, and the `writing` counter in `session.rs`; `model_download`'s thread and `model_delete` in `lib.rs`. Before, `stop`'s thread read the audio, voice and rules, then sent its speech job, so two close releases raced to send. After, `stop` sends the job on the releasing thread (`on_speech_queued`) right after it takes the recording, and the job blocks on a channel until `stop`'s thread sends `(id, prompt, audio)`; the reply comes on the receiver. `busy()` reads `recording` and `writing`; `writing` is raised in `stop` while the recording lock is held and lowered after the dictation's `run()` returns, before the pill and the trace. `preload` runs on the speech thread: no dictation model on disk frees the slot; a saved 0 returns; otherwise load and warm. `downloaded` reads `active_stt()` on the download thread and preloads only on a match. `model_delete` calls `deleted(&m.id)` after `forget_model`; on the speech thread, `deleted` sends a `preload` when the slot holds that id. State is where it was: the pick in the database, the model and last run in the dictation slot.
2. **Why this approach:** For C1 I took the ruling's direction, queuing on release, over a sequence number the speech thread reorders by, which would need a buffer of waiting jobs. For C3 and C5 I put the check in `Session::downloaded` rather than in `lib.rs`, so a test reaches it. For C4 the ruling said `preload()` at the end of `model_delete`; I narrowed it to `deleted(id)`, which preloads only when the deleted model is the loaded one, because a bare `preload` on every delete would reload a dictation model that a saved time freed, the same waste as C3. The "free when nothing is on disk" sits in `preload`. For Q14 a counter rather than a bool, since two dictations can be let go and still writing at once. For C13 I moved the last run back in time instead of shrinking the gaps, so nothing in AC15 or AC16 depends on how fast the machine is.
3. **Assumptions:** (a) Nothing `stop`'s thread does before it sends the audio waits on the speech thread (`rec.finish`, the sounds, `active_stt`, `voice::get`, `rules::load`). If one did, the speech thread would wait on it forever. I read each one; none does. (b) `Instant - Duration` does not underflow for 61 s in `age`: macOS's clock counts from boot. (c) `models::unload_after` returns `Ok(0)` only for a saved 0; any read error falls through to a load, as before.
4. **Races & failure:** The speech thread now waits, inside a dictation's job, for that dictation's `stop` thread to read the mic and settings (a few ms). A press job, a preload or a meeting chunk queued after it waits that long too. If `stop`'s thread returns early (a tap, a mic error, no model), it drops the sender and the job ends with nothing. If the speech thread is gone (a panic, dev builds only), the job is dropped with its receiver and `heard.recv()` fails with `STOPPED`, as before (AC32). `writing` is lowered after `run()` in every path except a panic of `stop`'s own thread, which aborts a release build. The unload timer, `free_meeting` and the slot locks are unchanged. Nothing stored changed in this round.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib session::`: 137 passed (the pre-existing meeting clock test fails now and then, see below). Before the code, the new and changed tests failed: `tests red (6 failing)` in `events.md`. The stress run above. The AC27 screenshot spec passed on port 1437. The gate below.
6. **Blast radius:** Every dictation's speech job is now queued on release, so a launch load or a pick sent between a press and a release still runs before that dictation, as before; one sent after a release now runs after the dictation. `busy()` is false during a launch load, a preload or a warm-up, so Restart to update and the call offer go ahead then (Q14). A delete sends one job that only reads the dictation slot unless it held the deleted model. A download of the dictation model with a saved 0 loads nothing.
7. **Not tested:** The real app was not run: `model_delete`'s and the download thread's calls are checked by reading (AC31). The native tooltip itself wasn't seen; the test checks the `title` attribute.

### Gate

- app builds: pass (261 s)
- Rust tests: pass (243 s)
- clippy: pass (28 s), no new warnings: 10 on the lib and 13 on the lib tests, as in round 1
- frontend types: pass (10 s)
- unit tests: pass (57 s)
- extension tests: pass (3 s)
- UI tests: fail in `pnpm gate` (181 s): 461 passed, and `tests/meeting.spec.ts:188` (the meeting pill's clock) read "Recording1:08" for "Recording1:05". The load average was 81 from another job's UI run. The test fails the same way with `main`'s `tests/tauri.ts`, and this job touches no meeting pill code. Run again with `pnpm test:ui` once the load average was under 6: pass, 462 passed (125 s). Port 1430 was free this round, so no scratch config was needed for the gate. The AC27 screenshots and the repeated runs of the clock test used a scratch config on port 1437.

Tests before (round 1): Rust 648 passed, 13 ignored; unit 66; extension 30; UI 462. After: Rust 653 passed, 13 ignored; unit 66; extension 30; UI 462.

<details><summary>Rust tests</summary>

```
test result: ok. 653 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 13.72s
   Doc-tests myna_lib

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (243s)
```
</details>

<details><summary>clippy</summary>

```

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.68s
clippy: pass (28s)
```
</details>

<details><summary>app builds, frontend types, unit and extension tests</summary>

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3m 01s
       Built application at: src-tauri/target/debug/myna
app builds: pass (261s)
1796819909534 COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (10s)
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 56333.353375
unit tests: pass (57s)
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2274.270167
extension tests: pass (3s)
```
</details>

<details><summary>UI tests</summary>

```
      199 |   await emit(page, "meeting", { started: null });
        at tests/meeting.spec.ts:196:22

    Error Context: test-results/meeting-the-recording-pill-7d8cc-live-and-goes-when-it-stops/error-context.md

  1 failed
    tests/meeting.spec.ts:188:1 › the recording pill shows Recording, the timer and Mic live, and goes when it stops 
  461 passed (3.0m)
[ELIFECYCLE] Command failed with exit code 1.
UI tests: fail (181s, exit 1)
gate failed: UI tests
[ELIFECYCLE] Command failed with exit code 1.

(re-run, pnpm test:ui)
  ✓  460 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (603ms)
  ✓  461 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (548ms)
  ✓  462 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (516ms)

  462 passed (2.1m)
```
</details>

### Left running

None.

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
