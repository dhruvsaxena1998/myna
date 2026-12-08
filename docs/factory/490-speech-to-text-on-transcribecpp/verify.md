---
proved: 53/53
failing: []
---

53/53 proved. None failing. The two weak proofs of round 2 are now tests that bite: AC26's `failed` event, and AC24's GGUF and Whisper leg. AC53 is new. Its dictation test and its meeting-chunk test each go red when the drop of a failed model is taken out. AC5's new wording matches the code.

## Round 3

Ran in the courtroom worktree at `87a1ad3`. The new code is `07f02a1..87a1ad3`: `session.rs`, `download.rs` and `meeting_session.rs`.

Done-checks:

- `cargo test --lib`: 627 passed, 0 failed, 12 ignored, 7 s. Nothing hung (10 min limit).
- clippy `--all-targets`: no warning in a line this round adds. The only warning in these three files is `download.rs:26`, from before the job.
- No frontend file changed, so `pnpm check` and the UI tests weren't rerun.

Every mutation was reverted with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC53 | `session::tests::a_model_whose_run_fails_is_loaded_again_by_the_next_dictation` (new) | the drop in the dictation path (`session.rs:331`) turned off → red: "dropped from its slot", `left: []`. Restored → green | pass |
| AC53 | `session::tests::a_model_whose_run_fails_is_loaded_again_by_the_next_meeting_chunk` (new) | the drop in `meeting::Stt::transcribe` (`session.rs:411`) turned off → red at `session.rs:1348`, "own slot: false", `left: ["apple-speech"]`. Restored → green | pass |
| AC26 | `session::tests::a_model_that_fails_to_load_sends_its_failed_state_with_the_error` (new), with the round 2 test | the `failed` emit in `Session::load` (`session.rs:219`) removed → red, no events (`[]`). Restored → green | pass |
| AC24 | `download::tests::onnx_runtime_stays_while_any_model_on_disk_or_downloading_needs_it` (new leg) | R4 (GGUF `"runtime": true`) → red at `download.rs:353`, "nothing needs it: removing parakeet-tdt-v3-gguf never removes it". Restored → green | pass |
| AC5 | reading: `runtime.rs` `transcriber` and `Ggml::transcribe` | the prompt is set for Whisper only, when the words aren't empty. The language is the model's, or `None` when the field is empty, and transcribe.cpp then detects it. This matches the new wording | pass |
| AC34, AC50 | `session::tests::long_audio_reaches_apple_speech_in_pieces_and_whisper_whole` | `Session::load` changed, so I reran it in the full run: green. `with_cut` is still called only in `Session::load` (`session.rs:222`) | pass |
| AC1–AC4, AC6–AC23, AC25, AC27–AC33, AC35–AC49, AC51, AC52 | round 2's proofs | this round's diff doesn't touch their code. Their tests are green in the full run | pass |

Besides the matrix, three checks of the new code:

- **The `loaded` and `failed` events.** They are now sent from `Session::load` (`session.rs:216-219`). Every caller holds the slot's `MutexGuard` (`session.rs:270`, `320-321`, `406`), so each event goes out while the lock is held, before anything else can change the slot.
- **Failed runs racing on one slot.** A scratch test (since deleted) ran 4 threads of 50 meeting chunks each, alongside 20 dictations, while turning failures on and off. In 3 runs: no panic and no deadlock (0.3 s each), and at the end one model was in the slot (`loaded 50 freed 49`, `50/49`, `64/63`).
- **Short or silent audio (C80).** This Mac runs macOS 27.0. Every call returned `Ok`:
  - `parakeet-tdt-v3-gguf`: 0.3 s of zeros gave `[]`, 0.3 s of low noise gave "Okay.", and 2 s of zeros gave `[]`.
  - `whisper-small`: "you" for all three.
  - Apple Speech: `[]` for 0.3 s and for 2 s of zeros.
  - `dictation::text` fails only when the model fails. So silence or a short clip doesn't drop a model on these three engines.

## Round 2

Ran in the courtroom worktree `myna.trial-490-speech-to-text` at `07f02a1` (range `9352b70..07f02a1`). The author's checkout had only uncommitted pack files, so nothing was applied.

Done-checks:

- `cargo test --lib`: 624 passed, 0 failed, 12 ignored, 7 s, on the cold build and again after every mutation was restored. Nothing hung (10 min limit on every run).
- Mutation round 1 also failed `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`. That is the known timing flake (#499), in a file this diff doesn't touch. It passed 3 runs of 3 alone.
- clippy `--all-targets`: 14 warning sites, none in a line this diff adds or changes. `download.rs:26` is the `install` signature, which this diff leaves as it was.
- `pnpm check`: 0 errors, 0 warnings. No file under `src/` or `tests/` changed, so the UI tests weren't run.
- Slow tests, `MYNA_MODELS=/tmp/f490-models cargo test --release -- --ignored whisper_transcribes whisper_hinglish_transcribes parakeet_transcribes`: `parakeet-tdt-v3-gguf` WER 0.000 (1 segment). `whisper-small` 0.040, `whisper-medium` 0.000, `whisper-large-v3-turbo` 0.000, `whisper-large-v3` 0.000, `whisper-hinglish-apex` 0.000, each `LongForm`. `parakeet-tdt-v3` (ONNX) WER 0.000. `onnx_parakeet_transcribes` then fails on `parakeet-unified-en`, whose files aren't in the folder (`Failed to open tokenizer.model`). No criterion asks for that slow test.

Mutations were applied in four rounds of one compile each, plus one slow-test round. Each was restored with `git checkout`, and the tree was clean afterwards.

- **R1:** `metal_or_cpu` calls the CPU eagerly, doesn't log and returns Metal's reason. The GGUF engine mapping is removed. `reads_short_windows` loses `voz`. In `Cut`: `bias` does nothing, `<= PIECE` becomes `< PIECE`, the log line and the retry are removed, and segment starts aren't moved. The legacy filter becomes `!legacy(m)`.
- **R2:** `pieces` always cuts at 30 s, with no 1 s floor. `Session::load` has no `with_cut`. vad `THRESHOLD` is 0.3, and the missing-file message changes. The legacy filter is removed. The Q8 rule takes any installed legacy entry. A row is written for ONNX v3. The meeting fallback to voice typing is removed.
- **R3:** vad's join of close ranges is off. The load error names the id, not the name. `Model` gets a new `extra` field. `install` skips ONNX Runtime for a custom model. `remove` ignores a custom ONNX model on disk. Installing GGUF deletes ONNX v3's `vocab.txt`. In the catalog: ONNX v3 is `default`, its revision changes by one character, and Unified's name loses " (ONNX)".
- **R4:** a custom `parakeet-tdt` goes to the ggml arm. The GGUF entry is `runtime: true` with no `default`.
- **Slow:** the clamp of Whisper segment times to the audio's length is removed.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | reading: `src-tauri/Cargo.toml:30` | `transcribe-cpp = { version = "=0.5.2", features = ["metal"] }`. The crate's `default` is `["metal"]`, and `shared` is only pulled in by `dynamic-backends`, which isn't enabled | pass |
| AC2 | `runtime::tests::the_app_links_one_copy_of_ggml` | the test's predicate applied to the base `9352b70` Cargo.lock matches `name = "whisper-rs"` (line 5704) and `name = "whisper-rs-sys"` (5713), so it would be red there. The branch lock has 0 lines with `whisper`. Green | pass |
| AC3 | slow `whisper_transcribes`, `whisper_hinglish_transcribes` | each of the 5 catalog Whisper models, from its catalog `.bin`, WER 0.000 to 0.040 | pass |
| AC4, AC21 | slow `transcribes_the_fixture` (times inside the audio, in order) | clamp removed → red: `whisper-small` ends a segment at 9.6 s, past the audio. Restored → green. GGUF WER 0.000, 1 segment inside the audio | pass |
| AC5 | reading: `runtime.rs` `Ggml::transcribe`, `transcriber` | the prompt is set only when `whisper` is true and the words aren't empty. An empty `language` goes as `None`, not `"auto"`. `transcribe-cpp-sys-0.5.2/src/arch/whisper/model.cpp:1442-1466` rejects any code not in the model's table ("language '%s' not in model's language table"), and with none given it detects the language. So `None` does what `auto` did | pass (deviation from the literal wording) |
| AC6 | `runtime::tests::missing_or_unsupported_models_say_so` | R1 (no GGUF engine mapping) → red, "parakeet-tdt-v3-gguf". R3 (id in the error) → red. Restored → green | pass |
| AC7, AC8, AC9 | `a_model_that_wont_load_on_metal_runs_on_the_cpu_and_says_so_once`, `a_model_that_loads_on_metal_never_tries_the_cpu`, `a_model_that_loads_nowhere_gives_the_cpu_loads_reason` | one R1 mutation turns all three red, each at its own assert (no log line; CPU tried; Metal's reason). Restored → green | pass |
| AC10 | `vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave`; `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough` | R3 (no join) → red, 24 ranges for 16. R2 (threshold 0.3) → the quiet-word test red, found at -26 dB, while the AC10 test stays green: on this clip, 0.3 still gives ranges within 672 samples. The recorded values are those of commit `f4be48d` (whisper-rs 0.16 in its Cargo.toml) and all are multiples of 160, which is whisper-rs's centisecond output. I didn't rebuild `f4be48d` to record them again. The wiki line in `05-meeting-capture.md` says -26 dB | pass |
| AC11 | `vad::tests` that were there before (diff adds only) | R2 (missing-file message) → `a_missing_model_is_an_error_that_names_the_file` red. The other three are green and unchanged | pass |
| AC12, AC13, AC44 | `models::tests::the_catalog_offers_parakeet_v3_as_gguf_and_recommends_it` | R4 → red at `m.default && !m.runtime`. R3 (ONNX v3 default) → red at the one-default assert, `["parakeet-tdt-v3-gguf", "parakeet-tdt-v3"]`. R3 (Unified name) → AC16's test red, its error says "Couldn't load Parakeet Unified (English): …" | pass |
| AC14 | `the_onnx_parakeet_entries_keep_their_files` | R3 (revision `…f1ce` → `…f1cf`) → red | pass |
| AC15 | `with_nothing_on_disk_the_lists_hold_the_gguf_entry_and_no_onnx_parakeet` | R2 (no legacy filter) → red, both legacy ids listed. R4 → red | pass |
| AC16 | `an_onnx_parakeet_entry_on_disk_is_listed_installed_can_be_picked_and_loads_on_onnx_runtime` | R1 (legacy never listed) → red. R3 (name) → red. Restored → green | pass |
| AC17 | `a_saved_pick_of_onnx_parakeet_v3_on_disk_stays_the_model_in_use` | R1 → red. R2 (no meeting fallback) → red, `[v3, gguf]` | pass |
| AC18 | `removing_an_onnx_parakeet_entry_deletes_it_forgets_it_and_takes_it_off_the_lists` | R2 (no legacy filter) → red, still listed after Remove | pass |
| AC19, AC20 | `with_no_pick_the_gguf_entry_once_downloaded_else_apple_speech_and_meetings_follow_voice_typing` | R4 (GGUF not default) → red, Apple Speech kept after the download. R2 (no fallback) → red, `[voz, gguf]` | pass |
| AC22, AC23 | `download::tests::only_sortformer_or_a_custom_onnx_model_fetches_onnx_runtime` | R4 (GGUF `runtime`) → red, `["onnxruntime", "parakeet-tdt-v3-gguf"]`. R3 (custom skips the runtime) → red, `["custom-hf"]` | pass |
| AC24 | `onnx_runtime_stays_while_any_model_on_disk_or_downloading_needs_it` | R3 (custom not counted) → red, "a custom ONNX model on disk". The GGUF/Whisper leg can't go red here: Sortformer is on disk in every state, so R4's GGUF `runtime: true` left it green. That leg holds through AC12's `!m.runtime` | pass (one leg weak) |
| AC25 | `a_path_that_loads_is_added_in_place_and_one_that_doesnt_isnt` (+ `bad.exists()`) | R3 (id in the error) → red. Real transcribe.cpp on a non-GGUF file: `gguf load error (status 4)`, no crash | pass |
| AC26 | `a_custom_whisper_model_that_no_longer_loads_keeps_its_file_and_entry_and_another_can_be_picked`; reading `session.rs:526-534` | R3 → red. The `failed` event with the error is `Mac::transcriber`'s `model_event(…, "failed", {error})`, unchanged, and no test asserts it | pass (event by reading) |
| AC27 | `the_engines_under_advanced_are_unchanged_and_onnx_ones_still_load_on_onnx_runtime` | R4 (custom `parakeet-tdt` to ggml) → red, "model file not found" in place of the ONNX Runtime error | pass |
| AC28 | `audio_of_30_s_or_less_goes_to_the_model_whole_without_the_speech_check` | R1 (`< PIECE`) → red, the speech check ran on exactly 30 s | pass |
| AC29, AC30, AC31 | `the_pieces_cover_every_sample_once_in_order_for_any_audio_and_ranges` (200 seeded cases); `a_cut_falls_in_the_longest_pause_15_to_30_s_ahead_else_5_to_30_else_at_30` | R2 (always 30 s, no 1 s floor) → both red ("a pause was skipped: case 0"; `(0, 480000)`) | pass |
| AC32 | `each_piece_goes_to_the_model_once_in_order_and_its_times_move_by_its_start` | R1 (starts not moved) → red. R2 → red | pass |
| AC33 | `the_words_to_remember_reach_the_model_under_the_cut` | R1 (`Cut::bias` does nothing) → red | pass |
| AC34 | reading: `runtime.rs` `Cut`, `reads_short_windows`, `with_cut`. `session.rs:209-217` `Session::load` | `with_cut` is called only in `Session::load`, which dictation (`session.rs:262`, `313`) and meeting chunks (`394`) both go through. The other `runtime::transcriber` callers are `try_load` for Advanced (`runtime.rs:182`) and tests. An Endpoint is `stt::Transcriber::Endpoint` and doesn't use `runtime::Transcriber`. Backed by `session::tests::long_audio_reaches_apple_speech_in_pieces_and_whisper_whole`: R2 (no `with_cut`) → red, `[1200000]` | pass |
| AC35 | `a_speech_check_that_fails_or_finds_nothing_gives_a_cut_every_30_s`, `a_piece_that_fails_once_is_tried_again_and_kept_once`, `a_piece_that_fails_twice_fails_the_whole_call_and_stops_there` | R1 (no log) → the first red. R1 (no retry) → the second and third red | pass |
| AC36 | reading: `git diff 9352b70..07f02a1 --stat` | `storage.rs` and the keys code are untouched, so there's no migration, table, column, setting key or Keychain name. No added line names a setting or Keychain. The new stored values are the id `parakeet-tdt-v3-gguf` and its folder | pass |
| AC37 | `a_saved_pick_not_in_the_lists_falls_back_to_a_listed_model_never_an_error` | R2 (no legacy filter) → red, the not-on-disk Unified saved pick is used | pass |
| AC38 | reading: `git show v0.0.2-beta.28:src-tauri/src/models.rs`, lines 203-208 | `usable(saved).or(fallback).or_else(default installed).or_else(system).or_else(default).or_else(any)`: an unknown id falls through with no error | pass |
| AC39 | `downloading_the_gguf_entry_leaves_onnx_parakeet_v3_and_onnx_runtime_as_they_were` | R3 (GGUF install deletes `vocab.txt`) → red, `("vocab.txt", None)` | pass |
| AC40 | `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` | R3 (new `extra` field) → red | pass |
| AC41, AC42, AC48 | reading: `docs/wiki/product/stories/03-models.md` | *How it works today*: the list without the ONNX rows, the GGUF on transcribe.cpp, the legacy rows only while on disk, and ONNX Runtime only for Sortformer and custom ONNX models, each with links. *Decisions*: the ONNX path stays hidden and goes later (#491), and ONNX v3 comes before Apple Speech while Unified doesn't, with Q8 and Q21. Every relative link resolves | pass |
| AC43 | reading: `README.md:17`, `README.md:51` | "Parakeet v3 and Whisper run on the Mac's GPU with transcribe.cpp". "CMake 4.4.5, which the transcribe.cpp build needs" | pass |
| AC45, AC46 | `with_no_pick_onnx_parakeet_v3_on_disk_stays_in_use_until_the_gguf_entry_is_downloaded` | R1 → red. R2 (a row written) → red, "nothing is saved for it", 2 rows | pass |
| AC47 | reading: `04-dictation.md`, `05-meeting-capture.md` | each has the cut under *How it works today*. 04 *Decisions* has the cut except Whisper and Voz (Q23), every 30 s on a failed check (Q9) and one retry (Q12), each with its why and link | pass |
| AC49 | `only_whisper_and_voz_read_short_windows` | R1 (no `voz`) → red | pass |
| AC50 | `a_model_that_reads_short_windows_gets_long_audio_whole_and_others_get_pieces`; the AC34 session test | R1 (no `voz`) → red. R2 (no `with_cut`) → the session test red | pass |
| AC51 | `with_no_pick_onnx_parakeet_unified_on_disk_never_becomes_the_model_in_use` | R2 (Q8 rule takes any legacy entry) → red, `[unified, unified]` | pass |
| AC52 | slow `reads_long_audio_itself` in `whisper_transcribes`, `whisper_hinglish_transcribes` | each of the 5 models prints `LongForm`. This is a property of transcribe.cpp, so there is no line of ours to revert | pass |

Wiki (check 7): the three pages that `context.md` lists are each changed. Each says what its entry says, every relative link on them resolves, and each keeps the page format. No charge.

No manual checklist this round. A real fallback to the CPU on a Mac where Metal fails can't be run here. The fakes of AC7 to AC9 cover the logic, and the builder's oath, question 3, states the open assumption.
