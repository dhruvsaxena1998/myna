# Context

## Decisions and ADRs

- [questions.md](questions.md) Q1, Q3: the fix goes in the test only, with a fake call that keeps its ear; the tolerance stays at ±50 ms. Q2: no other test is in scope.
- [research/diagnosis.md](research/diagnosis.md): the confirmed cause, the loop and the minimised repro.
- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): the factory this job runs in.
- [`AGENTS.md`](../../../AGENTS.md), *Tests*: Rust tests run with a time limit, and a test never holds a lock while calling code that takes the same lock.

## Glossary terms from `GLOSSARY.md`

- [Meeting session](../../../GLOSSARY.md): the part of Myna that runs one recording. Its tests run it with fakes, and the fake call is one of them.

## Code

- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs), `Meetings::start`: opens the mic, then the call; the mic's first `on` sets the meeting origin. Read it, don't change it.
- `meeting.rs`, `on_clock` and `Track::tap`: how a moment heard on the call becomes a sample position in them.wav.
- `meeting.rs`, `trait Them` and `type Ear`: what the new fake implements and stores.
- `meeting.rs`, `mod tests`: `Fake`, `Call`, `meetings_with`, `samples`, and the two tests this job changes.
- [`research/loop.sh`](research/loop.sh): runs one test in 16 copies at once, as loaded as the gate.

## Wiki pages

- `docs/wiki/product/stories/05-meeting-capture.md`: an entry in the `### Decisions` under `## How it works today` that the them.wav placement tests place the call's sound against the meeting's own clock start, and why.

## Glossary

| Word | Meaning |
|---|---|
| mic.wav | The meeting's 16 kHz track of the user's mic. Its first sample is 0 s on the meeting clock. |
| them.wav | The meeting's 16 kHz track of the other people on the call, padded with silence so it lines up with mic.wav. |
| Meeting origin | The `Instant` the meeting clock starts at: when the mic's first sample was heard, set once in `Meetings::start` (`Active::origin`). |
| Ear | The function (`type Ear`) Myna hands a `Them` when it opens; the call's sound and app names go through it as `Heard` values. |
| Fake call | A test's `Them`. `Call` hands its events to the ear inside `open`, timed from its own clock read; `Kept` stores the ear so the test calls it later. |
| Deaf | The state where Myna can't hear the call: the tap failed, or an app is on the call and only silence comes. `Meetings::deaf()`. |
| Slow-mic test | `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write`: the minimised repro, whose fake mic waits 200 ms after its first write. |
