## Round 4

Fixes trial 2's C200 and C210 and carries out the owner's Q26 answer (a). The AC49 test now also asserts that the lone "Thanks." at -25 dB is missed. The wiki says the miss starts at about -25 dB and cites the sweep. The comment on the `catch_unwind` in `upload` now says it holds in dev and test builds only, and what a release build does instead. All 49 criteria pass. `pnpm gate` was not run: the round ran at 04:00, and before 06:00 the two UI tests with date fixtures (`tests/history.spec.ts:34`, `tests/traces.spec.ts:76`) fail on `main` too.

### What changed

- `src-tauri/src/meeting.rs`: the AC49 test checks the word at a given gain through a closure. It asserts the -20 dB case as before, and that the word at -25 dB is not found (Q26). Its comment states the -25 dB limit and that -24 dB passes. The comment on the `catch_unwind` in `upload` says it is for dev and test builds. A release build aborts (`panic = "abort"`, `Cargo.toml:62`), the meeting stays `transcribing`, and the next launch writes it up again (C210).
- `docs/wiki/product/stories/05-meeting-capture.md`: the entry says a lone short word at about -25 dB and quieter is missed, and cites the sweep (passes from -20 dB to -24 dB, missed at -25 dB). The decision says why not a lower threshold for -25 dB and quieter, and that the AC49 test asserts the miss. Both link Q26 (C200).
- `README.md` and `docs/wiki/product/stories/03-models.md`: checked. Neither states a dB level, so they are unchanged.
- `verify.md`: Round 4, 49/49.

### Defaults taken

None.

### Oath

1. **Architecture.** No production code path changed. The AC49 test in `meeting.rs` calls `vad::speech` (real model) twice, at -20 dB and at -25 dB. Only a comment changed in `upload`, the worker loop that `write_up` feeds from the queue. The data flow is as in Round 3: `MeetingSession::write_up` → `Meetings::transcribe` → `write_up` → `Spoken::next` → `pieces` → the upload queue.
2. **Why this approach.** Q26 (a) was the owner's choice, over (b), a limit recorded but not tested. For C210 I checked the code before writing the comment, and it confirms the judge's line with one correction. `UNFINISHED` (`meeting.rs:752`) includes `transcribing`. At launch, `lib.rs:1811` calls `MeetingSession::resume`, which runs `write_up(id, None, true)` for every unfinished meeting. So the meeting is written up again. But `endpoint.json` is written only after every answer is in (`meeting.rs` after the drain loop). So chunks that this run uploaded before the abort are not kept, and they are sent again. The comment says so.
3. **Assumptions.** The real VAD finds nothing for the word at -25 dB in every run. It is deterministic on the CPU, and trial 2's sweep and my runs agree. If a later `ort`, model or threshold change finds the word, the -25 dB assert goes red. That is intended (Q26): the wiki's limit gets updated with it. The release-build behaviour after an abort comes from reading the code. I didn't run it.
4. **Races and failure.** None new: a test and two comments changed. No stored format changed, so an older build reads the same data.
5. **Proof.** `cargo test --lib -- meeting::tests::a_lone` (in `src-tauri`): 3 passed. With the assert set to -24 dB it fails ("the word at -25 dB is found", since the word is found at -24 dB). Put back, it passes. Full `cargo test`: 506 passed, 11 ignored. `cargo clippy --all-targets`: no warning in a changed line. `pnpm check`: 0 errors, 0 warnings.
6. **Blast radius.** Test time grows by one more VAD pass over 30 s of audio (under 0.3 s). The wiki entry and decision on page 05 now state -25 dB. Nothing calls a comment.
7. **Not tested.** A release build that aborts mid write-up, and its resume at the next launch (read from the code, not run). Levels between -24 dB and -25 dB. `pnpm gate`, because of the 00:00 to 06:00 date-fixture failures on `main`. Nothing under `src/` or `tests/` changed this round.

### Gate

`pnpm gate` was skipped: run at 04:00 local time, when `tests/history.spec.ts:34` and `tests/traces.spec.ts:76` fail on `main` too. The foreman reruns it after 06:00. These checks were run on their own:

- Rust tests: pass (14 s)
- clippy: pass (14 s), no warning in a line this round changed. The warnings left are those on `main`
- frontend types (`pnpm check`): pass (5 s)

Test counts: Rust 506 passed, 11 ignored → 506 passed, 11 ignored (AC49's test gained an assert, not a test).

<details><summary>Rust tests</summary>

```
test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 3.85s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
</details>

<details><summary>clippy</summary>

```
warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.05s
```
</details>

<details><summary>pnpm check</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
failed to load config from factory/dashboard/vite.config.ts
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```
</details>

### Left running

None.

## Round 3

Carries out the owner's answer to Q25 (a), which settled the AC49 failure of Round 2. `MIN_PIECE` drops from 1 s to 0.9 s, and AC49 now tests "Thanks." at -20 dB, where the real check finds it and its piece (0.98 s) is long enough. The threshold stays 0.4; no other Q7 value changed. A lone short word at -30 dB is a known limit: Transcribe again with the Local model gets it back. All 49 criteria pass. The gate fails only on the two UI tests with date fixtures that also fail on `main` between 00:00 and 06:00 (see *Gate*).

### What changed

- `src-tauri/src/meeting.rs`: `MIN_PIECE` is `RATE * 9 / 10` (0.9 s), its comment names Q25 and the 0.98 s piece. AC49's test runs at -20 dB and is no longer `#[ignore]`; its comment states the -30 dB limit. AC35 and AC36 drop a 0.2 s range (0.8 s with padding) in place of 0.3 s. The `pieces` unit test (renamed `a_piece_under_the_minimum_…`) checks 0.8 s dropped, 0.9 s kept and 1.0 s kept.
- `docs/wiki/product/stories/05-meeting-capture.md`: the entry and the decision say 0.9 s and link Q25. The Q16 claim that a lone short word always passes is replaced: it passes at normal loudness, and at about -30 dB it is missed. The decision says why not 1 s and why not a lower threshold.
- `docs/factory/463-send-only-speech-to-stt/design.md`: the minimum piece length reads 0.9 s.
- `verify.md`: Round 3, 49/49.
- `README.md` and `03-models.md` state no minimum, so they are unchanged.

### Defaults taken

None.

### Oath

1. **Architecture.** One constant changed: `MIN_PIECE` in `meeting.rs`, read only by `piece`, which `pieces` calls for every padded speech range in `Spoken::next`. Data flow is as in Round 2: `MeetingSession::write_up` → `Meetings::transcribe` → `write_up` → `Spoken::next` → `pieces` → `cuts` → the upload queue or the Local model. A piece between 0.9 s and 1 s with padding (a speech range of 0.3 s to 0.4 s) is now transcribed where before it was dropped. Nothing else moved.
2. **Why this approach.** The owner picked Q25 (a) over a lower threshold (b, c) and keeping the values (d). Within (a), `RATE * 9 / 10` matches how `PAD` is written (`RATE * 3 / 10`). I didn't assert the -30 dB miss in the AC49 test: it would lock in a limit, and a later threshold change that recovers the word would turn the test red for the wrong reason. The comment records it instead.
3. **Assumptions.** The real VAD gives the same 10.05-10.43 s range for the -20 dB clip in every run: it is deterministic on the CPU, and the test passed in my targeted run and in the gate's full run. If a future `ort` or model version moves the range end below 10.38 s, the piece falls under 0.9 s and AC49 goes red, which is what the test is for. That 0.9 s passes no more clicks than 1 s did is not measured on real meetings; a click or cough of 0.3 s to 0.4 s that the check counts as speech now reaches the model.
4. **Races and failure.** None new: a constant read on one thread inside `pieces`. No stored format changed. An older Myna reads the same `endpoint.json` and `stt` records; a retry by an older build would cut pieces with 1 s, so a chunk list could differ from the one kept. `Kept` reuses a chunk only when its `(who, from, to)` is unchanged, so a chunk cut differently is sent again, not lost or mixed up.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting::tests::a_piece_under meeting::tests::a_lone`: 4 passed. Red first: with the new tests and `MIN_PIECE` still 1 s, the `pieces` test and AC49 failed (2 failing). Mutations: `MIN_PIECE` = 0 → the `pieces` test, AC35 and AC36 red; `MIN_PIECE` = 1 s → the `pieces` test and AC49 red. Full suite in the gate: 506 passed, 11 ignored.
6. **Blast radius.** Every write-up after Stop, Retry and Transcribe locally, on an Endpoint or the Local model: speech ranges of 0.3 s to 0.4 s are now transcribed. Transcribe again on the Local model skips the check (Round 2), so it is unaffected. A few more seconds can be sent per meeting; I don't know how many on a real meeting.
7. **Not tested.** Real meetings, so the cost of the lower minimum in extra minutes sent and extra noise transcribed is unmeasured (the reason Q25 kept the threshold). The release build of AC49. A lone short word between -20 dB and -30 dB: where exactly it starts to be missed is not known.

### Gate

- app builds: pass (17 s)
- Rust tests: pass (37 s)
- clippy: pass (15 s), no warning in a line this round changed; the warnings left are those on `main`
- frontend types: pass (5 s)
- unit tests: pass (32 s)
- extension tests: pass (0 s)
- UI tests: fail (86 s, exit 1)

Test counts: Rust 505 passed, 12 ignored → 506 passed, 11 ignored (AC49 out of `#[ignore]`). Unit 66 → 66. Extension 30 → 30. UI 413 → 413 (411 passed, 2 failed).

UI tests fail only on `tests/history.spec.ts:34` and `tests/traces.spec.ts:76`, the date fixtures that expect `Today` and `Yesterday` and fail between 00:00 and 06:00 local time on `main` too (Round 2). The gate ran at 02:00. This round touches no file under `src/` or `tests/`. The foreman reruns the gate later.

<details><summary>app builds</summary>

```
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.66s
       Built application at: ./src-tauri/target/debug/myna
app builds: pass (17s)
```

</details>

<details><summary>Rust tests</summary>

```
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.14s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (37s)
```

</details>

<details><summary>clippy</summary>

```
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.90s
clippy: pass (15s)
```

</details>

<details><summary>frontend types</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from ./factory/dashboard/vite.config.ts
1796502696940 START "."
1796502696942 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.075167ms)
✔ a record from before #463 has no minutes text (0.051667ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1328.374041ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (464.441542ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1044.731542ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1327.835584ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (880.900417ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (695.91775ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1549.669291ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1157.23075ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (524.616625ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 31489.894875
unit tests: pass (32s)
```

</details>

<details><summary>extension tests</summary>

```
✔ the constants are the fixture's (1.237375ms)
✔ every message matches the fixture (0.474625ms)
✔ what the add-on doesn't understand is ignored (0.14275ms)
✔ frames match the fixture (0.231959ms)
✔ the bundled file is valid (2.391792ms)
✔ a good remote file is taken, and a numeric version is allowed (0.2275ms)
✔ anything off is refused (0.88575ms)
✔ a selector the page can't compile is refused when the caller can check (0.069917ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.154375ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.0955ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (4.154833ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 217.339208
extension tests: pass (0s)
```

</details>

<details><summary>UI tests</summary>

```
      82 |   await expect(rows.nth(0)).toContainText("Slack · Today");
      83 |   await expect(rows.nth(0)).toContainText("Pasted");
    > 84 |   await expect(rows.nth(1)).toContainText("Mail · Yesterday");
         |                             ^
      85 |   await expect(rows.nth(4)).toContainText("Didn’t hear anything");
      86 |   await expect(rows.nth(5)).toContainText("Nothing heard");
      87 |   await expect(rows.nth(5)).toContainText("Failed");
        at ./tests/traces.spec.ts:84:29

    Error Context: test-results/traces-lists-traces-newest-4b567--title-app-time-and-outcome/error-context.md

  2 failed
    tests/history.spec.ts:34:1 › lists what was said, newest first; dictations that left no text aren't there 
    tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome ────────
  411 passed (1.4m)
[ELIFECYCLE] Command failed with exit code 1.
UI tests: fail (86s, exit 1)
gate failed: UI tests
[ELIFECYCLE] Command failed with exit code 1.
EXIT 1
```

</details>

### Left running

None.

## Round 2

Fixes the blocking charges C1, C140 and C60 of trial 1, and adds the owner's Q24 (AC48, AC49). Also fixes the non-blocking C20, C21, C22, C40, C80 and C102. Left as they were: C41 (the walk's nesting), C42 in part, C101, and C43 (#470).

**AC49 fails with the real model.** "Thanks." cut from `two-speakers.wav` (4.82 s to 5.40 s, 0.58 s), turned down 30 dB and placed alone at 10 s in 30 s of zeros: the real check returns no range at all, so the word goes to no model (except through Transcribe again on the Local model, AC48). No Q7 value was tuned (AC24). What a sweep of the VAD's own settings on that clip showed:

| Clip | Threshold 0.4 (Q7) | 0.3 | 0.2 | 0.1 |
|---|---|---|---|---|
| 0.58 s at -30 dB | nothing | nothing (10.05-10.24 s with minimum speech 100 ms) | 10.05-10.40 s, piece 0.95 s, under `MIN_PIECE` | 10.05-10.72 s, piece 1.27 s, covers the word |
| 0.75 s ("Thanks." with its "s") at -30 dB | nothing (10.08-10.30 s with minimum speech 100 ms) | nothing | 10.08-10.49 s | 10.05-10.94 s |
| 0.58 s at -20 dB | 10.05-10.43 s, piece 0.98 s, under `MIN_PIECE` | | | |
| 0.58 s at 0 and -10 dB | 10.05-10.65 s and 10.05-10.69 s, pieces over 1 s | | | |

So with the Q7 values, a lone short word is lost from about -20 dB down (at -20 dB by 20 ms of `MIN_PIECE`). The test is in the code, marked `#[ignore]` with the reason, so it can be run: `cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored a_lone_quiet_word`. The owner decides: lower `THRESHOLD` (0.1 covers it, and lets more noise through as speech), lower `MIN_PIECE`, change AC49, or accept it with Transcribe again on the Local model as the way back. The Q16 decision on the wiki ("a lone short word still passes with its padding") holds only for a word at normal loudness.

### What changed

- `src-tauri/src/meeting.rs`: `uploading` is a free function that takes the send step as a closure; workers start only when there is one (C42, the unreachable `None` arm is gone). Each worker runs the send under `catch_unwind` and answers a panic with `Err("Myna crashed sending chunk <n>")`, so the write-up never waits for an answer that can't come (C1). `Spoken::next` takes `Option<&dyn Stt>`: with none, the whole window counts as before #463, with no silence note. `write_up` passes none on Transcribe again with the Local model (`local`), so that path skips the check (Q24, AC48). `speech` is a required `Stt` method (C40); `Count` and `Script` say all is speech. The `Kept` comment now says what is reused (C22). Tests: AC48, AC49 (ignored, see above), C1; the AC42 test unwraps both positions with `.expect` (C140); the tests that run the fake check with the Local model now pass `keep_done` true, as a first write-up does.
- `src-tauri/src/vad.rs`: the AC26 test also checks the model's SHA-256 against the value in Round 1 (C60, Q23).
- `src-tauri/src/session.rs`: `Session::speech` returns an error, so a write-up given a bare `Session` transcribes everything with the silence note (Q3). The app passes `Mac`, which runs the real check. `src-tauri/src/meeting_session.rs`: `Scripted::speech`.
- `src-tauri/src/storage.rs`, `src-tauri/src/ai.rs`: comments name `sent_ms` and `chunk 3` (C20, C21).
- `src/lib/Meeting.svelte`: each part of the `Transcribed by` line sits in a `white-space: nowrap` span, so `34 of 240 min sent` never breaks after the number (C80, C102). The text is unchanged.
- `tests/meetings.spec.ts`: the line at 720 px with `openai/gpt-4o-mini-transcribe`, light and dark; red before the spans. Screenshots: `exhibits/meeting-stt-sent-720-light.png`, `-720-dark.png`, and the AC30 pair taken again.
- `README.md`, `docs/wiki/product/stories/05-meeting-capture.md`, `03-models.md`: Transcribe again with the local model skips the speech check (Q24), as an entry, a requirement and a decision.
- `verify.md`: Round 2, 48/49, AC49 failing.

### Defaults taken

None.

### Oath

1. **Architecture.** Entry unchanged: `MeetingSession::write_up` → `Meetings::transcribe` → `write_up`. `write_up` now picks `check = (!local).then_some(stt)`, where `local` is the Local model with `keep_done` false, which only `MeetingSession::again` (Transcribe again) sends. Retry (`retry`), Transcribe locally (`retry_local`) and the write-up after Stop send `keep_done` true, so they keep the check. With no check, `Spoken::next` returns the whole window as a range marked failed, which `piece` neither pads nor drops; `cuts` and the `QUIET` skip then give the chunks the build before #463 gave (the same path AC15 and AC16 prove), with no note. Uploads: `uploading(send, work)` starts `PARALLEL` scoped threads only when `send` is `Some`; each takes `(index, n, samples)` from the shared queue, runs `send` under `catch_unwind`, and always sends back `(index, answer)`. State is where Round 1 put it.
2. **Why this approach.** For C1 the judge offered `catch_unwind`, or dropping `jobs` before the drain, or a liveness check. `catch_unwind` keeps one answer per chunk, so the drain's count stays right and the other chunks go on; dropping `jobs` early would stop the queue for chunks not yet sent. Making `uploading` take a closure was the smallest way to reach a panic from a test without a test-only field in `Meetings`. For Q24, an `Option` on `Spoken::next` reuses the failed-check path, which already gives the old chunks; a second walk would repeat it. For C40 I made `speech` required rather than defaulting to `Err`, because a default `Err` would add the silence note to every older test.
3. **Assumptions.** Release builds use `panic = "abort"` (`src-tauri/Cargo.toml`), so there a panic ends the app and `catch_unwind` does nothing; the hang was in dev and test builds. If a panic left the queue's `Mutex` poisoned, the other workers' `lock().unwrap()` would panic too: it can't, because the send runs after the lock is let go. `keep_done` false means Transcribe again only: true today (`meeting_session.rs`, the four calls); a new caller with false and the Local model would also skip the check. The AC49 numbers are from the debug build on an Apple M4; the VAD runs on the CPU, so I expect the release build to match, but I didn't run it there.
4. **Races and failure.** A worker that panics answers its chunk with an error, so the meeting fails with `Transcription incomplete (… ): Myna crashed sending chunk <n>`, `endpoint.json` keeps the chunks that finished, and Retry sends only the failed ones. The `job` lock is let go as on any other failure. The panic text still goes to stderr through the panic hook. Transcribe again on the Local model writes no `endpoint.json` and no `stt` record, as before. No stored format changed in this round.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml`: 505 passed, 12 ignored. The C1 test timed out after 10 s before the `catch_unwind` and passes after. The AC48 test was red before the change (`left: 1, right: 0` checks). The AC42 test goes red with the in-loop `report(checked - waiting)` removed. The 720 px Playwright test was red with `Meeting.svelte` put back, green after. AC49: `cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored a_lone_quiet_word` fails with `the word was missed: []`.
6. **Blast radius.** Every write-up through `uploading` (Endpoint and Unavailable). Transcribe again on the Local model now transcribes all audio louder than `QUIET`, slower than with the check. Every `Stt` must now write `speech`: `Mac`, `Session`, and the fakes in `meeting.rs` and `meeting_session.rs`. The `Transcribed by` line's markup (spans); its text is the same.
7. **Not tested.** A panic in the real `SttEndpoint::send` (the test panics in the closure given to `uploading`, not through `write_up`). The release build: AC49's numbers and the abort on panic. Transcribe again on the Local model with the real Parakeet model and a real meeting. AC49 itself fails, as above. The 720 px check covers the minutes part only; other parts can still wrap between themselves, which is meant.

### Gate

- app builds: pass (31s)
- Rust tests: pass (30s)
- clippy: pass (16s)
- frontend types: pass (4s)
- unit tests: pass (31s)
- extension tests: pass (0s)
- UI tests: fail (82s, exit 1)

Test counts: Rust 503 passed, 11 ignored → 505 passed, 12 ignored. Unit 66 → 66. Extension 30 → 30. UI 411 → 413 (411 passed, 2 failed).

UI tests fail on two tests this job doesn't touch, `tests/history.spec.ts:34` and `tests/traces.spec.ts:76`. Their fixtures are dated 1 h and 30 h before now and expect `Today` and `Yesterday`, so they fail between 00:00 and 06:00 local time. Both fail the same way on `main` (b127b44), run at 01:06. Earlier runs this round: the first failed Rust tests on `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, a 40 ms timing test of the menu clock that passed 5 of 5 alone and in the next two full runs; the second, before 01:00, failed UI tests on the same date fixtures plus `tests/traces.spec.ts:98`. Every check of this job's own passes. No clippy warning is in a line this round changed.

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.35s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests</summary>

```
test voice::tests::missing_unknown_and_invalid_saved_values_fall_back ... ok
test voz::tests::errors_and_segments_come_through ... ok
test voz::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test who::tests::errors_and_turns_come_through ... ok
test who::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test voice::tests::saving_writes_every_key_as_text_and_an_unset_key_as_empty ... ok
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test vad::tests::silence_has_no_speech_and_no_error ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test result: ok. 505 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 3.93s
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
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
warning: returning the result of a `let` binding from a block
    --> src/lib.rs:1181:9
     |
1180 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1181 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1180 ~         
1181 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.58s
```

</details>

<details><summary>frontend types</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯
failed to load config from ./factory/dashboard/vite.config.ts
1796499216940 START "."
1796499216941 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.054667ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.067792ms)
✔ a record from before #463 has no minutes text (0.042625ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1288.146459ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (415.140542ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (837.09175ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1121.766875ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (792.333334ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (555.290084ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1277.536792ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (958.000041ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (443.444542ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 29977.438917
```

</details>

<details><summary>extension tests</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.196958ms)
✔ the constants are the fixture's (1.198709ms)
✔ every message matches the fixture (0.366458ms)
✔ what the add-on doesn't understand is ignored (0.075791ms)
✔ frames match the fixture (0.334291ms)
✔ the bundled file is valid (2.085834ms)
✔ a good remote file is taken, and a numeric version is allowed (0.510333ms)
✔ anything off is refused (0.74125ms)
✔ a selector the page can't compile is refused when the caller can check (0.722416ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.212334ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.123667ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.479583ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 191.208666
```

</details>

<details><summary>UI tests</summary>

```
    Timeout: 5000ms
    Call log:
      - Expect "toContainText" getByRole('list', { name: 'Dictations' }).getByRole('button').nth(1) with timeout 5000ms
      - waiting for getByRole('list', { name: 'Dictations' }).getByRole('button').nth(1)
        14 × locator resolved to <button class="row svelte-uh6e79">…</button>
           - unexpected value "Send the deck to Priya before…Mail · 4 Dec 19:04 · Tap 1.71 s · 0 edits Pasted"
      82 |   await expect(rows.nth(0)).toContainText("Slack · Today");
      83 |   await expect(rows.nth(0)).toContainText("Pasted");
    > 84 |   await expect(rows.nth(1)).toContainText("Mail · Yesterday");
         |                             ^
      85 |   await expect(rows.nth(4)).toContainText("Didn’t hear anything");
      86 |   await expect(rows.nth(5)).toContainText("Nothing heard");
      87 |   await expect(rows.nth(5)).toContainText("Failed");
        at ./tests/traces.spec.ts:84:29
    Error Context: test-results/traces-lists-traces-newest-4b567--title-app-time-and-outcome/error-context.md
  2 failed
    tests/history.spec.ts:34:1 › lists what was said, newest first; dictations that left no text aren't there 
    tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome ────────
  411 passed (1.4m)
[ELIFECYCLE] Command failed with exit code 1.
```

</details>


### Left running

None.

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

