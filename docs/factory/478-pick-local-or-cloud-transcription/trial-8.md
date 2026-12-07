---
tier: high
blocking: [C84]
charges:
  C83: guilty
  C84: escalated
---

## Verdict

Tier high. Blocking: C84. Trial 7's C81/C82 is fixed for a pick Myna can read, red then green, and all 81 criteria are proved. But a pick file Myna can't read (damaged by a full disk, or one it can't open) is deleted and not put back when the commit is refused, and the pill's Try again then uploads the audio to the Endpoint after a Local pick (proven, one click; round 7 had the same hole, round 6 didn't). The fix moves the file aside and back instead of deleting it; it passed as a throwaway in phase two. C84 is a guilty security charge at high tier and the rounds are used up, so the owner rules, together with whether the pill should stop offering Try again for an unreadable pick.

- C84 (escalated, security): a damaged or unopenable pick file plus a refused commit loses the pick, and the pill's Try again uploads. Fix: rename the file aside, rename it back on a failed commit.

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

## Charges

Phase one: compatibility, standards and correctness filed no charges; their notes are below. Correctness and security disagree on L1: correctness holds the Endpoint can only be reached through the user's own new pick, security finds the pill's Try again (no `unread_pick` check) reaches `retry`. Phase two decides it.

### C84 (T8S1): C81 is fixed only for a pick Myna can read; a pick file it can't read is `.ok()`'d to "no pick", deleted and not put back when the commit is refused, which lifts the Q26 block, so Try again on the pill uploads the meeting audio to the default Endpoint after the user's Local click
- prosecutor: security
- class: security
- where: src-tauri/src/meeting_session.rs:356 (`let held = self.unsaved(&db, id).ok().flatten();`), :358-367 (`drop_unsaved` removes the file; on `tx.commit()` Err only `Some(held)` is put back); the reachable Try again: src/routes/pill/+page.svelte:248 (shown for any `failed` notes, no `unread_pick` check) and :97 `meeting_retry`; `retry` (:327) checks only `failed(id)`.
- evidence: from the code. Q26/P5: an unreadable pick file blocks every write-up (`file_pick` Err `UNREAD_PICK`, meeting.rs:1029; `write_up` :507-518 fails without the setting). The new line turns that Err into `held = None`; `drop_unsaved` deletes the file; a refused commit rolls the column back (NULL in the AC79 state); nothing is restored. Next `retry` → `unsaved` Ok(None) → `stt::picked` None → setting → Endpoint upload. The trigger is correlated: a pick file exists only because the database refused the pick; on a full disk `keep_pick_file`'s `fs::write` can leave an empty file, the damage Q26 quotes ("EOF while parsing… column 1"), and the same full disk refuses the commit of Transcribe again, the way out that error names. A file `fs::read` can't open (EACCES) is the same path. The main window offers only Transcribe again; the pill's Try again stays open and calls `retry`. Not worse than 1c26763 (the file was lost in every case there); absent at b3c5402. Trial 7 phase two chose `.ok().flatten()` over `?` without checking this case.
- experiment: setup of `a_damaged_pick_file_does_not_block_transcribe_again` (Endpoint default, Local pick refused, memory entry removed, file "not json"); drop `no_stt_pick`, install the `roll_back` commit hook; `s.again(id, &Local)`; remove the hook, clear `fail`; check `failed`, `s.retry(id)`. Expected now: `again` Err, the file gone, retry `(uploads 1, Some("Cloud"), None)`. After a fix: the file back with its damaged bytes, `retry` fails with `UNREAD_PICK`, 0 uploads. Also check the pill keeps "failed" with Try again after `again`'s Err. Fix candidates: read the raw bytes before the transaction and write them back on a failed commit, or rename the file aside before `drop_unsaved` and back on Err (needs no free space, narrows L3). Add the test.
- precedent: P5

(security, no other charge: L3 same limit as `save_pick`; C81/C82 for a readable pick fixed; P6, P7 untouched.)

### C83 (T8A1): The put-back on a refused commit copies `save_pick`'s "hold an unsaved pick" block (memory insert, `keep_pick_file`, the same eprintln text), so the rule for holding a pick the database won't take lives in two places, already in a different order
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:361-366 (`if let Some((pick, started)) = held { if let Err(f) = self.meetings.keep_pick_file(...) { eprintln!("meeting {id}: the pick isn't beside the recording either, so a relaunch loses it: {f}"); } self.unsaved.lock().unwrap().insert(id, (pick, started)); }`), duplicating :297-300 in `save_pick`
- evidence: from the code. Both write the same two stores and print the same message; `save_pick` writes memory then the file, the put-back the file then memory. A future change to how an unsaved pick is held (an emit, another store) must be made twice. Fix: `fn hold(&self, id, pick, started)` doing the insert, the file write and the logged failure, called from both; about 4 lines net, no behaviour change. Not blocking.
- experiment: none

(architecture, no other charge: the fix matches trial 7's ruling point for point; the test-only `unsafe` commit hook is acceptable (true SAFETY comments, removed before the asserts; the safe `hooks` feature would add a production dependency feature for one test); the restore belongs in `again`, under the guard throughout (P6, P7 hold). L1: the restore re-serializes a parsed pick, so a file this build can't parse is deleted and not restored; the ruling chose parse-and-rewrite over rename-aside (double failure); correctness's lead. L2, L3: from the ruled `.ok().flatten()` and the accepted `save_pick` limit.)

(correctness: no charges. L1: the Q26 block was already lifted at 1c26763, not worse here; and it can't reach the Endpoint: again returns before write_up, the failure still starts with UNREAD_PICK, the page offers only Transcribe again, a launch doesn't rerun failed meetings. L2: a file it can't open ends like L1; a failed started SELECT plus an accepted UPDATE plus a refused COMMIT in one lock hold is narrower than C81 and predates the diff. C81/C82 fixed in every state where the pick can be read; P4-P7 hold.)

(compatibility: no charges. The put-back writes through keep_pick_file, the same PickFile format; a refused commit leaves the column as it was; no stored shape changes.)

(standards: no charges; R2, R4, R5, R7, R8, R10 hold on every added or changed line.)

## Evidence, phase two

Courtroom at 10fcde7 (code 79e835e). Throwaway `c84_experiment`: `offering(true)` (default Cloud), `fail` on; the meeting stops, the database refuses the Local pick, the write-up fails; trigger dropped, memory entry removed, "not json" written to the pick file; `retry` gives the real unread-pick failure ("… The file is damaged.", 0 uploads). Then the `roll_back` hook, `again(id, Local)`, hook removed, `fail` cleared, `retry`.

| Code | `again` | Pick file after | `failed()` | `retry` | Uploads | Ends as |
|---|---|---|---|---|---|---|
| now (79e835e) | `Err("constraint failed")` | gone | true | Ok | 1 | done, endpoint "Cloud", picked None |
| 1c26763 (round 7) | `Err("constraint failed")` | gone | true | Ok | 1 | done, endpoint "Cloud" |
| b3c5402 (round 6) | `Err("constraint failed")` | kept, "not json" | true | Ok | 0 | still failed, unread pick |

- **C84: proven.** No worse than round 7, absent at round 6.
- **Reachability (settles the disagreement):** the main window offers only Transcribe again (Meeting.svelte:605, Meetings.svelte:236), but the pill shows Try again for any failed notes (pill/+page.svelte:248), keeps a failure on screen until it's dealt with, and `again`'s Err sends no event, so the failed state stays. A throwaway Playwright test (fakeTauri pill, `meeting-notes` `{id:7, state:"failed", error:"Myna couldn't read your pick… The file is damaged."}`) showed "Couldn't write up your notes", the reason and Try again, and the click recorded `meeting_retry` `[{id:7}]`. Nothing retries a failed meeting on its own: `resume()` (lib.rs:1845) runs only `unfinished()`. So the leak takes the user's click on the pill's Try again.
- **Fix candidates, both green on "not json", `cargo test --lib meeting_session` 69/69:**
  - *Rename aside:* after `stt::keep(&tx,id,None)?`, rename `stt_pick.json` aside, `drop_unsaved` (memory only); on a failed commit rename it back (else write `held` as now) and put `held` back in memory; on success remove the side file. About +12 lines. New test `transcribe_again_the_database_refuses_at_commit_keeps_a_damaged_pick_file`: the file back with "not json", `retry` fails with `UNREAD_PICK`, 0 uploads; red without the fix. Covers a file that can't be opened (chmod 000) too: back, 0 uploads. Needs no free space. One clippy collapsible-if at :368 to rewrite as a let-chain.
  - *Raw bytes:* `fs::read` before, `fs::write` back; same size, but a file that can't be opened is lost and uploads once (red).
- Throwaways reverted, courtroom clean; patches kept in `/tmp/c84/`. No new charges.

## Rebuttal

A fresh defence witness, with evidence only.

### C83
No rebuttal on the facts (meeting_session.rs:361-366 repeats :297-300 in the opposite order). Context: trial 7's C81 `next` prescribed the put-back. The rename-aside fix for C84 changes this block to "rename back, else write `held`", so the helper would cover only the fallback; land both in one change. Conceded, non-blocking.

### C84
Mostly conceded. Mitigation only: the line is the one trial 7's ruling prescribed (C81 `next`; comment at :354-355); P4 covers ACs and answers, not a ruling, and Q26/AC71 (an unreadable pick sends nothing) support the charge; no worse than 1c26763 (1 upload there too), absent at b3c5402; it needs an unreadable file, a refused commit and a click on the pill's Try again (pill/+page.svelte:248). No evidence answers the charge: phase two shows the file gone and 1 upload to "Cloud" after a Local pick (P5). The rename-aside candidate meets both goals (don't block Transcribe again, don't lose the file), 69/69, and covers chmod 000.

## Rulings

A judge agent (opus) ruled from the charge blocks, phase two and the rebuttal. Pasted verbatim.

### C84: escalated (guilty on the evidence, security at high tier)
- why: The cited code says what the charge claims. meeting_session.rs:356 `.ok().flatten()` turns an unreadable pick into `held = None`. `drop_unsaved` (:358, :317-323) deletes the file. On a refused `tx.commit()` (:359-367) only `Some(held)` is put back. After that, `retry` (:327) checks only `failed(id)`. Phase two reproduces this at 79e835e: `again` returns Err, the pick file is gone, `failed()` is true, and `retry` makes 1 upload, ending done with endpoint "Cloud" after a Local pick. At b3c5402 there were 0 uploads. The Playwright run shows the pill's Try again (pill/+page.svelte:248) sends `meeting_retry` for an unread-pick failure, which settles the phase-one disagreement: the user can reach this with one click. The rebuttal concedes the facts. Its mitigations (trial 7 prescribed the line; no worse than 1c26763) are arguments, not evidence against the charge. This is P5: a Local choice falls back to a default that sends audio off the Mac, against Q26/AC65 (an unreadable pick sends nothing). It is guilty security at high tier, so it goes to the owner.
- next: Use the rename-aside candidate (patch in /tmp/c84/). After `stt::keep(&tx, id, None)?`, rename `stt_pick.json` aside and clear only the memory entry. On a failed commit, rename the file back (else write `held` as now) and put `held` back in memory. On success, remove the side file. Add `transcribe_again_the_database_refuses_at_commit_keeps_a_damaged_pick_file` ("not json" comes back, `retry` fails with UNREAD_PICK, 0 uploads). Cover the chmod 000 case too. Rewrite the collapsible-if at :368 as a let-chain for clippy. Update the comment at :350-355. Reject the raw-bytes candidate: a file that can't be opened still uploads once. No acceptance criterion changes: Q26/AC65 already require this.

### C83: guilty (non-blocking, quality)
- why: The put-back at meeting_session.rs:361-366 repeats `save_pick`'s :296-299: the same memory insert, the same `keep_pick_file` call and the same eprintln text, in the opposite order. The rebuttal concedes it.
- next: Land it with the C84 fix. Pull out `fn hold(&self, id, pick, started)` (memory insert, then `keep_pick_file` with the logged failure). Call it from `save_pick` and from the rename-back fallback in `again`. No behaviour change.

### After the rulings
- Architecture debt: none beyond C83. It is fixed in the same change.
- Precedents applied: P5 (decides C84). P4 checked: the fix follows Q26/AC65 and undoes no criterion or user choice. P6 and P7 are not touched, since the restore stays under the db guard in `again`.
- Proposed P5 extension (data-loss path): "A restore-on-failure that rebuilds a fallback copy from its parsed form loses the copy it couldn't parse or open. Check that an unreadable copy survives the failed path too: move it aside and back, don't parse and rewrite." Add C84 to P5's hits (7).
- Pill Try again (pill/+page.svelte:248): once C84 is fixed, Try again on an unread-pick failure fails safely (UNREAD_PICK, 0 uploads), so it is not a leak. It does contradict Q26's own reasoning ("Try again can never work in this state, so it shouldn't be the button on offer"). Q26 was scoped to the page, and the pill still offers Try again, which fails the same way every time. Changing what the pill shows is a user-visible change, so it is a spec change. The owner should decide it with this escalation: either a small in-job fix (on an unread-pick failure the pill shows Open, pointing to Transcribe again, instead of Try again), or a follow-up ticket. Keeping the pill aligned with the page in this job is recommended, because it also removes the click that made C84 reachable.
- Coordinator: P5 hits bumped on the job branch.

## Retro

None. C83 is a duplication bug fixed in the same change, not a style rule.
