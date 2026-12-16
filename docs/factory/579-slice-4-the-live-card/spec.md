---
id: 579
title: "Slice 4: The live card and its lines"
issue: https://github.com/dhruvsaxena1998/myna/issues/579
created: 2026-12-16
---

## Summary

While a dictation records, the pill draws a [card](context.md#glossary) with the last three [lines](context.md#glossary) of your words, and a new switch in the pill's settings, "Show your words as you talk", turns the card off. A switch that can do nothing is not shown: the new one, and "Transcribe while you talk" for a model that can't do it.
Out: every motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), and any change to how Myna transcribes.
Risk tier: high, because the job adds a key to the `setting` table.
25 criteria: 23 by test (22 in Playwright, 1 in Rust), 1 by reading, 1 by screenshot. `questions.md` has no open question.

## Problem

Since #518, Myna transcribes a dictation in [chunks](context.md#glossary) while you talk, and Rust sends the last three chunk texts to the pill page in the [lines event](context.md#glossary). The page doesn't listen to that event (`src/routes/pill/+page.svelte`), so the pill shows only Listening and the clock. The person who dictates can't read what Myna heard before they release the [Shortcut](context.md#glossary).

Some people want the faster paste of "Transcribe while you talk" and a pill that keeps its size ([Q12](questions.md)). There is no setting for that today.

## What changes

How the builder does it is in [design.md](design.md). Every word with a meaning of its own is in [context.md](context.md#glossary).

**The card.**

- While the pill shows [Listening](context.md#glossary) and the lines event of that dictation has at least one line, the pill draws a card with up to three lines, oldest first. The card is above the [row](context.md#glossary) at the bottom [Positions](context.md#glossary) and below it at the top Positions ([Q1](questions.md), [Q10](questions.md)).
- With a card, the pill is 400 points wide and the row is as wide as the card. The time sits at the row's right end. In Waveform the trace fills the space between the badge and the time. When the row alone is wider than 400 points (in Capsule, a menu dictation with a long Shortcut), the pill keeps the row's width, and the lines stay a block of 400 points in its centre, as the prototype draws it.
- At the right Positions the pill's right edge stays and the pill grows to the left. At the centred Positions its centre stays.
- The newest line is bright and the older lines are dim. Three dots end the last line while the event says more text is coming.
- A line longer than two rows shows its last two rows. Its start is cut with no "…", and the dots still show ([Q3](questions.md)). This differs from the prototype, whose code cuts to the first two rows.
- The card has the row's flat fill: no Liquid Glass, no blur, no shadow ([Q9](questions.md)).
- The card opens, grows and closes at once. Only the three dots move, and they stop while Reduce Motion is on, also when Reduce Motion changes while the pill shows ([Q2](questions.md)). The prototype's spring on the card, its fade-in of a new line and its fade of a line's colour are #586's.

**When there is no card.**

- A dictation starts with the usual pill. The pill draws no card while `lines` is empty, also when the event says more text is coming, and changes from the row to the card when the first text is back ([Q5](questions.md), [Q25](questions.md)).
- The page draws nothing from a lines event whose id is not the id of the dictation the pill shows, or that arrives while the pill doesn't show Listening.
- When the pill leaves Listening (the release, Esc, an error), the card closes and its lines are dropped ([Q4](questions.md)). A new dictation starts with no card.
- After a chunk fails, Rust sends no more lines for that dictation (#518, AC65). The card stays as the last event drew it until the release.
- The Listening row of a menu dictation's last 30 s keeps its card. A dictation during a meeting shows the card as any dictation does, and its pill takes no click.
- Until the pill page has read the look from Rust, at its start or when the read fails, it draws no card. The first look that arrives decides ([Q18](questions.md)).

**What the card doesn't change.**

- A dictation pill takes no click, with or without a card.
- The card is hidden from VoiceOver. The [status element](context.md#glossary) says the same words as today ([Q6](questions.md)).
- The window keeps its size, 480 × 170 points inside an 8-point margin. The largest pill, three lines of two rows each in Waveform, is 170 points high and fits ([Q10](questions.md)).
- The Settings preview draws no card, and its stage keeps its height ([Q7](questions.md)).

**The switch.**

- The pill's settings (Settings › Listen › Pill) get a third row after Style and Position: a switch named "Show your words as you talk" ([Q14](questions.md)).
- It is on by default: a data folder with no stored value reads as on ([Q23](questions.md)).
- With the switch off and "Transcribe while you talk" on, Myna transcribes during the hold exactly as with the switch on, and the pill never draws a card ([Q12](questions.md)). A change of the switch reaches a pill that shows at once.
- The row shows only while "Transcribe while you talk" is on and the voice typing model can transcribe while you talk. Otherwise the row is not in the page at all: while "Transcribe while you talk" is off, with a model that can't do it, with no voice typing model picked, and when the model list didn't load. There is no greyed-out state: a row that shows can be switched on and off. Its description is "Shows the last lines in the pill while you hold the keys." ([Q23](questions.md)).
- A hidden row keeps its stored value: a change of Style or Position while it is hidden saves the stored value again, and the row shows that value when it comes back ([Q23](questions.md)).
- Settings shows the saved look, also after you leave Listen and come back with no reload: the switch, the Style and the Position ([Q19](questions.md)). Today the page shows the look it loaded; this job changes that on purpose.
- The value is stored under a new settings key, `pill_live_text`. No other key changes ([Q14](questions.md), `AGENTS.md` *Compatibility*).

**"Transcribe while you talk".**

- The switch "Transcribe while you talk" (Settings › Understand, #518) shows only when the voice typing model can transcribe while you talk. With another model, or with none picked, the row is not in the page, and the text "Not available for this model" is gone. Today the row is greyed out there (#518, Q33); this job changes that on purpose ([Q24](questions.md)).
- Its stored value, `voice_live`, is kept while the row is hidden, and the row shows it when a model that can do it is picked again. Nothing else about the switch changes: where it sits, its default, its description "Transcribes while you talk.", and that it is not shown while voice typing is off or the model list didn't load.

**The docs.**

- `README.md` and the wiki page say what the pill shows, what the new switch does, and when each of the two switches shows (`context.md`, *Wiki pages*).

## Must never happen

No item is of class security or data loss: the job deletes nothing, and the only thing it stores is one new switch. So no item needs a fault matrix, and the interview left no failure model open.

1. **The pill never shows words that are not from the dictation it shows.** Class: correctness. Behind it: [Q1](questions.md), [Q4](questions.md).
   - A lines event with another dictation's id arrives during Listening: AC6.
   - A lines event arrives late, after the pill left Listening (Writing, a result, no pill, a meeting pill): AC6.
   - A new dictation starts while the page still holds the last dictation's lines: AC7.
2. **With the switch off, the pill never draws a card.** Class: correctness. Behind it: [Q12](questions.md).
   - Lines arrive with the switch off: AC12.
   - The switch goes off while a card shows: AC12.
   - The save of the switch is refused: Settings shows the old value, which is the stored one, and says why: AC14.
   - The user saves the switch off, leaves Listen and comes back: Settings shows off, and a later change of Style saves off: AC22.
   - The row is hidden with the switch stored off, and the user changes Style or Position: the save sends the stored off, not the default: AC20, AC21.
   - The pill page can't read the look at its start, or hasn't read it yet: it draws no card until a look arrives: AC23 ([Q18](questions.md)).
3. **The switch never changes what Myna transcribes or pastes.** Class: correctness. Behind it: [Q12](questions.md).
   - The switch is off during a dictation: the Dictation session and the chunks code have no changed line, so they can't read the switch: AC18.
   - "Transcribe while you talk" is hidden for a model that can't do it: hiding it saves nothing, so `voice_live` keeps its value: AC25.
4. **A build older than this one keeps working on the data this one writes.** Class: stored data, compatibility. Behind it: [Q14](questions.md), `AGENTS.md` *Compatibility*.
   - The key is missing (data from before this job, or written by an older build): it reads as on: AC17.
   - An older build reads data that has the key: it reads `pill_style` and `pill_place` as before and ignores the new key, because the job only adds a key: AC18.
   - A crash between the writes of the three keys: each key is read on its own, so any mix loads: AC17.
5. **The card never takes a click meant for the app under it.** Class: correctness. Behind it: #517, *The window*.
   - A card shows during Listening: the page reports no click rect: AC11.
   - A card shows for a dictation that started while a meeting's Recording pill showed: AC24.
6. **No part of the pill is cut off by its window.** Class: correctness. Behind it: [Q10](questions.md).
   - The largest card, at each of the four Positions: AC3.
   - A line of one long word with no space: AC5.

## Acceptance criteria

The Playwright tests run the pill page in WebKit with the faked backend (`tests/pill-fixture.ts`). Unless a row says otherwise, a Settings test fakes "Transcribe while you talk" on and a voice typing model that can transcribe while you talk (`live` true, as `tests/voice.spec.ts:789` builds one): with the `models_list: () => []` of today's `open` helper the new row is not shown. "Lines event" is `dictation-lines { id, lines, more }`. Unless a row says otherwise, the dictation is `dictation { state: "listening", hold: true, key: "Alt+Space", limit: 300, id: 7 }`, the lines event has `id: 7`, and the look has the switch on.

### The card

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | In Capsule and in Waveform at Bottom centre, during Listening, a lines event with one, two and then three short lines: after each event the card shows exactly those lines, oldest first, above the row; the pill is 400 points wide; the row is as wide as the pill; the time's distance to the pill's right edge is the same as with no card; and in Waveform the trace's space runs from the badge to the time. Proved by: `tests/pill-card.spec.ts`, `the card shows one, two and three lines and the row is as wide as the card`. |
| AC2 | [test] | In both styles with three lines: at Top centre and Top right the card is below the row and the pill's top edge is 8 points from the window's top; at Bottom right and Top right the pill's right edge is at the same place as with no card; at Bottom centre and Top centre the pill's centre is the window's centre, within 1 point. Proved by: `tests/pill-card.spec.ts`, `at a top Position the card is below the row, and the pill keeps its edge`. |
| AC3 | [test] | In Waveform at each of the four Positions, with three lines that each fill more than two rows and `more` true: the pill is 170 points high within 1 point, the pill's box is inside the window's inner area (8 points from each edge of the 496 × 186 window), and each line's box and the dots are inside the pill's box. In Capsule with `dictation { state: "listening", hold: false, key: "LCtrl+RAlt+LShift+Space", limit: 300, id: 7 }` (the fixture's row "Listening, menu" with its longest Shortcut, and the id) and the same lines, the pill is wider than 400 points and no wider than 480 (A18, [Q29](questions.md)), the block of lines is 400 points wide, and the block's centre is the pill's centre, within 1 point. Proved by: `tests/pill-card.spec.ts`, `three lines of two rows each stay inside the window at each Position`. |
| AC4 | [test] | With three lines and `more` true: the last line's colour is `rgb(245, 245, 247)`, the two older lines' colour is `rgba(245, 245, 247, 0.42)`, and the three dots (4 points each) are inside the last line and in no other line. A lines event with the same lines and `more` false: no dots. Proved by: `tests/pill-card.spec.ts`, `the newest line is bright, older lines are dim, and the dots end the last line while more is coming`. |
| AC5 | [test] | A line whose text fills four rows at 400 points, with `more` true: the line's box is two rows high (36 points); its last word and the dots are inside the box; its first word is not; and its text holds no "…". For a line that is one word of 200 letters, with `more` true: the line's box is 36 points high; the word's last letter and the dots are inside the box; the word's first letter is not; and the text holds no "…". Proved by: `tests/pill-card.spec.ts`, `a line longer than two rows shows its last two rows`. |
| AC6 | [test] | Each of these draws no card and leaves the pill at its width and height from before the event: a lines event with `id: 8` during the Listening of dictation 7; a lines event with `id: 7` while the pill shows Writing, while it shows Added, after `dictation { state: "idle" }`, and while a meeting's Recording pill shows; a lines event with `lines: []` and `more: true` during Listening. Proved by: `tests/pill-card.spec.ts`, `a lines event with another id, outside Listening or with no line draws nothing`. |
| AC7 | [test] | With a card of three lines showing: `dictation { state: "writing" }` removes the card, and the pill has the height of the row. The same for `{ state: "error", … }` and `{ state: "idle" }`. A new `listening` with `id: 9` then shows no card, and a lines event with `id: 9` shows only that event's lines. Proved by: `tests/pill-card.spec.ts`, `the card closes when the pill leaves Listening, and a new dictation starts with none`. |
| AC8 | [test] | With Reduce Motion on and with it off: one animation frame after each of these three events, the pill's width and height are their final values, and the same values 300 ms later: the lines event that opens the card (one line, no card before it), a lines event that adds a line to a card that shows, and the `dictation { state: "writing" }` event that closes a card of three lines. Proved by: `tests/pill-card.spec.ts`, `the card opens, grows and closes within one frame`. |
| AC9 | [test] | With a card and `more` true: with Reduce Motion off, each dot's computed `animation-name` is not `none`; with Reduce Motion on it is `none`, and the dots are still visible. Changing the emulated Reduce Motion with the page open changes it both ways, with no reload. Proved by: `tests/pill-card.spec.ts`, `Reduce Motion stops the dots, also when it changes while the pill shows`. |
| AC10 | [test] | With a card of three lines: the card is under an element with `aria-hidden="true"`, the accessibility snapshot of the page holds none of the lines' words, and the status element's text is "Listening Release Option Space to paste", the same as before the lines event. Proved by: `tests/pill-card.spec.ts`, `the card is hidden from VoiceOver and the status words stay`. |
| AC11 | [test] | With a card of three lines during Listening, in both styles: the last `pill_frame` the page sent has `hits: []` and `glass: []`. Proved by: `tests/pill-card.spec.ts`, `a dictation pill with a card takes no click`. |

### The switch

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | The pill page with a look whose `live_text` is false: a lines event with three lines during Listening draws no card. With the switch on and a card showing, a `pill-look` event with `live_text: false` removes the card in the same dictation; a `pill-look` event with `live_text: true` brings back the lines the dictation has. A look with no `live_text` field draws the card. Proved by: `tests/pill-card.spec.ts`, `with the switch off the pill draws no card, and it follows the switch during a dictation`. |
| AC13 | [test] | In Settings › Listen with "Transcribe while you talk" on and a look with no `live_text` field: the Pill section has a switch named "Show your words as you talk" after Position, and it is on. Switching it off calls `pill_look_set` once, with the arguments `{ style, place, liveText: false }` and the style and Position unchanged; a change of Style after that calls `pill_look_set` with `liveText: false`. With the switch never pressed, a change of Style calls it with `liveText: true`. Proved by: `tests/pill-settings.spec.ts`, `Show your words as you talk is on at first and saves with the look`. |
| AC14 | [test] | When `pill_look_set` fails on a press of the switch, the switch goes back to its value from before the press, and the Pill section's status line shows the error text. Proved by: `tests/pill-settings.spec.ts`, `a failed save of the switch puts it back and says why`. |
| AC15 | [test] | In Settings › Listen with "Transcribe while you talk" stored off: the Pill section shows Style and Position, and the page has no switch named "Show your words as you talk" and no text "Show your words as you talk". After "Transcribe while you talk" is switched on in Understand and Listen is opened again, with no reload, the switch shows after Position, is enabled, and its row's description is "Shows the last lines in the pill while you hold the keys." After "Transcribe while you talk" is switched off again in Understand and Listen is opened again, the page has no such switch ([Q23](questions.md)). Proved by: `tests/pill-settings.spec.ts`, `the switch is hidden while Transcribe while you talk is off`. |
| AC16 | [test] | The Settings preview, in both styles: its stage is 128 px high, and the previewed pill holds no card. Proved by: `tests/pill-settings.spec.ts`, `the preview keeps its height and draws no card`. |
| AC17 | [test] | In Rust, on a new database: the look reads with the live text switch on while the `setting` table has no `pill_live_text` row. After a save with the switch off, the look reads off, the stored value is `0`, and `pill_style` and `pill_place` hold the saved style and Position. With only a `pill_live_text` row of `0` and no `pill_style` or `pill_place` row, the look reads Capsule, Bottom centre, off. The look's JSON, as `pill_look_get` returns it and `pill-look` sends it, has `style`, `place` and `live_text`. Proved by: `src-tauri/src/pill.rs`, `the_look_carries_the_live_text_switch_and_a_missing_row_reads_on`. |
| AC18 | [reading] | The diff adds one settings key, `pill_live_text`, and renames, retypes or removes none: `pill_style`, `pill_place` and `voice_live` keep their names and values, and `src-tauri/src/storage.rs` has no changed line. `src-tauri/src/session.rs`, `src-tauri/src/chunks.rs`, `src-tauri/src/dictation.rs` and `src-tauri/src/voice.rs` have no changed line, and `pill::lines` still sends every lines event whatever the switch says. |

### More states

| AC | Check | Criterion |
|---|---|---|
| AC20 | [test] | In Settings › Listen with "Transcribe while you talk" stored off and `pill_live_text` stored off (a look with `live_text: false`): the switch is not shown; a change of Style calls `pill_look_set` with `liveText: false`, the stored value; and after "Transcribe while you talk" is switched on in Understand and Listen is opened again, with no reload, the switch shows and is off. The same with `pill_live_text` stored on: the change of Style sends `liveText: true`, and the switch then shows on ([Q23](questions.md)). Proved by: `tests/pill-settings.spec.ts`, `a hidden switch keeps its stored value`. |
| AC21 | [test] | In Settings › Listen with "Transcribe while you talk" on and `pill_live_text` stored off: with a picked voice typing model that can't transcribe while you talk (`live` false), with no voice typing model picked, and with `models_list` giving no model, the Pill section shows Style and Position, the page has no switch named "Show your words as you talk" and no text "Not available for this model", and a change of Position calls `pill_look_set` with `liveText: false` ([Q23](questions.md)). Proved by: `tests/pill-settings.spec.ts`, `the switch is hidden for a model that can't transcribe while you talk`. |
| AC22 | [test] | In Settings › Listen: after the switch is switched off and Style is set to Waveform (both saves succeed), opening Understand and then Listen again, with no reload, shows the switch off and Style Waveform; a change of Position then calls `pill_look_set` with `style: "wave"` and `liveText: false`. After a save of the switch that fails, the same walk shows the switch at its value from before the press ([Q19](questions.md)). Proved by: `tests/pill-settings.spec.ts`, `a saved look is still shown after leaving Listen and coming back`. |
| AC23 | [test] | The pill page whose `pill_look_get` fails: during Listening the pill shows in Capsule at Bottom centre, as today, and a lines event with three lines draws no card. A `pill-look` event with `live_text: true` then shows those lines in the same dictation ([Q18](questions.md)). Proved by: `tests/pill-card.spec.ts`, `a pill that can't read its look draws no card`. |
| AC24 | [test] | With `dictation { state: "listening", hold: false, key: "Alt+Space", limit: 20, id: 7 }` (the row of the last 30 s, with "Adding in" and the countdown): a lines event with three lines shows the card with those lines, and the row still shows "Adding in". With a meeting's Recording pill showing, then the `listening` of dictation 7 and a lines event with three lines: the card shows those lines, and the last `pill_frame` the page sent has `hits: []`. Proved by: `tests/pill-card.spec.ts`, `the card shows in the last 30 s and for a dictation during a meeting`. |
| AC25 | [test] | On Settings › Understand with voice typing on: with a picked voice typing model whose `live` is false and `voice_live` stored on, the same with it stored off, and with no voice typing model picked, the page has no switch named "Transcribe while you talk" and no text "Not available for this model"; the last row of the Speech-to-text section is "Unload model when idle"; and `voice_set` was not called. With a picked model whose `live` is true and `voice_live` stored off, the switch shows, is enabled and is off; with it stored on or missing, it is on ([Q24](questions.md)). Proved by: `tests/voice.spec.ts`, `transcribe while you talk is on Understand and hidden for a model that can't use it`. |

### The look

| AC | Check | Criterion |
|---|---|---|
| AC19 | [screenshot] | The pill with three lines, the newest of two rows and `more` true: Capsule at Bottom centre, Waveform at Bottom centre and Waveform at Top centre. Settings › Listen › Pill with the new row showing and on, and with "Transcribe while you talk" off, where the row is not shown. The owner compares the pill with the prototype's `lines3` state. In `exhibits/`: `pill-capsule-lines3-dark.png`, `pill-wave-lines3-dark.png`, `pill-wave-lines3-top-dark.png`, `settings-pill-live-text-dark.png`, `settings-pill-live-text-hidden-dark.png`. |

## Out of scope

- The card's spring, the fade-in of a new line, the fade of a line's colour, and the springs of the row's slots: #586 ([Q2](questions.md)). Until then the card changes size at once in every mode.
- The prototype's cut to the first two rows with "…" (`-webkit-line-clamp: 2`): not used ([Q3](questions.md)).
- The chunks, the lines event and what Rust sends: #518, done. This job changes no line of them.
- A card that holds only the dots while no text is back ([Q5](questions.md)), and lines that stay through Writing ([Q4](questions.md)): asked and not taken.
- VoiceOver reading the lines ([Q6](questions.md)).
- A taller Settings preview stage, and a preview with lines ([Q7](questions.md)).
- Liquid Glass on the pill and its card: #587. The drag: #578. Live text for meetings: #267.
- A click on the card, and any button in it.
- A greyed-out state of either switch, and the texts "Needs Transcribe while you talk" and "Not available for this model": asked and not taken ([Q23](questions.md), [Q24](questions.md)).
- Any other row that Settings greys out today: only the two switches change.

## Risk

Tier: **high**, by the table of `.claude/skills/factory-review/risk.md`. The tier is the highest row that matches.

- **Stored data (high):** matches. The job adds the `setting` table key `pill_live_text`. It adds only: no migration, no renamed or retyped key (AC17, AC18). #518 (`voice_live`) and #581 (`pill_style`) were set high by the same row.
- **IPC (medium):** matches. The command `pill_look_set` takes one more argument, and the look that `pill_look_get` returns and `pill-look` sends gets the field `live_text`. The pill page becomes a consumer of `dictation-lines`, whose name and payload stay.
- **Shared frontend state (medium):** matches. `src/lib/pillState.ts` (`Look`, `Shown`) is used by the pill route and the Settings route.
- **Concurrency (high):** no match. The Dictation session, the chunks code and every lock, thread and channel stay as they are (AC18).
- **Low:** hiding "Transcribe while you talk" for a model that can't do it (Q24) changes one row's markup in `src/routes/settings/+page.svelte`. It saves nothing and reads no new value (AC25).
- **Names a build looks up, Agent sandbox, User data loss, Permissions & signing, Background work, Browser extension:** no match.

The foreman's first read was medium. The Stored data row is the difference. The review sets the tier from the real diff, and a high-risk change waits for `/factory approve 579`.

## Assumptions

A1 to A6 are the ones the foreman asked to settle. A7 to A12 are the foreman's, said to the owner and not corrected. A13 to A16 were made while writing. A17 to A20 are the spec review's (cycle 1), A21 is cycle 2's and A22 is cycle 4's. The first proof run found A15 and A18 wrong as they were written; both are rewritten here ([Q28](questions.md), [Q29](questions.md), `proof.md`).

- A1: The cut to the last two rows can be drawn in WKWebView with CSS only: a box two rows high with `overflow: hidden`, its text aligned to the bottom (a flex column with `justify-content: flex-end` and one child that doesn't shrink), and the dots inline at the end of the text. probe needed: in Playwright's WebKit, a page with such a box 368 px wide at `13px/18px`, a text of four rows ending in an inline-flex of three 4 px dots; print the box's height (36), and the rects of the first word, the last word and the dots against the box's rect. Repeat with one word of 200 letters and `overflow-wrap: anywhere`: print the box's height (36) and the rects of the word's first letter, its last letter and the dots against the box's rect.
- A2: Three lines of two rows each in Waveform make a pill 170 points high: 44 (the row) + 12 (the card's padding) + 3 × 36 (the lines, at an 18 px line height) + 2 × 3 (the gaps). The inline dots add no height to a line's last row. The numbers are in `src/lib/Pill.svelte:133`, `src/lib/Pill.svelte:135` and the prototype's `.lines` rule; the drawn height is not proved. probe needed: the probe of A1 also prints the height of a column of three such boxes with a 3 px gap and 12 px of top padding (126), with and without the dots.
- A3: The switch is applied in the pill page. The look that `pill_look_get` returns and `pill-look` sends gets a field, and Rust keeps sending every lines event, so the Dictation session doesn't change. settled: `src-tauri/src/lib.rs:518`, `src-tauri/src/lib.rs:530`, `src/routes/pill/+page.svelte:144`, `src/routes/pill/+page.svelte:187`
- A4: `PillLook.svelte` can get the value of "Transcribe while you talk" as a prop from the Settings page, which holds it in `voice` and updates it on a save, so the row follows a change with no reload. Whether the voice typing model can transcribe while you talk is `sttPick?.live` on the same page. settled: `src/routes/settings/+page.svelte:67`, `src/routes/settings/+page.svelte:119`, `src/routes/settings/+page.svelte:153`, `src/routes/settings/+page.svelte:302`
- A5: During the tail the pill shows Writing: Rust shows it at the stop. Rust sends no lines event after the stop, because it checks the recording slot under its lock before each send. A stop with under 0.25 s of audio has no tail and no Writing, and its pill leaves Listening on the next `dictation` event. The page drops a late lines event in either case (AC6). settled: `src-tauri/src/session.rs:745`, `src-tauri/src/session.rs:1046`
- A6: `main` has no reader of Reduce Motion in the pill: #586 isn't built. A CSS `@media (prefers-reduced-motion: reduce)` rule is enough for the dots, follows a change live, and is how the app already stops another row of dots. The Playwright config runs every test with Reduce Motion on unless a test says otherwise. settled: `src/lib/AskPanel.svelte:214`, `playwright.config.ts:15`
- A7: The card takes no click: a dictation pill reports no click rect while it shows Listening, and that code doesn't change. settled: `src/routes/pill/+page.svelte:209`
- A8: A new dictation has a new id, sent in its `listening` payload, and Rust shows Listening in one place only, so a second `listening` with the same id doesn't happen. settled: `src-tauri/src/pill.rs:474`, `src-tauri/src/session.rs:672`
- A9: After a chunk failure Rust sends no more lines for that dictation and nothing tells the page to clear them, so the last lines, and the dots if the last event had `more` true, stay until the release. settled: `src-tauri/src/session.rs:1040`
- A10: The lines event carries the dictation's id, so the page can compare it with the id of the `listening` it shows. The `listening` type on the page has no `id` field yet. settled: `src-tauri/src/pill.rs:485`, `src/lib/pillState.ts:10`
- A11: The Listening row of the last 30 s is a `listening` state like the others, so it keeps its card. settled: `src/lib/pillState.ts:93`
- A12: A dictation state wins over every meeting state in what the pill shows, so a dictation during a meeting shows its card. settled: `src/lib/pillState.ts:58`
- A13: When the pill page can't read the look at its start, it keeps the default look (Capsule, Bottom centre). The read fails silently and is not tried again, so the page must know on its own that no look has arrived: it draws no card until one does (AC23, Q18). settled: `src/routes/pill/+page.svelte:13`, `src/routes/pill/+page.svelte:144`
- A14: When the row alone is wider than 400 points, the pill keeps the row's width and the lines are a 400-point block in its centre, as the prototype's shell centres its card. settled: `src/routes/prototype-pill/+page.svelte:446` and `:465` on `origin/prototype/pill-motion`
- A15: The existing pill tests, which read the pill's box from `.spot.on .hud` and the preview's from `.stage .hud`, keep passing when `.hud` stays the pill's outer box and the row becomes an element inside it with the class `strip`. The class can't be `row`: the Settings page's global rule `.prefs .row` (`design/tokens.css:301`) styles it in the preview, which made the preview 60 px wider than the pill and failed `tests/pill-settings.spec.ts:57` in the first proof run ([Q28](questions.md)). probe needed: `pnpm test:ui` on every existing pill spec (`tests/pill.spec.ts`, `tests/pill-states.spec.ts`, `tests/pill-window.spec.ts`, `tests/pill-settings.spec.ts`, `tests/pill-buttons.spec.ts`, `tests/pill-glass-contrast.spec.ts`) after step 2 of `design.md`, with the inner element's class `strip`.
- A16: An id of a dictation (its start time in unix ms) is a whole number below 2^53, so the page compares the two ids as numbers with `===`. settled: `src-tauri/src/session.rs:672`
- A17: A change of the emulated Reduce Motion reaches a page that is already open in Playwright's WebKit, so a rule under `@media (prefers-reduced-motion: reduce)` applies and stops applying with no reload (AC9). Every `emulateMedia` call in today's tests runs before the page loads (`tests/pill-fixture.ts:27`). probe needed: on an open page with such a rule, call `page.emulateMedia({ reducedMotion: "no-preference" })` and then `{ reducedMotion: "reduce" }`, and print the element's computed `animation-name` after each call.
- A18: In Capsule the row of a menu dictation ("Press … again to paste", `hold: false`) with the fixture's longest Shortcut (`LCtrl+RAlt+LShift+Space`) is wider than 400 points and no wider than 480, so AC3 reaches the case of a row wider than the card. The row of a held dictation ("Release … to paste") with the same Shortcut is not: the first proof run measured 389 points for it and 412 for the menu row ([Q29](questions.md)). probe needed: `openPill` in Capsule, play the row "Listening, menu" of `rows({ worst: true })` and print the pill's width.
- A19: The Settings page reads the look once, in its load, and builds `PillLook` again from that copy each time Listen opens, so without a new step a saved look is lost on the page until a reload (AC22). The page already keeps `voice` as a value its saves update. settled: `src/routes/settings/+page.ts:33`, `src/routes/settings/+page.svelte:67`, `src/routes/settings/+page.svelte:302`, `src/lib/PillLook.svelte:8`
- A20: Two existing tests read the arguments of `pill_look_set` and change with the new argument: `tests/pill-settings.spec.ts:38` compares them with `toEqual`, and `tests/commands.node-test.mjs:354` lists the call of `PillLook.svelte` as one it can't read. A page argument `liveText` reaches the Rust argument `live_text`. settled: `tests/pill-settings.spec.ts:38`, `tests/commands.node-test.mjs:354`, `tests/commands.node-test.mjs:386`, `tests/commands.node-test.mjs:23`
- A21: One existing test asserts the greyed-out "Transcribe while you talk" that Q24 removes: `tests/voice.spec.ts:787`, in its three cases of lines 818 to 833 (`toBeDisabled`, the saved value shown, "Not available for this model"). No other test and no other source line reads that text or the switch's `disabled`. The row is drawn in one place, under `voice?.on`, with `can = !!pick?.live`. settled: `tests/voice.spec.ts:826`, `tests/voice.spec.ts:830`, `src/routes/settings/+page.svelte:331`, `src/routes/settings/+page.svelte:336`
- A22: No global rule styles a class name the pill adds (`strip`, `card`, `carded`, `below`, `old`, `dots`), on the pill page or in the Settings preview. The app has one global stylesheet, and it has no rule for any of them; the one it has for `row` is why the inner element is not named `row` (A15). settled: `src/routes/+layout.svelte:2`, `design/tokens.css:301`
