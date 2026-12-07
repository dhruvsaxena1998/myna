---
tier: high
blocking: [C37, C42, C43, C44]
charges:
  C35: guilty
  C36: escalated
  C37: guilty
  C38: acquitted
  C39: guilty
  C40: guilty
  C41: guilty
  C42: escalated
  C43: guilty
  C44: guilty
  C45: guilty
  C46: guilty
  C47: acquitted
---

## Verdict

Tier high. Blocking: C37, C42, C43, C44. Trial 2's C18, C19 and C22 are fixed, red then green. This was the third build round, so the open charges go to the owner. C36 and C42 are escalated.

- C37: at launch, the "couldn't be saved" note is sent before the main window listens and is lost (correctness).
- C42: a pick file that a failed Delete left behind is used by the next meeting with the same id, which sends its audio to the Endpoint while the default is Local (security, escalated).
- C43: a pick file that can't be removed brings back a pick that Transcribe again cleared, on Try again and at launch (correctness).
- C44: a recording started during a slow Delete or Clear all can inherit the deleted meeting's unsaved pick (correctness).

## Tier

**High** (second retrial). Target: the round 3 diff, `534cf64..HEAD`, with trial 2's blocking charges C18, C19 and C22. Rows of `risk.md` the new lines match:

- Stored data (high): a new file `meetings/<id>/stt_pick.json` beside the recording, written when the database refuses a pick, read at launch and on Try again, then removed.
- User data loss (high): the diff deletes that file, and Delete drops an unsaved pick.
- Concurrency (high): the new `end` helper for the pending question under its lock, and the in-memory map of unsaved picks in the meeting session.
- IPC (medium): `meeting_stt_endpoint_get` renamed `meeting_stt_offered`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. This is the second retrial: any charge still open after it goes to the owner, whatever the tier.

## Testimony

### Author witness (build.md Round 3, oath)

1. **Architecture:** Before, `choose` saved the pick with `stt::keep` and, on failure, only emitted `meeting-stt-unsaved`. `retry`, `resume` and the countdown's end used `With::Own`, which read `stt::picked` and got no pick, so the default ran. Now `choose` calls `save_pick(db, id, pick)` under the database lock and then `write_up(id, With::Pick(pick))`. If `stt::keep` fails, `save_pick` stores the pick in `MeetingSession::unsaved` (a `Mutex<HashMap<i64, Pick>>`), writes it to `meetings/<id>/stt_pick.json` and emits `meeting-stt-unsaved` with the new words. In `write_up`'s thread, `With::Own` calls `unsaved(id)`: the map, then the file. If it finds a pick, it calls `save_pick` again and uses that pick; with none, it calls `stt::picked` as before. A successful save calls `drop_unsaved`, which removes the map entry and the file. `again` calls `drop_unsaved` after clearing the column, and `delete` prunes the map. In the main window, `unsaved[id]` is deleted when `meeting-notes` for that id is not "transcribing". `end(&mut Option<Pending>)` is the one place that takes the question and emits `ask(None)`; `give_way` calls it on a guard that lives to the end of its statement.
2. **Why this approach:** Q24 (b), the owner's choice: memory covers Try again, and the file covers a relaunch. I save in `choose` synchronously, as before, so the tests that read `stt_pick` right after a click hold, and the note is sent before "transcribing". Rejected: saving only on the write-up thread, since it would change when the pick lands. Rejected: a new table or column for unsaved picks, since the database is what refused. For C25, I reused `--hud-fg` instead of adding tokens, because it already reaches 4.6:1. For C27, `aria-hidden` on the number, the judge's first suggestion, keeps the existing locators. For C33, I picked a 1 s tick for the page, the list's rate, and didn't lift `now` into the route.
3. **Assumptions:** That the meeting's folder exists and is writable when the database refuses. If it isn't, only memory holds the pick, a relaunch loses it, and the default runs; Q24 (b) accepts that ("only a disk that refuses both writes loses it"), and stderr says so. That nothing but Myna writes `stt_pick.json`; a file that won't parse fails the write-up, and Transcribe again clears it. That a deleted meeting's id can come back (`INTEGER PRIMARY KEY` without AUTOINCREMENT): that is why Delete prunes the map, and the folder goes with the meeting. If removing the folder fails (`let _`), a stale file could reach a new meeting with the same id. I don't know how likely that is. That a 4.6:1 margin holds on real vibrancy: measured from the tokens, not on a Mac.
4. **Races & failure:** `save_pick` runs under the database lock and takes the `unsaved` lock inside it. `delete` takes them one after the other, never nested the other way, so there is no lock-order inversion. `end` emits under `pending`, so a stop's `ask(Some)` can't be followed by a stale `None` (AC70 test). Suppose the app quits after the file is written: the launch's `resume` reads it, saves it and deletes it (AC68 test). If the app quits between the save and the delete, the file and the column hold the same pick, which is harmless. An older build ignores `stt_pick.json`, doesn't read `stt_pick` and uses its setting, as before. Delete, in either build, removes the folder. No schema, key or stored value an older build reads has changed.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting_session:: stt::` reports 63 passed. Before the fix, 5 failed: AC67, AC68, AC70, the AC64 note, and the clock flake below. `pnpm exec playwright test tests/meetings.spec.ts tests/calls.spec.ts tests/meeting-stt.spec.ts tests/pill.spec.ts tests/meeting.spec.ts` reports 134 passed. `node design/check-contrast.mjs` reports "all contrast checks pass". `pnpm gate` reports "gate passed".
6. **Blast radius:** `write_up`'s `With::Own` path (`ask`'s earlier meeting and countdown, `give_way`, `retry`, `resume`) now reads the map and does a file read, which usually finds nothing. `again` and `delete` now drop unsaved picks. `Meetings::pick_file` is new and has no other callers. The renamed command has one caller (MeetingStt.svelte) and one test fake. `left` is used in three places. The pill's neutral badge text is brighter, and the caution badge is unchanged. The page's countdown ticks at 1 s instead of 250 ms.
7. **Not tested:** Not run in the real app, with VoiceOver, on a real full disk, or with real vibrancy over a light wallpaper. The case where both the database and the file write fail is covered by reading only: memory holds the pick for Try again, and a relaunch uses the default, as Q24 accepts. No test covers a file that can't be removed. The tests and code for AC67, AC68 and AC70 were written first and ran red (5 failing, one of them a pre-existing timing flake); the C25, C27 and C33 tests went in with the code. The first gate run failed on `a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, a 40 ms timing test this round doesn't touch. It also failed once on the round 2 tree in this session, at a load average of about 10 from other jobs. It passed 20 of 20 alone and 5 of 5 with its module.

### Fresh witness (from the code alone)

1. **Architecture:** `meeting_session.rs`: a new field `unsaved: Mutex<HashMap<i64, stt::Pick>>`. `choose` calls the new `save_pick(db, id, pick)`: it tries `stt::keep`; on success `drop_unsaved` clears the map entry and removes the file; if the database refuses, it inserts the pick into `unsaved`, writes `serde_json(pick)` to `Meetings::pick_file(id)` (new in `meeting.rs`: `<data>/meetings/<id>/stt_pick.json`), and emits `meeting-stt-unsaved` through `World::pick_unsaved` with "Your pick (<Local | provider name from ai::find>) couldn’t be saved: <e>. Myna still uses it for this meeting."; a failed file write is only `eprintln!`. `write_up` for `With::Own` (`retry`, `resume`, the countdown, `give_way`, `ask`'s paths), on its thread under the db lock: `this.unsaved(id)` first (memory, then the file; missing file = no pick; unreadable or unparseable file = error, write-up fails "Couldn't read the meeting's pick"); a found pick runs `save_pick` again; only then `stt::picked`. `again` calls `drop_unsaved` after `stt::keep(None)`. `delete` prunes `unsaved` after `meetings.delete`, keeping unfinished meetings' entries. New `end(&mut Option<Pending>)` takes the pending question and calls `world.ask(None)`; `stop`/`ask`, `take` and `give_way` call it under the `pending` lock. State: `meeting.stt_pick`, `unsaved` (memory), `stt_pick.json` (disk). Frontend: `main/+page.svelte` deletes `unsaved[id]` on any `meeting-notes` not "transcribing"; `Meeting.svelte` and `Meetings.svelte` use `left()` from `meetings.ts` with the seconds in an `aria-hidden` span, page ticks 1 s; the pill imports `left as secsTo`, HostPill text `--hud-2` → `--hud-fg`; `meeting_stt_endpoint_get` → `meeting_stt_offered`; `check-contrast.mjs` checks `hud-fg` on `hud-fill` over white and black.
2. **Why this approach:** Q24 (b) over (a) memory only (a relaunch would use the default) and failing Try again and launch (manual restart). Beside the recording: Delete's `remove_dir_all` removes it, no migration. Q25 (a). `give_way` under the lock matches `ask` and `take` (C22). Not chosen as far as visible: background retry of the save, a settings key; rationale unknown.
3. **Assumptions:** (a) When the database refuses, the disk still takes a small file. A full disk, read-only volume or I/O error likely breaks both; then only `eprintln!`, a relaunch uses the default (maybe the Endpoint), and nothing on the page says the file failed. (b) `meetings/<id>/` exists when `save_pick` runs. (c) `stt::picked` turns a bad stored value into no pick (`serde_json::from_str(&v).ok()`, stt.rs:87, unchanged this round): a corrupt or newer-kind `stt_pick` silently becomes `None` and the default runs; the file path fails loudly (P5), the database path doesn't. (d) `drop_unsaved` ignores `remove_file` errors: a file left behind wins over the database on every later `With::Own` write-up, so after `again` cleared the pick on purpose, it brings the old pick back. (e) `resume` may emit `meeting-stt-unsaved` before the main window listens: cosmetic. (f) Emit order unsaved note, then "transcribing": holds.
4. **Races & failure:** Lock order db then `unsaved`; `pending` then emits; no inversion found. In edition 2024 `give_way`'s `if let` guard lives through the then-block, so `write_up` is spawned while `pending` is held: harmless. `write_up` holds the db lock during file I/O: slower, correct. Crash between a refused `keep` and the file write: pick lost, default at relaunch. After the file write: `resume` uses it. After the database takes it but before `remove_file`: both agree. Two write-ups both `save_pick`: idempotent. Delete during a write-up: refused, `retain` keeps entries. Reused ids: `retain` and `remove_dir_all` cover it. AC70 race fixed. Older builds ignore `stt_pick.json`, see NULL, use the default (wiki says so); no schema change.
5. **Proof:** `cargo test --lib meeting_session` with the new tests `an_unsaved_local_pick_holds_on_try_again_and_is_saved_once_the_database_works`, `an_unsaved_pick_is_kept_beside_the_recording_and_a_launch_uses_it`, `transcribe_again_and_delete_drop_an_unsaved_pick`, `give_way_tells_the_pill_under_the_pending_lock_so_a_newer_question_stays`, and the updated choose test; Playwright meetings, calls, meeting-stt specs; `node design/check-contrast.mjs`; `pnpm check`, clippy, `pnpm gate`. None run.
6. **Blast radius:** every `With::Own` write-up checks memory and the file first (one NotFound read under the db lock on the normal path). `again` and `delete` change. `Meetings::pick_file` new and public. The command rename (no other callers). The on-device badge colour. The contrast script checks more pairs. The page note is cleared by any non-"transcribing" `meeting-notes`.
7. **Not tested:** the file write failing too; `remove_file` failing and a stale file overriding `again`; `stt::picked` silently ignoring an unparseable stored pick (only the file path is tested); an Endpoint pick surviving a relaunch through the file (only Local tested); Clear all pruning `unsaved`; the note lost when `resume` emits early; the AC70 test's timing (50 ms vs 200 ms) may flake under load; the `left()` helper beyond the text; real VoiceOver; an older build on data with the file.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | **T3L1:** both say a disk that refuses the file too loses the pick on relaunch and the default runs; the author says Q24 (b) accepts it ("only a disk that refuses both writes"), the fresh witness says nothing on the page tells the user. **T3L2:** `stt::picked` still turns an unparseable stored `stt_pick` into no pick (stt.rs:87) while the file path fails (fresh only). **T3L3:** a file `remove_file` couldn't delete wins over the database later and can bring back a pick that Transcribe again cleared (fresh; the author names the reused-id variant). |
| 4 Races | agree; the fresh witness adds that `give_way`'s guard lives through the spawn (harmless). |
| 5 Proof | **T3L4:** the author reports runs; the fresh witness ran none. |
| 6 Blast radius | agree |
| 7 Not tested | **T3L5:** an Endpoint pick surviving a relaunch through the file; Clear all pruning `unsaved`. **T3L6:** the AC70 test's timing may flake under load; the clock test flaked in the gate. **T3L7:** real VoiceOver and vibrancy. |

## Evidence, phase zero

70/70 proved (verify.md, Round 3). Done-checks at `4f09c5c`: `cargo test` 536 passed, 0 failed; `pnpm check` clean; `test:unit` 66/66; `test:ui` 428/428; contrast check passes; clippy has no warning on a line this job added.

Trial 2's blocking charges, red on the old `write_up`, green now:

| Case | Old (red) | Now (green) |
|---|---|---|
| C18/C19, `retry` | `bodies=1 endpoint=Some("Cloud")` | `bodies=0 picked=Some(Local)` |
| C18/C19, `resume` | `bodies=1 endpoint=Some("Cloud")` | `bodies=0 picked=Some(Local)` |
| C18/C19, relaunch with only `stt_pick.json` | `bodies=1 endpoint=Some("Cloud") file_after=true` | `bodies=0 picked=Some(Local) file_after=false` |
| C22, `ask(None)` slowed 200 ms while meeting 2 stops | AC70 test red | last ask is meeting 2's |

File experiments: an unreadable `stt_pick.json` (a directory, mode `000`, `{`) fails the write-up with no fallback and nothing sent. The file is gone once the database takes the pick. Delete removes it and the memory entry.

Exhibits: `meeting-stt-unsaved-{running,ended}-*`, `pill-stt-onmac-badge-*` (4.64:1 over white), `main-stt-countdown-aria-*`, `meeting-stt-countdown-aria-*`.

The pre-existing `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed 5 times in 19 runs, once on clean code. The job doesn't touch it; no charge.

### C35 (T3E1): The AC62 UI test doesn't pin the seconds on the list or the page: a countdown shown 2 s too high still passes
- prosecutor: evidence
- class: quality
- where: tests/meetings.spec.ts:175-190
- evidence: `page.clock.install()` with no pause, so the retrying `toHaveText("… · 10 s")` waits until the wrong number ticks down to the right one. With `left(...) + 2` in Meetings.svelte:194 and Meeting.svelte:597 the test still passes (`1 passed (4.6s)`). Only `calls.spec.ts` catches a wrong shared helper. Fix: `page.clock.pauseAt(...)` before the emit, then `runFor`.
- experiment: none

## Charges

Phase one: standards and compatibility filed no charges. Phase-one ids are kept in brackets.

### C35: The AC62 UI test doesn't pin the seconds on the list or the page: a countdown shown 2 s too high still passes
See *Evidence, phase zero* (T3E1). prosecutor: evidence; class: quality; where: tests/meetings.spec.ts:175-190; experiment: none.

### C36 (T3X1): A pick that Myna can't read, saved beside the recording, makes the write-up fail for good, and the page offers only Try again, which fails the same way every time
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting_session.rs:278 (`unsaved`), with src/lib/Meeting.svelte:592-595
- evidence: An unparseable or unreadable `stt_pick.json` fails the write-up with "Couldn't read the meeting's pick: <raw serde/io error>" (phase zero: "EOF while parsing an object at line 1 column 1"). The failed state shows that and a primary Try again (Meeting.svelte:594). Try again goes through `With::Own`, hits the same file and fails again, every time. The only way out is Transcribe again (Meeting.svelte:616, runs `drop_unsaved`), and the message doesn't point there. AC65 pins failing with the reason and sending nothing; it doesn't pin the words or a button that can't succeed. Expected: words a person can act on, and Try again hidden or pointing to Transcribe again.
- experiment: Write `{` into `meetings/<id>/stt_pick.json` for a `recorded` meeting, relaunch, screenshot the failed state; click Try again, screenshot again.
- precedent: P5
- spec-change: yes

### C37 (T3X2): At launch, the note "Your pick (…) couldn't be saved" is probably sent before the main window listens, so the launch write-up AC69 covers shows no note
- prosecutor: ux
- class: correctness
- where: src-tauri/src/lib.rs:1838 (`resume()` in `setup`), src-tauri/src/meeting_session.rs:288-302 (`save_pick` emits `meeting-stt-unsaved`), src/routes/main/+page.svelte:137
- evidence: Round 3 adds a launch path that reads `stt_pick.json` and, if the database still refuses, emits the note again from the write-up thread within milliseconds of `setup`, before the main window's JS has registered its listener. AC69 covers any write-up whose pick couldn't be saved; its tests cover only `choose` and `retry`. Inferred from `setup` order, not observed.
- experiment: In a dev build, refuse `stt_pick` (trigger `no_stt_pick`), leave a meeting `recorded` with a Local `stt_pick.json`, relaunch, open the meeting's page during the write-up, screenshot. Check whether the listener sees the event at all.

### C38 (T3X3): When the database and the file both refuse the pick, the note still promises "Myna still uses it for this meeting", and a relaunch then quietly uses the default, which can be the Endpoint
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting_session.rs:294-302
- evidence: When the file write fails too, the only trace is an `eprintln!` (:296). The note is the same as when the file was written; it goes when the write-up ends and lives only in memory (+page.svelte:36). A relaunch before a save uses the default; with the default on Endpoint the audio goes to the cloud, and nothing tells the person. Q24 (b) accepted the loss but neither Q24 nor Q25 decided whether the person is told. Expected: in that case the note adds that a relaunch will use the default.
- experiment: none
- precedent: P4 (the loss is pinned by Q24; the words of the warning in that case are not)
- spec-change: yes

### C39 (T3U1): The C25 fix makes the neutral "Stays on this Mac" badge look exactly like the pill's non-primary "Local" button, and it no longer follows DESIGN.md's neutral badge
- prosecutor: ui
- class: quality
- where: src/routes/pill/+page.svelte:276 (`.host :global(.pill)`: `background: var(--hud-fill); color: var(--hud-fg)`), compared with :262 (`.act`)
- evidence: In exhibits/pill-stt-onmac-badge-{light,dark}.png, "Local" (a button) and "Stays on this Mac" (a badge) are two grey capsules with the same fill and text; only height and size tell them apart, so the badge reads as a third choice. DESIGN.md:92 defines the neutral badge as `--fill-hover` / `--text-2`. Fixes that keep 4.5:1: drop the fill and keep `--hud-fg`, or add a brighter HUD neutral-badge text token asserted in check-contrast.mjs.
- experiment: On the pill's choice with an on-device Endpoint, light and dark, read the computed `background-color` and `color` of `.act:not(.primary)` and `.host .pill`; confirm they are identical.

### C40 (T3A1): A meeting's pick now lives in three stores (the `stt_pick` column, the `unsaved` map, `stt_pick.json`) and no one module owns them; the read order lets the least trusted copy win
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:274-310, :474-484, :358; src-tauri/src/meeting.rs:969-972; src-tauri/src/stt.rs:84-99
- evidence: `stt.rs` encodes the column (`keep` special-cases `Pick::Local{model:None}`), `save_pick` encodes the file with plain `serde_json::to_vec`, so one value has two encodings. `meeting.rs` gives only a path; `Meetings::delete`'s `remove_dir_all` (:1123, `let _`) removes the file without knowing it. `meeting_session.rs` does raw `std::fs` I/O and decides precedence. `write_up` reads the copies before the database and `drop_unsaved` swallows `remove_file` errors, so a file that wasn't removed outranks the database even after `again` cleared the pick (Q12 (a), AC55). Deeper fix: one owner holding the column, map and file, with one encoder, reporting a failed removal.
- experiment: `chmod 500` the meeting folder after a refused pick creates `stt_pick.json`, let the database work again, run `again(id, Local)` to completion, make the meeting unfinished and `resume`. Does the old pick come back?
- precedent: P5

### C41 (T3A2): The Delete half of the new test checks a private field, not behaviour, and Clear all isn't tested
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:1814-1831, against :358
- evidence: :1823 and :1831 assert `s.unsaved.lock().unwrap().is_empty()`. No test checks that a new meeting reusing a deleted id is written up with the default. The `retain` branch for Clear all (`id` none) is never run by a test (T3L5).
- experiment: none

### C42 (T3S1): A `stt_pick.json` left behind by a failed Delete is used by the next meeting that reuses the id, so that meeting's audio can go to a cloud Endpoint the user never picked for it
- prosecutor: security
- class: security
- where: src-tauri/src/meeting.rs:1121-1123 (with meeting_session.rs:274-281 and 476-481, meeting.rs:884)
- evidence: `meeting.id` is `INTEGER PRIMARY KEY` without AUTOINCREMENT (storage.rs:27), so deleting the newest meeting frees its id. `Meetings::delete` ignores `remove_dir_all` errors (:1123). `start` reuses the folder with `create_dir_all` (:884), keeping its contents. On the next meeting with that id, every `With::Own` write-up reads the file before the database and saves the file's pick into the new row. The new meeting's audio goes to the Endpoint named in an old meeting's refused pick while the default is Local and nobody picked (*Must never happen* 1 and 2).
- experiment: Default on Endpoint, refuse `stt_pick`. Stop meeting A (newest), click Endpoint so the file holds it, let the write-up end, drop the trigger. `chflags uchg meetings/<A>/stt_pick.json`. Delete A. Set default to Local, start and stop a new meeting, check its id equals A, let the countdown end. Expect if guilty: an Endpoint body recorded and the new row's `stt_pick` is the Endpoint pick. Fix direction: `start` removes any `stt_pick.json` in the folder it opens (or fails), or the file records the meeting's `started` and is ignored on mismatch.
- precedent: P5

### C43 (T3S2): `drop_unsaved` swallows a failed `remove_file`, and since the file outranks the database, a pick that Transcribe again cleared comes back on the next Try again or launch
- prosecutor: security
- class: correctness
- where: src-tauri/src/meeting_session.rs:306-308 (from `again` at about :336, and `save_pick`'s success path)
- evidence: `again` clears the column, then `drop_unsaved` empties the map and does `let _ = std::fs::remove_file(...)`. If removal fails the file stays. If `again`'s `With::Ready` write-up fails, Try again (or a launch) reads the file, re-saves and uses the old pick, never reaching the cleared column or the setting. With an old Endpoint pick in the file and the setting on Local, Try again after Transcribe again sends the audio to the Endpoint. A locked or immutable file fails only the remove.
- experiment: Default on Local, Endpoint saved. Refuse `stt_pick`, click Endpoint so the file holds it, let the write-up finish, drop the trigger. `chflags uchg` the file. `again(id, Local)` with the Local model failing, then `retry(id)`. Expect if guilty: an Endpoint body recorded. Fix direction: `drop_unsaved` returns the error unless `NotFound`, and `again` fails with it.
- precedent: P5

### C44 (T3K1): Delete and Clear all can keep a deleted meeting's unsaved pick and give it to a new meeting that reuses the id, which the comment at :357 says this code prevents
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:356-358 (`delete`), with meeting.rs:1100-1125 and meeting.rs:878-879; storage.rs:27
- evidence: `delete` reads `left = unfinished()` only after `Meetings::delete` has run `remove_dir_all` on every deleted folder (seconds on a Clear all of large recordings). The retain rule `id.is_some_and(|id| id != *m) || left.contains(m)` can only keep `m == id` when id X was reused: (1) X is the highest id with an unsaved pick in memory; (2) delete X or clear all; (3) before `unfinished()` runs a recording starts and the `INSERT` reuses X; (4) X is `recording`, so in `left`, so the entry is kept; (5) the new meeting's `With::Own` write-up reads memory first and uses and saves the deleted meeting's pick. Old pick Endpoint + default Local → audio leaves the Mac unchosen (Must never 2). Fix: `Meetings::delete` returns the deleted ids and `retain(|m, _| !deleted.contains(m))`, or `drop_unsaved` each.
- experiment: `offering(true, LONG, heard)` rig, default on Endpoint. `refuse(&s,"stt_pick")`, `s.choose(id,true)` for the max id, wait for FollowUp, `DROP TRIGGER no_stt_pick`. Second thread spins until `SELECT COUNT(*) FROM meeting WHERE id=X` is 0, then `INSERT INTO meeting(started,state) VALUES(0,'recording')`. Put several MB in `meetings/X/`. `s.delete(Some(X))`, join. Assert `s.unsaved` contains X and the new row has id X. Default to Local, row to `recorded`, `s.resume()`, assert `bodies` non-empty. Variant with `delete(None)`.
- precedent: P5

### C45 (T3K2): The AC70 test depends on a 50 ms sleep, so under load it fails on correct code
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting_session.rs:1835-1855 (sleep at :1848)
- evidence: The test only checks the fix if the spawned thread is inside `end`, holding `pending`, before `s.stop()` runs 50 ms later. Otherwise the order flips and both asserts fail on correct code. A 40 ms-tick test in this module already flaked 5/19 under load (T3L6). Fix: the scripted `ask` signals entry into the slow branch and `s.stop()` waits for it.
- experiment: Add `sleep(80 ms)` at the start of the spawned closure, before `SLOW_END.set(true)`, on fixed code. Expected red. Optionally run the module 50 times beside a CPU hog.

### C46 (T3K3): At launch, the "couldn't be saved" note is likely emitted before the main window listens, so the page never shows it for that write-up
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting_session.rs:366-368, src-tauri/src/lib.rs:1838, src/routes/main/+page.svelte:137
- evidence: Same mechanism as C37, filed independently: `resume` → `write_up` → `save_pick` → `pick_unsaved` (:302) emits a few ms after setup; the listener attaches after JS loads, and `unsaved` has no getter. Impact limited: the database must keep refusing across the relaunch while the file write succeeded.
- experiment: As C37, or log the emit time against when `listen("meeting-stt-unsaved")` resolves.

### C47 (T3E2): A failed Delete leaves the old meeting's `endpoint.json` (kept Endpoint answers), and the next meeting that reuses the id takes the old meeting's words without transcribing its own audio
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs:1121-1123 (`let _ = remove_dir_all`), :884 (`create_dir_all` reuses the folder), with the `Kept`/`endpoint.json` reuse (meeting.rs:499-516) under `keep_done = true`
- evidence: C42 rerun with `heard`. The folder left after Delete is `["stt_pick.json","mic.hq.wav","endpoint.json","them.wav","mic.wav","them.hq.wav","play.part.wav"]`. The new meeting with the same id is written up with `endpoint_of=Some("Cloud")` and `bodies_before=1 bodies_after=1`: no request was sent, because the chunk's `(who, from, to)` matched the old meeting's kept answer. The reuse mechanism predates this diff (`endpoint.json` from #45/#463). C42's proposed fix (remove only `stt_pick.json` in `start`) would not cover it; `start` clearing or refusing a non-empty folder would cover both.
- experiment: none (already shown)

## Evidence, phase two

All runs in the courtroom at `4f09c5c`, throwaway `ev_*` tests using the existing rigs, removed afterwards. Endpoint attempts use `flaky(false)` so every attempt records bodies (4 per attempt) and none is kept; the proof is the body count rising while the default is Local.

- **C42:** guilty by experiment. `chflags uchg` on the pick file, `delete(Some(A))`, real `start`/`stop` reuses id 1, default Local: `bodies_before=4 bodies_after=8 endpoint_of=Some("Cloud") picked=Some(Endpoint { provider: 1, model: "whisper" }) default=Ok(Local { model: None })`. Folder after delete still holds `stt_pick.json`.
- **C43, retry:** proven. `again(id, Local)` returns `Ok(())` and clears the column, the file stays (`uchg`), the Local write-up fails, `retry`: `bodies 4→8 endpoint_of=Some("Cloud") picked=Some(Endpoint{1,"whisper"}) default=Local`.
- **C43, resume:** proven. Same setup, row set to `recorded`, `relaunch`, `resume()`: `bodies 4→8`, Endpoint, default Local.
- **C40 (`chmod 500` folder):** with `resume` after a completed `again`: the old pick came back, `bodies 4→8`, Endpoint, default Local. With `retry`: refused ("That meeting isn't waiting to be tried again."), nothing sent.
- **C44:** proven, not forced (no hook between `remove_dir_all` and `unfinished()`). Folder padded so Delete takes ~210 ms; a second thread calls the real `s.start()` once X's row and folder are gone. 8 of 22 runs kept the entry (4 `Some(X)`, 4 `None`), and every one sent the new meeting to the Endpoint: `bodies 4→8 endpoint_of=Some("Cloud") picked=Some(Endpoint{1,"whisper"}) default=Local`. The other 14: map `{}`, nothing sent.
- **C45:** an 80 ms sleep at the start of the spawned closure, fixed code: red 3/3 alone (also at 300 ms and 1000 ms: `left: None, right: Some(2)`); green inside the full module run (62 passed). The pass depends on scheduling. The 50× CPU-hog loop wasn't run.
- **C37 / C46:** by reading Tauri 2.12.5 plus a unit timing; no dev app run. `pick_unsaved` emits 2.5 ms after `resume()`. `setup()` runs on `RuntimeRunEvent::Ready` after config windows are built (`app.rs:1442`, `:2691-2698`); `emit_js` sends only to JS listeners already registered, with no buffer (`manager/mod.rs:536-539`, `event/listener.rs:321-329`); `main/+page.svelte:117-137` registers the listener in a `$effect` after load; the main window is `visible:false` (`tauri.conf.json:23`); nothing replays it. The launch note is dropped.
- **C36:** confirmed by Playwright with `fakeTauri`: the page shows the raw serde text and only Try again, the same after Try again. Exhibits `meeting-stt-unreadable-failed-{light,dark}.png`, `meeting-stt-unreadable-after-try-again-{light,dark}.png`.
- **C39:** identical computed styles, light and dark: `.act` "Local" and `.host .pill` "Stays on this Mac" both `bg rgba(255, 255, 255, 0.14)`, `fg rgb(245, 245, 247)`.
- **C47:** new charge, above.

No process left running; no permission needed.

## Rebuttal

The fresh witness rebuts (no author witness in factory mode beyond build.md).

### C35
no rebuttal

### C36
Partial rebuttal only. Failing is pinned: AC65 (spec.md:148, Q23) says that when a meeting's pick can't be read, "Try again and a launch fail its write-up with the reason and send nothing to the Endpoint". `unsaved()` (meeting_session.rs:274-284) does exactly that; under P4, falling back would reverse an AC. Myna writes the file only through `serde_json::to_vec(pick)` + `std::fs::write` (:294), so an unparseable file comes from outside Myna or a write cut off part-way. On the UX part, no rebuttal: the failed state renders only Try again (plus Transcribe locally when `page.incomplete`) at Meeting.svelte:592-595; Transcribe again is only in the Transcript panel (:616); the raw serde text is shown as-is.

### C37
No rebuttal on the mechanism. Limits on impact: the main window starts `visible:false` (tauri.conf.json:23). The note only matters if the database still refuses after the relaunch (`save_pick` returns early when `stt::keep` succeeds, meeting_session.rs:288-291). The pick itself is still used (`write_up` with `With::Own`, :476-485), so *Must never happen* 2 holds; only the note is lost.

### C38
Rebuttal (P4). AC69 (spec.md:151) pins the note word for word for every write-up whose pick couldn't be saved, with no exception for the file write failing; the owner chose the words in Q25 (a) and foresaw the both-fail case in Q24 (b): "Only a disk that refuses both writes loses it." The note's claim is true when both writes fail: the running write-up uses the pick (:476-485). Adding relaunch wording changes words an AC pins: a spec change for the owner.

### C39
Partial rebuttal. The shared background predates this round: `.host :global(.pill)` was added in f526dd5 (round 1); this round changes only `color: var(--hud-2)` to `var(--hud-fg)` (the C25 fix, comment at :276). DESIGN.md:92's tokens are app-window tokens the pill window doesn't get (comment at :274). The two still differ in shape: `.act` 24px, 12px radius (:262); badge 20px, caption 600 (:276). That they now look alike is new this round: no rebuttal on that.

### C40
Partial rebuttal. Three stores are what the owner chose in Q24 (b) ("Keep an unsaved pick in memory ... and also write it to a small file beside the meeting's recording"), P4. The "two encodings" point doesn't hold: both write the same `stt::Pick` serde type; `keep`'s special case (stt.rs:93-94) only drops `"model":null`, and both readers decode it to the same value. No rebuttal on precedence: phase two shows the file outranking a cleared column after `again`; same defect as C43.

### C41
no rebuttal

### C42
No rebuttal; phase two proves it. For the record, the folder reuse it depends on predates this job (`let _ = remove_dir_all` f2221628, 2026-11-18; `create_dir_all` on a reused id 4d1b83ab, 2026-11-10). It becomes a cloud-send path only because this diff adds a file read before the database.

### C43
no rebuttal

### C44
no rebuttal

### C45
no rebuttal

### C46
no rebuttal (the witness answered the same mechanism under C37)

### C47
Rebuttal: the mechanism predates this diff and no line of this job is on its path. `let _ = remove_dir_all` (meeting.rs:1123) is f2221628; `create_dir_all` (:884) is 4d1b83ab; `endpoint.json` and kept answers are e8d3c01 (#45) and 40b2a46 (#463). This diff's only meeting.rs hunk is the new `pick_file` path (:966). With the default on the Endpoint and no pick, a failed Delete plus id reuse reached the same `endpoint.json` reuse before this job. It belongs in a separate ticket. Its fix note still matters to C42: `start` clearing or refusing a non-empty folder covers both.

## Rulings

The judge agent's rulings, verbatim.

### C35: guilty
I mutated the countdown to `left(...) + 2` in Meetings.svelte:194 and Meeting.svelte:597, and the test still passed (`1 passed (4.6s)`). tests/meetings.spec.ts:175 calls `page.clock.install()` without pausing, so the retrying `toHaveText("… · 10 s")` just waits for a wrong number to tick down to the right one. Fix: `pauseAt` before the emit, then `runFor`.

### C36: escalated
The charge has spec-change: yes, and Playwright confirmed it (exhibits `meeting-stt-unreadable-*`): the page shows the raw serde text and only Try again, and Try again fails the same way every time. AC65 (spec.md:148) covers only "a database error, not a value that doesn't parse", so it doesn't pin what happens with an unparseable file. The owner decides the wording and whether Try again stays or points to Transcribe again.

### C37: guilty
Phase two read Tauri 2.12.5 at the lines it cites: `setup` runs at Ready, `emit_js` delivers only to listeners already registered and buffers nothing, and the listener attaches in a `$effect` after load. A unit timing shows `pick_unsaved` firing 2.5 ms after `resume()`, so the note for a launch write-up is dropped and AC69 isn't met on that path. The rebuttal concedes the mechanism. Fix: the page fetches the current unsaved notes when it loads (a getter over `unsaved`), or the event is replayed.

### C38: acquitted
P4 applies. AC69 (spec.md:151) pins the note's words for every write-up whose pick couldn't be saved. Q24 (b) (questions.md:205) shows the owner foresaw this exact case ("Only a disk that refuses both writes loses it"), and Q25 (a) chose the words. The note's claim is also true for the write-up that is running.

### C39: guilty
The computed styles are identical in light and dark: the "Local" `.act` and the "Stays on this Mac" `.host .pill` are both `bg rgba(255,255,255,0.14)` and `fg rgb(245,245,247)`, and pill/+page.svelte:276 against :262 confirms it. The rebuttal agrees that the two looking alike is new this round (the C25 color change). Fix: drop the badge's fill and keep `--hud-fg`, or add a HUD neutral-badge token checked in check-contrast.mjs.

### C40: guilty
Guilty only on read precedence. With the folder at `chmod 500`, `resume` after a finished `again` brought the old pick back and sent audio to the Endpoint while the default was Local (`bodies 4→8`). That is the same root cause as C43, and the C43 fix covers it. Acquitted on "three stores" (Q24 (b), P4) and on "two encodings": both write the same `stt::Pick` serde type.

### C41: guilty
meeting_session.rs:1831 asserts the private field `s.unsaved...is_empty()` and never checks that a reused id gets written up with the default. No test runs Clear all (`delete(None)`). C44 proves the delete path is wrong while this test passes. Fix: test the behaviour (the reused id gets the default, nothing goes to the Endpoint) for both Delete and Clear all.

### C42: escalated
Guilty by experiment, and the class is security: after `uchg` and `delete(Some(A))`, the new meeting reused id 1 with the default on Local, and the result was `bodies_before=4 bodies_after=8 endpoint_of=Some("Cloud")`. Audio left the Mac without the user picking the Endpoint. The folder reuse predates the job, but this diff makes it a cloud-send path by reading the file before the database. Proposed fix: `start` clears or refuses a non-empty folder, which also covers C47.

### C43: guilty
Proven twice. After `again(id, Local)` with the file locked by `uchg`, both `retry` and `resume` sent audio to the Endpoint while the default was Local (`bodies 4→8`). meeting_session.rs:308 (`let _ = std::fs::remove_file`) swallows the failure. This breaks *Must never happen* 2, the same breach as C42, so the owner should see it with C42. Fix: `drop_unsaved` returns any error except `NotFound`, and `again` fails with it.

### C44: guilty
Proven but not forced: 8 of 22 runs kept the deleted meeting's entry, and every one of those sent the new meeting to the Endpoint while the default was Local (`bodies 4→8`). meeting_session.rs:356-358 reads `unfinished()` only after `Meetings::delete`, as the charge says. This is the same privacy breach as C42. Fix: `Meetings::delete` returns the deleted ids and `retain` drops exactly those.

### C45: guilty
With an 80 ms delay at the start of the spawned closure, the test fails on fixed code 3 of 3 times (`left: None, right: Some(2)`), so it passes only when scheduling cooperates (the sleep is at :1848). Fix: the scripted slow `end` signals that it has entered, and `s.stop()` waits for that signal.

### C46: guilty
Same mechanism and evidence as C37. One fix covers both.

### C47: acquitted
The rebuttal shows, with commits (f2221628, 4d1b83ab, e8d3c01, 40b2a46), that the path predates this job, and the diff's only meeting.rs hunk (`pick_file`) isn't on it. It's out of scope; file a ticket. The C42 fix of clearing or refusing a non-empty folder in `start` would close it too.

### After the rulings

- Ticket: C47 is filed as #494 (`needs-triage`, *Architecture follow-ups*).
- Precedents: P5 applied to guilty C40, C43, C44 (and C42, escalated); its hits go to 2. Proposed P7, for the owner: "Per-id state (memory, sidecar files, folders) outlives a Delete and is picked up by a new meeting that reuses the id, because `meeting.id` has no AUTOINCREMENT." Detect: any per-meeting store keyed by id that Delete clears best-effort (`let _`) or after a gap, and that a later read trusts before the database. From C42, C44, C47.

## Retro

### R14: A Playwright test that asserts a countdown or clock value pauses the fake clock first (`page.clock.pauseAt`, then `runFor`)
- severity: should
- paths: tests/**/*.spec.ts
- why: a running clock lets a retrying `toHaveText` wait for a wrong number to tick down to the right one
- from: C35
- decision: dropped

### R15: A Rust test checks behaviour through the module's functions, not by reading a private field
- severity: should
- paths: src-tauri/src/**/*.rs
- why: a test of a private map passed while the behaviour it guarded was wrong
- from: C41
- decision: dropped

### R16: A test that orders work on two threads waits on a signal (a channel or flag), never a fixed sleep
- severity: should
- paths: src-tauri/src/**/*.rs
- why: a 50 ms sleep made the AC70 test pass or fail on scheduling, not on the code
- from: C45
- decision: dropped

Skipped: C39 (DESIGN.md already defines the neutral badge; the charge is a breach of it, not a new idiom). C40, C46: bugs, covered by P5 and the precedent proposal.

The ids follow this job's earlier drafts R10 to R13. `main` has since added its own R10, so all of this job's proposals need new ids when they're kept.
