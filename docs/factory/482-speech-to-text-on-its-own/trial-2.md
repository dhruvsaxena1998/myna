---
tier: high
blocking: [C20, C21, C40]
charges:
  C3: guilty
  C4: guilty
  C5: guilty
  C20: guilty
  C21: guilty
  C22: guilty
  C40: guilty
---
## Verdict

Tier high. Blocking: C20, C21 and C40. Round 2 fixed C3, C4 and C5, and Evidence's re-run experiments show those bugs are gone. Below, those three keep their round-1 ruling of guilty.

- C20: each dictation's job now waits on the speech thread, with no time limit, for its mic to stop. A `finish` that never returns stalls all speech-to-text and leaves `busy()` true.
- C21: deleting the dictation pick while the slot is empty under Never doesn't preload the model that takes over. This is the open half of C4, so it is a recurring charge, and a diagnosis runs before round 3.
- C40: the delete test's "a delete of a model that isn't loaded loads nothing" check can't fail.

C22 (quality) doesn't block: a failed read of the unload time leads to a preload.

## Tier

High, as in trial 1. Round 2 changes `session.rs`, `lib.rs` and the UI test fake. No row of risk.md is lower than in round 1.

## Testimony

Author: the oath in build.md Round 2. Retrial: no fresh witness; the scope is the blocking charges and the round 2 diff (`f151ebb..4614138`).

## Evidence, phase zero

verify.md Round 2: 31/32 proved, none failing, AC28 waits for the PR body. Mutation bites R1 to R7 each turn a test red; R3c doesn't (C40).

## Blocking charges of trial 1, re-run

- C3: fixed. `s.downloaded("whisper-large-v3-turbo")` (not the dictation model), saved 60, empty slot → `C3 loaded=[] heard=[]` (round 1: `loaded=["apple-speech"] heard=[24000]`).
- C5: fixed. Launch load, saved 60, slot freed, then `downloaded("whisper-large-v3-turbo")` → `C5 loaded=["apple-speech"] heard=[24000]` (only the launch load; round 1: loaded twice, two warm-ups).
- C4: fixed. Whisper loaded at launch, files and pick removed as `model_delete` does, then `s.deleted("whisper-large-v3-turbo")` → `C4 slot=Some("apple-speech") loaded=["whisper-large-v3-turbo", "apple-speech"] freed=["whisper-large-v3-turbo"]` (round 1: slot still whisper, freed=[]).
- C11: fixed. Saved 0, onboarded, `launch_load`, `preload` (pick), `downloaded("apple-speech")` → `C11 loaded=[] heard=[] freed=[] pasted=[]` (round 1: a load, a warm-up and a free).
- C12: fixed. `hold_load`, `launch_load`, during the load → `C12 busy=false can_install=Ok(())` (round 1: `busy=true`, `Err("Finish recording first")`).
- C10: fixed as ruled. `UnloadAfter.svelte`: `<span class="desc" id="unload-h" title={DESC}>{DESC}</span>`. Playwright at 880x520 (scratch config, port 1437): `C10 {"title":"Never keeps it ready, so your words appear sooner. A time frees memory and saves battery; loading it again takes a few seconds.","text":<same>,"clientW":406,"scrollW":729,"overflow":"ellipsis"}`, select value `-1`. The exhibits `settings-understand-unload-880x520-{dark,light}.png` show Never selected and the Q6 text cut with an ellipsis after "A time frees mem…", in both themes. That cut is what the ruling accepted with the `title`; the cost is visible only on hover.

```
test session::tests::exp_c12_not_busy_during_launch_load ... ok
test session::tests::exp_c4_deleted_dictation_model_is_freed ... ok
test session::tests::exp_c3_c5_unrelated_download_loads_nothing ... ok
test session::tests::exp_c11_unload_zero_loads_nothing ... ok
test result: ok. 4 passed; 0 failed
```


## Stress: 50 runs of `session::` (137 tests), two workers in parallel

Each run of the test binary was limited to 240 s. No run hit it, so nothing hung. Runs took 6 to 14 s. Load average 8 to 21 from other work on the Mac.

| Test | Failures / 50 | Where | Touched by this job |
|---|---|---|---|
| `dictations_paste_in_the_order_they_were_let_go` (AC4, new) | 0 | | yes |
| `two_dictations_in_a_row_paste_in_order_and_never_run_at_once` (AC4) | 0 | | yes |
| `a_download_of_another_model_loads_nothing_into_an_empty_slot` (AC11, new) | 0 | | yes |
| `deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over` (C4, new) | 0 | | yes |
| `with_unload_right_after_each_use_the_launch_a_pick_and_a_download_load_nothing` (AC6, new) | 0 | | yes |
| `only_a_recording_or_a_dictation_let_go_is_busy` (Q14, new) | 0 | | yes |
| `a_key_press_warms_the_model_again_after_a_minute_without_a_run` (AC15) | 0 | | yes |
| `a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` (AC16) | 0 | | yes |
| `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` | 6 | meeting_session.rs:1047 | no (trial 1 remark) |
| `meeting_session::tests::a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id` | 1 | meeting_session.rs:1004, `unwrap()` on `None` | no (blame 2ab7b9a8) |
| `session::tests::a_dictation_during_the_idle_time_restarts_the_wait` | 1 | session.rs:1215, `left: 1, right: 0` (200 ms sleep against a 300 ms "minute") | no |
| every other `session::` test | 0 | | |

8 of 50 runs failed, each on one test, none in this job's tests.


## Charges

### C20: Each dictation's job now waits on the speech thread, with no time limit, for its mic to stop. A `finish` that never returns stalls all speech-to-text and leaves `busy()` true until quit.
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/session.rs:438 (`inputs.recv()` on the speech thread, no timeout), session.rs:450 (`rec.finish()` runs before `give.send` at :467), src-tauri/src/dictation.rs:74 (`self.done.recv()`, no limit, waits on the mic thread's `build_input_stream`/`play`/`drop(stream)`, dictation.rs:29-50)
- evidence: Before round 2, the job was sent only after `finish` returned. A slow or hung mic then held back only its own dictation's thread. Now the job sits at the head of the queue while `stop`'s thread is in `rec.finish()`, then in `active_stt()` (which runs `apple::status()`, a Swift async call with a semaphore, while holding the `db` lock), then in `voice::get` and `rules::load`. Everything queued behind it waits: the next press's warm-up and dictation, a meeting chunk on the shared slot (the meeting thread blocks in `on_speech`, session.rs:536), and a launch, pick, download or delete preload. Bounded case: a Bluetooth mic (AirPods switching to HFP) takes about 0.5 to 2 s to open. A quick press and release then holds the speech thread for that long. Unbounded case: the mic thread never sends `done`, for example when CoreAudio's stream stop or dispose hangs on a device that went away. Then the speech thread never runs another job. Every later dictation shows Writing forever, meeting transcription hangs, and `writing` stays at 1 or more, so `busy()` is true for the rest of the session: Restart to update says "Finish recording first", and call offers are never shown (lib.rs:1068, 1338). The oath (assumption a) checks only that nothing `stop`'s thread does waits on the speech thread. It does not check that `finish` returns.
- experiment: in the `session.rs` tests, `session("hold")`, set `finish_gate` to a lock the test keeps for its whole length, then `key(true)` and `key(false)`. On another thread, run `crate::meeting::Stt::transcribe(&*s, &[0.1; 16_000], None)` and send its result on a channel. Assert it arrives within 2 s (expected today: it never arrives), and assert `s.busy()` is still true after 2 s. Run the same check with a second press and release in place of the chunk, and `mac.wait` for a second paste. Fix direction: wait with `inputs.recv_timeout(..)` (several seconds, and the job ends with `None`), or bound `Recording::finish`. A dictation that times out then shows an error, and the speech thread runs the next job.
- precedent: none

### C21: Deleting the dictation pick while the slot is empty (Never saved) does not preload the model that takes over, so the next dictation waits for a full load
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/session.rs:223-230 (`deleted` preloads only when the slot holds the deleted id)
- evidence: The C4 ruling asked for `preload()` at the end of `model_delete`. The builder narrowed it to "only when the deleted model is loaded", so that a model a saved time freed is not reloaded. Under Never (the default, models.rs:446) no saved time ever frees the slot. An empty slot there means the last run failed (`run` frees it, P8), the launch load failed, or the slot holds a model that is not the pick. In those cases, deleting the pick leaves the new default unloaded, and the next key press waits for the load that "Load on pick" and C4 meant to avoid. This is the second half of C4 ("the default that takes over is not preloaded"), and it is still open whenever the slot doesn't hold the deleted model.
- experiment: `session("hold")`, `onboarded`, whisper on disk and picked, then `launch_load` and `drained`. Free the slot with `*s.transcriber.lock().unwrap() = None` (as a failed run does). Remove whisper's files and its pick as `model_delete` does, then call `s.deleted("whisper-large-v3-turbo")` and run `drained` twice. Assert the slot holds `apple-speech`. Expected today: the slot is `None`. Fix direction: in `deleted`, also preload when the slot doesn't hold the active pick and `unload_after` is -1.
- precedent: P8

### C22: `preload` loads when the saved unload time can't be read, which goes against a saved "Right after each use" (Q13)
- prosecutor: correctness
- class: quality
- where: src-tauri/src/session.rs:205 (`models::unload_after(..) == Ok(0)`: an `Err` falls through to `ready`)
- evidence: `unload_after` returns `Err` when the `stt_unload_secs` read fails (models.rs:449). `preload` then loads and warms the model. `schedule_unload` (session.rs:289) reads the same error as -1, so the model then stays loaded with no time limit. A user who chose to keep no model in memory gets one that stays. The oath, assumption (c), accepts this, but P5 asks that the fallback not contradict the explicit choice. The harm is memory and CPU only, and a local SQLite read error is rare.
- experiment: none
- precedent: P5

### C40: The delete test's "a delete of a model that isn't loaded loads nothing" check can't fail: it reads the log before the preload it guards against has run
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/session.rs:1819–1824 (`deleting_the_loaded_dictation_model_frees_it_and_loads_the_one_that_takes_over`, last block)
- evidence: `deleted` sends a job that, when it matches, sends `preload` as a further job (session.rs:226–228). The last block calls `s.deleted("sortformer")` and then `drained(&s)` once, so the assertion runs before any preload that job queued. Mutation R3c, `deleted` preloading on every delete (`if true {`), leaves the whole suite green: `[R3c-delete-always] test result: ok. 172 passed; 0 failed`. With a second `drained(&s)` added to the test, the same mutation turns it red (`panicked at src/session.rs:1824:9`), and the unmutated code passes (`1 passed`). So the build.md claim "a delete of a model that isn't loaded loads nothing" (C4's narrowing, *Why this approach*) has no test that bites. The first part of the test drains twice and is fine.
- experiment: none (run above)
- precedent: none


## Evidence, phase two


- C20: proved. (a) `finish_gate` held, `key(true)`, `key(false)`, then a meeting chunk on the dictation model on another thread: `C20 chunk after 2 s: Err(Timeout), busy=true`. (b) A second press and release in place of the chunk: `C20b after 2 s: pasted=0 busy=true shown=[Listening, Listening, Writing]`. Both dictations pasted once the gate was dropped. So a `finish` that doesn't return blocks the speech thread, every later dictation and meeting chunk, and keeps `busy()` true.
- C21: proved. Whisper picked and loaded at launch, slot set to `None`, whisper's files and pick removed, `deleted("whisper-large-v3-turbo")`, `drained` twice: `C21 slot=None loaded=["whisper-large-v3-turbo"]`. The default that takes over is not preloaded.

```
test session::tests::exp_c21_deleting_the_pick_with_an_empty_slot_preloads_nothing ... ok
test session::tests::exp_c20_a_stuck_finish_stalls_a_meeting_chunk ... ok
test session::tests::exp_c20_a_stuck_finish_stalls_the_next_dictation ... ok
test result: ok. 3 passed; 0 failed; finished in 2.05s
```


## Rebuttal


### C20
no rebuttal. session.rs:438 waits on `inputs.recv()` with no limit, and the prosecution's experiment shows the stall (`C20 chunk after 2 s: Err(Timeout), busy=true`). Oath assumption (a) covers only waits on the speech thread, not a `finish` that never returns.

### C21
no rebuttal. session.rs:226 preloads only when the slot holds the deleted id. With the slot `None`, nothing loads (`C21 slot=None`). That case is still open from C4.

### C22
no rebuttal. session.rs:205 compares `== Ok(0)`, so an `Err` from models.rs:449 falls through to `ready`, and session.rs:289 reads the same error as -1. Oath assumption (c) says so too. All I can offer is mitigation: the harm is memory only and needs a SQLite read error. That is not a rebuttal.

### C40
no rebuttal. session.rs:1820-1823 calls `s.deleted("sortformer")` and then `drained(&s)` only once, so a preload queued by that job has not run when the assertion reads the log. The first block of the same test drains twice (session.rs:1810-1811) for exactly this reason.

## Ruling


C20: guilty
- why: session.rs:438 `inputs.recv()` has no limit and runs before `give.send` at :467, which follows `rec.finish()` (:450), and `finish` blocks on `self.done.recv()` (dictation.rs:74). The phase-two runs show it: `C20 chunk after 2 s: Err(Timeout), busy=true` and `C20b after 2 s: pasted=0 busy=true shown=[Listening, Listening, Writing]`. The author does not rebut it.
- next: in the queued job, wait with `inputs.recv_timeout(..)` (about 10 s, counted from when the job starts on the speech thread) and return `None` on timeout, so the speech thread moves on to the next job. That dictation then fails on the existing `STOPPED` path. Prove it by keeping the two C20 experiments as tests: with `finish_gate` held, a meeting chunk and a second press-and-release both finish after the limit, and `busy()` no longer stays true because of the queued jobs. Prove it against AC4 (dictations run in the order they were let go) too.

C21: guilty
- why: session.rs:226 preloads only when the slot holds the deleted id. The phase-two run with the slot set to `None` under Never gave `C21 slot=None loaded=["whisper-large-v3-turbo"]`: the default that takes over is not loaded, which is the open half of C4. The author does not rebut it.
- next: in `deleted`, also call `s.preload()` when `models::unload_after(..) == Ok(-1)` (under Never no saved time frees the slot, so a reload goes against nobody's choice). `preload` already skips the load under 0 and frees the slot when nothing is on disk. Keep the C21 experiment as a test that asserts the slot holds `apple-speech`.

C22: guilty
- why: session.rs:205 checks `== Ok(0)`, so an `Err` from models.rs:449 goes on to `ready`, and session.rs:289 reads the same error as -1, so a model loaded against a saved "Right after each use" is never freed. That breaks P5's rule that a fallback must not contradict an explicit choice. The author concedes it, and the harm is memory only.
- next: in `preload`, treat a read error as "don't preload": `if models::unload_after(..).unwrap_or(0) == 0 { return; }`. A key press still loads the model when it's needed. Use a one-line test or skip the test at the builder's choice: the change is one token on an existing guard.

C40: guilty
- why: session.rs:1820-1823 drains once after `s.deleted("sortformer")`, so a preload that `deleted` queues has not run when the assertion reads the log. Mutation R3c (`if true {`) leaves the suite green at `172 passed`, and a second `drained(&s)` makes it fail at session.rs:1824. The author does not rebut it.
- next: add a second `drained(&s)` after `s.deleted("sortformer")`, as the first block does at session.rs:1810-1811. After the C21 fix, check that this case still holds: with the C21 fix as given, a delete under Never preloads the pick. Either the block saves a non-Never unload time first, or its assertion changes to "loads only the active pick", and the comment must say which.

### Escalations

None. No charge has `spec-change: yes`, and none is a security or compatibility charge.

### Remarks

- The C20 fix leaves one known limit: a `finish` that never returns still keeps that one dictation's `writing` count up, so `busy()` stays true. That was true before round 2 too. Bounding `Recording::finish` itself would remove it, but the charge doesn't ask for that.

## Retro

None. C22, the only guilty quality charge, is about a fallback that goes against a user's choice. That is precedent P5, not a style rule.
