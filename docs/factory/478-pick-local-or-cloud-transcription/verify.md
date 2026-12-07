---
proved: 85/85
failing: []
---

85/85 proved, as the builder ran them in round 9; the trial's Evidence checks them again. None failing. AC82's fault matrix was red on round 8's code (7 of 36 cells uploaded) and is green now.

## Round 9

Written by the builder at the round's code commit (`1144b13`). Rust tests 559 passed, 11 ignored; UI tests 434 passed; `pnpm gate` passed on the clean tree.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC82 | `meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails` (new) | round 8's code → red, "7 of 36 cells uploaded"; the setter → green | pass |
| AC83 | reading: `grep -n "stt::keep\|keep_pick_file\|pick_file(" src-tauri/src` | outside the tests: one `stt::keep`, one `keep_pick_file`, one `remove_file` of the pick file, all in `save_pick`; no `stt::keep(.., None)` | pass |
| AC84 | `meeting_session::tests::the_notes_say_when_a_failure_is_a_pick_that_cant_be_read` (new); `tests/meeting.spec.ts` "a failure because the pick can't be read offers Open, not Try again (AC84)" (new); "a failure says why and stays; Try again asks…" unchanged | UI test red before the pill change (Try again shown), green after | pass |
| AC85 | `…a_click_on_local_over_a_pick_file_that_cant_be_replaced_still_keeps_the_pick` (new); `…transcribe_again_that_cant_replace_another_meetings_pick_file_keeps_the_column_pick` | green | pass |
| AC26, AC55 | `…transcribe_locally_keeps_the_pick_and_transcribe_again_keeps_its_choice` (renamed), and the matrix | the pick after Transcribe again is its choice; a named Local model is stored with its name | pass |
| AC73, AC80 | `…transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_replaced`, `…_cant_replace_another_meetings_pick_file_…`, `…_cant_replace_the_file_writes_nothing_to_the_database`, `…_keeps_a_pick_this_build_cant_read` | error "Couldn't save this meeting's pick: "; file, column and memory as they were | pass |
| AC79 | `…the_database_refuses_keeps_an_unsaved_local_pick`, `…refuses_at_commit_keeps_…` | `again` goes on with the AC69 note (Q41 (a)); Try again sends nothing | pass |
| AC81 | `…a_try_again_racing_transcribe_again_uses_transcribe_agains_choice` (renamed) | the racing write-up uses Local; no new upload | pass |
| AC1–AC25, AC27–AC54, AC56–AC72, AC74–AC78 | Rounds 1 to 8's proofs | full runs green | pass |

## Round 8

Ran in the courtroom worktree at `4a03489` (code at `79e835e`; the round's diff `1c26763..79e835e`, `meeting_session.rs` only). Done-checks: `cargo test` run 3 times, 556 passed, 11 ignored, nothing hung (10 min limit, 8 to 23 s a run); run 1 failed only `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (ticket #499), runs 2 and 3 had 0 failed. Clippy `--all-targets` 14 distinct warning sites, none in `meeting.rs` or `meeting_session.rs`, as in round 7. No frontend file changed, so `pnpm check` and the UI tests weren't rerun. Every throwaway and mutation was restored with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC79 | `meeting_session::tests::transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick` (new, C81, C82); `…transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` | with round 7's `again` (no `held`, plain `tx.commit()?`) → red at meeting_session.rs:1997, "the pick stands, in the file and in memory". Restored → green | pass |
| AC71 | `meeting_session::tests::a_damaged_pick_file_does_not_block_transcribe_again` (new), and round 6's and 7's proofs | `?` in place of `.ok().flatten()` → red: `again` gave `Err("Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up. The file is damaged.")`, wanted `Ok(())`. Restored → green | pass |
| AC1–AC70, AC72–AC78, AC80, AC81 | Rounds 1 to 7's proofs | full runs green, but for #499's flake | pass |

Trial 7's charges, red on the old code and green now.

| Charge | Test or experiment | Round 7's code | Now |
|---|---|---|---|
| C81, C82 | `transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick` | red: no pick file and no pick in memory after `again` | green |
| C81, C82 | phase two's throwaway: `refuse` for `choose`, `no_stt_pick` dropped, a commit hook that turns every commit into a rollback, `again(Local)`, hook removed, `retry` | trial 7: file and memory gone, retry `(1, Some("Cloud"), None)` | `again=Err("constraint failed")`, file and memory kept, retry `(0, None, Some(Local { model: None }))` |

A put-back that fails, probed with a throwaway (untested by the build). The commit hook refused the commit and also made a folder where the pick file goes, so `keep_pick_file` failed with "Is a directory (os error 21)":

- The put-back writes the file first, logs its failure, and then puts the pick back in memory anyway. After `again`, memory held `Local { model: None }`.
- Try again in the same session: `(0, None, Some(Local { model: None }))`. Nothing was sent.
- After a relaunch with the folder still there, reading the pick fails as unreadable ("Couldn't open the file: Is a directory"), so the write-up fails and sends nothing.
- After a relaunch with the folder gone, the pick is lost: Try again gave `(1, Some("Cloud"), None)`. This needs three things: the commit refused, the file write refused too, and a relaunch before Try again. The log names it ("a relaunch loses it"), and a Local pick the database refuses at save has the same limit (`save_pick`). On a full disk, an `fs::write` that creates the file but can't write to it would leave an empty file, which reads as damaged and fails safely (reasoned, not run). No charge: every order of the two-store clear has a double failure like this, and this one loses nothing within the session.

Fakes against the real commands: no command was added or renamed this round.

Wiki: no wiki page changed this round. The fix keeps what `docs/wiki/product/stories/05-meeting-capture.md` already says (line 29): a Transcribe again that fails sends nothing and the pick stays.

## Round 7

Ran in the courtroom worktree at `121e14d` (code at `1c26763`; the round's diff `b3c5402..1c26763`, `meeting_session.rs` only). Done-checks: `cargo test` 554 passed, 0 failed, 11 ignored, nothing hung (10 min deadline, about 21 s a run); clippy `--all-targets` 14 distinct warning sites, none in `meeting.rs` or `meeting_session.rs`. No frontend file changed, so `pnpm check` and the UI tests weren't rerun. "Old code" is `b3c5402`'s `again` (the manual put-back) with the round's new tests. Every throwaway and mutation was restored with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC71 | `meeting_session::tests::a_pick_file_that_cant_be_opened_fails_the_write_up_as_an_unread_pick` (new, C78) | C78's mutation (`Err(_) => return Ok(None)` at meeting.rs:1023) → red: the meeting is written up as `done`, no failure. Restored → green | pass |
| AC80 | `…transcribe_again_that_cant_remove_the_file_keeps_the_column_pick_when_the_database_refuses_a_second_write` (new, C79); `…transcribe_again_that_cant_remove_the_file_keeps_a_pick_this_build_cant_read` (new, C80); `…transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` | old code → the two new tests red, the existing one green; now all three green | pass |
| AC1–AC70, AC72–AC79, AC81 | Rounds 1 to 6's proofs | full runs green | pass |

Trial 6's charges, red on the old code and green now.

| Charge | Test or experiment | Old code or mutation | Now |
|---|---|---|---|
| C78 | `a_pick_file_that_cant_be_opened_fails_the_write_up_as_an_unread_pick` | with the mutation, red: `[…, Notes(1, "done", 1.0, None), Recent, FollowUp(1)]`, no failed write-up | green: fails with `UNREAD_PICK` and "Couldn't open the file: ", 0 uploads |
| C79 | `…keeps_the_column_pick_when_the_database_refuses_a_second_write` | red: `(None, 2, Some("Cloud"))`, wanted `(Some(Local { model: None }), 1, None)` | green |
| C79 | phase two's throwaway, `no_restore` trigger, then `retry` | trial 6: `picked_after_again=None new_uploads=1 endpoint_of=Some("Cloud")` | `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)") picked_after_again=Some(Local { model: None }) new_uploads=0 endpoint_of=None picked_end=Some(Local { model: None })` |
| C80 | `…keeps_a_pick_this_build_cant_read` | red: `None`, wanted `Some("{\"kind\":\"future\"}")` | green |
| C80 | phase two's throwaway, raw values before `again` | trial 6: both `column_after=None` | `{"kind":"future"}` and `"not json"` both kept exactly, `again` Err |

The flaky test, `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`:

- In the full `cargo test`, it failed 3 of 10 runs on this job's code and 1 of 10 on `main` (`58d5030`). Each time the assertion was the same: `one clock refreshes, not two`, `left: 4, right: 3` (meeting_session.rs:1041; :813 on `main`).
- Alone, it passed 20 of 20 runs on an idle machine and 20 of 20 with 20 busy processes on 10 cores.
- This job didn't cause it. `git blame` dates the test to `2ab7b9a8` (2026-11-13), and `git log -L 58d5030..HEAD` finds no commit in this job that touches `clock`, `start`, `show_menu` or `Meetings::running`. Meeting ids come from `last_insert_rowid` and a stop deletes nothing, so two meetings never share an id and the first clock always stops.
- The test leaves a window of half a tick, 20 ms, between seeing the third menu and counting it. A busy full suite can let the next tick in. This job adds 48 tests, so the suite is busier, which may explain the higher rate.
- No charge: the flake comes from `main`. It's worth a ticket, because it can fail the gate on any branch.

Fakes against the real commands: no command was added or renamed this round.

Wiki: no wiki page changed this round. The fix keeps what `05-meeting-capture.md` already says: Transcribe again that can't remove the file keeps the pick.

## Round 6

Ran in the courtroom worktree at `d24dc64` (code at `b3c5402`; the round's diff `e90cda0..b3c5402`). Done-checks: `cargo test` 551 passed, 0 failed, 11 ignored, nothing hung (10 min deadline, 22 s); `pnpm check` 0 errors, 0 warnings; `pnpm test:unit` all pass; `pnpm test:ui` 433/433; clippy `--all-targets` 13 distinct warning sites, none in `meeting.rs` or `meeting_session.rs`. "Old code" is `fe107a0`: the round's new tests on top of `e90cda0`'s code, unchanged. Every throwaway and mutation was restored with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC76 | `meeting_session::tests::a_pick_the_database_refuses_is_kept_beside_the_recording_even_when_the_meeting_cant_be_read` (new); `…a_local_pick_saved_after_the_clock_stepped_back_is_still_used` | on `e90cda0`'s code → red at "the pick file is written" (no file when `started` can't be read). Now the file is written and, after a relaunch, `(0, None, Some(Local))`: nothing sent, no Endpoint, the Local pick kept | pass |
| AC80 | `meeting_session::tests::transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` (new) | on `e90cda0`'s code → red: `(1, None)`, wanted `(1, Some(Local))`; the column pick is gone after the failed Transcribe again | pass |
| AC81 | `meeting_session::tests::a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` (new) | on `e90cda0`'s code → red: `(Some(Endpoint { provider: 1, model: "whisper" }), false)`, wanted `(None, false)` | pass |
| AC71 | `meeting_session::tests::a_pick_file_that_cant_be_read_fails_the_write_up_with_words_that_point_to_transcribe_again` (now "The file is damaged."); `meetings.spec.ts` AC71 and AC77 tests; `exhibits/t6-meeting-stt-unreadable-page-*.png` | on `e90cda0`'s code → red (serde's text instead of the plain words). The I/O branch ("Couldn't open the file: …") has no test (C78); a throwaway with a folder in place of the file gave "Couldn't open the file: Is a directory (os error 21).", `unread_pick=true`, 0 uploads | pass |
| AC77 | `meetings.spec.ts` "Transcribe again opened from the Meetings list gives focus to the page's Transcribe again when it closes" (new, C73, C77), and round 5's proofs | with `e90cda0`'s `Meeting.svelte` → red on Escape (`Received: inactive`). Mouse and keyboard Cancel are checked in the same loop on the new code | pass |
| AC1–AC70, AC72–AC75, AC78, AC79 | Rounds 1 to 5's proofs | full runs green | pass |

Trial 5's blocking charges, red on the old code and green now.

| Charge | Test or experiment | `e90cda0` | Now |
|---|---|---|---|
| C69 | `a_pick_the_database_refuses_is_kept_beside_the_recording_even_when_the_meeting_cant_be_read` (trial 5's experiment, made a test) | red: no pick file | green: file written, after a relaunch `(0, None, Some(Local))` |
| C70 | `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` (trial 5's experiment, made a test) | red: `picked` after `again` is `None` | green: `again` fails with "Couldn't clear this meeting's pick: …", the column keeps Local, Try again sends nothing |
| C71 | `a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` | red: `Some(Endpoint)` | green: `None` |
| C71 | trial 5's experiment, throwaway: 200 ms sleep before the write-up takes the lock (on `e90cda0`, between the read and the lock), `retry` then `again(Local)` | red: `picked=Some(Endpoint { provider: 1, model: "whisper" })` | green: `picked=None`, 0 uploads |

Builder's notes:

- `a_stopped_meetings_clock_does_not_refresh_the_next_meeting`: 20 runs alone, 20 runs of the whole `meeting_session` module (63 tests) and one full run: all green. Not flaky in these runs.
- The I/O branch of the unread-pick message: untested. With `Err(_) => return Ok(None)` in its place (an unreadable file read as no pick, so the setting writes it up), all 180 `meeting` tests stay green. Filed as C78.
- A failed restore in `again` (the column takes `None`, then refuses the old pick under the same lock): only logs, untested. It needs the database to accept one write and refuse the next while the lock is held. No charge.

Fakes against the real commands: no command was added or renamed this round.

Wiki: `05-meeting-capture.md` changed this round and says each of the round's changes (the start from the recording, the plain-word reasons, the focus, the pick kept in the meeting and the file).

### Manual checklist

Not blocking any criterion. Round 5's checklist still applies.

## Round 5

Ran in the courtroom worktree at `159cf13` (code at `e90cda0`; the round's diff `1148050..e90cda0` without `docs/factory`). Done-checks: `cargo test` 548 passed, 0 failed, 11 ignored, nothing hung (10 min deadline); `pnpm check` 0 errors, 0 warnings; `pnpm test:unit` 66/66; `node --test tests/commands.node-test.mjs` 16/16; `node design/check-contrast.mjs` all pass; `pnpm test:ui` 432/432; clippy `--all-targets` 14 distinct warning sites, none on a line this job added (checked against `git diff -U0 58d5030..HEAD`). Rust mutations ran the named test (filter by name, 300 s deadline each); UI mutations ran the named spec. Every mutation was restored with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC76 | `meeting_session::tests::a_local_pick_saved_after_the_clock_stepped_back_is_still_used` | `file_pick` back to round 4's date rule (`!older(file, started)`) → red: `(1, Some("Cloud"), None)`, wanted `(0, None, Some(Local))`. The pick file holds `started` (asserted). Only while the database can read `started` when the pick is saved (T5E1) | pass |
| AC77 | `meetings.spec.ts` "on the Meetings list, a meeting whose pick can't be read offers Transcribe again, which opens its page with the dialog open"; `exhibits/t5-main-stt-unreadable-row-*.png`, `exhibits/t5-meeting-stt-redo-from-list-*.png` | the row's Transcribe again `{#if}` → `false` → red (Try again shows instead); `redoFirst && openRedo()` → `false && …` → red (no dialog) | pass |
| AC78 | `meeting::tests::playback_ignores_a_play_file_older_than_the_meeting` | `audio` back to `if out.exists()` → red (the old bytes are returned) | pass |
| AC79 | `meeting_session::tests::transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` | round 4's order in `again` (`drop_unsaved` before `keep(None)`) → red | pass |
| AC72 | `meeting::tests::a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why`, `meeting::tests::a_new_meeting_empties_the_folder_…`, `meeting::tests::kept_endpoint_answers_older_than_the_meeting_are_not_used`, `meeting_session::tests::a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id` | `if in_the_way` → `if false && in_the_way` → red (`Err("Couldn't create the recording: Operation not permitted (os error 1)")`, wanted the new sentence). The pick-file test now relies on `started`, not a backdated file; it stays green under round 4's date rule too, since the file really is older than the new meeting. Others: Round 4's proofs, green in the full run | pass |
| AC65, AC71 | `meeting_session::tests::a_database_error_reading_the_meeting_fails_with_its_reason_not_as_an_unreadable_pick`; `…a_pick_file_that_cant_be_read_fails_the_write_up_…` (now with the reason); `meeting::tests::a_failure_that_starts_with_the_unread_pick_marker_is_an_unread_pick_whatever_follows`; `meetings.spec.ts` AC71 test | the `started` error mapped to `UNREAD_PICK` (round 4's behaviour) → the first red; the list's `starts_with` back to round 4's whole-string match → the third red (`[]`, wanted `[1]`) | pass |
| AC75 | `meetings.spec.ts` "the main window asks for the launch notes only once it listens, …" (new, C50) | the getter called before the listeners are created → red. A weaker mutation, `Promise.all([])` in place of `Promise.all(un)`, stays green: the fake `listen` registers when called, not when its promise settles | pass |
| AC4, AC11 | `calls.spec.ts` badge tests (now also level, C52); `exhibits/t5-pill-stt-badge-*.png`, `exhibits/t5-pill-stt-onmac-badge-*.png` | `align-items: center` taken off `.acts.call` → both red (4 px off). Measured for the exhibits: the badge, Local and Whisper centres all at y=676, both badges, light and dark | pass |
| AC1–AC3, AC5–AC10, AC12–AC64, AC66–AC70, AC73, AC74 | Rounds 1 to 4's proofs | full runs green; AC73's test unchanged and green with the new order in `again` | pass |

Trial 4's blocking charges, red on the old code and green now. "Old code" is the round 4 line put back into today's file (the code was restructured, so the new tests don't compile on `1148050` as is); for C66/C67 and C68 the line put back is exactly round 4's.

| Charge | Test | Old (round 4's line) | Now |
|---|---|---|---|
| C48 | `a_local_pick_saved_after_the_clock_stepped_back_is_still_used` | red: `(1, Some("Cloud"), None)` | green |
| C51 | `a_database_error_reading_the_meeting_fails_with_its_reason_not_as_an_unreadable_pick` | red: the failure starts with `UNREAD_PICK` | green |
| C58 | `a_failure_that_starts_with_the_unread_pick_marker_is_an_unread_pick_whatever_follows` | red: `[]`, wanted `[1]` | green |
| C66, C67 | `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` | red: the pick file and memory gone after `again` fails | green |
| C68 (play) | `playback_ignores_a_play_file_older_than_the_meeting` | red: the old bytes play | green |
| C68 (track) | `a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why` | red: `Err("Couldn't create the recording: …")`; the start failed on round 4 too, now with the words AC72 asks for (Q31) | green |

Experiment (T5E1). The pick file now needs a database read (`started`) to be written. Default Endpoint "Cloud"; `stt_pick` refused by the `refuse` trigger and the `started` column renamed, so reading it fails too; Local clicked; then the column back, the trigger dropped, the meeting set back to `recorded`, relaunch, resume. Now: `file=false mem=true`, then `uploads=1 endpoint_of=Some("Cloud") picked=None`. Round 4 (`1148050`, both files): `file=true mem=true`, then `uploads=0 endpoint_of=None picked=Some(Local)`. By reading, Try again after a relaunch takes the same path: `With::Own`, no file, `stt::picked`, the setting.

Fakes against the real commands: no command was added or renamed this round. `Row.unread_pick` is now a required `boolean` in `meetings.ts`, and `Row` always sends it.

### Manual checklist

Not blocking any criterion.

1. Lock a leftover `mic.wav` of a deleted meeting (`chflags uchg`) in `Myna Dev/meetings/<next id>/`, start a meeting, and check the error "Couldn't start the recording: an older meeting's file is in the way". Run `chflags nouchg` afterwards.
2. On a meeting whose `stt_pick.json` holds `{`, click Transcribe again on the Meetings list row and check the meeting's page opens with the Transcribe again dialog; open the same meeting from its title and check the dialog doesn't open.
3. Round 4's checklist still applies; its step 3 (the badge level with the buttons) is now pinned by `calls.spec.ts`.

## Round 4

Ran in the courtroom worktree at `9717e60` (the diff `4f09c5c..HEAD` without `docs/factory`). Done-checks: `cargo test` 542 passed, 0 failed, 11 ignored, nothing hung (10 min deadline); `pnpm check` 0 errors, 0 warnings; `pnpm test:unit` 66/66; `pnpm test:ui` 430/430; `node design/check-contrast.mjs` all pass; `node --test tests/commands.node-test.mjs` 16/16; clippy `--all-targets` 14 distinct warning sites, none on a line this job added (checked against `git diff -U0 58d5030..HEAD`). Rust mutations ran the named test (filter by name, 300 s deadline each); UI mutations ran the named spec. Every mutation was restored with `git checkout`, and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC71 | `meeting_session::tests::a_pick_file_that_cant_be_read_fails_the_write_up_with_words_that_point_to_transcribe_again`; `meetings.spec.ts` "a meeting whose pick can't be read says to use Transcribe again…"; `exhibits/meeting-stt-unreadable-v2-*.png`, `exhibits/main-stt-unreadable-row-v2-*.png` | `write_up` back to `Err(e) => Err(e)` → red; `Row.unread_pick` always false → red; the page's `{#if page.unread_pick}` → `false` → UI red (Try again shows); the list's `&& !m.unread_pick` removed → UI red | pass |
| AC72 | `meeting::tests::a_new_meeting_empties_the_folder_a_deleted_meeting_with_its_id_left`, `meeting::tests::kept_endpoint_answers_older_than_the_meeting_are_not_used`, `meeting_session::tests::a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id` | `start` emptying nothing (`.take(0)`) → the first red; the `endpoint.json` age check off → the second red (1 upload, wanted 2); the `stt_pick.json` age check off → the third red (`Some("Cloud")`, the old Endpoint pick) | pass |
| AC73 | `meeting_session::tests::transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_removed` | `again` swallowing `drop_unsaved`'s error → red | pass |
| AC74 | `meeting_session::tests::delete_and_clear_all_forget_the_unsaved_pick_of_exactly_the_meetings_they_deleted` | round 3's `retain` against `unfinished()` → red (`(2, Some("Cloud"))`, wanted `(1, None)`). The trigger forces the state; a real start in Delete's window does the same (experiment below) | pass |
| AC75 | `meeting_session::tests::a_launch_write_ups_unsaved_note_is_there_for_the_page_until_the_write_up_ends`; `meetings.spec.ts` "a note a launch said before the main window listened…"; `exhibits/meeting-stt-unsaved-on-open-*.png` | the note not put in `notes` → red; not taken out when the write-up ends → red; the page ignoring the getter's answer → UI red; round 3's `main/+page.svelte` → UI red. Reading the notes before the listeners are in place stays green (T4E3) | pass |
| AC65 | `meeting_session::tests::a_pick_that_cant_be_read_fails_try_again_and_launch_and_sends_nothing` | `stt::picked` errors read as no pick → red; green in the full run with `unsaved` now querying `started` | pass |
| AC67, AC69 | `meeting_session::tests::an_unsaved_local_pick_holds_…`, `…a_pick_that_cant_be_saved_still_decides_…`, `meetings.spec.ts` "while the pill asks…" | green in the full runs; `save_pick`'s success path changed only to log `drop_unsaved`'s error | pass |
| AC68 | `meeting_session::tests::an_unsaved_pick_is_kept_beside_the_recording_and_a_launch_uses_it` | the meeting's own pick file always read as older → red (`(1, Some("Cloud"), None)`). Holds only while the clock doesn't step back past the meeting's start (T4E1) | pass |
| AC70 | `meeting_session::tests::give_way_tells_the_pill_under_the_pending_lock_so_a_newer_question_stays` (now signals instead of sleeping, C45) | `give_way` telling the pill after it lets go of the lock → red 3 times out of 3 | pass |
| AC62 | `meetings.spec.ts` "while the pill asks…" (clock paused, C35) | list shown 2 s high → red ("· 12 s"); page shown 2 s high → red ("· 9 s", wanted "· 7 s"). Trial 3's T3E1 is fixed | pass |
| AC4, AC11 | `calls.spec.ts` badge tests; `exhibits/pill-stt-onmac-badge-v2-*.png` | the fill back on the neutral badge → red (`rgba(255, 255, 255, 0.14)`). Measured on the page: no fill, `rgb(245, 245, 247)` at 11 px, 600, on `rgba(28, 28, 30, 0.74)`: 6.62:1 over a white desktop, 16.80:1 over black, the same in both themes | pass |
| AC12, AC63 | `meeting_session::tests::picking_local_while_the_setting_is_the_endpoint_…`, `…a_call_offer_ends_the_question_…` | green in the full run and 5 module runs; code under them unchanged this round | pass |
| AC1–AC3, AC5–AC10, AC42, AC43 | Round 1 and 2 proofs (`calls.spec.ts`, `pill.spec.ts`, `meeting_session::tests`) | unchanged code; full runs green | pass |
| AC13–AC26, AC44, AC45 | Round 1 and 2 proofs (`meeting_session::tests`); AC21 by reading | unchanged code; full runs green | pass |
| AC46–AC55 | Round 1 to 3 proofs (`meeting_session::tests`) | full runs green. AC49 and AC54 keep the Endpoint's chunks: the meeting's own `endpoint.json` read as older → 4 `meeting::tests` red (experiment (c)) | pass |
| AC27–AC36, AC56–AC58 | Round 1 and 2 proofs (`stt::tests`, `storage::tests`); AC36 by reading | no storage code changed this round; `migrations_only_add` green | pass |
| AC37–AC40, AC59–AC61 | Round 1 to 3 proofs (`meeting-stt.spec.ts`, exhibits) | unchanged code; full UI run green | pass |
| AC66 | reading: `CODE_STANDARDS.md` R4 (Round 2) | unchanged | pass |
| AC41 | reading: `README.md` (unchanged); `05-meeting-capture.md` gains Q26, Q27 and the round's fixes in the page format; `03-models.md` unchanged and still true | read against `context.md` *Wiki pages* and the code | pass |

Trial 3's blocking charges, red on the old code and green now. Throwaway tests in `meeting_session::tests`, removed afterwards; the old code is `meeting.rs`, `meeting_session.rs` and `lib.rs` from `4f09c5c`.

| Charge | Experiment | Old (`4f09c5c`) | Now |
|---|---|---|---|
| C42 | default Local; meeting 1's Endpoint pick refused, so it sits in `stt_pick.json`; the file locked with `chflags uchg` (mtime not changed); Delete; a new meeting through the real `start`/`stop` takes id 1; nobody picks | `endpoint_of=Some("Cloud") picked=Some(Endpoint{..})`: the old pick wrote up the new meeting | `endpoint_of=None picked=None`, file still there: the default, Local |
| C43 | same pick, file locked; Transcribe again with Local while the Local model fails; then Try again; then a launch | `again=Ok`, `retry=Ok`, ends `endpoint_of=Some("Cloud")`: the pick Transcribe again cleared came back | `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)")`, `retry=Err("That meeting isn't waiting to be tried again.")`: nothing changed; the launch uses the pick that still stands |
| C44 | a 400 ms sleep put into `Meetings::delete` after it removes the folders; a real `start` lands in it and takes the deleted id; nobody picks | unsaved keys after Delete `[1]`; uploads 1 → 2, `endpoint_of=Some("Cloud")` | unsaved keys `[]`; uploads 1 → 1, `endpoint_of=None` |
| C37 | `meetings.spec.ts` AC75 test against round 3's `main/+page.svelte` | red: the note isn't found; `git grep meeting_stt_unsaved 4f09c5c` finds nothing | green |

C44's trigger is a fair stand-in: its row lands inside Delete's transaction, where a real start can't (Delete holds the database lock to the commit), but the state `retain` sees is the same as after a real start in the window after the commit, and the real start above goes red on the old code too.

Experiments:

- (a) Clock steps back. Default Endpoint, Local clicked, the pick refused, a relaunch with `stt_pick.json` set 120 s before the meeting's `started`: uploads 0 → 1, `endpoint_of=Some("Cloud")`. Not set back: 0 → 0, Local. The old code: 0 → 0 both ways. T4E1.
- (b) What `start` empties: only `meetings/<id>/`, where `id` is the row it just inserted. That id can't belong to a live row (the insert would fail), so `start` never removes a live meeting's files. But Delete, which removes folders after its commit, does: with a 400 ms sleep put before Delete's folder removal and a real `start` in it, the new meeting's `mic.wav` is there before the removal, gone after it and after the stop, and the row stays `recorded`. Same result on `4f09c5c`; the code is the same at `58d5030`. T4E2.
- (c) A meeting's own `endpoint.json` is still used: with it read as older, `meeting::tests` `a_failing_chunk_is_retried_…`, `an_error_of_the_local_model_keeps_…`, `transcribe_locally_keeps_what_the_endpoint_did_…`, `a_retry_sends_only_the_failed_chunk_…` and `kept_endpoint_answers_older_than_the_meeting_are_not_used` go red. In C43 above, a launch after the Endpoint did its chunk sent nothing more. Nothing in the app writes `meeting.started` after `start`.

Fakes against the real commands: `meeting_stt_unsaved` takes no argument and returns `HashMap<i64, String>`, which serde sends as `{"4": "…"}`; the fake returns `{4: "…"}`, the same JSON object, and the page reads keys with `+id`. `Row.unread_pick` is a plain `bool` on `Row` and reaches `meeting_page` through `#[serde(flatten)]`; the fakes set `unread_pick: true` on the meeting.

Note: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` went red in 2 of 5 module runs, the same timing test Round 3 described.

### Manual checklist

Not blocking any criterion.

1. Lock a meeting's `stt_pick.json` with `chflags uchg`, then use Transcribe again on it. Check the page shows "Couldn't clear this meeting's pick: …" and nothing starts. Run `chflags nouchg` on the file afterwards.
2. Make a meeting's pick unreadable (write `{` into its `stt_pick.json` while it's `recorded`), relaunch, and check the page says "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up." with Transcribe again, and the list shows no Try again.
3. With the pill over a white window and an on-device Endpoint saved, check "Stays on this Mac" reads clearly with no fill, and sits level with the buttons beside it.
4. Steps 1 and 2 of Round 3's checklist still apply.

## Round 3

Ran in the courtroom worktree at `4f09c5c`. Done-checks: `cargo test` 536 passed, 0 failed, 11 ignored, nothing hung; `pnpm check` 0 errors, 0 warnings; `pnpm test:unit` 66/66; `pnpm test:ui` 428/428; `node design/check-contrast.mjs` all pass; clippy `--all-targets` has no warning on a line this job added (the ones in `lib.rs`, `ai.rs` and `voice.rs` come from commits before `58d5030`). Rust mutations used the filter `meeting_session::` (53 tests); UI mutations ran the spec named. Every mutation was restored with `git checkout`, and the tree was clean afterwards. Rows not listed here carry Round 2's proof; the full runs above keep them green.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC12 | `meeting_session::tests::picking_local_while_the_setting_is_the_endpoint_…`, `…a_pick_that_cant_be_saved_still_decides_the_write_up_…` | `end` no longer telling the pill → the first red; the note's old wording → the second red | pass |
| AC37 | reading: `lib.rs:370` `meeting_stt_offered`, registered in `generate_handler!`; `MeetingStt.svelte:44` and the `meeting-stt.spec.ts` fake use the same name; `git grep meeting_stt_endpoint_get` outside the pack finds nothing | the rename reached every caller; `meeting-stt.spec.ts` green | pass |
| AC51, AC53 | `meeting_session::tests::a_picked_endpoint_that_is_gone_fails_…`, `…try_again_uses_the_meetings_pick_…`, `…at_launch_nothing_is_asked_…` | `write_up` skipping `stt::picked` when there is no unsaved pick → all three red | pass |
| AC62 | `meetings.spec.ts` "while the pill asks Local or the Endpoint, …"; `exhibits/main-stt-countdown-aria-*.png`, `exhibits/meeting-stt-countdown-aria-*.png` | the list and the page still say "Waiting for your pick on the pill · N s" and count down. The seconds aren't pinned: list and page shown 2 s high still pass (T3E1). `left` one second high → `calls.spec.ts` red | pass |
| AC63 | `meeting_session::tests::a_call_offer_ends_the_question_and_the_default_writes_the_meeting_up` | `end` no longer telling the pill → red | pass |
| AC64 | `meeting_session::tests::a_pick_that_cant_be_saved_still_decides_the_write_up_and_the_page_is_told`, `meetings.spec.ts` (same test as AC62) | the note's old wording → red; the page's note kept after the write-up → UI test red | pass |
| AC65 | `meeting_session::tests::a_pick_that_cant_be_read_fails_try_again_and_launch_and_sends_nothing`, `…an_unsaved_pick_is_kept_beside_the_recording_and_a_launch_uses_it` | `write_up` skipping `stt::picked` → the first red; an unreadable `stt_pick.json` read as no pick → the second red | pass |
| AC67 | `meeting_session::tests::an_unsaved_local_pick_holds_on_try_again_and_is_saved_once_the_database_works` | `write_up` back to `stt::picked` only (trial 2's behaviour) → red; no saving again on the write-up → red; the file left behind → red | pass |
| AC68 | `meeting_session::tests::an_unsaved_pick_is_kept_beside_the_recording_and_a_launch_uses_it` | file not written → red; file ignored → red; file not removed → red; old `write_up` → red | pass |
| AC69 | `meeting_session::tests::a_pick_that_cant_be_saved_…` (Local and Cloud wordings), `…an_unsaved_local_pick_holds_…`, `meetings.spec.ts` (same test as AC62); `exhibits/meeting-stt-unsaved-running-*.png`, `exhibits/meeting-stt-unsaved-ended-*.png` | the old wording → both Rust tests red; `delete unsaved[id]` removed from the main window → UI test red | pass |
| AC70 | `meeting_session::tests::give_way_tells_the_pill_under_the_pending_lock_so_a_newer_question_stays` | `give_way` back to emitting after the lock (trial 2's code) → red; green 5 times out of 5 restored | pass |

Trial 2's fixes, run as experiments (a throwaway test, removed afterwards; default on Endpoint, Local clicked, `stt_pick` refused):

- C18/C19, Try again after the database works again: old `write_up` → `bodies=1 endpoint=Some("Cloud") picked=None`; now → `bodies=0 endpoint=None picked=Some(Local)`.
- C18/C19, launch in the same session: old → `bodies=1 endpoint=Some("Cloud")`; now → `bodies=0 picked=Some(Local)`.
- C18/C19, relaunch where only `stt_pick.json` survives: old → `bodies=1 endpoint=Some("Cloud") file_after=true`; now → `bodies=0 picked=Some(Local) file_after=false`.
- C22: `ask(None)` slowed 200 ms in `give_way` while meeting 2 stops: the old code → AC70 test red; now the last ask is meeting 2's and `pending` is meeting 2.
- `stt_pick.json` there but unreadable: a directory → failed, "Couldn't read the meeting's pick: Is a directory (os error 21)", `bodies=0`; mode `000` → failed, "Permission denied (os error 13)", `bodies=0`; `{` → failed (in the AC68 test).
- The file goes once the database takes the pick (`file_after=false` above), and Delete removes it: `file before=true after=false memory_empty=true`.

Exhibits: the pill's "Stays on this Mac" badge (`exhibits/pill-stt-onmac-badge-*.png`) measures 4.64:1 over a white desktop and 11.16:1 over black, `--hud-fg` on `--hud-fill`, 11 px at 600, the same in both themes. The countdown markup on the list and the page is `Waiting for your pick on the pill <span aria-hidden="true">· 8 s</span>`.

Note: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` went red 5 times in 19 runs of the module, 1 of them on clean code with nothing else running. The test is older than the job and unchanged by it; it sleeps on a 40 ms tick.

### Manual checklist

Not blocking any criterion.

1. With VoiceOver on, stop a meeting with an Endpoint saved, with the main window on the Meetings list and then on the meeting's page. Check "Waiting for your pick on the pill" is spoken once, not once a second.
2. With the pill over a white window, an on-device Endpoint saved (a local Whisper server), check "Stays on this Mac" on the pill reads clearly.
3. Steps 1 to 3 of Round 2's checklist still apply.

## Round 2

Ran in the courtroom worktree at `3c13d37`. Done-checks: `cargo test` 532 passed, 0 failed, 11 ignored, nothing hung; `pnpm check` 0 errors, 0 warnings; `pnpm test:unit` 66/66; `node design/check-contrast.mjs` all pass; clippy `--all-targets` has no warning on a line this job added (the three in `ai.rs` and `lib.rs` are from commits before `58d5030`); `pnpm test:ui` 426 passed and 1 failed, `meeting.spec.ts` "the recording pill shows Recording…", which passed 3 times out of 3 alone and doesn't involve the choice. Rust mutations used the filter `meeting_session:: stt::` (59 tests); UI mutations ran the one spec named. Every mutation was restored with `git checkout`, and the tree was clean afterwards. Rows not listed here carry Round 1's proof; the full runs above keep them green.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC4 | `calls.spec.ts` "the off-device badge on the pill uses the HUD caution tokens…" and the Round 1 tests | badge back to the old literal colours → red; green restored | pass |
| AC11 | `exhibits/pill-stt-badge-{light,dark}.png` | screenshots of the choice with the Endpoint as default; badge text 4.78:1 over a white desktop, 10.47:1 dark (measured on the PNGs) | pass |
| AC12 | `meeting_session::tests::picking_local_while_the_setting_is_the_endpoint_sends_nothing_and_keeps_the_pick`, `…a_pick_that_cant_be_saved_still_decides_the_write_up_and_the_page_is_told` | a Local click built as an Endpoint pick → both red; `choose` passing `With::Own` → the second red | pass |
| AC13 | `meeting_session::tests::picking_the_endpoint_while_the_setting_is_local_uses_it_this_once` | an Endpoint click built as Local → red | pass |
| AC19 | `meeting_session::tests::a_picked_endpoint_that_cant_be_used_fails_with_why_and_offers_try_again` | a pick that can't resolve falls back to the setting → red | pass |
| AC24 | `meeting_session::tests::a_stop_with_nothing_recording_or_whose_save_fails_asks_nothing` (saved Endpoint, default Endpoint) | `stop` asking with nothing recording → red; `stop` asking after a failed save → red | pass |
| AC31 | `stt::tests::meeting_stt_endpoint_holds_an_endpoint_only_while_it_is_the_setting_whatever_the_order` | `use_local` no longer writing `meeting_stt_endpoint` to `local` → red (with `local_keeps_…` and `the_setting_is_the_local_model_…`) | pass |
| AC37 | reading: `lib.rs` `meeting_stt_endpoint_get` registered in `generate_handler!`; `MeetingStt.svelte` and the `meeting-stt.spec.ts` fake call the same name | the rename from `meeting_stt_saved` reached every caller; `meeting-stt.spec.ts` green | pass |
| AC40 | `exhibits/settings-meeting-stt-local-offdevice-badge-{light,dark}.png` | screenshots: default Local, OpenRouter saved, the Endpoint row carries "Sends audio off this Mac", Remove is `btn quiet sm` | pass |
| AC42, AC43 | `calls.spec.ts` "another meeting's progress leaves the question showing…" | the choice ranked above a recording → the question test and the AC63 test red; the whole spec green restored | pass |
| AC48, AC49, AC50, AC52 | `meeting_session::tests::try_again_uses_the_meetings_pick_and_without_one_the_setting`, `…at_launch_nothing_is_asked_and_each_meeting_is_written_up_with_its_pick_else_the_setting` | no pick treated as Local in `write_up` → both red | pass |
| AC51 | `meeting_session::tests::a_picked_endpoint_that_is_gone_fails_try_again_and_launch_without_falling_back` | a pick that can't resolve falls back to the setting → red | pass |
| AC53 | `stt::tests::a_meetings_pick_is_kept_as_the_page_sends_it_and_a_bad_one_is_no_pick`, `meeting_session::tests::try_again_uses_the_meetings_pick…` | a read error turned into no pick → the first red; no pick treated as Local → the second red | pass |
| AC61 | `meeting-stt.spec.ts` "Remove shows only while an Endpoint is saved…", "the Endpoint row carries the HostPill whenever one is saved…; Remove is quiet" | Endpoint row HostPill removed → red; spec green | pass |
| AC62 | `meetings.spec.ts` "while the pill asks Local or the Endpoint, the list and the page say it's waiting…"; `exhibits/main-stt-waiting-list-*.png`, `exhibits/meeting-stt-waiting-*.png` | list card back to "Writing up…" → red; page back to "Writing up…" → red; no refresh on `meeting-stt-ask` → red | pass |
| AC63 | `meeting_session::tests::a_call_offer_ends_the_question_and_the_default_writes_the_meeting_up`, `calls.spec.ts` "a call detected while the question shows wins…"; `exhibits/pill-stt-call-during-choice-*.png` | `give_way` a no-op → Rust test red; pill ranking reverted (choice above the offer) → UI test red | pass |
| AC64 | `meeting_session::tests::a_pick_that_cant_be_saved_still_decides_the_write_up_and_the_page_is_told`, `meetings.spec.ts` (same test as AC62); `exhibits/meeting-stt-unsaved-*.png` | `choose` passing `With::Own` → red, `bodies=1` (trial 1's C1 behaviour); the page's `unsaved` line removed → UI test red | pass |
| AC65 | `meeting_session::tests::a_pick_that_cant_be_read_fails_try_again_and_launch_and_sends_nothing`, `stt::tests::a_meetings_pick_is_kept_…` | `picked` turning a read error into no pick (`.ok()`) → both red; falling back to the setting on an unusable pick → red | pass |
| AC66 | reading: `CODE_STANDARDS.md` R4 | says command names are snake_case with the domain first, and the last part need not be a verb | pass |

Note: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` went red once, in the `With::Own` mutation run while Playwright ran in parallel. It passed 5 times out of 5 alone, as in Round 1's note.

### Manual checklist

Not blocking any criterion; the real pill and main window were never seen together.

1. With an Endpoint saved, stop a meeting from the main window's live card. Check the Meetings list shows "Waiting for your pick on the pill · N s" counting down, and the meeting's page says the same.
2. While the pill asks, join a call (Meet or Teams). Check the pill switches to the call's Start notes at once, and the stopped meeting starts writing up with the default.
3. With the pill on Liquid Glass over a white window, check "Sends audio off this Mac" on the pill reads clearly.
4. Steps 1 to 5 of Round 1's checklist still apply.

## Round 1

Rust mutations ran in the courtroom worktree with the filter `stt:: meeting_session:: storage:: ai::tests::a_passing_test ai::tests::stt_test` (69 tests, baseline green); UI mutations ran `tests/calls.spec.ts` and `tests/meeting-stt.spec.ts` (22 tests, baseline green). Each mutation was restored with `git checkout` and the tree was clean afterwards.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `calls.spec.ts` "the question after a stop: Transcribe, Local, the provider and 10 s…" | "Transcribe:" renamed → red, restored → green | pass |
| AC2 | same test | Local's aria-label `Local, default` removed → red | pass |
| AC3 | `calls.spec.ts` "the default on the Endpoint highlights the provider…" | provider's `class:primary` inverted → red | pass |
| AC4 | same two tests | HostPill removed from the choice → red | pass |
| AC5 | `calls.spec.ts` "the question after a stop…" | `Math.max(0, …)` removed → red at `0 s` | pass |
| AC6 | `calls.spec.ts` "a pick calls the backend once…" | `choice = null` removed from `choose` → red | pass |
| AC7 | same test | `endpoint` arg forced to false → red | pass |
| AC8 | `calls.spec.ts` "the question shows with Show the recording pill off…" | choice gated on `showPill` → red | pass |
| AC9 | same test | `.act.name` ellipsis rule removed → red | pass |
| AC10 | `meeting_session::tests::with_a_saved_endpoint_a_stop_saves_the_meeting_then_asks…` | stop never asks (writes up at once) → red | pass |
| AC11 | `exhibits/pill-stt-choice-local-{dark,light}.png`, `exhibits/pill-stt-choice-endpoint-{dark,light}.png` | screenshots of the stated states | pass |
| AC12 | `meeting_session::tests::picking_local_while_the_setting_is_the_endpoint_sends_nothing…` | Local pick stored as Endpoint → red; `write_up` ignoring the pick → red | pass |
| AC13 | `meeting_session::tests::picking_the_endpoint_while_the_setting_is_local_uses_it_this_once` | Endpoint pick stored as Local → red | pass |
| AC14 | `meeting_session::tests::when_nobody_picks_the_setting_writes_the_meeting_up…` | countdown keeps an Endpoint pick → red | pass |
| AC15 | same test | countdown writes up with Local → red | pass |
| AC16 | `meeting_session::tests::a_pick_and_the_end_of_the_countdown_start_one_write_up…` | countdown writes up even after a pick → red | pass |
| AC17 | same test | a late pick writes up and returns Ok → red | pass |
| AC18 | `meeting_session::tests::with_a_saved_endpoint_a_stop_saves_the_meeting_then_asks…` | stop never asks → red | pass |
| AC19 | `meeting_session::tests::a_picked_endpoint_that_cant_be_used_fails_with_why…` | a pick that can't resolve falls back to the default → red (tested with the provider removed, not a missing Keychain key) | pass |
| AC20 | `meeting_session::tests::a_second_stop_writes_up_the_meeting_still_asked_about…` | the earlier pending meeting not written up → red | pass |
| AC21 | reading: `meeting_session.rs:172` `stop`; `lib.rs:770` (notes off), `lib.rs:1060` (call-ended countdown), `lib.rs:1091` (Stop now / `call_stop`), `lib.rs:1412` (`toggle`: shortcut, menu, Meetings list, pill), `lib.rs:1818` (quit) | `meetings.stop()` is called only in `MeetingSession::stop`; every path goes through it and none calls `write_up` | pass |
| AC22 | `meeting_session::tests::with_no_usable_saved_endpoint_nothing_is_asked` | an ask sent with no offer → red | pass |
| AC23 | same test, and `stt::tests::a_saved_endpoint_that_doesnt_parse_or_lost_its_provider_is_none` | an ask sent with no offer → red; `remove` keeping the offer → red | pass |
| AC24 | `meeting_session::tests::stop_with_nothing_recording_still_sends_the_idle_state` | no test for a failed save; nothing-recording test has no saved Endpoint | fail |
| AC25 | `meeting_session::tests::at_launch_nothing_is_asked_and_each_meeting_is_written_up…` | `resume` asks (`offer`) → red | pass |
| AC26 | `meeting_session::tests::transcribe_locally_keeps_the_pick_and_transcribe_again_clears_it`, `…transcribe_again_runs_a_written_up_meeting_through_the_pick…` | `again` keeping the pick → red; migration dropped → red | pass |
| AC27 | `stt::tests::an_older_builds_endpoint_is_the_setting_and_the_saved_endpoint…` | `offer` ignoring `meeting_stt_endpoint` → red | pass |
| AC28 | `stt::tests::local_keeps_the_endpoint_for_the_pill_and_endpoint_brings_it_back` | `use_local` not copying to `meeting_stt_offer` → red | pass |
| AC29 | same test | `use_endpoint` not writing `meeting_stt_endpoint` → red | pass |
| AC30 | same test | `use_endpoint` not refusing → red | pass |
| AC31 | `stt::tests::meeting_stt_endpoint_holds_an_endpoint_only_while_it_is_the_setting_whatever_the_order` | stays green when `use_local` leaves `meeting_stt_endpoint` in place, and when `stt_test(…, false)` writes it: the check compares the key with `saved()`, which reads that same key | fail |
| AC32 | `stt::tests::an_older_builds_endpoint_is_the_setting_and_the_saved_endpoint…` | `offer` preferring `meeting_stt_offer` → red | pass |
| AC33 | `stt::tests::a_removed_provider_takes_its_saved_endpoint_with_it…` | `ai::remove` keeping `meeting_stt_offer` → red | pass |
| AC34 | `stt::tests::a_saved_endpoint_that_doesnt_parse_or_lost_its_provider_is_none`, `meeting_session::tests::with_no_usable_saved_endpoint_nothing_is_asked` | an ask sent with no offer → red | pass |
| AC35 | `storage::tests::migrations_only_add` (unedited in the diff) and the one new step `ALTER TABLE meeting ADD COLUMN stt_pick TEXT;` | green; the step dropped → 13 tests red | pass |
| AC36 | reading: `git diff 58d5030..HEAD -- src-tauri/src` | no key, Keychain name or saved type removed or renamed; `meeting_stt_get` and `stt::saved` unchanged; `save_endpoint` writes the same `{"provider","model"}` JSON `feature_set` wrote | pass |
| AC37 | `meeting-stt.spec.ts` "the default on Local and a saved Endpoint: both show" | `meeting_stt_saved` result ignored → red | pass |
| AC38 | `meeting-stt.spec.ts` "back to Local model saves at once and keeps the Endpoint…" | `meeting_stt_endpoint` not invoked → red | pass |
| AC39 | `meeting-stt.spec.ts` "choosing Endpoint with none saved stays the Local model…" | `if (!kept) return` removed → red | pass |
| AC40 | `exhibits/settings-meeting-stt-local-saved-{dark,light}.png` | screenshots of the stated state | pass |
| AC41 | reading: `README.md` line 25; `docs/wiki/product/stories/05-meeting-capture.md` and `03-models.md` diffs | README says the pill asks Local or cloud; both pages carry every item `context.md` *Wiki pages* lists, in *What works* / *Requirements* / *Decisions* form, with links that resolve | pass |
| AC42 | `calls.spec.ts` "another meeting's progress leaves the question showing…" | any meeting's progress clears the choice → red | pass |
| AC43 | same test | a new recording leaves the choice → red | pass |
| AC44 | `meeting_session::tests::a_pick_uses_the_endpoint_the_pill_named…` | the pick reads the current `meeting_stt_offer` → red | pass |
| AC45 | `meeting_session::tests::with_no_usable_saved_endpoint_nothing_is_asked` | Not set no longer stops the ask → red | pass |
| AC46 | `stt::tests::a_meetings_pick_is_kept_as_the_page_sends_it…`, `meeting_session::tests::picking_local_…`, `picking_the_endpoint_…` | the `{"kind":"local"}` literal removed → red | pass |
| AC47 | `meeting_session::tests::when_nobody_picks_the_setting_writes_the_meeting_up_and_no_pick_is_kept` | countdown keeps a pick → red | pass |
| AC48 | `meeting_session::tests::try_again_uses_the_meetings_pick_and_without_one_the_setting` | `write_up` ignoring the pick → red | pass |
| AC49 | same test | `write_up` ignoring the pick → red (the kept-chunks half rests on the existing `keep_done` path, not asserted here) | pass |
| AC50 | `meeting_session::tests::at_launch_nothing_is_asked_and_each_meeting_is_written_up…` | `write_up` ignoring the pick → red; `resume` asking → red | pass |
| AC51 | `meeting_session::tests::a_picked_endpoint_that_is_gone_fails_try_again_and_launch_without_falling_back` | a pick that can't resolve falls back → red (provider removed; the missing-key half not tested) | pass |
| AC52 | `meeting_session::tests::try_again_uses_the_meetings_pick_and_without_one_the_setting` | no pick treated as Local → red | pass |
| AC53 | same test, and `stt::tests::a_meetings_pick_is_kept_as_the_page_sends_it_and_a_bad_one_is_no_pick` | no pick treated as Local → red | pass |
| AC54 | `meeting_session::tests::transcribe_locally_keeps_the_pick_and_transcribe_again_clears_it` | `retry_local` clearing the pick → red | pass |
| AC55 | same test, and `at_launch_…` | `again` keeping the pick → red | pass |
| AC56 | `storage::tests::meetings_from_before_the_pick_column_have_no_pick_and_an_older_insert_still_works` | the migration step dropped → red | pass |
| AC57 | `ai::tests::a_passing_test_saves_the_endpoint_for_the_pill_and_as_the_setting_only_when_asked` | `stt_test` always writing `meeting_stt_endpoint` → red | pass |
| AC58 | `stt::tests::forget_deletes_both_keys_and_with_nothing_saved_does_nothing` | `forget` leaving `meeting_stt_offer` → red | pass |
| AC59 | `meeting-stt.spec.ts` "Models: Transcribe with comes first…", "with no provider that takes audio, there is no Endpoint row" | row gated on `endpoint` again → red | pass |
| AC60 | `meeting-stt.spec.ts` "a Test that passes with Transcribe with on Local model saves it for the pill only", "an OpenRouter model is picked only once it passes Test…" | `asDefault` forced true → red | pass |
| AC61 | `meeting-stt.spec.ts` "Remove shows only while an Endpoint is saved…" | Remove always shown → red; Remove leaving the saved Endpoint → red | pass |

Note: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, which this job doesn't change, went red in 5 of 27 mutation runs that don't touch it (M1, M2, M5, M18, M25), under a parallel Playwright load. It passed on the baseline.

### Manual checklist

Not blocking any criterion; the real pill window was never seen.

1. With an Endpoint saved and Transcribe with on Local model, start a meeting and stop it from the menu bar.
2. Check the pill shows `Transcribe: [Local] [<provider>] · 10 s` and counts down, on Liquid Glass and on the plain style.
3. Click the provider's button; check the pill moves to "Writing up your notes…" and the meeting page names the Endpoint.
4. Record again and let the countdown run out with no click; check the meeting is written up locally.
5. Turn Show the recording pill off, record and stop; check the question still shows.
6. With an Endpoint saved, stop a meeting from the main window's live card; check whether the Meetings list shows anything for that meeting during the 10 s (C6).
7. With the pill on Liquid Glass over a white window, check that the "Sends audio off this Mac" badge and "· N s" are readable (C12).
8. While the question shows, join a call (Meet or Teams); check the call offer appears once the question ends (C10).
