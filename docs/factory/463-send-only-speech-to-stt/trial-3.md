---
tier: high
blocking: []
charges:
  C200: acquitted
  C210: acquitted
  C211: acquitted
---
## Verdict

High tier. No blocking charges.

C200, C210 and C211 from trial 2 are fixed in build round 4 (543ca8e). No new charges.

## Tier

High, as in trial 1. Retrial: steps 4 to 7 on C200, C210 and C211 and the round 4 diff (543ca8e).

Panel: Evidence.

## Testimony

Author witness: `build.md`, *Round 4*, `### Oath`.

## Charges

No new charges. Evidence's checks:


Worktree: `myna.trial-463-send-only-speech`, reset to `origin/factory/463-send-only-speech-to-stt` (HEAD 543ca8e) after `git fetch`. Left clean.

### 1. C200: wiki dB claim

`grep -rn -- "-30 dB\|−30 dB\|-30dB\|30 dB" README.md docs/wiki GLOSSARY.md`

```
docs/wiki/research/hex/06-meeting-audio.md:34: ... raised toward -20 dBFS, at most 30 dB ...
```

That hit is about Hex's gain cap, not the lone-word limit. No `-30 dB` claim is left.

`grep -rn -- "-25 dB\|-24 dB" README.md docs/wiki`: only `docs/wiki/product/stories/05-meeting-capture.md:20` and `:52`. Line 20 says a lone short word at about -25 dB and quieter is missed (passes -20 to -24 dB, missed at -25 dB). Line 52 says the word is missed at -25 dB and quieter, where the AC49 test asserts it. Both match the sweep and the test. README.md says nothing about it. **C200: fixed.**

### 2. C211 / Q26: AC49 asserts the miss at -25 dB, mutation

Test: `meeting::tests::a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough`; last line is `assert_eq!(at_db(-25.0).0, None, "the word at -25 dB is found");`.

- Baseline: `cargo test --lib a_lone_quiet_word` gives `1 passed`. whisper's VAD log for the -25 dB call reads `Final speech segments after filtering: 0`.
- Mutation `sed 's/assert_eq!(at_db(-25.0).0, None/assert_eq!(at_db(-24.0).0, None/'` gives `FAILED`, `panicked at src/meeting.rs:3092:9: assertion left == right failed`. So -24 dB is found and the assertion bites at the boundary.
- Restored (`git checkout src/meeting.rs`) gives `1 passed`.

The failure message stays "-25 dB" under the mutation only because the text is hard-coded. That doesn't matter. **C211: fixed.**

### 3. C210: the panic comment in `uploading`

Comment (meeting.rs:661): dev and test builds turn a panic into an answer. A release build aborts, the meeting stays "transcribing", and the next launch writes it up again, sending this run's chunks again.

Checked against the code:
- `src-tauri/Cargo.toml:58-62`: `panic = "abort"` is set only under `[profile.release]`. There is no `[profile.dev]` or test panic setting, and `.cargo/config.toml` holds only `MACOSX_DEPLOYMENT_TARGET`. So dev and test builds unwind and `catch_unwind` works there. `scripts/release.sh:41` builds with `pnpm tauri build` (release profile), so shipped builds abort. True.
- `meeting.rs:1123`: `transcribe` sets `state = 'transcribing'` before `write_up`. An abort leaves it there. `UNFINISHED` (meeting.rs:752) = `('recording', 'recorded', 'transcribing')`. True.
- `lib.rs:1811`: setup calls `MeetingSession::resume()` at launch. `meeting_session.rs:217-221`: `resume` calls `write_up(id, None, true)` for each `unfinished()` id (meeting.rs:964, `state IN UNFINISHED`). True.
- `endpoint.json` is read at meeting.rs:1225. It is written only at meeting.rs:1315-1316, after `uploading` returns and the answers are folded into `kept`. An abort during uploads therefore loses this run's answers. The resume run has `keep_done = true`, so it reuses only chunks kept by earlier finished runs, and this run's chunks are sent again. True. (If the Endpoint setting changed between runs, kept is reset and everything is sent again. That is wider than the comment says, but it doesn't contradict it.)

**C210: the comment is accurate.**

### 4. Full tests and clippy

- `cargo test` (src-tauri, background, about 1 min warm) gives `test result: ok. 506 passed; 0 failed; 11 ignored`, plus two empty doc/bin suites, `EXIT 0`. Nothing hung.
- `cargo clippy --all-targets` warning locations: ai.rs, lib.rs:1181, agent.rs, echo.rs, folders.rs, markdown.rs, rules.rs, download.rs, voice.rs. None is in meeting.rs or any other file 543ca8e touches. No new warnings.

### New charges

None.

## Rebuttals

None needed: no charge was filed this round.

## Rulings


### Round 2 charges

C200: acquitted
- why: fixed. 05-meeting-capture.md:20 now says a lone short word is missed "at about -25 dB and quieter" and cites the sweep (passes -20 to -24 dB, missed at -25 dB). Line 52 says the same and points to the AC49 assert. The evidence grep finds no lone-word "-30 dB" claim left in README.md, docs/wiki or GLOSSARY.md.
- next: none

C210: acquitted
- why: fixed. The comment at meeting.rs:661 now limits the catch to dev and test builds and says a release build aborts (`panic = "abort"`, Cargo.toml:62, under `[profile.release]` only). It also says the meeting stays "transcribing" and the next launch writes it up again, resending this run's chunks. The evidence checks each part against meeting.rs:1123, :752, :964, :1225, :1315-1316, lib.rs:1811 and meeting_session.rs:217-221.
- next: none

C211: acquitted
- why: fixed per the owner's Q26 (a). spec.md:112 makes AC49 assert the miss at -25 dB, and the test's last line (meeting.rs:3092) is `assert_eq!(at_db(-25.0).0, None, ...)`. The evidence shows the baseline passes, the assert mutated to -24 dB fails, and the restored test passes again, so the assert bites at the boundary. verify.md:14 records this.
- next: none

### Remarks
- verify.md:23 (Round 3 history row) still says the -30 dB miss is "not asserted". It is history, and the Round 4 row at :14 supersedes it. This doesn't block.
- Full `cargo test` passes (506 passed, 0 failed). Clippy shows no warnings in the files 543ca8e touches.

## Retro

None.
