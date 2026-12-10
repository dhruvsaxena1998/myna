---
tier: high
blocking: []
charges:
  C20: guilty
  C21: guilty
  C22: guilty
  C40: guilty
---
## Verdict

Tier high. No blocking charges. Round 3 fixed C20, C21, C22 and C40, which trial 2 ruled guilty, and they keep that ruling here. Evidence's re-run experiments and mutations show the fixes hold, and no prosecutor filed a new charge.

## Tier

High, as in trials 1 and 2.

## Testimony

Author: the oath in build.md Round 3. This was a retrial, so there was no fresh witness. Scope: the blocking charges of trial 2 and the round 3 diff (`4614138..fe0cb5b`).

## Charges

The correctness prosecutor, reading the code only: C20, C21, C22 and C40 are fixed as ruled. It found no new defect in the 10 s `MIC_WAIT` path. The path takes no lock, and late audio is dropped, so nothing pastes twice or out of order. The `writing` counter goes back down once the mic stops, and AC4's ordering holds. It filed no charges.


Change HEAD fe0cb5bd. Courtroom trial-482-speech-to-text reset to origin/factory/482-speech-to-text-on-its-own (fe0cb5b); clean afterwards.

## Blocking charges of trial 2, re-run

- C20: fixed. finish_gate held, key(true), key(false), meeting chunk on another thread:
  `C20 chunk after 2 s: Err(Timeout), busy=true; chunk then: Ok(true) at 10.006340375s; busy with gate held=true; busy after gate dropped=false; shown=[Listening{..}, Writing, Error { title: "Couldn’t add your words", hint: "Speech-to-text stopped. Restart Myna." }]`
  Second press and release in place of the chunk:
  `C20b after 2 s: pasted=0 busy=true; then pasted=1 at 10.01117075s; busy after gate dropped=false; shown=[Listening, Listening, Writing, Added, Writing, Error{.. STOPPED}]`
  The stall is now bounded at MIC_WAIT (10 s), as the ruling asked. busy() stays true only while the stuck mic holds (the ruling's remark).
- C21: fixed. Whisper picked, launch-loaded, slot set None, files and pick removed, deleted(whisper), drained twice:
  `C21 slot=Some("apple-speech") loaded=["whisper-large-v3-turbo", "apple-speech"]`
- C40: fixed. R3c (`if held || ... == Ok(-1) {` -> `if true {`):
  `[R3c-delete-always] test result: FAILED. 172 passed; 2 failed` — a_delete_leaves_the_pick_loaded_under_never_and_the_slot_as_it_was_under_a_time (session.rs:1881) and deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over (session.rs:1835). Round 2: 172 passed, 0 failed.

```
test session::tests::exp_c21_deleting_the_pick_with_an_empty_slot ... ok
test session::tests::exp_c20_a_stuck_finish_stalls_a_meeting_chunk ... ok
test session::tests::exp_c20_a_stuck_finish_stalls_the_next_dictation ... ok
test result: ok. 3 passed; 0 failed; finished in 10.05s
```

Extra mutations, each reverted with git checkout:
- R8 `recv_timeout(MIC_WAIT)` -> `recv()`: a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit red at session.rs:1903 (173 passed; 1 failed).
- R9 `if held || ... {` -> `if held {`: the 12-cell delete matrix red at session.rs:1881.
- R1 preload saved-0 check `.unwrap_or(0) == 0 && false`: with_unload_right_after_each_use_... red at :1928, a_saved_time_frees_... red at :2135.

## Stress: 20 runs of `session::` (139 tests), two workers, 240 s limit each

No run hit the limit; no hang. Runs 12-16 s; load average 8-12.

| Test | Failures / 20 | Where | Touched by this job |
|---|---|---|---|
| meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting | 2 | meeting_session.rs:1047, left 4 right 3 | no (known flake) |
| a_mic_that_never_stops_holds_the_speech_thread_only_up_to_its_limit (new) | 0 | | yes |
| a_delete_leaves_the_pick_loaded_under_never_and_the_slot_as_it_was_under_a_time (new) | 0 | | yes |
| every other session:: test | 0 | | |

## verify.md

Round 3 written at the top of verify.md, committed cc01634b "factory 482: verify round 3" and pushed. 31/32 proved, failing []. AC28 waits for the PR body.

## Evidence charges

None new.

Note (not a charge): a dictation that times out on MIC_WAIT shows "Speech-to-text stopped. Restart Myna.", which is the wrong advice for a hung mic. The builder's oath (assumption a) says so, and the trial-2 ruling chose the STOPPED path.

## Processes left running

None. The stress workers and the monitor have exited.

## Rebuttal

No charges, so there was nothing to rebut.

## Ruling

No new charges to rule on. The trial 2 rulings stand, and their fixes are proved above.

## Review after the rebase on main

Scope: the conflict resolution of 96d15209 onto origin/main (#505, 35e2d2f4), now 771a5860.

### Charges

None.

### Checked, no charge

- `stop()` (src-tauri/src/session.rs:438-446) is the union of both sides: #505's `live.store(false)` before `slot.take()`, #482's `writing.fetch_add(1)` after a successful take and before `drop(slot)`. #505's `esc`/`catch_esc` removal is the only #482 line dropped, and #505 removed that API.
- `writing` balance: incremented only after `slot.take()` returns `Some`, under the recording lock; decremented once, unconditionally, after `run()` in the spawned thread (session.rs:513). Two stops for one recording (lock-tap `Do::Stop` vs a release, or the menu's `toggle` vs the tap-limit `stop(Some(token))`) serialize on the recording mutex; the loser sees `None` and returns before `fetch_add`. No double add, no missing sub.
- `end()`/`take()` (session.rs:275-295) unchanged from #505: they clear `live` and empty the slot without touching `writing`, correct since they queue no speech job. `busy()` stays false-gap-free: slot non-empty or `writing > 0`.
- `run(Do)`, `recording()` (reads `live`) and double tap to lock (`Do::Lock` a no-op, later `Do::Stop` -> `stop(None)`) are byte-identical to main. Callers fnkey.rs:157, lib.rs:1052/1053/1322 unchanged.
- Release order (AC4): the speech job is still queued by `on_speech_queued` in `stop()` on the releasing thread; `MIC_WAIT` 10 s `recv_timeout` intact (session.rs:99, 454). Preload, `deleted`, `downloaded` untouched by the resolution (range-diff commits 3 and 4 are `=`).
- Test port (fee6cdc7): `key(true,false)` -> `run(Do::Start{clean:false})` = `start(true,false)`, the old hold-mode path; `key(false,false)` -> `run(Do::Stop)` = `stop(None)`. `session("hold")`/`session_timed("hold",..)` -> mode-less helpers. No assertion changed. tests/tauri.ts keeps #505's `permissions_state`/`permission_ask` and #482's `stt_unload_get` -1.
- Run: `cargo test --manifest-path src-tauri/Cargo.toml --lib session::` -> 146 passed, 0 failed, 11.98 s. Nothing left running.

## Retro

None.
