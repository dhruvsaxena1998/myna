## Tier

**High** (sixth retrial, after the owner's seventh build round). Target: the round 7 diff, `b3c5402..f495a98` in `src-tauri`, with trial 6's blocking charges C78, C79 and quality C80. Rows of `risk.md` the new lines match:

- Stored data (high): `again` clears the `stt_pick` column inside a transaction that commits only after the pick file is removed.
- Concurrency (high): the transaction runs under the database lock `again` holds.

No UI file changed, so ui and ux don't sit. Panel: correctness, compatibility, architecture, security, evidence, standards. Precedents on the diff's paths: P4, P5, P6, P7. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 7`, unedited.

### Fresh witness

From the code alone (diff `b3c5402..1c26763`), without build.md or the trials. Ran nothing.

1. **Architecture.** Only `MeetingSession::again` (meeting_session.rs:347-362) changed: under the db lock it opens `db.unchecked_transaction()` (:355), runs `keep(&tx, None)` (:356) and `drop_unsaved` (:357, file then memory), and commits only when both succeed (:358). On any `?` the `tx` drops before the guard and rolls back to the raw column value. Lock order db → unsaved, as elsewhere. New tests: C78 (:1860, a directory at the pick path), a shared fixture (:1989), C79 (:2025, a trigger refusing any non-NULL write), C80 (:2043, raw `{"kind":"future"}` survives).
2. **Why.** A raw put-back would fix C80 but not C79; file-first breaks C66/AC79; a rollback needs no second write and covers both.
3. **Assumptions.** No transaction already open on the connection (else BEGIN fails, nothing changed). The commit succeeds after the UPDATE did; if it fails, the file and memory pick are already gone and the column rolls back to its prior value. In the AC79 path (a Local pick the database refused) the column never held that pick, so a Try again would use the default, possibly an Endpoint (*Must never happen* 2), narrow, and the old code had the same exposure. The file removal can't be rolled back (accepted: column then file). `refuse` triggers fire on every UPDATE.
4. **Races.** A racing Try again sees the full prior or the committed cleared state (AC81). A crash between `remove_file` and commit: the column keeps its pick, the file is gone. No schema or format change; a newer build's raw value is now kept byte for byte.
5. **Proof.** Names the four new tests and the AC79 and AC81 tests; ran none.
6. **Blast radius.** `again` only (`meeting_again`, lib.rs:850); `drop_unsaved` is shared with `save_pick`, unchanged; `Transaction` derefs to `&Connection`.
7. **Not tested.** A commit that fails after the UPDATE and the file removal (3); the crash path; the C80 test doesn't check that Try again on a pick this build can't read sends nothing; `immutable()` on other filesystems.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | L1 |
| 4 Races | L1 |
| 5 Proof | agree |
| 6 Blast radius | agree |
| 7 Not tested | L1, L2, L3 |

- **L1.** A failed commit after the file was removed. The author says Try again still uses the column pick; the fresh witness says that in the AC79 path the column never held the pick, so it is lost and the default is used. Can the commit fail after the UPDATE succeeded with the file already gone, and was it so before this round?
- **L2.** After a failed `again` keeps a pick this build can't read (`{"kind":"future"}`), what does Try again do with it: the default, possibly an Endpoint?
- **L3.** `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed in round 6 and round 7 gate runs ("one clock refreshes, not two"); this job says it doesn't touch it.

## Evidence, phase zero

Matrix 81/81 proved (verify.md `## Round 7`). `cargo test` 554 passed, 11 ignored, about 21 s, nothing hung; clippy, no warning in meeting.rs or meeting_session.rs. No frontend file changed. Old code is `b3c5402`'s `again` plus the round's tests.

| Charge | Test or experiment | Old code or mutation | Now |
|---|---|---|---|
| C78 | `a_pick_file_that_cant_be_opened_fails_the_write_up_as_an_unread_pick` | the mutation (`Err(_) => return Ok(None)`, meeting.rs:1023): red, written up as `done` | green |
| C79 | `transcribe_again_that_cant_remove_the_file_keeps_the_column_pick_when_the_database_refuses_a_second_write` | red: `(None, 2, Some("Cloud"))` | green |
| C79 | phase two's `no_restore` throwaway, then `retry` | `picked_after_again=None new_uploads=1 endpoint_of=Some("Cloud")` | `picked_after_again=Some(Local) new_uploads=0 endpoint_of=None` |
| C80 | `transcribe_again_that_cant_remove_the_file_keeps_a_pick_this_build_cant_read` | red: `None` | green |
| C80 | phase two's raw-value throwaway | both values became `None` | `{"kind":"future"}` and `"not json"` kept exactly |

L3: `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed 3 of 10 full `cargo test` runs on the job's code and 1 of 10 on `main` `58d5030`, always `one clock refreshes, not two` (`left: 4, right: 3`); 40 of 40 alone, idle and loaded. Cause: a timing race in the test (20 ms slack, half a tick), from `2ab7b9a8` (2026-11-13); no job commit touches `clock`, `start`, `show_menu` or `Meetings::running`. The job's 48 extra tests make the suite busier. No charge; filed as a ticket (below).
Ticket: #499 (the flaky clock test, older than this job).
