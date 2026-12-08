## Round 1

Gate pass, tests 1157 -> 1188 (Rust 627 -> 650, UI 434 -> 442, unit 66, extension 30). One rule the spec left open is decided here and needs the trial's eye: the background step doesn't start the move when starting it would change a model in use at once (*Oath*, 2).

### What changed

- `src-tauri/src/model_move.rs` (new): the pairs, the state reader and writer, `held`, the launch step `at_launch`, the background step `in_background` (with `start`), the check hook `downloaded`, `offers`, `close`, and 23 tests (AC1 to AC7, AC9 to AC12, AC14 to AC17, AC19 to AC21, AC24, AC26 to AC28, and one for *Must never happen* 2).
- `src-tauri/src/models.rs`: `list` reads `model_move::held` once; while the v3 pair is held, the installed ONNX v3 comes before the installed catalog default.
- `src-tauri/src/download.rs`: the "another model needs ONNX Runtime" rule leaves `remove` as `pub fn runtime_needed`, which `offers` uses too.
- `src-tauri/src/lib.rs`: setup runs `at_launch` before `Session::new` and starts the background thread (`MOVE_DELAY`, then `in_background` with `model_download` as the download); the `model_download` thread calls `downloaded` after the "done" event; `model_delete`'s remove and forget moved into `delete_model`, so a test can run them; `forget_model` closes the offer; new commands `model_moves` and `model_move_keep`.
- `src/lib/ModelList.svelte`, `src/lib/models.ts`, `src/routes/settings/+page.svelte`: a `moves` prop, set only by Settings' two speech-to-text lists; the line with Delete and Keep; the "Older version" row with Delete. The scoped `.btn.danger { color: var(--danger-text) }` is gone: it put red text on the global red fill, unreadable in light mode, for the line and for the row's existing confirm Delete.
- `tests/model-move.spec.ts` (new): AC18, AC19, AC20 and AC21 (the UI parts), AC22, onboarding, and a failing `model_moves`.
- `docs/factory/491-move-parakeet-users-to-gguf/exhibits/settings-move-offer-{light,dark}.png`: AC23.
- `docs/wiki/product/stories/03-models.md`, `README.md`: AC30, AC31.
- `questions.md`: *Taken for the build* on Q2, Q3, Q5 to Q9.

### Defaults taken

- Q2: Who counts as a user on ONNX Parakeet v3?: (a) anyone whose dictation or meeting model in use is ONNX v3, saved pick or fallback.
- Q3: Does the move run once, or on every launch?: (a) once.
- Q5: When does the background download start?: (a) at launch, in the background, after 30 s.
- Q6: How long does Myna keep trying after a failed download?: (a) once per launch, with no limit.
- Q7: Which size does the Delete line name?: (a) what Delete frees.
- Q8: Does Delete on the "Older version" row ask first?: (a) the same Keep or Delete step.
- Q9: Which lists show the line?: (a) both lists.

### Oath

1. **Architecture.** State lives in one `setting` row per pair, `model_move_parakeet-tdt-v3`, beside `active_model` and the models folder. Entry points: (a) app setup in `lib.rs` calls `model_move::at_launch` on the main thread before `Session::new`: `ready` with the GGUF files on disk becomes `moved` with `UPDATE active_model` in one transaction, and `ready` without them goes back to `started`. (b) A thread spawned in setup sleeps 30 s, then `in_background` reads `models::list` under the database lock, writes `started` for a pair whose ONNX id is the model in use for `stt` or `meeting_stt`, lets the lock go and calls `model_download`. (c) The `model_download` thread, after a download returns `Ok(true)` and sends "done", calls `downloaded`, which reads the state, lets the lock go, runs `runtime::check`, and writes `ready`. (d) Settings calls `model_moves` (offers) on mount and after a Delete or Keep, `model_move_keep` (writes `closed` from `moved`), and `model_delete`, whose `forget_model` now calls `model_move::close`. `models::list` reads `held` and keeps a task with no pick on ONNX v3 while the state is `started` or `ready`.
2. **Why this approach.** The design's pieces as written, plain functions with closures for the download and the check, so the tests need no network and no model. One addition the spec didn't foresee, found by the AC14 fault matrix: with GGUF v3 already on disk (the user downloaded it), voice typing with no pick on it, and meeting notes' saved pick on ONNX v3, writing `started` turned the hold on and moved voice typing back to ONNX v3 in the middle of a launch (*Must never happen* 2). `start` now writes `started` in a transaction, compares the models in use before and after, and rolls back when they differ, so that user is not moved. Other choices were: let the hold apply only to tasks whose fallback was ONNX v3 (needs a second stored fact), or save explicit picks for the no-pick tasks (a stored change the spec forbids, AC9). `delete_model` exists so a test runs the real remove-then-forget path; the alternative was testing `remove` and `forget` side by side, which doesn't test `model_delete`.
3. **Assumptions.** `#[tauri::command] fn model_download` can be called as a plain function from the background thread with `handle.state::<Data>()`; it compiles and the app builds, but it was not run in the app. `apple::status()` is safe off the main thread (the existing commands call it from async commands). `unchecked_transaction` is fine because no other transaction is open on that connection while the database lock is held. If `runtime::check` on the GGUF model takes much memory while a dictation model is loaded, the Mac briefly holds two models: accepted by the spec (*Risk*, Background work).
4. **Races and failure.** The background step holds the database lock while it reads and writes, and lets it go before `model_download`, which takes it again. The hook holds no lock while the model loads; between its read of `started` and its write of `ready` no other piece writes that row from `started`. A quit during the download leaves `started` with no GGUF files, and the next launch asks again (AC3). A quit between the check and the write of `ready` leaves `started` with the files on disk: the next launch's download returns `Ok(true)` with no fetch and the check runs again (AC4). The launch step's two writes are one transaction. A failed write of `started` asks for no download (AC2). An older Myna (beta.28) reads a saved pick of `parakeet-tdt-v3-gguf` as unknown and falls back to its own default, `parakeet-tdt-v3`, when on disk: `models::list`, lines 194 to 208 of `src-tauri/src/models.rs` at `v0.0.2-beta.28`; it never reads `model_move_` keys (no match in that file).
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml --lib model_move`: 23 passed (4 failed before the hold in `list` and the close in `forget_model` were added, and the fault matrix failed once more until `start` was added). `pnpm exec playwright test tests/model-move.spec.ts`: 8 passed; with `ModelList.svelte` from before the change, 6 of them fail. The full gate below.
6. **Blast radius.** `models::list` is read by every model load (`session.rs`) and by Settings; it changes only while the v3 pair's state is `started` or `ready`. `download::remove` keeps its behaviour and tests. `model_delete` and `forget_model` gained the close, which writes only when the deleted id is a pair's ONNX id and the state is `moved`. The `model_download` thread runs the check only for a pair's GGUF id while `started`. `ModelList.svelte` is shared by onboarding and the diarization list; neither sets `moves`, so they make no new call. The removed `.btn.danger` color rule changes how the row's existing confirm Delete looks: white on red, as the global style has it.
7. **Not tested.** The 30 s thread and `model_download` called from it, in the running app (no app run in this round). `runtime::check` on the real GGUF file (the tests use a fake check). The real download (fake fetch through `download::install`). The screenshots are of the dev server with a fake backend.

### Gate

- app builds: pass (184 s)
- Rust tests: pass (114 s)
- clippy: pass (36 s), 10 lib and 13 lib-test warnings, the same counts as `main`
- frontend types: pass (7 s)
- unit tests: pass (31 s)
- extension tests: pass (0 s)
- UI tests: pass (105 s)

Tests before -> after: Rust 627 -> 650 (12 ignored), UI 434 -> 442, unit 66 -> 66, extension 30 -> 30.

<details><summary>Output tails</summary>

```
app builds:
warning: method `is_clean` is never used (src/voice.rs:72, on main too)
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 57s
       Built application at: src-tauri/target/debug/myna

Rust tests:
test model_move::tests::no_event_in_any_state_touches_the_onnx_files_or_changes_a_model_in_use_except_the_switch ... ok
test result: ok. 650 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 34.03s
test result: ok. 0 passed; 0 failed; 0 ignored (main.rs, doc-tests)

clippy:
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.53s

frontend types:
COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS

unit tests:
ℹ tests 66
ℹ pass 66
ℹ fail 0

extension tests:
ℹ tests 30
ℹ pass 30
ℹ fail 0

UI tests:
  ✓  442 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (450ms)
  442 passed (1.7m)
```

</details>

### Left running

None.
