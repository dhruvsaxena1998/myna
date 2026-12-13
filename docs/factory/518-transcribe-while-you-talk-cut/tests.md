---
frozen: db0172378da560628f1f70125b610328c8cab256
signed: owner
---

59 criteria are `[test]`: 53 tests are red and 6 are `already true` (AC7, AC8, AC11, AC53, AC55, AC57). No row needs the owner.

The session tests run on fakes in `session.rs`: a speech sample holds its position in the recording plus one, and the fake model answers `r<first>to<last>` of the speech it hears, so a pasted text names the audio each chunk got. The fake recording's `new_audio` hands over 0.5 s of the audio before the stop at each call, and the fake speech check can fail, crash or wait at a chosen read. A test second is 1 ms. Most session tests are red at a step that waits for the reader (`timed out waiting for …`), so the asserts after it run only once the build adds it.

The stubs leave dead-code warnings in the non-test build until the builder uses them.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `src-tauri/src/voice.rs`, `transcribe_while_you_talk_is_on_unless_switched_off` | `voice::get` doesn't read `voice_live`: a stored "0" still loads as on |
| AC2 | [test] | `src-tauri/src/voice.rs`, `saving_writes_every_key_as_text_and_an_unset_key_as_empty` | `voice::set` doesn't write `voice_live` |
| AC3 | [test] | `src-tauri/src/runtime.rs`, `only_parakeet_gguf_can_transcribe_while_you_talk` | `runtime::live` is a stub (`todo!()`) |
| AC4 | [test] | `src-tauri/src/models.rs`, `the_model_list_says_which_models_can_transcribe_while_you_talk` | `list` calls `runtime::live`, a stub (`todo!()`), and never sets `live` |
| AC5 | [test] | `tests/voice.spec.ts`, `transcribe while you talk is on Understand and greyed out for a model that can't use it` | the switch is still on Listen's Shortcuts: Understand's Speech-to-text section has no Transcribe while you talk row. Rewritten for Q45: Understand, not Listen; hidden with voice typing off; no switch when `models_list` fails; none on Listen. Passes against the row moved to Understand |
| AC6 | [screenshot] | – | – |
| AC7 | [test] | `src-tauri/src/session.rs`, `with_the_switch_off_a_dictation_takes_todays_path` | already true |
| AC8 | [test] | `src-tauri/src/session.rs`, `a_model_that_cant_use_the_switch_takes_todays_path` | already true |
| AC9 | [test] | `src-tauri/src/session.rs`, `three_pauses_give_three_chunks_while_held_and_one_at_release` | the reader isn't built: no read takes audio during the hold, so no chunk runs before the stop |
| AC10 | [test] | `src-tauri/src/session.rs`, `locked_and_menu_dictations_cut_the_same_as_held_ones` | the reader isn't built: no read takes audio during the hold, so no chunk runs before the stop, under Locked, Menu or the time limit |
| AC62 | [test] | `src-tauri/src/session.rs`, `the_path_is_decided_at_the_press` | the reader isn't built: no read takes audio during the hold, so no chunk runs during the first hold |
| AC11 | [test] | `src-tauri/src/session.rs`, `a_quick_tap_starts_no_chunk` | already true |
| AC12 | [test] | `src-tauri/src/chunks.rs`, `no_chunk_but_the_last_is_shorter_than_2_s` | `Cutter::new` is a stub (`todo!()`) |
| AC13 | [test] | `src-tauri/src/chunks.rs`, `a_chunk_ends_0_3_s_into_the_first_0_6_s_pause` | `Cutter::new` is a stub (`todo!()`) |
| AC14 | [test] | `src-tauri/src/chunks.rs`, `a_stretch_with_no_speech_joins_the_next_chunk` | `Cutter::new` is a stub (`todo!()`) |
| AC15 | [test] | `src-tauri/src/chunks.rs`, `chunks_cover_the_recording_once_in_order` | `Cutter::new` is a stub (`todo!()`) |
| AC16 | [test] | `src-tauri/src/session.rs`, `the_chunks_together_are_the_whole_clip` | the reader isn't built: no read takes audio during the hold, so three chunks never run during the hold |
| AC17 | [test] | `src-tauri/src/chunks.rs`, `at_20_s_the_cut_takes_the_longest_pause_in_the_last_10_s` | `Cutter::new` is a stub (`todo!()`) |
| AC18 | [test] | `src-tauri/src/chunks.rs`, `past_20_s_the_cut_waits_for_the_first_pause_up_to_30_s` | `Cutter::new` is a stub (`todo!()`) |
| AC19 | [test] | `src-tauri/src/chunks.rs`, `the_limits_count_from_the_first_speech` | `Cutter::new` is a stub (`todo!()`) |
| AC20 | [test] | `src-tauri/src/session.rs`, `reading_in_steps_cuts_where_the_whole_recording_would` | `Cutter::new` is a stub (`todo!()`), and no reader runs a speech check per read |
| AC21 | [test] | `src-tauri/src/session.rs`, `the_tails_audio_is_in_the_last_chunk` | the reader isn't built: no read takes audio during the hold, so three chunks never run during the hold |
| AC22 | [test] | `src-tauri/src/session.rs`, `a_stop_during_a_read_keeps_every_chunk_once` | the reader isn't built: no read takes audio during the hold, so the eighth read's check never comes |
| AC23 | [test] | `src-tauri/src/session.rs`, `a_press_during_the_tail_of_a_chunked_dictation_pastes_each_its_own_words` | the reader isn't built: no read takes audio during the hold, so three chunks never run during the hold |
| AC24 | [test] | `src-tauri/src/session.rs`, `a_short_silent_last_chunk_is_not_transcribed` | the reader isn't built: no read takes audio during the hold, so the first chunk never runs during the hold |
| AC25 | [test] | `src-tauri/src/session.rs`, `a_silent_chunked_dictation_is_nothing_heard_with_no_model_run` | the reader isn't built: no read takes audio during the hold, so the reads never take the audio |
| AC26 | [test] | `src-tauri/src/session.rs`, `empty_chunk_texts_leave_no_double_space` | `joined` is a stub (`todo!()`) |
| AC27 | [test] | `src-tauri/src/session.rs`, `rules_and_cleanup_run_once_on_the_joined_text` | the reader isn't built: no read takes audio during the hold, so the first chunk never runs during the hold |
| AC28 | [test] | `src-tauri/src/session.rs`, `queued_chunks_are_waited_for_with_no_deadline` | the reader isn't built: no read takes audio during the hold, so no chunk is queued |
| AC29 | [test] | `src-tauri/src/session.rs`, `chunked_dictations_paste_in_the_order_they_were_let_go` | the reader isn't built: no read takes audio during the hold, so no chunk runs during the hold |
| AC30 | [test] | `src-tauri/src/session.rs`, `a_chunked_dictations_trace_counts_its_wait_from_the_end_of_the_tail` | the reader isn't built: no read takes audio during the hold, so no chunk runs during the hold |
| AC31 | [test] | `src-tauri/src/session.rs`, `a_failed_chunk_sends_the_dictation_to_todays_path` | the reader isn't built: no read takes audio during the hold, so no chunk runs, so none fails |
| AC32 | [test] | `src-tauri/src/session.rs`, `empty_chunks_with_speech_heard_take_todays_path` | the reader isn't built: no read takes audio during the hold, so no chunk runs, so none comes back empty |
| AC33 | [test] | `src-tauri/src/session.rs`, `a_failed_speech_check_sends_the_dictation_to_todays_path` | the reader isn't built: no read takes audio during the hold, so no read's speech check runs |
| AC34 | [test] | `src-tauri/src/session.rs`, `todays_path_failing_after_a_fallback_fails_the_dictation` | the reader isn't built: no read takes audio during the hold, so no chunk runs, so none fails |
| AC63 | [test] | `src-tauri/src/session.rs`, `a_chunked_dictation_fails_loudly_as_today_when_the_speech_thread_or_the_mic_is_gone` | the reader isn't built: no read takes audio during the hold, so no chunk runs during the hold |
| AC35 | [test] | `src-tauri/src/session.rs`, `no_fault_pastes_part_of_a_dictation` | the reader isn't built: no read takes audio during the hold, so no fault in the matrix can fire |
| AC66 | [test] | `src-tauri/src/session.rs`, `a_crash_in_the_reader_fails_the_dictation_loudly` | the reader isn't built: no read takes audio during the hold, so no read's check runs, so none crashes |
| AC36 | [test] | `src-tauri/src/session.rs`, `esc_discard_or_drop_stops_every_queued_chunk` | the reader isn't built: no read takes audio during the hold, so no chunk runs or is queued |
| AC37 | [test] | `src-tauri/src/session.rs`, `a_chunk_running_at_esc_is_thrown_away` | the reader isn't built: no read takes audio during the hold, so no chunk runs at Esc |
| AC38 | [test] | `src-tauri/src/session.rs`, `a_second_dictation_never_gets_the_firsts_chunks_or_lines` | the reader isn't built: no read takes audio during the hold, so the reads never take the audio. Rewritten for Q44: model runs take 150 ms, so the first dictation still has chunks queued when the check runs. Passes on the round 1 build |
| AC39 | [test] | `src-tauri/src/session.rs`, `a_mic_that_fails_to_start_queues_no_chunk_and_fails_at_release` | no reader: `new_audio` is never called |
| AC40 | [test] | `src-tauri/src/session.rs`, `the_pinned_model_is_neither_freed_nor_swapped_until_the_dictation_ends` | the reader isn't built: no read takes audio during the hold, so no chunk runs on the pinned model |
| AC41 | [test] | `src-tauri/src/session.rs`, `a_pinned_model_that_cant_load_again_fails_the_dictation_with_the_load_error` | the reader isn't built: no read takes audio during the hold, so no chunk runs, so none fails |
| AC64 | [test] | `src-tauri/src/session.rs`, `a_pinned_model_deleted_before_it_loads_fails_the_dictation_with_the_load_error` | the reader isn't built: no read takes audio during the hold, so the reads never take the audio |
| AC61 | [test] | `src-tauri/src/session.rs`, `a_second_dictation_on_another_model_waits_for_the_firsts_model` | the reader isn't built: no read takes audio during the hold, so the reads never take the audio. Rewritten for Q44: model runs take 150 ms, so the first dictation still has chunks queued when the check runs. Passes on the round 1 build |
| AC42 | [test] | `src-tauri/src/session.rs`, `a_meeting_chunk_on_another_model_never_swaps_the_pinned_model_out` | the reader isn't built: no read takes audio during the hold, so no chunk runs |
| AC43 | [test] | `src-tauri/src/session.rs`, `every_chunk_gets_the_words_to_remember` | the reader isn't built: no read takes audio during the hold, so no chunk runs |
| AC44 | [test] | `src-tauri/src/session.rs`, `listening_carries_the_dictations_id` | no reader takes the audio, and `Listening` carries an id of 0 |
| AC45 | [test] | `src-tauri/src/session.rs`, `the_lines_event_sends_the_last_three_chunk_texts` | no lines event: no reader, and `World::lines` is never called |
| AC46 | [test] | `src-tauri/src/session.rs`, `more_says_whether_speech_still_waits_for_its_text` | the reader isn't built: no read takes audio during the hold, so the reads never take the audio |
| AC65 | [test] | `src-tauri/src/session.rs`, `no_lines_event_after_a_failure` | the reader isn't built: no read takes audio during the hold, so no chunk or read check runs, so no failure |
| AC47 | [test] | `src-tauri/src/pill.rs`, `the_pill_payloads_add_the_id_and_the_lines` | `listening_payload` is a stub (`todo!()`) |
| AC48 | [reading] | – | – |
| AC49 | [test] | `src-tauri/src/dictation.rs`, `what_the_recording_gave_and_the_rest_are_the_whole_clip` | `Samples::new_audio` is a stub (`todo!()`) |
| AC50 | [test] | `src-tauri/src/dictation.rs`, `the_streamed_clip_stops_at_the_tail_cut` | `Samples::new_audio` is a stub (`todo!()`) |
| AC51 | [test] | `src-tauri/src/dictation.rs`, `a_failed_mic_is_the_error_of_the_new_audio_and_of_finish` | `Recording::from_parts` is a stub (`todo!()`) |
| AC52 | [reading] | – | – |
| AC53 | [test] | `src-tauri/src/trace.rs`, `the_speech_to_text_step_keeps_its_path_reason_and_model_time` | already true |
| AC54 | [test] | `tests/stats.spec.ts`, `speed uses the model's own time when the trace has it` | speed divides by each step's `ms` and ignores `model_ms` |
| AC55 | [test] | `tests/traces.spec.ts`, `a trace with a chunked speech-to-text step opens as any other` | already true |
| AC56 | [reading] | – | – |
| AC57 | [test] | `src-tauri/src/trace.rs`, `step_settings_with_keys_this_build_doesnt_know_still_load` | already true |
| AC58 | [reading] | – | – |
| AC59 | [after apply] | – | – |
| AC60 | [reading] | – | – |

## Stubs

- `src-tauri/src/chunks.rs`: `pub struct Cutter;`
- `src-tauri/src/chunks.rs`: `pub struct Rest { pub chunk: (usize, usize), pub speech: bool, pub heard: bool }`
- `src-tauri/src/chunks.rs`: `pub fn Cutter::new() -> Self`
- `src-tauri/src/chunks.rs`: `pub fn Cutter::read(&mut self, from: usize, to: usize, found: &[(usize, usize)]) -> Vec<(usize, usize)>`
- `src-tauri/src/chunks.rs`: `pub fn Cutter::rest(&mut self, from: usize, len: usize, found: &[(usize, usize)]) -> Rest`
- `src-tauri/src/dictation.rs`: `pub(crate) fn Samples::new_audio(&self) -> Vec<f32>`
- `src-tauri/src/dictation.rs`: `pub(crate) fn Recording::from_parts(stop: Sender<()>, done: Receiver<Result<(), String>>, samples: Arc<Samples>) -> Self`
- `src-tauri/src/dictation.rs`: `pub fn Recording::new_audio(&self) -> Result<Vec<f32>, String>`
- `src-tauri/src/voice.rs`: `#[serde(default)] pub live: bool` on `Voice`; `get` sets it to `true`, `set` doesn't write it
- `src-tauri/src/models.rs`: `#[serde(default, skip_serializing)] pub live: bool` on `Model`, never set (`skip_serializing` keeps `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` green until `add` leaves the field out itself)
- `src-tauri/src/runtime.rs`: `pub fn live(m: &models::Model) -> bool`
- `src-tauri/src/pill.rs`: `pub fn listening_payload(hold: bool, key: &str, limit: u64, id: i64) -> serde_json::Value`
- `src-tauri/src/pill.rs`: `pub fn lines_payload(id: i64, lines: &[String], more: bool) -> (&'static str, serde_json::Value)`
- `src-tauri/src/session.rs`: `fn new_audio(&self) -> Result<Vec<f32>, String>` on `trait Recording`; the `dictation::Recording` impl forwards to the stub above
- `src-tauri/src/session.rs`: `fn lines(&self, id: i64, lines: &[String], more: bool)` on `trait World`; `Mac`'s is `todo!()`
- `src-tauri/src/session.rs`: `id: i64` on `Pill::Listening`; `start` passes `0`
- `src-tauri/src/session.rs`: `fn joined(texts: &[String]) -> String`
- `src/lib/trace.ts`: `type Stt = { path: "chunks" | "whole"; reason: string | null; model_ms: number }` in `Step`'s `settings`
