# Context

- [Issue #463](https://github.com/dhruvsaxena1998/myna/issues/463): the job. Its proposal, the 25 MB limit and its three "to find out" items are the base of the spec.
- [`questions.md`](questions.md): the authority. Q1 puts the check before the Local model too. Q2 bundles the model. Q3 gives the fallback and the note's words. Q4 accepts a resend across the update. Q5 adds the minutes to the `stt` record and the page. Q6 rules out a setting. Q7 gives the VAD values. Q8 and Q9 give the minutes line. Q10 and Q17 make the check run window by window, with each piece transcribed as soon as its window is checked, and no time limit. Q11 accepts a resend when the check's result changed between two tries. Q12 ships the licence notice. Q16 and Q18 give the minimum piece length. Q22 is open and non-blocking.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: a settings or JSON blob only gains fields. This is why the `stt` record gains `sent_ms` and nothing else changes, and why `endpoint.json` stays as it is. *Tests*: Rust tests run with a time limit, and no test holds a lock while calling code that takes it. *Shipping*: `README.md` and the wiki pages change in the same commit.
- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs): `write_up` (line 1071) builds the pieces with `runs` (524) and `cuts` (561), skips a piece below `QUIET` (467), uploads with `upload` (1213) and builds the `stt` record (1159). `CHUNK` (465) is 4 minutes. `Kept` and `KeptChunk` (483) are the format of `endpoint.json`. `echo_note` (1294) shows how notes are joined with ` · `. The `Stt` trait (453) is the port the speech check joins. The tests' helpers are `meetings_with` (1567), `tone` (2410), `uploaded` (2519) and the `Count` fake (1788).
- [`src-tauri/src/meeting_session.rs`](../../../src-tauri/src/meeting_session.rs): `Mac` implements `Stt` (line 378) and holds the app handle. `write_up` (316) calls `meetings.transcribe(id, w, w, …)` on its own thread. The `Scripted` fake (553) implements `Stt` for the session's tests.
- [`src-tauri/src/ai.rs`](../../../src-tauri/src/ai.rs): `SttEndpoint::send` (line 593) uploads one chunk as a WAV. It does not change.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): `addon_folder` (line 769) is the pattern for a bundled resource's path: the source folder in a debug build, `resource_dir()` otherwise.
- [`src-tauri/tauri.conf.json`](../../../src-tauri/tauri.conf.json): `bundle.resources` (line 143) holds the bundled files. Today it has only `extension`.
- `whisper-rs` 0.16, `src/whisper_vad.rs` (in `~/.cargo/registry/src/*/whisper-rs-0.16.0/`): `WhisperVadContext::new(path, WhisperVadContextParams)`, `segments_from_samples(WhisperVadParams, &[f32])`, the setters `set_threshold`, `set_min_speech_duration`, `set_min_silence_duration`, `set_speech_pad`. Its docs give the segment times in centiseconds. The context is `Send` and `Sync`, and its calls take `&mut self`, so it needs a lock.
- [`src-tauri/tests/fixtures/two-speakers.wav`](../../../src-tauri/tests/fixtures/two-speakers.wav): about 9 s of real speech, for the tests of the real model.
- [`src/lib/Meeting.svelte`](../../../src/lib/Meeting.svelte), line 612: the `Transcribed by` line. [`src/lib/meetings.ts`](../../../src/lib/meetings.ts), line 27: the `Page` type with its `stt` record; `length` (119) formats a duration.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows *Concurrency* and *Stored data* match, so the tier is high.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md), *Gate*: the checks of a build round.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the two feature pages, and the rule for a page that still has the not-filled marker.
- [ADR 0001](../../adr/0001-no-bundled-llm-phase-1.md): Myna bundles no LLM. The VAD model is not an LLM: it is a speech detector of under 1 MB, so the ADR holds.
- [`GLOSSARY.md`](../../../GLOSSARY.md): *Endpoint*, *Off-device*, *Meeting session* and *AI log* are used as defined there. The job adds no term.

## Wiki pages

The issue has no milestone. These are the two feature pages whose subject the job changes.

- `docs/wiki/product/stories/03-models.md`: an Endpoint for meeting speech-to-text gets only the speech of each track; the VAD model is bundled with its licence notice and is not in the Models list; the meeting shows the minutes sent; a chunk stays under OpenRouter's 25 MB; the decisions of Q2, Q5 and Q6
- `docs/wiki/product/stories/05-meeting-capture.md`: transcription after Stop checks each track for speech window by window and transcribes each piece as soon as its window is checked, for the Local model too; a piece under the minimum piece length is not transcribed; a check that can't run transcribes as before and leaves the note; the decisions of Q1, Q3, Q7, Q10 and Q16

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Endpoint | As in [`GLOSSARY.md`](../../../GLOSSARY.md): an OpenAI-compatible URL the user points Myna at. Here: the one picked for meeting speech-to-text. |
| Local model | The speech model that runs on this Mac for meeting notes (Parakeet by default). |
| Track | One of a meeting's two recordings: Me (`mic.wav`) and Them (`them.wav`), 16 kHz mono 16-bit. |
| Write-up | What Myna does after Stop: transcribe both tracks, merge the lines by time, save them (`write_up` in `meeting.rs`). |
| VAD | Voice activity detector: a small model that says which stretches of audio hold speech. |
| VAD model | The file `ggml-silero-v5.1.2.bin`: whisper.cpp's build of Silero VAD. |
| Speech check | Myna running the VAD on one window of a track to find its speech ranges. |
| Window | The part of a track the speech check gets in one call: at most the chunk length (4 minutes) plus an overlap of 1 s with the window before. The owner's answer to Q10 calls it a "piece" (Q17). |
| Speech range | A stretch of a track that the speech check says holds speech, as a start and an end in samples. |
| Padding | The 300 ms added before and after a speech range, so the first and last sounds of a word are kept. |
| Piece | A stretch of a track that is transcribed in one go: a speech range with its padding, joined with its neighbours closer than 2 s. |
| Minimum piece length | 1 s to start with: a piece shorter than this, measured with its padding, is not transcribed (Q16). |
| Chunk | A piece, or a part of a piece longer than the chunk length, as it goes to the transcriber. |
| Chunk length | `CHUNK` in `meeting.rs`: 4 minutes, the most audio in one call. |
| `QUIET` | The loudness limit of today's rule (160, about -46 dB): a chunk with every sample below it is skipped. |
| Possibly-muted stretch | A part of the mic track where the browser add-on did not report the mic as unmuted, widened by 1 s each way (`MUTE_PAD`). It never goes to an Endpoint. |
| `endpoint.json` | The file in a meeting's folder that keeps what an Endpoint returned for each chunk, by track and position, so a Retry does not send it again. |
| `stt` record | The JSON in the meeting's `stt` column: the Endpoint's provider, model, off-device flag and cost. Empty when the Local model did everything. |
| `sent_ms` | The new field of the `stt` record: the length, in ms, of the chunks the Endpoint transcribed for this transcript, both tracks together. |
| Note | The meeting's `note` text, shown on the meeting page. Its parts are joined with ` · `. |
| Retry | Writing a failed meeting up again. Chunks kept in `endpoint.json` are not sent again. |
| Real speech check | The speech check with the bundled VAD model, as the app runs it. The tests of the write-up use a fake in its place. |
