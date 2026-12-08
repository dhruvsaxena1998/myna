---
proved: 31/31
failing: []
---

31/31 proved. None failing. Every `[test]` criterion has a test that goes red when the lines that implement it are changed: 21 one-line mutations of the Rust code and 6 of the Svelte code. No row needs a manual check.

## Round 1

Ran in the courtroom worktree `myna.trial-491` at `9b95121`. The diff is `b559013..9b95121`.

Done-checks:

- `cargo test --lib`: 650 passed, 0 failed, 12 ignored, 13 s. Nothing hung (10 min limit). In the first full run, `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed once while 20 mutation builds and a Playwright run shared the CPU. It passed 3 times alone and in the full rerun. The diff doesn't touch `meeting_session.rs`.
- `cargo test --lib model_move`: 23 passed.
- clippy `--all-targets`: no warning in a line the diff adds. The two warnings in touched files, `download.rs:26` and `lib.rs:1241`, are in lines from before the job.
- `pnpm check`: 0 errors, 0 warnings.
- `pnpm test:ui`: 442 passed, `tests/model-move.spec.ts` 8 of them. Run on port 1437 with a copy of the config, because another job's dev server held 1430.
- Fakes against the real commands: `model_moves` takes no argument and returns `Offer { from, to, name, open, frees }`. `model_move_keep` takes `{ from }`. `model_delete` takes `{ id, task }` and returns a model id. The fakes in `tests/model-move.spec.ts` match.

Each mutation was put back with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `model_move::tests::a_user_on_onnx_v3_gets_the_gguf_download_asked_for_once_in_the_background` | covers the three shapes. R1 (`started` no longer asks again) is red in the AC3 and AC4 tests. R2 and R21 below change the same filter. Restored → green | pass |
| AC2 | `…the_background_step_does_nothing_when_onnx_v3_isnt_in_use_or_the_move_isnt_its_to_start`, `…when_started_cant_be_written_no_download_is_asked_for` | R10 (`moved` and `closed` start again) → red. R21 (an unknown value is written over) → red. R2 (a failed write of `started` still downloads) → red. Restored → green | pass |
| AC3 | `…a_failed_canceled_or_cut_download_leaves_the_user_on_onnx_and_asks_again_at_each_launch` | R1 (the filter takes `None` only) → red. Restored → green | pass |
| AC4 | `…an_installed_download_is_checked_once_and_a_failed_check_runs_again_next_launch_without_a_new_download` | R4 (a failed check still writes `ready`) → red. R1 → red. Restored → green | pass |
| AC5 | `…only_a_gguf_download_of_a_started_pair_is_checked` | R3 (the check also runs with no state) → red, and the fault matrix too. Restored → green | pass |
| AC6 | `…with_no_pick_onnx_v3_stays_in_use_while_the_move_is_held_even_with_the_gguf_files_on_disk` | R5 (`hold = false` in `models::list`) → red, with 3 other tests. Restored → green | pass |
| AC7 | `…a_saved_pick_of_onnx_v3_stays_until_the_launch_step` | R6 (the launch step's `UPDATE` matches nothing) → red. Restored → green. Nothing else in the diff writes `active_model`: grep of `model_move::` callers in `lib.rs` | pass |
| AC8 | reading: `lib.rs:1751-1757`, `lib.rs:224-227`, `model_move.rs:134-148` | the step runs on `std::thread::spawn` after `sleep(MOVE_DELAY)` (30 s) and calls `model_download`, so the download is in `Data.downloads` and sends `model_event`. No pill, `notify` or window call in `model_move.rs` or the new `lib.rs` lines. In `downloaded`, the lock guards are temporaries of their own statements (`:136`, `:145`), so none is held while `check` loads the model | pass |
| AC9 | `…the_launch_step_switches_every_saved_pick_of_onnx_v3_and_a_user_with_none_to_gguf` | R6 → red. Restored → green | pass |
| AC10 | `…the_launch_step_keeps_another_tasks_other_pick` | R7 (the `UPDATE` rewrites every pick) → red. Restored → green | pass |
| AC11 | `…the_launch_step_changes_no_pick_unless_ready_with_the_gguf_files` | R8 (switch from any state but `moved`) → red. R9 (`ready` without the files doesn't go back to `started`) → red. Restored → green | pass |
| AC12 | `…a_pick_of_onnx_v3_after_the_move_stays` | R10 → red. R8 → red. Restored → green | pass |
| AC13 | reading: `lib.rs:1731`, `model_move.rs:78-90` | `at_launch` has one caller, `lib.rs:1731`, the line before `Session::new`. `switch` reads `setting`, `active_model` and `models::is_installed`, and loads nothing. The `UPDATE` and the write of `moved` share one `unchecked_transaction`. `git diff b559013..HEAD -- src-tauri/src/session.rs` is empty | pass |
| AC14 | `…no_event_in_any_state_touches_the_onnx_files_or_changes_a_model_in_use_except_the_switch` | 6 states × 4 pick shapes × GGUF on disk or not × 8 events. R11 (the switch deletes the ONNX folder) → red. R3, R5, R6, R8 and R20 → red. Restored → green | pass |
| AC15 | `…after_the_move_the_offer_frees_onnx_v3_and_onnx_runtime` | R12 (ONNX Runtime never counted) → red. Restored → green | pass |
| AC16 | `…the_offer_counts_onnx_v3_only_when_another_model_needs_onnx_runtime` | R13 (ONNX Runtime always counted) → red. Restored → green | pass |
| AC17 | `…there_is_no_offer_before_the_move_after_a_choice_or_without_the_onnx_files` | R14 (an offer in every known state) → red. R19 (an unknown value reads as `moved`) → red. Restored → green | pass |
| AC18 | `tests/model-move.spec.ts`: the three AC18 tests | M4 (no `moves` on the voice typing list) → 6 red. M3 (`moves` on by default, so onboarding shows the line) → the onboarding test red. Restored → green | pass |
| AC19 | `…keep_closes_the_line_for_good_and_every_onnx_file_stays`, UI "Keep closes the line and keeps the older row" | R15 (Keep writes `moved`) → red. Restored → green | pass |
| AC20 | `…delete_removes_onnx_v3_forgets_its_picks_and_closes_the_line`, UI "Delete on the line deletes the older model at once and closes the line" | R16 (`forget_model` doesn't close) → red. M6 (no reload of the offer after a delete) → UI red. Restored → green | pass |
| AC21 | `…a_failed_delete_leaves_the_move_moved_and_the_line_open`, UI "a Delete on the line that fails keeps the line and shows why" | R17 (forget before remove) → red. M2 (the error isn't moved to the line) → UI red. Restored → green | pass |
| AC22 | UI "after the move the older row reads Older version…", "once the line is closed the older row still reads Older version" | M1 (no "Older version") → 3 red. M5 (the row's button stays Remove) → red. M6 → red. Restored → green | pass |
| AC23 | `exhibits/settings-models-offer-light.png`, `exhibits/settings-models-offer-dark.png` | screenshots of the voice typing list with the line and the "Older version · 670 MB" row, from fakes | pass |
| AC24 | `…a_second_pair_moves_the_same_way_under_its_own_key` | R18 (one shared setting key) → red. R6, R7, R11, R15 → red. Restored → green | pass |
| AC25 | reading: `model_move.rs:20`, `git diff b559013..HEAD -- models/local.json` | `PAIRS` has one row, `parakeet-tdt-v3` → `parakeet-tdt-v3-gguf`. The catalog diff is empty. No Unified GGUF model or pair in the diff | pass |
| AC26 | reading: `git diff b559013..HEAD -- src-tauri/src/storage.rs` (empty), `models.rs` diff (only `list`), `model_move.rs:37-39` | no migration, table, column or `Model` field. No Keychain name or folder path changes. The key is `model_move_<from>`. The only other write is `active_model.model_id` from `parakeet-tdt-v3` to `parakeet-tdt-v3-gguf` (`model_move.rs:87`). `the_state_is_one_setting_row_per_pair` checks the key | pass |
| AC27 | `…a_missing_or_unknown_state_is_not_held_gives_no_offer_and_reads_without_error` | R19 (an unknown value reads as `moved`) → red. R14 → red. Restored → green | pass |
| AC28 | `…keep_closes_the_line_for_good_and_every_onnx_file_stays` | after the switch and Keep, the fingerprint (path, size, mtime, head and tail bytes) is unchanged and `is_installed` is true for both. R11 → red. Restored → green | pass |
| AC29 | reading: `git show v0.0.2-beta.28:src-tauri/src/models.rs`, lines 194-209 | a saved `parakeet-tdt-v3-gguf` isn't in that build's catalog, so `usable` of the saved pick is `None`. Meeting notes then falls back to voice typing's pick (`:203`), and voice typing to `m.default && m.installed` (`:205`), which is `parakeet-tdt-v3` (`default: true` in its `local.json`). No `?` on that path. `git grep model_move_ v0.0.2-beta.28 -- src-tauri` finds nothing | pass |
| AC30 | reading: `docs/wiki/product/stories/03-models.md`, lines 15-17, 40-41, 53-55 | *How it works today* has the background download, the switch, the line and the "Older version" row. *Requirements* says Myna never deletes the ONNX files by itself. *Decisions* has Q4, Q3 and Q1, each with a why and a why not. Every item links its source, and the links resolve | pass |
| AC31 | reading: `README.md:17` | "A user of the older Parakeet v3 (ONNX) is moved to the faster one by Myna … Settings then offers to delete the older files." | pass |

The mutations:

- R1: the background filter takes `None` only. R2: a failed write of `started` counts as written. R3: the check runs with no state. R4: a failed check still writes `ready`. R5: `hold = false`. R6: the `UPDATE` matches nothing. R7: the `UPDATE` rewrites every pick. R8: switch from any state but `moved`. R9: `ready` without the files stays `ready`. R10: `moved` and `closed` start again. R11: the switch deletes the ONNX folder. R12: ONNX Runtime is never counted. R13: ONNX Runtime is always counted. R14: an offer in every known state. R15: Keep writes `moved`. R16: a delete doesn't close the line. R17: forget before remove. R18: one shared setting key. R19: an unknown value reads as `moved`. R20: `start` never rolls back. R21: an unknown value is written over.
- M1: no "Older version" label. M2: a failed delete's error stays off the line. M3: `moves` on by default. M4: no `moves` on the voice typing list. M5: the row's button stays Remove. M6: no reload of the offer after a delete.

Exhibits, all from `fakeTauri`, in light and dark:

- `exhibits/settings-models-offer-{light,dark}.png`: voice typing list, the line open, the "Older version" row.
- `exhibits/settings-models-kept-{light,dark}.png`: after Keep, no line, the row still "Older version".
- `exhibits/settings-models-delete-error-{light,dark}.png`: a Delete on the line that failed, the error under the line.
- `exhibits/settings-models-row-delete-confirm-{light,dark}.png`: Delete on the older row asks Keep or Delete.
- `exhibits/settings-mmodels-offer-{light,dark}.png`: the meeting notes list with the line.
