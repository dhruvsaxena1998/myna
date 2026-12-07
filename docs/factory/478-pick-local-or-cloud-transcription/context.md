# Context

- [Issue #478](https://github.com/dhruvsaxena1998/myna/issues/478): the job. Local stays the usual transcriber, and the cloud is picked for one meeting.
- [`questions.md`](questions.md): the authority. Q1 keeps a default beside the saved Endpoint. Q2 and Q6 give the 10 s countdown and what starts at its end. Q3 puts the choice on every stop and none at launch. Q4 shows no choice without a usable Endpoint. Q5 gives the words. Q7 gives the default to a meeting resumed at launch. Q8 gives the storage. Q9 keeps a pill pick with the meeting, for Try again and a launch. Q10 gives the rows in Settings and what a passing Test does to the default. Q11 gives the Remove button. Q12's clear is replaced by Q40: Transcribe again saves its choice as the pick. Q39 gives the pill's Open for a pick that can't be read. Q41 is open and not blocking. Q42 and Q43 are what enrich settled for the pick setter. Q14 to Q19 are what enrich settled from these answers and the code.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys are only added, never renamed or reused. An older build reads `meeting_stt_endpoint` as the transcriber of every meeting, which is why Q8 keeps an Endpoint there only while the default is Endpoint. *Tests*: Rust tests run with a time limit, and no test holds a lock while calling code that takes it. *Shipping*: `README.md` and the wiki pages change in the same commit.
- [`src-tauri/src/ai.rs`](../../../src-tauri/src/ai.rs): `STT` (line 28) is the key `meeting_stt_endpoint`. `OWN` (17) lists it with the slot `local`. `own` (806) reads a key as Slot, NotSet or Pick. `feature_set` (845) deletes the key for Local. `stt_endpoint` (608) and `stt_endpoint_for` (617) build the `SttEndpoint`, reading the Keychain. `stt_test` (647) saves the Endpoint on a passing Test. `remove` (732) turns the key of a removed provider into `none`. `off_device` gives the HostPill its flag.
- [`src-tauri/src/stt.rs`](../../../src-tauri/src/stt.rs): `Pick`, `Transcriber`, `saved` (the default), `use_local`, `resolve`, and three tests that show how to test with `ai::tests`' `db`, `Memory` and `add_ok`.
- [`src-tauri/src/meeting_session.rs`](../../../src-tauri/src/meeting_session.rs): `stop` (line 157) calls `write_up(id, None, true)` at once; this is the call the job replaces. `write_up` (316) resolves the setting on its own thread. `resume` (217), `retry` (170), `retry_local` (179) and `again` (189) are the other callers. The `World` port (16) is where the choice goes to the pill; `Mac` (378) and the `Scripted` fake (553) implement it. `tick` (57) is the pattern for a duration the tests shorten.
- [`src-tauri/src/meeting.rs`](../../../src-tauri/src/meeting.rs): `Meetings::stop` (line 1399) saves the recording and sets the state `recorded`. `UNFINISHED` (752) holds `recorded`, so a meeting whose countdown the app quit in is finished at the next launch. `transcribe` (1120) takes the `Transcriber`. `failed` (980) and `settled` (970) are the checks of Try again and Transcribe again.
- [`src-tauri/src/storage.rs`](../../../src-tauri/src/storage.rs): `MIGRATIONS` (line 11) gets one step that adds `meeting.stt_pick`, like the step that added `meeting.stt`. `open` (87) still opens a database with a higher `user_version`. The `migrations_only_add` test (235) allows a nullable `ADD COLUMN`.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): the callers of the session's `stop` (lines 746, 1036, 1067, 1794), the `meeting_stt_*` commands (364 to 384), `call_stop` (1066) as the pattern for a command that runs on its own thread, and `generate_handler!` (1639).
- [`src-tauri/src/pill.rs`](../../../src-tauri/src/pill.rs): `meeting` (line 103) shows how the session's events reach the `pill` window with `emit_to`.
- [`src/lib/Pill.svelte`](../../../src/lib/Pill.svelte): the `Shown` type and the capsule's states. `ending` is the nearest to the choice: words, a countdown and two buttons.
- [`src/routes/pill/+page.svelte`](../../../src/routes/pill/+page.svelte): `shown` (line 37) picks the meeting pill's state and applies `showPill` only to the recording. The `call` listener and `now` drive the `ending` countdown. `hit()` and the glass effects must know each state that has buttons. The `actions` snippet (212) holds the buttons and their `.act` styles.
- [`src/lib/HostPill.svelte`](../../../src/lib/HostPill.svelte): "Sends audio off this Mac" or "Stays on this Mac" ([Q5](questions.md)).
- [`src/lib/MeetingStt.svelte`](../../../src/lib/MeetingStt.svelte): Settings › Meeting notes › Transcribe with, the Endpoint row and Test.
- [`src/lib/Meeting.svelte`](../../../src/lib/Meeting.svelte), line 262: Transcribe again reads `meeting_stt_get` to pre-select the default. It must keep working without a change.
- [`tests/calls.spec.ts`](../../../tests/calls.spec.ts), [`tests/pill.spec.ts`](../../../tests/pill.spec.ts), [`tests/meeting-stt.spec.ts`](../../../tests/meeting-stt.spec.ts): the UI tests of the pill's countdown, of the pill, and of the setting, with `fakeTauri` and `page.clock`.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows *Stored data* and *Concurrency* match, so the tier is high.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md), *Gate*: the checks of a build round.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the two feature pages.
- [ADR 0001](../../adr/0001-no-bundled-llm-phase-1.md): the Local model is a speech model, not an LLM. The job changes nothing the ADR decides.
- [`GLOSSARY.md`](../../../GLOSSARY.md): *Endpoint*, *Off-device* and *Meeting session* are used as defined there. The job adds no term.

## Wiki pages

The issue's milestone is "05 · Meetings", whose feature page is `05-meeting-capture.md`. The setting the job changes is described on `03-models.md`.

- `docs/wiki/product/stories/05-meeting-capture.md`: after a stop, the pill asks Local or the provider with a 10 s countdown when an Endpoint is saved, on every stop and with the recording pill hidden; the default starts when nobody picks; a meeting finished at launch gets the default and no choice; the requirement that a write-up never waits for ever; a pick is kept with the meeting, and Try again and a launch use it; Transcribe again saves its choice as the meeting's pick and no longer clears it, also while the database refuses it (the page's lines 25 and 29 say the opposite today); the pill shows Open, not Try again, when the pick can't be read; the decisions of Q2, Q3, Q4, Q5, Q6, Q7, Q9, Q39 and Q40
- `docs/wiki/product/stories/03-models.md`: Transcribe with is the default for new meetings and the saved Endpoint is kept when the default is Local model; the pill offers the saved Endpoint per meeting; the requirement that an older build sees an Endpoint only while the default is Endpoint; the Endpoint row shows also while the default is Local model, a passing Test leaves the default as Transcribe with says, and Remove deletes the saved Endpoint; the decisions of Q1, Q8, Q10 and Q11

## Glossary

Words that [`GLOSSARY.md`](../../../GLOSSARY.md) defines keep its meaning and link there.

| Word | Meaning |
|---|---|
| Endpoint | As in [`GLOSSARY.md`](../../../GLOSSARY.md): an OpenAI-compatible URL the user points Myna at. Here: a provider and a model that transcribe a meeting's audio. The pill calls it by its provider's name; the issue calls it "the cloud". |
| Local model | The speech model that runs on this Mac for meeting notes. The pill's `Local`. |
| Transcriber | What turns a meeting's audio into text: the Local model or an Endpoint. |
| Default | The transcriber for a new meeting when nobody picks: Local model or Endpoint, set in Settings › Meeting notes. Stored as today: `meeting_stt_endpoint` absent is Local, and it holds the Endpoint when the default is Endpoint. |
| Saved Endpoint | The Endpoint the pill offers: the last one that passed Test, kept also while the default is Local model. It counts only while its provider exists. |
| `meeting_stt_endpoint` | The existing key in the `setting` table. Older builds read it as the transcriber of every meeting. |
| `meeting_stt_offer` | The new key in the `setting` table: the saved Endpoint, as `{"provider":<id>,"model":"<model>"}`. Older builds don't read it. |
| The choice | The pill's state after a stop: `Transcribe:`, the buttons `Local` and the provider's name, and the countdown. |
| Pick | A click on one of the choice's two buttons, or the choice of a Transcribe again, and what the meeting keeps of it in `stt_pick`. It is stored in the JSON form of `stt::Pick`, the Rust type that Settings and Transcribe again use. |
| `stt_pick` | The new nullable column of the `meeting` table: the meeting's pick. NULL is no pick: the countdown ended, or an older build recorded the meeting. Older builds don't read it. |
| Countdown | The 10 s the choice waits for a pick. The backend owns it; at its end the default starts. |
| Pending choice | The meeting whose choice is showing: saved as recorded, its write-up not started. At most one at a time. |
| Stop | Any end of a recording: the pill, the menu bar, the shortcut, the live card, the call-ended countdown, Stop now, or meeting notes switched off. |
| Write-up | What Myna does after a stop: transcribe both tracks, merge the lines by time and save them, then cleanup, title and summary. |
| Recording pill | The pill while a meeting records. The switch Show the recording pill hides it; the choice shows anyway. |
| HostPill | The small label "Sends audio off this Mac" or "Stays on this Mac" (`src/lib/HostPill.svelte`). |
| Off-device | As in [`GLOSSARY.md`](../../../GLOSSARY.md): the request goes to a host other than this Mac's loopback address. |
| Older build | A Myna from before this job, running on data this job's Myna wrote. |
| Launch resume | At launch, Myna finishes the meetings left in state `recording`, `recorded` or `transcribing` (`MeetingSession::resume`), each with its pick when it has one, else with the default. |
| `stt` record | The JSON in the meeting's `stt` column: the Endpoint's provider, model and off-device flag. Empty when the Local model did everything. |
| Transcribe again | On a meeting's page: transcribe a written-up meeting once more with a transcriber picked there. What it transcribes with is not changed; it saves its choice as the meeting's pick ([Q40](questions.md)). |
| Try again | On a failed meeting: run the write-up again, with the meeting's pick when it has one, else with the default. |
| Transcribe locally | On a failed meeting that an Endpoint left incomplete: the Local model transcribes what is left. Not changed. |
| Not set | The default's state when its Endpoint's provider was removed: new meetings fail with "Meeting speech-to-text: Not set" until the user picks again. |
