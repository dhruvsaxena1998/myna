---
id: 478
title: Pick local or cloud transcription per meeting, from the pill
issue: https://github.com/dhruvsaxena1998/myna/issues/478
created: 2026-12-07
---

## Summary

- When a recording stops and a [saved Endpoint](context.md#glossary) exists, the pill asks `Transcribe: [Local] [<provider name>] · 10 s`. A click starts that transcriber. With no click, the [default](context.md#glossary) starts when the countdown ends.
- Settings keeps a default for new meetings (Local model or Endpoint) beside the saved Endpoint. Choosing Local no longer forgets the Endpoint.
- Out: a cost estimate, a choice at launch, a disabled cloud option, any change to Transcribe again.
- Risk tier: high (*Stored data*, *Concurrency*).
- 41 criteria: 36 by test, 3 by reading, 2 by screenshot. One question is open and blocking ([Q9](questions.md)); two are open and non-blocking ([Q10](questions.md), [Q11](questions.md)).

## Problem

Every meeting is transcribed by what Settings › Meeting notes › Transcribe with says. A user who has set up an Endpoint pays for every meeting, also for the ones the Local model handles well, such as a meeting that is mostly English. A user who stays on the Local model must go to the meeting's page and use Transcribe again to send one meeting to the cloud, after the local write-up has already run.

The user can't say, when a meeting ends, where this one meeting goes. Choosing the Local model in Settings also deletes the Endpoint, so going back to it needs a new Test.

## What changes

How the builder does it: [`design.md`](design.md).

**On the pill.** When a recording stops and there is a saved Endpoint, the pill shows [the choice](context.md#glossary): the word `Transcribe:`, a `Local` button, a button with the provider's name, and a countdown that starts at `10 s`. The default's button is the highlighted one. The provider's button carries the existing [HostPill](context.md#glossary), which says whether audio leaves this Mac. A click on a button starts the [write-up](context.md#glossary) with that transcriber at once, and the pill goes on to "Writing up your notes…" as today. When the countdown ends with no click, the default starts.

**On every stop.** The choice shows after a stop from the pill, the menu bar, the shortcut, the live card, the call-ended countdown and Stop now, and when meeting notes is switched off during a recording. It shows also when Show the recording pill is off.

**When there is no choice.** With no saved Endpoint, or one whose provider was removed, the pill shows no choice and the write-up starts at once, as today. A meeting that a launch finishes (the app quit or died before the write-up was done, the countdown included) shows no choice: the default writes it up.

**In Settings › Meeting notes.** The user sees two things at once: the default for new meetings (Local model or Endpoint) and the saved Endpoint. Changing the default to Local model keeps the saved Endpoint, and changing it back needs no new Test. The layout of the rows is [Q10](questions.md) and a way to remove the saved Endpoint is [Q11](questions.md): both are open and non-blocking, and the builder takes the recommended options.

**For an older build.** An [older build](context.md#glossary) on the same data sees an Endpoint only while the default is Endpoint. While the default is Local, it transcribes every meeting locally.

**Not settled yet.** What Try again does on a meeting whose transcriber was picked on the pill, and what a launch does with such a meeting, is [Q9](questions.md): open and blocking. Until it is answered, this spec has no criterion on it.

## Must never happen

1. **An older build sends a meeting to the cloud while the default is Local.** The setting `meeting_stt_endpoint` holds an Endpoint only while the default is Endpoint. Criteria: [AC27](#storage) to [AC33](#storage). Question: [Q8](questions.md).
2. **A click on Local, and audio still goes to the Endpoint.** With the default on Endpoint, a click on `Local` sends nothing to the Endpoint, and the later end of the countdown starts nothing. Criteria: [AC12](#which-transcriber-writes-the-meeting-up), [AC16](#which-transcriber-writes-the-meeting-up). Questions: [Q2](questions.md), [Q5](questions.md).
3. **One stop starts two write-ups.** A click and the end of the countdown at the same moment start one write-up. Criteria: [AC16](#which-transcriber-writes-the-meeting-up), [AC17](#which-transcriber-writes-the-meeting-up). Question: [Q2](questions.md).
4. **A meeting waits for a choice for ever.** With nobody at the Mac, a hidden pill, or a pill window that never drew, the write-up starts when the countdown ends. Criteria: [AC14](#which-transcriber-writes-the-meeting-up), [AC15](#which-transcriber-writes-the-meeting-up), [AC8](#the-choice-on-the-pill). Questions: [Q2](questions.md), [Q3](questions.md), [Q6](questions.md).
5. **The choice delays the save of the recording.** The recording is finished and saved before the choice shows. Criteria: [AC10](#the-choice-on-the-pill). Question: [Q2](questions.md).
6. **Stored data an older build reads is dropped, renamed or given a new meaning.** The job adds one setting key and no migration. Criteria: [AC27](#storage), [AC35](#storage), [AC36](#storage). Question: [Q8](questions.md).

## Acceptance criteria

In these criteria, "a saved Endpoint" means one whose provider still exists.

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

### Stops that show no choice

| AC | Check | Criterion |
|---|---|---|
| AC22 | [test] | Given no saved Endpoint (none was ever tested), when a recording stops, no choice is sent to the pill and the write-up starts at once with the Local model. |
| AC23 | [test] | Given a saved Endpoint whose provider was then removed, when a recording stops, no choice is sent and the write-up starts at once with the default: the Local model when the default was Local, and the failure "Meeting speech-to-text: Not set" when the default was that Endpoint, as today. |
| AC24 | [test] | Given a stop with nothing recording, or a stop whose save fails, no choice is sent to the pill. |
| AC25 | [test] | Given a meeting left in state `recorded` or `transcribing` (the app quit or died, during the countdown included) and a saved Endpoint, at launch no choice is sent and the default writes the meeting up. |
| AC26 | [test] | Transcribe again on a meeting's page works as before: its pick transcribes that meeting once, and neither the default nor the saved Endpoint changes. |

### Storage

| AC | Check | Criterion |
|---|---|---|
| AC27 | [test] | Given data from an older build, where `meeting_stt_endpoint` holds an Endpoint and `meeting_stt_offer` is absent, the default is Endpoint and the saved Endpoint is that one. Reading them writes nothing. |
| AC28 | [test] | Given the default on Endpoint, when the default is set to Local, the row `meeting_stt_endpoint` is deleted and `meeting_stt_offer` holds that Endpoint. This holds also for the data of AC27. |
| AC29 | [test] | Given the default on Local and a saved Endpoint, when the default is set to Endpoint, `meeting_stt_endpoint` holds the saved Endpoint's provider and model as `{"provider":<id>,"model":"<model>"}`, the form an older build reads. |
| AC30 | [test] | Given no saved Endpoint, setting the default to Endpoint is refused with an error and writes nothing. |
| AC31 | [test] | After each of these actions, in any order, `meeting_stt_endpoint` holds an Endpoint if and only if the default is Endpoint: a Test that passes, a Test that fails, the default set to Local, the default set to Endpoint, a pick on the pill, a Transcribe again. |
| AC32 | [test] | Given `meeting_stt_endpoint` and `meeting_stt_offer` hold different Endpoints (an older build tested another one), the default is Endpoint, and the saved Endpoint is the one in `meeting_stt_endpoint`. |
| AC33 | [test] | Given a provider is removed: a `meeting_stt_endpoint` that points at it becomes Not set, as today, and a `meeting_stt_offer` that points at it is deleted. A `meeting_stt_offer` that points at another provider stays. |
| AC34 | [test] | A `meeting_stt_offer` value that doesn't parse counts as no saved Endpoint: no choice shows, and nothing fails. |
| AC35 | [test] | The `migrations_only_add` test passes without an edit, and `storage.rs` has no new migration. |
| AC36 | [reading] | The diff renames, removes or gives a new meaning to no setting key, no Keychain name and no field of a saved type. `meeting_stt_get` returns the same shape as before. |

### Settings

| AC | Check | Criterion |
|---|---|---|
| AC37 | [test] | Given the default on Local and a saved Endpoint, Settings › Meeting notes shows both: the default reads Local model, and the saved Endpoint's provider and model are visible. |
| AC38 | [test] | Given the default on Endpoint, when the user sets the default to Local model and then back to Endpoint, the saved Endpoint is the same provider and model and no Test is sent. |
| AC39 | [test] | Given no saved Endpoint, when the user chooses Endpoint as the default, the default stays the Local model until a model passes Test, and Settings says so, as today. |
| AC40 | [screenshot] | Settings › Meeting notes with the default on Local and a saved Endpoint, in the light and the dark theme. |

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
- Any change to Transcribe again, to Transcribe locally, to how an Endpoint is tested, or to what an Endpoint receives.
- What Try again and a launch do with a meeting whose transcriber was picked on the pill: [Q9](questions.md), open.
- A change for a build that is already installed: an older build never shows the choice.

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Stored data (high) | A new key in the `setting` table (`meeting_stt_offer`), and new rules for when `meeting_stt_endpoint` is written and deleted. |
| Concurrency (high) | The meeting session's stop no longer starts the write-up directly: a pending choice behind a lock, a countdown thread, and a pick that races it. |
| IPC (medium) | A new command for the pick, new commands or arguments for the default and the saved Endpoint, and a new event to the pill window. |

The diff touches `.svelte` files, so **ui** and **ux** join the panel.
