# Context

## Decisions and ADRs

- [Q1](questions.md#q1-the-goal-in-my-words): the goal the owner confirmed. It names the stops, the tail's place in the trace, and what a press during the tail does.
- [Q8](questions.md#q8-a-fixed-tail-or-one-that-grows-while-you-still-talk): the growing tail, which replaces the issue's fixed 600 ms. It takes Hex's tail, so Hex's failure handling comes with it.
- [Q37](questions.md#q37-a-250-ms-stop-sound-window-stops-the-tail-from-growing): the tail's numbers, 250 ms growing to at most 650 ms, which replace Q8's 200 and 600 ms; the first reading comes when the stop-sound window has ended.
- [Hex research, audio](../../wiki/research/hex/03-audio.md): Hex's tail, lines 39 to 43. The source of the 160 ms of quiet, the 60 ms stop-sound margin, and "a stream failure inside the tail finishes with what was captured".
- [ADR 0005](../../adr/0005-speech-to-text-on-transcribe-cpp.md): the speech check runs on transcribe.cpp's VAD, which returns ranges for a whole window, not a reading per frame. The tail's reading is built on those ranges (A2).

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md): the part of Myna this job changes. The tail lives in its `stop`, and the cut lives in its `start`.
- [Trace](../../../GLOSSARY.md): `audio_ms` grows by the tail, and `paste_ms` keeps counting from the stop.
- [Shortcut](../../../GLOSSARY.md): letting go of it, or pressing it to end a locked dictation, is a stop.

## Code

- `src-tauri/src/session.rs`, `Session::stop` (line 443): takes the recording, closes the mic, plays the stop sound after it closes (473), checks for a quick tap (476), sets `audio_ms` (479) and shows Writing (481). The tail goes here.
- `src-tauri/src/session.rs`, `Session::start` (line 383): plays the start sound before the mic opens. A press during a tail cuts the tail here, before the start sound.
- `src-tauri/src/session.rs`, `Session::end` (line 275): Esc while recording, a drop and a discard. Stays without a tail.
- `src-tauri/src/session.rs`, `Session::toggle` (line 266): the menu bar's start and stop.
- `src-tauri/src/session.rs`, `trait Recording` (line 47) and `trait World` (line 55): what the session can ask of the mic and the speech check. The tests drive them through `FakeMac` and `FakeRecording` in the same file.
- `src-tauri/src/dictation.rs`, `record` and `Recording` (lines 11 to 76): the real mic on a cpal thread. It keeps raw samples and resamples only in `finish`, so today it can't report its length or its audio before then.
- `src-tauri/src/vad.rs`, `speech`: the speech check on one 16 kHz window, with `MIN_SPEECH_MS` 250 and ranges joined across 140 ms gaps.
- `src-tauri/src/shortcuts.rs`, `recording` (line 67): Esc goes to the app when `live` is false, which is why Esc during the tail needs no change.
- `src-tauri/sounds/stop.wav`: the stop sound, 52 ms, 48 kHz mono. `NSSound` plays it without waiting.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: a *How it works today* line for the tail, the stop sound and Writing at the stop, and a press during the tail; the Esc and sounds line says Esc while recording has no tail; a *Decisions* line for the growing tail, with the reason and links of Q8 and Q37.

## Glossary

| Word | Meaning |
|---|---|
| Stop | The moment a dictation stops recording so its clip can become text: letting go of the shortcut, the press that ends a locked dictation, the menu bar's stop, or the menu dictation's time limit. Esc, a drop and a discard are not stops. |
| Tail | The audio the mic records after a stop: 250 ms, or longer while the speech check hears speech, until 160 ms of quiet and at most 650 ms after the stop. |
| Clip | The audio of one dictation that reaches speech-to-text: everything from the mic's start up to the stop, then the tail. |
| Quick tap | A dictation with less than 0.25 s of audio at its stop. It gives nothing and has no tail. Not the shortcut's tap, a press shorter than Count as a tap under, which a second press locks or which is dropped: `04-dictation.md` calls that one a quick tap (Q21). |
| Speech check | The bundled Silero VAD in `vad.rs`. It finds the ranges of speech in a window of 16 kHz audio. |
| Stop-sound window | The first 250 ms after a stop with Start and stop sounds on: the stop sound as the mic records it ends 120 to 200 ms after the stop (`proof.md`, A10), plus a margin for the hop to the main thread (Q35). Speech the check finds only there doesn't grow the tail. |
| Tail cut | Ending a tail early because a new dictation starts. The old clip keeps what the mic had at the cut and nothing after it. Not #490's cut, which leaves silence out of the clip before speech-to-text (`runtime::Cut`) (Q11). |
| Locked dictation | A Hold dictation that a double tap keeps recording until the next press. |
