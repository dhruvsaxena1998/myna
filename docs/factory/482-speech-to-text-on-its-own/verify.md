---
proved: 31/32
failing: []
---

31/32 proved. None failing. AC28 waits on the PR body: `build.md` gives the numbers, and the PR doesn't exist yet. Every `[test]` criterion's test goes red under a mutation of the lines that implement it. Two timing tests (AC4, AC16) each failed once in runs where the mutation didn't touch their code, and passed 100 times out of 100 when run alone.

## Round 1

Ran in the courtroom worktree `trial-482-speech-to-text` at `ddc847b` (the target branch), against base `8af03ec`.

Done-checks:

- `cargo test --lib`: 648 passed, 0 failed, 13 ignored, 19 s. Nothing hung (10 min limit).
- 25 more runs of `session::` and `models::tests`, 10 of them with every core busy: no failure in this job's tests. `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed 5 times in 35 (`left: 4, right: 3`). The diff doesn't touch that test or the code it runs, so the flake is older than this job.
- clippy `--all-targets`: no warning in a line this diff adds. The one warning in a touched file, `lib.rs:1224`, is outside the diff's hunks.
- `pnpm check`: 0 errors, 0 warnings.
- `pnpm test:ui` (the whole suite, on port 1437 through a scratch config, since 1430 is taken): 462 passed.

Each mutation was a `perl` substitution, run against `session::tests` and `models::tests`, then reverted with `git checkout`. The tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `session::tests::one_speech_thread_does_every_load_and_run_of_the_dictation_slot` | `on_speech` runs the job on the caller's thread (M1) → red. Restored → green | pass |
| AC2 | `session::tests::the_speech_thread_runs_at_the_user_interactive_priority` | `pthread_set_qos_class_self_np` skipped (M2) → red at `session.rs:1563`. Restored → green | pass |
| AC3 | reading: `session.rs:365`, `396–425`, `lib.rs:1715–1720` | `start` sends its load or re-warm through `on_speech_later`. `stop`'s thread calls only `on_speech`, and `ready` and `run` happen inside the job. The launch thread calls `launch_load` → `preload` → `on_speech_later`. None of the three calls `load`, `transcriber` or `transcribe` on its own thread. The press load moved back to its own thread (M3) also turns the AC4 and AC24 tests red | pass |
| AC4 | `session::tests::two_dictations_in_a_row_paste_in_order_and_never_run_at_once` | M3 → red at `session.rs:1577`. Restored → green. It also failed once under M2, which doesn't touch ordering (charge C1) | pass |
| AC5 | reading: `lib.rs:1715–1720` | in `setup`, `std::thread::spawn`, then `sleep(3 s)`, then `s.launch_load()`. The model work goes to the speech thread through `preload` | pass |
| AC6 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown` | `preload` loads nothing (M4) → red. Restored → green | pass |
| AC7 | `session::tests::by_default_a_model_loaded_at_launch_stays_loaded` | `UNLOAD_DEFAULT = 300` (M5) → red. Restored → green | pass |
| AC8 | `session::tests::the_launch_load_loads_nothing_before_onboarding_or_without_a_model_on_disk` | onboarding check made `true ||` (M6) → red. Restored → green | pass |
| AC9 | `session::tests::a_failed_launch_load_shows_nothing_and_the_next_dictation_loads_again` | a failed preload shows a pill (M7) → red. M4 → red too. Restored → green | pass |
| AC10 | `session::tests::a_dictation_during_the_launch_load_waits_for_it_and_pastes_once` | M4 → red (`loaded` count). Restored → green. M8 (the press load on its own thread, and a release that doesn't wait for the slot) doesn't turn it red, because the release's job still queues behind the launch load | pass |
| AC11 | `session::tests::a_picked_or_downloaded_dictation_model_loads_and_warms_at_once` | M4 → red. Restored → green | pass |
| AC12 | `session::tests::each_load_is_followed_by_one_warm_up_before_any_other_run` | no warm-up after a load (`if cold`, M9a) → red. Warm-up of 16,000 samples (M9b) → red. Restored → green | pass |
| AC13 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown` | a warm-up that works shows Writing (M10) → red. Restored → green. The warm-up's text is dropped in `ready` (`session.rs:316`): only its `Err` is read | pass |
| AC14 | reading: `session.rs:312–321`, `291–303` | `ready` calls `run(slot, \|m\| m.transcribe(&[0.0; 24_000]))` on the slot that `load` filled from `world.transcriber` and `runtime::with_cut`. No model or engine is named | pass |
| AC15 | `session::tests::a_key_press_warms_the_model_again_after_a_minute_without_a_run` | the re-warm threshold set to 6000 test seconds (M11a) → red. The press passes `rewarm: false` (M11b) → red. Restored → green | pass |
| AC16 | `session::tests::a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` | `run` no longer sets the last run (M12) → red. Restored → green. It also failed once each under M2 and M7, which don't touch the last run (charge C1) | pass |
| AC17 | `session::tests::letting_go_during_the_load_or_the_warm_up_waits_with_writing_and_pastes_once` | the press load on its own thread, and the release taking the slot with `try_lock` (M8) → red. Restored → green | pass |
| AC18 | `session::tests::a_failed_warm_up_shows_nothing_and_the_dictation_still_pastes` | no reload after a failed warm-up (M13a) → red. A failed warm-up returns its error (M13b) → red. Restored → green | pass |
| AC19 | `session::tests::every_failure_of_a_load_or_a_warm_up_ends_the_dictation_once` | M13a, M13b, M8 and M4 → red. Restored → green | pass |
| AC20 | `session::tests::meetings_and_dictation_share_one_loaded_model_while_they_pick_the_same` | the shared path turned off (M14a) → red. Restored → green | pass |
| AC21 | `session::tests::meetings_load_their_own_model_and_dictation_keeps_its_own` | a meeting chunk always uses the dictation slot (M14b) → red. Restored → green | pass |
| AC22 | `session::tests::a_written_up_meeting_frees_its_own_model_and_keeps_dictations` | `free_meeting` empty (M15) → red. Restored → green | pass |
| AC23 | `session::tests::the_unload_timer_frees_dictations_model_only` | the timer frees the meeting slot too (M16) → red. Restored → green | pass |
| AC24 | `session::tests::a_saved_time_frees_the_model_after_its_last_use_and_the_next_press_loads_and_warms_it`, `session::tests::the_model_is_never_freed_during_a_warm_up` | the timer ignores the last run (M17a) → red. `preload` doesn't start the timer (M17b) → red. Restored → green | pass |
| AC25 | `models::tests::unload_time_defaults_to_never_and_saves_only_listed_choices`, `models::tests::an_unknown_or_non_numeric_unload_time_reads_never` | M5 → both red. Restored → green | pass |
| AC26 | `models::tests::a_saved_unload_time_is_kept_and_reading_writes_nothing` | `unload_after` writes the default before reading (M18) → red. Restored → green | pass |
| AC27 | `exhibits/settings-understand-unload-fresh-never-dark.png`, `-light.png`, and the row crops | Settings › Understand with `stt_unload_get` returning `-1`, the value `models::unload_after` gives a fresh database (AC25). Never is selected. The text under the label reads "Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds." | pass |
| AC28 | reading: `build.md`, *Measurement* | `build.md` names Apple M4, the GGUF file and the test, and gives the load time and first-run times with and without the warm-up (245–263 ms after a warm-up, against 321–364 ms without). The PR body doesn't exist yet | waiting |
| AC29 | reading: the three wiki pages and `README.md` | `04-dictation.md` covers the launch load, the warm-up, the 60 s re-warm, the one thread and the Never default, with a *Decisions* entry. `03-models.md` covers pick and download, and the text and default. `05-meeting-capture.md` covers the meeting slot. Each links the spec, and every link target exists. The README line says the model loads a few seconds after launch and stays loaded unless a time is set | pass |
| AC30 | reading: `session.rs:183–198`, `318` | a failed launch load logs `couldn't load {id}: {e}`, and a failed warm-up logs `the warm-up of {id} failed: {e}`. With onboarding not done, `launch_load` returns without a log. With no model on disk, `preload` returns at `let Ok(id) = s.active_stt() else { return }` without a log | pass |
| AC31 | reading: `lib.rs:130–135`, `224–227`, `meeting_session.rs:695–699` | `model_select` calls `s.preload()` for `stt` after `models::select(..)?` succeeds. The download thread calls `preload()` on `Ok(true)`. `Mac::idle` calls `free_meeting()`, then `schedule_unload()` | pass |
| AC32 | `session::tests::a_panic_in_the_model_ends_this_dictation_and_the_next_on_an_error` | `busy()` back to `try_lock().is_err()` (M19a) → red. The receive error loses the `STOPPED` text (M19b) → red. Restored → green | pass |

No manual checklist this round. AC28 waits for the PR body. The real app wasn't run: the launch load 3 s after a real launch, and a real Metal warm-up, are covered only by the fakes and by `build.md`'s measurement.
