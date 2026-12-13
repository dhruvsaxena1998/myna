# Build

## Round 2

Review round 1 had no blocking findings. This round moves the switch to Understand, as the owner ruled in Q45.

### What changed

- `src/routes/settings/+page.svelte`: Transcribe while you talk is the last row of Understand's Speech-to-text list, after Unload model when idle, shown while voice typing is on. `can` is the active voice typing model's `live`. A change saves `{ ...voice, live }` with `voice_set`; a failed save puts the old value back and shows the error under the list.
- `src/lib/VoiceShortcut.svelte`: the row and the `can` prop are gone from Listen's Shortcuts. Only `live?: boolean` on `Voice` stays.
- `exhibits/`: AC6's four screenshots retaken on Understand (`understand-transcribe-while-you-talk-{gguf,apple-speech}-{light,dark}.png`), taken with Playwright and the faked backend. The four Listen screenshots are removed.
- `README.md`, `docs/wiki/product/stories/04-dictation.md`: the switch is on Understand, after Unload model when idle; with the model list failing, Understand shows its error and no switch (Q45).

### Gate

`pnpm gate` on the clean tree of commit affe3dab (recorded as a pass for tree d2932aa4):

- app builds: pass, 16 s
- Rust tests: pass, 64 s: 808 passed, 0 failed, 13 ignored
- clippy: pass, 14 s: 13 warnings, the same ones as round 1, all on lines this branch doesn't change
- frontend types: pass, 6 s: 0 errors, 0 warnings
- unit tests: pass, 30 s: 69 passed
- extension tests: pass, 0 s: 30 passed
- UI tests: pass, 95 s: 500 passed

Tests before the round: 1 red (the AC5 test rewritten for Q45). After: 0 red.

<details><summary>Rust tests and clippy, last lines</summary>

```
test result: ok. 808 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 32.96s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
warning: `myna` (lib) generated 9 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
```

</details>

<details><summary>frontend types, unit tests, extension tests and UI tests, last lines</summary>

```
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
ℹ tests 69
ℹ pass 69
ℹ fail 0
ℹ tests 30
ℹ pass 30
ℹ fail 0
  500 passed (1.6m)
UI tests: pass (95s)
gate passed
```

</details>

### Left running

None.

## Round 1

Run twice. The first run was blocked on two frozen tests, AC38 and AC61 (below). The owner ruled both wrong (Q44), the test writer gave them 150 ms runs and cleared three clippy warnings in test code, and the tests were frozen again. The second run changed no code: every frozen test passes and the gate passes.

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

Ruled wrong in Q44. The test writer raised `run_hold` to 150 ms in both tests (commit 0dfa945a).

### Notes for the review

- The reader runs the speech check on every read, also after a failure, and only stops cutting. The design's step 6.4 skips the check once `off` is set, but the fake's `all_read` waits for every read's check, and AC65 needs reads after the failure.
- Step 8.4 joins the reader only when `Live.cut` is poisoned, as the design says. The builder note to join it every time was not followed: the reader sleeps 0.5 s between reads in the app, so a join could add up to 0.5 s to the wait after the tail.
- The three clippy warnings the first run found in frozen test code (`chunks.rs:254`, `session.rs:4234`, `session.rs:4321`) were cleared by the test writer under Q44.

### Gate

Second run, `pnpm gate` on the clean tree of commit 84d912d5 (recorded as a pass for tree 5eadf100):

- app builds: pass, 18 s
- Rust tests: pass, 61 s: 808 passed, 0 failed, 13 ignored
- clippy: pass, 15 s: 13 warnings, all on lines this branch doesn't change (the same as on `main`)
- frontend types: pass, 5 s: 0 errors, 0 warnings
- unit tests: pass, 30 s: 69 passed
- extension tests: pass, 0 s: 30 passed
- UI tests: pass, 91 s: 500 passed

Tests before the build: 53 red (tests.md: 51 Rust, 2 UI). After: 0 red. The first run had ended with 2 Rust tests red, AC38 and AC61.

<details><summary>Rust tests, last lines</summary>

```
test result: ok. 808 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 34.06s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-…)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy, last lines</summary>

```
warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
warning: `myna` (lib) generated 9 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.05s
```

The 13 are in `ai.rs`, `lib.rs`, `agent.rs`, `echo.rs`, `folders.rs`, `markdown.rs`, `rules.rs` and `download.rs`; `git blame` puts each on a line from before the branch.

</details>

<details><summary>app builds, last lines</summary>

```
  Wrote site to "build"
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.30 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.93s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>frontend types, unit tests and extension tests, last lines</summary>

```
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS

ℹ tests 69
ℹ pass 69
ℹ fail 0
ℹ duration_ms 30040.513

ℹ tests 30
ℹ pass 30
ℹ fail 0
ℹ duration_ms 270.443791
```

</details>

<details><summary>UI tests, last lines</summary>

```
  ✓  494 tests/voice.spec.ts:786:1 › transcribe while you talk is greyed out for a model that can't use it (1.8s)
  ✓  495 tests/pill.spec.ts:181:1 › hold mode never counts down (9.6s)
  ✓  496 tests/pill.spec.ts:197:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (291ms)
  ✓  500 tests/pill.spec.ts:256:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (455ms)

  500 passed (1.5m)
UI tests: pass (91s)
gate passed
```

</details>

### Left running

None.
