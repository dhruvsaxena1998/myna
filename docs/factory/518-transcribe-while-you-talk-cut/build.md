# Build

## Round 1

Blocked: two frozen tests, AC38 and AC61, check a precondition that no build can meet. Every other test passes. The owner decides (below).

### What changed

- `src-tauri/src/chunks.rs`: the pure cut (`Cutter::read`, `Cutter::rest`, `speech_after_cut`) and its constants. `vad::JOIN_GAP` is now `pub(crate)`, so the cut joins ranges the same way.
- `src-tauri/src/dictation.rs`: `Samples::new_audio` resamples the new frames on the caller's thread, `clip` adds the rest through the same resampler, and `Recording::new_audio` keeps the mic thread's error for `finish` (AC49 to AC52). `from_parts` is `#[cfg(test)]`.
- `src-tauri/src/session.rs`: `Live` (the token, the pinned model, the cut state, the runs), the pins, the dictation id, the reader thread, the chunk jobs, the plan and the chunks-path release job, the trace settings, `joined`, the meeting chunk's slot choice, and `Mac::lines`.
- `src-tauri/src/voice.rs`, `runtime.rs`, `models.rs`, `pill.rs`: `voice_live`, `runtime::live`, `Model.live` (left out of the JSON when false, so a custom model saves the beta.28 fields), and the two pill payloads.
- `src/lib/VoiceShortcut.svelte`, `src/routes/settings/+page.svelte`, `src/lib/models.ts`, `src/lib/stats.ts`: the switch, and Stats for nerds' speed from `model_ms`.
- `exhibits/`: AC6's four screenshots, light and dark, on Parakeet TDT v3 (GGUF) and greyed out on Apple Speech.
- `README.md`, `GLOSSARY.md` (*Dictation chunk*), `docs/adr/0006-dictation-transcribes-in-chunks-while-it-records.md`, `docs/wiki/product/stories/04-dictation.md`.

### Frozen tests ruled wrong: AC38 and AC61

`a_second_dictation_never_gets_the_firsts_chunks_or_lines` (AC38) and `a_second_dictation_on_another_model_waits_for_the_firsts_model` (AC61) each set `run_hold` to 100 ms, let go of `talk(4)`, sleep 400 ms, and then assert `ran < 4`: "given: the first still has chunks queued". That can't hold:

- The first chunk is cut at the read that ends at 4.0 s, about 25 ms after the press, and starts at once. The stop comes after `all_read`, about 70 ms after the press.
- Four runs of 101 ms or more, one after another, end about 435 ms after the press, which is about 365 ms after the stop. So at the stop plus 400 ms all four have run.
- A timed run showed it: chunk 1 started 46 ms before the stop, chunk 2 at the stop plus 61 ms, chunk 3 at the stop plus 167 ms, and the check came at the stop plus 405 ms with all four done.

Any build that runs a chunk when it is cut, as AC9 needs, fails this given. Both tests fail in every run (3 of 3 full runs). With `run_hold` at 150 ms in a scratch copy of the two tests, not committed, every assert of both passed in 3 of 3 runs.

needs: user decision. Fix: give the two tests a longer `run_hold` (150 ms), or sleep less after the stop, so the given holds. The tests are frozen, so this build doesn't change them.

### Notes for the review

- The reader runs the speech check on every read, also after a failure, and only stops cutting. The design's step 6.4 skips the check once `off` is set, but the fake's `all_read` waits for every read's check, and AC65 needs reads after the failure.
- Step 8.4 joins the reader only when `Live.cut` is poisoned, as the design says. The builder note to join it every time was not followed: the reader sleeps 0.5 s between reads in the app, so a join could add up to 0.5 s to the wait after the tail.
- Three new clippy warnings sit in frozen test code: `chunks.rs:254` (`is_multiple_of`), `session.rs:4234` (`bool::then` in `filter_map`) and `session.rs:4321` (complex type). None is in the lines this build wrote.

### Gate

- app builds: pass, 88 s
- Rust tests: fail, 72 s: 806 passed, 2 failed (AC38, AC61), 13 ignored
- clippy, frontend types, unit tests, extension tests, UI tests: not run as gate checks, since the gate stops at the first failure. Outside the gate: `pnpm check` passed with 0 errors and 0 warnings; `tests/voice.spec.ts` AC5, `tests/stats.spec.ts` and `tests/traces.spec.ts` passed (42 tests); clippy has no warnings in the lines this build wrote.

Tests before: 51 Rust tests and 2 UI tests red (tests.md: 53 red). After: 2 Rust tests red, both from the precondition above.

<details><summary>Rust tests, last lines</summary>

```
---- session::tests::a_second_dictation_never_gets_the_firsts_chunks_or_lines stdout ----

thread 'session::tests::a_second_dictation_never_gets_the_firsts_chunks_or_lines' panicked at src/session.rs:4863:9:
given: the first still has chunks queued

---- session::tests::a_second_dictation_on_another_model_waits_for_the_firsts_model stdout ----

thread 'session::tests::a_second_dictation_on_another_model_waits_for_the_firsts_model' panicked at src/session.rs:5112:13:
switch true: given: the first still has chunks queued

failures:
    session::tests::a_second_dictation_never_gets_the_firsts_chunks_or_lines
    session::tests::a_second_dictation_on_another_model_waits_for_the_firsts_model

test result: FAILED. 806 passed; 2 failed; 13 ignored; 0 measured; 0 filtered out; finished in 34.45s

error: test failed, to rerun pass `--lib`
```

</details>

<details><summary>app builds, last lines</summary>

```
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.30
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 21s
       Built application at: src-tauri/target/debug/myna
```

</details>

### Left running

None.
