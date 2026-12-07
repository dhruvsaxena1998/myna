---
tier: high
blocking: [C1, C2, C3, C4, C5]
charges:
  C1: guilty
  C2: guilty
  C3: guilty
  C4: guilty
  C5: guilty
  C6: escalated
  C7: guilty
  C8: guilty
  C9: escalated
  C10: escalated
  C11: guilty
  C12: guilty
  C13: guilty
  C14: guilty
  C15: acquitted
  C16: escalated
  C17: escalated
---

## Verdict

Tier high. Blocking: C1, C2, C3, C4, C5. Five charges are escalated to the owner (C6, C9, C10 spec changes; C16, C17 the meaning of R4), and C3 is a guilty security charge at high tier, which goes to the owner too.

- C1: a Local pick whose save fails is written up with the Endpoint default (correctness).
- C2: the same defect, through `write_up`'s `None` (correctness).
- C3: the same defect, and `stt::picked` turns a read error into no pick (security).
- C4: AC31's test can't fail (correctness).
- C5: AC24 has no test for a stop whose save fails (correctness).

## Tier

**High.** Rows of `risk.md` matched by the changed lines (target `58d5030..HEAD`):

- Stored data (high): `src-tauri/src/storage.rs` adds `ALTER TABLE meeting ADD COLUMN stt_pick TEXT;`; `ai.rs`/`stt.rs` add the setting key `meeting_stt_offer` and change when `meeting_stt_endpoint` is written; `stt::Pick` JSON is saved in `meeting.stt_pick`.
- Concurrency (high): `meeting_session.rs` adds `self.pending.lock()` and `std::thread::spawn(move || { std::thread::sleep(this.countdown); …`, in the meeting session lifecycle.
- IPC (medium): new and changed `#[tauri::command]`s in `lib.rs` (`meeting_stt_test` gains `as_default`, new commands for the pick, the offer and Remove) and a new pill event.
- Shared frontend state (medium): `src/lib/meetings.ts`.

The diff touches `.svelte` files and `src/routes/`, so ui and ux join the panel. `CODE_STANDARDS.md` has rules, so standards joins too. Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards.

## Testimony

### Author witness (build.md Round 1, oath)

1. **Architecture:** Before, `MeetingSession::stop` called `write_up(id, None, true)`, which resolved `meeting_stt_endpoint` on its thread. Now `stop` calls `offer(id)`: it reads `stt::saved` and `stt::offer` under the database lock and releases it. With no usable Endpoint, or a default that is Not set, it calls `write_up` at once as before. Otherwise it stores `Pending { id, provider, model }` in `MeetingSession.pending` and emits `meeting-stt-ask` (`{ id, at, default, name, off }`) to the `pill` window while holding that lock. Then a thread sleeps for `countdown` and calls `take(id)`. A click on the pill invokes `meeting_stt_choose` → `choose(id, endpoint)` → `take(id)` → `stt::keep` writes `meeting.stt_pick` → `write_up`. `take` sends `null` to the pill. Whoever takes the pending question first starts the write-up; the other gets `None`. `write_up` with no transcriber now resolves `stt::picked(db, id)` through `stt::resolve`, so Try again (`retry`) and a launch (`resume`) use the pick. Storage: `setting.meeting_stt_endpoint` is the default, as before; `setting.meeting_stt_offer` is the saved Endpoint; `meeting.stt_pick` is the pick. Settings reads `meeting_stt_get` (unchanged) and `meeting_stt_saved` (new).
2. **Why this approach:** I followed design.md. Two alternatives came up. A timer in the page was rejected because a hidden or never-drawn pill would leave a meeting waiting (Must never 4). An `Option` returned from `stop` for the caller to handle was rejected because the seven stop paths would each need the same code (AC21). For the `{"kind":"local"}` form of AC46, `stt::keep` writes that literal. I didn't add `skip_serializing_if` to `Pick::Local`, because that would change what `meeting_stt_get` returns (AC36).
3. **Assumptions:** That emitting a Tauri event doesn't block, since `offer` and `take` emit while holding `pending`. If it blocked, the stop thread would wait on the webview, but no deadlock follows: `ask` takes neither lock. That the pill webview is loaded when the event comes. If it isn't, the countdown still runs out and the default writes the meeting up (AC14, AC15). That `ai::off_device(url)` is enough for HostPill on the pill. That a 720 px pill window fits a 160 px name; AC9's test runs at 720 px.
4. **Races & failure:** A pick and the countdown's end: both go through `take` under one lock, and only one gets the pending question (AC16 test, and five rounds with a 1 ms countdown). Two stops close together: `replace`/`take` of the earlier question happen under the same lock as the emit, so the earlier meeting is written up exactly once and the pill ends on the later question (AC20). A quit or crash during the countdown leaves the meeting `recorded` with no pick, and `resume` writes it up with the default and doesn't ask (AC25). If `stt::keep` fails in `choose`, the meeting is written up with the default and the error goes to stderr, so it never waits. An older build on this data sees `meeting_stt_endpoint` only while the default is Endpoint (AC31 runs the actions in four orders), ignores `meeting_stt_offer` and `meeting.stt_pick`, and its inserts into `meeting` still work (AC56). Builds up to 0.0.2-beta.7 refuse the newer `user_version`, as for every migration.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml -- stt:: meeting_session:: storage::` gives `ok`, 0 failed. `pnpm exec playwright test tests/calls.spec.ts tests/meeting-stt.spec.ts` gives all passed. `pnpm gate` gives `gate passed`, with the pass recorded for tree 9d927f2. Screenshots from the UI tests: `test-results/pill-stt-choice-local-dark.png`, `pill-stt-choice-endpoint-dark.png`, `settings-meeting-stt-saved-light.png` and `-dark.png`.
6. **Blast radius:** `MeetingSession::new` gains an argument (lib.rs and the test rigs). Every caller of `stop` (the notes switch, the call watcher, `call_stop`, quit, `toggle`) now gets the question when an Endpoint is saved. `write_up` callers: `retry` and `resume` now read the pick; `retry_local` and `again` pass a transcriber and don't read it. `again` clears `stt_pick`. `ai::remove` also deletes `meeting_stt_offer` when it points at the removed provider. `meeting_stt_test` needs `asDefault`; its only caller is `MeetingStt.svelte`. Meeting.svelte's Transcribe again still reads `meeting_stt_get`, unchanged.
7. **Not tested:** Tests were written alongside the code, not strictly red first. The first run had 4 failing, all test bugs (backoff waits, counting progress at 0 as a start). AC24's "save fails" half isn't tested: `Meetings::stop` can't be made to fail from the session tests, and the code path is the same `None` as before. AC19 and AC51's "key gone from the Keychain" are tested as "provider removed", the same `Unavailable` path. AC49's "keeps the chunks the Endpoint already did" relies on the existing `keep_done` path, which `meeting.rs` tests; the session test checks that the Endpoint is used and the default stays Local. The real pill window wasn't checked on Liquid Glass or with a real meeting. `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (a 40 ms timing test that this job doesn't change) failed once in 17 loaded runs and passed in both gate runs.

### Fresh witness (from the code alone)

1. **Architecture:** Before, `MeetingSession::stop` (meeting_session.rs) called `meetings.stop()` then `write_up(id, None, true)` at once; `write_up` resolved via `stt::resolve(.., None)`. After, `stop` saves the recording, clears the pill, then calls `offer(id)`. `offer` reads `stt::saved` (the default) and `stt::offer` (takes `meeting_stt_endpoint` first, then the new `meeting_stt_offer` key, `ai::OFFER`; gives up when the provider is gone or nothing parses). With an Endpoint and a default that isn't NotSet, under the new `pending: Mutex<Option<Pending{id, provider, model}>>` lock it emits `meeting-stt-ask` `{id, at, default, name, off}` to the "pill" window (`World::ask`, `Mac::ask` → `emit_to`), stores the pending meeting (an earlier pending one is written up at once with its default), and spawns a countdown thread that sleeps `countdown` (10 s in lib.rs `run()`), then `take(id)`, then `write_up(id, None)`. Otherwise `offer` writes up at once. The pill calls the new command `meeting_stt_choose(id, endpoint)` → `MeetingSession::choose`: `take(id)` (refused if not the pending one), `stt::keep` writes the pick as JSON into the new column `meeting.stt_pick`, then `write_up(id, None)`. `write_up` resolves with `stt::picked(db, id)` before the default, so `retry` and `resume` honour the pick; a pick that can't be used fails with no fallback. `again` clears the pick; `retry_local` keeps it. Settings: `ai::stt_test` gains `as_default` (always writes OFFER, STT only when `as_default`); `stt::use_local` copies STT to OFFER then deletes STT; new `stt::use_endpoint` copies OFFER to STT; new `stt::forget` deletes both; `ai::remove` deletes OFFER when it points at the removed provider; new commands `meeting_stt_saved`, `meeting_stt_endpoint`, `meeting_stt_remove`. Frontend: `choice` state in src/routes/pill/+page.svelte, `stt-ask` state in Pill.svelte with HostPill; `kept` state, Remove, and the Endpoint row whenever a provider exists in MeetingStt.svelte; `SttAsk` type in meetings.ts. State: setting keys `meeting_stt_endpoint`, `meeting_stt_offer`, column `meeting.stt_pick`; in memory, `MeetingSession.pending`.
2. **Why this approach:** A second key instead of reusing STT, because an older build reads STT as "send to cloud". A nullable column, which older builds ignore. A backend countdown, so a hidden or undrawn pill can't hold the write-up (Must-never 4). Provider and model snapshotted in `Pending` (AC44). Other alternatives: don't know beyond the spec's out-of-scope list.
3. **Assumptions:** (a) `stt::keep` succeeds in `choose`. If it fails, `choose` only logs and calls `write_up(id, None)`, which reads no pick and resolves the default: a Local click while the default is Endpoint sends audio to the Endpoint, breaking Must-never 2. Safer: pass `Some(Transcriber)` resolved from the pick, or refuse the pick. (b) The pill window is loaded when `meeting-stt-ask` is emitted; if not, the countdown still writes up. (c) Backend `now_ms()` and frontend `Date.now()` share a clock; a skew only misstates the seconds. (d) `meeting_delete` refuses recorded/transcribing meetings (`UNFINISHED`, meeting.rs:752); if that changed, a countdown could write up a deleted id. (e) An older build's Test writes STT and leaves OFFER stale; `offer` prefers STT (AC32). (f) An older build's "Local" deletes STT and leaves OFFER, so the pill keeps offering it: probably acceptable. (g) An older build ignores `stt_pick`: its Try again on a meeting picked Local, with default Endpoint, sends audio to the cloud; the spec accepts this.
4. **Races & failure:** Click vs countdown end both go through `take()` under the `pending` lock; one write-up starts, the loser gets `Err("That meeting is already being written up.")` or a no-op. Two stops close together: `offer` swaps `pending` under the lock and writes up the earlier meeting with its default; its countdown thread later finds a different id and does nothing. `choose(A)` after B's stop is refused. `ask` is emitted under the `pending` lock. Lock order: `offer` takes db, releases, then `pending`; `choose` takes `pending` (in `take`), releases, then db; no nesting found. Quit or crash during the countdown: `pending` is lost, the meeting stays `recorded` with NULL pick, `resume()` writes it up with the default. Quit after the pick was stored: launch uses the pick. The countdown thread sleeps on for 10 s after a pick: harmless. Older build: nullable `stt_pick` (storage.rs test); STT JSON same form as old `feature_set`; OFFER ignored; with default Local, STT is absent so an older build transcribes locally.
5. **Proof:** `cargo test meeting_session::tests` (new tests incl. `with_a_saved_endpoint_a_stop_saves_the_meeting_then_asks_and_writes_nothing_up_until_a_pick`, `picking_local_while_the_setting_is_the_endpoint_sends_nothing_and_keeps_the_pick`, `a_pick_and_the_end_of_the_countdown_start_one_write_up_and_a_late_pick_is_refused`, `a_second_stop_writes_up_the_meeting_still_asked_about_and_asks_about_the_new_one`, `at_launch_nothing_is_asked_and_each_meeting_is_written_up_with_its_pick_else_the_setting`, `try_again_uses_the_meetings_pick_and_without_one_the_setting`, `a_picked_endpoint_that_is_gone_fails_try_again_and_launch_without_falling_back`, `transcribe_locally_keeps_the_pick_and_transcribe_again_clears_it`); `cargo test stt::tests`; `cargo test ai::tests::a_passing_test_saves_the_endpoint_for_the_pill_and_as_the_setting_only_when_asked`; `cargo test storage::tests` (`migrations_only_add` unedited, `meetings_from_before_the_pick_column_have_no_pick_and_an_older_insert_still_works`); Playwright tests/calls, meeting-stt, meeting, pill specs; `pnpm check`, clippy. None run (read-only witness). App steps: Test an Endpoint with Transcribe with on Local model, record, stop: the pill shows `Transcribe: [Local] [<name>] <HostPill> · 10 s`; click the provider: the meeting page shows the Endpoint, Settings still Local; let it run out: Local transcribes.
6. **Blast radius:** Every stop path goes through `MeetingSession::stop` (`meetings.stop()` is called only there plus one test), so all defer by up to 10 s when an Endpoint is saved: intended. `write_up` with `None` (`retry`, `resume`, `offer`, `choose`) now prefers the pick. `ai::stt_test` signature changed (caller `meeting_stt_test`, needs `asDefault`). `ai::remove` deletes OFFER; `ai::find` became `pub(crate)`. `stt::use_local` no longer forgets the Endpoint. `meeting_stt_get` keeps its shape. Pill: new `stt-ask` state ranked above call offers and notes when not recording; a `meeting-notes` event for the asked meeting clears the choice; a `meeting` event with `started` clears it; `pill_hit` and glass sync retriggered by `choice`. MeetingNotes.svelte copy changed. README and wiki 03-models, 05-meeting-capture updated.
7. **Not tested:** The `stt::keep` failure branch in `choose` (falls back to the default; can send audio to the cloud after a Local click). The real Tauri path (`emit_to("pill")`, window visibility with Show the recording pill off). AC11 and AC40 screenshots: don't know. The real 10 s timing (tests use 1–30 ms or 3600 s). A real older-build binary on migrated data. Settings error path when `meeting_stt_endpoint` fails: `endpoint` is set true before the await and not reset on error, so the UI may show Endpoint while the default is still Local. Whether `pnpm gate` passed on this tree: don't know.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | **L1:** both say a failed `stt::keep` in `choose` writes up with the default. The author calls it safe ("never waits"); the fresh witness says a Local click with an Endpoint default then sends audio off this Mac (Must never 2). **L2:** emit under the `pending` lock assumes `emit_to` never blocks (author). **L3:** an older build ignores `stt_pick` and its Try again sends a meeting picked Local to the Endpoint default (fresh witness; spec says accepted). |
| 4 Races | agree on the take/countdown race and two stops. **L4:** a countdown thread vs. a deleted meeting relies on `meeting_delete` refusing unfinished meetings (fresh witness only). |
| 5 Proof | agree on the tests. **L5:** the gate pass for this tree and the UI screenshots are claimed by the author and unverified by the fresh witness. |
| 6 Blast radius | agree. **L6:** every stop path, including quit and notes switched off, now defers by up to 10 s (author lists quit); what a quit during the countdown does to the meeting (fresh witness: resume with default). |
| 7 Not tested | **L7:** `stt::keep` failure branch untested. **L8:** Settings: `endpoint` set before the await of `meeting_stt_endpoint`, not reset on error. **L9:** real pill window, real 10 s, Show the recording pill off on hardware. **L10:** AC24 save-fail half, AC19/AC51 Keychain-gone tested only as provider removed, AC49 kept chunks relies on existing tests. **L11:** a 40 ms timing test `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed once in 17 loaded runs. |

## Charges

Ids in phase-one order of filing; the prosecutor's own id is kept in brackets. SEC1, ARC1 and COR1 make the same claim from three prosecutors and stay three charges.

### C1: [COR1] A failed `stt::keep` in `choose` writes the meeting up with the default, so a click on Local can still send the audio to the Endpoint (breaks Must never 2)
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:240-244 (`choose`), with `write_up` at meeting_session.rs:402-405
- evidence: Found by reading the code. `choose` takes the pending question, then calls `stt::keep(&db, id, Some(&pick))`. If that call fails, `choose` only runs `eprintln!` and then calls `self.write_up(id, None, true)`. `write_up` with `None` resolves through `stt::picked(&db, id)`. That reads the `stt_pick` that was never written, so it returns `None`, and `stt::resolve(.., None)` resolves to `ai::stt_endpoint`, the default. With the default on Endpoint and a click on `Local`, the meeting goes to the Endpoint. The comment there ("written up with the setting, rather than waiting") states this fallback on purpose. A click on the Endpoint while the default is Local falls back the other way: Local, which is safe. The fix is small. Pass the transcriber explicitly instead of `None`. For Local that is `Some(Transcriber::Local(None))`. For the Endpoint it is `stt::resolve(&db, keys, Some(&pick))`, mapping an error to `Transcriber::Unavailable`. The pick then decides the write-up whether or not it was stored. `keep` can fail on any SQLite error from the UPDATE (disk full, I/O error), so this is rare but possible.
- experiment: In a `meeting_session` test rig with the default on Endpoint (`offering(true, LONG, heard)`): stop a meeting, and before calling `s.choose(id, false)` run `DROP` or rename `meeting.stt_pick` (for example `ALTER TABLE meeting RENAME COLUMN stt_pick TO x`) through the shared `db`, so the UPDATE in `keep` fails. Then wait for the "done" notes and check that the server's `bodies` is non-empty, which means audio went to the Endpoint after a Local click. Expected on this tree: bodies non-empty (the charge holds).
- experiment result: Evidence (phase two): confirmed. Rig `offering(true, LONG, heard)`, trigger `no_pick` RAISE(ABORT) on UPDATE OF stt_pick, `choose(id, false)`: stderr `meeting 1: no`, then `EV478 picked=None bodies=1 nonempty=1 stt=Some("Cloud") end=Some(Notes(1, "done", 1.0, None))`. Also `stt::picked` after `ALTER TABLE meeting RENAME COLUMN stt_pick …` gives `None` (`.ok().flatten()`).

### C2: [ARC1] `choose` throws away the pick it holds and sends `write_up` back to the database for it, so a failed `stt::keep` silently writes the meeting up with the default (Must never 2)
- prosecutor: architecture
- class: correctness
- where: src-tauri/src/meeting_session.rs (`MeetingSession::choose`, the `if let Err(e) = stt::keep(...) { eprintln!(...) }` followed by `self.write_up(id, None, true)`); the seam is `write_up`'s `with: None`, which now means "read `meeting.stt_pick`, else the setting".
- evidence: none yet. Reading the code: `choose` builds `pick`, writes it with `keep`, logs and ignores a write error, then calls `write_up(id, None, ..)`. On its thread, `write_up` calls `stt::picked(&db, id)`. When the write failed, that returns None and `resolve(.., None)` returns the default. So with the default on Endpoint, a click on Local sends the audio to the Endpoint. The pick goes through a database round trip it doesn't need: the value is in hand, and only the Keychain read has to happen on the write-up thread. The fix fits the existing seam: `write_up` takes the pick (`Option<stt::Pick>`) and resolves it on its thread, and the `None` case reads `picked`, as `retry` and `resume` need. Alternatively, `choose` fails the write-up and does not fall back. Either keeps "a pick that can't be used never falls back", which `write_up`'s own doc comment promises.
- experiment: In a meeting_session test, use `offering(true, LONG, heard)` (default on Endpoint). Before the pick, make the column write fail with `CREATE TRIGGER no_pick BEFORE UPDATE OF stt_pick ON meeting BEGIN SELECT RAISE(FAIL,'x'); END;`. Then call `stopped(&s)` and `s.choose(id, false)`, wait for `FollowUp(id)`, and assert that `bodies` is empty. It should come back non-empty: the audio went to the Endpoint after a Local click.

### C3: [SEC1] When the pick can't be saved, a click on Local still sends the meeting's audio to the Endpoint default
- prosecutor: security
- class: security
- where: src-tauri/src/meeting_session.rs:237-245 (`choose`), with src-tauri/src/meeting_session.rs:398-404 (`write_up` resolves `stt::picked`) and src-tauri/src/stt.rs:83-86 (`picked` turns any read error into `None`)
- evidence: none yet. From reading the code: `choose` calls `take(id)`, then `stt::keep(...)`. If `keep` returns Err, the code only runs `eprintln!` and then calls `self.write_up(id, None, true)`. `write_up` with `None` reads `stt::picked(db, id)`, finds NULL (the write failed) and falls through to `stt::resolve(.., None)`, which is the default. With the default on Endpoint, the user clicked Local, and the meeting's audio still goes off this Mac. That breaks *Must never happen* 2 and AC12. Trust boundary: on-device to a third-party Endpoint. Affected resource: the meeting's audio and transcript. Outcome: the audio is sent off-device against an explicit user choice, and the user is never told. The comment at line 242 says this fallback is on purpose ("written up with the setting, rather than waiting"). No AC pins it, so P4 doesn't apply. Both witnesses flagged it (L1, L7). There's a smaller form of the same gap: `picked` uses `.ok().flatten()`, so a failed read of `stt_pick` on Try again or at launch also falls back to the default. The spec's no-pick rule (AC53) covers only a value that doesn't parse, not a read error. Fix: `choose` already holds the pick, so resolve it right there and call `write_up(id, Some(transcriber), true)`, so the click is honoured even when the save fails. Log the keep error as it does now. Alternatively, never fall back to an Endpoint default when a Local pick was asked for.
- experiment: In a `meeting_session` test, use the `offering(default = true /* Endpoint */, long countdown, reply)` rig. Make the write fail by running `CREATE TRIGGER no_pick BEFORE UPDATE OF stt_pick ON meeting BEGIN SELECT RAISE(ABORT,'no'); END;` on the rig's db. Stop a recording, then call `choose(id, false)` and wait for the write-up. Assert that the Endpoint's request log is empty and that the meeting's `stt` names no Endpoint. Expected on this tree: red, because the Endpoint gets the chunks.

### C4: [E1] AC31's test can't fail, so the main "must never" case has no proof of its own
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/stt.rs (`holds_the_rule`, test `meeting_stt_endpoint_holds_an_endpoint_only_while_it_is_the_setting_whatever_the_order`)
- evidence: `holds_the_rule` compares `meeting_stt_endpoint` with `saved()`, and `saved()` reads that same key, so the check is always true. I removed `ai::feature_set(&tx, ai::STT, "local")` from `use_local`, which means switching to Local leaves the Endpoint in the key an older build reads (Must never #1). The AC31 test stayed `ok`; only `local_keeps_the_endpoint_for_the_pill_and_endpoint_brings_it_back` went red. Making `stt_test(…, false)` write `STT` also leaves AC31 green.
- experiment: none

### C5: [E2] AC24 has no test for a stop whose save fails, and the "nothing recording" test can't bite
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs:172-185 (`stop`)
- evidence: The builder's oath item 7 says the save-fails half isn't tested. `stop_with_nothing_recording_still_sends_the_idle_state` runs without a saved Endpoint, so it would stay green on this criterion whatever `stop` did. A reading shows the code is safe: when the save fails or nothing is recording, `id` is `None` and `offer` is never called. That is a reading, not the `[test]` proof the spec asks for.
- experiment: none

### C6: [E3] after Stop, the Meetings list shows nothing for the stopped meeting for up to 10 s, and its page says "Writing up your notes… 0%"
- prosecutor: evidence
- class: quality
- where: src/routes/main/+page.svelte:119-124 (refresh only on meeting-notes); src/lib/meetings.ts:97 (`writing` true for "recorded"); src-tauri/src/meeting_session.rs `offer` (no meeting-notes until the pick or the countdown's end)
- evidence: Playwright with fakes. Stop on the live card, then meeting-running null: the live card is gone and no busy card or row replaces it (exhibits/main-stt-countdown-list-light.png). meeting-open 6: page status text "Writing up your notes… 0%" (exhibits/meeting-stt-countdown-*.png). Before #478, meeting-notes "transcribing" came at once from stop → write_up.
- experiment: none
- spec-change: yes (the spec doesn't say what the main window shows during the countdown)

### C7: [ARC2] Names for the new state cross over: `stt::saved` is the default, while the `meeting_stt_saved` command returns the saved Endpoint (`stt::offered`); "offer" now names a third thing on the pill
- prosecutor: architecture
- class: quality
- where: src-tauri/src/lib.rs (`fn meeting_stt_saved` calls `stt::offered`); src-tauri/src/stt.rs (`saved` = the setting, `offer`/`offered` = the saved Endpoint); src-tauri/src/meeting_session.rs (`MeetingSession::offer` = asking the pill); src-tauri/src/ai.rs (`OFFER`)
- evidence: The spec's glossary (context.md) calls `meeting_stt_offer` "the saved Endpoint" and the pill's question "the choice". The code uses `saved` for the default in Rust and for the saved Endpoint over IPC. It uses `offer` for the stored key, for the read, and for the act of asking. The pill page already has "call offers" (`call.state === "offer"`, `offer_calls`), so a reader of the pill has two different "offers". The stored key `meeting_stt_offer` is frozen once it ships (AGENTS.md *Compatibility*). The Rust names are not, and they're cheap to fix now. Suggested: rename `stt::offer`/`offered` to `stt::endpoint_saved` (or similar), and `MeetingSession::offer` to `ask`, matching the World method and the `meeting-stt-ask` event.
- experiment: none

### C8: [ARC3] The JSON form that older builds read is now written in two places
- prosecutor: architecture
- class: quality
- where: src-tauri/src/ai.rs (`save_endpoint`, and the third branch of `feature_set`, both `write_text(key, to_string(&Pick { provider, model }))` with the same "Couldn't save the model" error)
- evidence: `save_endpoint` exists because `feature_set` calls `own_of(key)`, which panics for `OFFER` (not in `OWN`). That's fair, but `feature_set`'s Pick branch could call `save_endpoint` after its `find` check, so the wire form lives in one place. Unlike `feature_set`, `save_endpoint` doesn't check that the provider exists. `use_local` copies a possibly dangling `STT` pick into `OFFER`. `offer()` reads that as none, so it's harmless, but it's undocumented.
- experiment: none

### C9: [UX1] During the 10 s countdown the meeting page says "Writing up your notes… 0%", but nothing is being written and the question shows only on the pill
- prosecutor: ux
- class: quality
- where: src/lib/Meeting.svelte:586 (`writing(page)` is true for `recorded`, src/lib/meetings.ts:97); src-tauri/src/meeting_session.rs:171-216 (`stop` → `offer` leaves the meeting `recorded` until a pick or the countdown ends)
- evidence: none yet. From reading: after a stop from the live card in the main window (one of the Q3 stop paths), the person is looking at the main window. The pill at the edge of the screen asks `Transcribe: [Local] [provider] · 10 s`, while the page they're reading shows a progress line stuck at 0% that suggests a transcriber is already running. Someone who misses the pill has no sign that the meeting is waiting for a pick, or that the default starts in a few seconds. They'd expect the page to say it is waiting for a pick on the pill, with the time left (or to show the two buttons).
- experiment: With a saved Endpoint, start a recording, stop it from the live card in the main window, and screenshot the main window and the pill together during the countdown (light and dark).
- spec-change: yes. The page's wording during the countdown is a new visible state. The spec only puts "showing or changing a meeting's pick on its page" out of scope, so this is a case the user didn't foresee, not a reversal of Q3.
- experiment result: Evidence (phase two): confirmed with fakes; the page reads `Writing up your notes… 0%` (exhibits/meeting-stt-countdown-{light,dark}.png). Filed with the list half as E3.

### C10: [UX2] The choice ranks above a call offer, so back-to-back calls hide "Start notes" for up to 10 s
- prosecutor: ux
- class: quality
- where: src/routes/pill/+page.svelte:43-44 (`choice ? stt-ask` comes before `call?.state === "offer"`)
- evidence: none yet. Case: a person stops the notes for one call and joins the next one right away (the call-ended countdown and Stop now are both stop paths, Q3). The new call's "Start notes" offer is held back until the person picks or the countdown runs out, so the first seconds of the next meeting go unrecorded unless they notice. They'd expect the new call's offer to win, or the two to show together, the same way a new recording covers the choice (AC43).
- experiment: With a saved Endpoint, stop a recording, then fire a call-detected event within the 10 s. Screenshot the pill during the countdown and after it.
- spec-change: yes. It changes which state the pill shows when the two overlap. No AC or question covers this overlap.
- experiment result: Evidence (phase two): confirmed with fakes; a call offer 3 s into the countdown is not shown (`Start notes` count 0), and appears after `meeting-stt-ask` null (exhibits/pill-stt-ask-offer-during-*, -after-*).

### C11: [UX3] The Show the recording pill description calls the feature "the question of what transcribes", which is clumsy and doesn't match the spec's name for it, "the choice"
- prosecutor: ux
- class: quality
- where: src/lib/MeetingNotes.svelte:78
- evidence: diff line `Call offers, the end countdown and the question of what transcribes still show.` The pill itself says `Transcribe:`, and the spec, README and wiki call it the choice. A person reading Settings can't connect this phrase to anything they've seen. Something like "…and the choice of Local or Endpoint after each meeting still show" would fix it.
- experiment: none

### C12: [UI1] The "Sends audio off this Mac" badge on the pill uses hard-coded colours and falls below AA contrast on the light exhibit
- prosecutor: ui
- class: quality
- where: src/routes/pill/+page.svelte:276-277
- evidence: docs/factory/478-pick-local-or-cloud-transcription/exhibits/pill-stt-choice-local-light.png and pill-stt-choice-endpoint-light.png. On the light exhibit the HUD shows through as about #5a5a5a. `#FFC266` text on `rgba(255,179,64,.16)` over that grey works out to about 3.4:1. The badge is 11px caption text, so it needs 4.5:1 (DESIGN.md: "Text 4.5:1 minimum on every surface, both themes"). The dark exhibits pass at about 7:1. The colours are literals that copy the dark `--caution-text` and `--caution-soft` values (with the alpha changed from .12 to .16) instead of using a token, so check-contrast.mjs never sees them. The rule also sets no font weight, so the badge renders at regular weight where DESIGN.md › Pill asks for caption 600 (visible next to Settings' caution pill).
- experiment: Measure the badge text against its background in pill-stt-choice-local-light.png, and check whether that grey HUD background is what the real pill shows over a light desktop (vibrancy and Liquid Glass) or only an artefact of the test harness. Measure the existing `--hud-2` countdown "· 10 s" too, to tell what this change made worse from what was already there.
- experiment result: Evidence (phase two): light badge (255,194,102) on (114,102,84) = 3.52:1; existing `--hud-2` "· 10 s" (196,196,198) on (87,87,88) = 4.14:1; dark 7.48:1 and 7.95:1. The grey is real: `.hud` is `rgba(28,28,30,.74)` with backdrop blur in a transparent window; `check-contrast.mjs` checks only `hud-bg-solid`.

### C13: [UI2] With Local as the default and an off-device Endpoint saved, Settings shows no caution badge, though the pill offers that Endpoint after every meeting
- prosecutor: ui
- class: quality
- where: src/lib/MeetingStt.svelte:108, 120-121
- evidence: settings-meeting-stt-local-saved-light.png. Transcribe with shows "Stays on this Mac". The Endpoint row says "Saved: whisper-1 · Whisper server." with no HostPill. The HostPill only follows the default (`{#if !endpoint}<HostPill off={false} />`), and the Endpoint row has never carried one. Before this change a saved Endpoint was always the default, so its badge always showed. Now an Endpoint can be saved and offered on every pill while Settings says only "Stays on this Mac". DESIGN.md: "Off-device badges are always the caution pill with words." The exhibits use a Whisper server, so they can't show whether this case was caught. Q10 settles which rows show, not the badge, so P4 doesn't cover this.
- experiment: Capture Settings › Meeting notes with the default on Local model and a saved OpenRouter (off-device) Endpoint, dark and light.
- experiment result: Evidence (phase two): confirmed; default Local with OpenRouter saved shows no `.caution` in Models; Transcribe with says "Stays on this Mac" (exhibits/settings-meeting-stt-local-offdevice-{light,dark}.png).

### C14: [UI3] The Remove button has the same weight as Test and is styled differently from every other Remove in Settings
- prosecutor: ui
- class: quality
- where: src/lib/MeetingStt.svelte:141
- evidence: settings-meeting-stt-local-saved-light.png and settings-meeting-stt-endpoint-dark.png: `Test` and `Remove` sit side by side as two identical default `.btn` capsules. Elsewhere a Remove that runs at once is `btn quiet sm` (src/lib/ModelList.svelte:104, 119), and the confirmed provider Remove is `btn danger` (src/lib/AiProviders.svelte:386). DESIGN.md › Button gives destructive actions their own style.
- experiment: none

### C15: [UI4] The Endpoint row now holds four controls, and the narrow Settings window wasn't captured
- prosecutor: ui
- class: quality
- where: src/lib/MeetingStt.svelte:128-141 (`.ep .end { flex-wrap: wrap }`)
- evidence: none yet. Every Settings exhibit is about 1280px wide. A saved Endpoint adds Remove after the provider select, model input and Test. With OpenRouter, the input becomes a second select. Below 480px of content width, DESIGN.md says wide controls stack under the text.
- experiment: Capture Settings › Meeting notes at the Settings window's minimum width, with an OpenRouter Endpoint saved (two selects, Test, Remove) and the description at its longest ("Works · … The pill offers it after each meeting."), light and dark. Check the controls wrap cleanly and Remove isn't clipped.
- experiment result: Evidence (phase two): disproved. At 640×420 the controls wrap to three lines, Remove is not clipped (`scrollWidth == clientWidth`), document scrollWidth 640 (exhibits/settings-meeting-stt-minwidth-{local,endpoint}-{light,dark}.png).

### C16: [STD1] New command `meeting_stt_saved` has no verb, so it is not `domain_verb`
- prosecutor: standards
- class: standards
- where: src-tauri/src/lib.rs:370
- evidence: `fn meeting_stt_saved(d: tauri::State<Data>) -> Result<Option<stt::Pick>, String> {` (also registered in `generate_handler!` at lib.rs:1663 and called as `invoke<SttPick | null>("meeting_stt_saved")` in src/lib/MeetingStt.svelte). The rule says: "Tauri command names are `domain_verb` in snake_case". "saved" is a participle, not a verb, so the name gives no action. Reading A: the rule asks for a verb, and the name breaks it. Something like `meeting_stt_offer_get` would follow it. Reading B: the rule only asks for snake_case with the domain first, and the name passes. Nearby `meeting_stt_local` (not added by this diff) uses the same style, but matching nearby code is no defence.
- experiment: none
- rule: R4 (must)

### C17: [STD2] New command `meeting_stt_endpoint` has no verb, so it is not `domain_verb`
- prosecutor: standards
- class: standards
- where: src-tauri/src/lib.rs:381
- evidence: `fn meeting_stt_endpoint(d: tauri::State<Data>) -> Result<(), String> {` (also used as `await invoke("meeting_stt_endpoint")` in src/lib/MeetingStt.svelte). The command makes the saved Endpoint the default for new meetings (`stt::use_endpoint`), but the name ends in the noun "endpoint", not a verb. The rule says: "Tauri command names are `domain_verb` in snake_case". The same two readings apply as in STD1: under the verb reading it breaks the rule, and under the snake_case-only reading it passes.
- experiment: none
- rule: R4 (must)

### Leads covered

- L1, L7: C1, C2, C3. L10 (AC24 half): C5.
- compatibility: no charges. Migration nullable and add-only, `migrations_only_add` untouched; `meeting_stt_endpoint` keeps its meaning and form (Q8); `meeting_stt_offer` new and unread by older builds; provider ids AUTOINCREMENT so a stale offer can't point at the wrong provider; `stt_pick` that doesn't parse is no pick (AC53). L1 not compatibility; L3 no charge under P4 (spec.md:34, Q9); L6 no charge (NULL pick resumes with the setting, AC52).
- security: SEC1 covers L1, L7. L2 no charge (liveness, `ask` takes neither lock). L3 no charge, P4. L4 no charge (`write_up` finds no audio; `meeting_delete` refuses unfinished). L5, L9, L11 not security. L6 no charge, P4 (Q7, AC25). L8 no charge (errs the safe way). L10 no charge (Keychain gone → same Err path). Also checked: new commands take only an id or bool; provider name is plain text, no `{@html}`; keep error has no secret; a Test with `asDefault` false sends only the bundled clip.
- architecture: ARC1 covers L1, L7. L2 no charge (`emit_to` returns; db released before `pending` in both `offer` and `choose`). L3 no charge, P4. L4 no charge (`UNFINISHED` includes `recorded`; `keep` on a missing row updates 0 rows). L6 no charge (AC25). L8 no charge (existing "picked here, not tested yet" state; `error` shows the reason). L5, L9, L10, L11 Evidence's. AC46's literal `{"kind":"local"}` pinned, not charged (P4).
- ux: UX1, UX2, UX3. Everything else matches Q2, Q3, Q5, Q10, Q11, Q19 (P4).
- ui: UI1–UI4. Not charged: AC9's 160px name cut (pinned), Q5's wording (pinned), a 0.5px divider (sub-pixel rendering).
- correctness: COR1 covers L1, L7. L2 no charge (`Mac::ask` only queues; no lock nesting). L3 no charge, P4. L4 no charge (`Meetings::delete` filters UNFINISHED, meeting.rs:1099; retry/again refuse `recorded`). L6 no charge (quit → stop → exit; resume with default, AC25). L8 no charge (AC39's state, error shown). L9 no charge from the code (pill.rs:72; backend countdown). L10 no charge beyond E2 (one Err path). L11 no charge (pre-existing timing race; its rig has no saved Endpoint).

### Evidence, phase two

- Done-checks: `cargo test` 528 passed, 0 failed, 11 ignored, none hung. clippy `--all-targets`: 13 warnings, none on added lines (`ai.rs:291`, `ai.rs:1061`, `lib.rs:1205` from 58d5030 by blame). `pnpm check` 0 errors, 0 warnings. `pnpm test:unit` 66/66. `pnpm test:ui` 423 passed, 0 flaky. `test:extension` not run (not touched).
- Witness proofs: the author's `cargo test … -- stt:: meeting_session:: storage::` 68 passed; the Playwright specs pass in the full run; the recorded gate pass is for tree 9d927f2 (commit 1448832; 7efa484 adds only build.md and events.md). Every test the fresh witness named passes. L11's test passed 3/3 alone and in the full run.
- Bite: phase zero's mutation matrix; the one behaviour no test catches is the `keep`-fails branch (C1).
- Fakes vs. real commands: match (`meeting_stt_choose`, `meeting_stt_saved`, `meeting_stt_endpoint`, `meeting_stt_remove`, `meeting_stt_test {asDefault}`, `meeting-stt-ask` payload).
- Running app: not run (needs a real recording, mic and Screen Recording); in the manual checklist.
- Wiki: pass, no charge. `05-meeting-capture.md` and `03-models.md` both changed and state what context.md lists; links resolve; page format kept.
- Processes: none left running (PID 3941 is the factory dashboard).

## Rebuttal

By the fresh witness (no author witness in factory mode), read-only.

#### C1 rebuttal
No rebuttal. I concede. `src-tauri/src/meeting_session.rs` `choose` (about lines 237-245) only runs `eprintln!` when `stt::keep` fails, then calls `self.write_up(id, None, true)`. `write_up` (about lines 398-405) resolves `None` through `stt::picked`, which turns a missing or unreadable value into `None` (`src-tauri/src/stt.rs:83-86`, `.ok().flatten()`). So the setting is used. The phase-two experiment confirmed it: `bodies=1`, `stt=Some("Cloud")` after a Local click. No criterion pins this fallback. spec.md:41 (*Must never happen* 2) and AC12 forbid it, and AC51 says a pick that can't be used must "not fall back to the default". So P4 does not apply.

#### C2 rebuttal
No rebuttal. This is the same defect as C1, with the same evidence. The doc comment on `write_up` itself says "a pick that can't be used fails the write-up with why, never falling back" (meeting_session.rs, the comment just above `fn write_up`), and `choose` breaks that promise when `keep` fails. I concede.

#### C3 rebuttal
No rebuttal on the main claim. It is C1's defect, and the experiment confirmed it. On the smaller form (a failed read of `stt_pick` on Try again or at launch falls back to the setting), I also have nothing to offer: `picked` drops any SQLite error at stt.rs:84 (`.ok().flatten()`), while AC53 and the doc comment on `picked` ("NULL, or a value that doesn't parse") cover only NULL and a value that doesn't parse, not a read error. I concede both.

#### C4 rebuttal
No rebuttal. `holds_the_rule` (stt.rs:169-171) compares `read(c, ai::STT)` with `saved(c)`, and `saved` reads the same key through `ai::own(db, ai::STT)` (stt.rs:35-41). So the assertion is true by construction. Other tests do catch the reported mutation (`local_keeps_the_endpoint_for_the_pill_and_endpoint_brings_it_back`, stt.rs:191, asserts `read(&c, ai::STT) == None` after `use_local`), as the charge itself says. But AC31's own test cannot fail. I concede.

#### C5 rebuttal
Partial. The code is safe by reading: in `stop` (meeting_session.rs:172-184), a save error is mapped to `None` at lines 174-177, and `offer` runs only under `if let Some(id) = id`. The repo has no test for the save-fails half: `grep "Couldn’t save the recording"` finds only meeting_session.rs:175, and no test matches it. `stop_with_nothing_recording_still_sends_the_idle_state` (meeting_session.rs:834-838) uses `session(...)` with no saved Endpoint, so it can't show that "no choice is sent". The `[test]` proof that AC24 asks for is missing. I concede.

#### C6 rebuttal
Partial. Part of the behaviour is what the spec asks for. AC18 (spec.md:79) pins that during the choice "the meeting stays in state `recorded` and no 'transcribing' progress is sent", so the missing `meeting-notes` refresh is AC18's direct result (P4). The "Writing up your notes… 0%" text is not new code: `writing` returns true for `recorded` in the base commit too (`git show 58d5030:src/lib/meetings.ts`, line 97, unchanged by the diff), and the diff does not touch `src/routes/main/+page.svelte`. That the list shows nothing for up to 10 s is a new visible state that the spec doesn't cover. The charge already says spec-change: yes, so it goes to the user. No rebuttal on that part.

#### C7 rebuttal
Partial. `stt::saved` as the name of the default is not from this diff: it exists in the base commit (`git show 58d5030:src-tauri/src/stt.rs`, line 34, `pub fn saved`). `meeting_stt_saved` returns what the spec's glossary calls the "Saved Endpoint" (context.md:42). `stt::offer` is named after the stored key `meeting_stt_offer`, which the spec fixes (context.md:44, design.md:35). The overlap remains: `MeetingSession::offer` (asking the pill) shares a word with the pill page's call `offer`, and Rust `saved` and IPC `saved` mean different things. No rebuttal on that part.

#### C8 rebuttal
Partial. The dangling-provider case is tested and harmless: `a_saved_endpoint_that_doesnt_parse_or_lost_its_provider_is_none` (stt.rs, the test after AC33's) plants `OFFER` with provider 42 and asserts that `offered_of` is `None`. `offer` filters through `ai::find(...).ok()` (stt.rs:50). The duplication is real: `save_endpoint` (ai.rs:847-850) and `feature_set`'s Pick branch (ai.rs about line 871) both serialize `Pick { provider, model }` and call `write_text`. I concede that part.

#### C9 rebuttal
Same evidence as C6. AC18 (spec.md:79) pins the state `recorded` with no progress sent during the countdown. The `writing()` text for `recorded` dates from before the diff (base `src/lib/meetings.ts:97`). The spec puts "Showing a meeting's pick on its page, or changing it there" out of scope (spec.md, *Out of scope*). That covers the pick, not wording for the wait, so there is no rebuttal on the missing "waiting for a pick" text. The charge already carries spec-change: yes.

#### C10 rebuttal
No rebuttal. In `src/routes/pill/+page.svelte:43-44`, `choice ? stt-ask` comes before `call?.state === "offer"`. No AC or question sets the order between the choice and a call offer: AC42 and AC43 cover only write-up progress and a new recording. The experiment confirmed that "Start notes" is hidden. I concede, and it's a spec-change item as filed.

#### C11 rebuttal
No rebuttal. The diff line `src/lib/MeetingNotes.svelte:78` says "the question of what transcribes". The spec's term is "The choice" (context.md:45, spec.md:26). Q5 pins only the pill's own words, not this description. I concede.

#### C12 rebuttal
No rebuttal on the badge. design.md:75 allowed restyling the HostPill on the HUD "only if it can't be read there", but the restyle at `src/routes/pill/+page.svelte:277` uses literals (`rgba(255,179,64,.16)`, `#FFC266`), not tokens, and sets no font weight (line 276). The measured 3.52:1 on light is below 4.5:1. Context only: the HUD's existing `--hud-2` countdown text measures 4.14:1 too, so the grey background is not new. The badge is. I concede.

#### C13 rebuttal
No rebuttal. AC37 (spec.md:133) asks only that the saved Endpoint's provider and model be visible, and no criterion or question covers a caution badge on the Endpoint row. `src/lib/MeetingStt.svelte:108` shows `<HostPill off={false} />` whenever the default is Local, and the Endpoint row (lines 120-141) has no HostPill. The experiment confirmed it with an OpenRouter Endpoint. I concede.

#### C14 rebuttal
No rebuttal. `src/lib/MeetingStt.svelte:141` is `<button class="btn" ...>Remove</button>`, the same class as Test on line 140. Q19 (questions.md:127) says Remove asks for no confirmation, and that matches the instant-remove pattern `btn quiet sm` in `src/lib/ModelList.svelte`. That supports the charge. I concede.

#### C15 rebuttal
The phase-two experiment disproved this charge. At the minimum size of 640×420, the controls wrap to three lines, Remove is not clipped (`scrollWidth == clientWidth`), and the document's scrollWidth is 640 (exhibits/settings-meeting-stt-minwidth-{local,endpoint}-{light,dark}.png). `.ep .end` uses `flex-wrap: wrap` (src/lib/MeetingStt.svelte:128-141).

#### C16 rebuttal
Partial: there is precedent under reading B, but no full rebuttal. The base commit already has a sibling with the same shape, `meeting_stt_local` (`git show 58d5030:src-tauri/src/lib.rs`, line 369), and other verbless command names: `meeting_local` (812), `meeting_audio` (824) and `meeting_page`, `summary_model`, `chat_model`, `meeting_text`, `markdown_note` (lib.rs:999, 1161, 1180, 1417, 1507). So the codebase reads R4 (CODE_STANDARDS.md:30) as "domain first, snake_case". The charge itself rules out that defence ("matching nearby code is no defence"), and under the verb reading the name breaks R4. Under that reading, I concede.

#### C17 rebuttal
Same evidence as C16. `meeting_stt_endpoint` (lib.rs:381) is the Endpoint counterpart of the existing `meeting_stt_local` (base lib.rs:369), which sets the default to Local. The new name keeps that pair parallel. Under the verb reading of R4 it breaks the rule. Under that reading, I concede.

## Rulings

By the judge agent (opus), verbatim.

C1: guilty
- why: The phase-two experiment reproduced it: a Local click with `keep` failing gives `bodies=1 stt=Some("Cloud")`. I checked the cited lines. meeting_session.rs `choose` only runs `eprintln!` when `stt::keep` fails, then calls `write_up(id, None, true)`. `write_up` resolves through `stt::picked`, which returns `None`, so the default is used. That breaks *Must never happen* 2 and AC12. No AC pins the fallback, so P4 doesn't apply.
- next: `choose` passes the pick it holds: `Some(Transcriber::Local(None))` for Local, and for the Endpoint `stt::resolve(.., Some(&pick))` with an error mapped to `Transcriber::Unavailable`, resolved on the write-up thread. Add C1's trigger experiment as a test that asserts `bodies` is empty.

C2: guilty
- why: Same defect and code path as C1, proven by C1's experiment result (`bodies=1` after `choose(id, false)` with the stt_pick UPDATE aborted). `write_up`'s doc comment ("never falling back") is broken by `choose`'s `None`.
- next: Same fix as C1, made once. `write_up` takes the pick and resolves it on its thread; `None` stays for retry and resume.

C3: guilty
- why: The main claim is C1's defect, reproduced by C1's experiment. The smaller form checks out by reading: stt.rs:84 `.ok().flatten()` turns an SQLite read error into `None`, so Try again or a launch fall back to the setting. AC53 and the `picked` doc comment cover only NULL and a value that doesn't parse.
- next: C1's fix. `picked` returns `Result<Option<Pick>, String>`, and a read error fails the write-up with the reason instead of falling back. Add a test with a failing read (for example the stt_pick column renamed) that asserts nothing is sent.

C4: guilty
- why: stt.rs:169-171 `holds_the_rule` compares `read(c, ai::STT)` with `saved(c)`, and `saved` reads the same key (stt.rs:35-41), so the check is true by construction. The prosecutor's mutation (dropping `feature_set(STT, "local")` from `use_local`) left the AC31 test green.
- next: Make `holds_the_rule` compare the key with the default as each step sets it (Local or Endpoint), not with `saved()`. Rerun the mutation and check the AC31 test goes red.

C5: guilty
- why: AC24 (spec.md:91) is `[test]`. No test covers a stop whose save fails (grep finds "Couldn’t save the recording" only at meeting_session.rs:175). `stop_with_nothing_recording_still_sends_the_idle_state` runs with no saved Endpoint, so it can't fail on this criterion. The code is safe by reading (meeting_session.rs:174-182), but the required proof is missing.
- next: Add two tests with a saved Endpoint (the `offering` rig): a stop with nothing recording, and a stop whose save fails. Each asserts that no `ask(Some(..))` reaches the pill.

C6: escalated
- why: The exhibits show the stopped meeting gone from the Meetings list for up to 10 s, and its page reading "Writing up your notes… 0%". AC18 (spec.md:79) pins state `recorded` with no progress sent, so the missing refresh follows from the spec. The empty list and the misleading page during the countdown are a case the user didn't foresee. The `writing()` text predates the diff (meetings.ts:97).
- next: The user decides what the main window and the meeting page show during the countdown, for example a "waiting for a pick on the pill · N s" state, or a busy row without progress. Merged with C9.
- spec-change: yes

C7: guilty
- why: lib.rs:370 `meeting_stt_saved` returns `stt::offered` (the saved Endpoint), while `stt::saved` (stt.rs:34) is the default. `MeetingSession::offer` (asking the pill) shares a word with the pill's call `offer`. The rebuttal shows `stt::saved` and `stt::offer` follow existing names and the stored key, which leaves the IPC name and `MeetingSession::offer`.
- next: Rename `MeetingSession::offer` to `ask` (matching `World::ask` and `meeting-stt-ask`). Rename the `meeting_stt_saved` command so it doesn't reuse `saved`, together with C16's ruling. Stored keys stay unchanged.

C8: guilty
- why: ai.rs:847-850 `save_endpoint` and ai.rs:871 `feature_set`'s Pick branch both serialize `Pick { provider, model }` and call `write_text` with the same error. The dangling-provider part is disproved: a test plants provider 42, and `offer` filters through `find` (stt.rs:50).
- next: `feature_set`'s Pick branch calls `save_endpoint(db, key, provider, model)` after `find`. The dangling-provider part needs nothing.

C9: escalated
- why: Same evidence as C6: exhibits/meeting-stt-countdown-{light,dark}.png show "Writing up your notes… 0%" while nothing is written, and the question shows only on the pill. AC18 pins the state, not the page's words for the wait, and *Out of scope* covers showing or changing the pick, not the wait. The user didn't foresee this case.
- next: Decided with C6: the page's text, and whether it shows the time left or the two buttons, during the countdown.
- spec-change: yes

C10: escalated
- why: The experiment confirmed that a call offer 3 s into the countdown is hidden until `meeting-stt-ask` is null. pill/+page.svelte:44 ranks `choice` above `call?.state === "offer"`. No AC or question orders these two (AC42 and AC43 cover progress and a new recording), so the user didn't foresee this.
- next: The user picks which wins when the two overlap: the call offer, the choice, or both shown together.
- spec-change: yes

C11: guilty
- why: MeetingNotes.svelte:78 reads "the question of what transcribes". The spec, README and wiki call it the choice, and the pill says `Transcribe:`. Q5 pins only the pill's words.
- next: Reword, for example "…and the choice of Local or Endpoint after each meeting still show."

C12: guilty
- why: Measured on the light exhibit, the badge's `#FFC266` text on its background is 3.52:1, below DESIGN.md's 4.5:1. pill/+page.svelte:277 uses literals instead of tokens, so check-contrast.mjs never sees them, and line 276 sets no 600 weight (DESIGN.md:92). The grey under the HUD is real (`.hud` is translucent).
- next: Use caution tokens, or HUD-specific caution tokens added to check-contrast.mjs, that reach 4.5:1 over the light-desktop HUD. Set `font-weight: 600`, and measure again in both themes.

C13: guilty
- why: The experiment confirmed it. With the default on Local and an OpenRouter Endpoint saved, Settings shows no caution badge and says "Stays on this Mac" (MeetingStt.svelte:108; the Endpoint row at 120-141 has no HostPill). DESIGN.md:92 says off-device badges are always the caution pill with words. No AC or question covers the badge, so P4 doesn't apply.
- next: Put `<HostPill off={savedProv.off_device} what="audio" />` on the Endpoint row whenever an Endpoint is saved (`kept`). Capture it in both themes.

C14: guilty
- why: MeetingStt.svelte:141 `<button class="btn" …>Remove</button>` has the same class as Test on line 140. A Remove that runs at once elsewhere is `btn quiet sm` (ModelList.svelte:104, 119), and Q19 says this Remove asks for no confirmation.
- next: Change it to `class="btn quiet sm"`.

C15: acquitted
- why: The experiment disproved it. At the 640×420 minimum, the controls wrap to three lines, Remove isn't clipped (`scrollWidth == clientWidth`), and the document is 640 wide (exhibits/settings-meeting-stt-minwidth-*).
- next: none

C16: escalated
- why: R4 (CODE_STANDARDS.md:30, must) says "`domain_verb` in snake_case", and lib.rs:370 `meeting_stt_saved` is added by this diff. Reading A (the last part must be a verb) gives guilty. Reading B (domain first, snake_case) gives acquitted, and existing commands follow reading B (`meeting_stt_local`, `meeting_audio`, `summary_model`, `meeting_page`). I can't tell which reading the rule means.
- next: The user picks a reading, and R4's text is made clearer in this job. Under A, rename it (for example `meeting_stt_saved_get`, which also settles C7's IPC half). Under B, no change.

C17: escalated
- why: Same as C16 for lib.rs:381 `meeting_stt_endpoint`, which pairs with the existing `meeting_stt_local`. Reading A gives guilty and reading B gives acquitted.
- next: Same decision as C16. Under A, rename it (for example `meeting_stt_use_endpoint`, with `meeting_stt_local` left alone or renamed in its own change). Under B, no change.

*Remarks*
- C1, C2 and C3 are one defect. The builder should fix it once in `choose` and `write_up`, plus C3's read-error case in `picked`.
- C12: the HUD's existing `--hud-2` countdown text also measures 4.14:1 on light. That predates this diff, and the HUD has no contrast check.
- I relied on the experiment results as reported and did not rerun them. No processes were left running.

## Retro

### R10: Colours in Svelte styles come from design tokens (`var(--…)`), never hex or `rgba()` literals
- severity: should
- paths: src/**/*.svelte
- why: a literal escapes `design/check-contrast.mjs` and the light/dark token pairs, so a colour that passes in one theme can fail in the other unseen.
- from: C12
- decision: dropped

### R11: A Remove that acts at once, with no confirmation, is `btn quiet sm`; a confirmed destructive Remove is `btn danger`
- severity: should
- paths: src/**/*.svelte
- why: Remove must not look like the row's primary action, and the two kinds are already set by ModelList.svelte and AiProviders.svelte.
- from: C14
- decision: dropped

Skipped: C7 (naming of one feature's functions, no general idiom), C8 (one duplicated serializer, no general idiom), C11 (one piece of copy).
