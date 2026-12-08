---
id: 491
title: "03.13 Move Parakeet users from ONNX to the GGUF files"
issue: https://github.com/dhruvsaxena1998/myna/issues/491
created: 2026-12-08
---

## Summary

- A user whose [model in use](context.md#glossary) is ONNX Parakeet v3 gets the GGUF Parakeet v3 downloaded in the background, keeps ONNX until that download is [checked](context.md#glossary), and is on GGUF from the next launch. Settings then offers, once, to delete the older files.
- [The move](context.md#glossary) is built for a [pair](context.md#glossary) of models and ships one pair, Parakeet v3.
- Out: a GGUF Parakeet Unified (English) and its pair (#503), load at launch (#482), idle Metal wake-ups (#502).
- Risk tier: high (*Stored data*, *Concurrency*).
- 31 criteria: 23 by test, 7 by reading, 1 by screenshot. Seven questions are open, none blocking: Q2, Q3 and Q5 to Q9. The spec is written to their recommendations.

## Problem

Job #490 made the GGUF Parakeet v3 the [catalog default](context.md#glossary), about 1.8 times as fast as ONNX Parakeet v3 with a third of the memory (#486). A user who had ONNX Parakeet v3 before that update stays on it. The rule of #490 keeps them there until they find the new row in Settings and press Download themselves. Most of them never opened that page: ONNX Parakeet v3 was the default.

The ONNX files (670 MB, and 39 MB of ONNX Runtime) stay on disk after a user has the GGUF model, and nothing tells the user that they can go.

An update installs only on Restart (`update.rs`, `update_restart`), so the build that knows the GGUF model always starts with a fresh launch. The GGUF download can start only in that build.

## What changes

How the builder does it: [design.md](design.md).

- **The download.** About 30 s after a launch, when ONNX Parakeet v3 is the model in use for voice typing or for meeting notes, Myna starts the download of the GGUF Parakeet v3 (739 MB) in the background ([Q2](questions.md), [Q5](questions.md)). It is the same download as the Download button of that row: the row shows its progress and its Cancel when Settings is open. Myna shows no prompt, no pill and no notification for it.
- **While it downloads.** Voice typing and meeting notes keep running on ONNX Parakeet v3, for the whole launch, also after the download ends ([Q4](questions.md)). This holds for a user with a [saved pick](context.md#glossary) and for a user with none.
- **The check.** When the download ends, Myna loads the GGUF model once and lets it go. The download checks the SHA-256 of the file, as every download does.
- **The switch.** At the start of the first launch after a checked download, before any model loads, Myna switches the user: each saved pick of ONNX Parakeet v3 becomes the GGUF Parakeet v3, and a user with no saved pick gets the GGUF Parakeet v3 as the catalog default. A task with another saved pick keeps it.
- **A failed try.** A download that fails, is cancelled or is cut by a quit, and a check that fails, leave the user on ONNX Parakeet v3 and show nothing outside the row. Myna tries again at each later launch while ONNX Parakeet v3 is the model in use, with no limit ([Q6](questions.md)).
- **Once.** The switch happens once for a pair. A user who picks ONNX Parakeet v3 again afterwards keeps it ([Q3](questions.md)).
- **The older row.** After the switch, the row of ONNX Parakeet v3 reads "Older version · 670 MB" and its button reads Delete. The row stays in the list while its files are on disk, and it can still be picked.
- **The line.** After the switch, the two speech-to-text lists of Settings show one line at the top: "Parakeet v3 now runs on the faster engine. Delete the older version to free 710 MB? [Delete] [Keep]" ([Q7](questions.md), [Q9](questions.md)). The size is what Delete frees. The line stays until the user presses one of the two buttons.
- **Delete and Keep.** Delete removes the ONNX Parakeet v3 files, and ONNX Runtime too when no other model on disk or downloading needs it. Keep closes the line and leaves the files and the "Older version" row. Myna never deletes these files by itself.
- **Everyone else.** A user without ONNX Parakeet v3 on disk, or whose model in use for both tasks is another model, sees no change. A user on ONNX Parakeet Unified (English) sees no change until #503 ([Q1](questions.md)).

## Must never happen

1. **Myna deletes a file of the ONNX model or of ONNX Runtime that the user did not ask it to delete** (data loss). A [legacy entry](context.md#glossary) can't be downloaded again, and an [older Myna](context.md#glossary) on the same folder needs these files. Only Delete on the line or on the row removes them, and it removes ONNX Runtime only when no other model needs it. Criteria: [AC14](#the-switch), [AC19, AC20, AC22](#the-speech-to-text-lists), [AC28](#compatibility). Source: the issue, `AGENTS.md` *Compatibility*.
2. **The model in use changes during a launch because of the move, or changes to a GGUF model that is not downloaded and checked** (correctness). The model in use changes only in the [launch step](context.md#glossary), and only from a [state](context.md#glossary) of `ready` with the GGUF files [on disk](context.md#glossary). Criteria: [AC6 to AC8](#the-download-and-the-check), [AC9 to AC11, AC13, AC14](#the-switch). Decision: [Q4](questions.md).
3. **An older Myna stops working on the models folder or the database after this build ran** (data loss). This build adds one setting key for each pair, changes no folder and no file an older build reads, and saves only a model id that #490 already saves. Criteria: [AC14](#the-switch), [AC26 to AC29](#compatibility). Rules: `AGENTS.md`, *Compatibility*.
4. **The move replaces a pick the user made after the switch** (correctness). Criteria: [AC12](#the-switch). Decision: [Q3](questions.md).

No item is of class security. The download is the existing one, which checks the pinned revision and the SHA-256 of the catalog.

**The failure model**, from the issue and [Q4](questions.md), [Q6](questions.md). The move survives each of these and tries again at a later launch: a download that fails, a download the user cancels, a quit during the download, a check that fails. In each, the user stays on ONNX Parakeet v3 and no file of it changes. These may fail loudly and do nothing: a database write that fails (the error goes to the log, the state does not advance, so nothing switches), and a GGUF file that breaks after its check (the model fails to load with today's error, and the user picks another model). AC14 is the fault matrix over these states.

## Acceptance criteria

In the tables, "ONNX v3" is the catalog entry `parakeet-tdt-v3`, "GGUF v3" is `parakeet-tdt-v3-gguf`, and "the state" is the [state](context.md#glossary) of the Parakeet v3 pair. "Both tasks" are voice typing (`stt`) and meeting notes (`meeting_stt`). The tests use a fake download and a fake check, and no network.

### The download and the check

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given ONNX v3 and ONNX Runtime on disk, no state, GGUF v3 not on disk, and ONNX v3 as the model in use in each of these three ways: a saved pick for voice typing, a saved pick for meeting notes only (voice typing has a saved pick of a Whisper model), and no saved pick. When the [background step](context.md#glossary) runs, then the state is `started` and the step asks for the download of GGUF v3, one time. |
| AC2 | [test] | The background step writes no state and asks for no download in each of these: ONNX v3 is not on disk; ONNX v3 is on disk and both tasks use other models; the state is `moved`; the state is `closed`; the state is a value this build does not know. Given ONNX v3 in use and no state, when the write of `started` fails, the step asks for no download. |
| AC3 | [test] | Given the state `started`, when the download fails, is cancelled, or was cut by a quit (the launch finds no GGUF v3 on disk), then the state is still `started`, the model in use for both tasks is still ONNX v3, and the background step of the next launch asks for the download again. This holds after 5 failed launches in a row. |
| AC4 | [test] | Given the state `started` and a download of GGUF v3 that ends installed, then the check runs one time. When it passes, the state is `ready`. When it fails, the state is still `started`, the GGUF v3 files stay on disk, and the background step of the next launch runs the check again without a new download. |
| AC5 | [test] | The check runs also when the user pressed Download on the GGUF v3 row while the state is `started`. A download of any other model, and a download of GGUF v3 with no state, run no check and write no state. |
| AC6 | [test] | Given no saved pick, ONNX v3 on disk and the state `started` or `ready`, when the GGUF v3 files are on disk, then the model in use for both tasks is ONNX v3. Given the same files and no state, the model in use is GGUF v3, as #490 has it. |
| AC7 | [test] | Given the state `ready` and a saved pick of ONNX v3, the model in use for that task is ONNX v3 until the launch step runs. Nothing but the launch step changes a saved pick for the move. |
| AC8 | [reading] | The background step runs off the main thread, about 30 s after launch, and starts the download through the same function as the Download button (`model_download`), so the download is in the map of running downloads and sends the same `model-state` events. The diff adds no pill state, no notification and no window for the move. The code that runs the check holds no database lock while the model loads. |

### The switch

| AC | Check | Criterion |
|---|---|---|
| AC9 | [test] | Given the state `ready` and GGUF v3 on disk, when the launch step runs, then the state is `moved` and the model in use is GGUF v3 in each of these: a saved pick of ONNX v3 for voice typing only; saved picks of ONNX v3 for both tasks; no saved pick. Each saved pick of ONNX v3 is now a saved pick of GGUF v3, and a user with no saved pick still has none. |
| AC10 | [test] | Given the state `ready`, a saved pick of ONNX v3 for voice typing and a saved pick of a Whisper model for meeting notes, when the launch step runs, then meeting notes still has its Whisper pick. |
| AC11 | [test] | The launch step changes no saved pick in each of these: the state is `started` and GGUF v3 is on disk; the state is `ready` and GGUF v3 is not on disk (the state goes back to `started`); there is no state; the state is a value this build does not know. |
| AC12 | [test] | Given the state `moved` or `closed`, when the user picks ONNX v3 again and Myna launches again, then the launch step and the background step leave the pick as it is, ask for no download and leave the state as it is. |
| AC13 | [reading] | The launch step is called from one place: the app's setup in `lib.rs`, before `Session::new`. It reads the database and the models folder only, and loads no model. The diff does not change `session.rs`. The change of the saved picks and of the state to `moved` is one database transaction. |
| AC14 | [test] | Fault matrix. For every state (none, `started`, `ready`, `moved`, `closed`, an unknown value), every shape of saved picks (ONNX v3 for voice typing, for meeting notes, for both, none), GGUF v3 on disk or not, and every event (the launch step; the background step with a download that installs, fails or is cancelled; the check passing or failing; Keep): (a) every file of ONNX v3 and of ONNX Runtime is still there with the same bytes, and `models::is_installed` is true for both; (b) the model in use of each task is the same before and after, except in the launch step from the state `ready` with GGUF v3 on disk, where ONNX v3 becomes GGUF v3. |

### The speech-to-text lists

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | Given the state `moved` and ONNX v3 on disk, the [offer](context.md#glossary) for the pair is there, and its size is the size of ONNX v3 plus the size of the ONNX Runtime file on disk (709,825,110 bytes) when no other model needs ONNX Runtime. |
| AC16 | [test] | The offer's size is the size of ONNX v3 only (670,479,942 bytes) in each of these: Sortformer is on disk; a custom ONNX model is on disk; a model that needs ONNX Runtime is downloading. |
| AC17 | [test] | There is no offer in each of these: no state; the state is `started`, `ready` or `closed`; the state is `moved` and ONNX v3 is not on disk. |
| AC18 | [test] | UI test. Given an offer of 709,825,110 bytes, the voice typing list and the meeting notes list each show, above the list, the text "Parakeet v3 now runs on the faster engine. Delete the older version to free 710 MB?" with the buttons Delete and Keep. With no offer, neither list shows it. The speech-to-text list of onboarding never shows it, and its rows read as today. |
| AC19 | [test] | Given the offer, when the user presses Keep, then the state is `closed`, the line is gone and stays gone after a new launch, and every file of ONNX v3 and ONNX Runtime is still on disk. |
| AC20 | [test] | Given the offer, when the user presses Delete, then the folder of ONNX v3 is gone, each saved pick of ONNX v3 is gone, and the state is `closed`. ONNX Runtime is gone when no other model needs it, and it stays when Sortformer is on disk. |
| AC21 | [test] | Given the offer and a Delete that fails (the folder can't be removed), then the line stays and shows the error, and the state is still `moved`. |
| AC22 | [test] | UI test. Given the state `moved` or `closed` and ONNX v3 on disk, the ONNX v3 row in both lists reads "Older version · 670 MB" where it read the maker and the size, its button reads Delete where it read Remove, and its radio can be picked. Delete on the row asks Keep or Delete first, as Remove does today ([Q8](questions.md)), and a Delete there also closes the line. With no state, or the state `started` or `ready`, the row reads as it does today. |
| AC23 | [screenshot] | The voice typing list with the line and the "Older version" row, light and dark. |

### The pair

| AC | Check | Criterion |
|---|---|---|
| AC24 | [test] | The move takes its pairs from one table. A test gives the launch step, the background step, the check and the offer a second pair made of two other catalog ids. They act on that pair as on the Parakeet v3 pair, and its state has its own setting key: the state of the Parakeet v3 pair does not change. |
| AC25 | [reading] | The table has one row: ONNX v3 to GGUF v3. `models/local.json` is unchanged, and the diff adds no GGUF Parakeet Unified (English) model and no pair for it. |

### Compatibility

| AC | Check | Criterion |
|---|---|---|
| AC26 | [reading] | The diff adds no migration, no table and no column, no field on `Model`, and changes no Keychain name and no path in the models folder. `migrations_only_add` is unchanged. The only new stored data is one row of the `setting` table for each pair, with the key `model_move_<ONNX id>`. The only other stored change is the value of `active_model.model_id`, from one catalog id to another that #490 already saves. |
| AC27 | [test] | A missing row and a value this build does not know both read as not held and give no offer, and reading them returns no error. With either, the model in use for both tasks is what #490 gives. No step of the move writes over a value it does not know (AC2, AC11). |
| AC28 | [test] | After the switch and Keep, every file of the catalog entry ONNX v3 and the ONNX Runtime file is in its folder with the same bytes, and `models::is_installed` is true for both. This is the view an older build has of the folder. |
| AC29 | [reading] | In the release `v0.0.2-beta.28`, `models::list` of `src-tauri/src/models.rs` with a saved pick of `parakeet-tdt-v3-gguf`, an id it does not know, uses its own catalog default, `parakeet-tdt-v3`, when that is on disk, and returns no error. That build reads no setting key that starts with `model_move_`. The reading names the lines. |

### Docs

The pages are the ones [context.md](context.md#wiki-pages) names.

| AC | Check | Criterion |
|---|---|---|
| AC30 | [reading] | `docs/wiki/product/stories/03-models.md` says, in the page format and each item with its source link: under *How it works today*, the background download, the switch on the next launch, the "Older version" row and the line; under *Requirements*, that Myna never deletes the ONNX files by itself; under *Decisions*, the switch on the next launch ([Q4](questions.md)), the move that runs once ([Q3](questions.md)) and the move built for a pair ([Q1](questions.md)), each with its why and its why not. |
| AC31 | [reading] | `README.md` says that a user of the older Parakeet v3 is moved to the faster one by Myna, and can delete the older files in Settings. |

## Out of scope

- A GGUF Parakeet Unified (English), and the pair that moves its users: #503. It ships in the same release as this job ([Q1](questions.md)).
- Loading the model at launch and keeping it warm: #482. This job leaves when a model loads and unloads as it is.
- The idle wake-ups of a loaded model on Metal: #502.
- A switch during the launch that downloads. The owner chose the next launch ([Q4](questions.md)).
- A prompt, a pill state or a notification for the download, the switch or a failed try.
- A limit on the number of tries, and a resume of a download that was cut ([Q6](questions.md)).
- Removing the [ONNX Parakeet path](context.md#glossary) from the code. Custom models and kept ONNX files still use it.
- A second check of the GGUF file at the launch that switches. A file that broke after its check fails to load with today's error.

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Stored data (high) | A new key in the `setting` table for each pair, and a rewrite of `active_model.model_id` at the switch. |
| Concurrency (high) | A new thread at launch for the background step, and a new call inside the download thread of `model_download`, which loads a model for the check. |
| User data loss (high) | Not matched: Delete removes model files only, through the existing `download::remove`. The trial reads it against *Must never happen* 1 all the same. |
| IPC (medium) | Two new commands, for the offer and for Keep, and `model_delete` closes the offer. |
| Background work (medium) | A download and a model load that the user did not start. |
| Shared frontend state (medium) | `ModelList.svelte` is used by three lists, and the offer is read by two of them. |

The diff touches `.svelte` files, so the trial adds **ui** and **ux**.

The owner asked for a small blast radius. The design keeps the change out of `session.rs`, `storage.rs`, the catalog and the `Model` type, changes `download.rs` only to share one rule, and puts the rules of the move in one new file.
