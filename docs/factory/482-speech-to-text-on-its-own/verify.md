---
proved: 32/32
failing: []
---

32/32 proved. None failing. AC28 passed once PR #512 published the measurement. Round 3's fixes for C20, C21 and C40 each hold: trial 2's experiments now show the bugs gone, and each fix's new test goes red when its lines are reverted. In 20 stress runs of `session::`, no test of this job failed.

## Round 3

Ran in the courtroom worktree `trial-482-speech-to-text` at `fe0cb5b`, against round 2's `4614138`. Round 3 changed only `session.rs` (`stop`, `deleted`, `preload` and their tests) and two wiki pages.

Done-checks:

- Trial 2's experiments, run again as scratch tests and removed after:
  - C20, fixed: with `finish_gate` held, a meeting chunk after 2 s still gives `Err(Timeout)`, then runs `Ok` at 10.006 s; a second press and release pastes at 10.011 s. Once the gate drops, `busy()` goes false, and the stuck dictation shows "Speech-to-text stopped. Restart Myna."
  - C21, fixed: slot `None` under Never, then whisper deleted → `C21 slot=Some("apple-speech") loaded=["whisper-large-v3-turbo", "apple-speech"]`.
  - C40, fixed: R3c (`deleted` with `if true {`) now turns two tests red (`172 passed; 2 failed`), against `172 passed` in round 2.
- 20 runs of the `session::` filter (139 tests, `meeting_session::` included), two workers in parallel, each run limited to 240 s: no hang, runs took 12 to 16 s, load average 8 to 12. 2 runs failed, both on `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (`meeting_session.rs:1047`, `left: 4, right: 3`), the flake older than this job. No test this job added or changed failed.
- clippy and `pnpm check` weren't run again: the builder's gate at `fe0cb5b` passed both.

Mutations used `.scratch/mutate.sh` (a `perl` substitution, then `git checkout`), run against `session::tests` and `models::tests`. The tree was clean afterwards. Rows marked "stands" cite round 2's proof, which round 3 didn't touch.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `session::tests::one_speech_thread_does_every_load_and_run_of_the_dictation_slot` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC2 | `session::tests::the_speech_thread_runs_at_the_user_interactive_priority` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC3 | reading: `session.rs:205`, `232`, `410`, `445–447`, `lib.rs:1718–1721` | `preload`, `deleted` and the press send their work with `on_speech_later`. `stop` sends its job with `on_speech_queued`; inside it, the speech thread waits at most `MIC_WAIT` for the audio, then calls `ready` and `run`. `stop`'s own thread only calls `rec.finish()` and sends the audio on a channel. Nothing calls `load`, `transcriber` or `transcribe` off the speech thread | pass |
| AC4 | `session::tests::two_dictations_in_a_row_paste_in_order_and_never_run_at_once`, `session::tests::dictations_paste_in_the_order_they_were_let_go`, `session::tests::a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit` | round 2's R7 stands for the order tests. `recv_timeout(MIC_WAIT)` back to `recv()` (R8) → the new C20 test red at `session.rs:1903`. Restored → green. 0 failures of all three in 20 stress runs | pass |
| AC5 | reading: `lib.rs:1718–1721` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC6 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown`, `session::tests::with_unload_right_after_each_use_the_launch_a_pick_and_a_download_load_nothing` | the saved-0 check in `preload`, now `.unwrap_or(0) == 0` (C22), made `&& false` (R1) → the Q13 test red at `session.rs:1928`, and AC24's test red at `session.rs:2135`. Restored → green | pass |
| AC7 | `session::tests::by_default_a_model_loaded_at_launch_stays_loaded` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC8 | `session::tests::the_launch_load_loads_nothing_before_onboarding_or_without_a_model_on_disk` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC9 | `session::tests::a_failed_launch_load_shows_nothing_and_the_next_dictation_loads_again` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC10 | `session::tests::a_dictation_during_the_launch_load_waits_for_it_and_pastes_once` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC11 | `session::tests::a_picked_or_downloaded_dictation_model_loads_and_warms_at_once`, `session::tests::a_download_of_another_model_loads_nothing_into_an_empty_slot` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC12 | `session::tests::each_load_is_followed_by_one_warm_up_before_any_other_run` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC13 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC14 | reading: `session.rs:357–363` | `ready` calls `run(slot, \|m\| m.transcribe(&[0.0; WARM_UP]))`; no model or engine is named. Round 3 didn't change it | pass |
| AC15 | `session::tests::a_key_press_warms_the_model_again_after_a_minute_without_a_run` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC16 | `session::tests::a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC17 | `session::tests::letting_go_during_the_load_or_the_warm_up_waits_with_writing_and_pastes_once` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC18 | `session::tests::a_failed_warm_up_shows_nothing_and_the_dictation_still_pastes` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC19 | `session::tests::every_failure_of_a_load_or_a_warm_up_ends_the_dictation_once`, `session::tests::a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit` | round 2's proof stands. A dictation whose mic never stops now ends on one Error pill (`STOPPED`) and doesn't stay on Writing: the C20 test checks the pill, and R8 turns it red | pass |
| AC20 | `session::tests::meetings_and_dictation_share_one_loaded_model_while_they_pick_the_same` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC21 | `session::tests::meetings_load_their_own_model_and_dictation_keeps_its_own` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC22 | `session::tests::a_written_up_meeting_frees_its_own_model_and_keeps_dictations` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC23 | `session::tests::the_unload_timer_frees_dictations_model_only` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC24 | `session::tests::a_saved_time_frees_the_model_after_its_last_use_and_the_next_press_loads_and_warms_it`, `session::tests::the_model_is_never_freed_during_a_warm_up` | R1 → the first red at `session.rs:2135`. Round 2's R6 stands for the second. Restored → green | pass |
| AC25 | `models::tests::unload_time_defaults_to_never_and_saves_only_listed_choices`, `models::tests::an_unknown_or_non_numeric_unload_time_reads_never` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC26 | `models::tests::a_saved_unload_time_is_kept_and_reading_writes_nothing` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC27 | `exhibits/settings-understand-unload-880x520-dark.png`, `-light.png` | round 2's exhibits stand: round 3 changed no UI file | pass |
| AC28 | reading: PR #512 body, *Measurement* | the PR body gives the with and without warm-up numbers from `build.md` | pass |
| AC29 | reading: the three wiki pages and `README.md` | as in round 2, plus round 3's lines: `03-models.md` says a delete under Never also loads the voice typing model when it isn't loaded; `04-dictation.md` says a mic that hasn't stopped 10 s after you let go fails its own dictation, and later ones don't wait on it. Both match the code | pass |
| AC30 | reading: `session.rs:214`, `363` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |
| AC31 | reading: `lib.rs:133`, `226`, `254`, `meeting_session.rs:697–698`, `session.rs:230–237` | as in round 2. `deleted` now also preloads under Never (`Ok(-1)`), whatever the slot holds (C21). `a_delete_leaves_the_pick_loaded_under_never_and_the_slot_as_it_was_under_a_time` covers the 12 cells: `if held {` (R9) → red at `session.rs:1881`, `if true {` (R3c) → red there and at `session.rs:1835`. Restored → green | pass |
| AC32 | `session::tests::a_panic_in_the_model_ends_this_dictation_and_the_next_on_an_error` | round 2's proof stands; passes at `fe0cb5b` in all 20 stress runs | pass |

Beyond the criteria: C22's path (an `Err` from `unload_after` in `preload`) has no test, as the ruling allowed.

No manual checklist this round. The real app wasn't run: no real mic was made to hang.

## Round 2

Ran in the courtroom worktree `trial-482-speech-to-text` at `4614138`, against base `8af03ec`.

Done-checks:

- `cargo test --lib`: 653 passed, 0 failed, 13 ignored, 8 s. Nothing hung.
- 50 runs of the `session::` filter (137 tests, `meeting_session::` included), two workers in parallel, each run under a 240 s limit: no hang. 8 runs failed, none in a test this job added or changed: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` 6 (the flake from trial 1's remark), `meeting_session::tests::a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id` 1 and `session::tests::a_dictation_during_the_idle_time_restarts_the_wait` 1 (a 200 ms sleep against a 300 ms "minute", older than this job).
- The trial 1 experiments for C3, C4, C5, C11 and C12, rewritten for `downloaded`, `deleted` and `busy`: each now shows the bug gone.
- clippy and `pnpm check` were not run again: the builder's gate at `4614138` passed both.

The mutations were `perl` substitutions (`.scratch/mutate.sh`), run against `session::tests` and `models::tests`, then reverted with `git checkout`. Criteria whose code and tests this round didn't touch keep round 1's proof. Their tests pass at `4614138`.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `session::tests::one_speech_thread_does_every_load_and_run_of_the_dictation_slot` | round 1's mutation (M1) stands; passes at `4614138` | pass |
| AC2 | `session::tests::the_speech_thread_runs_at_the_user_interactive_priority` | round 1 (M2) stands; passes | pass |
| AC3 | reading: `session.rs:402`, `437`, `lib.rs:1718–1721` | `start` sends its load or re-warm with `on_speech_later`. `stop` now sends its speech job on the releasing thread with `on_speech_queued`; `ready` and `run` happen inside the job, and `stop`'s own thread only sends the audio on a channel. The launch thread calls `launch_load` → `preload` → `on_speech_later`. None calls `load`, `transcriber` or `transcribe` on its own thread | pass |
| AC4 | `session::tests::two_dictations_in_a_row_paste_in_order_and_never_run_at_once`, `session::tests::dictations_paste_in_the_order_they_were_let_go` | round 1's `stop` put back in place of round 2's (R7) → the new test red at `session.rs:1641`. Restored → green. 0 failures in 50 stress runs | pass |
| AC5 | reading: `lib.rs:1718–1721` | in `setup`, `std::thread::spawn`, `sleep(3 s)`, then `s.launch_load()`. The model work goes to the speech thread through `preload` | pass |
| AC6 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown`, `session::tests::with_unload_right_after_each_use_the_launch_a_pick_and_a_download_load_nothing` | the saved-0 check in `preload` made `if false` (R1) → the Q13 test red at `session.rs:1837`, and AC24's test red. Restored → green. Round 1's M4 stands for the first test | pass |
| AC7 | `session::tests::by_default_a_model_loaded_at_launch_stays_loaded` | round 1 (M5) stands; passes | pass |
| AC8 | `session::tests::the_launch_load_loads_nothing_before_onboarding_or_without_a_model_on_disk` | round 1 (M6) stands; passes | pass |
| AC9 | `session::tests::a_failed_launch_load_shows_nothing_and_the_next_dictation_loads_again` | round 1 (M7, M4) stands; passes | pass |
| AC10 | `session::tests::a_dictation_during_the_launch_load_waits_for_it_and_pastes_once` | round 1 (M4) stands; passes | pass |
| AC11 | `session::tests::a_picked_or_downloaded_dictation_model_loads_and_warms_at_once`, `session::tests::a_download_of_another_model_loads_nothing_into_an_empty_slot` | `downloaded` preloads on any id (R2) → the new test red at `session.rs:1785`. Restored → green. Round 1's M4 stands for the first test | pass |
| AC12 | `session::tests::each_load_is_followed_by_one_warm_up_before_any_other_run` | round 1 (M9a, M9b) stands; passes. The 24,000 is now `WARM_UP` (`3 * runtime::RATE / 2`) | pass |
| AC13 | `session::tests::the_launch_load_loads_and_warms_the_model_with_no_key_press_and_nothing_shown` | round 1 (M10) stands; passes | pass |
| AC14 | reading: `session.rs:349–356` | `ready` calls `run(slot, \|m\| m.transcribe(&[0.0; WARM_UP]))` on the slot `load` filled. No model or engine is named | pass |
| AC15 | `session::tests::a_key_press_warms_the_model_again_after_a_minute_without_a_run` | `REWARM_AFTER` = 6000 (R5) → red at `session.rs:1892`. `run` no longer sets the last run (R6) → red. Restored → green. 0 failures in 50 stress runs | pass |
| AC16 | `session::tests::a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` | R6 → red at `session.rs:1908`. Restored → green. 0 failures in 50 stress runs | pass |
| AC17 | `session::tests::letting_go_during_the_load_or_the_warm_up_waits_with_writing_and_pastes_once` | round 1 (M8) stands; passes | pass |
| AC18 | `session::tests::a_failed_warm_up_shows_nothing_and_the_dictation_still_pastes` | round 1 (M13a, M13b) stands; R5 turns it red too. Passes | pass |
| AC19 | `session::tests::every_failure_of_a_load_or_a_warm_up_ends_the_dictation_once` | round 1 (M13a, M13b, M8, M4) stands; passes | pass |
| AC20 | `session::tests::meetings_and_dictation_share_one_loaded_model_while_they_pick_the_same` | round 1 (M14a) stands; passes | pass |
| AC21 | `session::tests::meetings_load_their_own_model_and_dictation_keeps_its_own` | round 1 (M14b) stands; passes | pass |
| AC22 | `session::tests::a_written_up_meeting_frees_its_own_model_and_keeps_dictations` | round 1 (M15) stands; passes | pass |
| AC23 | `session::tests::the_unload_timer_frees_dictations_model_only` | round 1 (M16) stands; passes | pass |
| AC24 | `session::tests::a_saved_time_frees_the_model_after_its_last_use_and_the_next_press_loads_and_warms_it`, `session::tests::the_model_is_never_freed_during_a_warm_up` | R1 (a saved 0 preloads again) → the first red. R6 → the second red at `session.rs:2061`. Round 1's M17a, M17b stand. Restored → green | pass |
| AC25 | `models::tests::unload_time_defaults_to_never_and_saves_only_listed_choices`, `models::tests::an_unknown_or_non_numeric_unload_time_reads_never` | round 1 (M5) stands; pass | pass |
| AC26 | `models::tests::a_saved_unload_time_is_kept_and_reading_writes_nothing` | round 1 (M18) stands; passes | pass |
| AC27 | `exhibits/settings-understand-unload-880x520-dark.png`, `-light.png` | Settings › Understand at 880x520 with `stt_unload_get` at the fake's new default, -1. Never is selected and the description shows the Q6 text, cut with an ellipsis. A Playwright check on port 1437 read the description's `title` as the full Q6 text (`clientW 406`, `scrollW 729`) | pass |
| AC28 | reading: `build.md`, *Measurement* | unchanged from round 1: `build.md` gives the numbers; the PR body doesn't exist yet | waiting |
| AC29 | reading: the three wiki pages and `README.md` | as in round 1, and round 2's changes are there: a saved 0 loads nothing before a key press, a download of another model loads nothing, deleting the model frees it, and a load never holds back Restart to update | pass |
| AC30 | reading: `session.rs:209`, `355` | `couldn't load {id}: {e}` and `the warm-up of {id} failed: {e}`. Onboarding not done: `launch_load` returns with no log. No model on disk: `preload` frees the slot and returns with no log | pass |
| AC31 | reading: `lib.rs:133`, `226`, `254`, `meeting_session.rs:697–698` | `model_select` calls `s.preload()` for `stt` after the pick is saved. The download thread calls `downloaded(&m.id)` on `Ok(true)`, which preloads only for the dictation model (round 2's narrowing of AC31's `preload`, from C3). `model_delete` calls `deleted(&m.id)`. `Mac::idle` calls `free_meeting()`, then `schedule_unload()` | pass |
| AC32 | `session::tests::a_panic_in_the_model_ends_this_dictation_and_the_next_on_an_error` | round 1 (M19a, M19b) stands; passes | pass |

Beyond the criteria: `busy()` reading the slot lock in place of `writing` (R4) turns `only_a_recording_or_a_dictation_let_go_is_busy` red (Q14). `preload` not freeing the slot when no model is on disk (R3b) turns the delete test red. `deleted` preloading on every delete (R3c) turns nothing red (C40).

No manual checklist this round. The real app wasn't run.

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
