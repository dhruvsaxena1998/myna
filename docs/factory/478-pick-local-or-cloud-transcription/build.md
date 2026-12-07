## Round 2

Fixes the blocking charges C1 to C5 of trial 1, the owner's rulings Q20 to Q23 (AC62 to AC66), and the small guilty charges C7, C8, C11 to C14. Gate pass on the third run, Rust tests 528 -> 532 passed (11 ignored before and after), UI tests 423 -> 427.

### What changed

- `src-tauri/src/meeting_session.rs` (C1, C2, C3, AC64): `write_up` takes `With` (`Own`, `Pick`, `Ready`). `choose` passes the pick it holds, so the click decides the write-up whether or not `stt::keep` saved it. A failed save calls the new `World::pick_unsaved`, which emits `meeting-stt-unsaved` to the main window. `Own` (Try again, a launch, the countdown's end) fails the write-up with the reason when the pick can't be read (AC65).
- `src-tauri/src/meeting_session.rs` (AC63): `give_way` ends the pending question and writes the meeting up with the default. `Mac::ask` now emits `meeting-stt-ask` to every window, so the main window hears it too (AC62). `MeetingSession::offer` is renamed `ask` (C7).
- `src-tauri/src/meeting_session.rs` tests: AC24 (a stop with nothing recording, and one whose save fails, both with a saved Endpoint, C5), AC64 (a trigger aborts the `stt_pick` UPDATE; a Local click sends nothing; an Endpoint click still uses the Endpoint), AC65 (the `stt_pick` column renamed: Try again and a launch fail with the reason and send nothing), AC63.
- `src-tauri/src/stt.rs`: `picked` returns `Result<Option<Pick>, String>`. NULL, a value that doesn't parse and a missing meeting are no pick; a read error is an error (C3). The AC31 test checks `meeting_stt_endpoint` against the default each step leaves, not against a read of the same key (C4).
- `src-tauri/src/ai.rs`: `feature_set`'s Endpoint branch calls `save_endpoint`, so the stored form is written in one place (C8).
- `src-tauri/src/lib.rs`: a call offer calls `give_way` before the pill shows it (AC63). The command `meeting_stt_saved` is now `meeting_stt_endpoint_get` (C7).
- `src/routes/main/+page.svelte`, `src/lib/Meetings.svelte`, `src/lib/Meeting.svelte`: during the countdown the Meetings list shows the meeting's card and its page says "Waiting for your pick on the pill · N s", both counting down, with no progress (AC62). The page shows why a pick wasn't saved (AC64). It is kept in memory, marked as a `shortcut:`.
- `src/routes/pill/+page.svelte`: a call offer ranks above the question (AC63). The off-device badge uses the new tokens `--hud-caution-text` and `--hud-caution-soft` at weight 600 (C12).
- `design/tokens.css`, `extension/tokens.css`, `design/check-contrast.mjs`: the two HUD caution tokens, and a check that the badge reads at 4.5:1 over the HUD on a white desktop (4.77:1; 10.6:1 on black).
- `src/lib/MeetingStt.svelte`: the Endpoint row carries HostPill whenever an Endpoint is saved (C13), and Remove is `btn quiet sm` (C14). `src/lib/MeetingNotes.svelte`: "the choice of Local or Endpoint after each meeting" (C11).
- Tests: `tests/meetings.spec.ts` (AC62, AC64), `tests/calls.spec.ts` (AC63; the badge's weight and contrast over a white and a black desktop), `tests/meeting-stt.spec.ts` (C13, C14, screenshots `settings-meeting-stt-local-offdevice-{light,dark}.png`; the fake renamed).
- `CODE_STANDARDS.md`: R4 says a command name is snake_case with the domain first, and its last part need not be a verb (AC66). No command is renamed for R4.
- Docs: `docs/wiki/product/stories/05-meeting-capture.md` (the waiting text, a call offer during the question, a pick that can't be saved or read, and the decisions of Q20, Q21 and Q23) and `03-models.md` (the label on the Endpoint row). `README.md` is unchanged: its line on the choice still holds.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `choose` wrote the pick with `stt::keep`, logged a failure, and called `write_up(id, None, true)`. `write_up` then read `stt::picked` (`.ok().flatten()`) and fell back to the default. Now `choose` calls `write_up(id, With::Pick(pick), true)`, and the write-up thread resolves that pick with `stt::resolve` under the database lock (a Keychain read for an Endpoint). If `keep` fails, `World::pick_unsaved` emits `meeting-stt-unsaved` `{ id, error }`, which `main/+page.svelte` keeps in `unsaved[id]` and passes to `Meeting.svelte`. `retry`, `resume` and the countdown's end use `With::Own`: `stt::picked` returns `Err` on a read error, which becomes `Transcriber::Unavailable(reason)`. `retry_local` and `again` use `With::Ready`. In `watch_calls` (lib.rs), `Do::Offer` calls `MeetingSession::give_way`, which takes `pending`, emits `meeting-stt-ask` null and writes the meeting up with `With::Own`. `Mac::ask` uses `emit` (every window). The main window stores the payload in `asking`, refreshes the list when it isn't null, and `Meetings.svelte` and `Meeting.svelte` count down from `asking.at`.
2. **Why this approach:** I followed the judge's `next:` for C1 to C3: the pick is resolved on the write-up thread, because `meeting_stt_choose` is a sync command and would otherwise read the Keychain on the main thread. I chose `With` over a closure argument, and over resolving in `choose`, for that reason. Rejected for AC64: writing the warning to the meeting's `note` column. The write that just failed would probably fail too. Rejected for AC62: a new `meeting-notes` state such as "waiting". That would break AC18 ("no transcribing progress is sent") in spirit, and every `meeting-notes` listener would need to learn it. Rejected for C12: the dark theme's `--caution-*` tokens. They measure 3.75:1 over the HUD on a white desktop.
3. **Assumptions:** That `emit` to every window costs nothing extra for windows that don't listen. If it did, the cost is one small event per stop. That the main window stays loaded while hidden (it does today, `onFocusChanged`), so it hears `meeting-stt-ask`. A main window opened fresh during the countdown shows "Writing up your notes… 0%" until the pick, because nothing asks the backend for the pending question. That the HUD behind the badge is at its lightest as `--hud-bg` over white. Vibrancy and blur over a bright wallpaper weren't measured on a real Mac. That a call offer during the countdown always means a new call. `give_way` ends the question on any offer.
4. **Races & failure:** `give_way`, `take` (pick or countdown) and `ask` all take the question under the `pending` lock, so exactly one of them writes the meeting up. AC63's test checks that a later `choose` is refused. If `keep` fails, the write-up still uses the pick (AC64 test). A Try again or launch after that uses the default, which the page warns about. That warning is in memory only and is lost on relaunch (`shortcut:` comment). A read error of `stt_pick` fails the write-up and sends nothing (AC65 test); the meeting offers Try again. An older build is unaffected: no stored data changed in this round. The new tokens are CSS only.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting_session:: stt::` passes. With round 1's code put back (`With::Own` in `choose`, `.ok()` on the read in `picked`, `use_local` without its `feature_set`), six tests fail: the AC64, AC65 and AC31 tests among them. `pnpm exec playwright test tests/calls.spec.ts tests/meetings.spec.ts tests/meeting-stt.spec.ts` passes. `node design/check-contrast.mjs` gives "all contrast checks pass". `pnpm gate` gives `gate passed`, recorded for tree 180010d. Screenshots: `test-results/main-stt-waiting.png`, `meeting-stt-waiting.png`, `pill-stt-badge.png` and `settings-meeting-stt-local-offdevice-{light,dark}.png`.
6. **Blast radius:** `write_up`'s callers: `ask`, `give_way`, `choose`, `retry`, `retry_local`, `again` and `resume`. `stt::picked`'s callers: `write_up` and tests. Every call offer from the watcher now calls `give_way`, which does nothing when no question is pending. `meeting-stt-ask` now reaches the main window and the Settings window too; Settings doesn't listen. The command `meeting_stt_saved` was renamed `meeting_stt_endpoint_get`; its only caller, `MeetingStt.svelte`, and the test fake are updated. The new `--hud-caution-*` tokens are used only by the pill page. `extension/tokens.css` is a copy, as its test requires.
7. **Not tested:** Not test-first. The new tests and the code went in together, because the tests call new API (`give_way`, `pick_unsaved`). I showed that they bite by putting round 1's fallbacks back (6 failing). Not run in the real app: a full disk, a broken `stt_pick` column, a real call during the countdown, or the badge over a real light wallpaper with vibrancy. A main window opened fresh during the countdown doesn't show the waiting text (assumption 3). AC62's list card counts down on a 1 s tick, so it can lag the pill by up to a second. The pill's neutral "Stays on this Mac" badge (`--hud-2` on `--hud-fill`) wasn't changed; C12 charged only the caution badge.

### Gate

- app builds: pass (51 s)
- Rust tests: pass (72 s), 532 passed, 11 ignored (before: 528 passed, 11 ignored)
- clippy: pass (23 s), 10 lib and 13 test warnings, the same counts as round 1, none on a changed line
- frontend types: pass (7 s)
- unit tests: pass (34 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (139 s), 427 passed (before: 423)

The first run failed at extension tests: `extension/tokens.css` must be a copy of `design/tokens.css`, and it was copied. The second failed at UI tests: `tests/meeting.spec.ts` "the recording pill shows Recording, the timer…" read `1:10` for `1:05`, a timing test this round doesn't change. It passed 5 of 5 alone, and the third run passed.

<details><summary>Last lines of each check</summary>

```
app builds:
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.03s
       Built application at: src-tauri/target/debug/myna
app builds: pass (51s)
Rust tests:
test result: ok. 532 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 10.61s
Rust tests: pass (72s)
clippy:
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
clippy: pass (23s)
frontend types:
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (7s)
unit tests:
ℹ tests 66
ℹ pass 66
ℹ fail 0
unit tests: pass (34s)
extension tests:
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (1s)
UI tests:
  ✓  427 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (491ms)
  427 passed (2.3m)
UI tests: pass (139s)
gate passed
the pass is recorded for tree 180010d
```

</details>

### Left running

None.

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
