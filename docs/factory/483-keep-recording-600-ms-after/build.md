## Round 2

The charge: the gate at step 7.1 failed on 898b976f in `session::tests::a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit` (`session.rs:2444`). The pill showed `[Listening, Writing, Listening, Writing, Added]` without the first dictation's "Couldn’t add your words".

**Cause:** the test waits on the wrong signal. When a dictation ends, its thread calls `writing.fetch_sub` (so `busy()` turns false), then saves its trace and sweeps old ones under the database lock, and only then shows its result. The test drops the mic gate, polls until `busy()` is false, and reads the pill straight away. When the check lands between `fetch_sub` and `show`, the error isn't there yet.

- Reproduced: 1 failure in 96 runs of the test alone, 48 at once on a loaded machine. No failures in 48 runs at 16 at once.
- Made certain: with a throwaway 200 ms sleep after `fetch_sub`, the test fails on every run, showing the same list.
- This job didn't create the race and didn't widen it. `main` has the same order (`fetch_sub`, trace save, `show`), and on `main` the stuck dictation also reaches the trace save, so the gap is the same code on both. The gate's failure was load and timing.

**Why the fix goes in the test, not the code:** moving `fetch_sub` after `show` would open the opposite gap. `a_panic_in_the_model_ends_this_dictation_and_the_next_on_an_error` (AC32) waits for the result pill and then asserts `!s.busy()`, which holds today only because `busy` drops first. So the test now waits until the error shows (with the same deadline), then asserts `!s.busy()`. It still checks both things it checked before. It isn't a frozen test: `tests.md` doesn't list it. It came from `main` in 4bb34acd.

### What changed

- `src-tauri/src/session.rs` (tests only): `a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit` waits for "Couldn’t add your words" with `STOPPED` to show, then asserts the session isn't busy. Green with the 200 ms probe in place. With the probe removed, 96 of 96 runs pass at 48 at once.

### Gate

- app builds: pass (16 s)
- Rust tests: pass (45 s)
- clippy: pass (15 s), no new warnings (13 on the lib tests, 15 in round 1)
- frontend types: pass (6 s)
- unit tests: pass (31 s)
- extension tests: pass (0 s)
- UI tests: pass (94 s)

Rust lib tests: before (898b976f, the failed gate) 753 passed, 1 failed, 13 ignored. After: 753 passed, 0 failed, 13 ignored. No test added: the fix changes an existing test.

<details><summary>Last lines of each check</summary>

```
== app builds
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.04s
       Built application at: src-tauri/target/debug/myna
app builds: pass (16s)
== Rust tests
test result: ok. 753 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 15.88s
Rust tests: pass (45s)
== clippy
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.22s
clippy: pass (15s)
== frontend types
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)
== unit tests
ℹ skipped 0
ℹ duration_ms 30864.573541
unit tests: pass (31s)
== extension tests
ℹ duration_ms 241.6025
extension tests: pass (0s)
== UI tests
  497 passed (1.6m)
UI tests: pass (94s)
gate passed
```

</details>

### Left running

None.

## Round 1

### What changed

- `src-tauri/src/dictation.rs`: the real `Samples` replaces the stub. The cpal callback appends through `keep`, which keeps nothing past the cut's frame limit. `heard` counts 16 kHz samples, `latest` resamples only the newest slice and reads its end position under the same lock, `cut` sets the limit under the buffer lock, and `clip` keeps at most the limit's frames (Q31). `Recording::finish` returns `clip()`, and `Recording` gains `heard`, `latest` and `cut`.
- `src-tauri/src/session.rs`: the constants `TAIL`, `TAIL_MAX`, `TAIL_QUIET`, `TAIL_STEP`, `TAIL_WINDOW` and `STOP_SOUND`. The tail slot `tail: Mutex<Option<(Arc<()>, TailCut)>>` (Q33). `stop` reads `heard` and fills the tail slot under the recording lock (AC30), then plays the stop sound and shows Writing at the stop. A quick tap finishes at once with no Writing, as before. The new `Session::tail` waits 250 ms, then reads the speech check every 40 ms on a helper thread until 160 ms of quiet or 650 ms. A reading whose audio ends inside the stop-sound window waits for the next step (Q40), and a failed or late reading runs the tail to 650 ms (Q9). The tail then calls its own cut, empties the slot only when it holds its own token, and finishes. `start` takes the slot's entry and cuts it before the start sound. The real `Recording` impl replaces the `todo!()` stubs.
- `src-tauri/src/session.rs` tests: the existing tests that design.md's *The fakes* lists are changed as it says: `audio_ms` 1250 to 1330, the `heard` asserts go through a new `untailed` helper that takes each clip's logged tail off its last piece, a 700 ms wait in `dictations_paste_in_the_order_they_were_let_go`, and in the mic failure `[Writing, fails]`, with a `mic_never_opened` case that keeps `[fails]`. No frozen test changed.
- `src-tauri/src/dictation.rs` test: a new test, `the_latest_audio_ends_where_the_mic_is_and_stops_at_the_cut`, for the real `heard` and `latest`, which no frozen test covers.
- AC9: proof.md's A1 found no model that writes a word for the stop sound, so the clip goes to speech-to-text whole and there is no silencing step.
- `docs/wiki/product/stories/04-dictation.md`: a *How it works today* line for the tail, the Esc and sounds line, and a *Decisions* line for the growing tail with Q8 and Q37 (AC29). `README.md`: a clause in the voice typing line. `GLOSSARY.md`: a **Tail** entry.

**The flaky test:** it is the existing `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, not a #483 test. It failed in 2 of 13 runs of `cargo test --lib -- session:: dictation:: vad::`, with `left: 4, right: 3` at `meeting_session.rs:1073`. It passed 15 of 15 runs alone, and all 8 full `cargo test --lib` runs passed. The test sleeps half of a 40 ms tick after the third menu refresh, then asserts there are exactly 3, so a busy machine lets a fourth tick in. It uses no code this job changes. Not fixed here.

### Gate

- app builds: pass (90 s)
- Rust tests: pass (49 s)
- clippy: pass (16 s), no warning in a changed file (15 warnings, against 19 on the frozen commit)
- frontend types: pass (6 s)
- unit tests: pass (31 s)
- extension tests: pass (0 s)
- UI tests: pass (97 s)

Rust lib tests: before (frozen commit d338014c) 765 tests, 732 passed, 20 failed, 13 ignored. After: 766 tests, 753 passed, 0 failed, 13 ignored.

<details><summary>Last lines of each check</summary>

```
== app builds
   Compiling myna v0.0.2-beta.30 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 23s
       Built application at: src-tauri/target/debug/myna
app builds: pass (90s)
== Rust tests
test result: ok. 753 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 16.52s
     Running unittests src/main.rs
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (49s)
== clippy
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.74s
clippy: pass (16s)
== frontend types
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)
== unit tests
ℹ tests 69
ℹ pass 69
ℹ fail 0
unit tests: pass (31s)
== extension tests
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (0s)
== UI tests
  ✓  497 tests/pill.spec.ts:256:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (466ms)
  497 passed (1.6m)
UI tests: pass (97s)
gate passed
```

</details>

### Left running

None.
