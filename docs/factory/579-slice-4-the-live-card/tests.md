---
frozen: 677bc2b79940162db37cc736d50f5127f6b135ca
signed: owner
---

24 `[test]` criteria (AC1 to AC17, AC20 to AC25; AC18 is `[reading]`, AC19 is `[screenshot]`): 23 tests red, 1 already true, 1 stub. No row needs the owner.

Two existing tests change with this job, as `design.md` (*Existing tests that change*) says: `tests/pill-settings.spec.ts`, `saves a new choice and the preview follows, without moving the page` now expects `liveText: true` and is red until the build; `tests/voice.spec.ts`, the greyed-out test, becomes AC25's test. The builder removes `src/lib/PillLook.svelte: invoke("pill_look_set")` from `UNREAD` in `tests/commands.node-test.mjs` once `PillLook` writes its arguments out (not done here: it would fail today).

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `tests/pill-card.spec.ts`, `the card shows one, two and three lines and the row is as wide as the card` | the page doesn't listen to `dictation-lines`: no card |
| AC2 | [test] | `tests/pill-card.spec.ts`, `at a top Position the card is below the row, and the pill keeps its edge` | no card |
| AC3 | [test] | `tests/pill-card.spec.ts`, `three lines of two rows each stay inside the window at each Position` | no card |
| AC4 | [test] | `tests/pill-card.spec.ts`, `the newest line is bright, older lines are dim, and the dots end the last line while more is coming` | no card |
| AC5 | [test] | `tests/pill-card.spec.ts`, `a line longer than two rows shows its last two rows` | no card |
| AC6 | [test] | `tests/pill-card.spec.ts`, `a lines event with another id, outside Listening or with no line draws nothing` | its closing step: the right id during Listening draws no card yet |
| AC7 | [test] | `tests/pill-card.spec.ts`, `the card closes when the pill leaves Listening, and a new dictation starts with none` | no card to close |
| AC8 | [test] | `tests/pill-card.spec.ts`, `the card opens, grows and closes within one frame` | the pill doesn't grow to 400 points |
| AC9 | [test] | `tests/pill-card.spec.ts`, `Reduce Motion stops the dots, also when it changes while the pill shows` | no dots |
| AC10 | [test] | `tests/pill-card.spec.ts`, `the card is hidden from VoiceOver and the status words stay` | no card |
| AC11 | [test] | `tests/pill-card.spec.ts`, `a dictation pill with a card takes no click` | no card (the click check needs one) |
| AC12 | [test] | `tests/pill-card.spec.ts`, `with the switch off the pill draws no card, and it follows the switch during a dictation` | no card, `live_text` unread |
| AC13 | [test] | `tests/pill-settings.spec.ts`, `Show your words as you talk is on at first and saves with the look` | the row is missing |
| AC14 | [test] | `tests/pill-settings.spec.ts`, `a failed save of the switch puts it back and says why` | the row is missing |
| AC15 | [test] | `tests/pill-settings.spec.ts`, `the switch is hidden while Transcribe while you talk is off` | the row never shows after Transcribe while you talk is switched on |
| AC16 | [test] | `tests/pill-settings.spec.ts`, `the preview keeps its height and draws no card` | already true |
| AC17 | [test] | `src-tauri/src/pill.rs`, `the_look_carries_the_live_text_switch_and_a_missing_row_reads_on` | `set_look` ignores the switch (stub): the look reads on after a save of off |
| AC18 | [reading] | – | – |
| AC19 | [screenshot] | – | – |
| AC20 | [test] | `tests/pill-settings.spec.ts`, `a hidden switch keeps its stored value` | `pill_look_set` gets `live_text` from the spread look, not `liveText`; the row never shows |
| AC21 | [test] | `tests/pill-settings.spec.ts`, `the switch is hidden for a model that can't transcribe while you talk` | `pill_look_set` has no `liveText` argument |
| AC22 | [test] | `tests/pill-settings.spec.ts`, `a saved look is still shown after leaving Listen and coming back` | the row is missing |
| AC23 | [test] | `tests/pill-card.spec.ts`, `a pill that can't read its look draws no card` | a `pill-look` with `live_text: true` shows no card |
| AC24 | [test] | `tests/pill-card.spec.ts`, `the card shows in the last 30 s and for a dictation during a meeting` | no card |
| AC25 | [test] | `tests/voice.spec.ts`, `transcribe while you talk is on Understand and hidden for a model that can't use it` | the row is still drawn, greyed out, for a model that can't |

## Stubs

- `src-tauri/src/pill.rs`: `pub live_text: bool` on `Look`; `look()` returns `live_text: true`; `set_look(conn, style, place, _live_text: bool)` ignores the switch.
- `src-tauri/src/lib.rs`: `pill_look_set` passes `true` to `set_look` and to the `Look` it sends (the command takes no new argument yet).
- The existing `Look { … }` literals and `set_look` calls in `src-tauri/src/pill.rs` tests pass the new field and argument (`true`); what they assert is unchanged.
