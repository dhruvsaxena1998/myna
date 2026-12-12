# Design

The builder adds the tail to `Session::stop`, a cut to `Session::start`, and three things the session asks of a recording. The words are defined in [context.md](context.md#glossary). The criteria are in [spec.md](spec.md).

## Outputs

- `src-tauri/src/dictation.rs`: the real `Recording` counts its samples, gives its latest audio at 16 kHz, and takes a cut.
- `src-tauri/src/session.rs`: the `Recording` trait's three new methods, the tail in `stop`, the cut in `start`, the fakes and the tests.
- `src-tauri/src/vad.rs`: the test of AC7.
- `docs/wiki/product/stories/04-dictation.md`, `README.md` and `GLOSSARY.md`: AC29.

## Constants

In `session.rs`, beside `MIC_WAIT`:

| Name | Value | Meaning |
|---|---|---|
| `TAIL` | 250 ms | The tail after every stop (Q37). |
| `TAIL_MAX` | 650 ms | The tail never runs past this, from the stop (Q37). |
| `TAIL_QUIET` | 160 ms | Quiet after the last speech that ends a growing tail. |
| `TAIL_STEP` | 40 ms | How often the tail reads the speech check after `TAIL`. |
| `TAIL_WINDOW` | 1 s | How much of the latest audio each reading checks. |
| `STOP_SOUND` | 250 ms | The stop-sound window: the recorded stop sound ends 120 to 200 ms after the stop (`proof.md`, A10), plus a margin for the main-thread hop (Q35). |

## Step 1: the `Recording` trait

Add three methods to `trait Recording` (`session.rs:47`):

- `heard(&self) -> usize`: the 16 kHz samples the mic has delivered so far. The real one counts raw frames in its callback and returns `frames × 16000 / rate`.
- `latest(&self, samples: usize) -> (Vec<f32>, usize)`: the last `samples` of the audio so far, as 16 kHz mono, for the speech check, and the 16 kHz position where that audio ends, which is `heard` at the copy. The real one copies the newest raw frames and reads the frame count under its buffer lock, which the callback also holds while it appends and counts, then runs `to_16k_mono` on that copy only. The tail places each range against the stop with this position, never with a second call of `heard`, which may already count a later buffer (Q28).
- `cut(&self) -> TailCut`: a handle that is `Send + Sync + Clone` and ends the clip when called. Name the type `TailCut`, not `Cut`: `runtime::Cut` is #490's cut of silence before speech-to-text (Q11). After the call, the callback keeps no more samples, and `finish` returns the audio up to the cut. The real one stores the frame count at the call in an `AtomicUsize` limit that the callback reads. The limit is the one point where the clip's end is set: `finish` also keeps at most the limit's frames, so a buffer the callback appends while the cut is made is dropped too (Q31).

In `dictation.rs`, move the callback's "append to the buffer unless past the cut" into one function with a unit test (AC16). The rate and channel count are known only on the cpal thread, so share them through atomics set before `stream.play()`. Until they are set, `heard` is 0 and `latest` is empty.

Done when: `dictation.rs` and the fakes build, and the AC16 test passes.

## Step 2: the tail in `stop`

`stop` keeps its first part, in today's order: it clears `live`, takes the slot and adds one to `writing` (Q30). While it still holds the recording slot's lock, it reads `rec.heard()` and, unless that is a quick tap, puts the recording's `TailCut` in the session's tail slot (step 3), with this dictation's token. Only then does it release the recording slot's lock (AC30, Q10). Then it queues the speech job, as today, and:

Every "`sounds` is on" below is the dictation's own `sounds` (`Active.sounds`, `session.rs:123`), read from the setting at its start, never the setting at the stop: the stop sound plays, and the stop-sound window applies, exactly when the dictation's start sound did (Q25).

1. Use the `heard` read under the lock. Under `RATE / 4` it's a quick tap: finish the recording at once, play `Sound::Stop` when the dictation's `sounds` is on, as today. When `finish` returned an error (a mic that never opened hears 0 samples), show "Couldn’t add your words" with it, as today (AC31, Q17); otherwise show `Pill::Idle`. No trace and no Writing either way. This replaces the length check on the finished audio (`session.rs:476`).
2. Otherwise, at once: play `Sound::Stop` when the dictation's `sounds` is on, show `Pill::Writing`, and note `stopped = Instant::now()`. Remove the later `show(Pill::Writing)` so Writing shows once.
3. The `TailCut` is already in the tail slot, put there under the recording slot's lock above.
4. On the dictation's thread, run the tail:
   - Wait until `TAIL` after `stopped`, or until the cut is called.
   - Then read every `TAIL_STEP`, while the time since `stopped` is under `TAIL_MAX`. A reading whose `rec.latest` ends before the stop's position plus `STOP_SOUND` (4000 samples) checks nothing and waits for the next step, so the first reading checks audio that runs to the stop-sound window's end or past it, and a range of speech still going on, which ends at its window's end (`proof.md`, A2), is never dropped (Q37, Q40). Otherwise: run the speech check on the audio of `rec.latest(TAIL_WINDOW)`. A range's end in the stream is the window's end position minus the window's length plus the range's end; the stop's position is the `heard` read under the slot's lock. Drop each range that ends before the stop-sound window's end, the `STOP_SOUND` (250 ms, 4000 samples at 16 kHz) after the stop's position, when the dictation's `sounds` is on. The tail ends when the last speech range ends `TAIL_QUIET` or more before the window's end, or when no range is left.
   - Run each reading on a helper thread and wait for it with `recv_timeout` until `TAIL_MAX`. A reading that fails, or doesn't answer in time, lets the tail run to `TAIL_MAX` (Q9).
   - A cut ends the wait at once.
5. Call this tail's own `TailCut`, then empty the tail slot when it still holds this dictation's token, then call `rec.finish()` and go on as today (AC30, Q18): `audio_ms` from the finished clip, the nothing-heard check on the whole clip, speech-to-text, rules, cleanup, paste. `paste_ms` still counts from `released`. A start that takes the tail slot after that finds it empty, or finds a clip that already ends, so its start sound can't reach the old clip while the mic closes.

When the A1 probe shows a model writes a word for the stop sound, set the samples of the stop-sound window in the clip to 0.0 before speech-to-text, only when the dictation's `sounds` was on, and add a test for it (AC9). Otherwise skip this.

Done when: AC1 to AC8, AC11, AC12, AC17 to AC25 and AC31 pass.

## Step 3: the cut in `start`

Add the tail slot, `tail: Mutex<Option<(Arc<()>, TailCut)>>`, to `Session` (Q33): a dictation's token (`Active.token`) and its recording's `TailCut`. At most one tail runs at a time, because a new press always ends the old tail. A tail that ends by itself empties the slot only when the token in it is its own (`Arc::ptr_eq`), so it never empties a newer dictation's entry. When `stop` fills the tail slot, it is empty, because the start that opened this recording emptied it; should it hold an entry, `stop` calls that entry's `TailCut` before it puts its own (Q34). Hold the tail slot's lock only to fill, empty or take it, never while calling `World` or taking another lock. The one nesting allowed is the recording slot's lock first, then `tail`, in `stop` and `start` alike, so the order never reverses (`AGENTS.md`, *Tests*).

In `start`, while it holds the recording slot's lock, once the checks pass and before `Sound::Start`: take the tail slot's entry, if any, and call its `TailCut`. Then play the start sound and open the new recording, as today. The new press doesn't wait for the old recording to close; the cut alone keeps the start sound out of the old clip. `toggle` reaches `start` because the slot is empty during a tail, so the menu bar's start cuts too.

Done when: AC14, AC15 and AC24 pass, and AC30 holds.

### One source: which recording takes new audio

Which dictation the mic's audio belongs to is kept in three places: the recording slot, the `live` flag and the tail slot. The single point where it changes is the recording slot's lock. In `stop`, under that lock, in this order: clear `live`, take the recording slot, fill the tail slot with the `TailCut`; then release the lock. In `start`, under that lock: take the tail slot's entry and call its `TailCut`, then play `Sound::Start`, open the new recording, fill the recording slot and set `live`. A start therefore sees either the old dictation still in the recording slot (and returns, as for key repeat) or its `TailCut` in the tail slot, never neither, except after a quick tap: its stop puts no `TailCut` in the tail slot, because its clip is thrown away whole, so a start sound that reaches it reaches no text (Q26). A tail that ends by itself calls its own `TailCut` first, then empties the tail slot when the token in it is its own, so from then on the clip ends at the tail's end, whenever the mic closes (Q18). The tail slot may already be empty, or hold a newer dictation's entry: then it is left as it is, and a second call of a `TailCut` changes nothing.

## Step 4: `end` stays as it is

`end` (Esc while recording, a drop, a discard) keeps finishing the recording at once. It never enters the tail.

Done when: AC10 and AC13 pass, and the existing Esc, drop and discard tests pass unchanged.

## The fakes

- `FakeRecording` gets a clock. `heard` is the scripted audio's length. After the stop, the tail grows by 16 samples per ms, delivered `mic_lag` behind the clock (a new field, 0 by default; 20 ms in AC2): `0.1` while the log's new `talk_after_stop: Duration` runs, `0.0` after it. A new `quiet_mic` flag adds no tail samples (AC21). `mic_fails` keeps `heard` at the scripted length, so `finish` fails after a tail (AC25); a new `mic_never_opened` flag makes `heard` 0 and `finish` fail (AC31). `latest` returns the scripted audio and tail so far with their length as its end position. `cut` freezes the tail at that moment, and the log records the instant of the cut, of `finish` and of the stop.
- The fake speech check finds a range for each run of samples that are not zero, unless `no_speech` is set. A new `check_fails` returns an error and a new `check_slow` sleeps 1 s, both only on readings during the tail.
- Tail tests wait up to 2 s. `FakeMac::wait` stays at 1 s for the other tests; add a `wait_for(done, limit)`.
- The fake log records each dictation clip's tail length at `finish`. Existing tests that assert a dictation clip's exact length or time change with the tail, and only these (Q20):
  - `a_pasted_dictation_saves_its_trace` (`session.rs:974`): `audio_ms` is between 1250 and 1330, not 1000.
  - The `heard` asserts of `long_audio_reaches_apple_speech_in_pieces_and_whisper_whole` (1636), `two_dictations_in_a_row_paste_in_order_and_never_run_at_once` (1831), `dictations_paste_in_the_order_they_were_let_go` (1853), `each_load_is_followed_by_one_warm_up_before_any_other_run` (2157), `a_key_press_warms_the_model_again_after_a_minute_without_a_run` (2179), `letting_go_during_the_load_or_the_warm_up_waits_with_writing_and_pastes_once` (2218) and `a_failed_warm_up_shows_nothing_and_the_dictation_still_pastes` (2239) compare each dictation clip with its logged tail taken off, so their numbers stay as written. A clip cut in pieces carries its tail in its last piece. Warm-ups and meeting chunks keep their exact lengths.
  - `dictations_paste_in_the_order_they_were_let_go` waits 700 ms, not 20 ms, before it opens the first mic's gate, so the second dictation's tail has ended by then, as its comment says.
- Existing tests that read the pill or the sounds keep their expected values, with one change: in `a_model_or_mic_failure_says_couldnt_add_your_words_with_the_reason` (`session.rs:1155`), the mic failure's pills become `[Pill::Writing, fails(…)]`, because Writing now shows at the stop, before `finish` fails (AC25, Q12). The same test's mic failure with `mic_never_opened` keeps today's `[fails(…)]` (AC31). `press` and `dictate` take 250 ms longer each.

## Step 5: the record

- `04-dictation.md`: add a *How it works today* line for the tail (it says "a stop with under 0.25 s of audio", not "quick tap", which the page uses for the shortcut's tap; Q21), change the Esc and sounds line, and add a *Decisions* line: "The tail grows while you still talk, as in Hex", with why (most stops wait 250 ms, a cut-off word gets up to 650 ms) and why not the issue's fixed 600 ms, linking Q8 and Q37.
- `README.md`: one clause in the voice typing line, saying Myna keeps listening a moment after you let go, so the last word isn't cut.
- `GLOSSARY.md`: a **Tail** entry beside Dictation session, with the meaning from `context.md`.

Done when: AC29 holds.

## Before the hand-off

Run the Rust tests with a time limit, `pnpm check`, and clippy with no new warnings (`AGENTS.md`, *Tests*). A tail test that runs past its limit is a hang to find. List any process left running in `build.md`.
