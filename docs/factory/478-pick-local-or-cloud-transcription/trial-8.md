## Tier

**High** (seventh retrial, after the owner's eighth build round). Target: the round 8 diff, `1c26763..79e835e` in `src-tauri`, with trial 7's blocking C81/C82 (one defect). Rows of `risk.md` the new lines match:

- Stored data (high): `again` puts a held pick back in memory and the pick file when the commit fails.
- Concurrency (high): the put-back runs under the database lock `again` holds.

No UI file changed. Panel: correctness, compatibility, architecture, security, evidence, standards. Precedents: P4, P5, P6, P7.

## Testimony

### Author witness

The oath in build.md `## Round 8`, unedited.

### Fresh witness

From the code alone (diff `1c26763..79e835e`), without build.md or the trials. Ran nothing.

1. **Architecture.** Only `again` (meeting_session.rs:347-372) changed. Under the db lock it first reads the held pick, `self.unsaved(&db,id).ok().flatten()` (:356; memory, else the file, :279-284). If `tx.commit()` fails (:360) it writes the file again (an error only logged) and puts the pick back in memory (:361-366), then returns the commit error. Success path unchanged.
2. **Why.** File removal after the commit reopens C43; rename-aside is more code; `?` would block Transcribe again on a damaged file, the way out its error names (:355, test :2014).
3. **Assumptions.** (a) `.ok()` collapses every read error to "no pick": a file it can't open, or `started(db,id)` failing in `file_pick` (meeting.rs:1030); with a failed commit after it, the file is deleted and not restored. (b) A damaged file: `write_up` refuses to transcribe while it can't be read (Q26, :509); after a Transcribe again whose commit fails, the file is deleted and not restored, so the next Try again or launch uses the column or the setting, possibly an Endpoint (*Must never happen* 2, narrow, arguable since the file's pick is unknowable). (c) `held.started` is still the meeting's (Delete can't interleave under the lock). (d) A commit-hook rollback stands in for a real WAL commit failure. (e) A failed `keep_pick_file` in the restore leaves the pick in memory only, lost on relaunch, as in `save_pick`.
4. **Races.** The guard is held through commit and restore, so AC81 holds; Delete blocks on the lock. A crash between `drop_unsaved` and the commit loses a file-only pick, a window that was there before. No format change.
5. **Proof.** Names the commit-hook test (:1985) and the damaged-file test (:2014); ran none.
6. **Blast radius.** `again` only; one new read (file plus a `started` query) on every Transcribe again.
7. **Not tested.** 3(a), 3(b), a failed restore write, a real disk-full commit, the crash window.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | L1, L2, L3 |
| 4 Races | L1 (the author says a damaged file with a refused commit ends where Transcribe again was asked to go; the fresh witness says it lifts the Q26 block and the next Try again uses the column or the setting) |
| 5 Proof | agree |
| 6 Blast radius | agree |
| 7 Not tested | L1, L2, L3 |

- **L1.** A damaged pick file plus a refused commit: the file is deleted and not restored, so the Q26 block (no write-up while the pick can't be read) is lifted and the next Try again or launch uses the column or the setting. Was it so at 1c26763 and at b3c5402?
- **L2.** Read errors other than a damaged file (a file it can't open, a failed `started` query) also give no `held`.
- **L3.** A failed `keep_pick_file` during the put-back leaves the pick in memory only.

## Evidence, phase zero

Matrix 81/81 proved (verify.md `## Round 8`). Full `cargo test` 3 runs: 556 passed, 11 ignored each; run 1 also failed only `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (#499). Clippy unchanged, nothing in meeting.rs or meeting_session.rs. No frontend change.

- **C81/C82:** `transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick` red with 1c26763's `again` (meeting_session.rs:1997, "the pick stands, in the file and in memory"), green now. Phase two's commit-hook throwaway on today's code: `again` `Err("constraint failed")`, file and memory kept, retry `(0, None, Some(Local { model: None }))` (trial 7: `(1, Some("Cloud"), None)`).
- **Damaged-file test bites:** with `?` for `.ok().flatten()`, `a_damaged_pick_file_does_not_block_transcribe_again` goes red (`Err("Myna couldn't read your pick … The file is damaged.")`); green restored.
- **L3, a failed `keep_pick_file` in the put-back** (throwaway: the hook also makes a folder at the pick path, "Is a directory (os error 21)"): memory is put back anyway; Try again in the session sends nothing `(0, None, Some(Local))`; after a relaunch with the folder still there the read fails as unreadable and nothing is sent; after a relaunch with the folder gone the pick is lost, `(1, Some("Cloud"), None)`. That needs the commit refused, the file write refused and a relaunch, the same accepted limit as `save_pick`. No charge; noted for the judge against AC79's "(file and memory)".

No new charges. Throwaways reverted, courtroom clean.
