# Context

## Decisions and ADRs

- [Q1](questions.md#q1-the-goal-in-my-words): the goal the owner confirmed. Parakeet TDT v3 GGUF only, the switch on by default, no lost words, and the chunk texts sent as data, not drawn.
- [Q2](questions.md#q2-slice-into-tickets): this job is slice 1. Its fallback is today's path on the whole recording, with no deadline. The lines event and the id on `Listening` stay in this slice.
- [Q3](questions.md#q3-the-release-tail-now-exists): the tail stays. Its audio is part of the last chunk, and `load_ms` counts from its end.
- [Q4](questions.md#q4-quit-during-a-chunked-dictation): a quit works as today, so nothing new is stored.
- [Q5](questions.md#q5-todays-path-already-cuts-long-audio-at-30-s): today's path already cuts at pauses of at most 30 s. The spec names the fallback that way and doesn't say it drops sentences.
- [Q6](questions.md#q6-never-cut-in-the-middle-of-speech): the cut looks on past 20 s for a pause, up to 30 s.
- [Q7](questions.md#q7-do-the-20-s-and-30-s-limits-count-from-a-chunks-start-or-from-its-first-speech) and [Q8](questions.md#q8-the-switchs-help-text-while-the-pill-shows-no-words-yet): answered: the limits count from the first speech, and the help text is "Transcribes while you talk."
- [#518](https://github.com/dhruvsaxena1998/myna/issues/518): the full design written before slicing. Where it and an answer differ, the answer wins: the tail, the fallback, the deadline and the pill.
- [#542](https://github.com/dhruvsaxena1998/myna/issues/542): the slices and the shared decisions. Slice 2 is #543.
- [Research: today's cut on the long recording](research/todays-cut-on-the-long-recording.md): today's path keeps the 2:00 sentence and waits 5.4 s of model time after the release on the 5:40 recording.
- [ADR 0005](../../adr/0005-speech-to-text-on-transcribe-cpp.md): Parakeet TDT v3 GGUF and the speech check run on transcribe.cpp. The speech check returns ranges for a window, and `vad.rs` joins gaps under 140 ms, so a pause is a gap of 140 ms or more.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*: the cut of audio over 30 s, the one speech thread, and "a piece that fails is transcribed once more". The chunks path doesn't change these for today's path.
- [Job 483](../483-keep-recording-600-ms-after/spec.md): the tail, the tail cut and a press during the tail, which the chunks path keeps.
- [Job 482](../482-speech-to-text-on-its-own/spec.md): the speech thread, the load and warm-up at the press, the unload timer, and AC4, dictations paste in the order they were let go.
- [Job 490](../490-speech-to-text-on-transcribecpp/spec.md): `runtime::with_cut` and its pieces, which today's path is.

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md): the part of Myna this job changes: the press, the stop, the speech thread and the model kept between dictations.
- [Tail](../../../GLOSSARY.md): its audio ends the last chunk, and its end starts `load_ms`.
- [Trace](../../../GLOSSARY.md) and [Step](../../../GLOSSARY.md): the speech-to-text step gets `path`, `reason` and `model_ms`.
- [Stats for nerds](../../../GLOSSARY.md): its speed of a model reads `model_ms`.
- [Word to remember](../../../GLOSSARY.md): passed with every chunk; rules cleanup applies them after the join.
- [Rules cleanup](../../../GLOSSARY.md) and [LLM cleanup](../../../GLOSSARY.md): run once on the joined text, as today.
- [Chunk notes](../../../GLOSSARY.md): a meeting's notes per part of a transcript. Not a dictation chunk.
- [Shortcut](../../../GLOSSARY.md): held, locked and menu dictations all take the chunks path.

## Code

- `src-tauri/src/session.rs`, `trait Recording` (line 50): `heard`, `latest` and `cut` from #483. `new_audio` goes beside them.
- `src-tauri/src/session.rs`, `trait World` (line 64): `lines` goes here; `FakeMac` in the same file implements it for the tests.
- `src-tauri/src/session.rs`, `struct Active` (line 143) and `struct Session` (line 154): `Active` gets the dictation's `Live`; `Session` gets the pins.
- `src-tauri/src/session.rs`, `preload` (line 227), `deleted` (line 254), `schedule_unload` (line 334): the three that wait while a model is pinned.
- `src-tauri/src/session.rs`, `load` (line 375) and `ready` (line 396): every model in the dictation slot sits behind `runtime::with_cut`, so today's path on the whole clip is one `dictation::text` call.
- `src-tauri/src/session.rs`, `start` (line 414): the press, the `Listening` pill, the press's load job and the level loop. The pin, the id and the reader start here.
- `src-tauri/src/session.rs`, `stop` (line 479), the release job (line 518), the speech-to-text step (line 572) and `tail` (line 627): the chunks-path release goes here and keeps the release job's place in the queue.
- `src-tauri/src/session.rs`, `impl meeting::Stt` (line 689): the shared slot for a meeting chunk, which skips a pinned model's slot.
- `src-tauri/src/session.rs`, `MIC_WAIT` (line 108): the release job waits this long for its audio, as today.
- `src-tauri/src/dictation.rs`, `Samples` (line 60), `clip` (line 123), `Recording::finish` (line 145), `To16k` (line 179): the stream resampler moves into `new_audio`, and `clip` adds the rest.
- `src-tauri/src/dictation.rs`, `a_stream_in_pieces_comes_out_as_the_whole_does` (line 484): the existing proof that `To16k` in pieces equals the whole, which AC49 builds on.
- `src-tauri/src/dictation.rs`, `text` (line 277): the model's segments joined into one line, for a chunk and for today's path alike.
- `src-tauri/src/runtime.rs`, `engine` (line 38), `with_cut` (line 96), `pieces` (line 106), `Cut::transcribe` (line 147): `live` reads `engine`; a chunk of at most 30 s is one call; `pieces` doesn't change.
- `src-tauri/src/runtime.rs`, `Ggml::bias` (line 257): a no-op unless Whisper, so Parakeet GGUF takes no words.
- `src-tauri/src/vad.rs`, `JOIN_GAP` (line 16) and `speech`: the speech check on one window, with gaps under 140 ms joined.
- `src-tauri/src/meeting.rs`, `OVERLAP` (line 487) and `Spoken::next` (line 640): the meeting's walker reads windows with 1 s of overlap and joins ranges, which the reader copies.
- `src-tauri/src/models.rs`, `Model` (line 27) and `list` (line 204): `live` goes on the model and is filled in `list`. `Model` is also saved as JSON for a model added under Advanced (line 357).
- `src-tauri/src/voice.rs`, `Voice` and `get`, `set` (lines 92 to 200): `voice_live` goes beside `voice_sounds`.
- `src-tauri/src/pill.rs`, `listening` (line 155): the `listening` payload; `lines` goes beside `level`.
- `src-tauri/src/trace.rs`, `Step` and `step_json` (line 168): the step's settings are stored and read as any JSON.
- `src/routes/settings/+page.svelte`, the `understand` page: the Speech-to-text list; the switch goes after Unload after (Q45).
- `src/lib/stats.ts`, `overview` (line 77, the speed at line 104): the speed of a model.
- `src/lib/Traces.svelte` (lines 78, 114): reads only the rules and cleanup steps' settings.

## New ADR

- Dictation transcribes in chunks while it records: a chunks-path dictation is cut at pauses during the recording and its chunks run on the one speech thread with the model pinned for the whole dictation, and any failure falls back to today's whole-recording path, because the paste must not wait on the length and no word may be lost; not true streaming (#267), and no rerun of a failed chunk in this slice (#543) (Q2, Q6, Q24).

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: *How it works today* gets the switch, the cut while the key is held, the last chunk at the release, the fallback to today's path with its reasons, the pinned model, and the trace's `path`, `reason` and `model_ms`; *Decisions* gets the cut at pauses during the hold and the fallback; the two lines that say the 5-minute limit needs no chunking are fixed; the **Code:** line gets `chunks.rs`.

## Glossary

| Word | Meaning |
|---|---|
| Dictation chunk | A part of one dictation's audio, cut while the dictation records (the key held, or a locked or menu dictation running), at a pause or, with no pause, 30 s after its first speech, and transcribed on its own. Not a meeting's chunk and not a piece. Goes into `GLOSSARY.md`. |
| Last chunk | The audio from the last cut to the end of the clip, the tail included. Transcribed at the release. |
| Chunks path | How a dictation with the switch on and a live model becomes text: dictation chunks during the hold, the last chunk at the release, the texts joined. The trace says `path: "chunks"`. |
| Today's path | How a dictation becomes text today: the whole clip, after the release, through `runtime::with_cut`, which cuts audio over 30 s at pauses into pieces of at most 30 s. The trace says `path: "whole"` when a chunks-path dictation falls back to it. |
| Piece | One part of today's cut of audio over 30 s (`runtime::pieces`, #490). Not a dictation chunk. |
| Live model | A model `runtime::live` says can take the chunks path: the `parakeet-gguf` engine today. |
| Pause | A gap of 140 ms or more between the speech check's ranges, or between the last range and the end of the audio read so far. |
| Cut | The point where one dictation chunk ends and the next begins. Not the tail cut, which ends a clip early (#483), and not today's cut into pieces (`runtime::Cut`). |
| Read | One step of the reader, every 0.5 s while recording: the new audio, the speech check on it with 1 s before it, and the cuts it gives. |
| Speech check | The bundled Silero VAD in `vad.rs`: the ranges of speech in a window of 16 kHz audio. |
| Token | The per-dictation `Live` that every chunk job holds. Once it has ended, a chunk job does nothing. A fallback doesn't end it: it only stops the chunk work, and the token and its pin last until the dictation ends. |
| Pinned model | The voice typing model's id at the press of a chunks-path dictation. Every chunk, the fallback and the trace use it. |
| Fallback | Today's path on the whole clip, for a chunks-path dictation whose chunk failed, one of whose chunks with speech in it came back empty, or whose speech check failed. |
| Lines event | `dictation-lines` to the pill: the dictation's id, the last three non-empty chunk texts, oldest first, and `more`. |
| More | True while there is speech whose chunk has no text yet. |
| Wait start | The end of the tail when the pinned model is loaded then, whether a chunk is running or not; else the moment the pinned model's load ends after the tail. `load_ms` ends here and the speech-to-text step's `ms` starts here. |
| Dictation slot | The session's `transcriber`: the one loaded voice typing model that dictations, and meeting chunks on the same model, run on. |
| Meeting notes' own slot | The session's `meeting_transcriber`: the model a meeting chunk loads on the meeting's thread when its model isn't the one in the dictation slot. |
| Release job | The job `stop` queues on the speech thread at the stop. On the chunks path it runs the last chunk, or the fallback. |
