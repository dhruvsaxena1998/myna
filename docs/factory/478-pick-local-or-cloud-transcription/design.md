# Design

The meeting session keeps one pending choice. `stop` saves the recording, and when a saved Endpoint exists it sends the choice to the pill and starts a countdown thread in place of the write-up. A pick from the pill, or the end of the countdown, takes the pending choice and starts the write-up. Whoever takes it first wins; the other finds nothing and does nothing. The backend owns the countdown. The pill only draws it.

In storage, `meeting_stt_endpoint` stays the default, as an older build reads it, and a new key `meeting_stt_offer` holds the saved Endpoint ([Q8](questions.md)).

**Stop before you build:** [Q9](questions.md) is open and blocking. The build starts once it is answered and the spec has its criteria. [Q10](questions.md) and [Q11](questions.md) are open and non-blocking: take their recommended options and record them as `format.md` says (*`questions.md`*, *Rounds*).

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src-tauri/src/ai.rs` | The key `meeting_stt_offer`. `stt_test` saves a passing Endpoint under it. `remove` deletes it when it points at the removed provider. | AC27 to AC34 |
| `src-tauri/src/stt.rs` | The saved Endpoint (`offer`), the default set to Local and to Endpoint, and the transcriber for a pill pick. | AC12, AC13, AC19, AC27 to AC34 |
| `src-tauri/src/meeting_session.rs` | The pending choice, the countdown, `choose`, a new method on the `World` port that sends the choice to the pill, and `stop` that uses them. | AC10, AC12 to AC25 |
| `src-tauri/src/lib.rs` | The command `meeting_stt_choose`, the commands for the default and the saved Endpoint, all in `generate_handler!`. | AC6, AC7, AC29, AC30, AC37 to AC39 |
| `src/lib/Pill.svelte` | A new `Shown` state for the choice, capsule only. | AC1 to AC5, AC9 |
| `src/routes/pill/+page.svelte` | Listens for the choice, draws its two buttons through `actions`, counts down, calls `meeting_stt_choose`. | AC1 to AC9 |
| `src/lib/MeetingStt.svelte` | The default and the saved Endpoint together, by Q10 (a) and Q11 (a). | AC37 to AC39 |
| `src/lib/meetings.ts` | The type of the choice's payload, if the pill page and a test share it. | AC1 |
| `tests/pill.spec.ts` or `tests/calls.spec.ts` | UI tests of the choice. The listener count in `open` (`toBe(12)`) grows by one. | AC1 to AC9, AC11 |
| `tests/meeting-stt.spec.ts` | UI tests of Settings; its fake backend gains the new commands. | AC37 to AC40 |
| `README.md` | One line where meeting notes are described. | AC41 |
| `docs/wiki/product/stories/05-meeting-capture.md`, `03-models.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | AC41 |

Not changed: `storage.rs` (no migration), `meeting.rs` (`transcribe` already takes a `Transcriber`), `Meeting.svelte` and `again` (Transcribe again), `calls.rs`, `GLOSSARY.md`, the ADRs.

## Rules for the builder

### Storage

- **Two keys, one rule.** `meeting_stt_endpoint` (`ai::STT`) holds an Endpoint if and only if the default is Endpoint. `meeting_stt_offer` holds the last Endpoint that passed Test, in the same JSON form: `{"provider":<id>,"model":"<model>"}`.
- **Reading the default** stays `stt::saved`: it reads only `meeting_stt_endpoint`, as today.
- **Reading the saved Endpoint:** when `meeting_stt_endpoint` holds an Endpoint, that one is the saved Endpoint, whatever `meeting_stt_offer` says (AC27, AC32). Otherwise it is `meeting_stt_offer`, when that parses. It counts only while its provider exists (`ai::find` succeeds): otherwise there is no saved Endpoint (AC23, AC34). A read never writes.
- **Default to Local** (`stt::use_local`): in one transaction, copy the Endpoint in `meeting_stt_endpoint` to `meeting_stt_offer` when it holds one, then delete `meeting_stt_endpoint` (AC28). The copy is what keeps the Endpoint of a user who updates from an older build.
- **Default to Endpoint:** read the saved Endpoint, refuse when there is none (AC30), else write it to both keys (AC29).
- **A passing Test** (`ai::stt_test`): write `meeting_stt_offer`. Write `meeting_stt_endpoint` too only when the default is to be Endpoint: by Q10 (a), that is when the row in Settings says Endpoint. Give `meeting_stt_test` an argument for it (`as_default: bool`), so one call does both writes under one lock.
- **A removed provider** (`ai::remove`): `meeting_stt_endpoint` becomes `none` through the `OWN` loop, as today. In the same transaction, delete `meeting_stt_offer` when it points at that provider (AC33). `meeting_stt_offer` is not a row of `OWN`: nothing resolves a feature through it.
- **Remove** (Q11 (a)): delete both keys.
- Never write a field into an existing value, never rename a key, no `deny_unknown_fields`. Don't touch the `migrations_only_add` test.

### The session

- **The pending choice** is one field of `MeetingSession`: `Mutex<Option<…>>` with the meeting's id. Take it with `.take()` under the lock, release the lock, then start the write-up. Never hold this lock, or the database lock, while calling code that takes the other (`AGENTS.md`, *Tests*).
- **`stop`** keeps its order: `stop_tab`, `meetings.stop()`, then the menu, the live card and the recording pill go idle. After `meetings.stop()` returns an id:
  1. If a choice is pending for an earlier meeting, take it and start that write-up with the default (AC20).
  2. Read the saved Endpoint and the default from the database. This reads no Keychain: it needs only the provider's name and `ai::off_device` of its URL.
  3. No saved Endpoint: `write_up(id, None, true)`, as today (AC22, AC23).
  4. Else set the pending choice, send it through the `World` port, and start the countdown thread.
- **The countdown thread** sleeps for the countdown, then takes the pending choice only if it still holds this meeting's id, and calls `write_up(id, None, true)`. `None` is the default, resolved as today.
- **The countdown's length** is a field of the session, like `tick`: 10 s in the app, a few milliseconds in the tests. A test never sleeps 10 s.
- **`choose(id, endpoint: bool)`** takes the pending choice only if it holds `id`; otherwise it returns an error and starts nothing (AC17). Local is `Transcriber::Local(None)`. For the Endpoint, resolve the saved Endpoint on the write-up thread, because it reads the Keychain, and turn a failure into `Transcriber::Unavailable(reason)` as `write_up` does for the setting (AC19). `write_up` today takes a resolved `Transcriber`: change its `with` argument so the resolving runs on its thread, and keep `retry`, `retry_local`, `again` and `resume` as they behave today.
- **`resume`** stays as it is: it never asks (AC25).
- **The `World` port** gains one method that sends the choice, or its end, to the pill. `Mac` emits it to the `pill` window as the event `meeting-stt-ask`. The `Scripted` fake records it as a `Saw`.

  ```json
  { "id": 12, "at": 1765000000000, "default": "local", "name": "Whisper", "off": true }
  ```

  `at` is the time the countdown ends, in ms, as the `call` event's `ending` has it. `default` is `"local"` or `"endpoint"`. `null` ends the choice.
- **When the choice ends on the pill.** The backend sends `null` when the pending choice is taken. The page also drops the choice on a click, on a `meeting-notes` event, and when a recording starts.
- The quit path (`lib.rs`, the `quit` menu item) calls `stop` and exits. It needs no change: the meeting is `recorded`, and the next launch writes it up (AC25).

### The pill

- The choice is a new `Shown` state in `Pill.svelte`, capsule only, in the form of the `ending` state: words, then `actions`. The page draws the two buttons in the `actions` snippet with the existing `.act` classes: the default's button is `.act.primary`, the other `.act`.
- The text is `Transcribe:`, the buttons `Local` and the provider's name, then `· <n> s` in a `<time>`. The default's button has the accessible name `<label>, default`.
- `HostPill` (`src/lib/HostPill.svelte`) sits with the provider's button: `<HostPill off={off} what="audio" />`. It is styled for Settings rows. Check it on the dark HUD in the screenshot, and restyle it from the page only if it can't be read there.
- The provider's name is cut with `text-overflow: ellipsis` at a fixed `max-width`, and the full name is the button's `title` (AC9).
- In `shown`, the choice comes after the recording states and before a detected call, so a new recording covers it.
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
- A Remove button on the Endpoint row, shown only while an Endpoint is saved.
- Write the UI text with `.claude/skills/writing-for-humans/SKILL.md`.

Code follows `CODE_STANDARDS.md`. Keep each file's style: short functions with a doc comment that says what.

## Order of steps

1. **Storage** (`ai.rs`, `stt.rs`), with its tests first: AC27 to AC34 as unit tests beside the three in `stt.rs`, with the helpers `db`, `Memory` and `add_ok` of `ai::tests`. AC31 is one test that runs the actions in several orders and asserts the rule after each.
2. **The session** (`meeting_session.rs`): the pending choice, the countdown, `choose`. Tests with the `Scripted` fake and the `rig` helper: AC10, AC12 to AC20, AC22 to AC25. For AC16 and AC17, make the pick and the countdown's end meet. Run `cargo test` with a time limit: a hang here is a lock held across `write_up`.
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
