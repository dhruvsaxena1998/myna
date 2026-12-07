---
tier: high
blocking: [C48, C51, C58, C66, C67, C68]
charges:
  C48: escalated
  C49: acquitted
  C50: guilty
  C51: guilty
  C52: guilty
  C53: escalated
  C54: escalated
  C55: acquitted
  C56: guilty
  C57: acquitted
  C58: escalated
  C59: guilty
  C60: guilty
  C61: guilty
  C62: acquitted
  C63: guilty
  C64: escalated
  C65: guilty
  C66: escalated
  C67: guilty
  C68: escalated
---

## Verdict

Tier high. Blocking: C48, C51, C58, C66, C67, C68. Trial 3's C37, C42, C43 and C44 are fixed, red then green. This trial follows the owner's extra fourth round, so everything open goes to the owner. C48, C53, C54, C58, C64, C66 and C68 are escalated.

- C66 / C67: Transcribe again now drops an unsaved Local pick before the database write that fails in the same state, so the next Try again sends the audio to the Endpoint. A regression from round 3 (security, escalated; correctness).
- C48: with the clock stepped back, a meeting's own Local pick file counts as older and is ignored, and the audio goes to the Endpoint (correctness, escalated: the rule is Q27 (a)).
- C51: a database error reading `started` is reported as an unreadable pick, and the reason is lost (correctness).
- C58: the unread-pick state is keyed on the exact stored sentence, so a copy edit strands rows already failed with the old text (compatibility, escalated).
- C68: a leftover play file that can't be removed plays as the new meeting's audio, and a leftover track that can't be truncated stops recording, against AC72 (correctness, escalated).

## Tier

**High** (third retrial, after the owner's fourth build round). Target: the round 4 diff, `4f09c5c..HEAD` without `docs/factory`, with trial 3's blocking charges C37, C42, C43, C44, the owner's rulings Q26 (a) and Q27 (a) (AC71 to AC75), and quality C35, C39, C41, C45. Rows of `risk.md` the new lines match:

- User data loss (high): `Meetings::start` now empties an existing meeting folder, entry by entry.
- Stored data (high): the write-up ignores `stt_pick.json` and `endpoint.json` older than the meeting (`meeting::older`, by mtime); `Row.unread_pick`; a meeting failed with `meeting::UNREAD_PICK`.
- Concurrency (high): `Meetings::delete` returns the ids it deleted and the session drops exactly those; a new `notes` map under its own lock.
- IPC (medium): new command `meeting_stt_unsaved`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 4`, unedited.

### Fresh witness

From the code alone (diff `4f09c5c..HEAD`), without build.md or the trials. Ran nothing.

1. **Architecture.**
   - AC72: `Meetings::start` (meeting.rs:880-900) empties `meetings/<id>/` after the INSERT and before `Rec::create`, every entry; a failure is only logged. `meeting::older(path, started)` (~498) compares mtime in ms with `meeting.started`, false when mtime can't be read. Applied in `MeetingSession::unsaved` (meeting_session.rs:277-290: an older pick file gives `Ok(None)`, so `stt::picked` then the default) and `Meetings::transcribe` (~1260: an older `endpoint.json` is `Kept::default()`).
   - AC73: `drop_unsaved` (325-333) returns `Result`, removes the file first, touches memory only if that worked; NotFound is success. `again()` (354-363) calls it before `stt::keep(None)`. `save_pick`'s Ok path (296-299) logs its error.
   - AC74: `Meetings::delete` returns the deleted ids (1121-1148); `MeetingSession::delete` (~378) retains the rest.
   - AC75: `MeetingSession.notes`; `save_pick` inserts (~313), `write_up` removes after `transcribe` and before done/failed (~526); command `meeting_stt_unsaved` (lib.rs:391-396); main/+page.svelte:145-148 calls it once listeners are registered, filling `unsaved[id]` only when `progress[id]` is missing or "transcribing".
   - AC71: an `Err` from `unsaved()` drops the db guard, calls `Meetings::fail(id, UNREAD_PICK)` (~993), emits failed and `recent()`, returns early (skips `idle`, `follow_up`, `audio()`/`compact`, `notes` cleanup). `Row.unread_pick` from an exact match on `failure == UNREAD_PICK` (~1556-1562). Meeting.svelte:594-595 shows Transcribe again; Meetings.svelte:235 hides Try again and offers nothing in its place.
   - Also: pill badge without fill (C39), paused clock (C35), `SLOW_END` signals over a channel (C45), wiki and P7.
2. **Why.** Q27 (a) was the owner's; (c) would avoid the filesystem clock but not cover `endpoint.json` without a format change. AC74's exact ids replace the `unfinished()` guess. AC75 needs pulled state; an event can't reach a window not yet listening.
3. **Assumptions.**
   1. Wall clock and mtime agree and move forward. If the clock steps back between start and the pick being written, the meeting's own pick file or `endpoint.json` counts as older and is silently ignored; for the pick, the default (possibly the Endpoint after a Local pick) is used: P5 again, though rare. For `endpoint.json`, done chunks are sent again.
   2. Emptying covers only what can be removed. Only the pick file and `endpoint.json` are age-checked. An old `them.wav` that can't be removed is transcribed into the new meeting (meeting.rs:1244), and sent to the Endpoint if that's the pick; an old `play.m4a`/`play.wav` is played (1039); an old `them.m4a` goes in the mix (1035); an old `mic.wav`/`mic.hq.wav` that can't be truncated makes `Rec::create` fail, so recording does not start, contradicting "recording still starts". The wiki and decision say "nothing of the old meeting is used for the new one".
   3. `unsaved()` turns any failure to read `started` (lock, I/O, row deleted mid write-up) into UNREAD_PICK (meeting_session.rs:283).
   4. If `Meetings::fail` errors, the emitted failure is the save error and the row stays "recorded".
   5. Tests rely on macOS `chflags uchg`.
4. **Races and failure.**
   1. Delete against Start on a reused id: `Meetings::delete` commits the row deletes under the lock, then runs `remove_dir_all` on each deleted folder outside it (meeting.rs:1144-1146). A `start()` that takes a freed id in that gap empties the folder and creates its `mic.wav`/`mic.hq.wav`; Delete's `remove_dir_all` then removes the new meeting's live recording files. The AC74 test reproduces this interleaving and then recreates `mic.wav` by hand (meeting_session.rs ~1974-1975), papering over the loss.
   2. AC74's `retain` runs after `Meetings::delete` returns; a reused-id meeting that got a refused pick in that gap loses its memory entry (the file is still honoured). Very narrow.
   3. `again()`: `drop_unsaved` succeeds, then `stt::keep(None)` fails. Memory and file are gone, the column keeps the old pick or nothing; a later Try again uses the column or the default, which could be the Endpoint after a Local pick held only in memory.
   4. The UNREAD_PICK early return skips `compact` (disk only).
   5. `notes` removal against the page reading it: ordering correct.
   6. `notes` is memory only; a resumed write-up refills it.
   7. Older builds: no schema change; UNREAD_PICK is ordinary `failure` text, shown with Try again there.
5. **Proof.** The seven new Rust tests by name, the two Playwright tests, the badge test (`rgba(0, 0, 0, 0)`), `check-contrast.mjs`, `pnpm gate`.
6. **Blast radius.** `start` for every meeting (acts only when the folder exists); `Meetings::delete`'s return type (one caller); `unsaved(&Connection)` on every resume and Try again; `older` on every kept-answers write-up; Transcribe again can fail with a new error; `Row`/`Page` gain `unread_pick` (MCP/CLI from #472 not checked); a failed unread-pick row in the list shows no button; the badge loses its fill.
7. **Not tested.** The real Delete/Start interleaving (the AC74 test rebuilds `mic.wav`); leftovers other than the pick file and `endpoint.json` that can't be removed, and "recording still starts" for a leftover track; a clock stepping back (tests fake age with `set_modified(now - 1h)`); `again()` with `keep(None)` failing; `Meetings::fail` failing; a `started` read failure reported as UNREAD_PICK; the `retain` race when the new meeting has its own unsaved pick; AC75 end to end; Transcribe again from the unread-pick state; non-macOS.

## Leads

| Oath | Author (build.md Round 4) | Fresh witness | Lead |
|---|---|---|---|
| 1 | as the witness | as the author | agree |
| 2 | Q27 (a), mtime, getter, no fill | the same | agree |
| 3 | clock step back could ignore the meeting's own pick and send a Local meeting to the Endpoint; "likelihood unknown" | the same, P5 shape | **T4L1:** a backward clock step sends a Local pick to the Endpoint |
| 3 | "nothing of the old meeting is used" | leftover `them.wav`, `them.m4a`, `play.*` that can't be removed are used; an unremovable `mic.wav` stops the recording | **T4L2:** emptying is best effort and only two files are age-checked |
| 4 | "`delete` now has no gap" | Delete's `remove_dir_all` runs outside the lock after the commit and can remove a new meeting's live recording; the AC74 test rebuilds `mic.wav` over it | **T4L3:** Delete can wipe a reused-id meeting's live recording, and the test hides it |
| 3 | not mentioned | a `started` read failure becomes UNREAD_PICK | **T4L4:** a database error is reported as an unreadable pick |
| 4 | a failed `again` leaves the meeting as it was | `drop_unsaved` succeeds then `keep(None)` fails: a Local pick held only in memory is lost and the default used | **T4L5:** `again` half-done loses a memory-only pick (P5) |
| 4, 6 | not mentioned | the UNREAD_PICK path skips `compact`; the list row offers no button | **T4L6:** the unread-pick state on the list is a dead end |
| 7 | real launch timing, clock step back, `chmod 000` folder | also the Delete/Start interleaving, other leftovers, `keep(None)` failing, `Meetings::fail` failing, Transcribe again from the unread-pick state | **T4L7:** untested paths listed |

## Evidence, phase zero

75/75 proved (verify.md, Round 4). AC71–AC75 each bite under their own mutations; AC62 now bites (T3E1 fixed); AC70 bites 3/3 with the signal instead of the sleep (C45 fixed); the badge's fill put back turns `calls.spec.ts` red.

Done-checks at `9717e60`: `cargo test` 542 passed, 0 failed; `pnpm check` clean; `test:unit` 66/66; `test:ui` 430/430; contrast passes; `commands.node-test.mjs` 16/16; clippy has no warning on a line this job added. Fakes match `meeting_stt_unsaved` and `Row.unread_pick`. The pre-existing clock test flaked 2 of 5 module runs.

Trial 3's blocking charges, old code (`4f09c5c`) against now:

| Charge | Old | Now |
|---|---|---|
| C42: locked `stt_pick.json`, Delete, id reused through real `start`/`stop`, default Local | `endpoint_of=Some("Cloud")`, `picked=Endpoint` | `endpoint_of=None`, `picked=None` |
| C43: `again(Local)` with the file locked, Local failing, then `retry`, `resume` | `again=Ok`, `retry=Ok`, ends on Cloud | `again=Err("Couldn't clear this meeting's pick: Operation not permitted (os error 1)")`, `retry` refused, the pick stands |
| C44: a real `start` inside a 400 ms sleep put into `Meetings::delete` after it removes folders | unsaved `[1]`, uploads 1→2, Cloud | unsaved `[]`, uploads 1→1, Local |
| C37: the AC75 UI test against the old `main/+page.svelte` | red | green |

The builder's C44 trigger inserts inside Delete's transaction, which a real start can't do, but leaves `retain` the same state as a real start just after the commit; the real interleave above also goes red on the old code.

Own experiments:
- (a) Clock stepping back: default Endpoint, Local clicked, pick refused, relaunch with `stt_pick.json` 120 s before `started`: now `uploads 0->1 endpoint_of=Some("Cloud")`; not set back `0->0`, Local; old code `0->0` either way.
- (b) `start` empties only the folder of the rowid it just inserted; no live row holds that id. Delete can remove a live meeting's files: with a sleep in Delete before it removes folders and a real start inside it, the new meeting's `mic.wav` is gone after Delete (`after_delete=false after_stop=false row_state=recorded`). Identical on `4f09c5c`; the code is unchanged since `58d5030`.
- (c) A meeting's own `endpoint.json` is still reused: forcing it to count as older turns 5 `meeting::tests` red. Nothing writes `meeting.started` after `start`.

Exhibits: `meeting-stt-unreadable-v2-*`, `main-stt-unreadable-row-v2-*`, `meeting-stt-unsaved-on-open-*`, `pill-stt-onmac-badge-v2-*` (no fill, 6.62:1 over white, 16.80:1 over black; the badge text sits about 4 px above the button labels). Wiki: matches the code, no charge.

### C48 (T4E1): A meeting's own Local pick file is ignored when the clock has stepped back, and the audio goes to the default Endpoint
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs `unsaved` → `meeting::older`
- evidence: experiment (a): `uploads 0->1 endpoint_of=Some("Cloud")`; old code `0->0`. Needs the clock to step back by at least the time from the meeting's start to the click. Breaks *Must never happen* 2 and AC68 in that case. Possible fix: compare against something the meeting owns (`started` written inside the file, Q27 (c)), or fail instead of using the default.
- experiment: none (shown)
- precedent: P5

### C49 (T4E2): A meeting started between Delete's commit and its folder removal takes the deleted id, and Delete then removes its live recording
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs `Meetings::delete`, `remove_dir_all` after the commit
- evidence: experiment (b); the same on `4f09c5c`, code unchanged since `58d5030`. The AC74 test rewrites `mic.wav` by hand after Delete to get past it. Older than this job; suggest a separate issue.
- experiment: none (shown)
- precedent: P7

### C50 (T4E3): No test pins "listeners first, then the getter" for the launch note
- prosecutor: evidence
- class: quality
- where: tests/meetings.spec.ts AC75 test; src/routes/main/+page.svelte
- evidence: calling `meeting_stt_unsaved` before the listeners are registered stays green.
- experiment: none

### C51 (T4E4): A database error reading `started` is reported as an unreadable pick
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs `unsaved`, the `SELECT started` query
- evidence: reading: `map_err(|e| unread(…))?` sends the error into `write_up`'s `Err` branch, which calls `fail(UNREAD_PICK)`; `unread_pick` then hides Try again, which would work once the database recovers.
- experiment: a test that makes the `SELECT started` fail (e.g. a dropped column or a trigger) and checks the failure text.

## Charges

C48 to C51 are Evidence's, in *Evidence, phase zero* above. Standards filed no charges. Phase-one ids are kept in brackets.

### C52 (T4U1): With its fill gone, the "Stays on this Mac" badge text floats about 4 px above the Local and Endpoint labels beside it
- prosecutor: ui
- class: quality
- where: src/routes/pill/+page.svelte:276 (`.host :global(.pill)`, 20px inline-flex inside `.host` at :247/:275), against `.act` at :262 (24px)
- evidence: exhibits/pill-stt-onmac-badge-v2-{light,dark}.png: badge text centre at about y=672, "Local"/"Whisper" at about y=676. The v1 exhibits had the offset, but the filled capsule hid it. Fix: centre the badge on the row (`align-items: center` or `align-self: center`).
- experiment: compare `getBoundingClientRect()` vertical centres of `.host .pill` and `.act` "Local", light and dark.

### C53 (T4U2): The unread-pick row on the Meetings list says "Use Transcribe again" but offers no such button, and this diff removed its Try again, so the row is a dead end
- prosecutor: ui
- class: quality
- where: src/lib/Meetings.svelte:235 (`m.state === "failed" && !m.unread_pick` hides Try again, nothing in its place); failure text at :217
- evidence: exhibits/main-stt-unreadable-row-v2-{light,dark}.png: only the red sentence, no button; Transcribe again exists only on the page (Meeting.svelte:594, :617). Every other failed row has an action. AC71 pins only the page, so P4 doesn't cover the list. Fix: a Transcribe again button on the row that opens the meeting with the dialog, or a button that opens the meeting.
- experiment: list the row's buttons; check whether clicking the row opens the page.

### C54 (T4X1): The Meetings list row tells the user to "Use Transcribe again" but offers no Transcribe again, and no button at all
- prosecutor: ux
- class: quality
- where: src/lib/Meetings.svelte:235 (with :217)
- evidence: exhibit `main-stt-unreadable-row-v2-light.png`; the instruction names a control not on this screen. AC71 and Q26 pin only the page; the list behaviour is the builder's choice, recorded only in the wiki, so P4 doesn't cover it. Expected: the row offers Transcribe again (opening the page with the dialog), or an "Open" action.
- experiment: none
- spec-change: yes

### C55 (T4X2): The way out of the unread-pick state opens a dialog with the Settings default selected and Transcribe focused, so one Enter can send audio to the Endpoint the user turned down
- prosecutor: ux
- class: quality
- where: src/lib/Meeting.svelte:594 (new button) → `openRedo` :271-273, :457 (`autofocus` on Transcribe)
- evidence: In this state the meeting's pick is lost; often it was a refused Local click (Q24). `openRedo` selects the Settings default (`meeting_stt_get`), focus lands on Transcribe; with the default on the Endpoint, the first Enter uploads. Only the HostPill "Sends audio off this Mac" warns. The dialog is older, but this diff makes it the only action in a state built to keep a Local pick off the Endpoint. Expected: focus on the Model select with no submit focused, or "Local model" selected when the lost pick can't be known.
- experiment: default on an off-device Endpoint, page in the unread-pick state, click Transcribe again, screenshot; record the selected option and `document.activeElement`.

### C56 (T4X3): Without its fill, "Stays on this Mac" floats about 4 px above the button labels beside it
- prosecutor: ux
- class: quality
- where: src/routes/pill/+page.svelte:276
- evidence: exhibit `pill-stt-onmac-badge-v2-dark.png`: badge at about y=672, "Local", "Whisper", "· 10 s" at about 676. The round 4 manual checklist step 3 asks that it sits level. Expected: share the buttons' text baseline.
- experiment: none

### C57 (T4X4): "Couldn't clear this meeting's pick: <os error>" gives no next step, and on the unread-pick page it shows behind the only button on offer
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting_session.rs:305; shown in the dialog at src/lib/Meeting.svelte:453
- evidence: the reason is raw OS text ("Operation not permitted (os error 1)"). A pick file that can't be read and can't be removed leaves the page with Transcribe again as its only action, and it fails with this message: no way forward. AC73 pins failing with the reason; adding a next step keeps that (no P4).
- experiment: none

### C58 (T4M1): The unread-pick state is keyed on the exact English failure sentence, so rewording `UNREAD_PICK` strands rows already failed with the old text
- prosecutor: compatibility
- class: compatibility
- where: src-tauri/src/meeting.rs:496 (`UNREAD_PICK`), meeting.rs `list` (`r.failure.as_deref() == Some(UNREAD_PICK)`)
- evidence: a user-facing sentence stored in `meeting.failure` is used as a marker, matched by whole-string equality. A later copy edit turns `unread_pick` false for every row failed with the earlier wording, which then shows Try again, the dead end Q26 removed. The constant uses a straight apostrophe while `save_pick`'s note uses a curly one, so a typography pass would trigger it. The existing `INCOMPLETE` is a short stable prefix matched with `starts_with`. Fix: a stable prefix, or pin the stored string with a comment and a literal test (R10 on main).
- experiment: none (a test failing a row with today's text, changing the constant and listing it would show `unread_pick=false`)

### C59 (T4A1): `unread_pick` treats the exact page sentence stored in `failure` as a state key, so a later change to the copy quietly brings back Try again on stored meetings
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:496, :1561
- evidence: same mechanism as C58. The row also loses the real cause, which goes only to `eprintln`. Fix: a stable marker prefix (as `INCOMPLETE`), `starts_with`. Deeper (debt): a nullable `failure_kind` column.
- experiment: write a failed row with `failure = UNREAD_PICK`, change one word of the const, call `meeting::list`; expect `unread_pick == false`.

### C60 (T4A2): The unread-pick path is a second way to fail a write-up: it bypasses `Meetings::transcribe`'s failure recording, copies its SQL into `Meetings::fail`, and skips `compact`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:507-512 (early return), src-tauri/src/meeting.rs:993-995 (`fail`) against meeting.rs:1161
- evidence: `write_up` now has two exits that each emit "failed"; the failed-row SQL exists twice; the early return skips `idle`, `audio()` and `compact`, so the 48 kHz copy is never compacted. Fix: `transcribe` calls `self.fail`, and the pick error reaches the one tail.
- experiment: none

### C61 (T4A3): Deciding which files in a meeting folder belong to the meeting is split between two modules; the session/meeting seam is worse than at C40
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:279-290 (`unsaved(&self, db, id)` with its own `SELECT started`), src-tauri/src/meeting.rs:1260 (another `SELECT started` with `older`, beside `drifted`'s at :1222)
- evidence: `meeting::older` is public; each caller pairs it with its own query. The session now queries `meeting` and applies the folder-age rule, which is why a database error reading `started` becomes UNREAD_PICK (C51). Fix: `Meetings` owns the side files (e.g. `Meetings::kept_pick(id)`), `older` private, `started` read once.
- experiment: none
- precedent: P7

### C62 (T4A4): Delete's comment still says a leftover folder is harmless, which Q27 and P7 contradict
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1143
- evidence: "The rows are gone, so a folder left behind is only wasted space, never a broken meeting." This diff changes `delete` and adds three mechanisms because a leftover folder does break the next meeting with that id.
- experiment: none
- precedent: P7

### C63 (T4A5): The AC74 test writes `mic.wav` back by hand after Delete, which hides that Delete removed the recording of the meeting that reused the id
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:1943-1944
- evidence: the test checks the forgotten pick and silently repairs a data-loss behaviour (C49, T4L3) in the same scenario; if Delete's ordering changes, nothing turns red. Fix: assert what Delete leaves of the new folder, or a `shortcut:` comment naming C49 and its issue.
- experiment: none
- precedent: P7

### C64 (T4A6): One invariant ("a new id's folder holds nothing of an older meeting") is kept by three best-effort mechanisms instead of one fix at the root
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/meeting.rs:1143-1146, :892-899, :498-503
- evidence: Delete is best effort after a gap; `start` empties and only logs; `older` depends on the wall clock (C48). Root fix: Delete removes each folder before its row, under the meetings job lock, so no id is reused while its folder exists.
- experiment: none
- precedent: P7

### C65 (T4A7): The frontend type marks `unread_pick` optional though the command always sends it
- prosecutor: architecture
- class: quality
- where: src/lib/meetings.ts:24
- evidence: `incomplete: boolean` is required, `unread_pick?: boolean` optional; fixtures and fakes can drop it unnoticed. Fix: `unread_pick: boolean` and add it to the shared fixture.
- experiment: none

### C66 (T4S1): Transcribe again deletes the only copy of an unsaved Local pick before the database write that is likely to fail, so the next Try again sends the audio to the default Endpoint
- prosecutor: security
- class: security
- where: src-tauri/src/meeting_session.rs:359-360 (`again`)
- evidence: This round moved `drop_unsaved(id)?` ahead of `stt::keep(&db, id, None)?`. If `keep(None)` fails, the unsaved pick is gone from memory and file and the column was never written (the database refused it, which is why it was unsaved). The meeting is still `failed`; `retry` → `unsaved()` `Ok(None)` → `stt::picked` `None` → the setting. Default on Endpoint → the audio goes to the cloud after two Local picks. Breaks *Must never happen* 2, AC67, AC68. The `refuse` trigger (`BEFORE UPDATE OF stt_pick`) also refuses `SET stt_pick = NULL`, as a full or locked database would. On `4f09c5c` the order was `keep(None)?` first, so `again` failed with the pick intact. The new AC73 test drops the trigger before `again`, so `keep(None)` always succeeds there. Fix: restore the pick when `keep(None)` fails, or write the column first and remove the file after, still failing `again` on a failed remove (C43) without leaving a cleared column below a stale file.
- experiment: `offering(true, LONG, heard)`, `stopped`, `refuse(&s,"stt_pick")`, Local fails, `choose(id,false)`, `done`. Keep the trigger; `s.again(id, &Local)` → Err; assert the pick file gone and `unsaved` empty. `DROP TRIGGER no_stt_pick`; `retry`; `done`. Expect uploads 0→≥1 and `endpoint_of == Some("Cloud")` now; on `4f09c5c` the file stays, 0→0, Local.
- precedent: P5

### C67 (T4K1): Transcribe again now drops the unsaved pick before `keep(None)`; when the database refuses that write too, the Local pick is lost and Try again sends the audio to the default Endpoint
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:359-360, :326-333
- evidence: same mechanism as C66, filed independently: a pick is in `unsaved` only because the database refused an UPDATE of `stt_pick`; `keep(None)` is the same UPDATE, so in exactly that state it fails too. Round 3's order returned with the memory pick intact. The reorder that fixes C43 opens this (T4L5, *Must never happen* 2).
- experiment: as C66.
- precedent: P5

### C68 (T4K2): AC72's leftover handling covers only `stt_pick.json` and `endpoint.json`: a leftover `play.m4a`/`play.wav` that can't be removed plays as the new meeting's audio, and a leftover track that can't be truncated stops recording from starting
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting.rs:892-899 (`start` empties; its comment says what stays the write-up ignores), :1039 (`audio`: `if out.exists() { return Ok(out) }`, no `older` check), :902 (`Rec::create(&folder, "mic")?`)
- evidence: `audio(id)` runs at the end of every write-up and on Play and returns an existing `play.*` as is; with Delete and `start` both unable to remove it, the new meeting plays the deleted meeting's recording. AC72 says "Nothing of the old meeting … is used for the new one". `Rec::create` truncates the tracks with `File::create`; a locked one makes `start` return Err, but AC72 says "if it can't, recording still starts". Low severity: needs an unremovable file.
- experiment: (macOS) meeting 1 done with `play.m4a` "old", an hour back, `chflags uchg`; Delete; `start` id 1; stop; write up; `audio(1)` returns the old bytes? Then lock a leftover `mic.wav` and check `start` returns Err. Fix for the first: `audio` treats an `older` `out` as absent.
- spec-change: yes, if the owner keeps "recording still starts" for leftover tracks that can't be truncated, or narrows AC72's wording to the pick and the kept answers

## Evidence, phase two

Courtroom at `aefd0ed`; throwaway `zz_ev_*` tests on the existing rigs and a throwaway Playwright spec, all removed.

- **C66 / C67:** proven, a regression from round 3. Default Endpoint "Cloud", Local failing, `refuse(stt_pick)`, `choose(id,false)`, `done`: `state=failed file=true mem=true uploads=0`. Now: `again` = `Err("disk full")`, then `file=false mem=false`; trigger dropped, `retry` = `Ok`, then `uploads=1 endpoint_of=Some("Cloud") picked_is_some=false`. Round 3 (`4f09c5c`): `again` = `Err("disk full")`, `file=true mem=true`; `retry` → `uploads=0 endpoint_of=None picked_is_some=true` (Local, pick saved).
- **C68:** both halves proven. Play: `play.m4a`/`play.wav` "OLD MEETING AUDIO", an hour back, `uchg`; Delete `Ok`, folder still holds them; new meeting reuses id 1, write-up `done`; `audio(1)` returns `.../meetings/1/play.m4a` with `old_bytes_returned=true`. Track: locked `mic.wav`; Delete `Ok`, `mic_left=true`; `start` = `Err("Couldn't create the recording: Operation not permitted (os error 1)")` after "couldn't clear …/mic.wav from an older meeting": recording doesn't start.
- **C58 / C59:** proven. A row failed with today's sentence lists `unread_pick=true`; with the straight apostrophe in "couldn't" changed to a curly one, `unread_pick=false`.
- **C55:** proven. Default on `openai/whisper-1` (OpenRouter), unread-pick page, Transcribe again: selected `e1:openai/whisper-1`, `document.activeElement` the "Transcribe" button; one Enter sends `meeting_again {id:4, stt:{kind:"endpoint",provider:1,model:"openai/whisper-1"}}`; only the "Sends audio off this Mac" badge warns. Exhibits `meeting-stt-unreadable-redo-{light,dark}.png`.
- **C52 / C56:** proven, 4 px, both themes: `.host .pill` centre 672, `.act` "Local" centre 676.
- **C53 / C54:** partly proven. The row's buttons are only "Untitled meeting", "Rename", "Delete"; the `<li>` has no handler and clicking the sentence does nothing; clicking the title opens the page, which offers Transcribe again.

No new charges. No process left running; no permission needed.

## Rebuttal

The fresh witness rebuts.

### C48
Partial rebuttal. The rule is the owner's choice: Q27 (a), "the write-up ignores any pick file older than the meeting". The owner turned down (c), writing `started` into the file, which is the charge's first fix (build.md: "Rejected: writing `started` into the file (Q27 (c), not chosen)"), so that fix reverses an answered question (P4). A wall clock stepping back is a case Q27 doesn't mention; experiment (a) stands. A case to escalate, not acquit.

### C49
Rebuttal: predates the diff. `git log -S` gives f222162 on `main`; `git blame` of meeting.rs:1143,1145,1146 shows f2221628 (2026-11-18). This diff changed only :1144 (`for m in &ids`). Phase zero (b): "Identical on `4f09c5c`". Belongs in a separate issue (P7).

### C50
no rebuttal

### C51
no rebuttal. meeting_session.rs:283 maps the `SELECT started` error through `unread`; write_up :507-512 turns any `Err` into `fail(UNREAD_PICK)`; the real reason goes only to `eprintln`, which breaks AC65's "fail its write-up with the reason". On 4f09c5c the same `Err(e)` went through `Transcriber::Unavailable` (old :482), the reason kept and Try again offered.

### C52
Partial rebuttal: the offset predates this diff. At 4f09c5c, pill :276 has the same `inline-flex; align-items: center; height: 20px`; the diff only deletes `background: var(--hud-fill);`. `.act` 24px is 9405a2ae, `.host` f526dd55. The diff made an existing offset visible. The one-line fix still holds.

### C53
Partial rebuttal: not a dead end. Phase two: clicking the title opens the page, which offers Transcribe again. Taking Try again off the row follows Q26's reasoning. The row's sentence is AC71's text (meeting.rs:496). No evidence answers that the row has no Transcribe again of its own.

### C54
Partial rebuttal, as C53 (title opens the page; Meeting.svelte:594; tests/meetings.spec.ts:224-235). `spec-change: yes` is right that the row's own action isn't specified.

### C55
Rebuttal (P4; predates the diff). Selecting the Settings default is `openRedo` at Meeting.svelte:271-272 (24b8d853); the `autofocus` on Transcribe (:456) is b5850833; both on `main`. spec.md *Out of scope* :173 excludes "Any change to what Transcribe again and Transcribe locally transcribe with", and AC26 says Transcribe again "works as before". The owner chose Transcribe again as this state's way out (Q26 (a)). The HostPill warning shows.

### C56
Partial rebuttal, as C52. The level check (verify.md:61 step 3) is a manual item, not an AC.

### C57
Partial rebuttal. AC73 pins failing with the reason, and the message carries it; "Couldn't <do X>: {os error}" is the house pattern (meeting.rs:994, `start`'s "Couldn't create the recording: …"). Adding a next step is not a P4 conflict; no evidence one is offered.

### C58
Partial rebuttal. A rewording isn't silent: meeting_session.rs:1850 asserts the literal sentence and tests/meetings.spec.ts:226 pins it; changing `UNREAD_PICK` turns the Rust test red. AC71 pins the sentence, so a copy edit is a spec change. Phase two's stored-rows result stands.

### C59
Partial rebuttal, as C58. The point that the real cause goes only to `eprintln` stands (meeting_session.rs:509).

### C60
Partial rebuttal on "never compacted": the tail at meeting_session.rs:539-541 runs at the end of every `write_up`; the only way out is Transcribe again, whose `write_up` reaches it. Deferred, not skipped for good. No rebuttal on the duplicated failed-row SQL (`Meetings::fail`, new in 6072ae2f, repeats :1161).

### C61
no rebuttal. meeting_session.rs:283 and meeting.rs:1260 are new in this diff and both query `started`; `older` is `pub` (:500).

### C62
Rebuttal: the comment predates the diff (f2221628, on `main`); this diff touched only :1144. Correcting it is reasonable.

### C63
Partial rebuttal. The behaviour the test steps around predates the diff (f222162); the test's scope is AC74 and it asserts that (:1947). No rebuttal on the missing `shortcut:` comment or assertion naming C49 (:1943-1944).

### C64
Partial rebuttal (P4). Two of the three mechanisms are Q27 (a) word for word; the third, Delete's best-effort removal after the commit, predates the diff. The root fix was never offered in Q27: debt to raise with the owner.

### C65
Partial rebuttal. `Row` always serializes the field (meeting.rs:1478, no `skip_serializing_if`). A required TS field wouldn't protect the fixtures: the shared fixture is an untyped template string (tests/meetings.spec.ts:5-9) whose rows already omit the required `incomplete`. The inconsistency in meetings.ts stands.

### C66
no rebuttal. Phase two shows the regression against 4f09c5c, whose `again` called `keep(None)?` before `drop_unsaved` (old :335-336); the current order is :359-360.

### C67
no rebuttal (same mechanism as C66).

### C68
Partial rebuttal on what this diff introduced. `audio`'s `if out.exists()` (meeting.rs:1038-1040, b5850833/9564abcc) and `Rec::create` in `start` (:902-903, b5850833/782b77cb) predate the job. AC72's parenthetical names "its pick, its kept Endpoint answers", both covered (meeting_session.rs:284, meeting.rs:1262). No rebuttal on the track half: `start` returns `Err` against AC72's "if it can't, recording still starts".

## Rulings

The judge agent's rulings, verbatim.

### C48: escalated
Experiment (a) shows a real regression: with the clock stepped back, a meeting's own Local pick file is ignored. The result is `uploads 0->1 endpoint_of=Some("Cloud")`, where the old code gave `0->0`, and that breaks *Must never happen* 2 and AC68. The rule that causes it is the owner's Q27 (a), "older than the meeting". The charge's first fix is Q27 (c), which the owner turned down. Any fix (an owned timestamp, or failing instead of falling back to the default) reverses or extends Q27, so the owner decides.

### C49: acquitted
This predates the diff. Blame gives f2221628 on `main`, this diff changed only meeting.rs:1144, and experiment (b) is identical on `4f09c5c`. It is a real data-loss race (P7) outside scope: file a ticket.

### C50: guilty
Evidence's mutation (calling `meeting_stt_unsaved` before the listeners are registered) stays green, so nothing pins the order behind trial 3's blocking C37. There is no rebuttal. Next: make the AC75 test fail when the getter runs before the listeners.

### C51: guilty
Both sides cite the same path. meeting_session.rs:283 maps a `SELECT started` database error through `unread`, and write_up :507-512 turns it into `fail(UNREAD_PICK)`, with the real reason going only to `eprintln`. AC65 says the write-up fails "with the reason", and on `4f09c5c` this path kept the reason and offered Try again. Next: let a database error keep its own failure path.

### C52: guilty
Phase two measured it in both themes: `.host .pill` centre 672, `.act` "Local" centre 676. The offset is older, but this diff removed the fill that hid it, which made it worse. The one-line centring fix is conceded.

### C53: escalated
Phase two disproves "dead end": clicking the title opens the page, which offers Transcribe again. Still, the row's sentence names a control that isn't on the list. AC71 and Q26 pin only the page, and giving the row an action changes what the user sees, so I add spec-change: yes. Decide it together with C54.

### C54: escalated
`spec-change: yes` stands, and the rebuttal agrees the row's own action isn't specified. The owner picks one: a Transcribe again or Open button on the row, or list copy that points to the page.

### C55: acquitted
Phase two reproduces it: the Settings default is selected and Transcribe is focused. But the dialog's selection (24b8d853) and its autofocus (b5850833) predate the diff. Changing them falls under spec.md *Out of scope* :173 and AC26 ("works as before"), and the owner chose Transcribe again as this state's way out in Q26 (a), so P4 applies. The user still makes an explicit choice in a dialog that shows "Sends audio off this Mac". A focus change in that dialog could be its own ticket.

### C56: guilty
This is the same proven 4 px offset as C52 (phase two) and the same fix. Merge it with C52.

### C57: acquitted
The message carries the reason, as AC73 requires, and follows the house "Couldn't <do X>: {error}" pattern (meeting.rs:994, `start`). There is no evidence that a page can be left with no way forward, or that a next step exists to offer.

### C58: escalated
Phase two proved it: changing the apostrophe in `UNREAD_PICK` turns `unread_pick` false for rows that already failed with the old text. A guilty compatibility charge at high tier goes to the owner. The literal test only forces whoever edits the copy to update it; it does nothing for stored rows. The fix (a stable marker prefix matched with `starts_with`, as `INCOMPLETE` is) needs no spec change.

### C59: guilty
The mechanism is the same one phase two proved for C58. It is also conceded that the real cause goes only to `eprintln` (meeting_session.rs:509). The fix is shared with C58.

### C60: guilty
The duplicated failed-row SQL (`Meetings::fail`, new in 6072ae2f, against meeting.rs:1161) and the second exit that emits "failed" are conceded. The rebuttal disproves "never compacted": the tail at meeting_session.rs:539-541 runs on the next write-up. Next: route the pick error through `transcribe`'s one failure path.

### C61: guilty
It is conceded that meeting_session.rs:283 and meeting.rs:1260 are both new and both query `started`, with `older` public at :500. This split is the direct cause of C51. Next: `Meetings` owns the pick-file check, `older` becomes private, and `started` is read once.

### C62: acquitted
The comment at meeting.rs:1143 predates the diff (f2221628), and this diff touched only :1144, so it doesn't make the comment worse. Correct it under C49's ticket.

### C63: guilty
The test lines at meeting_session.rs:1943-1944 are new in this diff. They silently rewrite `mic.wav` after Delete with no assertion and no `shortcut:` comment naming C49 (conceded). Next: assert what Delete leaves of the new folder, or add a `shortcut:` comment that names C49's ticket.

### C64: escalated
Two of the three mechanisms are Q27 (a) word for word. The root fix (Delete removes each folder before its row, under the job lock) replaces and extends Q27, and Q27 never offered it. It would also close C48 and C49. The owner decides between doing it in this job and a debt ticket.

### C65: guilty
At meetings.ts:24, `incomplete` is required and `unread_pick?` is optional, though `Row` always sends the field (conceded). The rebuttal does disprove the point about fixtures. The fix is to make the field required.

### C66: escalated
This is guilty on evidence: phase two shows a regression from `4f09c5c`. Now `again` returns `Err("disk full")` with `file=false mem=false`, and the next `retry` gives `uploads=1 endpoint_of=Some("Cloud")`, breaking *Must never happen* 2, AC67 and AC68 (P5). It goes to the owner only because it is a guilty security charge at high tier. The fix needs no spec change: restore the pick when `keep(None)` fails, or write the column before removing the file while still failing on a failed remove (AC73).

### C67: guilty
This is the same proven regression as C66 (phase two, meeting_session.rs:359-360), with no rebuttal. Fix it together with C66.

### C68: escalated
Both halves are proven in phase two. Play: a leftover `play.m4a` is returned with `old_bytes_returned=true`. Track: with `mic.wav` locked, `start` returns `Err("Couldn't create the recording: …")`. The track half contradicts AC72's "if it can't, recording still starts". Keeping that promise for a file that can't be removed or truncated likely means recording under a different track name. The other way out is to narrow AC72, and its parenthetical ("its pick, its kept Endpoint answers") reads either way for the play half. The charge's `spec-change: yes` stands, so the owner decides.

### After the rulings

- Tickets: C49 (with C62's comment) is #495; C55 is #496. C64 becomes a ticket if the owner defers it (Q32).
- Precedents: P5 applied to guilty C66/C67 and C48; its hits go to 3. Proposed, for the owner: extend P5's detect line with "a fix that reorders 'remove the fallback copy' before 'write the store': check what is left when that write fails in the same state that created the fallback" (from C66, C67).

## Retro

### R17: A state the code reads back from stored text is a stable marker (a prefix matched with `starts_with`, as `INCOMPLETE`), never the whole user-facing sentence
- severity: must
- paths: src-tauri/src/**/*.rs
- why: matching the whole stored sentence strands every stored row on the first copy edit
- from: C59
- decision: pending

### R18: A test that repairs state the code under test broke (rewrites a file, re-inserts a row) says why in a `shortcut:` comment naming the issue, or asserts the breakage
- severity: should
- paths: src-tauri/src/**/*.rs, tests/**/*.ts
- why: a silent repair hid a data-loss race in the same scenario
- from: C63
- decision: pending

### R19: A TypeScript field mirrors the Rust type: a field the backend always serializes is required, `?` only for `Option` or `skip_serializing_if`
- severity: should
- paths: src/lib/**/*.ts
- why: an optional field the backend always sends lets fixtures and fakes drift unnoticed
- from: C65
- decision: pending

Skipped: C50 (a missing test, not an idiom); C52/C56 (a one-off alignment); C60/C61 (structure, not idiom); C67 (a bug, in the P5 proposal).
