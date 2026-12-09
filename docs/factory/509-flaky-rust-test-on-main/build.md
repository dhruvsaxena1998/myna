## Round 1

The gate passes. Both them.wav tests now place the call's sound against the meeting origin, and each passes 96 of 96 runs with 16 copies at once. The slow-mic test runs in every `cargo test`.

### What changed

- `src-tauri/src/meeting.rs`, `mod tests` only: a new fake call, `Kept`, that stores the ear it's given, and a helper, `origin(&Meetings)`, that reads the running meeting's clock start. `them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` and `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` use `Kept` and hand the ear half a second of sound that ends at the origin plus 3 s. The slow-mic test lost its `#[ignore]` and its "#509 loop" comment. Every assertion and the ±800-sample position check are unchanged. `Call` and its other users are untouched.
- `docs/wiki/product/stories/05-meeting-capture.md`: one entry in the `### Decisions` under `## How it works today`, on placing the call's sound against the meeting's own clock start, linking Q3 (AC8).

### Defaults taken

None.

### Oath

1. **Architecture:** only test code changed. `Meetings::start` opens the mic, whose first `on` sets `Active::origin`, then opens the `Them` with an `Ear`. Before, the `Call` fake called the ear inside `open` and timed the sound from its own `Instant::now()`, read after the mic's 4 s first write. Now `Kept::open` stores the ear in an `Arc<Mutex<Option<Ear>>>`. After `start` returns, the test reads the origin through `origin(&m)` (takes and releases `m.active`) and calls the stored ear with `Heard::Apps` and `Heard::Audio(origin + 3 s, 0.5 s of sound)`. The sound goes through the real `on_clock` and `Track` code into them.wav.
2. **Why this approach:** the user's answer to Q3 (a). Option (b), reading the fake's clock before the mic writes, still raced (95 of 96 in the diagnosis). Widening the tolerance was ruled out in Q1. Changing how Myna sets the origin was ruled out in Q1: the diagnosis found it right.
3. **Assumptions:** that `Meetings::start` has set the origin by the time it returns (the `Fake` mic writes inside `open`, which `start` calls first). If it hadn't, `origin()` panics with "the mic's first sample starts the clock" rather than passing silently. That the ear's `Heard::Audio` instant is when the samples end, as the `Heard` doc comment says.
4. **Races & failure:** the ear runs on the test thread after `start`, so it can't interleave with the mic's first write any more. The test holds `kept`'s lock while calling the ear, which takes the meeting's `them` track lock and the database lock, never `kept`'s; it drops `kept`'s lock before `m.deaf()` and `m.stop()`. `origin()` doesn't hold `m.active` past its return. Nothing is stored for a user, so no older-build concern.
5. **Proof:** `pnpm gate`: all seven checks pass, Rust 628 passed, 12 ignored. The red run and the loops:

   AC1, before any change to the fakes, from `src-tauri/`:

   ```
   $ cargo test --lib meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write -- --exact --include-ignored
   test meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write ... FAILED
   thread 'meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write' (11692271) panicked at src/meeting.rs:1992:9:
   starts at 2.5 s on the mic's clock, not 43364
   test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 639 filtered out; finished in 0.27s
   ```

   After the fix, `cargo test --lib meeting::tests::them_wav_lines_up`: 2 passed.

   AC5, after the fix, each run as `research/loop.sh 6 meeting::tests::<test>`:

   ```
   == them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source
     96 1 passed
   == them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write
     96 1 passed
   ```

6. **Blast radius:** `Kept` and `origin` are new and used only by these two tests. `Call`, `Fake`, `meetings_with` and every other test are unchanged. The `git diff main` hunks of `meeting.rs` are all inside `mod tests` (from line 1837 on), and no other file under `src-tauri/src/` or `src/` changed (AC6).
7. **Not tested:** that the tests would catch a real misplacement in Myna's code was not shown by breaking `on_clock` on purpose; the position assertion is the same line as on `main`, so it fails the same way it did in the red run.

### Gate

- app builds: pass (97s)
- Rust tests: pass (61s)
- clippy: pass (153s), no warnings in the changed lines; 13 lib-test warnings, as on `main`
- frontend types: pass (5s)
- unit tests: pass (30s)
- extension tests: pass (1s)
- UI tests: pass (99s), 462 passed; no port clash with other jobs' runs
- tests: Rust 627 passed, 13 ignored -> 628 passed, 12 ignored (the slow-mic test now runs), unit 66 -> 66, extension 30 -> 30, UI 462 -> 462

<details><summary>app builds</summary>

```
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 30s
       Built application at: src-tauri/target/debug/myna
app builds: pass (97s)
```
</details>

<details><summary>Rust tests</summary>

```
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok
test result: ok. 628 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 15.35s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (61s)
```
</details>

<details><summary>clippy</summary>

```
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 32s
clippy: pass (153s)
```
</details>

<details><summary>frontend types</summary>

```
COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```
</details>

<details><summary>unit tests</summary>

```
ℹ pass 66
ℹ fail 0
ℹ skipped 0
unit tests: pass (30s)
```
</details>

<details><summary>extension tests</summary>

```
ℹ pass 30
ℹ fail 0
ℹ skipped 0
extension tests: pass (1s)
```
</details>

<details><summary>UI tests</summary>

```
  ✓  460 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (362ms)
  ✓  461 tests/pill.spec.ts:226:1 › a new dictation clears the question (270ms)
  ✓  462 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (443ms)

  462 passed (1.7m)
UI tests: pass (99s)
gate passed
```
</details>

### Left running

None.
