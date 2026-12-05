---
id: 463
title: Send only speech to the speech-to-text Endpoint
issue: https://github.com/dhruvsaxena1998/myna/issues/463
created: 2026-12-05
---

## Summary

Myna checks a meeting's audio for speech window by window, and transcribes only the speech, each piece as soon as its window is checked. This holds for a speech-to-text Endpoint and for the Local model. The meeting shows how many minutes of audio went to the Endpoint.
Out: a setting to turn the check off, a download for the VAD model, a time limit for the check, any change to how voices are told apart or how echo is judged.
Risk tier: high. The diff touches the write-up of a meeting and its upload threads, a lock around the VAD model, and the meeting's stored `stt` record.
49 criteria: 41 `[test]`, 7 `[reading]`, 1 `[screenshot]`.
No question is open.

## Problem

Myna sends silence to a speech-to-text Endpoint such as OpenRouter, and the provider bills each second of audio.

The write-up cuts each track into chunks of 4 minutes. It skips a chunk only when every sample is below a fixed loudness limit, about -46 dB. One key click or one cough sends the full 4 minutes, and room noise and typing are louder than the limit.

Example: an interview has 30 minutes of talk and then 1.5 hours of coding with almost no speech. Myna sends almost all of the 2 hours, two times, because the Me track and the Them track go to the Endpoint separately. The owner pays for about 4 hours of audio to get 30 minutes of words.

The Local model has the same fault. It costs no money there, but it costs time, and a speech model can write words over silence.

The meeting page shows the Endpoint's model and its cost. It does not show how much audio was sent, so the owner cannot tell why a bill is high.

## What changes

The words used here are defined in [`context.md`, *Glossary*](context.md#glossary). How the builder makes the change is in [`design.md`](design.md).

- The speech check runs on one window of a track at a time. Only the pieces with speech are transcribed. Audio with no speech is sent nowhere and is given to no model.
- A piece is transcribed as soon as the check of its window ends: the write-up does not check a whole track first, so the first piece goes out after one window's check, whatever the meeting's length ([Q10](questions.md), [Q17](questions.md)).
- A piece shorter than the minimum piece length (0.9 s, measured with its padding) is not transcribed ([Q16](questions.md), [Q18](questions.md), [Q25](questions.md)).
- This is the same for an Endpoint and for the Local model ([Q1](questions.md)).
- A possibly-muted stretch of the mic still never goes to an Endpoint. Its speech goes to the Local model, as today.
- Each line of the transcript keeps its true time in the recording, also when the audio before it was skipped.
- The VAD model is inside the app. There is no download and no new row in the Models list ([Q2](questions.md)).
- When the speech check can't run, Myna transcribes the audio as it does today, and the meeting gets the note `Silence wasn't skipped: <reason>` ([Q3](questions.md)).
- When an Endpoint transcribed the meeting, the line under the transcript also says how many minutes of audio were sent, out of the audio of both tracks: `34 of 240 min sent` ([Q5](questions.md), [Q8](questions.md), [Q9](questions.md)). A meeting transcribed before the change shows the line as today.
- There is no setting for any of this ([Q6](questions.md)). Transcribe again with the Local model skips the speech check and transcribes all audio that isn't silent, as before the change, so speech the check missed can be got back for free ([Q24](questions.md)).
- The app ships Silero VAD's MIT licence notice beside the VAD model ([Q12](questions.md)).
- A chunk for an Endpoint can never be larger than the 25 MB that OpenRouter accepts: the build fails if the chunk length is raised past it.

## Must never happen

- Speech is lost because the speech check failed. A check that can't run means the audio is transcribed as today. Criteria: [AC15](#when-the-speech-check-cant-run), [AC16](#when-the-speech-check-cant-run), [AC17](#when-the-speech-check-cant-run), [AC37](#when-the-speech-check-cant-run). Questions: [Q3](questions.md), [Q18](questions.md).
- Speech that the speech check missed can't be got back. Transcribe again with the Local model skips the check. Criteria: [AC48](#which-audio-is-transcribed), [AC49](#the-vad-model). Question: [Q24](questions.md).
- A possibly-muted stretch of the mic goes to an Endpoint. Criteria: [AC4](#which-audio-is-transcribed), [AC8](#which-audio-is-transcribed). No question: this guarantee exists today and the job keeps it.
- The transcript's lines come out in a different order because uploads finished out of order. Criterion: [AC47](#the-order-of-work). Question: [Q22](questions.md).
- A line of the transcript shows the wrong time because the audio before it was skipped. Criteria: [AC5](#which-audio-is-transcribed), [AC22](#the-vad-model). No question: it follows from the issue.
- A build of Myna from before the change can't open a meeting that this build wrote. Criteria: [AC29](#the-minutes-sent), [AC32](#stored-data). Rule: `AGENTS.md`, *Compatibility*.
- A whole track is copied into memory as `f32` for the speech check. Criterion: [AC11](#which-audio-is-transcribed). No question: the issue sets it.
- A finished chunk is sent again on a Retry made with the same build, when the speech check gives the same result on both tries. This holds also when the write-up stopped on an error of the Local model after chunks were uploaded. Criteria: [AC12](#which-audio-is-transcribed), [AC41](#the-order-of-work). Questions: [Q4](questions.md), which accepts the resend across the update, [Q11](questions.md), which accepts it when the check's result changed between the tries, and [Q20](questions.md).

## Acceptance criteria

The tests of the first three groups run with a fake speech check that returns the speech ranges the test gives it, so they need no model file and no real speech. The tests of *The VAD model* run the real model.

### Which audio is transcribed

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given an Endpoint, and a mic track of 10 minutes where the speech check finds speech only from 0:10 to 0:40 and the rest is noise louder than `QUIET`, when the meeting is written up, then every sample uploaded to the Endpoint lies between 0:09.7 and 0:40.3 of the track, and the samples uploaded are 30.6 s long in total. |
| AC2 | [test] | Given an Endpoint and speech on both tracks at different times, when the meeting is written up, then the speech check ran on the Me track and on the Them track, and each track's uploads hold only that track's speech pieces. |
| AC3 | [test] | Given the Local model and a track where the speech check finds speech only from 0:10 to 0:40, when the meeting is written up, then the Local model receives 30.6 s of audio in total and nothing is uploaded. |
| AC4 | [test] | Given an Endpoint and a mic track with speech inside a possibly-muted stretch and speech outside it, when the meeting is written up, then the speech inside the stretch goes to the Local model and no sample of the stretch (widened by `MUTE_PAD`, as today) is uploaded. |
| AC5 | [test] | Given a track whose only speech starts at 100.3 s, so that its piece starts at 100.0 s, and a transcriber that returns a segment from 0.1 s to 0.2 s for that piece, when the meeting is written up, then the saved line starts at 100 100 ms and ends at 100 200 ms. |
| AC6 | [test] | Given speech ranges with a gap shorter than 2 s between them, they become one piece that includes the gap. Given a gap of 2 s or longer, they become two pieces and the gap is not transcribed. |
| AC7 | [test] | Each speech piece starts 300 ms before its speech and ends 300 ms after it. The padding is cut at the start and the end of the track. |
| AC8 | [test] | Given an Endpoint and speech that starts less than 300 ms after a possibly-muted stretch ends, the uploaded piece starts at the end of the stretch: the padding never reaches into the stretch. |
| AC9 | [test] | Given a speech piece longer than the chunk length, it is cut into chunks as today (at the quietest tenth of a second in the last quarter), and no chunk is longer than the chunk length. |
| AC10 | [test] | Given a meeting where the speech check finds no speech on either track, when it is written up, then nothing is uploaded, the Local model receives nothing, the meeting's state is `done`, it has no lines, and it has no failure. |
| AC11 | [reading] | The speech check receives at most one window of a track as `f32` at a time, and a window is at most 4 minutes plus the overlap. The code makes no `f32` copy of a whole track for the speech check. |
| AC12 | [test] | Given an Endpoint that failed on one chunk of a meeting, when the meeting is retried with the same audio and the same speech ranges, then only the failed chunk is uploaded: the chunks kept in `endpoint.json` match by track and position. |
| AC13 | [test] | Given an `endpoint.json` written by a build from before the change, whose chunks sit at positions the new pieces do not have, when the meeting is retried, then the file loads with no error, the new pieces are uploaded, and the meeting's state is `done`. |
| AC14 | [test] | Given speech that lies across the border of two windows, the speech check's result for the track holds it as one range, and it is transcribed once. |
| AC35 | [test] | Given an Endpoint and a track where the speech check finds two speech ranges 10 s apart, one of 0.2 s (0.8 s with its padding, under the 0.9 s minimum of [Q25](questions.md)) and one of 0.4 s (1.0 s with its padding), when the meeting is written up, then only the second one is uploaded, and the uploaded samples are 1.0 s long in total. |
| AC36 | [test] | The same track as AC35 with the Local model: the Local model receives 1.0 s of audio in total. |
| AC48 | [test] | Given a meeting with speech that the fake speech check misses (it returns no range for the window), when Transcribe again runs with the Local model, then the speech check is not called and the Local model receives all the audio louder than `QUIET`, as before the change. When Transcribe again runs with an Endpoint, or on Retry or Transcribe locally, the check runs as usual ([Q24](questions.md)). |

### The order of work

| AC | Check | Criterion |
|---|---|---|
| AC38 | [test] | Given the Local model and a track of two windows with speech in the middle of each, when the meeting is written up, then the Local model receives the first window's speech before the speech check is called on the second window. |
| AC39 | [test] | Given an Endpoint, and a track of two windows with speech in the middle of each, where the fake speech check of the second window waits (5 s at most) until the Endpoint has received a chunk, when the meeting is written up, then the wait ends because the first window's chunk arrived, and the meeting's state is `done`. |
| AC40 | [test] | Given an Endpoint, and a track three chunk lengths long that the speech check says is all speech, where the fake speech check of the last window waits (5 s at most) until the Endpoint has received a chunk, when the meeting is written up, then the wait ends because a chunk arrived: one long piece gives up its full chunks before the piece ends. The chunks uploaded are the same chunks that cutting the whole piece at once gives. |
| AC41 | [test] | Given an Endpoint, a mic track with speech outside any possibly-muted stretch in its first window and speech inside a possibly-muted stretch in a later window, and a Local model that returns an error, when the meeting is written up, then the meeting's state is `failed` with the Local model's error, and `endpoint.json` holds the chunk that was uploaded. When the meeting is then retried with a Local model that works, that chunk is not uploaded again. |
| AC42 | [test] | Given the Local model and a track of two windows with speech in the middle of each, when the meeting is written up, then the values that `progress` gets never go down, each one is at least 0 and under 1, and one above 0 arrives before the speech check is called on the second window. |
| AC47 | [test] | Given an Endpoint, and Me and Them tracks with speech in several windows, where the fake Endpoint answers the chunks in the reverse of the order they were sent, when the meeting is written up, then the saved transcript lines are in the same order, with the same times and text, as when the Endpoint answers in the order sent ([Q22](questions.md)). |

### When the speech check can't run

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | Given an Endpoint and a speech check that fails on every window with the reason `no model`, when the meeting is written up, then the uploaded chunks are the same chunks the build before the change uploads for that audio (4-minute cuts, all-quiet chunks skipped), the meeting's state is `done`, and its note contains `Silence wasn't skipped: no model`. |
| AC16 | [test] | The same as AC15 with the Local model: the Local model receives the same audio as before the change, and the note is the same. |
| AC17 | [test] | Given a speech check that fails on one window only, when the meeting is written up, then all the audio of that window is transcribed, the other windows have only their speech transcribed, and the note contains `Silence wasn't skipped:` one time. |
| AC18 | [test] | Given a meeting whose speech check ran on every window, its note does not contain `Silence wasn't skipped`. |
| AC19 | [test] | Given a meeting with the note of AC15, when it is transcribed again and the speech check runs, then the note no longer contains `Silence wasn't skipped`. |
| AC20 | [test] | Given a meeting that gets the silence note and one more note (voices or echo), its note holds both, joined with ` · `. |
| AC21 | [test] | Given the model file is not where Myna looks for it, the real speech check returns an error whose text names the file, and it does not panic. |
| AC37 | [test] | Given a track 0.5 s long that is louder than `QUIET`, and a speech check that fails, when the meeting is written up, then all 0.5 s is transcribed: the minimum piece length never drops audio of a window whose check failed. |

### The VAD model

| AC | Check | Criterion |
|---|---|---|
| AC22 | [test] | Given the real model and 30 s of audio that is zeros except for the speech of `src-tauri/tests/fixtures/two-speakers.wav` placed at 10.0 s, the real speech check returns ranges that all lie between 9.0 s and the end of the speech plus 1.0 s, and that cover at least 80% of the fixture's length. This proves that Myna reads the VAD's times in the right unit. |
| AC23 | [test] | Given the real model and 30 s of zeros, the real speech check returns no range and no error. |
| AC49 | [test] | Given the real model and 30 s of audio that is zeros except for one short word (under 0.6 s) cut from `src-tauri/tests/fixtures/two-speakers.wav`, scaled to -20 dB and placed at 10.0 s, the real speech check returns a range that covers the word, and the piece made from it is at least the minimum piece length, so it is transcribed. The same word at -25 dB is missed, and the test asserts it: a known limit, with Transcribe again on the Local model as the way back ([Q24](questions.md), [Q25](questions.md), [Q26](questions.md)). |
| AC24 | [reading] | The speech check uses the values of [Q7](questions.md): threshold 0.4, minimum speech 250 ms, ranges closer than 2 s joined, 300 ms of padding each side. The minimum piece length is the 0.9 s of [Q25](questions.md). Each one is a named constant. If the builder tuned a value, `build.md` names the value, the recording it was tuned on and the result. |
| AC25 | [reading] | `build.md` records how long the real speech check takes on one full window (4 minutes at 16 kHz, release build, the builder's Mac), measured by a test marked `#[ignore]` that the builder ran. There is no limit to pass ([Q10](questions.md), [Q17](questions.md)): the criterion holds when the time and the command that gave it are in `build.md`. |
| AC26 | [test] | `src-tauri/resources/ggml-silero-v5.1.2.bin` exists, is smaller than 1 MB, has the SHA-256 recorded in `build.md` ([Q23](questions.md)), and `bundle.resources` of `src-tauri/tauri.conf.json` lists it. |
| AC46 | [test] | `src-tauri/resources/silero-vad-LICENSE.txt` exists, contains `MIT License` and a line that starts with `Copyright`, and `bundle.resources` of `src-tauri/tauri.conf.json` lists it ([Q12](questions.md)). |
| AC27 | [reading] | The change adds no model to the Models list, no download, no setting and no file in the models folder. |

### The minutes sent

| AC | Check | Criterion |
|---|---|---|
| AC28 | [test] | Given an Endpoint transcribed chunks of 20 s on the Me track and 40 s on the Them track, when the meeting is written up, then its `stt` record has `sent_ms` of 60 000. Chunks kept from an earlier try count. Audio that the Local model did does not count. |
| AC29 | [test] | Given a meeting whose `stt` record has no `sent_ms` (written before the change), the meeting page loads and shows `Transcribed by <model> · <provider> · <cost>` with no minutes. |
| AC30 | [screenshot] | The meeting page of a meeting that an Endpoint transcribed, with the line `Transcribed by <model> · <provider> · <n> of <m> min sent · <cost>`, in light and dark. `n` is the minutes of `sent_ms` and `m` is the minutes of two times the meeting's length ([Q8](questions.md), [Q9](questions.md)). |
| AC31 | [test] | A meeting that the Local model transcribed alone has no `stt` record and shows no `Transcribed by` line, as today. |
| AC43 | [test] | Given `sent_ms` of 30 000 and a meeting length of 60 minutes, the minutes text is `<1 of 120 min sent`: an amount above zero and under one minute shows as `<1`. |
| AC44 | [test] | Given `sent_ms` of 2 050 000 and a meeting length of 7 190 000 ms, the minutes text is `34 of 240 min sent`: each number is rounded to the nearest whole minute, and the second one is always in minutes, never in hours. |
| AC45 | [test] | Given `sent_ms` of 2 040 000 and a meeting whose `duration_ms` is null, the minutes text is `34 min sent`. Given `sent_ms` of 30 000 and a null `duration_ms`, it is `<1 min sent`. |

### Stored data

| AC | Check | Criterion |
|---|---|---|
| AC32 | [reading] | The `stt` record keeps `provider`, `model`, `off` and `cost` with the same names and meanings, and gains only `sent_ms`. `endpoint.json` keeps its fields with the same names and meanings. The diff has no database migration. |

### The upload limit

| AC | Check | Criterion |
|---|---|---|
| AC33 | [reading] | `meeting.rs` has a compile-time assert that a WAV of one full chunk (44 bytes plus 2 bytes for each sample of `CHUNK`) is at most 25 000 000 bytes, with a comment that names OpenRouter's 25 MB limit. |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC34 | [reading] | `README.md` says that meeting notes transcribe only the speech, and that only speech goes to a speech-to-text Endpoint. The two wiki pages of [`context.md`, *Wiki pages*](context.md#wiki-pages) hold the entries listed there, in the page format, each with a link to this pack. |

## Out of scope

- A setting to turn silence skipping off ([Q6](questions.md)).
- A download or a Models row for the VAD model ([Q2](questions.md)).
- Chunks that an old build finished and the new build sends one more time after the update ([Q4](questions.md)). The job does nothing to prevent it.
- Voice typing. The speech check runs for meetings only.
- How voices are told apart, and how echo is judged. Both still read the whole tracks.
- A time limit for the speech check. The builder measures one window and records the time (AC25, [Q10](questions.md)).
- The exact numbers the progress bar shows. It moves by the audio dealt with, window by window, and never goes back (AC42, [Q19](questions.md)).
- Keeping finished chunks when Myna quits or crashes during a write-up. `endpoint.json` is written when the write-up ends or fails, as today.
- Tuning the minimum piece length per language or per speaker. It is one constant.
- Sending the pieces in a smaller format (FLAC, Opus).
- Counting audio that was uploaded more than once (a chunk that failed and was tried again). `sent_ms` counts each transcribed chunk one time.
- Reading the tracks from disk in parts. Both tracks still sit in memory as 16-bit samples, as today.

## Risk

Tier: **high**. Rows of [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md) the change will likely touch:

| Tier | Row | Why |
|---|---|---|
| High | Concurrency | The change is in the meeting write-up, which is part of the meeting session lifecycle. The VAD model is loaded once and used behind a lock. The upload threads now take their chunks while the write-up still checks later windows ([Q22](questions.md)). |
| High | Stored data | The meeting's saved `stt` record gains a field. |
| Medium | Background work | The write-up runs off the UI and now loads a model. |
| Medium | IPC | The meeting page's payload gains `stt.sent_ms`. |
| Medium | Shared frontend state | `src/lib/meetings.ts` (the `Page` type) is used by more than one route. |

The diff touches a `.svelte` file, so **ui** and **ux** join the panel.
