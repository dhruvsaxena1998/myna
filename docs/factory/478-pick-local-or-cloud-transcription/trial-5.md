## Tier

**High** (fourth retrial, after the owner's fifth build round). Target: the round 5 diff, `1148050..e90cda0` without `docs/factory`, with trial 4's blocking charges C48, C51, C58, C66, C67, C68, the owner's rulings Q29 (a), Q30 (a), Q31 (a), Q32 (b), Q33 (a) (AC72 changed, AC76 to AC79), and quality C50, C52/C56, C59, C60, C61, C63, C65. Rows of `risk.md` the new lines match:

- Stored data (high): `stt_pick.json` gains a `started` field (`PickFile`); `UNREAD_PICK` becomes a stored prefix matched with `starts_with`; `Meetings::fail` now records every write-up failure.
- User data loss (high): `Meetings::start` fails on a leftover track it can't remove; `again` reorders the column write before the file removal.
- Concurrency (high): `again` and the write-up path change what they do under the pick and session locks.
- UI (medium): a Transcribe again button on the Meetings list row; the pill's `.acts.call` alignment.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Precedents on the diff's paths: P4, P5, P6, P7. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 5`, unedited.

### Fresh witness

From the code alone (diff `1148050..e90cda0`), without build.md or the trials. Ran nothing.

1. **Architecture.** The pick file moved into `Meetings` (`file_pick`, `keep_pick_file`, meeting.rs:1015-1033) as `PickFile { pick (flattened), started: Option<i64> }`; `file_pick` returns the pick only when `started == Some(meeting.started)`, else `Ok(None)` and the column. `older()` now applies only to `endpoint.json` and `play.*`. `write_up(With::Own)` calls `unsaved(id)` before locking the db; an `Err` goes to `meetings.fail(id, e)`; an unreadable file gives `UNREAD_PICK` + ". Use Transcribe again… Reason: …", a failed `started` query gives "Couldn't read the meeting: …" with Try again. `list()` matches `UNREAD_PICK` with `starts_with`. `again` runs `stt::keep(None)` before `drop_unsaved`. `start` notes leftover `mic.*`/`them.*` it can't remove and fails with "Couldn't start the recording: an older meeting's file is in the way"; the error path deletes the row. `audio` ignores a `play.*` older than `started`. UI: the unread row's Transcribe again calls `onredo` → `openMeeting(id, true, true)` → `redoFirst` → `openRedo()` once on mount.
2. **Why.** As Q29 (a), Q30 (a), Q31 (a), Q32 (b); C66: column before file, so a refusal leaves the pick intact.
3. **Assumptions.** A pick file without `started` is ignored and the default used (P5), safe only if no shipped build wrote that form (not verified). `started` is never rewritten. The `mic.*`/`them.*` match is wider than needed (`mic.part.*` would fail the start), a stuck directory or other name is ignored, and a `read_dir` failure flags nothing. With the clock behind, Play remakes its own file each time (CPU only). An old play file that can't be removed or replaced presumably makes Play error rather than play old audio; not verified. `serde(flatten)` with the tagged `Pick` round-trips (test at meeting_session.rs:1955); an older reader ignores `started`.
4. **Races.** The pick is now read outside the db lock (meeting_session.rs:487-489). A Try again that read the pick, racing a Transcribe again that clears column and file, then writes the old pick back through `save_pick` → `keep(Some(p))`, undoing the clear. Before, `unsaved` read under the lock `again` holds. Narrow, but new. `file_pick` takes `self.db`; its one caller runs unlocked, so no deadlock today, but a future caller holding the lock would deadlock. `again` with a file it can't remove: column cleared, file and memory still outrank it, so the meeting keeps its pick. A failed start leaves nothing half started.
5. **Proof.** Names the six new Rust tests and the AC77, C50 and badge UI tests; ran none.
6. **Blast radius.** Every `With::Own` write-up, every Play, every recording start, `list()`, `transcribe`'s failure recording, every Transcribe again; `Meetings.svelte`'s new required `onredo` with one caller.
7. **Not tested.** The race in 4; a pick file without `started`; an old play file that can't be removed; Play remade while the clock is behind; the over-wide `mic.part.*` match; a `read_dir` failure; a leftover `them.*`.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | L2, L3, L4 |
| 4 Races | L1, L6 |
| 5 Proof | agree (fresh witness ran nothing; Evidence runs them) |
| 6 Blast radius | agree |
| 7 Not tested | L5, L7, and L1 to L4 |

- **L1 (races).** The author says a pick read before the lock is safe because memory comes first. The fresh witness finds a Try again that read the pick before a concurrent Transcribe again cleared it writes the old pick back (`save_pick` → `keep(Some(p))`). Is the interleaving reachable (retry needs failed, again needs settled), and what does it send?
- **L2 (assumptions).** A pick file with no `started` counts as no meeting's, so the default is used (P5). Both say only unshipped rounds wrote that form; check no released build or `main` writes `stt_pick.json`.
- **L3 (assumptions).** The leftover-track check matches any `mic.*`/`them.*` name and ignores a `read_dir` failure. Too strict (`mic.part.*`) or too loose (a track it can't list)?
- **L4 (assumptions).** An old `play.*` that can't be removed or replaced: does Play error, or still serve the old meeting's audio (AC78)?
- **L5 (not tested).** A leftover `them.*` that can't be cleared is untested.
- **L6 (races).** `file_pick` takes the db lock itself; any caller already holding it deadlocks (AGENTS.md *Tests*).
- **L7 (not tested).** Nothing ran in the real app; the row button and the dialog are proved with `fakeTauri`, the badge in Playwright WebKit.

## Evidence, phase zero

Matrix 79/79 proved (verify.md `## Round 5`). Done-checks: `cargo test` 548 passed, 11 ignored, nothing hung; `pnpm check` 0/0; unit 66/66; commands 16/16; contrast pass; UI 432/432; clippy, no warning on a line this job added.

Trial 4's blocking charges, red with round 4's line put back in today's file, green now:

| Charge | Test | With round 4's line |
|---|---|---|
| C48 | `a_local_pick_saved_after_the_clock_stepped_back_is_still_used` | red, `(1, Some("Cloud"), None)` |
| C51 | `a_database_error_reading_the_meeting_fails_with_its_reason_not_as_an_unreadable_pick` | red |
| C58 | `a_failure_that_starts_with_the_unread_pick_marker_is_an_unread_pick_whatever_follows` | red, `[]` instead of `[1]` |
| C66, C67 | `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` | red (the old order in `again`) |
| C68, play | `playback_ignores_a_play_file_older_than_the_meeting` | red, the old bytes play |
| C68, track | `a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why` | red |

Other bites: AC77, hiding the row button turns 2 UI tests red, turning off `redoFirst` 1. C52, removing `align-items: center` turns both badge tests red (4 px). C50, the getter before the listeners turns the test red; `Promise.all([])` for `Promise.all(un)` stays green (the fake `listen` registers on call).

Exhibits: `exhibits/t5-main-stt-unreadable-row-{light,dark}.png`, `t5-meeting-stt-redo-from-list-{light,dark}.png`, `t5-pill-stt-badge-{light,dark}.png`, `t5-pill-stt-onmac-badge-{light,dark}.png`. Badge, Local and Whisper centres all at y=676.

New charge:

### C69 (T5E1): The pick file now needs a database read to be written; when that read fails too, a relaunch loses the Local pick and Try again sends the audio to the default Endpoint
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs `Meetings::keep_pick_file` (`started(db, id)?` before `std::fs::write`), called from meeting_session.rs `save_pick`
- evidence: throwaway test, removed. Default Endpoint "Cloud", `refuse(stt_pick)` trigger on, `meeting.started` renamed so its read fails, Local clicked; then column restored, trigger dropped, meeting set back to `recorded`, relaunch, `resume`. Now: `file=false mem=true`, then `uploads=1 endpoint_of=Some("Cloud") picked=None`. Round 4 (`1148050`): `file=true mem=true`, then `uploads=0 endpoint_of=None picked=Some(Local)`. Needs the read to fail at the same moment the write is refused.
- experiment: none (shown)
- precedent: P5
- spec-change: yes (AC76 names the database as the source of `started`)
