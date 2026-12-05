## Round 1

### What changed

- `src-tauri/resources/ggml-silero-v5.1.2.bin`: new, the VAD model, 885 098 bytes, SHA-256 `29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf`, from `ggml-org/whisper-vad` on Hugging Face.
- `src-tauri/resources/silero-vad-LICENSE.txt`: new, Silero VAD's MIT notice. Both `ggml-org/whisper-vad` (card: `license: mit`) and `snakers4/silero-vad` (`LICENSE`: MIT, "Copyright (c) 2020-present Silero Team") are MIT.
- `src-tauri/tauri.conf.json`: both files in `bundle.resources`.
- `src-tauri/src/vad.rs`: new. `speech(model, audio)` runs the VAD on one window behind one `Mutex` (loaded on first use, on the CPU, a failed load not kept), threshold 0.4, minimum speech 250 ms, centiseconds turned into samples (× 160). `model_path` follows `addon_folder`.
- `src-tauri/src/meeting.rs`: `Stt::speech` with a default body (all speech); constants `JOIN`, `PAD`, `MIN_PIECE`, `OVERLAP` and the compile-time 25 MB assert beside `CHUNK`; `join` and `piece` (pure); `Spoken`, which walks one stretch window by window and gives the final parts, full chunks of long speech early. `write_up` runs the check, the cuts and the transcription in one loop per window. `upload` became `uploading` (workers take chunks from a queue while later windows are checked) and `send` (one chunk with its retries; the AI log step is now `chunk <n>`). The transcript is built from the chunks in the order they were made, so out-of-order answers change nothing. An error of the Local model waits for the uploads, writes `endpoint.json`, then fails. Progress counts audio dealt with. The note gains `Silence wasn't skipped: <reason>`. The `stt` record gains `sent_ms`. 24 new tests.
- `src-tauri/src/meeting_session.rs`: `Mac` overrides `speech` with `vad::speech`.
- `src-tauri/src/lib.rs`: `mod vad`. `src-tauri/src/ai.rs`: the test helper `request` is `pub(crate)`, for the reversed test Endpoint (AC47).
- `src/lib/meetings.ts`: `sent_ms?` on `Page["stt"]`, and `sentText`. `src/lib/Meeting.svelte`: the minutes in the `Transcribed by` line.
- `tests/meetings.node-test.mjs`: AC43 to AC45. `tests/meetings.spec.ts`: AC29, AC31, and AC30 with the two screenshots in `exhibits/`.
- `README.md`, `docs/wiki/product/stories/03-models.md`, `05-meeting-capture.md`: as AC34 and `context.md` say. The branch was brought up to `main` with a merge commit first (no force-push), so the entries sit in the filled pages.

No existing test needed longer audio: every existing track's runs are at least 1 s.

AC24: no value was tuned. AC25: one 4-minute window of `two-speakers.wav` repeated with 3 s of silence between takes **391 ms** on an Apple M4, release build, with the model loaded first (50 ranges). Command: `cargo test --release --manifest-path src-tauri/Cargo.toml --lib -- --ignored one_window_is_timed --nocapture`.

### Defaults taken

None.

### Oath

1. **Architecture.** Entry: `Meetings::transcribe` → `write_up` (on the session's write-up thread, `meeting_session.rs`). Before: build every piece with `runs` + `cuts`, transcribe local ones, then `upload` a finished list. After: for each track and each `runs` stretch, `Spoken::next` takes one window (the chunk length plus 1 s overlap), turns only that window into `f32`, calls `stt.speech` (`Mac` → `vad::speech`, the model in a `static Mutex`), joins ranges, and returns parts that no later window can change; each part is `cuts` into chunks, which are skipped (all below `QUIET`), taken from `endpoint.json` (`Kept`), sent to the upload workers through a channel (`uploading`), or transcribed on this thread. Answers come back on a second channel, read between windows (`try_iter`) and drained at the end. State: the tracks in memory, `got` (each chunk's words by creation order), `kept`, the meeting row (`stt` gains `sent_ms`, `note`).
2. **Why this approach.** Q22 picked the queue over one-window-at-a-time uploads. Checking a whole track first was ruled out by Q10/Q17. Positions, not a rebuilt track, keep line times and `endpoint.json` lookups right. The `Stt` trait method with a default body kept every existing fake and test unchanged. Building the transcript from `got` in chunk order instead of sorting answers makes AC47 hold by construction.
3. **Assumptions.** whisper-rs gives VAD times in centiseconds (AC22 checks it with real speech; if wrong, ranges land 10× off and the test fails). The VAD on the CPU gives the same ranges for the same window every time (if not, a Retry resends chunks: Q11). `cuts` reads only samples before each cut, so early chunks equal later ones (the walk test checks it on several layouts). `WhisperVadContext::new` with a missing file returns an error; I check `is_file()` first anyway, so a missing file never reaches whisper.cpp. A window shorter than whisper's own minimum: don't know how the VAD treats a few samples; an error there only means the window counts as speech.
4. **Races and failure.** The upload workers and the write-up thread interleave; the workers hold the queue lock only around `recv`, never while sending, and no lock is held across `stt.speech`, `stt.transcribe` or `e.send`. The VAD lock is held only inside `vad::speech`, which takes no other lock. A failed chunk doesn't stop the others; the failure text is unchanged. A Local model error stops feeding, drains the answers, writes `endpoint.json`, then fails (AC41). A quit or crash mid write-up keeps no chunk, as before. An older build reads `stt` as JSON and ignores `sent_ms`; `endpoint.json` is unchanged; no migration.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml` (503 passed, 11 ignored); the new tests are named with their AC in comments in `meeting.rs` and `vad.rs`. A mutation run (padding 0, early chunks off) made 15 of them fail. `pnpm test:unit` (AC43 to AC45 pass). `pnpm test:ui` (AC29, AC30, AC31 pass, screenshots in `exhibits/`). The AC25 command above prints the window time.
6. **Blast radius.** Every meeting write-up, Local and Endpoint, Retry and Transcribe locally. The `Stt` trait (implemented by `Mac`, `Scripted` in `meeting_session.rs` and the test fakes; only `Mac` overrides `speech`). The meeting page's `Transcribed by` line. The AI log step text for meeting chunks (`chunk 3` instead of `chunk 3/8`). The app bundle grows by about 0.9 MB.
7. **Not tested.** The real VAD on real meetings with typing and quiet speech (only the fixture and silence). The release bundle (`resource_dir()` path) was not built or run; the debug path is tested. Behaviour on a multi-hour meeting was not run. The VAD's handling of very short windows (a track shorter than a few hundred ms) with the real model.

### Gate

- app builds: pass (34 s)
- Rust tests: pass (37 s)
- clippy: pass (15 s), no warning in a changed file; the 16 left are those on `main`
- frontend types: pass (5 s)
- unit tests: pass (30 s)
- extension tests: pass (0 s)
- UI tests: pass (97 s)

Test counts: Rust 475 passed, 10 ignored → 503 passed, 11 ignored. Unit 52 → 56. UI 407 → 411. The pass is recorded for tree `51cf061`. An earlier run on the round's first commit failed nothing but left two new clippy warnings (`pieces` used only by tests, a complex tuple type); both were fixed before this run.

<details><summary>app builds</summary>

```
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.26 (./src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.01s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests</summary>

```
whisper_vad_detect_speech: n_chunks: 938
test vad::tests::silence_has_no_speech_and_no_error ... ok
whisper_vad_detect_speech: props size: 938
whisper_vad_detect_speech: chunk_len: 256 < n_window: 512
whisper_vad_detect_speech: vad time = 294.72 ms processing 480000 samples
whisper_vad_segments_from_probs: detecting speech timestamps using 938 probabilities
whisper_vad_segments_from_probs: Merged 1 adjacent segments, now have 3 segments
whisper_vad_segments_from_probs: Final speech segments after filtering: 3
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test result: ok. 503 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.41s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy</summary>

```
267 -             for i in (a * SR as f32) as usize..((a + d) * SR as f32) as usize {
267 +             for (i, <item>) in out.iter_mut().enumerate().take(((a + d) * SR as f32) as usize).skip((a * SR as f32) as usize) {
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
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.10s
```

</details>

<details><summary>frontend types</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m
failed to load config from ./factory/dashboard/vite.config.ts
1796487247749 START "."
1796487247750 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.063125ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.082625ms)
✔ a record from before #463 has no minutes text (0.054166ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (667.002667ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (495.30975ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1115.373708ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1638.645625ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (843.661708ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (633.349292ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1303.654ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1088.434209ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (514.609708ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 29758.094042
```

</details>

<details><summary>extension tests</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.172ms)
✔ the constants are the fixture's (1.154ms)
✔ every message matches the fixture (0.277834ms)
✔ what the add-on doesn't understand is ignored (0.075375ms)
✔ frames match the fixture (0.164334ms)
✔ the bundled file is valid (1.604208ms)
✔ a good remote file is taken, and a numeric version is allowed (0.235625ms)
✔ anything off is refused (0.661458ms)
✔ a selector the page can't compile is refused when the caller can check (0.557292ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.3815ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.1425ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.672834ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 201.657042
```

</details>

<details><summary>UI tests</summary>

```
  ✓  393 tests/voice.spec.ts:405:1 › a newer default keeps the edit until Use the new default (439ms)
  ✓  395 tests/voice.spec.ts:421:1 › adding an app moves it from the style that had it; removing one leaves it for Default (417ms)
  ✓  396 tests/voice.spec.ts:436:1 › Add style opens its editor with Default's text; the title follows a rename; shipped styles can't be deleted (447ms)
  ✓  397 tests/voice.spec.ts:453:1 › Delete style removes it, lands on the list, and drops its editor from the history (457ms)
  ✓  398 tests/voice.spec.ts:470:1 › a deleted style's editor leaves the history even with pages visited after it (555ms)
  ✓  399 tests/voice.spec.ts:485:1 › Delete style keeps its red on hover (925ms)
  ✓  400 tests/voice.spec.ts:503:1 › a failed save says why and shows what was kept (355ms)
  ✓  401 tests/voice.spec.ts:512:1 › Sounds is on unless switched off, and saves with the other voice settings (304ms)
  ✓  402 tests/voice.spec.ts:521:1 › Write's empty state while voice typing is off sends you to Listen; Understand says why (396ms)
  ✓  403 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (270ms)
  ✓  404 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (345ms)
  ✓  405 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (302ms)
  ✓  394 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  406 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  407 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (289ms)
  ✓  408 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (272ms)
  ✓  409 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (371ms)
  ✓  410 tests/pill.spec.ts:226:1 › a new dictation clears the question (268ms)
  ✓  411 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (455ms)
  411 passed (1.6m)
```

</details>

### Left running

None.

