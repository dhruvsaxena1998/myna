# Build

## Round 2

The owner ruled on Q27: (a). The AC10 limit is 672 samples, and the quiet-word test and the wiki expect what transcribe.cpp finds.

### What changed

- `src-tauri/src/vad.rs`: the AC10 test allows 672 samples (one Silero frame plus whisper.cpp's rounding to hundredths of a second). The recorded `whisper-rs` ranges are unchanged.
- `src-tauri/src/meeting.rs`: the AC49 quiet-word test now expects the word to be found at -25 dB, with a piece of at least `MIN_PIECE` that covers it, and missed at -26 dB. A sweep on transcribe.cpp found the word from -18 dB to -25 dB and missed it at -26 dB to -40 dB. At -25 dB the range is `(160800, 165856)` and the piece is `(156000, 170656)`, 0.92 s.
- `docs/wiki/product/stories/05-meeting-capture.md`: the -25 dB line and the *Why* line now say -26 dB, and why the limit moved (transcribe.cpp scores frames at the edge of a word higher, Q27).

### Defaults taken

None.

### Oath

1. **Architecture:** Round 2 changes no production code. Only two tests and a wiki page changed. `vad::speech` and `meeting::piece` are as they were in round 1. The AC10 test calls `vad::speech` on `long_clip` and compares the result with the recorded ranges. The AC49 test calls `vad::speech` on a word at a given loudness, then `piece`.
2. **Why this approach:** This is the owner's ruling on Q27. For the quiet-word test I kept the -20 dB checks and ran the same checks at -25 dB. The test asserts a miss at -26 dB, so it still fails when the check gets more sensitive, as it did at -25 dB before. I turned down asserting only that -25 dB is found, because that drops the bound that sends a check change back to the wiki.
3. **Assumptions:** The -26 dB miss holds on any Mac, because the check runs on the CPU backend. I saw it on this machine only. If another CPU gives different floats, the test fails at the edge and the wiki number moves by 1 dB.
4. **Races & failure:** No new code paths. No stored data changed, so an older Myna is not affected.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- a_lone_quiet_word the_ranges_are_the_ones` gives 2 passed. The full gate below gives 624 passed, 0 failed, 12 ignored. The sweep was a throwaway loop in the test, printing `at_db` and `piece` for -40 to -18 dB, and it was removed before the commit.
6. **Blast radius:** These are tests and docs only. The wiki line changes what users are told about quiet words in meetings: a lone word at -25 dB is now sent.
7. **Not tested:** I did not run the slow tests again this round. No code they cover changed since round 1 (see Round 1's results). I did not run the real app by hand.

### Gate

- app builds: pass, 32 s
- Rust tests: pass, 36 s
- clippy: pass, 15 s. 16 warnings, as in round 1, none in lines this job touched.
- frontend types: pass, 5 s
- unit tests: pass, 32 s
- extension tests: pass, 0 s
- UI tests: not run, since the diff touches neither `src/` nor `tests/`.
- Tests before and after: Rust 636 to 636 (624 run and 12 ignored; round 1 had 622 passing and 2 failing), unit 66 to 66, extension 30 to 30.

<details><summary>app builds</summary>

```
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.15s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests</summary>

```
test vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 624 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 6.97s
```

</details>

<details><summary>clippy</summary>

```

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.57s
```

</details>

<details><summary>frontend types</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from factory/dashboard/vite.config.ts
1796725378310 START "."
1796725378311 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.056958ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.076084ms)
✔ a record from before #463 has no minutes text (0.043875ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1280.74025ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (380.28625ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (786.530166ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1251.656125ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (906.638083ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (686.754625ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1522.532791ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1077.938833ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (548.752042ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 31711.969959
```

</details>

<details><summary>extension tests</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.134667ms)
✔ the constants are the fixture's (0.755792ms)
✔ every message matches the fixture (0.195917ms)
✔ what the add-on doesn't understand is ignored (0.058542ms)
✔ frames match the fixture (0.084583ms)
✔ the bundled file is valid (1.318083ms)
✔ a good remote file is taken, and a numeric version is allowed (0.182167ms)
✔ anything off is refused (0.3385ms)
✔ a selector the page can't compile is refused when the caller can check (0.610375ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.173334ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.099667ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.809167ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 211.480208
```

</details>

### Left running

None.

## Round 1

**Stopped on AC10 (design.md, *AC10 that does not hold*).** On transcribe.cpp the speech check gives the same 16 ranges on the AC10 clip, but one end is 576 samples from the recorded one, and Q11 allows 512. I did not widen the limit or record the ranges again. The owner decides.

- The range is the 12th, `(936480, 974240)` on whisper.cpp and `(936480, 974816)` on transcribe.cpp. The other 31 starts and ends are within 64 samples.
- The cause is one Silero frame at the end of a word. At frame 1902 (sample 973,824), whisper.cpp gave a speech probability of 0.2456, just under the 0.25 that ends speech, and transcribe.cpp gave 0.4391. So the range ends one frame (512 samples) later, plus whisper.cpp's rounding to hundredths of a second. The frames before and after agree: 0.68 and 0.79 at frame 1901, 0.013 and 0.031 at frame 1903. I measured whisper.cpp's probabilities with a throwaway program on `whisper-rs` 0.16.0, outside the repo.
- The same change shows in a second test: `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough` now finds the word at -25 dB, at `(160800, 165856)`, which whisper.cpp missed. That test's own comment says such a change updates the -25 dB line on `05-meeting-capture.md`. I left the test and the page as they are, because the change belongs to the same decision.
- Without one step of my own, the counts would not match either. whisper.cpp joined two ranges less than 200 ms apart before it padded them, and transcribe.cpp doesn't (`whisper_vad_segments_from_probs` in `whisper.cpp`, the merge after the loop). Without the join, transcribe.cpp gave 24 ranges where whisper.cpp gave 16. `vad.rs` now joins padded ranges less than 140 ms apart (200 ms minus the 30 ms padding on each side). Every other VAD option is whisper.cpp's default, as design.md asks.

Options for the owner:

- (a) Accept one frame plus rounding: a limit of 512 samples plus 160 for the rounding to hundredths of a second, so 672. Then also update the -25 dB line on `05-meeting-capture.md` and that test.
- (b) Keep the speech check on whisper.cpp. This can't be done: one binary can't hold two copies of ggml (#486).
- (c) Keep Q11 as it is and look for a transcribe.cpp option or a fix that brings frame 1902 under 0.25. That means a patch of transcribe.cpp, which *Out of scope* rules out.

### What changed

- `src-tauri/Cargo.toml`, `Cargo.lock`: `whisper-rs` is out. `transcribe-cpp = "=0.5.2"` with `metal` (no `shared`) is in.
- `src-tauri/src/vad.rs`: the speech check runs on `transcribe_cpp::Model::vad_session` on the CPU backend, with THRESHOLD 0.4, MIN_SPEECH_MS 250 and whisper.cpp's other defaults. It joins ranges less than 140 ms apart, as whisper.cpp did. Added the AC10 test with the ranges recorded on the `whisper-rs` build (commit f4be48d, before the swap).
- `src-tauri/src/runtime.rs`: Whisper and the new engine `parakeet-gguf` run on transcribe.cpp (`Ggml`). `metal_or_cpu` loads on Metal and falls back to the CPU backend with one log line. `reads_short_windows`, `pieces` (the cut rule), the `Cut` wrapper with one retry per piece, and `with_cut`. Segment times are kept inside the audio. Tests: AC2, AC6 to AC9, AC27 to AC33, AC35, AC49 and AC50. The slow tests cover AC3, AC4, AC21 and AC52.
- `src-tauri/src/session.rs`: `Session::load` puts `with_cut` in front of every loaded model, for dictation and for meeting chunks. `World::speech_check` gives `vad::speech` with the app's resource folder. The AC34 and AC50 session test feeds 75 s through dictation and a meeting chunk.
- `src-tauri/src/models.rs`: `legacy()`. The ONNX Parakeet entries are listed only while they are on disk. Q8's rule sits between the installed default and Apple Speech. Tests: AC12 to AC20, AC25, AC26, AC37, AC40, AC44 to AC46 and AC51, plus the existing tests moved to the new default.
- `src-tauri/src/download.rs`: no code change. Tests: AC22 to AC24 and AC39.
- `models/local.json`: added `parakeet-tdt-v3-gguf` (default). " (ONNX)" is added to the names of the two legacy entries. The ONNX Runtime description now names Sortformer and the ONNX Parakeet models.
- `README.md` and `docs/wiki/product/stories/03-models.md`, `04-dictation.md` and `05-meeting-capture.md`: AC41 to AC43, AC47 and AC48.
- `docs/adr/0005-speech-to-text-on-transcribe-cpp.md`: a draft ADR for the engine swap.

AC5 reading: the words to remember go to transcribe.cpp as `RunOptions::prompt` for Whisper only. An empty `language` goes as `None`, not `"auto"`. transcribe.cpp detects the language when it gets no hint, and it refuses `"auto"` with `language 'auto' not in model's language table` (`transcribe-cpp-sys-0.5.2/src/arch/whisper/model.cpp`, about line 1460). So `None` does what `"auto"` did on whisper.cpp.

AC38 reading: in `v0.0.2-beta.28`, `src-tauri/src/models.rs` lines 203 to 208 find the saved id with `usable(...)`. When it isn't in the list, `.or_else` falls through to the installed default, Apple Speech, the default and any model, and returns no error.

AC26 reading: the `failed` event comes from `Mac::transcriber` in `session.rs` (`model_event(..., "failed", ...)` on `Err`), unchanged by this job. The unit test covers the rest.

### Defaults taken

None.

### Oath

1. **Architecture:** Both paths load a model in `Session::load` (`session.rs`), which calls `World::transcriber` (that is, `runtime::transcriber`) and then `runtime::with_cut(m, t, world.speech_check())`. Dictation reaches it from the key thread, and meeting chunks through `impl meeting::Stt for Session`. The wrapped model lives in the slot `Mutex<Loaded>`, as before. `Cut::transcribe` sends audio of 30 s or less through whole. Longer audio gets one speech check (`vad::speech`, which locks only `VAD`), then `pieces()`, then one call per piece with one retry, with times moved by each piece's start. `runtime::transcriber` sends `whisper` and `parakeet-gguf` to transcribe.cpp through `metal_or_cpu`, and `parakeet-tdt`/`parakeet-unified`/`sortformer` to `parakeet-rs` on ONNX Runtime, as before. `models::list` decides the model in use from the saved pick and the disk. It keeps no stored copy. The Endpoint path doesn't use `Transcriber`, so it isn't cut.
2. **Why this approach:** One wrapper at the single load point, so dictation and meetings can't differ, and the pure `pieces()` function can be property-tested without a model. The fallback takes closures, so AC7 to AC9 run without a model file. Legacy entries are derived from `runtime && engine.is_empty()`, because a new field on `Model` would be stored data. Turned down: a filter in `task_models`. That would change `select`'s signature and its callers, and `list` alone decides what is shown. Also turned down: a `log` sink passed into `with_cut`. `Cut` has a `log: fn(&str)` so the test can see the line.
3. **Assumptions:** The Metal load fails cleanly, with an `Err` and no abort, on a Mac where Metal can't start. Not seen; if it aborts, AC7's promise breaks at run time. transcribe.cpp's Parakeet returns timed segments: seen on the fixture (1 segment). If a longer clip gives an untimed segment, its times are 0, and the cut still moves them by the piece's start. `vad::model_path` resolves in a release build from `resource_dir()`, as `meeting_session.rs` already does. `RunOptions::prompt` for Whisper does what `set_initial_prompt` did: both go in the `<|startofprev|>` slot, but the wording of the prompt differs (HF `get_prompt_ids` form). Not measured on dictation.
4. **Races & failure:** The cut calls `vad::speech` while it holds the transcriber slot. `vad::speech` takes only `VAD`, which no one holds across a slot or database lock, so there is no lock order to break. A dictation waits for the whole cut call on a meeting chunk that shares its slot, as it waited for the whole chunk before. If a piece fails twice, the call returns that error and no text, and the dictation shows the error as any model error. On a quit mid-cut, nothing is stored. Older Myna: it reads `models/parakeet-tdt-v3-gguf/` as an unknown folder and an `active_model` row of an unknown id. `v0.0.2-beta.28` falls back as the AC38 reading says. No migration, table, column or setting key was added. `migrations_only_add` is untouched.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml` passes 622 of 624, and AC10 and the -25 dB test fail as described above. `MYNA_MODELS=/tmp/f490-models cargo test --release ... -- --ignored whisper_transcribes whisper_hinglish_transcribes parakeet_transcribes` gives WER 0.000 to 0.040 and `LongForm` for each Whisper model (below). The rest of the gate passes.
6. **Blast radius:** Every local transcription now goes through `Cut`, Voz and Whisper excepted. Meeting chunks of 4 min get a second speech check and 8 or more model calls in place of one. The ONNX Parakeet rows disappear for users who don't have the files. The catalog default changes, so a fresh install's Recommended row is the GGUF file. `ModelList.svelte` is unchanged. The ONNX Runtime description in the catalog changed.
7. **Not tested:** The fallback to the CPU on a real Mac where Metal fails (only fakes). `parakeet-unified-en` on the ONNX path: its 2.5 GB files weren't downloaded, so the slow test `onnx_parakeet_transcribes` ran only `parakeet-tdt-v3` (WER 0.000) and failed at Unified's missing tokenizer. Not run: Apple Speech's slow test, the `failed` event to the Settings window (reading only), the real app by hand, and long real dictations through the cut on GGUF Parakeet. The AC10 and -25 dB results are open, as above. The new tests were written with the code in the same step and passed on their first full run. The only test seen red before its code was AC2, and AC10 was red before its values were recorded.

### Gate

- app builds: pass, 89 s
- Rust tests: **fail**, 42 s (2 failing: `vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave` and `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough`)
- clippy: pass, 135 s. 16 warnings, all in lines this job didn't touch.
- frontend types: pass, 7 s
- unit tests: pass, 30 s
- extension tests: pass, 1 s
- UI tests: not run, since the diff touches neither `src/` nor `tests/`.
- I ran every check to the end, not stopping at the first failure, so the owner sees all of them.
- Tests before and after: Rust 603 to 636 (listed, ignored included), unit 66 to 66, extension 30 to 30.
- Slow tests (`MYNA_MODELS` pointing at a folder of my own, files checked against the catalog's revision and SHA-256): `parakeet-tdt-v3-gguf` WER 0.000. `whisper-small` WER 0.040, `whisper-medium` 0.000, `whisper-large-v3-turbo` 0.000, `whisper-large-v3` 0.000, `whisper-hinglish-apex` 0.000, each `LongForm`. `parakeet-tdt-v3` (ONNX) WER 0.000. Not run: `parakeet-unified-en`, which wasn't downloaded.

<details><summary>app builds</summary>

```
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 23s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests</summary>

```

thread 'meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough' (4269353) panicked at src/meeting.rs:3231:9:
assertion `left == right` failed: the word at -25 dB is found
  left: Some((160800, 165856))
 right: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave stdout ----

thread 'vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave' (4271946) panicked at src/vad.rs:139:13:
(936480, 974816) vs (936480, 974240): [(47648, 73696), (76320, 114656), (125472, 192992), (274976, 341472), (352800, 419808), (453664, 479712), (482336, 520672), (531488, 599008), (696864, 763360), (774688, 842208), (907808, 933856), (936480, 974816), (985632, 1053152), (1166880, 1192928), (1195552, 1233376), (1244704, 1312224)]


failures:
    meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough
    vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave

test result: FAILED. 622 passed; 2 failed; 12 ignored; 0 measured; 0 filtered out; finished in 7.16s

error: test failed, to rerun pass `--lib`
```

</details>

<details><summary>clippy</summary>

```

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 14s
```

</details>

<details><summary>frontend types</summary>

```

failed to load config from factory/dashboard/vite.config.ts
1796724994206 START "~/Dev/dhruvsaxena1998/myna.factory-490-speech-to-text-on-transcribecpp"
1796724994207 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests</summary>

```
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30499.14475
```

</details>

<details><summary>extension tests</summary>

```
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 211.505875
```

</details>

<details><summary>slow tests</summary>

```
parakeet-tdt-v3-gguf: WER 0.000, 1 segments
parakeet-tdt-v3: WER 0.000, 4 segments
thread 'runtime::tests::onnx_parakeet_transcribes' (4258389) panicked at src/runtime.rs:698:76:
test runtime::tests::onnx_parakeet_transcribes ... FAILED
whisper-small: WER 0.040, 2 segments
whisper-hinglish-apex: WER 0.000, 1 segments
whisper-small: LongForm
whisper-hinglish-apex: LongForm
whisper-medium: WER 0.000, 4 segments
whisper-medium: LongForm
whisper-large-v3-turbo: WER 0.000, 2 segments
whisper-large-v3-turbo: LongForm
whisper-large-v3: WER 0.000, 2 segments
whisper-large-v3: LongForm
    runtime::tests::onnx_parakeet_transcribes
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 632 filtered out; finished in 12.13s
```

</details>

### Left running

None.
