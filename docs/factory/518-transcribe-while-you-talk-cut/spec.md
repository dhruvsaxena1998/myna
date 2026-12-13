---
id: 518
title: "Transcribe while you talk: cut at pauses, paste faster"
issue: https://github.com/dhruvsaxena1998/myna/issues/518
created: 2026-12-13
---

## Summary

Slice 1 of #542. With the new switch on and Parakeet TDT v3 GGUF active, Myna cuts the recording into [dictation chunks](context.md#glossary) at pauses while the dictation records, transcribes each one on the speech thread, and at the release transcribes only the [last chunk](context.md#glossary) and pastes the joined text.
Any failure sends the dictation to [today's path](context.md#glossary) on the whole recording. The chunk texts go to the pill as data, and the pill doesn't draw them yet.
Out of scope: the 1.5 s deadline, the faster fallback and the real-model test (#543), drawing the lines (#517), today's cut (#519), meetings (#515).
Risk tier: high. 66 criteria: 59 by test, 5 by reading, 1 by screenshot, 1 after apply.

## Problem

Myna transcribes a dictation only after the key goes up, so the wait after the release grows with the length of the recording. A 3-minute dictation on Parakeet TDT v3 waited 2.8 s for speech-to-text (trace 163, in #518). On the 5:40 recording, today's path spends 5.4 s of model time after the release ([research](research/todays-cut-on-the-long-recording.md)). Today's path loses no sentence on that recording (Q5), so the gain of this job is the wait. Everyone who dictates for more than a few seconds on the default model pays it.

## What changes

- Understand has a new switch, "Transcribe while you talk", on by default, as the last row of the Speech-to-text section, after Unload after, shown while voice typing is on (Q45). When the model list fails to load, Understand shows its error state as today, with no switch. With a voice typing model other than Parakeet TDT v3 GGUF active, or with none active, the switch is greyed out with "Not available for this model", and its stored value stays as it was (#518, Q2, Q33, Q45). Its description is "Transcribes while you talk." (Q8).
- With the switch on and Parakeet TDT v3 GGUF active at the press, the dictation takes the [chunks path](context.md#glossary). Held, locked and menu dictations all take it. With the switch off, or with another model, nothing changes but the dictation's id on `Listening`, which the pill doesn't draw (Q1, Q2, Q13).
- While the dictation records (the key held, or a locked or menu dictation running), Myna [reads](context.md#glossary) the new audio every 0.5 s, runs the [speech check](context.md#glossary) on it, and cuts a chunk at a [pause](context.md#glossary) (Q6):
  - A chunk ends at the first pause of 0.6 s or more once it holds speech and is at least 2 s long. The cut falls 0.3 s into the pause.
  - At 20 s with no such pause, the cut falls in the middle of the longest pause in the chunk's last 10 s.
  - With no pause there either, Myna looks on past 20 s and cuts in the middle of the first pause it finds, up to 30 s. Only at 30 s does it cut where it is.
  - A stretch with no speech never ends a chunk. It joins the next chunk, so quiet words in it still reach the model.
  - The 20 s and the 30 s count from the chunk's first speech, not from its start (Q7).
- Each finished chunk goes to the speech thread with the [pinned model](context.md#glossary) and the user's words to remember.
- The release keeps the [tail](context.md#glossary). The tail's audio is part of the last chunk. A press during the tail works as today (Q3).
- At the release, Myna transcribes only the last chunk, and waits for every chunk still queued, with no deadline. The text is the chunk texts, trimmed, empty ones skipped, joined with one space, in order. Rules cleanup, LLM cleanup and the paste then run on it as today.
- A last chunk with no speech in it is not transcribed, whatever its length (Q32). A recording with no speech anywhere ends with "Didn’t hear anything", as today, and the model doesn't run at the release.
- Myna sends the dictation to [today's path](context.md#glossary) on the whole recording, the cut at pauses of at most 30 s, when (Q2, Q5):
  - a chunk fails (`reason: "chunk_failed"`),
  - a chunk with speech in it gives empty text, the last chunk included when it holds speech (`reason: "empty"`, Q9),
  - the speech check fails during the hold or on the audio after the last read (`reason: "check_failed"`).
- Once a chunk fails, a chunk with speech in it gives empty text, or the speech check fails, Myna cuts no more chunks for that dictation, its queued chunks do nothing, and it sends no more lines events for it (Q31).
- A mic that fails fails the dictation at the release with its error, as today. A pinned model that can't load, because it was deleted before it loaded or after a failed run freed it, fails the dictation with the load error: "Couldn’t add your words", nothing pasted (Q30). A crash in the reader, in the speech check or the cut, fails the dictation at the release with the crash's message: "Couldn’t add your words", nothing pasted, no fallback to today's path, and no new `reason` (Q35). That holds in dev builds and tests; in the shipped app any crash closes Myna today, which #544 handles. A quit loses the dictation, as today (Q4).
- Each dictation has a [token](context.md#glossary). A chunk job whose token has ended does nothing: no model run, no lines event, nothing in the trace. Esc, a discard, a drop, a paste and a failure end it. A fallback stops the chunk work at once: no more chunks are cut, and queued ones do nothing. The token and its pin last until the dictation ends (Q12).
- The model id is pinned at the press. Every chunk, the fallback and the trace's `model` use it. While a chunks-path dictation lives, a model pick, a download, a delete and the unload timer free and load nothing in the dictation slot. After the dictation ends, Myna loads the pick once. A meeting chunk on another model uses meeting notes' own slot meanwhile.
- The pill gets data it doesn't draw yet (Q1, Q2): `Listening` carries the dictation's id, and a new [lines event](context.md#glossary) carries the id, the last three non-empty chunk texts, oldest first, and `more`. The pill's UI doesn't change; #517 draws them.
- The [trace](context.md#glossary)'s speech-to-text step gets `path`, `reason` and `model_ms` in its settings. `load_ms` counts from the end of the tail to the [wait start](context.md#glossary). The step's `ms` counts from the wait start to the text. Stats for nerds' model speed uses `model_ms` when a trace has it.

How: [design.md](design.md).

## Must never happen

1. **A dictation loses words it heard** (data loss; [Q1](questions.md#q1-the-goal-in-my-words), [Q2](questions.md#q2-slice-into-tickets), [Q4](questions.md#q4-quit-during-a-chunked-dictation), [Q5](questions.md#q5-todays-path-already-cuts-long-audio-at-30-s), [Q9](questions.md#q9-a-chunk-with-speech-that-comes-back-empty)). The failure model the interview settled: Myna survives a chunk that fails, chunks that come back empty with speech heard and a speech check that fails, by today's path on the whole recording, and a slow chunk, by waiting for it. It fails loudly and pastes nothing when the mic fails, when the pinned model can't load ([Q30](questions.md#q30-the-pinned-model-deleted-before-it-could-load-or-after-a-failed-run-freed-it)), when the reader crashes ([Q35](questions.md#q35-a-reader-panic-in-the-shipped-app-ends-myna-not-only-the-reader)), when today's path fails after a fallback, when the speech thread is gone, and when the mic doesn't stop within 10 s, all as today. A quit loses the dictation, as today ([Q4](questions.md#q4-quit-during-a-chunked-dictation)), and so does a crash in the shipped app, which closes Myna (A19, [#544](https://github.com/dhruvsaxena1998/myna/issues/544)). Failure states:
   - the first, a middle or the last chunk fails, or one still queued at the release fails: [AC31](#todays-path-as-the-fallback), [AC35](#todays-path-as-the-fallback)
   - a chunk with speech in it, or every chunk, gives empty text: [AC32](#todays-path-as-the-fallback), [AC35](#todays-path-as-the-fallback)
   - the speech check fails on the first read, a later read, or the audio after the last read: [AC33](#todays-path-as-the-fallback), [AC35](#todays-path-as-the-fallback)
   - the audio between the last read and the stop, and the tail's audio: [AC21](#the-release-and-the-joined-text), [AC16](#the-cut-while-the-key-is-held)
   - a read in progress when the key goes up: [AC22](#the-release-and-the-joined-text)
   - a chunk still queued at the release, or a slow one: [AC28](#the-release-and-the-joined-text)
   - the streamed audio differs from the whole clip: [AC49](#the-recording), [AC50](#the-recording)
   - the chunks miss or repeat a stretch of audio: [AC15](#the-cut-while-the-key-is-held), [AC16](#the-cut-while-the-key-is-held)
   - the mic fails to start, which fails loudly: [AC39](#one-token-per-dictation), [AC35](#todays-path-as-the-fallback)
   - today's path fails after the fallback, which fails loudly: [AC34](#todays-path-as-the-fallback)
   - the pinned model deleted before it loaded, or after a failed run freed it, which fails loudly: [AC64](#the-pinned-model), [AC41](#the-pinned-model)
   - the speech thread is gone, or the mic doesn't stop within 10 s, which fail loudly as today: [AC63](#todays-path-as-the-fallback)
   - the reader crashes in the speech check or the cut, during the hold or in a read in progress at the stop, which fails loudly: [AC66](#todays-path-as-the-fallback)
   - the switch turned off or the model changed during the dictation, so its path must not change partway: [AC62](#which-path-a-dictation-takes), [AC40](#the-pinned-model)
2. **One dictation's words, lines or model runs reach another** ([Q1](questions.md#q1-the-goal-in-my-words), [Q3](questions.md#q3-the-release-tail-now-exists), [Q28](questions.md#q28-two-dictations-never-share-an-id)). Failure states:
   - Esc, a discard or a drop with chunks queued: [AC36](#one-token-per-dictation)
   - a chunk running when its token ends: [AC37](#one-token-per-dictation)
   - a second dictation while the first still has chunks queued: [AC38](#one-token-per-dictation)
   - a press during the tail: [AC23](#the-release-and-the-joined-text)
   - two dictations started in the same millisecond: [AC44](#the-data-for-the-pill)
3. **One dictation mixes two models, or its model is freed under it** ([#518](https://github.com/dhruvsaxena1998/myna/issues/518), [Q19](questions.md#q19-the-pin-holds-against-a-queued-preload-and-the-release-reads-the-pinned-id), [Q26](questions.md#q26-a-second-press-on-another-model-and-the-switch-changed-during-a-dictation)). Failure states:
   - the user picks another model during the dictation: [AC40](#the-pinned-model)
   - a preload job queued before the press runs during the dictation: [AC40](#the-pinned-model)
   - a second dictation pressed on another model while the first still pins its model: [AC61](#the-pinned-model)
   - the model is deleted during the dictation: [AC40](#the-pinned-model)
   - the unload timer fires during the dictation: [AC40](#the-pinned-model)
   - a download of the picked model ends during the dictation: [AC40](#the-pinned-model)
   - a meeting chunk on another model during the dictation: [AC42](#the-pinned-model)
   - the pinned model must load again and can't, which fails loudly: [AC41](#the-pinned-model), [AC64](#the-pinned-model)
4. **Dictations paste out of order, twice, or never** ([`04-dictation.md`](../../wiki/product/stories/04-dictation.md); [job 482](../482-speech-to-text-on-its-own/spec.md), AC4). Failure states:
   - the first dictation's mic is slow to stop: [AC29](#the-release-and-the-joined-text)
   - a press during the tail: [AC23](#the-release-and-the-joined-text)
   - a lock held while code that takes the same lock runs: [AC58](#data-an-older-build-reads)
5. **The switch changes anything when it is off or can't apply, beyond the dictation's id on `Listening`** ([Q1](questions.md#q1-the-goal-in-my-words), [Q13](questions.md#q13-the-id-is-the-one-change-with-the-switch-off)). Failure states:
   - the switch off: [AC7](#which-path-a-dictation-takes)
   - the switch on with a model that can't use it: [AC8](#which-path-a-dictation-takes)
6. **A chunk is cut inside speech before its 30 s, holds only silence, or is under 2 s and not the last** ([Q6](questions.md#q6-never-cut-in-the-middle-of-speech), [#518](https://github.com/dhruvsaxena1998/myna/issues/518)). Failure states:
   - pauses 1 s apart: [AC12](#the-cut-while-the-key-is-held)
   - a long silence between two sentences: [AC14](#the-cut-while-the-key-is-held)
   - a long silence before the first speech: [AC19](#the-cut-while-the-key-is-held)
   - speech with short pauses only: [AC17](#the-cut-while-the-key-is-held), [AC18](#the-cut-while-the-key-is-held)
   - speech with no pause at all: [AC18](#the-cut-while-the-key-is-held)
   - random layouts of speech: [AC15](#the-cut-while-the-key-is-held)
7. **An older Myna breaks on data this build wrote** ([`AGENTS.md`](../../../AGENTS.md), *Compatibility*; [Q17](questions.md#q17-live-stays-out-of-a-saved-custom-model)). Failure states:
   - the `voice_live` setting: [AC1](#the-switch), [AC56](#data-an-older-build-reads)
   - the new keys in the speech-to-text step's settings: [AC56](#data-an-older-build-reads), [AC57](#data-an-older-build-reads)
   - the `live` field, kept out of the saved JSON of a model added under Advanced: [AC56](#data-an-older-build-reads)

## Acceptance criteria

Unless a criterion says otherwise, a session test runs with `voice_live` on, an active model whose engine is `parakeet-gguf`, and the fake recording handing over its audio in 0.5 s steps.

### The switch

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | With no `voice_live` row, `voice::get` gives `live: true`. With `voice_live` stored off, it gives `false`. A `Voice` JSON with no `live` field reads `live: true`. Proved by: `src-tauri/src/voice.rs`, `transcribe_while_you_talk_is_on_unless_switched_off`. |
| AC2 | [test] | `voice::set` stores `live` under `voice_live`. Saving the defaults writes `("voice_live", "1")` beside the other voice typing keys. Proved by: `src-tauri/src/voice.rs`, `saving_writes_every_key_as_text_and_an_unset_key_as_empty`. |
| AC3 | [test] | `runtime::live` is true for the catalog model `parakeet-tdt-v3-gguf`. It is false for `parakeet-tdt-v3`, `parakeet-unified-en`, each Whisper model in the catalog, `apple-speech`, Desert Ant Voz, a model added under Advanced on each engine of `models::ENGINES`, and an unknown id. Proved by: `src-tauri/src/runtime.rs`, `only_parakeet_gguf_can_transcribe_while_you_talk`. |
| AC4 | [test] | `models::list` gives each model of the `stt` and `meeting_stt` tasks a `live` field equal to `runtime::live` for it. Proved by: `src-tauri/src/models.rs`, `the_model_list_says_which_models_can_transcribe_while_you_talk`. |
| AC5 | [test] | On Understand, with voice typing on and an active voice typing model whose `live` is true, the last row of the Speech-to-text section is a switch named "Transcribe while you talk". It is on when the saved `live` is true or missing, and a click calls `voice_set` with `live: false`. Its description is "Transcribes while you talk." (Q8). With an active model whose `live` is false, and with no active voice typing model, the switch is disabled, shows the saved value, and its description is "Not available for this model"; nothing calls `voice_set` (Q33). With voice typing off, the row isn't shown. With `models_list` failing, Understand shows "Myna couldn't list its models" and no switch (Q45). Listen has no such row. Proved by: `tests/voice.spec.ts`, `transcribe while you talk is on Understand and greyed out for a model that can't use it`. |
| AC6 | [screenshot] | Understand in light and in dark: the switch on Parakeet TDT v3 GGUF, and the switch greyed out on Apple Speech. |

### Which path a dictation takes

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | With `voice_live` off, a 25 s dictation with three 0.6 s pauses takes today's path: the model runs no audio during the hold, no lines event is sent, a model picked during the hold is the one used at the release, the model gets the whole clip once, and the speech-to-text step's settings are null. Proved by: `src-tauri/src/session.rs`, `with_the_switch_off_a_dictation_takes_todays_path`. |
| AC8 | [test] | With `voice_live` on and an active model whose `runtime::live` is false, the dictation of AC7 behaves as AC7 says. Proved by: `src-tauri/src/session.rs`, `a_model_that_cant_use_the_switch_takes_todays_path`. |
| AC9 | [test] | A dictation whose speech has three 0.6 s pauses: three chunks reach the model before the stop and the last chunk after it. The pasted text is the four chunk texts in order, joined with one space. The speech-to-text step's settings are `{"path": "chunks", "reason": null, "model_ms": <the sum of the four runs' model time>}`. Proved by: `src-tauri/src/session.rs`, `three_pauses_give_three_chunks_while_held_and_one_at_release`. |
| AC10 | [test] | The dictation of AC9 cuts the same chunks and pastes the same text when it is locked (`Do::Start`, `Do::Lock`, then `Do::Stop`), when the menu starts and stops it (`toggle` twice), and when the menu's dictation stops at its time limit. Proved by: `src-tauri/src/session.rs`, `locked_and_menu_dictations_cut_the_same_as_held_ones`. |
| AC62 | [test] | The switch turned off, and another model picked, during the hold of a chunks-path dictation: that dictation stays on the chunks path on the pinned model and writes `path: "chunks"`, and the next dictation takes today's path (A8, Q26). Proved by: `src-tauri/src/session.rs`, `the_path_is_decided_at_the_press`. |
| AC11 | [test] | A quick tap and a drop queue no chunk and run no audio on the model. Proved by: `src-tauri/src/session.rs`, `a_quick_tap_starts_no_chunk`. |

### The cut while the key is held

Positions are seconds into the recording. AC12 to AC15, AC17 to AC19 test the pure cut in `src-tauri/src/chunks.rs` on speech ranges.

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | Speech of 0.4 s with pauses of 0.6 s between, for 12 s: every chunk but the last is at least 2 s long, and each cut falls 0.3 s into a pause. Proved by: `src-tauri/src/chunks.rs`, `no_chunk_but_the_last_is_shorter_than_2_s`. |
| AC13 | [test] | Speech from 0 to 3 s, a 0.8 s pause, then speech: the first chunk ends at 3.3 s. Cut in reads of 0.1 s, the read that ends at 3.5 s cuts nothing, and the read that ends at 3.6 s cuts at 3.3 s, before the pause ends. Cut in reads of 0.5 s, the read that ends at 3.5 s cuts nothing, and the read that ends at 4.0 s cuts at 3.3 s. Proved by: `src-tauri/src/chunks.rs`, `a_chunk_ends_0_3_s_into_the_first_0_6_s_pause`. |
| AC14 | [test] | Speech from 0 to 3 s, silence from 3 to 13 s, speech from 13 to 16 s, then silence: the first chunk ends at 3.3 s, and the second runs from 3.3 s to 16.3 s, so the silence joins the speech after it and no chunk holds only silence. Proved by: `src-tauri/src/chunks.rs`, `a_stretch_with_no_speech_joins_the_next_chunk`. |
| AC15 | [test] | For 500 random layouts of speech ranges from 0 to 120 s, cut in reads of 0.5 s and ended at a random stop: the chunks and the last stretch cover every sample from 0 to the end once, in order. Every chunk but the last holds speech, is at least 2 s long, and ends at most 30 s after its first speech. No cut that comes before 30 s after the chunk's first speech falls inside a speech range. Proved by: `src-tauri/src/chunks.rs`, `chunks_cover_the_recording_once_in_order`. |
| AC16 | [test] | In the session, the audio of every chunk the model got, followed by the last chunk, equals the clip `finish` returned, sample for sample. Proved by: `src-tauri/src/session.rs`, `the_chunks_together_are_the_whole_clip`. |
| AC17 | [test] | Speech from 0 to 25 s with pauses of 0.2 s at 12 s and 0.4 s at 16 s, and no pause of 0.6 s: the first chunk ends at 16.2 s, the middle of the longest pause between 10 s and 20 s. Proved by: `src-tauri/src/chunks.rs`, `at_20_s_the_cut_takes_the_longest_pause_in_the_last_10_s`. |
| AC18 | [test] | Speech from 0 to 24 s, a 0.2 s pause, then speech to 60 s with no pause: the first chunk ends at 24.1 s, the middle of the first pause after 20 s. The second chunk is cut at 54.2 s, 30 s after its first speech. Proved by: `src-tauri/src/chunks.rs`, `past_20_s_the_cut_waits_for_the_first_pause_up_to_30_s`. |
| AC19 | [test] | Silence from 0 to 25 s, speech from 25 to 37 s, then a 0.8 s pause: the first chunk runs from 0 to 37.3 s, because the 20 s and the 30 s count from the chunk's first speech (Q7). Proved by: `src-tauri/src/chunks.rs`, `the_limits_count_from_the_first_speech`. |
| AC20 | [test] | The speech check of each read gets the read's new audio and the 1 s before it. The cuts the session makes in 0.5 s reads equal the cuts `chunks.rs` makes on the ranges of the whole recording. Proved by: `src-tauri/src/session.rs`, `reading_in_steps_cuts_where_the_whole_recording_would`. |

### The release and the joined text

| AC | Check | Criterion |
|---|---|---|
| AC21 | [test] | With speech after the stop, so the tail grows, the last chunk's audio runs from the last cut to the end of the clip, the tail included, and its text ends the pasted text. Proved by: `src-tauri/src/session.rs`, `the_tails_audio_is_in_the_last_chunk`. |
| AC22 | [test] | With the speech check held 50 ms on each read, a stop during a read: every chunk that read cuts reaches the model once, and the pasted text has every chunk's words once. Proved by: `src-tauri/src/session.rs`, `a_stop_during_a_read_keeps_every_chunk_once`. |
| AC23 | [test] | A press 100 ms and 400 ms into a chunks-path dictation's tail, by the shortcut and by the menu: the old dictation pastes its own chunk texts first, and the new one's audio reaches only its own chunks. Proved by: `src-tauri/src/session.rs`, `a_press_during_the_tail_of_a_chunked_dictation_pastes_each_its_own_words`. |
| AC24 | [test] | A last chunk of 1.5 s and one of 3 s, each with no speech in it, don't reach the model, and the pasted text is the earlier chunks' texts (Q32). A last chunk of 1.5 s with speech in it reaches the model. Proved by: `src-tauri/src/session.rs`, `a_short_silent_last_chunk_is_not_transcribed`. |
| AC25 | [test] | A chunks-path recording with no speech anywhere shows "Didn’t hear anything" and saves the trace with outcome `nothing_heard`. The model runs nothing after the stop, and the speech check doesn't run on the whole clip. Proved by: `src-tauri/src/session.rs`, `a_silent_chunked_dictation_is_nothing_heard_with_no_model_run`. |
| AC26 | [test] | The join of the chunk texts `"One."`, `""`, `"  "` and `" Two. "` gives `"One. Two."`: no double space, no space at either end, and no line break. Proved by: `src-tauri/src/session.rs`, `empty_chunk_texts_leave_no_double_space`. |
| AC27 | [test] | Dictate with cleanup on the chunks path runs rules cleanup once and LLM cleanup once, both on the joined text, and pastes the cleaned text. The trace has one speech-to-text step, one rules step and one cleanup step. Proved by: `src-tauri/src/session.rs`, `rules_and_cleanup_run_once_on_the_joined_text`. |
| AC28 | [test] | With each model run held 300 ms, a dictation let go with three chunks still queued waits for all of them, and pastes the joined text with `path: "chunks"` and `reason: null`. Proved by: `src-tauri/src/session.rs`, `queued_chunks_are_waited_for_with_no_deadline`. |
| AC29 | [test] | Two chunks-path dictations, the first one's `finish` held until the second has stopped: they paste in the order they were let go. Proved by: `src-tauri/src/session.rs`, `chunked_dictations_paste_in_the_order_they_were_let_go`. |
| AC30 | [test] | A chunks-path trace: `load_ms` is the time from the end of the tail to the wait start, the speech-to-text step's `ms` is the time from the wait start to the joined text, and `paste_ms` counts from the stop. With a chunk running at the end of the tail, `load_ms` is 0. With the pinned model loaded and idle at the end of the tail, `load_ms` is 0. With the model loading at the end of the tail, `load_ms` covers the load (Q18). Proved by: `src-tauri/src/session.rs`, `a_chunked_dictations_trace_counts_its_wait_from_the_end_of_the_tail`. |

### Today's path as the fallback

| AC | Check | Criterion |
|---|---|---|
| AC31 | [test] | For the first chunk, a middle chunk, a chunk still queued at the release (each model run held 300 ms), and the last chunk failing once: the model gets the whole clip after the failure, the chunks queued after the failure don't run on the model, no chunk is cut after the failure, the pasted text is the whole clip's text, and the step's settings are `{"path": "whole", "reason": "chunk_failed", "model_ms": <the whole run's model time>}`. Proved by: `src-tauri/src/session.rs`, `a_failed_chunk_sends_the_dictation_to_todays_path`. |
| AC32 | [test] | For the first chunk, a middle chunk, the last chunk with speech in it, and every chunk giving empty text (or only spaces): the model gets the whole clip, no chunk is cut after the empty one, the pasted text is the whole clip's text, and the step's settings have `path: "whole"` and `reason: "empty"` (Q9). Proved by: `src-tauri/src/session.rs`, `empty_chunks_with_speech_heard_take_todays_path`. |
| AC33 | [test] | The speech check fails on the first read, on the third read, and on the audio after the last read. From the failure on, no chunk is cut and queued chunks don't run. At the release the dictation takes today's path on the whole clip, today's nothing-heard check included, and the step's settings have `path: "whole"` and `reason: "check_failed"`. Proved by: `src-tauri/src/session.rs`, `a_failed_speech_check_sends_the_dictation_to_todays_path`. |
| AC34 | [test] | After a fallback, a model run that fails on the whole clip too fails the dictation: the pill shows "Couldn’t add your words" with the model's error, nothing is pasted, and the trace's outcome is `failed`. Proved by: `src-tauri/src/session.rs`, `todays_path_failing_after_a_fallback_fails_the_dictation`. |
| AC63 | [test] | On the chunks path, with the speech thread gone, the dictation shows "Couldn’t add your words" with "Speech-to-text stopped. Restart Myna.", and with a `finish` that doesn't return within `MIC_WAIT`, it fails as today's path does. Nothing is pasted in either case (Q27). Proved by: `src-tauri/src/session.rs`, `a_chunked_dictation_fails_loudly_as_today_when_the_speech_thread_or_the_mic_is_gone`. |
| AC35 | [test] | A fault matrix: each fault of {the first chunk fails, a middle chunk fails, a chunk still queued at the release fails, the last chunk fails, a middle chunk gives empty text, every chunk gives empty text, the speech check fails on the first read, on a later read, on the audio after the last read, the mic fails to start}, under each stop of {letting go, the press that ends a locked dictation, the menu}. The fake model names each run by the range it hears. Each case pastes either the whole clip's text or every chunk's text in order. The mic fault alone shows "Couldn’t add your words" with `finish`'s error and pastes nothing. No case pastes a text that misses a range of the clip. Proved by: `src-tauri/src/session.rs`, `no_fault_pastes_part_of_a_dictation`. |
| AC66 | [test] | The speech check panics with the message `check crashed` on the first read, on the third read, and on a read held 50 ms that is in progress at the stop, under each stop of AC35. At the release the dictation shows "Couldn’t add your words" with `check crashed`, nothing is pasted, the whole clip never reaches the model, no chunk is cut after the crash, and the trace's outcome is `failed` with no `reason` of `reader_failed` in its steps' settings (Q35). Proved by: `src-tauri/src/session.rs`, `a_crash_in_the_reader_fails_the_dictation_loudly`. |

### One token per dictation

| AC | Check | Criterion |
|---|---|---|
| AC36 | [test] | Esc while recording, a discard and a drop, each with three chunks queued behind a held model run: none of the queued chunks runs on the model, no lines event comes after the end, nothing is pasted, and no trace is saved. Proved by: `src-tauri/src/session.rs`, `esc_discard_or_drop_stops_every_queued_chunk`. |
| AC37 | [test] | A chunk running when Esc ends its dictation finishes its model run, and its text reaches neither a lines event nor a paste. Proved by: `src-tauri/src/session.rs`, `a_chunk_running_at_esc_is_thrown_away`. |
| AC38 | [test] | A second dictation started while the first still has chunks queued: the first pastes its own text, first. Every lines event carries the id of the dictation whose chunks it lists, and no lines event with the first id comes after the first's stop. Proved by: `src-tauri/src/session.rs`, `a_second_dictation_never_gets_the_firsts_chunks_or_lines`. |
| AC39 | [test] | A mic that fails to start: the new `Recording` method returns the mic's error, no chunk is queued, and at the release the dictation shows "Couldn’t add your words" with `finish`'s error. Proved by: `src-tauri/src/session.rs`, `a_mic_that_fails_to_start_queues_no_chunk_and_fails_at_release`. |

### The pinned model

| AC | Check | Criterion |
|---|---|---|
| AC40 | [test] | For each of {another model picked, the pinned model deleted once it is loaded, the unload timer firing, a download of the pick ending}, during the hold and after the release with chunks queued: every chunk and the last chunk run on the model pinned at the press, the trace's `model` is the pinned id, and the dictation slot loads nothing and frees nothing during the dictation. The same holds with a preload job queued before the press, behind a held job, that runs during the dictation, and after a delete when no other model takes over. After the dictation ends, the pick loads once. Proved by: `src-tauri/src/session.rs`, `the_pinned_model_is_neither_freed_nor_swapped_until_the_dictation_ends`. |
| AC41 | [test] | With the pinned model's run failing once and its load failing after that, the dictation shows "Couldn’t add your words" with the load error. Proved by: `src-tauri/src/session.rs`, `a_pinned_model_that_cant_load_again_fails_the_dictation_with_the_load_error`. |
| AC64 | [test] | The pinned model deleted while its load waits behind a held job, before it has loaded: no model other than the pinned one runs, the dictation shows "Couldn’t add your words" with the load error, nothing is pasted, and the trace's outcome is `failed` with `model` the pinned id (Q30). Proved by: `src-tauri/src/session.rs`, `a_pinned_model_deleted_before_it_loads_fails_the_dictation_with_the_load_error`. |
| AC61 | [test] | A chunks-path dictation pinned to model X, let go with chunks still queued, then a second dictation pressed after model Y was picked, once with the switch on and once with it off: every run of the first is on X, every run of the second is on Y, the second's load of Y runs after the first's release job, and each pastes its own text, the first one first (Q26). Proved by: `src-tauri/src/session.rs`, `a_second_dictation_on_another_model_waits_for_the_firsts_model`. |
| AC42 | [test] | During a chunks-path dictation, a meeting chunk whose model is not the pinned one runs on meeting notes' own slot, and the dictation slot keeps the pinned model. Proved by: `src-tauri/src/session.rs`, `a_meeting_chunk_on_another_model_never_swaps_the_pinned_model_out`. |
| AC43 | [test] | Each chunk run calls `bias` with the words-to-remember prompt loaded at the press, before it transcribes. Proved by: `src-tauri/src/session.rs`, `every_chunk_gets_the_words_to_remember`. |

### The data for the pill

| AC | Check | Criterion |
|---|---|---|
| AC44 | [test] | Every dictation, on either path, shows `Pill::Listening` once, with `id` equal to its trace's `started`. A discard followed at once by a press, both in the same millisecond, gives the two dictations different ids (Q28). Proved by: `src-tauri/src/session.rs`, `listening_carries_the_dictations_id`. |
| AC45 | [test] | With five chunks whose texts are `a`, `b`, `c`, `d` and `e`: each lines event carries the dictation's id and at most three texts, oldest first. After the fifth chunk the event lists `c`, `d` and `e`. Proved by: `src-tauri/src/session.rs`, `the_lines_event_sends_the_last_three_chunk_texts`. |
| AC46 | [test] | `more` is true while there is speech whose chunk has no text yet. It turns false when the last chunk with speech comes back and no speech follows, and true again in the first read that finds new speech. A lines event goes out whenever the texts or `more` change, and none after the stop. Proved by: `src-tauri/src/session.rs`, `more_says_whether_speech_still_waits_for_its_text`. |
| AC65 | [test] | After a chunk fails, after a chunk with speech in it gives empty text, and after the speech check fails, each during the hold: no read that starts after the failure sends a lines event for that dictation (Q31). Proved by: `src-tauri/src/session.rs`, `no_lines_event_after_a_failure`. |
| AC47 | [test] | The real Mac's `listening` payload is today's fields plus `id`. The lines payload is `{ "id", "lines", "more" }`, and its event name is `dictation-lines`. Proved by: `src-tauri/src/pill.rs`, `the_pill_payloads_add_the_id_and_the_lines`. |
| AC48 | [reading] | No file under `src/routes/pill/` changes, nor `src/lib/Pill.svelte`. |

### The recording

| AC | Check | Criterion |
|---|---|---|
| AC49 | [test] | 48 kHz stereo audio in 10 ms buffers: the new `Recording` method's output, called every 0.5 s, followed by the rest `finish` adds, equals `to_16k_mono` of the same input, in length and within 1e-5 per sample. Proved by: `src-tauri/src/dictation.rs`, `what_the_recording_gave_and_the_rest_are_the_whole_clip`. |
| AC50 | [test] | As AC49, with a tail cut after the last call: the clip equals `to_16k_mono` of the input up to the cut, and no sample delivered after the cut is in it. Proved by: `src-tauri/src/dictation.rs`, `the_streamed_clip_stops_at_the_tail_cut`. |
| AC51 | [test] | Once the mic's thread has ended with an error, the new method returns that error, and `finish` returns the same error after it. Proved by: `src-tauri/src/dictation.rs`, `a_failed_mic_is_the_error_of_the_new_audio_and_of_finish`. |
| AC52 | [reading] | The mic callback in `dictation::record` only appends samples and sets the level. The new method resamples on the caller's thread. |

### The trace and Stats for nerds

| AC | Check | Criterion |
|---|---|---|
| AC53 | [test] | A trace saved with a speech-to-text step whose settings are `{"path": "chunks", "reason": null, "model_ms": 812.5}` reads back with those settings through `trace::get` and `trace::all`. Proved by: `src-tauri/src/trace.rs`, `the_speech_to_text_step_keeps_its_path_reason_and_model_time`. |
| AC54 | [test] | Stats for nerds' speed of a model is the pasted dictations' audio over the sum of each speech-to-text step's `model_ms` where it has one, else its `ms`. Proved by: `tests/stats.spec.ts`, `speed uses the model's own time when the trace has it`. |
| AC55 | [test] | A chunks-path trace opens in Stats for nerds with its strip, its rules changes and its text, as any other trace does. Proved by: `tests/traces.spec.ts`, `a trace with a chunked speech-to-text step opens as any other`. |

### Data an older build reads

| AC | Check | Criterion |
|---|---|---|
| AC56 | [reading] | No migration and no change to `storage.rs`. `voice_live` is a new key. `Voice.live` has a serde default of `true`, and `Model.live` has `#[serde(default)]` and is left out of the JSON saved for a model added under Advanced, so `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` (`src-tauri/src/models.rs`) passes unchanged (Q17). Neither type gets `deny_unknown_fields`. The speech-to-text step's settings only gain keys, and the `listening` payload only gains `id`. |
| AC57 | [test] | A speech-to-text step whose settings have the new keys and a key this build doesn't know loads through `trace::get` and `trace::all`. Proved by: `src-tauri/src/trace.rs`, `step_settings_with_keys_this_build_doesnt_know_still_load`. |
| AC58 | [reading] | The lock order of [design.md](design.md#locks) holds in every changed line: no thread holds the recording slot's lock while it runs the speech check or waits on the speech thread, the cut state's lock is never taken while the recording slot's lock is held, and no test holds a lock while it calls session code that takes the same lock. |

### Docs and the real Mac

| AC | Check | Criterion |
|---|---|---|
| AC59 | [after apply] | On the owner's Mac with Parakeet TDT v3 GGUF and the switch on, a held dictation of about 60 s and one of about 3 minutes each have a trace in Stats for nerds with `path: "chunks"`, and `load_ms` plus the speech-to-text step's `ms` is at most 1.0 s in each, so the wait after the tail doesn't grow with the length (Q21). With the switch off, the same dictations take today's path. |
| AC60 | [reading] | `GLOSSARY.md` has *Dictation chunk*. `docs/wiki/product/stories/04-dictation.md` describes the switch, the cut, the fallback and the trace fields, and no longer says the 5-minute limit "fits one Parakeet call with no chunking". `README.md` names the switch. |

## Out of scope

- The 1.5 s deadline, the fallback at the front of the speech queue, and a rerun of only the chunks with no text (#543).
- The `#[ignore]` real-model test and the use of `src-tauri/tests/fixtures/long-dictation.wav` (#543).
- Drawing the lines, the dots and the card in the pill, in any style (#517).
- Today's cut past 30 s, which will look on to 40 s for a pause (#519, Q5, Q6). `runtime::pieces` doesn't change here.
- Meetings cut while they record, and the order between meeting chunks and dictation chunks on the speech thread (#515).
- The switch on Parakeet Unified (English), Apple Speech, Whisper and the ONNX models (#516).
- True streaming on a model that streams (#267).
- Text in the app while you talk, and LLM cleanup during the hold.
- Saving the chunk texts on a quit (Q4).
- Pasting part of a dictation when the mic fails.
- Keeping Myna open when a thread crashes in the shipped app, the reader included: the release build closes on any crash today (#544, Q35).

## Risk

- High, Concurrency: a reader thread per dictation, chunk jobs on the speech thread, a token per dictation, and changes to `start`, `stop`, `end`, `preload`, `deleted`, the unload timer and the meeting chunk's slot choice in the Dictation session. Audio lifecycle: the new `stream` and `mic` locks on the recording in `dictation.rs`, and `new_audio` reading the mic thread's channel (Q20).
- High, Stored data: the `voice_live` setting key, new keys in the trace step `settings`, and the `live` field on `models::Model`, which stays out of the JSON saved for a model added under Advanced (Q17).
- Medium, IPC: `id` in the `listening` payload, the new `dictation-lines` event, `live` in the `voice_set` payload and in the model list.
- Medium, Background work: model loading deferred while a dictation pins its model.
- Medium, Shared frontend state: `src/lib/stats.ts`, `src/lib/trace.ts` and `src/lib/models.ts`, which more than one view reads (Q20).

Tier: high.

## Assumptions

- A1: The speech check run on 0.5 s reads, each with the 1 s before it, finds the same pauses of 0.6 s or more, within a few, as one run on the whole audio, so the cuts fall in the same places. probe needed: run `vad::speech` on `src-tauri/tests/fixtures/long-dictation.wav` once whole and once in 0.5 s reads with 1 s of overlap, merged as the reader merges them; count the pauses of 0.6 s or more in each, and compare the cuts `chunks.rs` gives for both.
- A2: The stream resampler run on the reader's thread, plus the rest `finish` adds, gives exactly `to_16k_mono` of the same input, also with the tail cut in place. probe needed: the AC49 and AC50 tests on 48 kHz stereo and on 44.1 kHz mono input, with reads every 0.5 s and a cut after the last read.
- A3: Many small model calls of Parakeet TDT v3 GGUF on the speech thread cost about the same total model time as today's pieces (#518 measured 49 chunks in 5.7 s). probe needed: on Metal, transcribe the fixture once as the chunks `chunks.rs` gives with A1's ranges, one call each, and once as `runtime::with_cut`'s pieces; sum each path's model time.
- A4: A chunk of at most 30 s reaches the model in one call through the loaded model's cut. settled: `src-tauri/src/runtime.rs:148`
- A5: Parakeet TDT v3 GGUF takes no words to remember, so the chunks pass the words only for later models, and rules cleanup still applies them after the join. settled: `src-tauri/src/runtime.rs:257`
- A6: A pause is any gap between the speech check's ranges, and the check joins gaps under 140 ms. settled: `src-tauri/src/vad.rs:16`
- A7: Q3's "queued when the tail ends" is read as: the last chunk's audio is known when the tail ends, and its job keeps the place in the speech queue that today's release job takes at the stop, so dictations still paste in the order they were let go. settled: `src-tauri/src/session.rs:518` (today's release job is queued at the stop and waits up to `MIC_WAIT` for its audio)
- A8: The path is decided at the press, from `voice_live` and the active model at that moment. A change of either during the dictation applies to the next one. settled: `src-tauri/src/session.rs:414` (`start` reads the voice settings at the press)
- A9: A speech check that fails on the audio after the last read counts as a failed speech check, with `reason: "check_failed"`, as one during the hold does. settled: `questions.md` Q2 (a failed speech check sends the dictation to today's path)
- A10: Once a chunk fails, Myna cuts and runs no more chunks for that dictation: Q2 sends it to today's path on the whole recording, so their texts would go unused. settled: `questions.md` Q2
- A11: A dictation that takes today's path from the press, because the switch is off or the model can't use it, writes no `path`, `reason` or `model_ms`. settled: #518, *The trace* ("Dictations with the switch off write none of these")
- A12: The issue's rule for meeting chunks applies only while a chunks-path dictation pins a model. With no such dictation, a meeting shares the slot as today. settled: #518, *The model is pinned at the press* ("Only for dictations with the switch on")
- A13: An older build ignores the speech-to-text step's settings, because its views read only the rules and cleanup steps' settings. settled: `src/lib/Traces.svelte:78`, `src/lib/Traces.svelte:114`
- A14: An older build loads a saved custom model with an unknown `live` field, because `models::Model` has no `deny_unknown_fields`. settled: `src-tauri/src/models.rs:27`. The saved JSON leaves `live` out anyway, so the beta.28 keys that `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` checks stay the same (`src-tauri/src/models.rs:1118`, Q17).
- A15: The speech check can be called at the same time from the reader, the tail, the dictation thread and a meeting, because every call waits on one global lock. settled: `src-tauri/src/vad.rs:19`
- A16: A message `new_audio` finds on the mic thread's channel before `finish` is always that thread's error: the thread sends only when its `run` returns, and a mic that fails during the recording only logs. settled: `src-tauri/src/dictation.rs:28` to `:54`
- A17: The speech thread runs its jobs in the order they were queued: one `mpsc` receiver on one thread. AC29, AC61 and the release job's recheck of the chunk results rely on it. settled: `src-tauri/src/session.rs:186` to `:190`
- A18: A loaded Parakeet TDT v3 GGUF model keeps transcribing after its files are deleted, which AC40's deleted case relies on. probe needed: load the model, delete its folder, and transcribe a short clip with the loaded model.
- A19: In the shipped app a panic on any thread ends Myna, so a panic in the reader can't leave the dictation running with its reader gone; only dev builds and tests unwind a panicking thread. settled: `src-tauri/Cargo.toml:62` (`panic = "abort"` in the release profile). So AC66 can run only in tests and dev builds; in the shipped app a reader crash closes Myna, as a quit does (Q35, #544).
