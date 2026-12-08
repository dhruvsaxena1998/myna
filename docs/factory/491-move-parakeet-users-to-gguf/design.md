# Design: move Parakeet users from ONNX to the GGUF files

How the builder carries out [spec.md](spec.md). The spec says what must hold. This file gives the outputs, the rules, the order and the commands.

## Outputs

| File | Change |
|---|---|
| `src-tauri/src/model_move.rs` (new) | The pairs, the state, the launch step, the background step, the check hook, the offer, Keep, and their tests. The only file that knows the move's rules. |
| `src-tauri/src/models.rs` | `list` asks `model_move` one question: is the Parakeet v3 pair held? When it is, the ONNX v3 fallback comes before the installed catalog default. Nothing else. |
| `src-tauri/src/download.rs` | The rule "does another model need ONNX Runtime" leaves `remove` as one `pub fn`, so the offer's size uses the same rule. `remove` keeps its behaviour and its tests. |
| `src-tauri/src/lib.rs` | Setup calls the launch step before `Session::new`, and starts the background step's thread. The thread of `model_download` calls the check hook after a download that installed. `model_delete` closes the offer. Two new commands: `model_moves` and `model_move_keep`. |
| `src/lib/ModelList.svelte` | The line above the list for the `stt` and `meeting_stt` tasks, and the "Older version" row. |
| `src/lib/models.ts` | The type of an offer. |
| `tests/` | One Playwright spec for AC18, AC19 (the UI part), AC21 (the UI part) and AC22. |
| `docs/wiki/product/stories/03-models.md`, `README.md` | AC30, AC31. |

Expect no change in `session.rs`, `storage.rs`, `runtime.rs`, `update.rs`, `models/local.json` and the `Model` struct.

## The state

One row of the `setting` table for each pair, key `model_move_<ONNX id>` (`model_move_parakeet-tdt-v3`), read and written with `storage::read_text` and `storage::write_text`.

| Value | Meaning | Written by |
|---|---|---|
| no row | The move never started for this pair. `list` behaves as in #490. | |
| `started` | ONNX was the model in use at a launch, and the GGUF download was asked for. The pair is held. | The background step. The launch step, from `ready` when the GGUF files are gone. |
| `ready` | The GGUF model is downloaded and checked. The pair is held. | The check hook. |
| `moved` | The switch is done. The offer shows while the ONNX files are on disk. | The launch step. |
| `closed` | The user pressed Delete or Keep. | `model_move_keep`, `model_delete`. |

- The value only goes forward, except `ready` to `started`.
- A value this build does not know is not held and gives no offer, as no row does (`AGENTS.md`, *Compatibility*: a reader falls back to its default). Unlike no row, no step writes over it: a newer Myna wrote it ([AC2](spec.md#the-download-and-the-check), [AC11](spec.md#the-switch), [AC27](spec.md#compatibility)). Keep the reader's three cases apart: no row, a known value, an unknown value. Never rename the key or a value once a release has it.
- **Held** means the state is `started` or `ready`. While the v3 pair is held, `list` puts `parakeet-tdt-v3` on disk before the installed catalog default for a task with no saved pick. This is what keeps a user with no saved pick on ONNX when the GGUF files land ([Q2](questions.md), [Q4](questions.md)). The hold applies to the v3 pair only, because only ONNX v3 has a fallback in `list` (#490, Q21).

## The pieces

Write each as a plain function in `model_move.rs` that takes the pair or the pairs, the connection, the models folder, and closures for what it can't do itself. A test then runs it with fakes, as the tests of `download.rs` do.

1. **Pairs.** `const PAIRS`: one row, `("parakeet-tdt-v3", "parakeet-tdt-v3-gguf", "Parakeet v3")`. The third value is the name in the line. #503 adds its row here.
2. **Launch step** (`at_launch`). For each pair: when the state is `ready` and the GGUF entry is on disk (`models::is_installed`), then in one transaction run `UPDATE active_model SET model_id = <GGUF> WHERE model_id = <ONNX>` and write `moved`. When the state is `ready` and the GGUF entry is not on disk, write `started`. It calls no `models::list` and no `apple::status`, so it is safe on the main thread. On a database error it logs with `eprintln!` and changes nothing.
3. **Background step** (`in_background`). Gets the tasks from `models::list` (the caller passes `apple::status()`). For each pair with no state or the state `started`: when the ONNX id is the `active` of `stt` or `meeting_stt`, write `started`, then call the `download` closure with the GGUF id. When the write fails, log it and ask for no download: GGUF files that land with no state would switch a user with no saved pick during the launch. Let the database lock go before the call: `model_download` takes it. In `lib.rs` the closure is `model_download`. With the GGUF files already on disk (a check that failed at an earlier launch), `download::install` returns `Ok(true)` with no fetch, so the check hook runs again with no new download ([AC4](spec.md#the-download-and-the-check)). An error from it (already downloading, not downloadable on this Mac) is logged and ends the step for this launch.
4. **Check hook** (`downloaded`). Called by the thread of `model_download` after `Ok(true)`, with the model id and a `check` closure (`runtime::check`). When the id is the GGUF id of a pair whose state is `started`: run the check, and write `ready` when it passes. A check that fails is logged and changes nothing. The hook's result does not change the event the download sends: the row says done either way ([Q6](questions.md): a failed try shows nothing).
5. **Offer** (`offers`). For each pair with the state `moved` or `closed` and the ONNX entry on disk: `{ from, to, name, open, frees }`. `open` is true for `moved`. `frees` is the ONNX entry's catalog size, plus the size of the ONNX Runtime file (`runtime().files`, not `runtime().size`, which is the archive's) when that file is on disk and the shared rule of `download.rs` says no other model needs it. `model_moves` returns this list.
6. **Close.** `model_move_keep(from)` writes `closed` when the state is `moved`. `model_delete` does the same after `download::remove` succeeded for the ONNX id of a pair. A failed remove returns its error before that, so the state stays `moved`.

## One source and the order of writes

The model in use has one source, `models::list`, over three inputs: the saved picks (`active_model`), the state (`setting`) and the files on disk. A change takes effect at the next call of `list`, and a switch only in the launch step. Each piece writes in this order, so a quit or a failed write between two writes leaves a state the next launch handles:

| Piece | Order | After a quit or a failed write between the two |
|---|---|---|
| Background step | `started`, then the download | `started` with no GGUF files: the next launch asks again. A failed write asks for no download. |
| Check hook | the GGUF files (by the download), then the check, then `ready` | `started` with the GGUF files on disk: the next launch checks again. |
| Launch step | the saved picks and `moved` in one transaction | Both or neither: still `ready`, the next launch tries again. |
| Delete (line or row) | `download::remove`, then `forget`, then `closed` | `moved` with the ONNX files gone: no offer, and a saved pick of ONNX v3 falls back to the default, as after a Remove today. |
| Keep | `closed` | `moved`: the line shows again. |

## Rules

- **Small blast radius.** The owner asked for it. A change outside the *Outputs* table needs a line in `build.md` that says why.
- **One source for the model in use.** It stays `models::list`. The move changes its inputs (a saved pick, the state) and never keeps a second copy of the answer.
- **No lock held across a load.** The check hook reads the state, lets the database lock go, runs the check, then takes the lock again to write. A test must not hold the database `Mutex` while it calls code that takes it (`AGENTS.md`, *Tests*).
- **The background thread** sleeps `MOVE_DELAY` (30 s, a constant in `model_move.rs`; [Q5](questions.md) says a short delay), then runs the background step once. It never loops. It starts only in the branch of setup where the database opened.
- **No new field on `Model`.** Custom models save `Model` whole as JSON. The "Older version" mark comes from `model_moves`, not from the model.
- **Delete goes through `model_delete`.** Do not write a second delete path. Its guard against a model that is downloading stays.
- **The line and the row.** Only the two speech-to-text lists of Settings show them. Onboarding uses `ModelList.svelte` for `stt` too, and its list stays as today ([AC18](spec.md#the-speech-to-text-lists)): give the component a prop that Settings sets. `ModelList.svelte` reads `model_moves` when it mounts there, and again after a Delete or a Keep. When `model_moves` fails, the list shows no line and no "Older version" mark, and reads as today. The line's Delete calls `model_delete` as `remove` does, so `active` and `onchange` update the same way. The line uses the list's existing classes and buttons (`btn sm danger` for Delete, `btn quiet sm` for Keep). Format the size with `fmtSize`. The row reads "Older version" in place of the maker. Its Delete opens the existing Keep or Delete step ([Q8](questions.md)).
- **Storage rules:** `AGENTS.md`, *Compatibility*. Do not edit `migrations_only_add`.
- **Tests use no network and no model file.** The download and the check are closures. Put files on disk the way the tests of `models.rs` and `download.rs` do.

## Order of steps

1. **Read first:** `models::list` and its tests in `models.rs`, `download::remove`, `model_download` and `model_delete` in `lib.rs`, the setup block of `lib.rs`, `ModelList.svelte`, and `tests/meeting-model.spec.ts` for how a UI test fakes the backend.
2. **The state and the hold.** `model_move.rs` with the pairs, the state reader and writer, and `held`. The one change in `list`. Tests: AC6, AC27.
3. **The launch step.** Tests: AC7, AC9 to AC12.
4. **The background step and the check hook.** Tests: AC1 to AC5.
5. **The fault matrix** (AC14), over the functions of steps 2 to 4 and Keep. Write it as nested loops over the states, the pick shapes, the disk and the events. Compare the bytes of every ONNX v3 and ONNX Runtime file, and the `active` of both tasks, before and after each event.
6. **The offer, Keep and Delete.** The shared rule in `download.rs`. Tests: AC15 to AC17, AC19 to AC21, AC24, AC28.
7. **Wire `lib.rs`:** setup, the hook in `model_download`, `model_delete`, the two commands in `generate_handler!`.
8. **The UI** and its Playwright spec. Then the screenshots of AC23.
9. **Docs** (AC30, AC31), then the gate.

## Gate

The rows of `.claude/factory/config.md`, *Gate*, all of them, each with its deadline. `pnpm test:ui` runs, because the diff touches `src/` and `tests/`. Run the Rust tests in the background with a deadline: a run that hits it has a hung test, most likely a lock held across a call that takes it.
