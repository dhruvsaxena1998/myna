---
tier: high
blocking: [C78, C79]
charges:
  C78: guilty
  C79: guilty
  C80: guilty
---

## Verdict

Tier high. Blocking: C78, C79. Trial 5's C69, C70 and C71 are fixed, red then green, and all 81 criteria are proved. What is left is one hole in this round's C70 fix and one missing test, both on the path where audio could reach the Endpoint against a Local pick. Each fix is a few lines, and phase two already ran the main one. The rounds are used up, so the job goes to the owner.

- C79: when Transcribe again can't remove the pick file, it puts the old pick back with a second write that can fail (only logged), and Try again then uploads to the default Endpoint. Fix: one database transaction (correctness).
- C78: the new "Couldn't open the file" branch has no test, so a change that read it as "no pick" would pass (correctness).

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

## Charges

C78 (T6E1, evidence) is under *Evidence, phase zero*. Phase one: standards, compatibility, security, ui and ux filed no charges; their notes are below.

### C79 (T6K1): When Transcribe again can't remove the pick file, it writes the old pick back with a second write; if that write fails, the error is only logged and the column stays cleared, so Try again uses the default (it can send audio to the Endpoint against a Local pick)
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:353-361 (`again`: `let had = stt::picked(&db, id)?; stt::keep(&db, id, None)?; if let Err(e) = self.drop_unsaved(id) { if let Err(k) = stt::keep(&db, id, had.as_ref()) { eprintln!(…) } return Err(e); }`)
- evidence: from the code. The C70 fix puts the column back with a separate `UPDATE` that can fail; that failure goes to `eprintln` only (L2), untested. In the C70 state a failed put-back leaves the column empty, nothing in memory and a file `file_pick` ignores; `again` returns "Couldn't clear this meeting's pick: …", and the next Try again resolves the setting, the Endpoint when it is the default (*Must never happen* 2, AC67/AC68, AC80). A second loss with no failed write: `had` comes from `stt::picked`, which turns a value it can't parse into `None` (stt.rs:87, `.ok()`), e.g. a pick kind a newer Myna wrote, so the put-back writes NULL over it. House fix: `keep(None)` and `drop_unsaved` inside `db.unchecked_transaction()` (stt.rs:60/71, transcript.rs:65), no commit when the remove fails. Rare: the database accepts one write and refuses the next under the same lock, on top of the AC72 leftover file.
- experiment: from `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick`; before `s.again(b, &Local)`, `CREATE TRIGGER no_restore BEFORE UPDATE OF stt_pick ON meeting WHEN NEW.stt_pick IS NOT NULL BEGIN SELECT RAISE(ABORT, 'refused'); END`. Expect now: `again` Err, `picked(b) == None`; after dropping the trigger, `retry(b)` gives `uploads == sent + 1`, `endpoint_of == Some("Cloud")`. With a transaction: `picked(b) == Some(Local)`, no upload. Second case: a non-JSON value in b's `stt_pick`, same `again`: NULL afterwards now, kept with a transaction.
- precedent: P5

(correctness, no charge: C69, C70 (other states), C71 hold; no deadlock, lock order always db → unsaved/notes; L3 the AC81 test never flakes on correct code and could miss only on a heavily loaded machine; L4 cheap.)

### C80 (T6A1): C70's fix puts the column pick back by hand instead of using a SQLite transaction, so the restore is lossy and its failure is only logged
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:353-361 (`again`: `let had = stt::picked(&db, id)?; stt::keep(&db, id, None)?; if let Err(e) = self.drop_unsaved(id) { if let Err(k) = stt::keep(&db, id, had.as_ref()) { eprintln!(…) } return Err(e) }`)
- evidence: the codebase undoes database writes with `db.unchecked_transaction()` on a held `&Connection` (stt.rs:60, :71, transcript.rs:65, folders.rs:77, meeting.rs:1181). This fix rolls its own compensating write: (1) the restore goes through the typed `stt::picked` (stt.rs:84-88), which turns a column value it can't parse (e.g. a pick kind written by a newer build) into `None`, so on the failure path the column becomes NULL, against the comment's "the meeting keeps the pick it had"; (2) a failed `keep(had)` is only logged (L2), which brings back the C70 state (P5); (3) `again` gains a read that can fail before anything is cleared. Fix: `let tx = db.unchecked_transaction()?; stt::keep(&tx, id, None)?; self.drop_unsaved(id)?; tx.commit()?`; a failed `drop_unsaved` drops the transaction and rolls back to the exact raw value. C66's order and AC73 unchanged.
- experiment: setup of `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick`; before `again`, `UPDATE meeting SET stt_pick = '{"kind":"future"}' WHERE id = b`; after `again` returns Err, `SELECT stt_pick`. Expected now NULL; with a transaction `{"kind":"future"}`.
- precedent: P5

(architecture, no charge: C72 fixed as ruled; the `(id, started)` threading matches `running()`'s shape; L4 the read is a few hundred bytes on the write-up thread, and the lock already covers longer I/O; L3 the ordering under the new code comes from the lock.)

(standards: no charges; R1-R10 checked against every added or changed line.)

(compatibility: no charges. The UNREAD_PICK marker is unchanged, so round 5 rows still match; PickFile format unchanged and the session's start equals the row's (one now, meeting.rs:905, 968); no schema, key or folder change.)

(security: no charges. C69 C70 C71 hold from a security view; every writer of the column and the unsaved map runs under self.db. Out of scope, predates the diff, unproven: Delete and start don't end a pending pill question, so a click on an old pill after Delete and id reuse could save the old meeting's pick on the new meeting's id (the column and memory don't check the start; the file now does). Worth a follow-up ticket.)

(ui: no charges. C73/C77 fix holds (null-safe, scoped test); L1 no worse than the page's own path, and the replacing line is role=status; new text reads cleanly in both themes.)

(ux: no charges. C76 wording matches the ruling; C73/C77 fixed (Escape, keyboard and mouse Cancel tested); L1: after a successful Transcribe the button unmounts later, the same as a dialog opened from the page's own button, so no worse.)

## Evidence, phase two

Courtroom at 8ebba82 (code b3c5402). Two throwaway tests sharing the setup of `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` (a's Endpoint pick file immutable, a deleted, b reuses the id, b's Local pick, b's write-up fails), printing only, run on today's code and on a throwaway transaction fix (`let tx = db.unchecked_transaction()…; stt::keep(&tx, id, None)?; self.drop_unsaved(id)?; tx.commit()…`). All reverted, courtroom clean, runs under 1 s. No new charges.

- **C79: proven.** `no_restore` trigger before `again`, dropped after, then `retry(b)`.
  - Now: `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)") picked_after_again=None new_uploads=1 endpoint_of=Some("Cloud") picked_end=None`.
  - With the transaction: `picked_after_again=Some(Local { model: None }) new_uploads=0 endpoint_of=None picked_end=Some(Local { model: None })`.
- **C80: proven.** b's `stt_pick` set to a raw value that doesn't parse before `again`.
  - Now: `{"kind":"future"}` → `column_after=None`; `"not json"` → `column_after=None`.
  - With the transaction: both kept exactly.
- With the transaction fix, `cargo test --lib meeting_session` passed 65 of 65 (AC80, AC81 and the C66 order tests included).

## Rebuttal

A fresh defence witness rebutted, with evidence only.

### C78
Partial, on class only. The behaviour is right today (trial-6.md phase zero: "…Couldn't open the file: Is a directory (os error 21).", `unread_pick=true`, 0 uploads), and meeting.rs:1021-1027 feeds the I/O arm into the same `UNREAD_PICK` prefix, so it is a missing guard, not a defect. No AC pins a test per arm. Conceded: grep finds no test of "Couldn't open the file" (only hit meeting.rs:1023), the mutation passes the suite, and the path is *Must never happen* 2.

### C79
No rebuttal on the defect. The fix follows the remedy trial 5 prescribed and the owner took (Q35), and AC80 is met for its case, but neither asked that a failed put-back be handled, so P4 doesn't cover it. Conceded: phase two proves `picked_after_again=None` then `endpoint_of=Some("Cloud")`, and the second case (stt.rs:87 `.ok()` → NULL).

### C80
Partial, on method only: a manual write-back is what the ruling prescribed and the owner accepted; neither named a transaction. Conceded on substance: the restore is lossy (stt.rs:84-88; phase two), against the comment at meeting_session.rs:351 and AGENTS.md *Compatibility*; the house `unchecked_transaction()` pattern exists (stt.rs:60, :71; transcript.rs:65) and keeps both values, 65/65. Same root cause as C79.

## Rulings

A judge agent (opus) ruled from the charge blocks, both evidence phases and the rebuttal. Pasted verbatim.

### C78: guilty
- why: The prosecutor showed that replacing the I/O arm at meeting.rs:1023 with `Err(_) => return Ok(None)` still gives 180 passed, 0 failed. The defence conceded this, and conceded that no test contains "Couldn't open the file". I read meeting.rs:1021-1027: the I/O arm is now separate from the parse arm and nothing tests it. It is a *Must never happen* 2 path. The behaviour is right today, but under P5 a fallback to the default must have a test that fails when it breaks.
- next: Add the suggested test. Use the unread-pick setup, then `create_dir` at `pick_file(id)`. Assert that the error starts with `UNREAD_PICK`, that it contains "Couldn't open the file: ", and that there are 0 uploads. Then confirm that the mutation above fails the test.

### C79: guilty
- why: meeting_session.rs:353-361 says what the charge claims: a separate `keep(had)` write whose failure only goes to `eprintln`. Phase two shows the `no_restore` trigger leads to `picked_after_again=None`, then `retry` gives `new_uploads=1` and `endpoint_of=Some("Cloud")`, so audio goes to the Endpoint against a Local pick (P5, AC67/AC68/AC80). With a transaction the result is `Some(Local)` and 0 uploads, and `meeting_session` passes 65/65. The defence conceded the defect. P4 doesn't apply: a transaction still "puts the column pick back" as Q35 accepted, so no AC and no scope choice changes.
- next: In `again`, run `stt::keep(&tx, id, None)` and `self.drop_unsaved(id)` inside `db.unchecked_transaction()`, the pattern at stt.rs:60/71 and transcript.rs:65. Commit only after the file is removed, and remove the `picked`/`keep(had)` restore and the `eprintln`. Keep C66's order (column first, then file). Add the phase-two trigger case as a test: after `again` fails, the pick is still `Some(Local)` and `retry` sends 0 uploads. Update the comment at :350-352.

### C80: guilty
- why: Same root cause and same fix as C79. stt.rs:87 (`serde_json::from_str(&v).ok()`) turns a value it can't parse into `None`, so the restore writes NULL. Phase two shows `{"kind":"future"}` and `"not json"` both end up `column_after=None` now, and both are kept exactly with a transaction. That contradicts the comment at meeting_session.rs:351 and AGENTS.md *Compatibility*, where a newer build's value is lost. The defence conceded the substance. It was filed as architecture/quality, not as a compatibility charge, so I rule it guilty rather than escalating it. The C79 fix closes it.
- next: The C79 transaction fix. Add the phase-two raw-value case as a test: set b's `stt_pick` to `{"kind":"future"}` before `again`, and after the Err the raw column value is unchanged.

### After the rulings
- Architecture debt to ticket: none from these charges. Outside the charges, the security prosecutor noted a follow-up ticket it ruled out of scope and unproven, which predates this diff. Delete and start don't end a pending pill question, so clicking an old pill after a Delete reuses the id could save the old meeting's pick on the new meeting. That belongs with P7.
- Precedents applied by guilty charges: P5 (C78, C79, C80).
- Proposed extension to P5 (a bug): to undo a database write when a later step fails, the code reads the old value back through a typed reader and writes it again by hand instead of using a transaction. That compensating write can fail, and only gets logged, or lose a value the reader can't parse, so the code falls back to the default. Check: undoing a write on failure should use `unchecked_transaction()` with no commit, not a second write.
- Coordinator: P5 hits bumped on the job branch. The pill follow-up and the P5 extension go to the owner.

## Retro

None. C80, the only guilty quality charge, is a bug (a lossy undo), so it went to the P5 extension, not a rule.
