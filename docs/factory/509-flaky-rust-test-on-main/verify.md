---
proved: 8/8
failing: []
---
8/8 proved.

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `build.md` lines 25-28: the slow-mic test with `--include-ignored` before the fix, "starts at 2.5 s on the mic's clock, not 43364" | read the recorded command and output: 43,364 is above 40,800 | pass |
| AC2 | `meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` | read: no `#[ignore]`, uses `Kept`, keeps the 200 ms `Slow` mic; plain `cargo test --lib meeting::tests::them_wav` gave 2 passed, 0 ignored. Mutation: the placed sound moved to 3.1 s → red ("not 41600"), restored → green | pass |
| AC3 | `meeting::tests::them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` | read: uses `Kept`, hands the ear 0.5 s of sound ending at `origin + 3 s`, asserts first non-zero within `RATE / 20` of 40,000. Mutation: moved to 3.1 s → red ("not 41600"), restored → green | pass |
| AC4 | same test, unchanged assertions | read: `them.len() == mic.len()`, `!m.deaf()`, `source_app == Some("Zoom")` with Zoom then Google Chrome sent to the ear, all still in the test | pass |
| AC5 | `research/loop.sh 6 meeting::tests::<test>` for each test | ran both in this worktree: `96 1 passed` for each | pass |
| AC6 | `git diff 424972db..HEAD --name-only -- src src-tauri` | one file, `src-tauri/src/meeting.rs`; its hunks start at line 1834, inside `mod tests` (starts at 1778) | pass |
| AC7 | `src-tauri/src/meeting.rs` lines 1989 and 2018 | read: both assert `(first - RATE as i64 * 5 / 2).abs() < RATE as i64 / 20`; the 100 ms shift mutation went red in both | pass |
| AC8 | `docs/wiki/product/stories/05-meeting-capture.md` line 84 | read: the entry is in the `### Decisions` at line 54, under `## How it works today` (the other is at line 100, under `## Plan (history)`); says the tests place the sound against the meeting's clock start, why, and links `../../../factory/509-flaky-rust-test-on-main/questions.md`, which has Q3 | pass |
