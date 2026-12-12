---
frozen: d338014c0f746ba3a37d3aff246479cca2aea2b2
signed: owner
---

25 `[test]` criteria: 20 tests red, 5 `already true` (AC7, AC10, AC11, AC13, AC31). No row needs the owner.

The five `already true` rows guard what must not change: today's Esc, quick tap, drop, discard and mic-never-opened paths, and the real speech check on the stop sound (A1). AC21 and AC24 assert their given state too: the failure comes in a tail, or the press comes while the dictation is still in its tail. Without a tail, that given state fails.

The fake Mac in `session.rs` is part of these tests. `FakeRec` gives each recording a tail that grows by 16 samples a millisecond from its stop, which is the first time the session calls `heard`, `latest`, `cut` or `finish`. The tail ends at its tail cut or at `finish`. The fake's flags are `talk_after_stop`, `mic_lag`, `quiet_mic`, `mic_never_opened`, `check_fails` and `check_slow`. It logs each `record`, `cut`, `finish`, sound, pill and paste with its time in `at`, each clip that reaches the model in `clips`, and each recording's tail length in `recs`. The fake speech check finds a range for each run of samples that are not 0. `check_fails` and `check_slow` apply only to a reading of at most 1 s while a recording is past its stop. The existing tests that design.md's *The fakes* lists still change with the build, by the builder. They pass today, unchanged.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `src-tauri/src/session.rs`, `a_stop_records_a_250_ms_tail_then_transcribes` | the recording finishes 0 ms after the stop: `stop` has no tail |
| AC2 | [test] | `src-tauri/src/session.rs`, `the_tail_grows_while_speech_goes_on_and_ends_after_160_ms_of_quiet` | the recording finishes 0 ms after the stop |
| AC3 | [test] | `src-tauri/src/session.rs`, `the_tail_never_grows_past_650_ms` | the recording finishes 0 ms after the stop |
| AC4 | [test] | `src-tauri/src/session.rs`, `every_stop_that_turns_the_clip_into_text_gets_the_tail` | the Hold stop's clip has a tail of 0 ms |
| AC5 | [test] | `src-tauri/src/session.rs`, `the_stop_sound_plays_at_the_stop_before_the_tail_ends` | the stop sound plays after the recording finishes |
| AC6 | [test] | `src-tauri/src/session.rs`, `the_pill_shows_writing_at_the_stop_before_the_tail_ends` | Writing shows after the recording finishes |
| AC7 | [test] | `src-tauri/src/vad.rs`, `the_stop_sound_alone_is_not_speech` | already true |
| AC8 | [test] | `src-tauri/src/session.rs`, `speech_only_in_the_stop_sound_window_does_not_grow_the_tail` | with sounds on, the recording finishes 0 ms after the stop |
| AC9 | [reading] | – | – |
| AC10 | [test] | `src-tauri/src/session.rs`, `esc_while_recording_cancels_at_once_with_no_tail` | already true |
| AC11 | [test] | `src-tauri/src/session.rs`, `a_quick_tap_has_no_tail_and_gives_nothing` | already true |
| AC12 | [test] | `src-tauri/src/session.rs`, `a_quarter_second_before_the_stop_is_not_a_tap` | the recording finishes 0 ms after the stop |
| AC13 | [test] | `src-tauri/src/session.rs`, `a_drop_or_a_discard_finishes_at_once_with_no_tail` | already true |
| AC14 | [test] | `src-tauri/src/session.rs`, `a_press_during_the_tail_ends_it_and_each_clip_pastes_its_own_words` | no tail cut in the press's `start`: `start` has no cut |
| AC15 | [test] | `src-tauri/src/session.rs`, `a_press_during_the_tail_starts_the_next_dictation_at_once` | the first dictation has no tail to press during: its recording finished at the stop |
| AC16 | [test] | `src-tauri/src/dictation.rs`, `samples_after_the_cut_are_not_in_the_clip` | `Samples::new` is a stub (`todo!()`) |
| AC17 | [test] | `src-tauri/src/session.rs`, `esc_during_the_tail_does_not_cancel_the_dictation` | the dictation has no tail for Esc to come in: its recording finished at the stop |
| AC18 | [test] | `src-tauri/src/session.rs`, `a_dictation_in_its_tail_is_busy` | 100 ms after the stop the recording has already finished: no tail |
| AC19 | [test] | `src-tauri/src/session.rs`, `the_traces_audio_ms_includes_the_tail` | `audio_ms` is 1000 |
| AC20 | [test] | `src-tauri/src/session.rs`, `the_traces_paste_ms_counts_from_the_stop` | `paste_ms` is about 4 ms: nothing waits for a tail |
| AC21 | [test] | `src-tauri/src/session.rs`, `a_mic_that_goes_quiet_in_the_tail_still_ends_it_on_time` | the recording finishes 0 ms after the stop, so there is no tail for the mic to go quiet in |
| AC22 | [test] | `src-tauri/src/session.rs`, `a_failed_speech_check_in_the_tail_keeps_650_ms` | the recording finishes 0 ms after the stop |
| AC23 | [test] | `src-tauri/src/session.rs`, `a_slow_speech_check_never_holds_the_tail_past_650_ms` | the recording finishes 0 ms after the stop |
| AC24 | [test] | `src-tauri/src/session.rs`, `every_failure_in_the_tail_keeps_the_audio_before_the_stop` | the quiet mic's recording finishes 0 ms after the stop, so no failure comes in a tail |
| AC25 | [test] | `src-tauri/src/session.rs`, `a_mic_that_fails_after_the_tail_says_couldnt_add_your_words` | Writing never shows: the mic's error comes first |
| AC26 | [after apply] | – | – |
| AC27 | [after apply] | – | – |
| AC28 | [after apply] | – | – |
| AC29 | [reading] | – | – |
| AC30 | [reading] | – | – |
| AC31 | [test] | `src-tauri/src/session.rs`, `a_mic_that_never_opened_says_couldnt_add_your_words_with_no_tail` | already true |

## Stubs

- `src-tauri/src/session.rs`: `pub type TailCut = Arc<dyn Fn() + Send + Sync>;` (a type, no behaviour; the fake builds one with `Arc::new`)
- `src-tauri/src/session.rs`: `trait Recording { fn heard(&self) -> usize; fn latest(&self, samples: usize) -> (Vec<f32>, usize); fn cut(&self) -> TailCut; }`, each `todo!()` in `impl Recording for dictation::Recording`
- `src-tauri/src/dictation.rs`: `pub(crate) struct Samples;`
- `src-tauri/src/dictation.rs`: `Samples::new() -> Self`
- `src-tauri/src/dictation.rs`: `Samples::set_format(&self, rate: u32, channels: u16)`
- `src-tauri/src/dictation.rs`: `Samples::keep(&self, data: &[f32])`
- `src-tauri/src/dictation.rs`: `Samples::cut(&self)`
- `src-tauri/src/dictation.rs`: `Samples::clip(&self) -> Vec<f32>`
