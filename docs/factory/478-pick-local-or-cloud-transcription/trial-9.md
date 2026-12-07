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
