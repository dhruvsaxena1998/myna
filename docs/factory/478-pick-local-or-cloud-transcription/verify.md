---
proved: 70/70
failing: []
---

70/70 proved. None failing. Trial 2's blocking charges C18/C19 and C22 now have tests that go red on the old behaviour. One quality charge: the AC62 test doesn't pin the seconds shown (T3E1).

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
