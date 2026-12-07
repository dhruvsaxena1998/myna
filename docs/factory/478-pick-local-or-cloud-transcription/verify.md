---
proved: 59/61
failing: [AC24, AC31]
---

59/61 proved

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC24 | `meeting_session::tests::stop_with_nothing_recording_still_sends_the_idle_state` (nothing recording, no saved Endpoint) | no test for a stop whose save fails; the nothing-recording test has no saved Endpoint, so it can't go red on this criterion | fail |
| AC31 | `stt::tests::meeting_stt_endpoint_holds_an_endpoint_only_while_it_is_the_setting_whatever_the_order` | doesn't bite: with `use_local` no longer deleting `meeting_stt_endpoint`, it stays green (only `local_keeps_…` goes red) | fail |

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
