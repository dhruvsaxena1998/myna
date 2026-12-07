---
tier: high
blocking: [C69, C70, C71]
charges:
  C69: escalated
  C70: guilty
  C71: guilty
  C72: guilty
  C73: guilty
  C74: acquitted
  C75: acquitted
  C76: guilty
  C77: guilty
---

## Verdict

Tier high. Blocking: C69, C70, C71. Trial 4's C48, C51, C58, C66, C67 and C68 are fixed, red then green, and AC72 and AC76 to AC79 are proved (79/79). But round 5 opened three new ways for audio to reach the Endpoint against a Local pick, each in a narrow failure state. The rounds are used up, so everything open goes to the owner.

- C69: with the pick refused by the database and the read of `started` failing at the same moment, no pick file is written, and after a relaunch the audio goes to the default Endpoint (correctness, escalated: AC76 pins the database as the source).
- C70: Transcribe again clears a saved Local pick when another meeting's leftover pick file can't be removed, and Try again then uploads (correctness, regression from round 4).
- C71: a Try again racing a Transcribe again writes the cleared pick back into the column, because the pick is now read before the database lock (correctness, regression from round 4).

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

## Charges

C69 (T5E1, evidence) is under *Evidence, phase zero*. Phase one: standards, compatibility and security filed no charges; their notes are below.

### C70 (T5K1): Transcribe again now clears a saved pick when a leftover pick file from another meeting with the same id can't be removed, so the next Try again sends the audio to the default Endpoint
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:350-351 (`again`: `stt::keep(&db, id, None)?` then `self.drop_unsaved(id)?`), :314-321 (`drop_unsaved` fails on any remove error), src-tauri/src/meeting.rs:1015-1024 (`file_pick` returns `Ok(None)` for another meeting's file)
- evidence: the comment at :347-349 ("the meeting keeps the pick it had") holds only when file and memory belong to this meeting. In the AC72 state the leftover `stt_pick.json` belongs to a deleted meeting, can't be removed, and names another `started`, so `file_pick` ignores it. Meeting b saved Local in the column (database accepted). `again(b, …)`: `keep(None)` clears b's column, then `drop_unsaved` fails on the foreign file, `again` returns `Err("Couldn't clear this meeting's pick: …")`. Memory empty, file not b's: b has no pick. `retry` → `unsaved` `Ok(None)` → `stt::picked` `None` → the setting; with the default on the Endpoint the audio goes to the cloud against a Local pick (*Must never happen* 2, AC67/AC68). On 1148050 `drop_unsaved` ran first, so `again` failed with the column intact. Needs an unremovable leftover (AC72/C68 precondition). Predates: in this state Transcribe again can never succeed for b.
- experiment: setup of `a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id` (`refused_endpoint_pick`, `immutable(&file, true)`, Delete a, new b with the same id); default Endpoint "Cloud", Local fails, b picks Local with the database accepting, b ends `failed` with `picked(b) == Some(Local)`. `s.again(b, &Local)` → Err; assert `picked(&s, b) == Some(Local)` (expect `None` now). Local back on, `retry(b)`, wait `FollowUp`: expect `uploads >= 1, endpoint_of == Some("Cloud")` now; on 1148050 `again` Err, column Local, `uploads == 0`.
- precedent: P5

### C71 (T5K2): The pick is now read before the database lock, so a Try again racing a Transcribe again can write the cleared pick back into the column and transcribe with it
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:486-489 (`own = this.unsaved(id)` before `this.db.lock()`), :342-345 (`save_pick` → `stt::keep(db, id, Some(p))`), :343-352 (`again`)
- evidence: meeting `failed`, pick P unsaved (memory or file), database accepting again. `retry` passes `failed()`, its thread reads P without the db lock. `again` takes the lock, runs `keep(None)` and `drop_unsaved`, releases. The retry thread then locks and `save_pick(P)`: `keep(Some(P))` succeeds, P is back in the column and survives a relaunch, and P is transcribed. If P is an Endpoint and the user chose Local in Transcribe again, the audio goes to that Endpoint, and later Try again or launches keep using P. On 1148050 `unsaved` ran under the lock `again` holds. The duplicate write-up itself predates the diff (old code ran it with the setting); new is the persisted write-back and use of P. Narrow window; db mutex contention (Keychain read in `stt::resolve`) widens it.
- experiment: throwaway build with `std::thread::sleep(200ms)` between the `own` read and `this.db.lock()` in `write_up`. Setup as `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` but an unsaved Endpoint pick; drop the trigger, meeting failed. `retry(id)` then at once `again(id, &Local)`; wait both. Assert `picked(&s, id)`: expect `Some(Endpoint)` now, `None` on 1148050. Count uploads.

(correctness, no charge: C66/C67 reorder holds in every other failure state; L4 a `uchg` play file makes the rename fail with EPERM, never old bytes; L6 no deadlock today.)

### C72 (T5A1): `file_pick` takes the database lock itself while its partner `keep_pick_file` takes a held `&Connection`, which forced the pick read out from under the lock in `write_up` (the L1 race) and made the dispatch there a two-level match over `Option<Result<Option<Pick>>>`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1019-1026 (`file_pick` calls `started(&self.db.lock().unwrap(), id)`), meeting.rs:1029 (`keep_pick_file(&self, db: &Connection, …)`), src-tauri/src/meeting_session.rs:486-503
- evidence: the comment at meeting_session.rs:486 says the read moved outside the lock. In round 4, `unsaved(&self, db, id)` read the pick under the same lock `again` holds through `keep(None)` and `drop_unsaved`. Now a Try again can read the pick, a Transcribe again on the same failed meeting can clear column and file (`settled` accepts "failed", meeting_session.rs:343-351), then the Try again's `save_pick` → `stt::keep(Some(old))` writes the cleared pick back (L1). Also L6: `file_pick` deadlocks any future caller holding `self.db`. Fix: `file_pick(&self, db: &Connection, id)`, `unsaved` back under the lock; `drop_unsaved`'s file removal moves into `Meetings`, `pick_file` no longer `pub`.
- experiment: session test, refused Local pick in memory, meeting failed; pause between `unsaved(id)` and `this.db.lock()` in `write_up` (or loop `retry` against `again`); call `again(id, &Local)` in the gap; check `picked(&s, id)` after both. Expect `Some(old pick)` now, `None` with the read under the lock.
- precedent: P6

(architecture, no charge: C60 fixed, one failure tail; C61 fixed as ruled; C63 fixed, shortcut comment at meeting_session.rs:1996; C65 fixed, meetings.ts:24 required.)

### C73 (T5U1): Transcribe again from the Meetings list opens the dialog with nothing to return focus to, so Cancel or Esc drops keyboard focus on `<body>`
- prosecutor: ui
- class: quality
- where: src/lib/Meeting.svelte:270 (`$effect(() => untrack(() => void (redoFirst && openRedo())))`), with the list button at src/lib/Meetings.svelte:236 and the swap at src/routes/main/+page.svelte:263
- evidence: from code. The row's Transcribe again calls `openMeeting(id, true, true)`, which swaps the list out for `<Meeting>`, so the focused button leaves the DOM. `openRedo` runs from the mount effect and `showModal()` opens the dialog (Meeting.svelte:259); the `autofocus` primary button gets focus (exhibit t5-meeting-stt-redo-from-list-*.png). On close the browser returns focus to the element focused before `showModal`, which is gone, and nothing moves focus on mount. A keyboard or VoiceOver user who cancels lands at the top of the document, not on the page's Transcribe again (Meeting.svelte:596). Opened from the page's own button, focus returns to that button.
- experiment: Playwright with `openUnreadable` (tests/meetings.spec.ts): Tab to the row's "Transcribe again", Enter, Escape, read `document.activeElement`. Expected now `BODY`; should be the page's "Transcribe again". Same with Cancel.

### C74 (T5X1): Once a leftover track blocks a start, every later start fails the same way, and the user is never told where the file is or what to do
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting.rs:905-924, src-tauri/src/meeting_session.rs:124-129, src/routes/main/+page.svelte:266
- evidence: `start` inserts the row, finds a `mic.*`/`them.*` it can't remove, and fails; the row is rolled back (test `a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why` asserts `count(*) == 0`). `meeting.id` is `INTEGER PRIMARY KEY` with no AUTOINCREMENT (storage.rs:27), so the next start gets the same id, folder and failure, every time. The user can't record until they find `meetings/<id>/mic.wav` and delete it by hand. The cause shows only in a macOS notification (meeting_session.rs:128); `notify::send` sends nothing when notifications are off or the build isn't a .app bundle. The main window's Start notes is `invoke("meeting_toggle")` with no error path. The message names no file, folder or next step.
- experiment: lock `meetings/<next id>/mic.wav` with `chflags uchg`, start three times; expect all three to fail with the same id. With notifications off, check the main window shows nothing after Start notes.
- precedent: P4, P7
- spec-change: yes (a way forward, e.g. naming the folder with Show in Finder, or an error near Start notes, changes what the user sees)

### C75 (T5X2): When a call's Start notes hits the leftover track, the pill drops the cause and suggests retries that fail the same way
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting_session.rs:148-153
- evidence: `start_from` calls `start()`, which sends the cause only to a notification, then shows the pill warning "Couldn’t start meeting notes" with the hint "Try the Recording shortcut, or Start in the menu." The hint predates this diff, but this diff adds a start failure both suggestions reproduce exactly (same id, same folder). The pill is the surface the code's own comment says the user reliably sees.
- experiment: fake World: a leftover locked `mic.wav` for the next id, `start_from("Zoom")`; assert the `PillWarning` hint, and that a follow-up `toggle()` fails the same way.

### C76 (T5X3): The unread-pick message now ends in a raw parser error, "Reason: EOF while parsing an object at line 1 column 1", on the list row, the page and the pill
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting.rs:1024
- evidence: exhibits t5-main-stt-unreadable-row-light.png and t5-meeting-stt-redo-from-list-light.png. The serde text means nothing to a user and doubles the row's height in red. "Reason:" appears nowhere else; every other failure is "Couldn't …: <cause>" (e.g. meeting.rs:519). C59 asked that the cause not go only to `eprintln`; a plain cause ("the file is damaged", or the I/O error) would do it without the parser's line and column.
- experiment: none (the exhibits show it)

### C77 (T5X4): After the dialog opened from the row's Transcribe again is closed with Cancel or Escape, keyboard focus is lost
- prosecutor: ux
- class: quality
- where: src/lib/Meetings.svelte:236, src/lib/Meeting.svelte:270, :446
- evidence: the row button calls `onredo`, which swaps to the meeting page, so the button is unmounted before `openRedo` calls `showModal()`. On close, focus returns to an element that is gone, so it falls to `<body>`, not the page's Transcribe again (Meeting.svelte:596). Not C55 (initial focus inside the dialog).
- experiment: Playwright with `openUnreadable`: focus the row's Transcribe again, Enter, Escape; expect the page's Transcribe again focused, predict `BODY`.

(ux, no charge: L7 flow works per AC77; the pill's notes-failed state offering Try again for an unread pick predates the diff.)

No charges. (standards: R1-R10 checked against every added or changed line; R10 does not apply to the pick file, an internal store.)

(compatibility: no charges. L2: no shipped build or main writes stt_pick.json (git log main -S, git grep v0.0.2-beta.27); PickFile only adds a field; rows stored with round 4's full sentence still start with the prefix; no column, key or field added or renamed.)

(security: no charges. C48, C51, C58, C66/C67, C68 fixed from a security view; C69 is the one new route to the Endpoint, already filed. L1: says the window predates the diff (pick resolved before again either way); L4: a locked play.* makes the rename fail, old audio not served; Reason text rendered escaped, no {@html}, nothing private.)

## Evidence, phase two

Courtroom at da80925 (code e90cda0); old code by `git checkout 1148050 -- src-tauri/src`. All throwaway tests and sleeps reverted, tree clean, every Rust run under 2 s. No new charges.

- **C70: proven, regression from 1148050.** Throwaway session test: default "Cloud"; meeting a's refused Endpoint pick left a file, made `chflags uchg`, a deleted; b reuses the id, `choose(b, Local)` with the database accepting, b `failed` with Local in the column; `again(b, Local)`, then `retry(b)`.
  - Now: `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)") picked_after_again=None`, then `uploads=2 (was 1) endpoint_of=Some("Cloud") picked=None`.
  - 1148050: `picked_after_again=Some(Local)`, then `uploads=1 (was 1) endpoint_of=None picked=Some(Local)`.
- **C71 (and C72, same run): proven, regression from 1148050.** `sleep(200ms)` before `this.db.lock()` in `write_up`; `refused_endpoint_pick()`, state `failed`, `retry(id)` then at once `again(id, Local)`.
  - Now: `again=Ok(())`, `picked=Some(Endpoint { provider: 1, model: "whisper" }) uploads=1 (was 1) file=false`.
  - 1148050: `picked=None uploads=1 (was 1) file=false`.
  - The cleared pick is written back to the column and survives a relaunch. Uploads didn't move because retry keeps chunks already done; the persisted write-back is the proof.
- **C73 and C77: proven.** Playwright with `openUnreadable`: Escape → `after close=BODY`; Cancel (Enter) → `BODY`; control, opened from the page's own button → `BUTTON "Transcribe again"`. A mouse click on Cancel leaves focus on the closed `DIALOG`.
- **C74: proven.** `meetings/1/mic.wav` locked, `toggle()` three times: each `running=None rows=0 next_id=1`, `Notify("Couldn’t start meeting notes", "Couldn't start the recording: an older meeting's file is in the way")`. Notifications-off half by reading: `notify::send` (notify.rs:31) has no other path; `meeting_toggle` (lib.rs:1037) returns `()`.
- **C75: proven.** `start_from`: pill hint "Try the Recording shortcut, or Start in the menu.", then a follow-up `toggle()` fails the same way.
- **C76:** no experiment (exhibits).

## Rebuttal

The builder isn't a live witness, so a fresh defence witness rebutted, with evidence only.

### C69
Partial (P4). AC76 (spec.md:159) pins "read from the database when it is written", word for word from Q29 (a); `keep_pick_file` (meeting.rs:1029-1033) does that, and the charge carries `spec-change: yes` for it. The loss needs the write refused and the read failed together; when only the file write fails, `save_pick` (meeting_session.rs:293-296) keeps the pick in memory (`mem=true`). Conceded: across a relaunch, the Local pick is lost and audio goes to the default Endpoint in that double-failure state.

### C70
Partial; regression conceded. The order (meeting_session.rs:350-351) is the fix trial 4's C66 ruling prescribed ("write the column before removing the file while still failing on a failed remove (AC73)", trial-4.md:423), and AC73 (spec.md:156) pins the failure. The precondition, a folder that outlives Delete, has its root fix deferred to #495 (Q32 (b)). Conceded: `picked_after_again=None` then `endpoint_of=Some("Cloud")`, where 1148050 kept Local; the foreign file `file_pick` ignores (meeting.rs:1025) wasn't foreseen, and it breaks *Must never happen* 2.

### C71
No rebuttal. Read before the lock (meeting_session.rs:486-489); phase two proves the write-back.

### C72
Partial, on L6 only: `file_pick`'s one caller, `unsaved` (meeting_session.rs:280), holds no `self.db` guard, so nothing deadlocks today. The asymmetry and the race it forced (C71) are conceded.

### C73
No rebuttal. AC77 (Q30 (a)) explains the unmount, but no AC or answer says where focus goes; phase two proves `BODY`.

### C74
Partial (P4, predates). AC72 and Q31 (a) pin the failed start and its exact text (meeting.rs:921-923). On `main`, a locked leftover `mic.wav` already fails every start (`git show main:src-tauri/src/meeting.rs` :877, :268 "Couldn't create the recording"; trial-4.md:289), and the notification-only path is on `main` (meeting_session.rs:97). Root cause deferred to #495 (Q32 (b)). Conceded: no path, no next step, and no AC requires one.

### C75
Predates. The pill text and hint are unchanged on `main` (meeting_session.rs:121-122), and a locked leftover already fails every start there; the failure text is pinned by AC72 and Q31 (a).

### C76
Partial. The cause is shown because trial 4 found C59 guilty (trial-4.md:402); the AC71 sentence is kept as the prefix and matched with `starts_with` (meeting.rs:1601). Conceded: the suffix is serde's raw text (`e.to_string()`, meeting.rs:1022).

### C77
No rebuttal. Same defect as C73.

## Rulings

A judge agent (opus) ruled from the charge blocks, both evidence phases and the rebuttal. Pasted verbatim.

### C69: escalated
- why: The evidence is a throwaway test against round 4 (`1148050`). Now `file=false mem=true`, and after a relaunch `uploads=1 endpoint_of=Some("Cloud") picked=None`; round 4 gave `file=true` and `uploads=0 picked=Some(Local)`. The cause is `keep_pick_file` (meeting.rs:1029-1033), which reads `started(db, id)?` before `std::fs::write`, so a failed read means no file is written. This breaks *Must never happen* 2 and AC68, and it is a P5 regression. The rebuttal concedes the loss. It needs a double failure (the database refuses the write and the read fails at the same moment), and within one session the pick in memory still covers it. AC76 (spec.md:159) pins "read from the database when it is written", word for word from Q29 (a). Q29 did not foresee this case, so this goes to the owner, not back to the author.
- next: the owner picks one. (a) Accept the double-failure case. (b) When `started` can't be read, still write the file with a start time from another source the meeting owns. This changes AC76. (c) When the file can't be written, fail the write-up instead of letting a later launch fall back to the setting.
- spec-change: yes

### C70: guilty
- why: Phase two proves a regression from 1148050. Now `again` returns `Err("Couldn't clear this meeting's pick: Operation not permitted")` with `picked_after_again=None`, and the next retry gives `endpoint_of=Some("Cloud")`. On 1148050 Local was kept and nothing was uploaded. The cause is the order at meeting_session.rs:350-351: `keep(None)` runs before `drop_unsaved`, and `drop_unsaved` (:314-321) fails on a foreign leftover file that `file_pick` (meeting.rs:1025) would ignore anyway. The rebuttal concedes it. The class is correctness, not security, so the ruling stands.
- next: keep trial 4's C66 order (column first). Under the same lock, when `drop_unsaved` fails, write the meeting's previous column pick back before returning the error, so a failed Transcribe again leaves both the column and the file as they were. Alternatively, `drop_unsaved` treats a file that isn't this meeting's (its `started` doesn't match) as not in the way. Add the charge's experiment as a test: `again` gives Err, then `picked == Some(Local)` and `uploads == 0`.

### C71: guilty
- why: Phase two used a 200 ms sleep before `this.db.lock()` in `write_up` and ran `retry` then `again(Local)`. The result is `picked=Some(Endpoint{provider:1,…})`; on 1148050 it is `picked=None`. The cleared pick is written back to the column through `save_pick` → `keep(Some(P))` (meeting_session.rs:285-286), because `own = this.unsaved(id)` is read before the lock (:486-489). There is no rebuttal.
- next: read the pick under the database lock again, so `again`'s `keep(None)` and `drop_unsaved` can't run between the read and `save_pick`. This is the same change as C72 (`file_pick` takes `&Connection`). Add a test that forces the interleaving.

### C72: guilty
- why: The asymmetry is real. `file_pick` takes `self.db.lock()` itself (meeting.rs:1019-1026), while `keep_pick_file` takes a held `&Connection` (:1029). The comment at meeting_session.rs:486 shows this forced the read out from under the lock, which caused the race C71 proves. The deadlock part (L6) is not shown today: `unsaved` (:280) holds no guard, as the rebuttal says. That part carries no weight.
- next: change it to `file_pick(&self, db: &Connection, id)` and call `unsaved(db, id)` inside the locked branch of `write_up`. That collapses the `Option<Result<Option<Pick>>>` match. Moving the file removal into `Meetings` is optional, not required.

### C73: guilty
- why: Phase two, Playwright with `openUnreadable`: from the row's Transcribe again, both Escape and Cancel leave `document.activeElement` as `BODY`. The control, opened from the page's own button, leaves focus on `BUTTON "Transcribe again"`. The row button is unmounted before `showModal` (Meeting.svelte:259, :270). There is no rebuttal. This is an accessibility fix inside AC77's flow, with no change to an AC.
- next: when the redo dialog was opened through `redoFirst`, move focus to the page's Transcribe again button (Meeting.svelte:596) when it closes, whether by Escape, Cancel or a mouse click (a mouse click leaves focus on the closed `DIALOG`). Add the Playwright check.

### C74: acquitted
- why: P4, and the failure predates this diff. On `main`, a locked leftover `mic.wav` already fails every start (`git show main:src-tauri/src/meeting.rs` :877), and the notification-only path is on `main` (meeting_session.rs:94-97 on main). The owner chose this failure and its exact text in Q31 (a). The reused-id root cause was deferred to #495 by the owner in Q32 (b). The diff only makes the message clearer.
- next: none. Add "the start error should name the folder or give a next step, and show without notifications" to #495.

### C75: acquitted
- why: This predates the diff. The pill text and hint at `start_from` are unchanged from `main` (main meeting_session.rs:115-118), and the same leftover already fails every start there. The failure text is pinned by Q31 (a) (P4).
- next: none. Fold it into the #495 note from C74.

### C76: guilty
- why: meeting.rs:1022-1024 appends `Reason: {e}`, where `e` is serde's or io's `to_string()`. The exhibits show "EOF while parsing an object at line 1 column 1" on the row, the page and the pill. The rebuttal concedes the suffix is serde's raw text. C59 asked that the cause be shown, not that parser output be shown. The AC71 prefix and the `starts_with` match stay as they are, so no AC changes.
- next: map the cause to plain words. A parse error becomes "the file is damaged", and an I/O error keeps the OS text in the house form ("…: <cause>"). Keep the `UNREAD_PICK` prefix and update the test that checks the shown text.

### C77: guilty
- why: This is the same defect as C73, with the same phase-two proof (`BODY` after both Escape and Cancel). There is no rebuttal.
- next: fixed by C73's fix.

### After the rulings
- Architecture debt: none new. C74 and C75 add to #495: make a leftover-track start failure name the folder or next step, and show it without notifications.
- Precedents applied by guilty charges: P5 (C70; C69 is guilty on evidence but escalated) and P7 (C70). Bump P5 to 4 hits and P7 to 2, last 2026-12-07.
- Proposed extension of P6, for the owner: "or a read of state, moved out from under the lock that guards its writes, is later written back under that lock" (from C71 and C72). Proposed extension of P5's detect line (from C70): "a reorder that fixes one failure in a two-store clear (column, then file) must restore the first store when the second fails".
- Coordinator: the C74/C75 note was added to #495. P5 and P7 hits bumped on the job branch. Trial 4's P5 extension is still unanswered by the owner.

## Retro

### R20: A helper that reads or writes the database takes the caller's `&Connection`; it never locks `self.db` itself when a sibling helper takes `&Connection`
- severity: should
- paths: src-tauri/src/**/*.rs
- why: a helper that locks for itself pushes callers to read outside the lock, which made C71's race
- from: C72
- decision: dropped

### R21: A dialog opened on mount, or from a control that unmounts, returns focus to a named control on the page when it closes
- severity: should
- paths: src/**/*.svelte
- why: the browser returns focus to a removed element, so keyboard and VoiceOver users land on `<body>`
- from: C73, C77
- decision: dropped

### R22: A failure shown to the user names its cause in plain words in the house form ("Couldn't <do X>: <cause>"); raw parser or serde text goes to the log only
- severity: should
- paths: src-tauri/src/**/*.rs
- why: "EOF while parsing an object at line 1 column 1" means nothing to a user
- from: C76
- decision: dropped
