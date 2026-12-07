## Round 1

Gate pass on the second run, Rust tests 506 -> 528 passed (11 ignored before and after), UI tests 413 -> 423.

### What changed

- `src-tauri/src/storage.rs`: one migration step, `ALTER TABLE meeting ADD COLUMN stt_pick TEXT;`, and the AC56 test. `migrations_only_add` is not edited.
- `src-tauri/src/ai.rs`: the key `meeting_stt_offer` (`OFFER`), `save_endpoint`, `stt_test(…, as_default)` that writes `OFFER` and writes `STT` only when `as_default`, and `remove` that deletes an `OFFER` pointing at the removed provider. `find` is now `pub(crate)`. AC57 test; the older `stt_test` tests pass `true`, today's behaviour.
- `src-tauri/src/stt.rs`: `offer` and `offered` (the saved Endpoint), `use_local` that copies `STT` to `OFFER` before deleting it, `use_endpoint`, `forget` (Remove), and `picked` and `keep` for `meeting.stt_pick`. Tests for AC27 to AC34, AC46, AC53, AC58.
- `src-tauri/src/meeting_session.rs`: the pending question (`Mutex<Option<Pending>>`), the countdown (a field, 10 s in the app), `offer` called by `stop`, `take`, `choose`, `World::ask` (`meeting-stt-ask` to the `pill` window), `write_up` that reads the meeting's pick first, and `again` that clears it. 15 tests for AC10, AC12 to AC20, AC22 to AC26, AC34, AC44 to AC55.
- `src-tauri/src/meeting.rs`: a `#[cfg(test)]` `without_backoff()` only, so the session tests can fail an Endpoint without 2 s waits. The design listed this file as unchanged; nothing outside tests changes.
- `src-tauri/src/lib.rs`: the commands `meeting_stt_saved`, `meeting_stt_endpoint`, `meeting_stt_remove`, `meeting_stt_choose`, the `as_default` argument of `meeting_stt_test`, all registered; the session gets its 10 s countdown.
- `src/lib/Pill.svelte`, `src/routes/pill/+page.svelte`, `src/lib/meetings.ts`: the `stt-ask` state, the two buttons with HostPill restyled for the HUD, the countdown from the backend's `at`, and the rules for when the question goes (AC42, AC43).
- `src/lib/MeetingStt.svelte`: Transcribe with is the default; the Endpoint row shows whenever a provider takes audio; a passing Test asks for the default only when the row says Endpoint; Remove. `src/lib/MeetingNotes.svelte`: Show the recording pill's description says the question still shows.
- Tests: `tests/calls.spec.ts` (5 new, AC1 to AC9, AC11, AC42, AC43); `tests/meeting-stt.spec.ts` (5 new for AC37, AC39, AC59 to AC61, AC40's screenshots). Changed by Q10 (a): "the Local model is the default…" (the Endpoint row now shows, so it checks there's no Remove instead of no Test), "an OpenRouter model is picked…" (`asDefault: true` in the calls), "back to Local model saves at once…" (now keeps the Endpoint and goes back with no Test, AC38), "Models: Transcribe with comes first…" (the Endpoint row beside the Local model row). `tests/meeting.spec.ts` "Models: the speech-to-text model…" now counts four rows. The pill page's listener count goes from 12 to 13 in `calls.spec.ts`, `pill.spec.ts` (twice) and `meeting.spec.ts` (ten times).
- Docs: `README.md` (a line under Planned, beside meeting notes), `docs/wiki/product/stories/05-meeting-capture.md` and `03-models.md`.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `MeetingSession::stop` called `write_up(id, None, true)`, which resolved `meeting_stt_endpoint` on its thread. Now `stop` calls `offer(id)`: it reads `stt::saved` and `stt::offer` under the database lock and releases it. With no usable Endpoint, or a default that is Not set, it calls `write_up` at once as before. Otherwise it stores `Pending { id, provider, model }` in `MeetingSession.pending` and emits `meeting-stt-ask` (`{ id, at, default, name, off }`) to the `pill` window while holding that lock. Then a thread sleeps for `countdown` and calls `take(id)`. A click on the pill invokes `meeting_stt_choose` → `choose(id, endpoint)` → `take(id)` → `stt::keep` writes `meeting.stt_pick` → `write_up`. `take` sends `null` to the pill. Whoever takes the pending question first starts the write-up; the other gets `None`. `write_up` with no transcriber now resolves `stt::picked(db, id)` through `stt::resolve`, so Try again (`retry`) and a launch (`resume`) use the pick. Storage: `setting.meeting_stt_endpoint` is the default, as before; `setting.meeting_stt_offer` is the saved Endpoint; `meeting.stt_pick` is the pick. Settings reads `meeting_stt_get` (unchanged) and `meeting_stt_saved` (new).
2. **Why this approach:** I followed design.md. Two alternatives came up. A timer in the page was rejected because a hidden or never-drawn pill would leave a meeting waiting (Must never 4). An `Option` returned from `stop` for the caller to handle was rejected because the seven stop paths would each need the same code (AC21). For the `{"kind":"local"}` form of AC46, `stt::keep` writes that literal. I didn't add `skip_serializing_if` to `Pick::Local`, because that would change what `meeting_stt_get` returns (AC36).
3. **Assumptions:** That emitting a Tauri event doesn't block, since `offer` and `take` emit while holding `pending`. If it blocked, the stop thread would wait on the webview, but no deadlock follows: `ask` takes neither lock. That the pill webview is loaded when the event comes. If it isn't, the countdown still runs out and the default writes the meeting up (AC14, AC15). That `ai::off_device(url)` is enough for HostPill on the pill. That a 720 px pill window fits a 160 px name; AC9's test runs at 720 px.
4. **Races & failure:** A pick and the countdown's end: both go through `take` under one lock, and only one gets the pending question (AC16 test, and five rounds with a 1 ms countdown). Two stops close together: `replace`/`take` of the earlier question happen under the same lock as the emit, so the earlier meeting is written up exactly once and the pill ends on the later question (AC20). A quit or crash during the countdown leaves the meeting `recorded` with no pick, and `resume` writes it up with the default and doesn't ask (AC25). If `stt::keep` fails in `choose`, the meeting is written up with the default and the error goes to stderr, so it never waits. An older build on this data sees `meeting_stt_endpoint` only while the default is Endpoint (AC31 runs the actions in four orders), ignores `meeting_stt_offer` and `meeting.stt_pick`, and its inserts into `meeting` still work (AC56). Builds up to 0.0.2-beta.7 refuse the newer `user_version`, as for every migration.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml -- stt:: meeting_session:: storage::` gives `ok`, 0 failed. `pnpm exec playwright test tests/calls.spec.ts tests/meeting-stt.spec.ts` gives all passed. `pnpm gate` gives `gate passed`, with the pass recorded for tree 9d927f2. Screenshots from the UI tests: `test-results/pill-stt-choice-local-dark.png`, `pill-stt-choice-endpoint-dark.png`, `settings-meeting-stt-saved-light.png` and `-dark.png`.
6. **Blast radius:** `MeetingSession::new` gains an argument (lib.rs and the test rigs). Every caller of `stop` (the notes switch, the call watcher, `call_stop`, quit, `toggle`) now gets the question when an Endpoint is saved. `write_up` callers: `retry` and `resume` now read the pick; `retry_local` and `again` pass a transcriber and don't read it. `again` clears `stt_pick`. `ai::remove` also deletes `meeting_stt_offer` when it points at the removed provider. `meeting_stt_test` needs `asDefault`; its only caller is `MeetingStt.svelte`. Meeting.svelte's Transcribe again still reads `meeting_stt_get`, unchanged.
7. **Not tested:** Tests were written alongside the code, not strictly red first. The first run had 4 failing, all test bugs (backoff waits, counting progress at 0 as a start). AC24's "save fails" half isn't tested: `Meetings::stop` can't be made to fail from the session tests, and the code path is the same `None` as before. AC19 and AC51's "key gone from the Keychain" are tested as "provider removed", the same `Unavailable` path. AC49's "keeps the chunks the Endpoint already did" relies on the existing `keep_done` path, which `meeting.rs` tests; the session test checks that the Endpoint is used and the default stays Local. The real pill window wasn't checked on Liquid Glass or with a real meeting. `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (a 40 ms timing test that this job doesn't change) failed once in 17 loaded runs and passed in both gate runs.

### Gate

- app builds: pass (34 s)
- Rust tests: pass (37 s), 528 passed, 11 ignored (before: 506 passed, 11 ignored)
- clippy: pass (16 s), 10 lib and 13 test warnings, none in a changed file (the same files as on `main`: agent, download, folders, echo, markdown)
- frontend types: pass (5 s)
- unit tests: pass (34 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (99 s), 423 passed (before: 413)

The first gate run failed at UI tests: `tests/meeting.spec.ts` "Models: the speech-to-text model…" counted four rows where it expected three, because the Endpoint row now shows (AC59). The test was updated, and the second run passed.

<details><summary>Last lines of each check</summary>

```
=== app builds
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.85s
       Built application at: src-tauri/target/debug/myna
app builds: pass (34s)
=== Rust tests
test result: ok. 528 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.40s
   Doc-tests myna_lib
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (37s)
=== clippy
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.10s
clippy: pass (16s)
=== frontend types
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
=== unit tests
ℹ tests 66
ℹ pass 66
ℹ fail 0
unit tests: pass (34s)
=== extension tests
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (1s)
=== UI tests
  ✓  422 tests/pill.spec.ts:226:1 › a new dictation clears the question (268ms)
  ✓  423 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (447ms)
  423 passed (1.6m)
UI tests: pass (99s)
gate passed
the pass is recorded for tree 9d927f2
```

</details>

### Left running

None.
