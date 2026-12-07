---
tier: high
blocking: []
charges:
  C85: guilty
  C86: guilty
  C87: guilty
---

## Verdict

Tier high. No blocking charges. Round 9 replaces the clear with one pick setter, and trial 8's C83 and C84 are gone: the 36-cell fault matrix (AC82) uploads in 7 cells on round 8 and in none now, and all 85 criteria are proved. Correctness, compatibility, security, standards and ui filed no defect. Three quality charges were found guilty and go to [#501](https://github.com/dhruvsaxena1998/myna/issues/501): a pill click can freeze for up to half a second under heavy disk writes (C85), a second write-aside helper (C86), and the unread-pick test written twice (C87).

## Tier

**High** (eighth retrial, the round 9 redesign after the diagnosis and Q40). Target: `79e835e..8846ba8`, code in `src-tauri/src/meeting_session.rs`, `src-tauri/src/meeting.rs`, `src/routes/pill/+page.svelte`, `tests/meeting.spec.ts`; trial 8's C83 and C84. Rows of `risk.md` the new lines match:

- Stored data (high): one pick setter writes the pick file (temp, sync, rename), the `stt_pick` column, and removes the file.
- Concurrency (high): the setter runs under the database lock, from the pill, Transcribe again and the write-up thread.
- UI (medium): the pill shows Open instead of Try again for an unread pick (AC84).

Panel: correctness, compatibility, architecture, security, evidence, standards, ui, ux. Precedents: P4, P5, P6, P7.

## Testimony

### Author witness

The oath in build.md `## Round 9`, unedited.

### Fresh witness

From the code and spec only (`79e835e..8846ba8`); ran nothing.

1. **Architecture:** Entry points `meeting_stt_choose` → `choose`, `meeting_again` → `again`, `meeting_retry` → `retry` → `write_up(With::Own)`, the launch resume through `write_up`, and the `meeting-notes` event to the pill. The pick lives in the `stt_pick` column, `meetings/<id>/stt_pick.json` and the `unsaved` map; reads go memory, then file, then column. Before: `save_pick` wrote the column first and the file plus memory only on refusal; `again` cleared all three in a transaction with a put-back on a failed commit. After: one setter `save_pick(db, id, pick, started, or_stop) -> Result`, always under the db lock. (1) write `stt_pick.json.tmp`, `sync_all`, rename over `stt_pick.json` (a failed write removes the tmp); (2) with `or_stop` and a failed step 1, return "Couldn't save this meeting's pick: …"; (3) `stt::keep` as one autocommit statement; (4) column took it: remove the file (failure logged) and clear memory; column refused: memory, log any file failure, `pick_unsaved` and the AC69 note. `choose` and the `write_up` re-save call it with `or_stop=false`; `again` reads `meeting::started` (now `pub(crate)`) and calls it with `true`, starting the write-up only on success. `drop_unsaved` is gone. `notes_payload` adds `unread_pick` (error starts with `UNREAD_PICK`); the pill shows Open instead of Try again for it.
2. **Why this approach:** Rejected: the old clear (Q40 replaced it: Try again fell back to the default); column first, then file (an unreplaceable file would outrank the new column with an old pick); a transaction with a put-back (more paths, C81); writing the file in place (a crash could leave it truncated, read as UNREAD_PICK). File first by atomic rename makes step 1 the moment the change takes effect, so any later failure leaves the new pick or the old one, never none. `or_stop`: a pill click on a fresh meeting has no older pick to protect and its write-up must run (AC85); Transcribe again has one and must stop (AC73, AC80). The pill matches a structured field, not the sentence (C58).
3. **Assumptions:** `rename` is atomic on APFS and fails cleanly over a `uchg` file or a folder. `sync_all` is enough; the parent folder isn't fsynced, so after a power cut the rename may not have happened, which leaves the old file. A file failure with `or_stop=false` only ever sits over a file `file_pick` ignores (another meeting's leftover); if a meeting's own older file with the same `started` survived a `choose` or re-save of a different pick, it would outrank the column and bring the old pick back; no path found, nothing enforces it. The `meetings/<id>/` folder exists when the file is written. A folder in place of `stt_pick.json` is a dead end: `file_pick` reports UNREAD_PICK, the pill offers Open, Transcribe again fails at the rename; AC82 checks only that nothing uploads there. `unread_pick` depends on the `UNREAD_PICK` prefix surviving: `Err(this.meetings.fail(id, &e).err().unwrap_or(e))` replaces it when `fail` itself fails, and the pill then shows Try again.
4. **Races & failure:** Every setter and reader runs under `self.db`, so a Try again sees the pick before or after a whole `save_pick` (AC81). Not changed here: `again` checks `settled` before the lock and starts its write-up after it, so a concurrent `retry` on a failed meeting could start a second write-up. `choose` and `again` now F_FULLFSYNC under the db Mutex on the command thread (stall, not a correctness bug). Crash after the tmp write: a `.tmp` nobody reads; after the rename: the file names the new pick and wins at launch; after the column: both name the same pick. A refused column at the write or the commit leaves file and memory with the new pick, the write-up goes on with the note. Older builds: pre-#478 ignore both; earlier #478 builds read a non-NULL pick after Transcribe again and use it (the intended meaning), their own Transcribe again still clears; no schema change.
5. **Proof:** `cargo test … meeting_session`, expecting the renamed AC26/AC55, AC73, AC79, AC80, AC81, AC82 (0 of 36), AC84 payload and AC85 tests to pass; `playwright test tests/meeting.spec.ts -g "AC84"`; `pnpm check`, clippy; AC83 by `git grep "stt::keep"` and `keep_pick_file` outside tests: only `save_pick`.
6. **Blast radius:** `keep_pick_file` (only `save_pick` in production), `meeting::started` now `pub(crate)`, `save_pick` from `choose`, `again`, `write_up`; the additive `meeting-notes` field. Every pill click now does a file write, fsync, rename and remove even when the column works. A Transcribe again the database refuses now succeeds with the note (Q41 (a)). `retry_local` still leaves the pick.
7. **Not tested:** a power cut between steps, the rename's durability without a folder fsync; the folder-in-place dead end; `fail` erroring and losing the prefix; F_FULLFSYNC latency under the lock; concurrent `again` + `retry` (outside this diff); a real older #478 build on this data.

## Leads

- Q1, Q2, Q6: agree.
- Q3 → **L1**: a `choose` or write-up re-save (`or_stop=false`) whose file step fails over the meeting's *own* older file (same `started`) leaves that file to outrank the new column pick. The author assumes only foreign leftovers reach this path.
- Q3 → **L2**: a folder in place of `stt_pick.json` leaves no way out in the app: the page and pill point at Transcribe again, which fails at the rename. The author treats the folder cell only as "nothing uploads".
- Q3 → **L3**: when `meetings.fail` itself errors, the `UNREAD_PICK` prefix is lost and the pill shows Try again (AC84).
- Q4 → **L4**: F_FULLFSYNC on every pill click and Transcribe again, under the db Mutex on the command thread. Only the fresh witness names it.
- Q4 → **L5**: the parent folder isn't fsynced; after a power cut the rename may be lost, leaving the old pick or none.
- Q7 → **L6**: neither witness ran the app or screenshotted the pill's Open (Evidence's exhibit).
- Q7 → **L7**: concurrent `again` + `retry` starting two write-ups (predates this diff; only if made worse).

## Phase zero

Evidence, on `8846ba8` in the courtroom worktree: 85/85 proved, no new charges. `cargo test` 559 passed, 0 failed, 11 ignored; `pnpm check` clean; `pnpm test:ui` 434/434; clippy 14 warning sites, as round 8, none in a changed file.

- **AC82:** red on round 8 with only the test added (`git diff 79e835e --stat -- src-tauri/src`: 1 file, test only): "7 of 36 cells uploaded", the same 7 cells as the diagnosis. Green on `8846ba8`. A mutation that clears the pick after `save_pick` in `again` turns it red.
- **AC26, AC55:** green; red under the clear mutation.
- **AC73, AC80:** `again` calling the setter with `or_stop` false turns 4 tests red.
- **AC79:** not keeping a refused pick in memory turns both AC79 tests red (the matrix stays green, as the file keeps it).
- **AC85:** a file failure that always stops turns the AC85 and AC80 tests red.
- **AC83 (reading):** outside tests, `stt::keep` (always `Some`), `keep_pick_file` and the pick file's `remove_file` are each called only in `save_pick`; nothing sets `stt_pick` to NULL.
- **AC84:** Rust payload test green; the UI test is red with round 8's pill ("Expected: 0, Received: 1" Try again) and green now. Exhibit: [trial-9-pill-open.png](exhibits/trial-9-pill-open.png).
- **AC81 (weak):** green, but the test calls `save_pick` under the lock directly, not `again`; by reading, `again` holds `db` from the lock through `save_pick` to `drop(db)`. Noted, not charged.
- **Wiki:** `05-meeting-capture.md` matches the spec and the code.

## Charges

Phase one: standards, ui, compatibility and security filed no charges; correctness T9C1 and ux T9X1 claim one defect; architecture T9A1, T9A2. Ids below: C85 = T9C1 + T9X1, C86 = T9A1, C87 = T9A2.

### C85 (T9C1, T9X1): Every click on the pill and every Transcribe again now does an F_FULLFSYNC on the Tauri main thread while holding the db Mutex
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting.rs:1043 (`f.sync_all()`), called from `save_pick` in src-tauri/src/meeting_session.rs:268 (`choose`) and :350 (`again`). Both are sync `#[tauri::command]`s (src-tauri/src/lib.rs:400 `meeting_stt_choose`, :849 `meeting_again`), so they run on the main thread.
- evidence: Before round 9, the pill click wrote the pick file only when the database refused the pick. Now `save_pick` always writes the file first: create, `sync_all`, rename, then remove. On macOS, Rust's `sync_all` issues `fcntl(F_FULLFSYNC)`, which flushes the drive cache. That costs tens of ms, and can reach hundreds when the disk is busy, as it is just after a stop while the write-up compacts audio. The call runs with `self.db` locked, so write-up threads and every other db user wait as well. AC82 and the other tests show it is correct; this charge is about latency only.
- experiment: On the courtroom build, time `s.choose(id, false)` and `s.again(id, &Local)` (or `keep_pick_file`) 50 times. Run once on an idle disk and once while a large file is written concurrently (`dd if=/dev/zero of=/tmp/x bs=1m count=4000`). Report the median and p99 against round 8's `choose`, which wrote no file when the database took the pick. Not blocking unless p99 is noticeable on the pill (well over 100 ms).

- also filed as T9X1 (ux): the stall freezes the pill and the main window for the click the person just made; fix could make `meeting_stt_choose` and `meeting_again` `#[tauri::command(async)]` or skip the flush.
- phase two (Evidence): both commands are sync (lib.rs:400, :849), the db lock is held across `save_pick`. 50 runs each, debug build, APFS: idle disk `keep_pick_file` median 5 ms, p99 6-12 ms; round 8's `stt::keep` 0.05 ms. With `dd` writing 4 GB in parallel: p99 241, 310, 503, 535, 540 ms in 5 runs, every one the first (cold) write of the process; later writes 5-30 ms; the full `save_pick` path never over 47 ms. Proven under heavy parallel disk writes, not on an idle disk.

### C86 (T9A1): `keep_pick_file` adds a second write-aside-then-rename helper next to the one `markdown.rs` already has
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1037-1048 (`keep_pick_file`), compare src-tauri/src/markdown.rs:146-153 (`fn write`)
- evidence: `markdown::write` already writes to `path.with_extension("md.part")`, renames it over the target and removes the part file on error. `keep_pick_file` repeats the same steps inline with `json.tmp`, and adds only `sync_all`. So the codebase now has two private copies of its "never leave half a file" write, and only one of them syncs. Q42 rule 3 asks for the sync. It doesn't ask for a second copy. The fix is one shared helper (aside, sync, rename, clean up on error) that both callers use, which also gives Markdown export the sync. It doesn't change any AC.
- experiment: none (read the two functions side by side)
- precedent: none

### C87 (T9A2): Two places now decide "is this failure an unreadable pick" from the error text
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:546 (`notes_payload`), src-tauri/src/meeting.rs:1617 (`list`)
- evidence: `notes_payload` sets `unread_pick` with `error.is_some_and(|e| e.starts_with(meeting::UNREAD_PICK))`. `meeting::list` sets `r.unread_pick` with `r.failure...starts_with(UNREAD_PICK)`. The pill and the Meetings list/page show different buttons based on this flag, and each copy of the rule can drift from the other, for example if `meetings.fail` ever wraps or prefixes the message (see L3). The fix is a single `meeting::unread_pick(failure: Option<&str>) -> bool` next to `UNREAD_PICK` that both use. design.md says "as `meeting::list` does", which means the same rule, not a second copy, so P4 doesn't apply.
- experiment: none
- precedent: none

### No charge

- correctness, no charge: L1 unreachable (`choose` runs once via `take` before an own file can exist; re-save rewrites the pick it read; `again` stops at the file step); L2 predates, AC73 names it (P4); L3 predates, needs two failures, nothing uploads; L5 only "never empty" is promised and kept, round 8 had the same exposure; L7 predates, not worse. C83: put-back and `drop_unsaved` deleted, `save_pick` sole writer. C84: fixed, matches AC82's 36 cells. P4-P7 checked.
- ux, no charge: L1 left to correctness; L2 is what AC73 says (P4), the same dead end as round 8; L3 predates the diff and Try again then shows the backend's reason; L6 the exhibit shows AC84, and page, list and pill agree; Q40, Q41 owner choices (P4).
- architecture, no charge: L1, L2, L3 correctness; L4 pinned by Q42 rules 2-3 and design.md (P4); L5 decided by Q42 rule 3; L6 Evidence's; L7 predates, not made worse. Also `or_stop` with always-Ok Result (design.md pins it), AC81 test calling private `save_pick` (design.md), fakeTauri payload matches the Rust literal, README line 24 true, P6/P7 hold.
- standards: No charges. R1-R9 checked against every added or changed line: no new command or event name (R2, R4), new unwraps only on locks (R5), tests named as sentences in `mod tests` (R7), `notes_payload` documented (R8), pill lines use runes syntax (R1, R9), no new invoke or error-to-text (R3, R6). R10 is on main, not in the worktree's file, so not applied.
- ui: No charges. The exhibit shows the full reason, Open and Dismiss, no Try again; Open reuses the pill's `.act` button (same size, colour, radius), accessible name "Open". The only change (`+page.svelte:248`) adds `&& !notes.unread_pick`; the failure falls through to `openNotes` (`meeting_open {id}`, then dismiss). L6 answered by the exhibit; L3 left to correctness.
- compatibility: No charges. No migration; the same `stt_pick` column and `PickFile` JSON; one working file (`stt_pick.json.tmp`) nothing lists or reads; one additive field on `meeting-notes`. v0.0.2-beta.27 has no `stt_pick`, so a downgrade ignores all of it. A round 8 #478 build reads the non-NULL pick Transcribe again now saves, the intended meaning (Q40, P4). L1-L5, L7 are not cross-version; L6 outside the role.
- security: No charges. No new command, capability, webview path, process or secret. C84 fixed: `again` neither reads nor deletes the file; the rename replaces a damaged file with the Local pick, a locked file or folder fails the rename and changes nothing, a refused write or commit leaves file and memory on Local (AC82, red under the old clear). C83 gone with the put-back and `drop_unsaved`. L1: no reachable path (`choose` runs once per meeting before its own file can exist; the re-save writes back the pick it read; foreign files fail the `started` check). L2, L3: no upload (`retry` re-reads and fails with UNREAD_PICK). L5: same window as before, not made worse. L7: predates the diff; either order uses a pick the user chose.

## Rebuttal

- **C85:** the sync is required, not chosen: questions.md Q42 rule 3 ("The temporary file is synced before the rename. Without it, a power cut can leave an empty `stt_pick.json`, which Myna reads as a pick it can't read.") and design.md "The pick setter (round 9)" step 1. The lock is required too: AC81 (a Try again reads the pick before or after the whole change). Evidence's numbers: idle 5 ms; the 241-540 ms cases are the first write of a process under a 450 MB/s parallel writer.
- **C86:** no rebuttal.
- **C87:** no rebuttal.

## Rulings

Judge agent, verbatim:

- **C85: guilty** (quality). The cited code checks out: `keep_pick_file` (meeting.rs:1043) calls `sync_all` under the db lock from the sync commands `meeting_stt_choose` and `meeting_again`, so on the main thread. Phase two measured p99 241 to 540 ms under a parallel 4 GB write, over the charge's own 100 ms bar, if only on the first (cold) write. The rebuttal shows the sync and the lock are required (Q42 rules 2 and 3, AC81), not that they must run on the main thread, so it doesn't answer the stall. Next: make `meeting_stt_choose` and `meeting_again` `#[tauri::command(async)]`, keeping the sync and the lock; don't drop `sync_all` (Q42 rule 3).
- **C86: guilty** (quality). meeting.rs:1037-1048 repeats markdown.rs:146-153 (`write`): side file, rename over the target, remove on error; the only difference is `sync_all`. No rebuttal. Next: one shared helper (aside, sync, rename, clean up), used by `keep_pick_file` and `markdown::write`.
- **C87: guilty** (quality). meeting_session.rs:546 and meeting.rs:1617 each repeat `starts_with(UNREAD_PICK)`, and the pill and the Meetings list choose their buttons from it. No rebuttal. Next: `meeting::unread_pick(failure: Option<&str>) -> bool` next to `UNREAD_PICK`, called from both; `list` keeps its `state == "failed"` check.

Blocking: none; all three are quality. Nothing goes to the owner: no `spec-change: yes`, no security or compatibility charge.

**Follow-up:** the three fixes are filed as [#501](https://github.com/dhruvsaxena1998/myna/issues/501) (`needs-triage`, milestone 05 · Meetings) rather than another build round: C85's fix changes which thread two commands run on, which needs its own review at high tier. No architecture debt. **Precedents:** no guilty charge applied one; none proposed (C85 is a latency finding, C86 and C87 are idiom, so they go to the retro).

## Retro

### R23: A rule read back from stored text lives in one predicate next to its marker (`meeting::unread_pick(failure)`); callers never repeat `starts_with(MARKER)`
- severity: should
- paths: src-tauri/src/**/*.rs
- why: two copies of the same test drift, and the pill and the list then disagree about which button to show
- from: C87
- decision: pending

### R24: A file written whole goes through the one write-aside helper (write aside, sync, rename, clean up on error); no second inline copy
- severity: should
- paths: src-tauri/src/**/*.rs
- why: copies drift; here only one of the two synced
- from: C86
- decision: pending

C85 skipped: a latency finding about which thread a command runs on, not an idiom.
