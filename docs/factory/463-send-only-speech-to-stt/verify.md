---
proved: 49/49
failing: []
---

49/49 proved

## Round 4

The builder's own checks after trial 2 (C200, C210) and the owner's Q26 answer. Rows not listed here are as in Rounds 1 to 3.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC49 | `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough` (real model) | As in Round 3 at -20 dB, and it now also asserts that the same word at -25 dB is not found (Q26). Assert mutated to -24 dB → red (the word is found); put back → green. | pass |
| AC34 | reading `docs/wiki/product/stories/05-meeting-capture.md`, `README.md`, `03-models.md` | The entry says a lone short word is missed at about -25 dB and quieter and cites trial 2's sweep (passes -20 to -24 dB); the decision says why not a lower threshold for -25 dB and quieter, and that the AC49 test asserts the miss. Both link Q26. README and `03-models.md` state no dB level, so they are unchanged. | pass |

## Round 3

The builder's own checks after the owner's Q25 answer: `MIN_PIECE` is 0.9 s, and AC24, AC35, AC36 and AC49 were rewritten to match. Rows not listed here are as in Rounds 1 and 2. Each test below was run with `MIN_PIECE` mutated, then put back.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC49 | `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough` (real model, no longer ignored) | "Thanks." of the fixture (4.82 s to 5.40 s, 0.58 s), turned down 20 dB, alone at 10 s in 30 s of zeros. The real check finds it and its piece (0.98 s) covers the word and is at least `MIN_PIECE`. Red with `MIN_PIECE` at 1 s, green at 0.9 s. The -30 dB miss is a known limit, written in the test's comment and not asserted. | pass |
| AC35 | `meeting::tests::a_lone_click_is_not_sent_and_a_short_word_is` | A 0.2 s range (0.8 s with padding) and a 0.4 s range: one upload of 1.0 s. `MIN_PIECE` = 0 → red. | pass |
| AC36 | `meeting::tests::a_lone_click_is_not_transcribed_locally_either` | The same track on the Local model: 1.0 s heard. `MIN_PIECE` = 0 → red. | pass |
| AC24 | reading `src-tauri/src/vad.rs`, `meeting.rs` | Named constants: `THRESHOLD` 0.4, `MIN_SPEECH_MS` 250, `JOIN` 2 s, `PAD` 300 ms, `MIN_PIECE` 0.9 s (Q25). `build.md` Round 3 names the change and the recording. | pass |
| AC34 | reading `docs/wiki/product/stories/05-meeting-capture.md` | The entry and the decision say 0.9 s, link Q25, and drop the claim that a lone short word always passes. README and `03-models.md` state no minimum. | pass |

The unit test `a_piece_under_the_minimum_with_its_padding_is_dropped_unless_its_check_failed` now checks 0.8 s dropped, 0.9 s kept and 1.0 s kept: red with `MIN_PIECE` at 0 or 1 s.

## Round 2

The builder's own checks, at the round's last commit, before trial 2. Rows not listed here are as in Round 1: the code they test did not change. Full Rust suite: 505 passed, 12 ignored.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC26 | `vad::tests::the_model_and_its_licence_are_bundled` | Now also asserts the model's SHA-256 equals `29940d98…a2cf`, the value in build.md Round 1 (Q23). Any other file fails the assert. | pass |
| AC34 | reading `README.md`, `docs/wiki/product/stories/03-models.md`, `05-meeting-capture.md` | README and both pages also say that Transcribe again with the local model skips the check (Q24), in page format, linked to the pack. | pass |
| AC42 | `meeting::tests::the_local_model_gets_a_windows_speech_before_the_next_window_is_checked_and_progress_moves_on` | Both positions now unwrapped with `.expect`. The in-loop `report(checked - waiting)` removed → red ("progress above 0"); restored → green. | pass |
| AC48 | `meeting::tests::transcribe_again_on_the_local_model_skips_the_speech_check_and_nothing_else_does` | A fake check that misses all speech. Before the change: Transcribe again on the Local model called the check and the model got nothing → red. After: no check call, the model gets all 20 s; Transcribe again with an Endpoint, Retry and Transcribe locally still call the check. | pass |
| AC49 | same test as in the lead (real model, `#[ignore]`) | Missed at -30 dB; see the lead. | fail |

Trial-1 charges with their own tests (not criteria):

- C1: `meeting::tests::an_upload_that_panics_answers_its_chunk_and_the_others_go_on`. Before the `catch_unwind`: timed out after 10 s (the hang). After: passes at once.
- C80, C102: the Playwright test "at the narrowest window the line breaks only between its parts" (light and dark, 720 px, `openai/gpt-4o-mini-transcribe`). Red before the `nowrap` parts, green after. Screenshots: `exhibits/meeting-stt-sent-720-light.png`, `exhibits/meeting-stt-sent-720-dark.png`; the AC30 screenshots were taken again.

## Round 1

Ran in the Evidence worktree `myna.trial-463-send-only-speech`, at job commit `370da49`. Full Rust suite: 503 passed, 11 ignored. `pnpm check`: 0 errors. Each `[test]` row was mutated (one or two lines changed in the code that implements it). Then `meeting::tests` or `vad::tests` was run with the mutation in place and the file was put back. The tree is clean after the runs.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track` | `PAD` = 0 → red; the speech check's result ignored (whole window counted as speech) → red; restored → green | pass |
| AC2 | `meeting::tests::both_tracks_are_checked_and_each_sends_only_its_own_speech` | Them's track given a check that finds speech everywhere → red; restored → green | pass |
| AC3 | `meeting::tests::the_local_model_gets_only_the_speech_too` | `PAD` = 0 → red; speech check ignored → red | pass |
| AC4 | `meeting::tests::speech_in_a_possibly_muted_stretch_stays_local_and_padding_never_reaches_into_it` | Me's stretches built with no hidden ranges → red (with 4 other tests) | pass |
| AC5 | `meeting::tests::a_line_keeps_its_time_in_the_recording_after_skipped_audio` | line offset set to 0 → red; `PAD` = 0 → red | pass |
| AC6 | `meeting::tests::ranges_closer_than_two_seconds_join_and_each_piece_is_padded_within_its_stretch` | `JOIN` = 1 sample → red (only this test) | pass |
| AC7 | same test as AC6 | `PAD` = 0 → red | pass |
| AC8 | same test as AC4 | a stretch after a muted one starts `PAD` earlier, into the muted audio → red | pass |
| AC9 | `meeting::tests::a_piece_longer_than_the_chunk_length_is_cut_as_before` | `cuts` in `write_up` removed and `Spoken`'s early chunks off → red. Either one alone stays green, because the other still cuts this layout. | pass |
| AC10 | `meeting::tests::a_meeting_with_no_speech_sends_nothing_and_is_done_without_lines` | speech check ignored → red; Them unchecked → red | pass |
| AC11 | reading `src-tauri/src/meeting.rs` `Spoken::next` | Only `samples[start..end]` becomes `f32`, with `end - start` ≤ `self.chunk` + `OVERLAP` (4 min + 1 s). The early-chunk path calls `cuts` on the `i16` slice. No whole-track `f32` copy feeds `stt.speech`. The whole-track copies for diarization and echo were there before and are out of scope. | pass |
| AC12 | `meeting::tests::a_retry_sends_only_the_failed_chunk_and_sent_ms_counts_kept_chunks_but_not_local_ones` | lookup in `endpoint.json` turned off → red (with 3 older Retry tests) | pass |
| AC13 | `meeting::tests::an_old_endpoint_json_at_other_positions_loads_and_the_new_pieces_are_sent` | kept chunks matched by track only, not position → red | pass |
| AC14 | `meeting::tests::window_by_window_gives_the_same_chunks_as_the_whole_stretch_and_speech_on_a_border_is_one_piece` | every range made final at once, no holding back → red | pass |
| AC15 | `meeting::tests::a_check_that_cant_run_sends_what_the_old_build_sent_and_says_so_until_it_runs` | a failed window gives no audio → red; the all-quiet skip removed → red | pass |
| AC16 | `meeting::tests::a_check_that_cant_run_gives_the_local_model_what_it_got_before` | same two mutations → red | pass |
| AC17 | `meeting::tests::a_window_whose_check_fails_is_all_kept_and_the_others_only_their_speech`, `meeting::tests::the_silence_note_is_there_once_and_joins_a_voices_note` | a failed window gives no audio → red; `OVERLAP` = 0 → red; the note written twice → red | pass |
| AC18 | same test as AC15 | note always set → red | pass |
| AC19 | same test as AC15, second write-up | note always set → red at the "no longer contains" assert | pass |
| AC20 | `meeting::tests::the_silence_note_is_there_once_and_joins_a_voices_note` | separator ` · ` changed to `; ` → red | pass |
| AC21 | `vad::tests::a_missing_model_is_an_error_that_names_the_file` | error text without the path → red | pass |
| AC22 | `vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples` (real model) | `PER_CS` 160 → 16 (wrong unit) → red; threshold 0 → red | pass |
| AC23 | `vad::tests::silence_has_no_speech_and_no_error` (real model) | threshold 0 → red | pass |
| AC24 | reading `src-tauri/src/vad.rs`, `meeting.rs` | Named constants: `THRESHOLD` 0.4, `MIN_SPEECH_MS` 250, `JOIN` 2 s, `PAD` 300 ms, `MIN_PIECE` 1 s. `build.md` says no value was tuned. | pass |
| AC25 | reading `build.md`, Round 1 | 391 ms for one 4-minute window, release build, Apple M4, command `cargo test --release ... -- --ignored one_window_is_timed --nocapture`. Not run again here (no limit to pass). | pass |
| AC26 | `vad::tests::the_model_and_its_licence_are_bundled` | model entry removed from `bundle.resources` → red | pass |
| AC27 | reading the diff | No change to the models list, downloads, settings or the models folder. `model_path` reads from `resources/`, or the app's resource folder in a release build. | pass |
| AC28 | same test as AC12 | `sent_ms` without kept chunks → red. Local audio (the muted 2 s) would make it ≠ 60 000. | pass |
| AC29 | `tests/meetings.spec.ts` "…before the minutes were kept…(AC29)" | `sentText(undefined)` returns text → red | pass |
| AC30 | `exhibits/meeting-stt-sent-light.png`, `exhibits/meeting-stt-sent-dark.png`; the AC30 Playwright tests | Screenshots taken again in the Evidence worktree are byte-identical to the builder's. Both show `Transcribed by whisper-large-v3 · OpenRouter · 34 of 240 min sent · $0.12`. `Meeting.svelte` reverted to base → both tests red. | pass |
| AC31 | `meeting::tests::the_local_model_never_touches_the_endpoint_or_records_one`; `tests/meetings.spec.ts` (AC31) | `stt` record always written → Rust red; line always shown → UI red | pass |
| AC32 | reading the diff | `Kept` and `KeptChunk` are unchanged. The `stt` JSON adds only `sent_ms`. `storage.rs` is not in the diff, so there is no migration. | pass |
| AC33 | reading `meeting.rs` and a compile check | `const _: () = assert!(44 + CHUNK * 2 <= 25_000_000);` with an OpenRouter 25 MB comment. `CHUNK` raised to 14 min → `error[E0080]: assertion failed`. | pass |
| AC34 | reading `README.md`, `docs/wiki/product/stories/03-models.md`, `05-meeting-capture.md` | README says it. Both pages carry the `context.md` entries in page format, with links to the pack, and the links resolve. | pass |
| AC35 | `meeting::tests::a_lone_click_is_not_sent_and_a_short_word_is` | `MIN_PIECE` = 0 → red | pass |
| AC36 | `meeting::tests::a_lone_click_is_not_transcribed_locally_either` | `MIN_PIECE` = 0 → red | pass |
| AC37 | `meeting::tests::half_a_second_whose_check_failed_is_all_transcribed` | `failed ||` removed from `piece` → red | pass |
| AC38 | `meeting::tests::the_local_model_gets_a_windows_speech_before_the_next_window_is_checked_and_progress_moves_on` | local transcription put off until every window was checked → red | pass |
| AC39 | `meeting::tests::a_windows_chunk_is_uploaded_while_the_next_window_is_checked` | uploads held back until every window was checked → red (5 s wait ran out) | pass |
| AC40 | `meeting::tests::one_long_piece_gives_up_its_full_chunks_before_it_ends` | early full chunks off → red; uploads held back → red | pass |
| AC41 | `meeting::tests::an_error_of_the_local_model_keeps_what_was_uploaded_for_the_retry` | the error returned before `endpoint.json` is written → red | pass |
| AC42 | same test as AC38 | in-loop progress removed → stays green (see lead) | fail |
| AC43 | `tests/meetings.node-test.mjs` (AC43) | `<1` rule off → red; total not doubled → red | pass |
| AC44 | `tests/meetings.node-test.mjs` (AC44) | `Math.round` → `Math.floor` → red | pass |
| AC45 | `tests/meetings.node-test.mjs` (AC45) | null-length branch removed → red | pass |
| AC46 | `vad::tests::the_model_and_its_licence_are_bundled` | licence entry removed from `bundle.resources` → red | pass |
| AC47 | `meeting::tests::uploads_that_end_out_of_order_give_the_same_transcript` | answers put into the chunk slots in arrival order → red | pass |

Notes for the panel, not acceptance results:

- The mutation that held uploads back until the end hung the whole module for 9 minutes. The cause was the mutation, not the job: on a Local-model error it returned before it queued the held chunks, and the drain loop then waited for answers that would never come. With only the AC39 and AC40 tests run, it failed in 5 s. The job's code sends each chunk the moment it counts it.
- In the 400 px transcript panel the `Transcribed by` line wraps, leaving `sent · $0.12` on a second line (both exhibits).
- The README sentence sits in the list under "Not built yet". AC34 holds as written.
- The release bundle (`resource_dir()` path to the model) was not built or run by the builder or by Evidence.

No manual checklist: no criterion needs hardware or a permission.
