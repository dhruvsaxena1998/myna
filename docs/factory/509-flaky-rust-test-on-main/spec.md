---
id: 509
title: "Flaky Rust test on main: them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source"
issue: https://github.com/dhruvsaxena1998/myna/issues/509
created: 2026-12-09
---
## Summary

The test that checks [them.wav](context.md#glossary) lines up with [mic.wav](context.md#glossary) stops failing on a busy machine. The fix is in the test only: a new [fake call](context.md#glossary) keeps the [ear](context.md#glossary) it's given, and the test places the call's sound against the [meeting origin](context.md#glossary). The slow-mic regression test from the diagnosis is switched on. No product code changes, and no tolerance is widened. Low risk, 8 criteria: 5 by test, 3 by reading.

## Problem

`meeting::tests::them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` fails some runs, and it failed the check of `main` after #508 merged ([#509](https://github.com/dhruvsaxena1998/myna/issues/509)). It blocks the gate for every job and every push to `main`.

**Confirmed cause** ([research/diagnosis.md](research/diagnosis.md)): the cause is in the test, not in Myna. The test's `Call` fake reads `Instant::now()` in `Them::open`. `Meetings::start` calls that only after the fake mic's first `on` has set the [meeting origin](context.md#glossary) and written 4 s of sound to mic.wav and mic.hq.wav. On a loaded machine that write takes 20 to 400 ms, so the call's sound lands late by the same amount, past the test's ±800 samples (50 ms). Myna's own placement is right: with the sound placed against the real origin, it landed at 2.5 s in 96 of 96 runs under load.

**Loop command:** `docs/factory/509-flaky-rust-test-on-main/research/loop.sh [rounds] [test]` runs one test in 16 copies at once. The deterministic loop is `loop.sh 1 meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write`: red 16 of 16 today (first sound near sample 43,500, where 40,000 ± 800 is expected).

**Minimised repro:** the ignored test `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` in `src-tauri/src/meeting.rs`. Its fake mic waits 200 ms after handing over its first 4 s of sound, as a slow machine does.

## What changes

- The original test passes every run, alone or with 16 copies at once.
- The slow-mic test runs in every `cargo test`, not ignored, and passes.
- Both tests still fail when the call's sound lands more than 50 ms from 2.5 s on the mic's clock.
- Nothing a user can see or hear changes: the app's code is the same.

How: [design.md](design.md).

## Must never happen

- **Product code changes.** The fix is in the test, by the user's answer ([Q1](questions.md)). Class: correctness. Criteria: [AC6](#the-fix-stays-in-the-test).
- **The tolerance widens.** A wider window would let a real misplacement through ([Q1](questions.md)). Class: correctness. Criteria: [AC7](#the-fix-stays-in-the-test).
- **The original test checks less than it did.** It still checks that both tracks have the same length, that the call is heard (not [deaf](context.md#glossary)), and that the first app on the call is the source. Class: correctness. Criteria: [AC4](#the-original-test).

None is of class security or data loss, so no fault matrix is needed.

## Acceptance criteria

### The regression test

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Before any change to the fakes, `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` run with `--include-ignored` fails with "starts at 2.5 s on the mic's clock, not <n>", where n is more than 40,800. The builder records the command and its output in `build.md`. |
| AC2 | [test] | After the fix, `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` has no `#[ignore]`, uses the fake call that keeps its ear, keeps its 200 ms slow mic, and passes in a plain `cargo test`. |

### The original test

| AC | Check | Criterion |
|---|---|---|
| AC3 | [test] | `them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` uses the fake call that keeps its ear. After `start`, it hands the ear half a second of sound that ends at the meeting origin plus 3 s, and asserts that the first non-zero sample of them.wav is fewer than 800 samples from 40,000 (2.5 s at 16 kHz). |
| AC4 | [test] | The same test still asserts that them.wav and mic.wav have the same length, that `m.deaf()` is false, and that the meeting's `source_app` is `Zoom` when the ear hears `Zoom` first and `Google Chrome` after it. |
| AC5 | [test] | `loop.sh 6 meeting::tests::<test>` (the full path: `loop.sh` runs it with `--exact`) passes 96 of 96 runs for each of the two tests, and `build.md` records both outputs. |

### The fix stays in the test

| AC | Check | Criterion |
|---|---|---|
| AC6 | [reading] | The diff against `main` changes no line of `src-tauri/src/meeting.rs` outside `mod tests`, and no other file under `src-tauri/src/` or `src/`. |
| AC7 | [reading] | Both tests assert the position with `(first - RATE as i64 * 5 / 2).abs() < RATE as i64 / 20`, as the original test does on `main`. |
| AC8 | [reading] | `docs/wiki/product/stories/05-meeting-capture.md` has an entry in the `### Decisions` under `## How it works today` (not the one under `## Plan (history)`) saying the them.wav placement tests place the call's sound against the meeting origin, with why, linking to Q3 of this pack's `questions.md`. |

## Out of scope

- Changing how Myna sets the meeting origin or places the call's audio. The diagnosis found it correct, and the user chose a test-only fix ([Q1](questions.md)).
- Widening the tolerance ([Q1](questions.md)).
- Other meeting tests that time against the real clock ([Q2](questions.md)). The diagnosis found none that check position this closely, so no follow-up issue is opened. The `Call` fake stays as it is for the tests that use it.
- Reading the fake call's clock earlier instead (option b of [Q3](questions.md)): still racy, 95 of 96.

## Risk

The diff changes only the tests module of `src-tauri/src/meeting.rs` and docs. No row of `.claude/skills/trial/risk.md` above Low matches: the new fake's `.lock()` is test code, and no audio, dictation or meeting session code changes. Tier: **low** (*tests only*).
