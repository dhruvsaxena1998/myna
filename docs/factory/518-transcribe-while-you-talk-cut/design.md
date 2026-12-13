# Design

The builder adds a chunks path to the Dictation session beside today's path: a pure cut in a new module, a reader thread per dictation, chunk jobs on the speech thread, a per-dictation token that pins the model, and a release job that keeps today's place in the speech queue. The words are defined in [context.md](context.md#glossary). The criteria are in [spec.md](spec.md).

## Outputs

- `src-tauri/src/chunks.rs`, new: the pure cut, its constants and its tests (AC12 to AC15, AC17 to AC19). Add `mod chunks;` in `lib.rs`.
- `src-tauri/src/dictation.rs`: the streamed 16 kHz audio and the mic's error (AC49 to AC52).
- `src-tauri/src/session.rs`: `Recording::new_audio`, `World::lines`, `id` on `Pill::Listening`, the token, the pin, the reader, the chunk jobs, the chunks-path release, the trace settings, the fakes and the tests.
- `src-tauri/src/runtime.rs`: `pub fn live(m: &models::Model) -> bool` and its test (AC3).
- `src-tauri/src/models.rs`: `Model.live`, filled in `list` (AC4).
- `src-tauri/src/voice.rs`: `Voice.live` and the `voice_live` key (AC1, AC2).
- `src-tauri/src/pill.rs`: `id` in the `listening` payload, `pub fn lines`, and the payload test (AC47).
- `src-tauri/src/trace.rs`: the tests of AC53 and AC57. `Trace` and `Step` don't change: `Step.settings` is already a JSON string.
- `src/routes/settings/+page.svelte`, `src/lib/models.ts`: the switch on Understand (AC5, AC6, Q45). `src/lib/VoiceShortcut.svelte` gets only `live?: boolean` on the voice type, if the switch needs it there.
- `src/lib/trace.ts`, `src/lib/stats.ts`: the settings type and the speed (AC54).
- `tests/voice.spec.ts`, `tests/stats.spec.ts`, `tests/traces.spec.ts`: AC5, AC54, AC55.
- `GLOSSARY.md`, `docs/wiki/product/stories/04-dictation.md`, `README.md`: AC60.

## Constants

In `chunks.rs`, as 16 kHz sample counts:

| Name | Value | Meaning |
|---|---|---|
| `PAUSE` | 0.6 s | A pause this long ends a chunk (Q6). |
| `CUT_INTO` | 0.3 s | The cut falls this far into that pause, without waiting for it to end. |
| `MIN_CHUNK` | 2 s | No chunk but the last is shorter. |
| `LOOK` | 20 s | From the chunk's first speech: with no `PAUSE` yet, cut in the longest pause of the last `LOOK_BACK`. |
| `LOOK_BACK` | 10 s | The window `LOOK` searches. |
| `HARD` | 30 s | From the chunk's first speech: the hard cut, when no pause came at all (Q6). |
| `OVERLAP` | 1 s | Each read's speech check also gets this much audio before the read's new audio, as `meeting.rs` does. |

In `session.rs`: `READ`, the read interval, is `self.second / 2`, so 0.5 s in the app and 0.5 ms in tests, as the unload time is. These are starting values. #543 tunes them.

## Locks

A lock is only ever taken after the ones before it in this order, so no two threads can wait on each other: `recording` → `Live.cut` is never taken under it, and the rest follow. AC58 checks this (Q16). The nestings, today's and the new ones:

- Today's: `recording` before `tail` and before `db` (`start` holds `recording` through its setup); `transcriber` and `meeting_transcriber` before `db` (`ready`, `load`, `models::get`); `transcriber` before the speech check's `VAD` lock (`ready`'s warm-up); `db` before what `deleted` takes, because `model_delete` calls it while it holds `db` (`lib.rs:255`).
- `recording` (the slot): may hold `tail`, `db`, `pins` (the press's pin) and the recording's own locks (`buf`, `stream`, `mic`, while `new_audio` or `level` runs). Never `Live.cut` or `Live.runs`. Never while the speech check runs, never while waiting on the speech thread.
- `Live.cut` (the reader's cut state): held by the reader for one read, during which it takes the `VAD` lock (the speech check) and `Live.runs` (adding the read's runs). Held by the dictation thread once after `finish`, to close it, with the same two under it. Never taken while `recording`, `transcriber` or `db` is held.
- `transcriber`: held only on the speech thread, as today. It may hold `db`, `VAD` and `Live.runs`.
- `Live.runs` (the chunk results, the flags and the wait start): a leaf. Held only to read or write its fields.
- `pins`: a leaf. `unpin` drops it before it calls `preload`.
- `VAD`: a leaf.

## Step 1: the recording gives its audio while it runs

`trait Recording` (`session.rs:50`) gets, beside `heard`, `latest` and `cut`:

```rust
/// The new 16 kHz mono audio since the last call, resampled on the caller's thread. Err once the mic's thread has
/// ended with an error (the mic couldn't open or start).
fn new_audio(&self) -> Result<Vec<f32>, String>;
```

In `dictation.rs`:

- `Samples` gets a `stream: Mutex<Stream>`, with `Stream { taken: usize, resampler: Option<To16k>, given: Vec<f32> }`. `taken` counts raw frames already given; `given` is every 16 kHz sample given so far.
- `Samples::new_audio`: with the format unknown, return empty. Copy the raw frames from `taken` up to `min(frames, limit)` under the `buf` lock, and let it go. Then, under the `stream` lock, push the copy through the stream's `To16k` (made on the first call), append the output to `given`, move `taken`, and return the output. The mic callback stays as it is: it only appends and sets the level (AC52).
- `Samples::clip`: when `new_audio` was never called, as today. Otherwise `given`, then the resampler's `push` of the raw frames from `taken` up to the limit, then its `finish`. When the limit is below `taken`, truncate `given` to `limit × 16000 / rate` samples and skip the push. The whole equals `to_16k_mono` of the raw frames up to the limit (AC49, AC50, A2).
- `Recording` gets `mic: Mutex<Option<Result<(), String>>>`. `new_audio` calls `done.try_recv()`. A message there before `finish` is always the mic thread's error, because the thread sends only after `stop` or after its `run` failed. It keeps the message in `mic` and returns the error. `finish` uses the kept message when there is one, else `done.recv()` as today, so a message `new_audio` took never makes `finish` wait forever (AC51).

Done when: AC49, AC50 and AC51 pass, and today's `dictation.rs` tests still pass.

## Step 2: the pure cut, `chunks.rs`

A `Cutter` holds the speech ranges found so far, as positions in the recording, joined across gaps under 140 ms (`vad.rs:16`), and the start of the current chunk.

- `read(&mut self, from: usize, to: usize, found: &[(usize, usize)]) -> Vec<(usize, usize)>`: adds the ranges a read found in the window `from..to` (positions in the window, shifted by `from`), joins them with the held ones, and returns the chunks this read ends, in order. A range is never deleted: a range a later window doesn't see stays, which can only remove a cut.
- `rest(&mut self, from: usize, len: usize, found: &[(usize, usize)]) -> Rest`: adds the ranges of the audio after the last read, and returns the last chunk `start..len`, whether it holds speech, and whether the whole recording held any speech.

The cut of one chunk, starting at `start`, with `first` the start of its first speech range and `end` the audio read so far. It is checked in this order after each read, and a chunk with no speech yet never ends (Q6, #518):

1. Walk the pauses after `first`, in order. A pause is a gap between two ranges, or the gap from the last range to `end`. The first pause that is `PAUSE` long or longer, and where `gap start + CUT_INTO − start >= MIN_CHUNK`, gives the cut at `gap start + CUT_INTO`. A gap open at `end` counts once `end − gap start >= PAUSE`.
2. Once `end >= first + LOOK`: the longest pause inside `first + LOOK − LOOK_BACK .. first + LOOK`, cut to that window, gives the cut at its middle.
3. Past that: the first pause that starts after `first + LOOK` and whose end is known (the next range has started) gives the cut at its middle. A pause still open at `end` waits for the next read, unless rule 1 takes it.
4. Once `end >= first + HARD` with no cut: the cut at `first + HARD`.

Rules 1 and 3 give a cut only at or before `first + HARD`. A pause past it is left to rule 4, so no chunk but the last ends more than 30 s after its first speech, whatever the reads' sizes (AC15, Q15).

Then the next chunk starts at the cut. The limits count from `first`, not from `start` (Q7). A last chunk longer than 30 s still reaches the model in pieces of at most 30 s, because the loaded model sits behind `runtime::with_cut` (`session.rs:375`, `runtime.rs:148`).

Done when: AC12 to AC15 and AC17 to AC19 pass. AC15 is a property test over 500 seeded random layouts; print the seed on failure.

## Step 3: the switch and the model check

- `runtime::live(m)`: `engine(m) == "parakeet-gguf"`. #516 adds Parakeet Unified (English) GGUF here.
- `models::Model` gets `#[serde(default)] pub live: bool`, set in `list` for every model of every speech-to-text task. The JSON `add` saves for a model added under Advanced leaves it out (such a model is never live), so `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` passes unchanged (Q17).
- `voice::Voice` gets `#[serde(default = "on")] pub live: bool`. `get` reads `voice_live` with `read_switch(…, true)`; `set` writes it with the other switches.
- Understand (`+page.svelte`, the `understand` page): while `voice?.on`, a row in the Speech-to-text list after `UnloadAfter` (Q45), with `can` the active voice typing model's `live`. Listen's Shortcuts (`VoiceShortcut.svelte`) has no such row. The row:
  - name "Transcribe while you talk", id `voice-live`, a `role="switch"` checkbox checked by `voice.live ?? true`;
  - with `can`, the description is "Transcribes while you talk." (Q8) and a change saves `{ ...voice, live }` with `voice_set`, keeping the page's `voice` in step;
  - without `can`, the checkbox is `disabled`, and the description is "Not available for this model".
- `can` is `!!pick?.live`, from the active voice typing model. `models.ts` gets `live?: boolean`.

Done when: AC1 to AC5 pass, and the screenshots of AC6 are in `exhibits/`.

## Step 4: the token and the pin

In `session.rs`:

```rust
/// One chunks-path dictation: its token, its pinned model and its chunks (#518).
struct Live {
    id: i64,                 // the trace's `started`
    model: String,           // pinned at the press
    prompt: String,          // the words to remember, loaded at the press
    off: AtomicBool,         // no more chunk work: set on a failure, a fallback or the end
    ended: AtomicBool,       // the dictation is over: set once, which unpins
    cut: Mutex<CutState>,    // the reader's: the Cutter, the audio since the last cut, the read position, check_failed, closed
    runs: Mutex<Runs>,       // per chunk: its range, Taken | Done(Ok(text, model time)) | Done(Err); failed; tail_end, wait_start, running
}
```

- `Live::end(&self, s: &Session)`: sets `off`; when `ended.swap(true)` was false, calls `s.unpin(&self.model)`. Every way a dictation ends calls it: `end` (Esc, a discard, a drop), and a guard in the dictation thread of `stop` whose `Drop` calls it, so every early return of its `run` closure ends the token too.
- `Session` gets `pins: Mutex<Pins>`, `Pins { models: Vec<String>, pending: bool }`. The press pushes the pinned id; `unpin` removes one copy and, with `models` empty and `pending` set, clears `pending`, lets the lock go, then calls `preload`.
- `preload` and `deleted`: with `models` not empty, set `pending` and return before they queue anything. `downloaded` goes through `preload`. The job `preload` queues checks `models` again when it runs, and with it not empty sets `pending` and does nothing, so a preload queued before a press never loads or frees the dictation slot during the dictation (AC40, Q19).
- The unload timer (`schedule_unload`): when it fires with `models` not empty, it frees nothing. The dictation's end calls `schedule_unload` as today.
- `impl meeting::Stt`: the shared slot is used only when `active_stt() == id` and `pins.models` is empty or holds `id`. Otherwise the chunk runs on `meeting_transcriber` on the meeting's thread, and `meeting_transcriber` isn't freed (AC42, A12).

Done when: AC40 to AC42 and AC64 pass.

## Step 5: the press

In `start` (`session.rs:414`), after today's checks:

1. `pinned = active_stt()` (today's check already reads it). The dictation takes the chunks path when `v.live` and `runtime::live(&models::get(db, &pinned)?)`. A read error there takes today's path.
2. For the chunks path: load the words (`rules::load`, `rules::prompt`), build `Live` with `id = started`, push the pin, and store `Some(Arc<Live>)` in a new `Active.live`. Today's path leaves it `None`.
3. `Pill::Listening` gets `id: started`, on both paths. `started` is at least one more than the previous dictation's, so two dictations never share an id (AC44, Q28).
4. The press's load or warm-up job loads `pinned` on the chunks path, `active_stt()` on today's path as today.
5. For the chunks path, spawn the reader (step 6).

`Pill::Listening { hold, key, limit, id }` and `pill::listening(app, hold, key, limit, id)` add `"id"` to the payload. `World::lines(&self, id: i64, lines: &[String], more: bool)` is new; the Mac calls `pill::lines`, which emits `dictation-lines` to the `pill` window with `{ "id", "lines", "more" }`. Put each payload in a pure function in `pill.rs` so AC47 tests it.

## Step 6: the reader

One thread per chunks-path dictation. Each `READ`:

1. Lock `recording`. When the slot no longer holds this dictation's token, let go and end the thread. Otherwise call `rec.new_audio()` and let go.
2. Lock `Live.cut`. When it is `closed`, end the thread.
3. On `Err` from `new_audio`: mark the mic failed in the cut state, set `off`, and end the thread. The dictation fails at the release with `finish`'s error (AC39).
4. When `off` is set, skip to 7.
5. Append the new audio to the cut state's audio. Run the speech check on the new audio with the `OVERLAP` before it. On `Err`: set `check_failed` and `off` (AC33).
6. Pass the ranges to `Cutter::read`. For each chunk it returns: add a run to `Live.runs`, copy its audio, and queue a chunk job (step 7) with `on_speech_later`. Drop the audio before the new chunk's start, keeping `OVERLAP` of it.
7. Let `Live.cut` go. When `off` is set, send nothing and go to the next read (AC65, Q31). Else work out the lines: the last three non-empty texts of done chunks, in order, and `more`, which is true when a run with speech has no result yet or the cutter has speech after the last cut. When either changed since the last send, lock `recording`, and when the slot still holds this token, call `world.lines(id, &lines, more)` under that lock, as the level loop calls `world.level`. So no lines event comes after the stop (AC46).
8. A crash in the reader, in the speech check or the cut, is kept: the reader's thread stores the crash's message in `Runs.crashed` and sets `off`, and ends. The speech check and the cut run only under `Live.cut`, so such a crash also leaves `Live.cut` poisoned. Only tests and dev builds get here: the shipped app closes on any crash (A19, #544). There is no fallback and no `reason` for it (AC66, Q35).

## Step 7: a chunk job

On the speech thread:

1. When `off` is set, or the run is already taken, do nothing. Else mark it taken.
2. Lock `transcriber`, `ready(slot, &live.model, false)`. A load error is a failed chunk.
3. In `runs`: set `running` and `loaded`; when `tail_end` is set and `wait_start` isn't, set `wait_start` to now. The press's load job sets `loaded` too once the pinned model is ready.
4. `run(slot, |m| { m.bias(&live.prompt); dictation::text(m, &audio) })`, timed.
5. In `runs`: clear `running`, store `Done(Ok(text, time))`, or `Done(Err)` and set `failed`, clear `loaded` (a failed run frees the slot), then set `off`. A text that is empty once trimmed, from a chunk with speech in it, sets `empty` and then `off` (Q9).

## Step 8: the release on the chunks path

`stop` (`session.rs:479`) keeps its order up to the tail. A quick tap ends as today, and calls `Live::end`. Then:

1. At the stop, queue the release job with `on_speech_queued`, as today, so it keeps the stop's place in the speech queue and dictations paste in the order they were let go (A7, AC29). It waits up to `MIC_WAIT` for its input, as today.
2. On the dictation thread, after the tail and its own cut: in `runs`, set `tail_end`; when `running` or `loaded` is set, set `wait_start` to `tail_end` too, so a model that is loaded and idle there gives `load_ms` 0 (AC30, Q18).
3. `rec.finish()?` as today; a mic error fails the dictation as today. The chunks path never calls `s.active_stt()` at the release: the model is `Live.model`, so a pinned model deleted during the dictation, with no other to take over, doesn't fail it (AC40, Q19).
4. Lock `Live.cut` and set `closed`. This waits for a read in progress, so its chunks are in `runs` before the plan (AC22). When the lock is poisoned, the reader crashed under it: wait for the reader's thread to end, so `Runs.crashed` is written. Then decide the plan:
   - `crashed` set: fail the dictation with the crash's message, as a mic error does: "Couldn’t add your words", no input sent to the release job, so no model runs on the clip, and the trace's outcome is `failed` (AC66, Q35).
   - `check_failed`: run today's nothing-heard check on the whole clip, as today's path does. Plan `Whole("check_failed")`.
   - Else run the speech check on the clip from the last read's end, with `OVERLAP`, and call `Cutter::rest`. An `Err` gives `Whole("check_failed")` (A9).
   - No speech in the whole recording: "Didn't hear anything", as today, with no input sent, so no model runs (AC25).
   - `failed` in `runs`: `Whole("chunk_failed")`. `empty` in `runs`: `Whole("empty")`.
   - Else `Chunks(last)`, where `last` is `None` for a last chunk with no speech in it, whatever its length (AC24, Q32).
5. Send the clip, the plan and the prompt to the release job. It runs on the speech thread after every chunk job queued before the stop:
   1. Every chunk job queued before the stop has run by now (A17). Read `runs` again: `failed` turns a `Chunks` plan into `Whole("chunk_failed")`, and `empty` into `Whole("empty")`, so a chunk that failed or came back empty while it was still queued at the release is caught (AC31, Q10).
   2. `ready(slot, &live.model, false)`; in `runs`, set `wait_start` when unset. A load error fails the dictation with that error, as today's release does (`session.rs:522`): the pinned model deleted before it loaded can't load on any path (AC64, Q30).
   3. `Chunks(last)`: run each run not taken yet, in order, marking each taken (a read that ended after the stop queued it behind this job). Then run `last`. A failure in any of them goes to 5 with `"chunk_failed"`.
   4. When a text from a run with speech in it is empty once trimmed, go to 5 with `"empty"` (Q9).
   5. `Whole(reason)`: set `off`, so queued chunk jobs do nothing. `ready` again (a failed run frees the slot); a load error fails the dictation with that error (AC41, AC64). Then `run(slot, |m| { m.bias(&prompt); dictation::text(m, &clip) })`, timed. This is today's path: the loaded model's cut reads a clip over 30 s in pieces at pauses. Its error fails the dictation, as today (AC34).
   6. Return the wait start, the texts, `path`, `reason` and `model_ms`.
6. On the dictation thread: `load_ms = wait_start − tail_end`. The text is the texts trimmed, the empty ones skipped, joined with one space. Push the speech-to-text step with `ms` from `wait_start` to now and `settings: {"path", "reason", "model_ms"}`. `model_ms` is the sum of the model times of the chunk runs and the last chunk, or the whole run alone after a fallback. Then rules cleanup, LLM cleanup and the paste, as today. `trace.model` is the pinned id.
7. The guard calls `Live::end`, so the pin goes, any pending `preload` runs, and queued chunk jobs do nothing.

Today's path (`Active.live` is `None`) keeps today's code and writes `settings: None` on the step (AC7, AC8, A11).

Done when: AC7 to AC11, AC16, AC20 to AC39, AC43 to AC46, AC61 to AC63, AC65 and AC66 pass.

## One source

Two values live in more than one place on the chunks path (Q11).

- **Whether the dictation falls back, and why.** It lives in `Runs` (`failed`, `empty`), in the cut state (`check_failed`), in `off`, and in the plan. The single point where it takes effect is the release job's read of `runs` in step 8.5.1, after every earlier chunk job has run; the plan the dictation thread makes is only its first guess, and `off` only stops work, it never decides the path. The order of the writes: a chunk job stores its result and `failed` or `empty` under one `runs` lock, and only then sets `off`; the reader sets `check_failed` under `Live.cut`, then `off`. So in each failure state a reader of `off` that finds it set finds the reason already written, and a crash between the two writes leaves the reason with `off` unset, which the release job still reads. A crash in the reader is the one failure decided before the plan: the dictation thread reads `Runs.crashed` in step 8.4, after `closed` is set and, when `Live.cut` is poisoned, after the reader has ended, so no later read can write it, and it fails the dictation, never the path (Q35).
- **The dictation's model.** It lives in the saved pick, `Live.model`, `Pins.models` and the loaded slot. The single point is `Live.model`, written once at the press before the pin is pushed and before any job is queued. The saved pick is read only at the press, and again by the `preload` that `unpin` runs after the end. `Pins.models` only blocks slot changes. The slot is checked against `Live.model` by `ready` before every run, so a slot holding another model is loaded over, never used. The order at the end: `ended` is set, the pin is removed, then `preload` runs, so a preload never sees the pin of a dictation that has ended, and never misses one that hasn't.

## Step 9: the fakes and the session tests

- `FakeRecording::new_audio`: returns the next `Log.read_step` samples of its audio (0.5 s unless set), never past the audio before the stop; with `mic_never_opened`, returns that error.
- Audio for the cut tests: speech samples hold their position plus one, silence is `0.0`. The fake speech check already gives a range for each run of non-zero samples. Add `check_fails: Vec<usize>`, the read numbers whose check fails, `check_panics: Vec<usize>`, the read numbers whose check panics with `check crashed`, and `check_hold: Duration`.
- `FakeModel`: with `Log.positions` set, answers with the first and last non-zero positions it hears, so a pasted text says which ranges reached the model. Today's tests leave it unset and keep `words` and `clip_words`. Add `run_fails: Vec<usize>` (run numbers that fail) and `run_hold: Duration`.
- `FakeMac::lines` logs each call. `Pill::Listening` matches in today's tests gain `id: _`.
- A session test waits with `mac.wait` or `wait_for` and never holds `mac.0` while it calls the session (`AGENTS.md`, *Tests*).
- Run the Rust tests with the Bash tool's 10-minute limit. A run that hits it is a hang to find.

## Step 10: the trace, Stats for nerds and the docs

- `trace.ts`: the speech-to-text step's settings type gets `{ path: "chunks" | "whole"; reason: string | null; model_ms: number }`.
- `stats.ts`, the speed of a model: sum `settings.model_ms` where the step has it, else `ms` (AC54).
- `GLOSSARY.md`: *Dictation chunk*, under `## AI` beside *Dictation session*, with *Chunk notes* and the cut's piece in its `_Avoid_` line.
- `04-dictation.md`: *How it works today* gets the switch, the cut, the release with the last chunk, the fallback with its reasons, the pinned model, and the trace's `path`, `reason` and `model_ms`. *Decisions* gets the cut at pauses during the hold (Q6) and the fallback to today's path (Q2, Q5). Fix the two lines that say the 5-minute limit fits one Parakeet call with no chunking, in *Decisions* and in *Plan (history)*: since #490 a dictation over 30 s is cut at pauses. Add `chunks.rs` to the **Code:** line.
- `README.md`: the switch under what works today.

Done when: AC53 to AC57 and AC60 pass, and `pnpm check`, clippy and the Rust tests pass with no new warnings.
