---
id: 483
title: 04.15 Keep recording 600 ms after the key goes up
issue: https://github.com/dhruvsaxena1998/myna/issues/483
created: 2026-12-12
---

## Summary

After a [stop](context.md#glossary), the mic records a [tail](context.md#glossary) of 250 ms, which grows up to 650 ms while the [speech check](context.md#glossary) still hears speech. The stop sound and the pill's Writing come at the stop.
Esc while recording, a [quick tap](context.md#glossary), a drop and a discard get no tail.
Out of scope: Tap mode (#538), a setting for the tail, meetings.
Risk tier: high. 31 criteria: 25 by test, 3 by reading, 3 after apply.

## Problem

People let go of the key while the last word is still sounding, and Myna cuts that word. Today `stop` closes the mic at once (`src-tauri/src/session.rs:443`), so every sample after the key goes up is lost. The stop sound plays only after the mic closes (`session.rs:473`), so a longer recording would also delay the sound and the pill. This hits every dictation that stops: Hold, a locked dictation, and the menu bar's dictation.

## What changes

- A dictation's [clip](context.md#glossary) holds the audio up to the stop plus a tail. The tail is 250 ms. When the speech check hears speech at the end of those 250 ms, the tail goes on until 160 ms of quiet, and never past 650 ms after the stop (Q8, Q37). The first reading of the speech check comes when the stop-sound window has ended, so the window never drops speech that is still going on (Q37, Q40).
- Every stop whose clip becomes text gets the tail: letting go of the key, the press that ends a locked dictation, the menu bar's stop and the menu dictation's stop at its time limit (Q1, Q4, Q7).
- The stop sound plays and the pill shows Writing at the stop, not when the tail ends (Q1).
- The [stop-sound window](context.md#glossary) is not counted as speech, so the stop sound alone never grows the tail (Q8, Q35).
- Esc while recording, a quick tap, a drop and a discard close the mic at once, as today (Q1, Q3).
- A press during the tail ends the old clip at that press. The old clip keeps the audio it has and pastes its words. The new dictation's start sound and words go only into the new clip (Q1).
- Esc during the tail goes on to the app in front, and the dictation still pastes (Q5).
- The [trace](context.md#glossary)'s `audio_ms` includes the tail. `paste_ms` still counts from the stop (Q1, Q6).

How: [design.md](design.md).

## Must never happen

1. **The clip loses words spoken before the stop** (data loss; Q1, Q8). The failure model comes from Q8, which took Hex's tail: Myna survives each failure inside the tail and pastes the words from before the stop. A mic whose thread is gone fails loudly, as today. Failure states:
   - the mic delivers no samples during the tail: [AC21](#failures-in-the-tail), [AC24](#failures-in-the-tail)
   - the speech check fails during the tail: [AC22](#failures-in-the-tail), [AC24](#failures-in-the-tail)
   - the speech check answers late: [AC23](#failures-in-the-tail), [AC24](#failures-in-the-tail)
   - a shortcut press during the tail: [AC14](#a-press-during-the-tail), [AC24](#failures-in-the-tail)
   - the menu bar's start during the tail: [AC14](#a-press-during-the-tail), [AC24](#failures-in-the-tail)
   - Esc during the tail: [AC17](#a-press-during-the-tail), [AC24](#failures-in-the-tail)
   - the mic's thread is gone when the tail ends, which fails loudly: [AC25](#failures-in-the-tail)
2. **The next dictation's start sound or words go into the old clip** (Q1). Failure states:
   - a press during the first 250 ms of the tail: [AC14](#a-press-during-the-tail)
   - a press while the tail grows: [AC14](#a-press-during-the-tail)
   - the menu bar's start during the tail: [AC14](#a-press-during-the-tail)
   - a start that takes the recording slot right after the stop, before the tail is in the tail slot (Q10): [AC30](#a-press-during-the-tail)
   - a start as the tail ends, after the tail leaves the tail slot and before the mic closes (Q18): [AC30](#a-press-during-the-tail)
   - the real mic delivers samples after the cut: [AC16](#a-press-during-the-tail)
   - two mic streams overlap on the real device: [AC27](#on-the-mac)
3. **A tail that doesn't end**, which leaves the pill on Writing and holds back the dictations after it (Q8). Failure states:
   - speech that never stops: [AC3](#the-tail-after-a-stop)
   - the speech check fails: [AC22](#failures-in-the-tail)
   - the speech check answers late: [AC23](#failures-in-the-tail)
   - the mic delivers no samples: [AC21](#failures-in-the-tail)
4. **Esc cancels the wrong thing** (Q1, Q5). Failure states:
   - Esc while recording records a tail or pastes: [AC10](#what-has-no-tail), [AC28](#on-the-mac)
   - Esc during the tail drops the dictation: [AC17](#a-press-during-the-tail)
5. **A quick tap records a tail or flashes Writing** (Q3). Failure states:
   - a clip under 0.25 s before the stop: [AC11](#what-has-no-tail), [AC28](#on-the-mac)
   - a clip of exactly 0.25 s, which is not a tap: [AC12](#what-has-no-tail)
   - a drop or a discard: [AC13](#what-has-no-tail)
   - a quick tap whose mic never opened, so `finish` fails (Q22): [AC31](#what-has-no-tail)
6. **The stop sound turns into words or grows the tail** (Q2, Q8). Failure states:
   - the speech check hears the stop sound alone: [AC7](#the-tail-after-a-stop)
   - speech found only in the stop-sound window: [AC8](#the-tail-after-a-stop)
   - a dictation model writes a word for the stop sound: [AC9](#the-tail-after-a-stop), [AC26](#on-the-mac)

## Acceptance criteria

Times in these criteria count from the stop, the moment the Dictation session handles it.

### The tail after a stop

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | A Hold dictation with 1 s of speech before the stop and quiet after it: the recording finishes between 250 and 330 ms after the stop, and the clip that reaches speech-to-text is every sample before the stop followed by the tail's samples. Proved by: `src-tauri/src/session.rs`, `a_stop_records_a_250_ms_tail_then_transcribes`. |
| AC2 | [test] | With Start and stop sounds on, and with the mic's audio 20 ms behind the clock, as a real mic's buffers are (Q40), speech that goes on until 300 ms after the stop: the tail grows, and the recording finishes between 460 and 560 ms after the stop, after 160 ms of quiet. Proved by: `src-tauri/src/session.rs`, `the_tail_grows_while_speech_goes_on_and_ends_after_160_ms_of_quiet`. |
| AC3 | [test] | Speech that goes on past 1 s after the stop: the recording finishes between 650 and 730 ms after the stop. Proved by: `src-tauri/src/session.rs`, `the_tail_never_grows_past_650_ms`. |
| AC4 | [test] | Each of these stops gets the tail of AC1 and pastes the words: `Do::Stop` after `Do::Start`; `Do::Stop` after `Do::Start` and `Do::Lock`, which is the press that ends a locked dictation; the menu bar's second `toggle`; and the menu dictation's stop at its time limit. Proved by: `src-tauri/src/session.rs`, `every_stop_that_turns_the_clip_into_text_gets_the_tail`. |
| AC5 | [test] | With Start and stop sounds on, for each stop of AC4, `Sound::Stop` plays once, within 50 ms of the stop and before the recording finishes. Proved by: `src-tauri/src/session.rs`, `the_stop_sound_plays_at_the_stop_before_the_tail_ends`. |
| AC6 | [test] | For each stop of AC4, the pill shows Writing once, within 50 ms of the stop and before the recording finishes. Proved by: `src-tauri/src/session.rs`, `the_pill_shows_writing_at_the_stop_before_the_tail_ends`. |
| AC7 | [test] | The real speech check (`vad::speech` with the bundled model) on 1 s of silence with `src-tauri/sounds/stop.wav`, resampled to 16 kHz and placed at 0.5 s, finds no speech. Proved by: `src-tauri/src/vad.rs`, `the_stop_sound_alone_is_not_speech`. |
| AC8 | [test] | With Start and stop sounds on, a speech check that finds speech only from the stop until 200 ms after it, inside the stop-sound window, the first 250 ms after the stop (Q35): the recording finishes between 250 and 330 ms after the stop. With the sounds off, the same finding grows the tail until 160 ms of quiet, so the recording finishes between 360 and 480 ms after the stop (Q40). Proved by: `src-tauri/src/session.rs`, `speech_only_in_the_stop_sound_window_does_not_grow_the_tail`. |
| AC9 | [reading] | `proof.md` records the A1 probe for each installed dictation model. When no model writes a word for the stop sound, the clip goes to speech-to-text whole. When a model writes one, the samples of the stop-sound window are silence in the clip that reaches speech-to-text, which is the issue's fallback, and `build.md` names the test that proves it. |

### What has no tail

| AC | Check | Criterion |
|---|---|---|
| AC10 | [test] | Esc while recording, from the shortcut's dictation and from the menu bar's: the recording finishes within 50 ms of `Do::Cancel`, nothing is pasted, no trace is saved, and `Sound::Stop` plays after the recording finishes, as today. Proved by: `src-tauri/src/session.rs`, `esc_while_recording_cancels_at_once_with_no_tail`. |
| AC11 | [test] | A [quick tap](context.md#glossary) with `RATE / 4 - 1` samples before the stop: the recording finishes within 50 ms of the stop, the pill goes to Idle and never shows Writing, nothing is pasted and no trace is saved. Proved by: `src-tauri/src/session.rs`, `a_quick_tap_has_no_tail_and_gives_nothing`. |
| AC12 | [test] | A clip with exactly `RATE / 4` samples before the stop is not a quick tap: it gets the tail of AC1 and reaches speech-to-text. Proved by: `src-tauri/src/session.rs`, `a_quarter_second_before_the_stop_is_not_a_tap`. |
| AC13 | [test] | `Do::Drop` and `Do::Discard`: the recording finishes within 50 ms, no stop sound plays, and nothing is pasted, as today. Proved by: `src-tauri/src/session.rs`, `a_drop_or_a_discard_finishes_at_once_with_no_tail`. |
| AC31 | [test] | A stop with under `RATE / 4` samples heard whose `finish` returns an error, as a mic that never opened does: the recording finishes within 50 ms of the stop with no tail, the pill never shows Writing and says "Couldn’t add your words" with that error, nothing is pasted and no trace is saved, as today (Q17). Proved by: `src-tauri/src/session.rs`, `a_mic_that_never_opened_says_couldnt_add_your_words_with_no_tail`. |

### A press during the tail

| AC | Check | Criterion |
|---|---|---|
| AC14 | [test] | A new dictation started 100 ms after the stop, and one started 400 ms after the stop while the tail grows, each from the shortcut and from the menu bar: the old recording's [tail cut](context.md#glossary) comes in the press's own `start`, before `Sound::Start` plays and before the new recording opens; the old clip holds no sample from after that tail cut (Q29); the old dictation pastes its words, then the new one pastes its own, once each, in that order. Proved by: `src-tauri/src/session.rs`, `a_press_during_the_tail_ends_it_and_each_clip_pastes_its_own_words`. |
| AC15 | [test] | A press during the tail starts the new dictation at once: the new recording opens within 50 ms of the press, and the pill shows Listening. Proved by: `src-tauri/src/session.rs`, `a_press_during_the_tail_starts_the_next_dictation_at_once`. |
| AC16 | [test] | The real recording's sample store: after its cut, samples the mic delivers are not kept, and the 16 kHz clip that `finish` returns is as long as the audio delivered up to the cut. Proved by: `src-tauri/src/dictation.rs`, `samples_after_the_cut_are_not_in_the_clip`. |
| AC17 | [test] | During the tail, `Session::recording()` is false, and a `Do::Cancel` sent 100 ms after the stop leaves the dictation to paste its words with the full tail. Proved by: `src-tauri/src/session.rs`, `esc_during_the_tail_does_not_cancel_the_dictation`. |
| AC18 | [test] | During the tail, `Session::busy()` is true. Proved by: `src-tauri/src/session.rs`, `a_dictation_in_its_tail_is_busy`. |
| AC30 | [reading] | In `Session::stop`, the recording's [tail cut](context.md#glossary) is in the session's tail slot, which holds at most one tail (Q33), before the lock on the recording slot is released, and `Session::start` takes that slot's entry and calls it while it holds the same lock, so a start that takes the slot right after a stop always finds the old tail and cuts it (Q10). When a tail ends by itself, it calls its own tail cut before it leaves the tail slot, and it empties that slot only when the slot holds its own token, so a start that comes after it left finds a clip that already ends there (Q18), and a newer dictation's tail is never dropped from the slot. |

### The trace

| AC | Check | Criterion |
|---|---|---|
| AC19 | [test] | A pasted dictation with 1 s before the stop and the tail of AC1: its trace's `audio_ms` is between 1250 and 1330. Proved by: `src-tauri/src/session.rs`, `the_traces_audio_ms_includes_the_tail`. |
| AC20 | [test] | The same dictation's `paste_ms` is at least 250 ms, the tail's length, because it counts from the stop. Proved by: `src-tauri/src/session.rs`, `the_traces_paste_ms_counts_from_the_stop`. |

### Failures in the tail

| AC | Check | Criterion |
|---|---|---|
| AC21 | [test] | A mic that delivers no samples after the stop: the recording finishes no later than 730 ms after the stop, and the dictation pastes the words of the audio before the stop. Proved by: `src-tauri/src/session.rs`, `a_mic_that_goes_quiet_in_the_tail_still_ends_it_on_time`. |
| AC22 | [test] | A speech check that returns an error during the tail: the recording finishes between 650 and 730 ms after the stop, and the dictation pastes its words (Q9, Q37). Proved by: `src-tauri/src/session.rs`, `a_failed_speech_check_in_the_tail_keeps_650_ms`. |
| AC23 | [test] | A speech check that takes 1 s to answer during the tail: the recording finishes between 650 and 730 ms after the stop, and the dictation pastes its words (Q9, Q37). Proved by: `src-tauri/src/session.rs`, `a_slow_speech_check_never_holds_the_tail_past_650_ms`. |
| AC24 | [test] | A fault matrix over six failure states, each alone: no samples after the stop, a speech check error, a speech check that takes 1 s, a shortcut press 100 ms after the stop, the menu bar's start 100 ms after the stop, and `Do::Cancel` 100 ms after the stop. In every state, the clip that reaches speech-to-text starts with every sample from before the stop, the dictation pastes its words once, and Added shows after its paste, with Ask how it went off (Q15). Proved by: `src-tauri/src/session.rs`, `every_failure_in_the_tail_keeps_the_audio_before_the_stop`. |
| AC25 | [test] | A recording whose `finish` returns an error after the tail: the pill shows Writing at the stop, then says "Couldn’t add your words" with that error (Q12), nothing is pasted, and the next press starts a new dictation, as today. Proved by: `src-tauri/src/session.rs`, `a_mic_that_fails_after_the_tail_says_couldnt_add_your_words`. |

### On the Mac

| AC | Check | Criterion |
|---|---|---|
| AC26 | [after apply] | In the built app with Start and stop sounds on, the owner holds the shortcut, says a sentence and lets go while the last word still sounds. The stop sound plays as the key goes up, the pasted text ends with the last word, and it has no word that the stop sound made. |
| AC27 | [after apply] | In the built app, the owner lets go, presses again within 200 ms and says a second sentence. Both sentences paste, once each, in order, and the first has none of the second's words. |
| AC28 | [after apply] | In the built app, Esc while recording closes the pill at once and pastes nothing, and a quick tap shows no Writing. |

### The record

| AC | Check | Criterion |
|---|---|---|
| AC29 | [reading] | `docs/wiki/product/stories/04-dictation.md` says in *How it works today* how the tail works: 250 ms, growing to at most 650 ms until 160 ms of quiet; the stop sound and Writing at the stop; no tail for Esc while recording or for a stop with under 0.25 s of audio, in those words, because the page's "quick tap" is the shortcut's tap (Q21); a press during the tail ends it. Its *Decisions* has the growing tail with the reason and links of Q8 and Q37. `README.md`'s voice typing line and `GLOSSARY.md`'s Tail entry say the same. |

## Out of scope

- Tap mode and its stop. #538 brings Tap mode back, and its stop gets the tail then (Q7).
- A setting for the tail's length (Q1).
- Meeting notes' recording (Q1).
- An always-open mic, or audio from before the press. The owner ruled these out on 2026-12-07 (issue notes).
- Esc during the tail cancelling the dictation (Q5).
- Moving where `paste_ms` starts (Q6).
- Speech-to-text while the user still talks, and cutting silence from the clip.
- Keeping a dictation whose mic thread is gone. It fails as today (AC25).
- The meeting notes key during the tail. The tail runs on and the dictation pastes: a meeting records through its own mic, and its start plays no sound (Q23).
- A mic whose `finish` never returns after the tail. The pill stays on Writing until the next press, where today it stays on Listening, and the speech thread moves on after 10 s, so later dictations still paste, as today (`session.rs:97`, trial 2 C20) (Q24).
- Quitting Myna during the tail. The dictation is lost, as quitting during Writing loses it today: nothing of a dictation is stored before its trace (Q14).
- The pill when a press comes during the tail. The old dictation's Cleaning, Added or error shows over the new dictation's Listening, as it does today for a press during Writing (`session.rs:510` and `session.rs:540` show the pill with no check for a newer dictation) (Q15).

## Risk

- **Concurrency, high.** The change adds a thread per tail, a cut that a press sends across threads, and new steps in the Dictation session's lifecycle (`start`, `stop`) and in the mic recording (`dictation.rs`).
- Stored data is not touched. `audio_ms` keeps its column and type, and only its value grows by the tail.
- IPC is not touched. The pill gets the states it has today.

Tier: **high**.

## Assumptions

- A1: The stop sound, played through the speakers at the stop and heard by the mic in the tail, turns into no words in any installed dictation model, and the speech check finds no speech in it. probe needed: with the Mac's speakers on, `say` a sentence and then play `src-tauri/sounds/stop.wav` where the stop falls, record the mic, and run the clip through each installed dictation model and `vad::speech` (Q2). If macOS refuses the mic, ask the owner.
- A2: The speech check can tell, on a window of the latest audio, whether speech runs to the window's end, and it answers in well under 40 ms, so a reading every 40 ms ends a 250 to 650 ms tail on time. probe needed: run `vad::speech` on 1 s windows of `src-tauri/tests/fixtures/two-speakers.wav` that slide by 40 ms over the end of its speech, time each call, and record where the last range ends against where the speech ends.
- A3: A new mic recording can open while the old one is still in its tail or closing, so two cpal input streams on one device overlap for a moment. probe needed: in a debug build, call `dictation::record()`, call it again 100 ms later, cut and finish the first, finish the second after 1 s, and check that both return audio of the expected length.
- A4: A stream error during the tail costs only the samples after it, because cpal's error callback only logs and `finish` still returns what the buffer holds. settled: `src-tauri/src/dictation.rs:44`
- A5: A count of the mic's samples at the stop gives the quick-tap answer that today's check on the finished clip gives, because the resampled clip is `seen × 16000 / rate` samples long. settled: `src-tauri/src/dictation.rs:154`
- A6: Esc during the tail goes on to the app with no new code, because `stop` clears `live` before the tail and the event tap reads `live`. settled: `src-tauri/src/session.rs:448`
- A7: The failure model of *Must never happen* 1 is Hex's, which Q8 took: a stream failure inside the tail finishes with what was captured. settled: `docs/wiki/research/hex/03-audio.md:41`
- A8: The speech thread's 10 s wait for a clip's audio still covers a stop plus a 650 ms tail. settled: `src-tauri/src/session.rs:99`
- A9: When the speech check fails or answers late during the tail, the tail lasts 650 ms. The owner answered Q9 with the longest tail (Q13), which Q37 made 650 ms. settled: `docs/factory/483-keep-recording-600-ms-after/questions.md:23`
- A10: The stop sound, as the mic records it, ends within the stop-sound window: 250 ms after the stop's sample position (Q35). Proof run 1 measured its end at 120 to 200 ms on the built-in speakers and mic, without the hop to the main thread (`session.rs:687`) that the app adds (`proof.md`, A10). probe needed: in the built app, with Start and stop sounds on, note where the recorded stop sound ends against the stop's sample position.
- A11: A tail's reading shares one lock with every other speech check: the dictation cut of #490 during a transcription, a meeting's windows and the nothing-heard check. A reading that waits on it counts as a late answer, so a tail during a meeting's check may last 650 ms (Q9, Q16, Q37). settled: `src-tauri/src/vad.rs:19`
- A12: The speech check can read a slice of the latest raw audio resampled on its own: `to_16k_mono` trims the resampler's delay and flushes to `seen × 16000 / rate` samples, so the slice's 16 kHz audio ends where the mic's audio ends (Q19). settled: `src-tauri/src/dictation.rs:154`
- A13: The tail can run each reading of the speech check on a helper thread and leave a late one behind, because `World::speech_check` returns a `Send` closure, made fresh for each call, and the real check keeps its model behind one static lock (Q27). settled: `src-tauri/src/runtime.rs:93`
