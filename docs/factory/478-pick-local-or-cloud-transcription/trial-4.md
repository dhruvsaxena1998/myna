## Tier

**High** (third retrial, after the owner's fourth build round). Target: the round 4 diff, `4f09c5c..HEAD` without `docs/factory`, with trial 3's blocking charges C37, C42, C43, C44, the owner's rulings Q26 (a) and Q27 (a) (AC71 to AC75), and quality C35, C39, C41, C45. Rows of `risk.md` the new lines match:

- User data loss (high): `Meetings::start` now empties an existing meeting folder, entry by entry.
- Stored data (high): the write-up ignores `stt_pick.json` and `endpoint.json` older than the meeting (`meeting::older`, by mtime); `Row.unread_pick`; a meeting failed with `meeting::UNREAD_PICK`.
- Concurrency (high): `Meetings::delete` returns the ids it deleted and the session drops exactly those; a new `notes` map under its own lock.
- IPC (medium): new command `meeting_stt_unsaved`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 4`, unedited.

### Fresh witness

From the code alone (diff `4f09c5c..HEAD`), without build.md or the trials. Ran nothing.

1. **Architecture.**
   - AC72: `Meetings::start` (meeting.rs:880-900) empties `meetings/<id>/` after the INSERT and before `Rec::create`, every entry; a failure is only logged. `meeting::older(path, started)` (~498) compares mtime in ms with `meeting.started`, false when mtime can't be read. Applied in `MeetingSession::unsaved` (meeting_session.rs:277-290: an older pick file gives `Ok(None)`, so `stt::picked` then the default) and `Meetings::transcribe` (~1260: an older `endpoint.json` is `Kept::default()`).
   - AC73: `drop_unsaved` (325-333) returns `Result`, removes the file first, touches memory only if that worked; NotFound is success. `again()` (354-363) calls it before `stt::keep(None)`. `save_pick`'s Ok path (296-299) logs its error.
   - AC74: `Meetings::delete` returns the deleted ids (1121-1148); `MeetingSession::delete` (~378) retains the rest.
   - AC75: `MeetingSession.notes`; `save_pick` inserts (~313), `write_up` removes after `transcribe` and before done/failed (~526); command `meeting_stt_unsaved` (lib.rs:391-396); main/+page.svelte:145-148 calls it once listeners are registered, filling `unsaved[id]` only when `progress[id]` is missing or "transcribing".
   - AC71: an `Err` from `unsaved()` drops the db guard, calls `Meetings::fail(id, UNREAD_PICK)` (~993), emits failed and `recent()`, returns early (skips `idle`, `follow_up`, `audio()`/`compact`, `notes` cleanup). `Row.unread_pick` from an exact match on `failure == UNREAD_PICK` (~1556-1562). Meeting.svelte:594-595 shows Transcribe again; Meetings.svelte:235 hides Try again and offers nothing in its place.
   - Also: pill badge without fill (C39), paused clock (C35), `SLOW_END` signals over a channel (C45), wiki and P7.
2. **Why.** Q27 (a) was the owner's; (c) would avoid the filesystem clock but not cover `endpoint.json` without a format change. AC74's exact ids replace the `unfinished()` guess. AC75 needs pulled state; an event can't reach a window not yet listening.
3. **Assumptions.**
   1. Wall clock and mtime agree and move forward. If the clock steps back between start and the pick being written, the meeting's own pick file or `endpoint.json` counts as older and is silently ignored; for the pick, the default (possibly the Endpoint after a Local pick) is used: P5 again, though rare. For `endpoint.json`, done chunks are sent again.
   2. Emptying covers only what can be removed. Only the pick file and `endpoint.json` are age-checked. An old `them.wav` that can't be removed is transcribed into the new meeting (meeting.rs:1244), and sent to the Endpoint if that's the pick; an old `play.m4a`/`play.wav` is played (1039); an old `them.m4a` goes in the mix (1035); an old `mic.wav`/`mic.hq.wav` that can't be truncated makes `Rec::create` fail, so recording does not start, contradicting "recording still starts". The wiki and decision say "nothing of the old meeting is used for the new one".
   3. `unsaved()` turns any failure to read `started` (lock, I/O, row deleted mid write-up) into UNREAD_PICK (meeting_session.rs:283).
   4. If `Meetings::fail` errors, the emitted failure is the save error and the row stays "recorded".
   5. Tests rely on macOS `chflags uchg`.
4. **Races and failure.**
   1. Delete against Start on a reused id: `Meetings::delete` commits the row deletes under the lock, then runs `remove_dir_all` on each deleted folder outside it (meeting.rs:1144-1146). A `start()` that takes a freed id in that gap empties the folder and creates its `mic.wav`/`mic.hq.wav`; Delete's `remove_dir_all` then removes the new meeting's live recording files. The AC74 test reproduces this interleaving and then recreates `mic.wav` by hand (meeting_session.rs ~1974-1975), papering over the loss.
   2. AC74's `retain` runs after `Meetings::delete` returns; a reused-id meeting that got a refused pick in that gap loses its memory entry (the file is still honoured). Very narrow.
   3. `again()`: `drop_unsaved` succeeds, then `stt::keep(None)` fails. Memory and file are gone, the column keeps the old pick or nothing; a later Try again uses the column or the default, which could be the Endpoint after a Local pick held only in memory.
   4. The UNREAD_PICK early return skips `compact` (disk only).
   5. `notes` removal against the page reading it: ordering correct.
   6. `notes` is memory only; a resumed write-up refills it.
   7. Older builds: no schema change; UNREAD_PICK is ordinary `failure` text, shown with Try again there.
5. **Proof.** The seven new Rust tests by name, the two Playwright tests, the badge test (`rgba(0, 0, 0, 0)`), `check-contrast.mjs`, `pnpm gate`.
6. **Blast radius.** `start` for every meeting (acts only when the folder exists); `Meetings::delete`'s return type (one caller); `unsaved(&Connection)` on every resume and Try again; `older` on every kept-answers write-up; Transcribe again can fail with a new error; `Row`/`Page` gain `unread_pick` (MCP/CLI from #472 not checked); a failed unread-pick row in the list shows no button; the badge loses its fill.
7. **Not tested.** The real Delete/Start interleaving (the AC74 test rebuilds `mic.wav`); leftovers other than the pick file and `endpoint.json` that can't be removed, and "recording still starts" for a leftover track; a clock stepping back (tests fake age with `set_modified(now - 1h)`); `again()` with `keep(None)` failing; `Meetings::fail` failing; a `started` read failure reported as UNREAD_PICK; the `retain` race when the new meeting has its own unsaved pick; AC75 end to end; Transcribe again from the unread-pick state; non-macOS.

## Leads

| Oath | Author (build.md Round 4) | Fresh witness | Lead |
|---|---|---|---|
| 1 | as the witness | as the author | agree |
| 2 | Q27 (a), mtime, getter, no fill | the same | agree |
| 3 | clock step back could ignore the meeting's own pick and send a Local meeting to the Endpoint; "likelihood unknown" | the same, P5 shape | **T4L1:** a backward clock step sends a Local pick to the Endpoint |
| 3 | "nothing of the old meeting is used" | leftover `them.wav`, `them.m4a`, `play.*` that can't be removed are used; an unremovable `mic.wav` stops the recording | **T4L2:** emptying is best effort and only two files are age-checked |
| 4 | "`delete` now has no gap" | Delete's `remove_dir_all` runs outside the lock after the commit and can remove a new meeting's live recording; the AC74 test rebuilds `mic.wav` over it | **T4L3:** Delete can wipe a reused-id meeting's live recording, and the test hides it |
| 3 | not mentioned | a `started` read failure becomes UNREAD_PICK | **T4L4:** a database error is reported as an unreadable pick |
| 4 | a failed `again` leaves the meeting as it was | `drop_unsaved` succeeds then `keep(None)` fails: a Local pick held only in memory is lost and the default used | **T4L5:** `again` half-done loses a memory-only pick (P5) |
| 4, 6 | not mentioned | the UNREAD_PICK path skips `compact`; the list row offers no button | **T4L6:** the unread-pick state on the list is a dead end |
| 7 | real launch timing, clock step back, `chmod 000` folder | also the Delete/Start interleaving, other leftovers, `keep(None)` failing, `Meetings::fail` failing, Transcribe again from the unread-pick state | **T4L7:** untested paths listed |

## Evidence, phase zero

75/75 proved (verify.md, Round 4). AC71–AC75 each bite under their own mutations; AC62 now bites (T3E1 fixed); AC70 bites 3/3 with the signal instead of the sleep (C45 fixed); the badge's fill put back turns `calls.spec.ts` red.

Done-checks at `9717e60`: `cargo test` 542 passed, 0 failed; `pnpm check` clean; `test:unit` 66/66; `test:ui` 430/430; contrast passes; `commands.node-test.mjs` 16/16; clippy has no warning on a line this job added. Fakes match `meeting_stt_unsaved` and `Row.unread_pick`. The pre-existing clock test flaked 2 of 5 module runs.

Trial 3's blocking charges, old code (`4f09c5c`) against now:

| Charge | Old | Now |
|---|---|---|
| C42: locked `stt_pick.json`, Delete, id reused through real `start`/`stop`, default Local | `endpoint_of=Some("Cloud")`, `picked=Endpoint` | `endpoint_of=None`, `picked=None` |
| C43: `again(Local)` with the file locked, Local failing, then `retry`, `resume` | `again=Ok`, `retry=Ok`, ends on Cloud | `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)")`, `retry` refused, the pick stands |
| C44: a real `start` inside a 400 ms sleep put into `Meetings::delete` after it removes folders | unsaved `[1]`, uploads 1→2, Cloud | unsaved `[]`, uploads 1→1, Local |
| C37: the AC75 UI test against the old `main/+page.svelte` | red | green |

The builder's C44 trigger inserts inside Delete's transaction, which a real start can't do, but leaves `retain` the same state as a real start just after the commit; the real interleave above also goes red on the old code.

Own experiments:
- (a) Clock stepping back: default Endpoint, Local clicked, pick refused, relaunch with `stt_pick.json` 120 s before `started`: now `uploads 0->1 endpoint_of=Some("Cloud")`; not set back `0->0`, Local; old code `0->0` either way.
- (b) `start` empties only the folder of the rowid it just inserted; no live row holds that id. Delete can remove a live meeting's files: with a sleep in Delete before it removes folders and a real start inside it, the new meeting's `mic.wav` is gone after Delete (`after_delete=false after_stop=false row_state=recorded`). Identical on `4f09c5c`; the code is unchanged since `58d5030`.
- (c) A meeting's own `endpoint.json` is still reused: forcing it to count as older turns 5 `meeting::tests` red. Nothing writes `meeting.started` after `start`.

Exhibits: `meeting-stt-unreadable-v2-*`, `main-stt-unreadable-row-v2-*`, `meeting-stt-unsaved-on-open-*`, `pill-stt-onmac-badge-v2-*` (no fill, 6.62:1 over white, 16.80:1 over black; the badge text sits about 4 px above the button labels). Wiki: matches the code, no charge.

### T4E1: A meeting's own Local pick file is ignored when the clock has stepped back, and the audio goes to the default Endpoint
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs `unsaved` → `meeting::older`
- evidence: experiment (a): `uploads 0->1 endpoint_of=Some("Cloud")`; old code `0->0`. Needs the clock to step back by at least the time from the meeting's start to the click. Breaks *Must never happen* 2 and AC68 in that case. Possible fix: compare against something the meeting owns (`started` written inside the file, Q27 (c)), or fail instead of using the default.
- experiment: none (shown)
- precedent: P5

### T4E2: A meeting started between Delete's commit and its folder removal takes the deleted id, and Delete then removes its live recording
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs `Meetings::delete`, `remove_dir_all` after the commit
- evidence: experiment (b); the same on `4f09c5c`, code unchanged since `58d5030`. The AC74 test rewrites `mic.wav` by hand after Delete to get past it. Older than this job; suggest a separate issue.
- experiment: none (shown)
- precedent: P7

### T4E3: No test pins "listeners first, then the getter" for the launch note
- prosecutor: evidence
- class: quality
- where: tests/meetings.spec.ts AC75 test; src/routes/main/+page.svelte
- evidence: calling `meeting_stt_unsaved` before the listeners are registered stays green.
- experiment: none

### T4E4: A database error reading `started` is reported as an unreadable pick
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs `unsaved`, the `SELECT started` query
- evidence: reading: `map_err(|e| unread(…))?` sends the error into `write_up`'s `Err` branch, which calls `fail(UNREAD_PICK)`; `unread_pick` then hides Try again, which would work once the database recovers.
- experiment: a test that makes the `SELECT started` fail (e.g. a dropped column or a trigger) and checks the failure text.
