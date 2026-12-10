---
id: 482
title: Speech-to-text on its own fast thread, with a warm-up after each load
issue: https://github.com/dhruvsaxena1998/myna/issues/482
created: 2026-12-09
---

## Summary

Myna loads the [dictation model](context.md#glossary) a few seconds after launch, keeps it loaded by default, runs a [warm-up](context.md#glossary) after each load, and does this work on one [speech thread](context.md#glossary) at the Mac's top priority.
Out: streaming while the key is held, the idle CPU wake-ups (#502), any change to the choices of the "unload after" setting.
Risk tier: high (concurrency in the dictation and meeting session lifecycle).
32 criteria: 24 by test, 7 by reading, 1 by screenshot.

## Problem

Today the first key press after launch starts the model load, on a new thread at the default priority (`src-tauri/src/session.rs`, `start`). The user who lets go quickly waits for the load. On the first launch of a new build the load also compiles the Metal shaders: about 5 s on an M4, 12.6 s on a busy Mac (#486).

The model is freed after 5 idle minutes by default, so the wait comes back all day. Even while the model stays loaded, ggml keeps its Metal weights resident for only about 3 minutes after a run. After that macOS may compress or swap them, and the next dictation is slow.

Hex has none of these waits: it loads at launch, warms the model on silence, keeps it loaded, and runs speech-to-text on one thread at the user-interactive priority ([research](../../wiki/research/hex/01-engine-speed.md)).

## What changes

How it is built: [design.md](design.md).

- **Load at launch.** A few seconds after launch, when onboarding is done and the dictation model is on disk, Myna loads it, unless "Unload model when idle" is set to right after each use (Q13). No key press is needed and the windows stay responsive.
- **Load on pick and on download.** When a model is picked as the dictation model, or a download ends and that model is the dictation model, Myna loads it at once.
- **Warm-up.** Right after each load into the dictation slot, Myna transcribes 1.5 s of silence through the model and drops the text. On a key press more than 60 s after the model's [last run](context.md#glossary), Myna runs the warm-up again while the user talks.
- **Release waits.** A dictation started during a load or a warm-up records as usual. On release the pill says "Writing…" until the load or warm-up ends, then the words go in.
- **One fast thread.** Every load, warm-up and speech-to-text run in the [dictation slot](context.md#glossary) happens on the speech thread, at the user-interactive priority.
- **Never is the default.** With no saved "unload after" value, the dictation model stays loaded. A user who saved a time keeps it. The Settings text says what Never costs.
- **The meeting slot.** A meeting on a different local model loads it in the [meeting slot](context.md#glossary) and frees it when that meeting's transcript is done. The "unload after" setting no longer touches the meeting slot.
- **A failed launch load is quiet.** It is logged, no pill shows, and the next dictation loads the model as it does today and shows its own error.
- **Numbers.** The PR body gives the speech-to-text time of the first dictation after a load, with and without the warm-up, on the real GGUF Parakeet v3 file ([Q2](questions.md)).

## Must never happen

1. **A dictation's words are lost or held back because a load or a warm-up failed or was still running.** Class: data loss. The failure model is the issue's: Myna must survive a failed launch load, a failed warm-up (after a launch load, after a press-time load, on a re-warm), a dictation that starts during the launch load, and a release during a warm-up. In each, the dictation pastes its text, or shows the same error pill a failed load or run shows today. A panic on the speech thread is outside the model: it may fail loudly (every later dictation shows an error pill) but must not leave the pill on "Writing…" forever. Criteria: AC9, AC10, AC17, AC18, AC19, AC32. Questions: [Q1](questions.md), [Q5](questions.md).
2. **A warm-up's text reaches the user.** It is never pasted, never saved as a trace, and never shown in the pill. Criteria: AC13, AC19.
3. **A model is freed during a dictation, a meeting chunk or a warm-up that uses it.** Criterion: AC24.
4. **A saved "unload after" value is changed or rewritten by this build.** Class: stored data ([`AGENTS.md`, *Compatibility*](../../../AGENTS.md#compatibility-a-users-data-outlives-the-build)). The key stays `stt_unload_secs` and the default change writes nothing. Criterion: AC26.
5. **The launch load runs on the main thread.** The UI must stay responsive during a 12 s shader compile. Criterion: AC5.

## Acceptance criteria

All tests use the fake Mac and [fake transcriber](context.md#glossary) of `session.rs` (`FakeMac`, `FakeModel`) unless a row says otherwise. "A test second" is the session's `second`, which each test sets: one millisecond or less where the test waits, longer where it must not run out. A log line can't be seen by a test, so the log lines are one criterion checked by reading (AC30).

### The speech thread

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given a launch load, two dictations and a meeting chunk on the dictation model, every call to `World::transcriber` and every call to `Transcriber::transcribe` for the dictation slot (the warm-ups included) runs on one thread: the fake records one thread id, and it is not the test's thread. |
| AC2 | [test] | On macOS, code run on the speech thread reads `QOS_CLASS_USER_INTERACTIVE` from `qos_class_self()`. |
| AC3 | [reading] | `Session::start`, `Session::stop` and the launch code in `lib.rs` start no thread that calls `Session::load`, `World::transcriber` or `Transcriber::transcribe`. Each sends that work to the speech thread. |
| AC4 | [test] | Two dictations one after the other on a loaded model each paste their words, in order, and the second one's speech-to-text starts only after the first one's ended. |

### Load at launch, on pick and on download

| AC | Check | Criterion |
|---|---|---|
| AC5 | [reading] | The launch load is started from `setup` in `lib.rs` after a delay of 3 s ([Q4](questions.md)), off the main thread, and its model work runs on the speech thread. |
| AC6 | [test] | Given onboarding done and the dictation model on disk, the launch load loads the model with no key press, shows no pill, and sends the model's "loaded" event. With the unload time saved as 0, the launch load, a pick and a download load nothing (Q13). |
| AC7 | [test] | Given the default "unload after" value (nothing saved), a model loaded at launch is still loaded, and not freed, after 3600 test seconds with no dictation. |
| AC8 | [test] | Given onboarding not done, or the dictation model not on disk, the launch load (`Session::launch_load`) loads nothing, shows no pill and sends no model event. |
| AC9 | [test] | Given a launch load that fails, no pill shows and the model's "failed" event is sent. The next dictation loads the model again: it pastes its words when that load works, and shows "Couldn’t add your words" with the load's reason when it fails. |
| AC10 | [test] | Given a dictation started while the launch load is still running, the pill shows Listening, then Writing on release, then the words are pasted once. The model was loaded once. |
| AC11 | [test] | Given model B picked as the dictation model while model A is loaded, with no key press: A is freed, B is loaded and warmed. The same happens when a download ends and the downloaded model is the dictation model. A download of a model that is not the dictation model loads nothing. |

### The warm-up

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | Each load into the dictation slot is followed by exactly one `transcribe` call with 24,000 samples of zeros (1.5 s at 16 kHz), before any other run. Two dictations after one load give one warm-up, not two. |
| AC13 | [test] | A warm-up pastes nothing, saves no trace, and shows no pill, whatever text the model returns for the silence. |
| AC14 | [reading] | The warm-up code names no model and no engine: it calls `transcribe` on the `Box<dyn Transcriber>` that `Session::load` got from `World::transcriber` and `runtime::with_cut`. |
| AC15 | [test] | Given a loaded model whose last run was more than 60 test seconds ago, a key press runs one warm-up before that dictation's speech-to-text. Given a last run 60 test seconds ago or less, a key press runs none. |
| AC16 | [test] | A dictation's run, a meeting chunk in the dictation slot and a warm-up each count as the last run: a key press within 60 test seconds of any of the three runs no warm-up. |
| AC17 | [test] | Given a release while a load or a warm-up started by the key press is still running, the pill shows Writing, the dictation's speech-to-text runs after the warm-up ends, and the words are pasted once. |
| AC18 | [test] | Given a warm-up that fails (the fake fails the silence run only) after a launch load, after a press-time load, and on a re-warm: no pill shows for it, and the dictation that follows pastes its words. |
| AC19 | [test] | Fault matrix for *Must never happen* 1 and 2. Rows: launch load fails; launch warm-up fails; press-time load fails; press-time warm-up fails; re-warm fails; dictation starts during the launch load; release during a warm-up; speech-to-text of the dictation fails. For every row one dictation ends in exactly one of: its words pasted once, or an Error pill with the reason. In no row does the pill stay on Writing, is a warm-up's text pasted, or is a trace saved for a warm-up. |

### Meeting notes

| AC | Check | Criterion |
|---|---|---|
| AC20 | [test] | Given meeting notes on the dictation model, a meeting chunk and a dictation use one loaded copy in the dictation slot, as today. The meeting slot stays empty. |
| AC21 | [test] | Given meeting notes on a different local model, a meeting chunk loads that model in the meeting slot and the dictation model stays loaded in the dictation slot. |
| AC22 | [test] | When that meeting's transcript is done, with a result or with an error, the meeting slot's model is freed and the dictation model is not. This holds with "unload after" set to Never and with it set to a time that has not run out. |
| AC23 | [test] | Given a model in the meeting slot and "unload after" set to a time, the time running out frees the dictation model only. The unload timer never frees the meeting slot. |

### The "unload after" setting

| AC | Check | Criterion |
|---|---|---|
| AC24 | [test] | Given a saved time (60, 300, 900 or 3600), the dictation model, loaded at launch or by a key press, is freed that long after its last use, never during a dictation, a meeting chunk or a warm-up. The next key press loads and warms it again. Given a saved 0, the model is freed right after each use, as today. |
| AC25 | [test] | With nothing saved under `stt_unload_secs`, `models::unload_after` returns `-1`. With a saved value that is not one of the choices (`7`, `never`), it returns `-1`. |
| AC26 | [test] | A saved `300` reads as `300`, and reading the setting writes no row to the `setting` table. `UNLOAD_CHOICES` is `[0, 60, 300, 900, 3600, -1]`, unchanged. |
| AC27 | [screenshot] | Settings › Understand, the "Unload model when idle" row on a fresh database: Never is selected, and the text under the label says what Never costs ([Q6](questions.md)). |

### Measurement and docs

| AC | Check | Criterion |
|---|---|---|
| AC28 | [reading] | `build.md` and the PR body give, from an `#[ignore]` test on the real GGUF Parakeet v3 file (`parakeet-tdt-v3-gguf`): the load time, and the speech-to-text time of the first run of the same clip after a fresh load, once with the warm-up first and once without, in ms, with the Mac's chip named. When the warm-up does not make the first run faster, the builder stops and reports it, as [design.md](design.md#measurement) says. |
| AC29 | [reading] | `docs/wiki/product/stories/04-dictation.md`, `03-models.md` and `05-meeting-capture.md` say what this job changes, as [context.md](context.md#wiki-pages) lists, each with a link to this spec. The *Speech models* line of `README.md` says the model loads at launch and stays loaded unless a time is set. |
| AC30 | [reading] | A failed launch load and a failed warm-up are each logged with `eprintln!`, with the model's id and the reason. A launch load that finds onboarding not done, or no dictation model on disk, logs nothing. |
| AC31 | [reading] | In `lib.rs`, `model_select` for task `stt` and the download thread of `model_download` call `Session::preload` after they succeed. `meeting_session::Mac::idle` frees the meeting slot, then calls `schedule_unload`. |
| AC32 | [test] | Given the fake transcriber panics during a dictation's run, that dictation ends on the Error pill "Couldn’t add your words" with "Speech-to-text stopped. Restart Myna.", and so does the next dictation. Neither stays on Writing. |

## Out of scope

- Streaming speech-to-text while the key is held (Hex's largest gain; not in this issue).
- The idle CPU wake-ups of a loaded ggml model: #502.
- Pinning ggml to one CPU thread, and lowering the priority for meeting chunks, as Hex does.
- A dictation that preempts a meeting chunk in progress. It waits for the chunk, as today.
- New choices for "unload after", and any write that moves a user's saved value.
- The Experimental trace page: the warm-up adds no step to a trace.
- A panic on the speech thread: no restart of the thread. Later dictations fail with an error pill.
- A meeting model on the speech thread when it is not the dictation model ([Q3](questions.md)).

## Risk

Tier: **high**.

| Row of [`risk.md`](../../../.claude/skills/trial/risk.md) | Why it matches |
|---|---|
| Concurrency (high) | A new long-lived thread and its channel; `start`, `stop`, `schedule_unload` and `impl meeting::Stt for Session` move their model work onto it; the dictation and meeting session lifecycle. |
| Stored data (high) | The default read for the `stt_unload_secs` setting key changes. The key and its values do not. |
| Background work (medium) | Model loading at launch, on pick and after a download. |
| IPC (medium) | Only if `model_select` or `model_download` change shape. The design keeps both as they are. |

The diff touches `src/lib/UnloadAfter.svelte`, so the **ui** and **ux** prosecutors join the panel.
