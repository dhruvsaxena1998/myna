---
tier: high
blocking: [C81, C82]
charges:
  C81: escalated
  C82: guilty
---

## Verdict

Tier high. Blocking: C81, C82, one defect. Trial 6's C78, C79 and C80 are fixed, red then green, and all 81 criteria are proved. But the transaction round 7 added lets the database refuse at `COMMIT`, after the pick file and the in-memory pick are gone. A Local pick the database refused is then lost, and Try again uploads the audio to the Endpoint (proven with a commit hook; round 6 kept the pick). The fix is about ten lines and passed as a throwaway in phase two. The rounds are used up, and C81 is a guilty security charge at high tier, so the owner rules.

- C81 (escalated, security) / C82 (guilty, correctness): a refusal at commit loses an unsaved Local pick, and Try again sends the audio to the cloud. Fix: hold the pick before the transaction and put it back in memory and the file when the commit fails.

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

## Charges

Phase one: standards, compatibility and architecture filed no charges; their notes are below. C81 and C82 are the same defect, filed by two prosecutors.

### C81 (T7S1): The transaction moves the point where the database refuses the write to after the pick file and the in-memory pick are gone; a refusal at COMMIT (disk full in WAL mode) now loses an unsaved Local pick, so Try again uploads the meeting audio to the default Endpoint
- prosecutor: security
- class: security
- where: src-tauri/src/meeting_session.rs:355-358 (`let tx = db.unchecked_transaction()…; stt::keep(&tx, id, None)?; self.drop_unsaved(id)?; tx.commit().map_err(…)?;`)
- evidence: from the code. WAL mode (storage.rs:97): inside a deferred transaction the `UPDATE` changes cached pages; the WAL write, and any SQLITE_FULL or IOERR, happens at `COMMIT`. `drop_unsaved` (:318-325) has already removed the file and the `unsaved` entry by then. A failed commit rolls back (rusqlite `Transaction::drop`) to the prior column value, which in the AC79 state (a Local pick the database refused) is NULL. `again` returns Err with the pick nowhere: not column, file or memory. Try again: `unsaved()` None → `stt::picked` None → the setting; with the setting on the Endpoint the audio is uploaded. At b3c5402 `keep(&db, id, None)` ran in autocommit, so the refusal failed before `drop_unsaved` and AC79 held. This is L1 and P5's newest detect line. The AC79 test can't see it: its `refuse` trigger fires at UPDATE time. Trust boundary: the Mac to the Endpoint; the user's meeting audio uploaded against an explicit Local pick.
- experiment: AC79 test setup (Endpoint default, `refuse(&s, "stt_pick")`, `choose(id, false)`, write-up fails). Drop `no_stt_pick`. Fake a refusal at commit with a deferred foreign key: `PRAGMA foreign_keys=ON; CREATE TABLE gate_target(id INTEGER PRIMARY KEY); CREATE TABLE gate(x INTEGER REFERENCES gate_target(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER at_commit AFTER UPDATE OF stt_pick ON meeting BEGIN INSERT INTO gate VALUES (1); END;`. `s.again(id, &Local)`, then drop the trigger and tables, clear `fail`, `s.retry(id)`. Expected now: Err, file gone, no `unsaved` entry, `picked == None`, then `uploads == 1`, `endpoint_of == Some("Cloud")`. At b3c5402: Err, file and memory kept, 0 uploads, `picked == Some(Local)`. Suggested fix: take the `unsaved` entry before the transaction; if `tx.commit()` fails, put it back in memory and the file (`keep_pick_file`). Add the test.
- precedent: P5

(security, no other charge: L2 pinned by AC53 (P4) and not made worse; L3 is #499. C78, C79 (refusal at UPDATE), C80 fixed as ruled. P6, P7 unchanged.)

### C82 (T7K1): Transcribe again now removes the pick file before SQLite actually writes; if the commit fails (disk full or I/O error), a Local pick the database refused is lost from the file and memory, and Try again sends the audio to the default Endpoint (AC79, *Must never happen* 2; not so before this round)
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:355-358 (`unchecked_transaction` → `keep(&tx, None)` → `drop_unsaved` → `tx.commit()`); Try again's path at :507 (`stt::picked` → `resolve(None)` → setting)
- evidence: from the code. WAL (storage.rs:97): the one-row `UPDATE` only changes cached pages; SQLITE_FULL or IOERR shows at :358, after `drop_unsaved` (:357) deleted `stt_pick.json` and the `unsaved` entry. In the AC79 state a failed commit rolls the column back to NULL or an older value; `again` returns Err; Try again finds no file or memory, `picked` None, the default runs. At b3c5402 `keep(&db, id, None)?` was its own autocommit statement and failed before the file was touched. On L1: the fresh witness is right that the pick is lost, and the oath ("Try again still uses the column pick") is false on this path; the fresh witness is wrong that the old code had the same exposure (its failure points all came before the irreversible step; only a crash window is comparable). The AC79 test can't tell: `refuse` is a BEFORE UPDATE trigger.
- experiment: throwaway copy of `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick`; keep `refuse` for `choose`, drop `no_stt_pick` before `again`; install a commit hook that turns every commit into a rollback (`sqlite3_commit_hook` via `rusqlite::ffi` returning 1, or the `hooks` feature, `commit_hook(Some(|| true))`), which also fires on autocommit statements, so it is fair to old and new code. `again(id, Local)`, remove the hook, `fail` false, `retry(id)`, wait FollowUp. Expected now: file and memory gone, then `(1, Some(Cloud), None)`. On b3c5402: kept, then `(0, None, Some(Local))`. Fix candidates: on a failed commit put the file (`keep_pick_file`) and memory back from what `drop_unsaved` took; or remove the file only after the commit with a guard holding the pick until then.
- precedent: P5

(correctness, no other charge: L2 predates, not worse; one connection behind one mutex, no other open transaction, readers don't block a WAL commit; AC73, AC80, AC81 hold; AC79 holds only for a refusal at statement time.)

(architecture: no charges. C80 fixed as ruled (house transaction pattern; put-back and eprintln gone; comment true). L1 noted, not charged: the only new window is an I/O error at commit after the file is gone, which in the AC79 path loses a pick that lived only in the file; under WAL a busy database fails at the UPDATE, not the commit; avoiding it needs a rename-aside step.)

(compatibility: no charges. L2: a kept value this build can't read counts as no pick on Try again and launch, as AC53 pins and as before the round; the newer build's value is no longer destroyed. Nothing stored changes shape.)

(standards: no charges; R2, R4, R5, R7, R8, R10 apply to meeting_session.rs and hold on every added or changed line.)

## Evidence, phase two

Courtroom at a8b24ed (code 1c26763). Throwaway test `exp_c81_c82_refusal_at_commit` beside the AC79 test: same setup (Endpoint default, `refuse` blocks `choose(id, false)`, write-up fails), then `no_stt_pick` dropped and `rusqlite::ffi::sqlite3_commit_hook` returning 1 installed under `unsafe`, so every commit, autocommit included, becomes a rollback. `again(id, Local)`, hook removed, `fail` cleared, `retry(id)`, wait FollowUp. All reverted, courtroom clean. No new charges.

| Code | `again` | File / memory after | Retry (uploads, endpoint, picked) |
|---|---|---|---|
| Now (1c26763) | `Err("constraint failed")` | false / false | `(1, Some("Cloud"), None)` |
| b3c5402's `again` | `Err("constraint failed")` | true / true | `(0, None, Some(Local))` |

- **C81: proven.** Audio uploaded to the Cloud Endpoint against an explicit Local pick; the old code didn't.
- **C82: proven.** Same run, same defect, a regression from this round.
- **Fix candidate, green.** Before the transaction `let held = self.unsaved(&db, id).ok().flatten();`; on `Err` from `tx.commit()`, put `held` back in `unsaved` and the file (`keep_pick_file`, logging a failure), then return the error. The experiment passes (`(0, None, Some(Local))`), `cargo test --lib meeting_session` 67/67, clippy clean. Use `.ok().flatten()`, not `?`: with `?`, a damaged pick file would make Transcribe again fail, though it is the way out that error names; no existing test catches the `?` version.

## Rebuttal

A fresh defence witness, with evidence only.

### C81
No rebuttal; conceded. meeting_session.rs:357 removes the file and the `unsaved` entry (:318-325) before `tx.commit()` at :358 can fail; phase two shows `(1, Some("Cloud"), None)` now against `(0, None, Some(Local))` on b3c5402, which breaks AC79 (spec.md:162); a refusal at commit is still the database refusing. Mitigation, not a defence: the order was prescribed (trial-6.md, C79 `next`: "Commit only after the file is removed"), and the ruling didn't foresee a commit failure. P4 doesn't apply: the phase-two fix changes no AC or answer.

### C82
No rebuttal; conceded. The same defect, lines and experiment as C81; rule them together under one fix (the phase-two candidate with `.ok().flatten()`, plus a commit-failure test).

## Rulings

A judge agent (opus) ruled from the charge blocks, phase two and the rebuttal. Pasted verbatim.

### C81: escalated
- why: The charge is guilty on the evidence. It is a security charge at high tier, so it goes to the owner. meeting_session.rs:355-358 matches what the charge says: `drop_unsaved` (:318-325) deletes `stt_pick.json` and the `unsaved` entry, and only after that can `tx.commit()` fail. The database is in WAL mode (storage.rs:97). Phase two installed a commit hook that turns every commit into a rollback, and so is fair to both versions. Current code (1c26763) gives `(1, Some("Cloud"), None)`: the meeting audio is uploaded to the Endpoint against an explicit Local pick. b3c5402 gives `(0, None, Some(Local))`. This breaks AC79 (spec.md:162) and is P5. The defence conceded. P4 does not apply: the fix changes no acceptance criterion and no scope answer. No spec change is needed, so the owner only has to confirm the fix below.
- next: Use the phase-two fix that passed. Before the transaction, `let held = self.unsaved(&db, id).ok().flatten();`. Use `.ok().flatten()`, not `?`, so a damaged pick file can't block Transcribe again. If `tx.commit()` returns `Err`, put `held` back in `unsaved` and back in the file (`keep_pick_file`, logging a failure to write it), then return the error. Add the phase-two commit-hook case as a permanent test next to `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick`. After `again` fails, it asserts that the file and memory are kept, `picked == Some(Local)`, and `retry` makes 0 uploads. Update the comment at :350-353 to cover a refusal at commit.

### C82: guilty
- why: It is the same defect at the same lines as C81 and was proven by the same phase-two run. The pick file and the memory entry are gone, and Try again uploads to Cloud. b3c5402 keeps the pick and makes 0 uploads, so this round introduced it. The AC79 test can't catch it because its `refuse` trigger fails at the UPDATE, not at the commit. The defence conceded.
- next: The C81 fix and its test. They close this charge too.

### After the rulings
- Architecture debt: none.
- Precedents applied by the guilty charge (and by the escalated one, which is guilty on the evidence): P5 (C81, C82).
- Proposed P5 extension (a bug): a fix wraps a store write in a transaction and, before the commit, does a step that can't be undone (deleting a fallback file or a memory copy). It treats the statement as the point of failure. But in WAL mode, a disk-full or I/O error, or a deferred constraint, shows up only at `COMMIT`, after the fallback is gone. Check: anything irreversible done inside a transaction is either restored when the commit returns `Err` or moved to after the commit. A test that makes the write fail with a BEFORE trigger doesn't exercise a failure at commit, so add a commit-hook test (`sqlite3_commit_hook` returning 1).
- Note: trial-6's C79 `next` ("Commit only after the file is removed") set the order that caused this regression. The extension above is the lesson from that ruling.
- Coordinator: P5 hits bumped on the job branch. Ticket #499 filed (the flaky clock test).

## Retro

None. No guilty quality charge.
