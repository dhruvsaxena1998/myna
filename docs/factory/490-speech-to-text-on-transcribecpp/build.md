# Build

## Round 3

The owner ruled on Q28: (a). A loaded local model whose run fails is dropped from its slot, so the next dictation or meeting chunk loads it again (AC53). This round fixes C1, C2 and C4, and the cheap non-blocking C30, C31 and C32.

### What changed

- `src-tauri/src/session.rs`: a failed run in a dictation (`dictation::text`) or a meeting chunk (`meeting::Stt::transcribe`) empties the slot, so the next one loads the model again through `runtime::transcriber` and its Metal-then-CPU load (AC53, C4). The `loaded`/`failed` event to the Settings window moves from `Mac::transcriber` into `Session::load`, behind a new `World::model_event`, so a fake can check it (C1). New tests: `a_model_that_fails_to_load_sends_its_failed_state_with_the_error` (AC26), `a_model_whose_run_fails_is_loaded_again_by_the_next_dictation` and `a_model_whose_run_fails_is_loaded_again_by_the_next_meeting_chunk` (AC53).
- `src-tauri/src/download.rs`: the AC24 test gets a state with ONNX Runtime on disk and no model needing it, then removes the GGUF entry and Whisper small (C2).
- `src-tauri/src/meeting_session.rs`: the meeting `Stt::speech` calls the session's `speech_check`, so one place finds the bundled VAD model (C30).
- `docs/adr/0005-speech-to-text-on-transcribe-cpp.md`: `status: accepted` (C31).
- `docs/wiki/product/stories/05-meeting-capture.md`: the -26 dB line keeps the fact and the Q27 link, without the reasons (C32).
- `docs/wiki/product/stories/03-models.md`: *How it works today* says a model whose run fails is loaded again by the next dictation or meeting chunk, and a new decision line records Q28.
- `docs/factory/490-speech-to-text-on-transcribecpp/spec.md`: AC5 says no language is passed when the field is empty, and transcribe.cpp detects it (the judge's remark, no behaviour change).

### Defaults taken

None.

### Oath

1. **Architecture:** `Session::load` (`session.rs`) still loads a model into a slot only when the id changes. It now sends `World::model_event(id, "loaded" | "failed", …)` itself; `Mac::model_event` calls `crate::model_event`, as `Mac::transcriber` did before, and `Mac::transcriber` only calls `runtime::transcriber`. In `Session::stop`'s worker thread, while it holds the `transcriber` slot lock, an `Err` from `dictation::text` sets `*slot = None` before the error goes to the pill and the trace. In `meeting::Stt for Session::transcribe`, an `Err` from `model.transcribe` sets `*slot = None` on whichever slot it holds (shared `transcriber` or `meeting_transcriber`). A cut model (`runtime::Cut`) returns `Err` only after the one retry of a piece, so the drop follows that retry. The meeting `Mac::speech` (`meeting_session.rs`) calls `session::Mac(app).speech_check()` instead of resolving the VAD path itself.
2. **Why this approach:** I chose dropping the model in the two places that run it, as Q28 rules. I turned down reloading inside `Cut` or `Ggml`, because the slot owns the model and a reload there would hide the error from the pill. I turned down a CPU retry inside the same run, because Q28 asks for the next dictation to reload, not for a second backend mid-run. For C1, I moved the event behind `World`, because the judge asked for a test through that seam, and `Mac::transcriber` can't be faked. For C30, I took the judge's first option, reusing `speech_check`, because it is one line.
3. **Assumptions:** (a) Dropping the `transcribe_cpp` model frees the Metal backend that is in an error state, and a new load makes a new one. This comes from reading the C4 evidence (the backend is made at load); I did not see it on a real Metal failure. If it is wrong, the reload fails, AC7 to AC9 fall back to the CPU, and the user still gets an error or text. (b) Every `Err` from a run is worth a reload. A model that fails on one bad clip is reloaded once for nothing, which costs a load (seconds) on the next dictation.
4. **Races & failure:** The slot lock is held across the run and the drop, so no other dictation or chunk sees a half-dropped slot. Dropping the model takes no lock of the slot (`Drop` of the fake takes only the fake's log, and the real model frees its native session). No code under the lock calls `Session::load` or anything else that takes the same slot. The load on key press and the load on release can both send `failed`, as before. No stored data changed, so an older Myna is not affected.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- a_model_that_fails_to_load a_model_whose_run_fails onnx_runtime_stays`: 4 passed. Before the fixes, the AC26 test failed with `left: []` and the AC53 dictation test failed with `dropped from its slot, left: []`. The AC53 meeting test panicked with `own slot: false, left: ["apple-speech"]`. Removing the `failed` emit from `Session::load` turned the AC26 test red again, and putting it back turned it green. Mutation R4 (`"runtime": true` on the GGUF entry in `models/local.json`) turned the AC24 test red at the new assert, `download.rs:353`, and the file was restored (`git diff` empty). The AC53 dictation test uses 45 s of audio, so the failure goes through the cut and its retry. The full gate is below.
6. **Blast radius:** Every dictation and meeting chunk that fails at run time now reloads the model on the next use, the fakes and Apple Speech included. The Settings window gets the same `loaded`/`failed` events as before, from `Session::load`, the one caller of `World::transcriber`. The meeting speech check behaves as before; it now resolves the VAD path through `session::Mac::speech_check`. Docs: wiki 03 and 05, ADR 0005, spec AC5.
7. **Not tested:** A real Metal failure at run time and the reload on a real GPU: I don't know how to make Metal fail on demand. Slow tests not run again this round: no model code changed (see Round 1). The real app not run by hand.

### Gate

- app builds: pass, 22 s
- Rust tests: pass, 47 s
- clippy: pass, 16 s. 10 lib and 13 test warnings (9 duplicates), none in a line this job touched.
- frontend types: pass, 5 s
- unit tests: pass, 31 s
- extension tests: pass, 0 s
- UI tests: pass, 89 s (434 passed). This round's diff doesn't touch `src/` or `tests/`; `pnpm gate` runs every row.
- Tests before and after: Rust 636 to 639 (627 run and 12 ignored), unit 66 to 66, extension 30 to 30.
- The gate recorded its pass for tree `d1b39cb`.

<details><summary>app builds</summary>

```
  Wrote site to "build"
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.65s
       Built application at: src-tauri/target/debug/myna
app builds: pass (22s)
```

</details>

<details><summary>Rust tests</summary>

```
test voz::tests::errors_and_segments_come_through ... ok
test who::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test who::tests::errors_and_turns_come_through ... ok
test voice::tests::missing_unknown_and_invalid_saved_values_fall_back ... ok
test voice::tests::defaults_to_on_holding_option_space_and_saves_only_valid_choices ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test voice::tests::saving_writes_every_key_as_text_and_an_unset_key_as_empty ... ok
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok
test result: ok. 627 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.30s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (47s)
```

</details>

<details><summary>clippy</summary>

```
    |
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
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.54s
clippy: pass (16s)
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
1796727877771 START "~/Dev/dhruvsaxena1998/myna.factory-490-speech-to-text-on-transcribecpp"
1796727877772 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.308584ms)
✔ a record from before #463 has no minutes text (0.129083ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1430.358875ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (440.139416ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (820.756208ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1135.757667ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (899.165875ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (639.378167ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1428.418583ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1038.388125ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (504.544ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30459.964833
unit tests: pass (31s)
```

</details>

<details><summary>extension tests</summary>

```
✔ the constants are the fixture's (0.900833ms)
✔ every message matches the fixture (0.20875ms)
✔ what the add-on doesn't understand is ignored (0.060333ms)
✔ frames match the fixture (0.093625ms)
✔ the bundled file is valid (2.042083ms)
✔ a good remote file is taken, and a numeric version is allowed (0.201709ms)
✔ anything off is refused (0.346042ms)
✔ a selector the page can't compile is refused when the caller can check (0.057541ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.258375ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.114833ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.607125ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 223.147917
extension tests: pass (0s)
```

</details>

<details><summary>UI tests</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 4:36:19 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  426 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (318ms)
  ✓  427 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  428 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (307ms)
  ✓  420 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  429 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  430 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (288ms)
  ✓  431 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (258ms)
  ✓  432 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (375ms)
  ✓  433 tests/pill.spec.ts:226:1 › a new dictation clears the question (265ms)
  ✓  434 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (504ms)
  434 passed (1.5m)
UI tests: pass (89s)
```

</details>

### Left running

None.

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
