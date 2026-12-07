## Tier

**High** (fifth retrial, after the owner's sixth build round). Target: the round 6 diff, `e90cda0..b3c5402` without `docs/factory` and the precedents file, with trial 5's blocking charges C69, C70, C71, the owner's rulings Q34 (b) and Q35 (a) (AC76 changed, AC80 and AC81 added), and quality C72, C73/C77, C76. Rows of `risk.md` the new lines match:

- Stored data (high): the pick file's `started` now comes from the session (`Pending`, the unsaved map), not the database; `again` writes the previous column pick back when the file removal fails; the unread-pick failure text changes its suffix.
- Concurrency (high): `write_up` reads the pick under the database lock again; `file_pick` and `unsaved` take the caller's `&Connection`; `Meetings::stop` returns the start time.
- UI (medium): focus after the Transcribe again dialog opened from the list (Meeting.svelte).

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Precedents on the diff's paths: P4, P5, P6, P7. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 6`, unedited.

### Fresh witness

From the code alone (diff `e90cda0..b3c5402`), without build.md or the trials. Ran nothing.

1. **Architecture.** `Meetings::stop` (meeting.rs:1484-1506) returns `(id, started)` from `Active`; `MeetingSession::stop` passes it to `ask`, kept in `Pending.started`; `choose` hands it to `save_pick`, which keeps `(pick, started)` in `unsaved` and calls `keep_pick_file(id, pick, started)` (meeting.rs:1036-1040), no database read. `write_up` (meeting_session.rs:493-513) locks the db first, then `unsaved(&db, id)` → memory, else `file_pick(db, id)` (meeting.rs:1020-1032), which returns `(pick, started)` on the caller's connection. `again` (:347-365) saves `had = stt::picked`, clears the column, and on a failed `drop_unsaved` writes `had` back, all under the lock. `file_pick`'s errors are "Couldn't open the file: {e}." or "The file is damaged." (parser text to eprintln). Meeting.svelte:270-279, :455, :605: `fromList` set by `redoFirst`; `redoClosed` focuses `redoBtn`.
2. **Why.** Q34 (b); C70 restores the column rather than skip a foreign file (no extra file read, covers this meeting's file too); C71 reuses the db lock.
3. **Assumptions.** `Active.started` equals the row's `started` (both from `now`, meeting.rs:905). Holding the db lock across the file read is cheap. The restore `keep(had)` succeeds; if it fails it's only logged (:357-359) and Try again falls back to the default (two failures at once). After a successful Transcribe from the list, `pop = ""` closes the dialog and `redoClosed` focuses a `redoBtn` that may be detached, so focus may fall to the body.
4. **Races.** Try again and Transcribe again serialize on `self.db`. The `unsaved` map's every reader and writer runs under the db lock. A crash between `keep(None)` and `drop_unsaved` leaves the file, used on launch if its start matches. Older builds: format unchanged, prefix unchanged.
5. **Proof.** Names the three new Rust tests (AC76, AC80, AC81), the updated unread-pick and `Meetings::stop` tests, and the Playwright focus test (tests/meetings.spec.ts:274); ran none.
6. **Blast radius.** `Meetings::stop`'s callers; every `With::Own` write-up holds the lock a little longer; `again`'s error path; only dialogs opened through `redoFirst`.
7. **Not tested.** A failed restore in `again`; focus after a successful Transcribe from the list; the AC81 test is timing-based (100 ms sleep) and passes whatever the ordering under the new code, so a slow machine could pass it against the old code; the "Couldn't open the file" branch; lock-hold latency.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | L1, L2, L4 |
| 4 Races | agree |
| 5 Proof | L3 (the author shows AC81 red before the fix; the fresh witness doubts the test can tell) |
| 6 Blast radius | agree |
| 7 Not tested | L2, L3, L5, L6 |

- **L1.** After a successful Transcribe from the list, `redoClosed` focuses a `redoBtn` that may be gone, so focus may still fall to `<body>` (C73's fix covers only Escape and Cancel).
- **L2.** A failed restore `keep(had)` in `again` is only logged; then the C70 state comes back (needs a third failure). Untested.
- **L3.** The AC81 test relies on a 100 ms sleep; does it really force the interleaving, and does it fail on e90cda0 reliably?
- **L4.** `file_pick` now holds the db lock across a file read.
- **L5.** The "Couldn't open the file: <cause>." branch has no test.
- **L6.** `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed once in the builder's red run: flaky?

## Evidence, phase zero

Matrix 81/81 proved (verify.md `## Round 6`). Done-checks: `cargo test` 551 passed, 11 ignored, 22 s; `pnpm check` 0/0; unit pass; UI 433/433; clippy, no warning in meeting.rs or meeting_session.rs. Old code is `fe107a0` (this round's tests on `e90cda0`'s code).

| Charge | Proof | Old code | Now |
|---|---|---|---|
| C69 | `a_pick_the_database_refuses_is_kept_beside_the_recording_even_when_the_meeting_cant_be_read` | red: no pick file | green: file written; after relaunch `(0, None, Some(Local))` |
| C70 | `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` | red: `(1, None)` | green: `again` fails, column keeps Local, Try again sends nothing |
| C71 | `a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` | red: `Some(Endpoint{provider:1,"whisper"})` | green: `None` |
| C71 | trial 5's experiment rerun (200 ms sleep before the lock, `retry` then `again(Local)`) | red: `picked=Some(Endpoint)` | green: `picked=None`, 0 uploads |

C76: the unread-pick test goes red on the old code. C73/C77: the focus test goes red on Escape (`Received: inactive`) with `e90cda0`'s Meeting.svelte. L6: `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` passed 40 of 40 runs (20 alone, 20 with the module); no flake. L2: the failed restore needs the database to accept one write and refuse the next under the lock; no charge. L5: a throwaway with a folder at the pick path gave "…Couldn't open the file: Is a directory (os error 21).", `unread_pick=true`, 0 uploads, filed as C78.

Exhibits: `exhibits/t6-meeting-stt-unreadable-page-{light,dark}.png` (text ending "The file is damaged.", Transcribe again where Try again was).

### C78 (T6E1): The new I/O branch of the unread-pick message has no test; reading an unopenable pick file as "no pick" leaves every test green
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs:1023 (`Err(e) => Err(format!("Couldn't open the file: {e}."))` in `Meetings::file_pick`)
- evidence: replacing that arm with `Err(_) => return Ok(None)` (an unreadable file counts as no pick, the setting writes the meeting up) leaves `cargo test --lib meeting` at 180 passed, 0 failed. Until this round I/O and parse errors shared one `map_err`; the I/O path now has its own arm and nothing tests it. Behaviour is right today (throwaway above). The missing guard is a *Must never happen* 2 path (P5).
- experiment: none (shown). Suggested test: the unread-pick test with `create_dir` at the pick file's path, asserting "Couldn't open the file: " and no uploads.
- precedent: P5
