---
id: 478
title: Pick local or cloud transcription per meeting, from the pill
issue: https://github.com/dhruvsaxena1998/myna/issues/478
created: 2026-12-07
---

## Summary

- When a recording stops and a [saved Endpoint](context.md#glossary) exists, the pill asks `Transcribe: [Local] [<provider name>] · 10 s`. A click starts that transcriber. With no click, the [default](context.md#glossary) starts when the countdown ends.
- Settings keeps a default for new meetings (Local model or Endpoint) beside the saved Endpoint. Choosing Local no longer forgets the Endpoint.
- A meeting keeps a pick made on the pill or by Transcribe again: Try again and a launch use it. Out: a cost estimate, a choice at launch, a disabled cloud option.
- Risk tier: high (*Stored data*, *Concurrency*).
- 85 criteria: 78 by test, 5 by reading, 2 by screenshot. One question is open and not blocking ([Q41](questions.md)). AC62 to AC81 came from trials 1 to 5, AC82 to AC85 from the diagnosis after trial 8 ([Q39](questions.md), [Q40](questions.md), [Q42](questions.md)).

## Problem

Every meeting is transcribed by what Settings › Meeting notes › Transcribe with says. A user who has set up an Endpoint pays for every meeting, also for the ones the Local model handles well, such as a meeting that is mostly English. A user who stays on the Local model must go to the meeting's page and use Transcribe again to send one meeting to the cloud, after the local write-up has already run.

The user can't say, when a meeting ends, where this one meeting goes. Choosing the Local model in Settings also deletes the Endpoint, so going back to it needs a new Test.

## What changes

How the builder does it: [`design.md`](design.md).

**On the pill.** When a recording stops and there is a saved Endpoint, the pill shows [the choice](context.md#glossary): the word `Transcribe:`, a `Local` button, a button with the provider's name, and a countdown that starts at `10 s`. The default's button is the highlighted one. The provider's button carries the existing [HostPill](context.md#glossary), which says whether audio leaves this Mac. A click on a button starts the [write-up](context.md#glossary) with that transcriber at once, and the pill goes on to "Writing up your notes…" as today. When the countdown ends with no click, the default starts.

**On every stop.** The choice shows after a stop from the pill, the menu bar, the shortcut, the live card, the call-ended countdown and Stop now, and when meeting notes is switched off during a recording. It shows also when Show the recording pill is off.

**When there is no choice.** With no saved Endpoint, or one whose provider was removed, the pill shows no choice and the write-up starts at once, as today. With a default that is [Not set](context.md#glossary), there is no choice either. A meeting that a launch finishes (the app quit or died before the write-up was done, the countdown included) shows no choice: its pick writes it up when it has one, else the default.

**In Settings › Meeting notes.** The user sees two things at once: the default for new meetings (Local model or Endpoint) and the saved Endpoint. Changing the default to Local model keeps the saved Endpoint, and changing it back needs no new Test. The Endpoint row shows whenever a provider exists, also while the default is Local model. A Test that passes saves the Endpoint and leaves the default as the row Transcribe with says ([Q10](questions.md)). A Remove button deletes the saved Endpoint and sets the default to Local model ([Q11](questions.md)).

**For an older build.** An [older build](context.md#glossary) on the same data sees an Endpoint only while the default is Endpoint. While the default is Local, it transcribes every meeting locally. It doesn't read a meeting's pick: its Try again and its launch use its setting, as they always did.

**A meeting keeps its pick.** A pick on the pill is stored with the meeting, in the new nullable column `meeting.stt_pick` ([Q9](questions.md)). Try again on that meeting, and a launch that finishes it, use the pick and not the default. A meeting with no pick (the countdown ended, or an older build recorded it) uses the default, as today. Transcribe again saves its choice as the meeting's pick, the same way a click on the pill does, so a later Try again or launch uses that choice and never the default; Transcribe locally leaves the pick ([Q12](questions.md), changed by [Q40](questions.md)).

**Setting a pick.** One function sets meeting `id`'s pick, for a click on the pill, for Transcribe again and when a write-up saves a pick the database refused earlier ([Q40](questions.md), [trial 8](trial-8.md), C83, C84). It runs under the database lock from its first step to its last, so two calls never overlap, and a Try again reads the pick before all of it or after all of it ([AC81](#found-by-trial-1)). It works in this order:

1. Write the new pick to a temporary file beside the recording, sync that file to disk, and rename it over `stt_pick.json`. The file keeps its format and names the meeting's start ([AC76](#found-by-trial-1)).
2. Write the column, as one statement with no transaction around it.
3. When the column took it, remove `stt_pick.json`.
4. Update memory: when the column took the pick, forget the meeting's unsaved pick; when it refused, hold the new pick there.

What each step guarantees ([Q42](questions.md)):

- **Before step 1.** Transcribe again first checks that its choice can be used (its provider exists, its model is named) and reads the meeting's start from the database. When either fails, it fails with the reason and nothing has changed. A click on the pill and a write-up that saves a pick again pass the start the session holds, so they need no read.
- **Step 1 is the moment the change takes effect.** The file outranks the column for Try again and for a launch. If Myna quits after step 1, the file names the new pick and the column the old one, and the file wins. Nothing reads the old file first, so a damaged file never blocks Transcribe again; the rename replaces it.
- **Step 1 fails** (macOS refuses a rename over a locked file or over a folder, or the disk is full): `stt_pick.json` is as it was, because the pick is written to the temporary file and never into `stt_pick.json` itself. The function removes the temporary file when it can. A temporary file that stays is never read as a pick, and the next call writes over it.
  - Transcribe again stops there with the reason: the meeting's pick is as it was in the file, the column and memory ([AC73](#found-by-trial-1), [AC80](#found-by-trial-1)).
  - A click on the pill, and a write-up that saves a pick again, go on with steps 2 and 4. That meeting has no older pick that the file could bring back, and its write-up must run ([AC64](#found-by-trial-1), [AC85](#found-by-trial-1)). Stopping would leave a click on Local with no pick, and Try again would use the default.
- **Step 2 is refused,** at the write or at the commit: the file and memory name the new pick. The caller goes on, so the write-up runs with the pick and the meeting's page shows the note of [AC69](#found-by-trial-1). For Transcribe again this is the recommended option of [Q41](questions.md), which is open and not blocking.
- **Step 3 fails:** the failure is logged and is not an error. The file names the same pick as the column.

After a failure at any step, Try again and a launch find the new pick or the old one, so "no pick, so the default" is not reached by a failure. One limit stays, which [trial 8](trial-8.md) accepted (L3): when a click on the pill can write neither the file nor the column, the pick is in memory only, and a relaunch loses it. Transcribe again no longer clears anything, and the put-back after a refused commit goes.

## Must never happen

1. **An older build sends a meeting to the cloud while the default is Local.** The setting `meeting_stt_endpoint` holds an Endpoint only while the default is Endpoint. Criteria: [AC27](#storage) to [AC33](#storage). Question: [Q8](questions.md).
2. **A click on Local, and audio still goes to the Endpoint.** With the default on Endpoint, a click on `Local` sends nothing to the Endpoint, and the later end of the countdown starts nothing. Try again on that meeting, and a launch that finishes it, send nothing to the Endpoint either. Criteria: [AC12](#which-transcriber-writes-the-meeting-up), [AC16](#which-transcriber-writes-the-meeting-up), [AC46](#a-meeting-keeps-its-pick), [AC48](#a-meeting-keeps-its-pick), [AC50](#a-meeting-keeps-its-pick). Questions: [Q2](questions.md), [Q5](questions.md), [Q9](questions.md). The same holds when the pick couldn't be saved: [AC64](#found-by-trial-1), [AC67](#found-by-trial-1), [AC68](#found-by-trial-1), [AC85](#found-by-trial-1) ([Q24](questions.md)). It holds also after Transcribe again on Local, whatever fails while it runs: [AC55](#a-meeting-keeps-its-pick), [AC79](#found-by-trial-1) to [AC82](#found-by-trial-1) ([Q40](questions.md)).
3. **One stop starts two write-ups.** A click and the end of the countdown at the same moment start one write-up. Criteria: [AC16](#which-transcriber-writes-the-meeting-up), [AC17](#which-transcriber-writes-the-meeting-up). Question: [Q2](questions.md).
4. **A meeting waits for a choice for ever.** With nobody at the Mac, a hidden pill, or a pill window that never drew, the write-up starts when the countdown ends. Criteria: [AC14](#which-transcriber-writes-the-meeting-up), [AC15](#which-transcriber-writes-the-meeting-up), [AC8](#the-choice-on-the-pill). Questions: [Q2](questions.md), [Q3](questions.md), [Q6](questions.md).
5. **The choice delays the save of the recording.** The recording is finished and saved before the choice shows. Criteria: [AC10](#the-choice-on-the-pill). Question: [Q2](questions.md).
6. **Stored data an older build reads is dropped, renamed or given a new meaning.** The job adds one setting key and one nullable column, and changes nothing else that is stored. Criteria: [AC27](#storage), [AC35](#storage), [AC36](#storage), [AC56](#storage). Questions: [Q8](questions.md), [Q9](questions.md).

## Acceptance criteria

In these criteria, "a saved Endpoint" means one whose provider still exists, and "a pick" means the value in the meeting's `stt_pick` column.

### The choice on the pill

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given the pill window has received the choice for a meeting with the default on Local and a provider named `Whisper`, the pill shows `Transcribe:`, a button `Local`, a button `Whisper` and the countdown `10 s`, and it does not show "Writing up your notes…". |
| AC2 | [test] | Given the choice with the default on Local, the `Local` button is the highlighted one and the provider's button is not, and the accessible name of the `Local` button says it is the default. |
| AC3 | [test] | Given the choice with the default on Endpoint, the provider's button is the highlighted one and the `Local` button is not, and the accessible name of the provider's button says it is the default. |
| AC4 | [test] | Given the choice for an Endpoint that is off-device, the provider's option shows the HostPill text "Sends audio off this Mac". Given one on this Mac's loopback address, it shows "Stays on this Mac". |
| AC5 | [test] | Given the choice, the countdown shows the whole seconds left until the time the backend gave: `10 s` at the start, `7 s` after 3 seconds, `0 s` at the end, and never a number below 0. |
| AC6 | [test] | Given the choice, a click on `Local` calls the backend once, with the meeting's id and the Local choice, and the choice leaves the pill at once. |
| AC7 | [test] | Given the choice, a click on the provider's button calls the backend once, with the meeting's id and the Endpoint choice, and the choice leaves the pill at once. |
| AC8 | [test] | Given the choice and Show the recording pill off, the choice is visible. |
| AC9 | [test] | Given the choice and a provider name of 40 characters, the pill stays inside the pill window: the name is cut with an ellipsis, and both buttons and the countdown are visible. |
| AC10 | [test] | Given a recording and a saved Endpoint, when the recording stops, the meeting is saved as recorded (its audio finished, its state `recorded`) before the backend sends the choice to the pill. |
| AC11 | [screenshot] | The pill with the choice: once with the default on Local, once with the default on Endpoint and an off-device provider. |
| AC42 | [test] | Given the choice for meeting B showing and the write-up of an earlier meeting A still sending progress, the pill keeps showing B's choice, and does not show A's progress. |
| AC43 | [test] | Given the choice showing, when a new recording starts, the pill shows the recording, and the choice of the earlier meeting does not come back. |

### Which transcriber writes the meeting up

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | Given the default on Endpoint and the choice showing, when the user picks Local, the meeting is transcribed by the Local model, nothing is sent to the Endpoint, and the meeting's `stt` record names no Endpoint. |
| AC13 | [test] | Given the default on Local and the choice showing, when the user picks the Endpoint, the meeting is transcribed by the saved Endpoint, the meeting's `stt` record names it, and the default stays Local (`meeting_stt_endpoint` is still absent). |
| AC14 | [test] | Given the default on Local and the choice showing, when the countdown ends with no pick, the Local model transcribes the meeting. |
| AC15 | [test] | Given the default on Endpoint and the choice showing, when the countdown ends with no pick, the saved Endpoint transcribes the meeting. |
| AC16 | [test] | Given a pick was made, when the countdown's end time passes, no second write-up starts: the meeting is transcribed once, by the picked transcriber. |
| AC17 | [test] | Given the countdown ended and the default started, a pick for that meeting is refused with an error and starts nothing. A pick for a meeting id that has no choice pending is refused the same way. |
| AC18 | [test] | Given the choice showing, no write-up starts before a pick or the end of the countdown: the meeting stays in state `recorded` and no "transcribing" progress is sent. |
| AC19 | [test] | Given the user picks the Endpoint and it can't be used at that moment (for example its key is gone from the Keychain), the write-up fails with the reason, as a default Endpoint that can't be used does today, and the meeting offers Try again and Transcribe locally. |
| AC20 | [test] | Given the choice showing for meeting A, when a later meeting B is stopped, A's write-up starts with the default at once and the pill shows the choice for B. |
| AC21 | [reading] | Every path that stops a recording goes through `MeetingSession::stop`: the pill, the menu bar, the shortcut, the live card, the call-ended countdown, Stop now, and meeting notes switched off. None of them starts a write-up by itself. |
| AC44 | [test] | Given the choice showing, when another Test passes and replaces the saved Endpoint before the pick, a pick of the provider's button transcribes the meeting with the Endpoint the choice named. |

### Stops that show no choice

| AC | Check | Criterion |
|---|---|---|
| AC22 | [test] | Given no saved Endpoint (none was ever tested), when a recording stops, no choice is sent to the pill and the write-up starts at once with the Local model. |
| AC23 | [test] | Given a saved Endpoint whose provider was then removed, when a recording stops, no choice is sent and the write-up starts at once with the default: the Local model when the default was Local, and the failure "Meeting speech-to-text: Not set" when the default was that Endpoint, as today. |
| AC24 | [test] | Given a stop with nothing recording, or a stop whose save fails, no choice is sent to the pill. |
| AC25 | [test] | Given a meeting with no pick left in state `recorded` or `transcribing` (the app quit or died, during the countdown included) and a saved Endpoint, at launch no choice is sent and the default writes the meeting up. |
| AC26 | [test] | Transcribe again on a meeting's page transcribes that meeting with its choice and keeps that choice as the meeting's pick; neither the default nor the saved Endpoint changes ([Q40](questions.md)). |
| AC45 | [test] | Given the default is Not set (the provider of `meeting_stt_endpoint` was removed) and `meeting_stt_offer` holds an Endpoint of another provider, when a recording stops, no choice is sent and the write-up starts at once and fails with "Meeting speech-to-text: Not set", as today. |

### A meeting keeps its pick

| AC | Check | Criterion |
|---|---|---|
| AC46 | [test] | Given the choice showing, when the user picks, the meeting's `stt_pick` holds the pick before "transcribing" is sent for it: `{"kind":"local"}` for Local, and `{"kind":"endpoint","provider":<id>,"model":"<model>"}` for the Endpoint. |
| AC47 | [test] | Given the choice showing, when the countdown ends with no pick, the meeting's `stt_pick` stays NULL. |
| AC48 | [test] | Given the default on Endpoint and a failed meeting whose pick is Local, Try again transcribes it with the Local model and sends nothing to the Endpoint. |
| AC49 | [test] | Given the default on Local and a failed meeting whose pick is an Endpoint, Try again transcribes it with that Endpoint, keeps the chunks the Endpoint already did, and the default stays Local. |
| AC50 | [test] | Given a meeting left in state `recorded` or `transcribing` with a pick, at launch no choice is sent and the pick writes the meeting up: the Local model for a Local pick while the default is Endpoint (nothing is sent to the Endpoint), and the picked Endpoint for an Endpoint pick while the default is Local. |
| AC51 | [test] | Given a meeting whose pick is an Endpoint that can't be used any more (its provider was removed, or its key is gone from the Keychain), Try again and a launch fail the write-up with the reason and send nothing. They don't fall back to the default, and the meeting offers Try again and Transcribe locally. |
| AC52 | [test] | Given a failed meeting with no pick (`stt_pick` is NULL, as on every meeting an older build recorded), Try again uses the default, as today. |
| AC53 | [test] | A `stt_pick` value that doesn't parse counts as no pick: Try again and a launch use the default, and nothing fails because of the value. |
| AC54 | [test] | Given a failed meeting whose pick is an Endpoint, Transcribe locally works as before: the Local model transcribes what is left, the chunks the Endpoint did are kept, and `stt_pick` stays as it was. |
| AC55 | [test] | Given a written-up meeting, with a pick or with none, when Transcribe again starts with a choice, `stt_pick` holds that choice in the JSON form of AC46; a Local model picked by name is stored with its name, as `{"kind":"local","model":"<model>"}`. A launch that finishes that Transcribe again, and a Try again after it failed, use that choice, never the default ([Q40](questions.md)). |

### Storage

| AC | Check | Criterion |
|---|---|---|
| AC27 | [test] | Given data from an older build, where `meeting_stt_endpoint` holds an Endpoint and `meeting_stt_offer` is absent, the default is Endpoint and the saved Endpoint is that one. Reading them writes nothing. |
| AC28 | [test] | Given the default on Endpoint, when the default is set to Local, the row `meeting_stt_endpoint` is deleted and `meeting_stt_offer` holds that Endpoint. This holds also for the data of AC27. |
| AC29 | [test] | Given the default on Local and a saved Endpoint, when the default is set to Endpoint, `meeting_stt_endpoint` holds the saved Endpoint's provider and model as `{"provider":<id>,"model":"<model>"}`, the form an older build reads. |
| AC30 | [test] | Given no saved Endpoint, setting the default to Endpoint is refused with an error and writes nothing. |
| AC31 | [test] | After each of these actions, in any order, `meeting_stt_endpoint` holds an Endpoint if and only if the default is Endpoint: a Test that passes, a Test that fails, the default set to Local, the default set to Endpoint, a pick on the pill, a Transcribe again, a Remove of the saved Endpoint. |
| AC32 | [test] | Given `meeting_stt_endpoint` and `meeting_stt_offer` hold different Endpoints (an older build tested another one), the default is Endpoint, and the saved Endpoint is the one in `meeting_stt_endpoint`. |
| AC33 | [test] | Given a provider is removed: a `meeting_stt_endpoint` that points at it becomes Not set, as today, and a `meeting_stt_offer` that points at it is deleted. A `meeting_stt_offer` that points at another provider stays. |
| AC34 | [test] | A `meeting_stt_offer` value that doesn't parse counts as no saved Endpoint: no choice shows, and nothing fails. |
| AC35 | [test] | The `migrations_only_add` test passes without an edit. `storage.rs` gains one migration step, and that step only adds the nullable column `stt_pick` to `meeting`. |
| AC36 | [reading] | The diff renames, removes or gives a new meaning to no setting key, no Keychain name and no field of a saved type. `meeting_stt_get` returns the same shape as before. |
| AC56 | [test] | Given a database from before this job, after the migration every meeting's `stt_pick` is NULL. On the migrated database an insert into `meeting` that doesn't name `stt_pick`, as an older build makes it, succeeds and the row reads as no pick. |
| AC57 | [test] | A Test that passes while the default is to stay Local writes the Endpoint to `meeting_stt_offer` and leaves `meeting_stt_endpoint` absent. A Test that passes while the default is to be Endpoint writes the Endpoint to both keys. A Test that fails writes nothing. |
| AC58 | [test] | Remove deletes the rows `meeting_stt_endpoint` and `meeting_stt_offer`: the default is Local, there is no saved Endpoint, and the next stop sends no choice. With nothing saved, Remove writes nothing and returns no error. |

### Settings

| AC | Check | Criterion |
|---|---|---|
| AC37 | [test] | Given the default on Local and a saved Endpoint, Settings › Meeting notes shows both: the default reads Local model, and the saved Endpoint's provider and model are visible. |
| AC38 | [test] | Given the default on Endpoint, when the user sets the default to Local model and then back to Endpoint, the saved Endpoint is the same provider and model and no Test is sent. |
| AC39 | [test] | Given no saved Endpoint, when the user chooses Endpoint as the default, the default stays the Local model until a model passes Test, and Settings says so, as today. |
| AC59 | [test] | Given the default on Local, no saved Endpoint and a provider that is not an Agent, Settings › Meeting notes shows the Endpoint row with its Test button beside the Local model row. With no such provider, the Endpoint row doesn't show. |
| AC60 | [test] | Given Transcribe with on Local model, a Test that passes asks the backend to keep the default, Transcribe with still reads Local model, and the words after the Test say the pill offers the Endpoint after each meeting and don't say "New meetings use it." Given Transcribe with on Endpoint, a Test that passes asks the backend to make it the default, and the words end with "New meetings use it.", as today. |
| AC61 | [test] | The Endpoint row shows a Remove button only while an Endpoint is saved. A click on it calls the backend once. After it, Transcribe with reads Local model, the row names no saved provider or model, and the Remove button is gone. |
| AC40 | [screenshot] | Settings › Meeting notes with the default on Local and a saved Endpoint, in the light and the dark theme. |

### Found by trial 1

| AC | Check | Criterion |
|---|---|---|
| AC62 | [test] | Given the choice showing, the Meetings list shows a row for the meeting, and the meeting's page says "Waiting for your pick on the pill · N s", both counting down, with no progress bar and no "Writing up your notes…" ([Q20](questions.md)). |
| AC63 | [test] | Given the choice showing, when a call is detected, the choice ends at once, the default writes the meeting up, and the pill shows the call's "Start notes" offer ([Q21](questions.md)). |
| AC64 | [test] | Given the default on Endpoint and a click on Local whose pick can't be saved, no audio goes to the Endpoint, the Local model writes the meeting up, and the meeting's page says the pick couldn't be saved ([Q23](questions.md)). |
| AC65 | [test] | Given a meeting whose pick can't be read (a database error, not a value that doesn't parse), Try again and a launch fail its write-up with the reason and send nothing to the Endpoint ([Q23](questions.md)). |
| AC67 | [test] | Given the default on Endpoint, a click on Local whose pick can't be saved, and a Local write-up that fails, Try again after the database works again sends nothing to the Endpoint and the Local model writes the meeting up ([Q24](questions.md)). |
| AC68 | [test] | Given a Local pick the database refused, the pick is written to a file beside the meeting's recording, and a launch that finishes the meeting uses it and sends nothing to the Endpoint ([Q24](questions.md)). |
| AC69 | [test] | While a write-up whose pick couldn't be saved runs, the meeting's page says "Your pick (<Local or the provider's name>) couldn't be saved: <reason>. Myna still uses it for this meeting.", and the note is gone once the write-up ends ([Q25](questions.md)). |
| AC70 | [test] | `give_way` tells the pill and the main window the question is over while it holds the pending lock, so a newer meeting's question is never cleared by it ([trial 2](trial-2.md), C22). |
| AC66 | [reading] | `CODE_STANDARDS.md` R4 says a command name is the domain first, in snake_case, and that its last part need not be a verb ([Q22](questions.md)). |
| AC71 | [test] | Given a meeting whose pick file beside the recording can't be read, the meeting's page says "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up." and offers Transcribe again where Try again was ([Q26](questions.md)). |
| AC72 | [test] | When a meeting starts in a folder that already exists (a deleted meeting's id reused), Myna empties the folder first. If a leftover track file can't be cleared, the start fails with "Couldn't start the recording: an older meeting's file is in the way". Nothing of the old meeting (its pick, its kept Endpoint answers, its play file) is used for the new one ([Q27](questions.md), [Q31](questions.md), [#494](https://github.com/dhruvsaxena1998/myna/issues/494)). |
| AC73 | [test] | Given a pick file that can't be replaced (locked, or a folder in its place), Transcribe again fails with "Couldn't save this meeting's pick: <reason>", sends nothing, starts no write-up, and leaves the meeting's pick as it was in the file, the column and memory ([trial 3](trial-3.md), C43; [Q40](questions.md)). |
| AC74 | [test] | Delete and Clear all drop the unsaved pick of exactly the meetings they deleted, so a meeting that reuses a deleted id while Delete runs is written up with the default ([trial 3](trial-3.md), C44). |
| AC75 | [test] | The "couldn't be saved" note of a write-up that a launch started shows on the meeting's page once the main window opens ([trial 3](trial-3.md), C37). |
| AC76 | [test] | The pick file records the start time of the meeting it belongs to, taken from what the session already holds for the meeting, so the file is written even when the database can't be read. The write-up ignores a pick file only when that start time doesn't match the meeting's, so a Local pick saved after the clock stepped back is still used and nothing goes to the Endpoint ([Q29](questions.md), [Q34](questions.md), [trial 4](trial-4.md), C48, [trial 5](trial-5.md), C69). |
| AC77 | [test] | On the Meetings list, a meeting whose pick can't be read shows a Transcribe again button; a click opens the meeting's page with the Transcribe again dialog open ([Q30](questions.md), [trial 4](trial-4.md), C53, C54). |
| AC78 | [test] | Playback ignores a play file older than the meeting, so a deleted meeting's leftover play file never plays as a new meeting's audio ([Q31](questions.md), [trial 4](trial-4.md), C68). |
| AC79 | [test] | Given a Local pick the database refused, Transcribe again on Local while the database still refuses (at the write or at the commit) keeps a Local pick in the file and memory, so Try again after the database works sends nothing to the Endpoint ([Q33](questions.md), [trial 4](trial-4.md), C66, C67; [Q40](questions.md)). |
| AC80 | [test] | Given a Local pick in the column and another meeting's leftover pick file that can't be replaced, Transcribe again fails and leaves the column pick in place, and Try again sends nothing to the Endpoint ([Q35](questions.md), [trial 5](trial-5.md), C70). |
| AC81 | [test] | A Try again that runs alongside a Transcribe again uses either the old pick or Transcribe again's choice, never the default: the pick is read under the database lock ([Q35](questions.md), [trial 5](trial-5.md), C71; [Q40](questions.md)). |
| AC82 | [test] | Fault matrix: with the default on the Endpoint, the Local model failing and every choice Local, for each way the Local pick is kept (column; database refused, in file and memory; database refused, file only, as after a relaunch), each pick file state at Transcribe again (none, locked, damaged, a folder) and each database state (working, refusing the write, refusing the commit), Transcribe again on Local and then Try again after the database works send nothing to the Endpoint: 36 cells, 0 uploads ([Q40](questions.md), [trial 8](trial-8.md), C84). |
| AC83 | [reading] | A click on the pill, Transcribe again and a write-up saving a refused pick all set the pick through the one function of *Setting a pick*. Outside the tests, nothing else writes `stt_pick` or the pick file, and nothing sets `stt_pick` to NULL ([Q40](questions.md), [trial 8](trial-8.md), C83). |
| AC84 | [test] | Given the pill is told that a meeting's notes failed because its pick can't be read, it shows the reason and an Open button, and no Try again. A click on Open asks the backend to open that meeting's page, where Transcribe again is, and never asks for a retry. For any other failure the pill still shows Try again ([Q39](questions.md)). |
| AC85 | [test] | Given the default on Endpoint and a pick file that can't be replaced (another meeting's leftover file, locked), a click on Local still saves the pick in `stt_pick`, the Local model writes the meeting up, and a Try again after that write-up failed sends nothing to the Endpoint ([Q42](questions.md)). |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC41 | [reading] | `README.md` says, where it describes meeting notes, that the pill asks Local or cloud when a meeting ends. The two wiki pages of [`context.md`, *Wiki pages*](context.md#wiki-pages) say what that section lists, in the wiki's page format. |

## Out of scope

- A cost estimate on the choice ([Q5](questions.md)).
- A disabled cloud option with a "Set up in Settings" hint when no Endpoint is saved ([Q4](questions.md)).
- A choice at launch for a meeting the app quit or died in ([Q3](questions.md), [Q7](questions.md)).
- More than one Endpoint on the choice, or a choice of the model on the pill.
- A choice of which Local model transcribes; the pill's `Local` is meeting notes' own Local model.
- Any change to what Transcribe again and Transcribe locally transcribe with, to how an Endpoint is tested, or to what an Endpoint receives.
- Showing a meeting's pick on its page, or changing it there in any way but Transcribe again.
- A pick for a meeting whose countdown ended, or that an older build recorded: it has none and uses the default, until a Transcribe again gives it one.
- A change for a build that is already installed: an older build never shows the choice.

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Stored data (high) | A new key in the `setting` table (`meeting_stt_offer`), new rules for when `meeting_stt_endpoint` is written and deleted, and a migration in `storage.rs` that adds the column `meeting.stt_pick`. The pick file beside the recording is written by a rename, in the same format. |
| Concurrency (high) | The meeting session's stop no longer starts the write-up directly: a pending choice behind a lock, a countdown thread, and a pick that races it. |
| IPC (medium) | A new command for the pick, new commands or arguments for the default, the saved Endpoint and Remove, and a new event to the pill window. The `meeting-notes` event gains a field that says the pick can't be read (AC84). |
| Shared frontend state (medium) | `src/lib/meetings.ts`, which more than one route uses, may gain the type of the choice's payload. |

The diff touches `.svelte` files, so **ui** and **ux** join the panel.
