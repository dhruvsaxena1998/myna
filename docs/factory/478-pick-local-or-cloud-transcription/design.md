# Design

The meeting session keeps one pending choice. `stop` saves the recording, and when a saved Endpoint exists it sends the choice to the pill and starts a countdown thread in place of the write-up. A pick from the pill, or the end of the countdown, takes the pending choice and starts the write-up. Whoever takes it first wins; the other finds nothing and does nothing. The backend owns the countdown. The pill only draws it.

In storage, `meeting_stt_endpoint` stays the default, as an older build reads it, and a new key `meeting_stt_offer` holds the saved Endpoint ([Q8](questions.md)).

A pick on the pill is stored with the meeting, in the new nullable column `meeting.stt_pick` ([Q9](questions.md)). Every write-up that is given no transcriber reads it first, so Try again and a launch use the pick, and a meeting without one uses the default.

[Q41](questions.md) is open and not blocking: take its recommended option, which the spec already describes, and record it as `format.md` says (*`questions.md`*, *Rounds*). Round 9 builds [*The pick setter*](#the-pick-setter-round-9) below; where an older line of this file disagrees with it, that section is right.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/src/storage.rs` | One migration step: `ALTER TABLE meeting ADD COLUMN stt_pick TEXT;`, with a comment in the style of the steps above it. | AC35, AC56 |
| `src-tauri/src/ai.rs` | The key `meeting_stt_offer`. `stt_test` saves a passing Endpoint under it. `remove` deletes it when it points at the removed provider. | AC27 to AC34, AC57 |
| `src-tauri/src/stt.rs` | The saved Endpoint (`offer`), the default set to Local and to Endpoint, Remove, and the transcriber of a meeting's pick. | AC12, AC13, AC19, AC27 to AC34, AC51, AC53, AC58 |
| `src-tauri/src/meeting_session.rs` | The pending choice, the countdown, `choose`, a new method on the `World` port that sends the choice to the pill, and `stop` that uses them. `write_up` reads `stt_pick`; `choose`, `again` and `write_up` set it through the one setter. | AC10, AC12 to AC25, AC44 to AC55, AC73, AC79 to AC83, AC85 |
| `src-tauri/src/lib.rs` | The command `meeting_stt_choose`, the commands for the default, the saved Endpoint and Remove, and the new argument of `meeting_stt_test`, all in `generate_handler!`. | AC6, AC7, AC29, AC30, AC37 to AC39, AC57, AC58, AC60, AC61 |
| `src/lib/Pill.svelte` | A new `Shown` state for the choice, capsule only. | AC1 to AC5, AC9 |
| `src/routes/pill/+page.svelte` | Listens for the choice, draws its two buttons through `actions`, counts down, calls `meeting_stt_choose`. | AC1 to AC9, AC42, AC43 |
| `src/lib/MeetingStt.svelte` | The default and the saved Endpoint together, and the Remove button, by Q10 (a) and Q11 (a). | AC37 to AC39, AC59 to AC61 |
| `src/lib/meetings.ts` | The type of the choice's payload, if the pill page and a test share it. | AC1 |
| `tests/pill.spec.ts` or `tests/calls.spec.ts` | UI tests of the choice. The listener count in `open` (`toBe(12)`, in `tests/calls.spec.ts` and five times in `tests/meeting.spec.ts`) grows by one. | AC1 to AC9, AC11, AC42, AC43 |
| `tests/meeting-stt.spec.ts` | UI tests of Settings; its fake backend gains the new commands. | AC37 to AC40, AC59 to AC61 |
| `README.md` | One line where meeting notes are described. | AC41 |
| `docs/wiki/product/stories/05-meeting-capture.md`, `03-models.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | AC41 |

Not changed: `meeting.rs` (`transcribe` already takes a `Transcriber`), `Meeting.svelte`, `calls.rs`, `GLOSSARY.md`, the ADRs. In `storage.rs` only the one migration step is added; the `migrations_only_add` test stays as it is.

## Rules for the builder

### Storage

- **Two keys, one rule.** `meeting_stt_endpoint` (`ai::STT`) holds an Endpoint if and only if the default is Endpoint. `meeting_stt_offer` holds the last Endpoint that passed Test, in the same JSON form: `{"provider":<id>,"model":"<model>"}`.
- **Reading the default** stays `stt::saved`: it reads only `meeting_stt_endpoint`, as today.
- **Reading the saved Endpoint:** when `meeting_stt_endpoint` holds an Endpoint, that one is the saved Endpoint, whatever `meeting_stt_offer` says (AC27, AC32). Otherwise it is `meeting_stt_offer`, when that parses. It counts only while its provider exists (`ai::find` succeeds): otherwise there is no saved Endpoint (AC23, AC34). A read never writes.
- **Default to Local** (`stt::use_local`): in one transaction, copy the Endpoint in `meeting_stt_endpoint` to `meeting_stt_offer` when it holds one, then delete `meeting_stt_endpoint` (AC28). The copy is what keeps the Endpoint of a user who updates from an older build.
- **Default to Endpoint:** read the saved Endpoint, refuse when there is none (AC30), else write it to both keys (AC29).
- **A passing Test** (`ai::stt_test`): write `meeting_stt_offer`. Write `meeting_stt_endpoint` too only when the default is to be Endpoint: by Q10 (a), that is when the row in Settings says Endpoint. Give `meeting_stt_test` an argument for it (`as_default: bool`), so one call does both writes under one lock.
- **A removed provider** (`ai::remove`): `meeting_stt_endpoint` becomes `none` through the `OWN` loop, as today. In the same transaction, delete `meeting_stt_offer` when it points at that provider (AC33). `meeting_stt_offer` is not a row of `OWN`: nothing resolves a feature through it.
- **Remove** (Q11 (a)): delete both keys in one transaction. With nothing saved it does nothing (AC58). It touches no meeting's `stt_pick`: a meeting keeps the Endpoint it was picked with.
- **The column `meeting.stt_pick`** ([Q9](questions.md), [Q14](questions.md)): the migration adds it, nullable, with no default. It holds a pick in the JSON form of `stt::Pick`, which the code already reads and writes: `{"kind":"local"}` or `{"kind":"endpoint","provider":<id>,"model":"<model>"}`. NULL, or a value that doesn't parse, is no pick (AC53). Nothing else is added to the `meeting` table, and no `Serialize` type that the pages read gains a field.
- Never write a field into an existing value, never rename a key, no `deny_unknown_fields`. Don't touch the `migrations_only_add` test.

### The session

- **The pending choice** is one field of `MeetingSession`: `Mutex<Option<…>>` with the meeting's id and the saved Endpoint's provider id and model as they were at the stop, so a pick uses the Endpoint the pill named (AC44, [Q13](questions.md)). Take it with `.take()` under the lock, release the lock, then start the write-up. Never hold this lock, or the database lock, while calling code that takes the other (`AGENTS.md`, *Tests*).
- **`stop`** keeps its order: `stop_tab`, `meetings.stop()`, then the menu, the live card and the recording pill go idle. After `meetings.stop()` returns an id:
  1. If a choice is pending for an earlier meeting, take it and start that write-up with the default (AC20).
  2. Read the saved Endpoint and the default from the database. This reads no Keychain: it needs only the provider's name and `ai::off_device` of its URL.
  3. No saved Endpoint, or a default that is Not set (`stt::saved` gives `Pick::NotSet`): `write_up(id, None, true)`, as today (AC22, AC23, AC45).
  4. Else set the pending choice, send it through the `World` port, and start the countdown thread.
- **The countdown thread** sleeps for the countdown, then takes the pending choice only if it still holds this meeting's id, and calls `write_up(id, None, true)`. `None` is the default, resolved as today.
- **The countdown's length** is a field of the session, like `tick`: 10 s in the app, a few milliseconds in the tests. A test never sleeps 10 s.
- **`choose(id, endpoint: bool)`** takes the pending choice only if it holds `id`; otherwise it returns an error and starts nothing (AC17). It writes the pick to the meeting's `stt_pick` (`Pick::Local { model: None }`, or `Pick::Endpoint` with the pending choice's provider and model), then calls `write_up(id, None, true)` (AC46). If the write fails, it still starts the write-up, so the meeting never waits.
- **`write_up` with no transcriber** resolves on its thread, as today, in this order: the meeting's `stt_pick` when it parses, through `stt::resolve(db, keys, Some(&pick))` with a failure turned into `Transcriber::Unavailable(reason)` (AC19, AC51); else the default, as today. This one read is what gives the pick to `choose`, `retry` and `resume` (AC48 to AC50), and it needs no change to `write_up`'s arguments. Read the column under the database lock and release the lock before resolving goes on.
- **`retry_local`** stays as it is: it passes `Transcriber::Local(None)` and doesn't touch `stt_pick` (AC54).
- **`again`** saves its choice as the meeting's pick through the setter before it starts its write-up, so a launch or a Try again after it uses that choice (AC55, [Q40](questions.md)). What it transcribes with doesn't change (AC26).
- **`resume`** stays as it is: it never asks (AC25), and its `write_up(id, None, true)` now finds the pick (AC50).
- **The `World` port** gains one method that sends the choice, or its end, to the pill. `Mac` emits it to the `pill` window as the event `meeting-stt-ask`. The `Scripted` fake records it as a `Saw`.

  ```json
  { "id": 12, "at": 1765000000000, "default": "local", "name": "Whisper", "off": true }
  ```

  `at` is the time the countdown ends, in ms, as the `call` event's `ending` has it. `default` is `"local"` or `"endpoint"`. `null` ends the choice.
- **When the choice ends on the pill.** The backend sends `null` when the pending choice is taken. The page also drops the choice on a click, on a `meeting-notes` event for the choice's own meeting id, and when a recording starts (AC43). A `meeting-notes` event for another meeting leaves the choice showing (AC42): an earlier meeting's write-up can still be sending progress.
- The quit path (`lib.rs`, the `quit` menu item) calls `stop` and exits. It needs no change: the meeting is `recorded`, and the next launch writes it up (AC25).

### The pill

- The choice is a new `Shown` state in `Pill.svelte`, capsule only, in the form of the `ending` state: words, then `actions`. The page draws the two buttons in the `actions` snippet with the existing `.act` classes: the default's button is `.act.primary`, the other `.act`.
- The text is `Transcribe:`, the buttons `Local` and the provider's name, then `· <n> s` in a `<time>`. The default's button has the accessible name `<label>, default`.
- `HostPill` (`src/lib/HostPill.svelte`) sits with the provider's button: `<HostPill off={off} what="audio" />`. It is styled for Settings rows. Check it on the dark HUD in the screenshot, and restyle it from the page only if it can't be read there.
- The provider's name is cut with `text-overflow: ellipsis` at a fixed `max-width`, and the full name is the button's `title` (AC9).
- In `shown`, the choice comes after the recording states and before a detected call and the notes states, so a new recording covers it and another meeting's progress doesn't.
- The choice shows whatever `showPill` says (AC8).
- The seconds left are `Math.max(0, Math.ceil((at - now) / 1000))`. The 250 ms `tick` updates `now` only during a call's countdown today: update it during the choice too.
- Add the choice to the `void [...]` lists of the `hit()` effect and of the two glass effects, so the buttons take clicks and the glass follows the pill's width.
- The page never starts a write-up on its own timer. At 0 it keeps showing `0 s` until the backend ends the choice.
- The pill window takes no keyboard focus, so the choice is pointer-only, as the pill's other buttons are.

### Settings

By Q10 (a) and Q11 (a), in `MeetingStt.svelte`:

- The select Transcribe with stays and sets the default. Its description says it is the default for new meetings and, when an Endpoint is saved, that the pill asks after each meeting.
- The Endpoint row shows whenever a provider that is not an Agent exists, also with the select on Local model. The Local model row (`local` snippet) still shows only while the default is Local model.
- The words after a passing Test: with the select on Endpoint, as today ("New meetings use it."); with it on Local model, that the pill offers it after each meeting.
- A Remove button on the Endpoint row, shown only while an Endpoint is saved (AC61). It asks for no confirmation: one Test brings the Endpoint back.
- `meeting_stt_get` keeps its shape (AC36), so the saved Endpoint reaches the page through a new command.
- Write the UI text with `.claude/skills/writing-for-humans/SKILL.md`.

Code follows `CODE_STANDARDS.md`. Keep each file's style: short functions with a doc comment that says what.

## The pick setter (round 9)

This section carries out *Setting a pick* in [`spec.md`](spec.md) ([Q39](questions.md) to [Q43](questions.md)). The code it changes is in `src-tauri/src/meeting_session.rs` (`save_pick`, `drop_unsaved`, `again`, `choose`, `write_up`), `src-tauri/src/meeting.rs` (`keep_pick_file`) and `src/routes/pill/+page.svelte`.

- **One function.** `save_pick` becomes the setter and returns what step 1 said, so each caller decides: `again` stops on a step 1 error, with "Couldn't save this meeting's pick: <reason>" (AC73); `choose` and `write_up` log it and go on (AC85). All three already hold the database lock when they call it; keep that, and take the start as an argument.
- **Step 1** is `keep_pick_file`: write `stt_pick.json.tmp` in the meeting's folder, `sync_all`, then `fs::rename` over `stt_pick.json`. On an error, remove the temporary file and ignore a failure of that. `PickFile` doesn't change.
- **Step 2** is `stt::keep(db, id, Some(pick))` with no transaction. A commit the database refuses then comes back as this statement's error, so the write and the commit are one case.
- **Steps 3 and 4:** when the column took the pick, remove the file (log a failure) and remove the entry in `unsaved`. When it refused, insert the pick and the start into `unsaved`, and send the note of AC69 as today.
- **`again`:** `settled`, then `stt::resolve` as today, then read the meeting's start, then the setter, then `write_up`. It no longer needs the transaction, `held`, the put-back or the `drop_unsaved` call. `drop_unsaved` goes when nothing calls it.
- **Nothing sets `stt_pick` to NULL** outside the tests. `stt::keep` may keep its `Option`, or lose it.
- **AC83, by reading:** `grep -n "stt::keep\|keep_pick_file\|pick_file(" src-tauri/src` shows, outside `mod tests`, one caller of `stt::keep` and one of `keep_pick_file`, both in the setter, and no `remove_file` of the pick file outside it.
- **AC82:** the uncommitted test `fm478_fault_matrix` in `meeting_session.rs` is the matrix. Keep its 36 cells, take out the `[DEBUG-fm478]` prints, and give it a name that says what it proves. It is red on round 8's code (7 cells) and must be green.
- **AC84:** the backend says so, the pill doesn't match the sentence (trial 4, C58). `Mac::notes` adds `"unread_pick": true` to the `meeting-notes` payload when the error starts with `meeting::UNREAD_PICK`, as `meeting::list` does for the row. The pill shows Open (`openNotes`) for that state and Try again for any other failure. The field is only added, so a listener that doesn't know it is unchanged.

**Tests that pin the old clear.** Each of these asserts what Q40 removes. Change them with the setter, and name each in `build.md`:

| Test (`meeting_session.rs`) | What it pins | After Q40 |
|---|---|---|
| `transcribe_locally_keeps_the_pick_and_transcribe_again_clears_it` | `picked` is `None` after Transcribe again | The pick is Transcribe again's choice. Rename the test. |
| `transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_removed` | The error starts "Couldn't clear this meeting's pick: "; at its end `picked` is `None`, and a launch uses the default | The error of AC73; at its end the pick is Local, and the launch uses it. |
| `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` | `again` returns `Err("disk full")`: "clearing the pick is the same write the database refused" | By Q41 (a), `again` returns `Ok` and its write-up runs with the note of AC69. The pick stays in the file and memory. |
| `transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick` | `again` is an error after a rolled-back commit | As the row above. The commit hook still works on a single statement. |
| `a_damaged_pick_file_does_not_block_transcribe_again` | After it, `picked` is `None` | `picked` is Local, and the file is gone. |
| `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` | The error text of the clear | The error of AC73. Its setup, `local_pick_over_a_locked_foreign_file`, is AC85's state: the click on Local must still reach the column. |
| `transcribe_again_that_cant_remove_the_file_keeps_the_column_pick_when_the_database_refuses_a_second_write` | The put-back write after a failed clear | Step 1 fails before any database write. Keep it with the error of AC73, or fold it into the test above. |
| `a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` | Calls `stt::keep(.., None)` and `drop_unsaved` by hand, and expects no pick | Call the setter under the lock, and expect Transcribe again's choice (AC81). |

`transcribe_again_that_cant_remove_the_file_keeps_a_pick_this_build_cant_read` still holds as written. In `stt.rs`, `a_meetings_pick_is_kept_as_the_page_sends_it_and_a_bad_one_is_no_pick` and the AC31 test call `keep(.., None)`: they change only if `keep` loses its `Option`. In `tests/meeting.spec.ts`, "a failure says why and stays; Try again asks the backend…" stays, and AC84 adds the case with `unread_pick`.

## Order of steps

1. **Storage** (`storage.rs`, `ai.rs`, `stt.rs`), with its tests first: AC27 to AC34, AC57 and AC58 as unit tests beside the three in `stt.rs`, with the helpers `db`, `Memory` and `add_ok` of `ai::tests`. AC31 is one test that runs the actions in several orders and asserts the rule after each. AC56 is a test in `storage.rs` beside `a_newer_database_still_opens_and_is_left_as_it_was`.
2. **The session** (`meeting_session.rs`): the pending choice, the countdown, `choose`. Tests with the `Scripted` fake and the `rig` helper: AC10, AC12 to AC20, AC22 to AC25, AC44 to AC55. For AC16 and AC17, make the pick and the countdown's end meet. Run `cargo test` with a time limit: a hang here is a lock held across `write_up`.
3. **The commands** (`lib.rs`): `meeting_stt_choose` runs on its own thread, as `call_stop` does, when it can block.
4. **The pill** (`Pill.svelte`, the pill page), with UI tests that emit `meeting-stt-ask` through `fakeTauri`, in the way `tests/calls.spec.ts` tests the `ending` countdown with `page.clock`.
5. **Settings** (`MeetingStt.svelte`) and `tests/meeting-stt.spec.ts`. The nine tests there describe today's behaviour: change the ones Q10 (a) changes, and name each in `build.md`.
6. **Docs:** `README.md` and the two wiki pages, in the same commit as the code.
7. **The gate:** every row of `.claude/factory/config.md` *Gate*.

## Checks by reading

- AC21: `grep -n "\.stop()" src-tauri/src/lib.rs` shows the callers of the session's `stop` (the notes switch, the call watcher, `call_stop`, quit); `toggle` calls it inside the session. `write_up` stays private to `meeting_session.rs`.
- AC36: `git diff main -- src-tauri/src` shows no changed string among the setting keys, and no field removed from a `Serialize` type. The test `a_pick_reads_and_writes_as_the_page_sends_it` passes without an edit.

## Screenshots

- AC11: `pill-stt-choice-local-dark.png` and `pill-stt-choice-endpoint-dark.png`. The pill is dark in both themes.
- AC40: `settings-meeting-stt-saved-light.png` and `settings-meeting-stt-saved-dark.png`.
