# Spec review

## Cycle 5 (focused, then full)

Cycle 4 found gaps, so this cycle starts focused. The pack has no change since the commit of cycle 4 (`d466a83d`), so the focused check ran on what that commit itself changed: the text Q30 put into `spec.md` (AC3, A15, A18, A22, *What changes*), `design.md` (the markup, the CSS, *Selectors the tests use*, step 2, the checks) and `context.md` for Q28 and Q29. It found no gap, and the full check followed in the same run.

### Goal, in my words

- **Goal:** While a dictation records, the person who dictates can read in the pill the last three pieces of what Myna has heard so far, before they stop. A switch in the pill's settings turns that off: Myna still transcribes during the dictation, and the pill stays the one row it is today. A switch that can do nothing is not in Settings at all: the new one, and "Transcribe while you talk" for a model that can't do it.
- **Problem:** Since #518 Myna sends the last three chunk texts to the pill page while you talk, and the page draws none of them, so nobody can read what Myna heard before the release. Someone who wants the faster paste and a pill that keeps its size has no setting for that. And a switch that can't be used is shown greyed out.
- **Not asked:** any motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), VoiceOver reading the lines, a card or a taller stage in the Settings preview, any change to what Myna transcribes or pastes, any other greyed-out row of Settings.
- **Unsure:** nothing. Each point the three files could leave open names its answer (Q3, Q5, Q18, Q23, Q24, Q28, Q29).

Differences from `questions.md` Q1: none. Q1 says "while I hold the Shortcut"; `spec.md` (*When there is no card*) also covers a menu dictation and a dictation during a meeting, which `context.md` puts under "the hold". The hidden switches are not in Q1: the owner added them in Q23 and Q24.

### Gaps

No gaps.

The focused check, against the code and `proof.md`:

- AC3's Capsule payload (`hold: false`, the longest Shortcut, `id: 7`) is the fixture's row "Listening, menu" (`tests/pill-fixture.ts:117` and `:132`), which the proof measured at 412 points: over 400 and under 480. AC1, AC2 and AC24 keep the default Shortcut, whose row is under 400 points, so "the pill is 400 points wide" holds there.
- `design/tokens.css` is the one global stylesheet (`src/routes/+layout.svelte:2`) and has no rule for `strip`, `card`, `carded`, `below`, `old` or `dots`, and no bare `p` or `i` rule. No `:global(…)` rule of a component names one of them. A22 holds.
- `design.md` names `.strip` in each place it named `.row`, and no criterion names a selector.

The full check: the 13 checks hold. Each *Must never happen* item and the stored `pill_live_text` were tried against the code again (`src-tauri/src/pill.rs:21` to `:40`, `src-tauri/src/lib.rs:518` to `:535`, `src-tauri/src/storage.rs:136` and `:151`, `src/routes/pill/+page.svelte`, `src/lib/Pill.svelte`, `src/lib/PillLook.svelte`, `src/routes/settings/+page.svelte:302` and `:331`), and each likely way names its criterion. The line references of `context.md` and of A3 to A22 point where they say. *Summary*'s counts match the tables (25 criteria: 22 Playwright tests, 1 Rust test, 1 reading, 1 screenshot). `## Open` is empty.

### Notes for the builder

- Two more spec files load the pill page and read `.spot.on .hud`: `tests/meeting.spec.ts` (line 231 on, and the frame test at line 657) and `tests/calls.spec.ts` (line 204, the pill's box inside the window and no wider than 480 points). A15's probe, step 2 and the checks of `design.md` name only the six `tests/pill*.spec.ts` files. Run these two as well after step 2 and before you report: the gate runs every UI test, so a break there would otherwise show only at the gate. They read the pill's text, its count and its outer box, which `tests/pill-states.spec.ts` reads too and the proof's second run passed, so a break is not expected and this is not a gap.
- AC1's "the trace's space runs from the badge to the time" has no number. Today's `.grow` has `margin-left: 8px` and the time slot has 8 points of padding (`src/lib/Pill.svelte:177` and `:124`): the space with a card keeps those two distances and is wider than with no card.
- AC10's "under an element with `aria-hidden="true"`" includes the card's own element: `design.md` puts the attribute on `.card`. The tests read the accessibility tree with `ariaSnapshot()` (`tests/pill-fixture.ts:82`), which Playwright 1.64 has.
- `tests/select-menu.spec.ts:8` and `tests/tauri.ts:26` fake a look with no `live_text`. Both read as on and need no change.
- A1, A2 and A17 keep `probe needed` in `spec.md`; `proof.md` (run 1) shows all three hold. A15 and A18 are the two the next proof run checks as rewritten.
- The notes of cycles 1 to 4 hold, with `.row` read as `.strip`.

## Cycle 4 (full)

Cycle 3 found no gap, so this cycle is full. Since then the proof ran (`proof.md`) and the owner answered Q27, Q28 and Q29. 4 gaps, all fixed in Q30. Nothing is open.

### Goal, in my words

- **Goal:** While a dictation records, the person who dictates can read in the pill the last three pieces of what Myna has heard so far, before they stop. A switch in the pill's settings turns that off: Myna still transcribes during the dictation, and the pill stays the one row it is today. A switch that can do nothing is not in Settings at all: the new one, and "Transcribe while you talk" for a model that can't do it.
- **Problem:** Since #518 Myna sends the last three chunk texts to the pill page while you talk, and the page draws none of them, so nobody can read what Myna heard before the release. Someone who wants the faster paste and a pill that keeps its size has no setting for that. And a switch that can't be used is shown greyed out.
- **Not asked:** any motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), VoiceOver reading the lines, a card or a taller stage in the Settings preview, any change to what Myna transcribes or pastes, any other greyed-out row of Settings.
- **Unsure:** nothing. The three files name an answer for each point they could leave open (Q3, Q5, Q18, Q23, Q24).

Differences from `questions.md` Q1: none. Q1 says "while I hold the Shortcut"; `spec.md` (*When there is no card*) also covers a menu dictation and a dictation during a meeting, which `context.md` puts under "the hold". The hidden switches are not in Q1: the owner added them in Q23 and Q24.

### Gaps

- Check 3 and check 9 (consistent, design), Q28 against the pack: `design.md` still moved the slots into `.row` (the markup, the CSS, *Selectors the tests use*, step 2), which `proof.md` shows the Settings rule `.prefs .row` styles in the preview, so `tests/pill-settings.spec.ts:57` fails. A15 still said the restructure passes as written. Fixed in Q30 (the class is `strip`).
- Check 1 and check 3 (testable, consistent), Q29 against the pack: AC3's Capsule case used the default dictation (`hold: true`), whose row is 389 points wide with the longest Shortcut, so "the pill is wider than 400 points" could not pass. A18 still named the row "Listening, hold". Fixed in Q30 (AC3 sends `hold: false` with `id: 7`; A18 names "Listening, menu").
- Step 3, an assumption nobody listed: the class names the pill adds (`card`, `dots`, `old`, `carded`, `below`, and the row's new one) are styled by no global rule. A15 failed on exactly this for `row`. The code settles it: `design/tokens.css` is the one global stylesheet and has no rule for them. Fixed in Q30 (A22, settled).
- Check 3, the existing tests: A15's probe named three pill specs and step 2 of `design.md` four, but six existing specs read `.spot.on .hud` or `.stage .hud`; `tests/pill-buttons.spec.ts` and `tests/pill-glass-contrast.spec.ts` were in neither list. Fixed in Q30.

The other checks hold. Each *Must never happen* item and the stored `pill_live_text` were tried against the code again (`src-tauri/src/pill.rs:21` to `:40`, `src-tauri/src/lib.rs:518` to `:535`, `src/routes/pill/+page.svelte`, `src/lib/PillLook.svelte`, `src/routes/settings/+page.svelte:302` and `:331`), and each likely way names its criterion. The line references of `context.md` and of A3 to A21 still point where they say.

### Notes for the builder

- AC3's Capsule case can't use the fixture's row as it is: `listen` in `tests/pill-fixture.ts:117` sends no `id`. Send the payload AC3 gives.
- The two older lines are `rgba(245, 245, 247, 0.42)` on the pill's fill, the prototype's colour (Q8, AC4). Over a white desktop that is about 2.7:1, under the 3:1 that `tests/pill-glass-contrast.spec.ts` holds the pill's grey words to. That spec sends no lines event, so it doesn't see the card, and no criterion sets a contrast for a dim line. Keep the prototype's colour, and don't add the card to that spec. The owner sees the colour in AC19's screenshots.
- `.hud` gets `overflow: hidden` in step 2. `proof.md` (A15, second run) shows the existing specs pass with it; if a focus ring or a button's hover is cut at the pill's edge in the dev build, say so in the report and don't drop the rule, since the card's corners need it.
- The notes of cycles 1 to 3 hold, with `.row` read as `.strip`.

## Cycle 3 (focused, then full)

### Goal, in my words

- **Goal:** While a dictation records, the person who dictates can read in the pill the last three pieces of what Myna heard, before they stop. They can turn that off with a switch in the pill's settings and keep the faster paste: Myna still transcribes during the dictation, and the pill stays as it is today. A switch that can do nothing is not shown at all, the new one and "Transcribe while you talk".
- **Problem:** Since #518 Myna transcribes while you talk and sends the last three chunk texts to the pill page, which draws none of them, so nobody can read what Myna heard before the release. There is no way to keep the faster paste with a pill that keeps its size. And a switch that can't be used is shown greyed out today.
- **Not asked:** any motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), VoiceOver reading the lines, a card in the Settings preview, any change to what Myna transcribes or pastes, any other greyed-out row of Settings.
- **Unsure:** nothing. Each point the three files could leave open names its answer (Q3, Q5, Q18, Q23, Q24).

Differences from `questions.md` Q1: none. Q1 says "while I hold the Shortcut"; the pack also covers a locked and a menu dictation, which its glossary puts under "the hold". The rule that a switch which can do nothing is hidden is not in Q1: the owner added it in Q23 and Q24.

The pack has no change since the commit of cycle 2 (`c334d31d`), so the focused check ran on what that commit itself changed: the text Q26 put into `spec.md`, `design.md` and `context.md` for Q23 to Q25. It found no gap, and the full check followed in the same run: the 13 checks, each *Must never happen* item and the stored `pill_live_text` against the code, and every line reference of `context.md` and A3 to A21.

### Gaps

No gaps.

### Notes for the builder

- The docs step: `README.md` line 11 says "Every state is one row", and `docs/wiki/product/stories/04-dictation.md` line 31 says "Every state is one row of five slots". With a card, Listening is a row and a card. Bring both lines in step when you write the card's lines, so the page doesn't say two things. The decision on line 77, "built from one row of slots", still holds.
- `load` in `tests/pill-fixture.ts:32` waits for 12 `plugin:event|listen` calls before a test goes on. Register the `dictation-lines` listener in the same array as the others (`src/routes/pill/+page.svelte:151`), so it is up when `load` returns; the test writer may raise the count to 13.
- `MODELS` of `tests/voice.spec.ts` has no `live` field, and no other spec opens Settings with a model whose `live` is true. So the new row is hidden in every existing Settings test, and only the three tests under `design.md` *Existing tests that change* change.
- `PillLook`'s `look` is derived from its `initial` prop (`src/lib/PillLook.svelte:8`). When the Settings page keeps the saved look and passes it back as `initial`, `look` is derived again from it. With two saves in flight (the switch, then Style, before the first answers) the first answer would show the old Style for a moment. Give the page the look of the newest save, or skip an answer that is not the newest. This needs two presses within one IPC call, so it has no criterion.
- `set_look` is called only from `src-tauri/src/lib.rs:527`, and the other readers of `pill::look` (`session.rs:628`, `meeting_session.rs:125`, `lib.rs:1100` and `lib.rs:1913`) read only `place`. The new field needs no change in them, which keeps AC18's files untouched.
- The notes of cycles 1 and 2 hold.

## Cycle 2 (focused)

Since cycle 1 only `questions.md` changed: the owner answered Q15 to Q18, and Q23, Q24 and Q25 are new. The check ran on those answers and on what they touch: *What changes* (*The switch*), *Must never happen* 2 and 3, AC13 to AC15, AC19 to AC23, `design.md` *The switch* and *Docs*, A4, and the "Transcribe while you talk" row of #518. 7 gaps, all fixed in Q26. Nothing is open.

### Gaps

- Check 3 (consistent), Q23 against the pack: `spec.md` (*The switch*, AC15, AC20, AC21, AC19), `design.md` (*Outputs*, *The switch*, *Docs*) and `context.md` still built a greyed-out row with the descriptions "Needs Transcribe while you talk" and "Not available for this model", where the owner said the row is hidden and never greyed out. Fixed in Q26.
- Check 2 and check 9, Q24 with no criterion and no design step: nothing in the pack hid "Transcribe while you talk" for a model that can't do it, or checked that its stored value is kept. Fixed in Q26 (AC25, `design.md` *"Transcribe while you talk" (Q24)*, a failure state under *Must never happen* 3).
- Check 3, an existing test: `tests/voice.spec.ts:787` asserts the greyed-out "Transcribe while you talk" in three cases (`toBeDisabled`, "Not available for this model") and fails once Q24 is built; the file was not in `design.md` *Outputs*. Fixed in Q26 (A21, *Existing tests that change*).
- Check 10, *Must never happen* 2 with a hidden row: AC21 didn't check what a change of Style or Position saves while the row is hidden because of the model, so a save of the default over a stored off had no criterion in that state. Fixed in Q26 (AC21 checks `liveText: false`; a new failure state under item 2 names AC20 and AC21).
- Check 8 (format), stale text: *Summary* said four questions were open, and *What changes*, *Must never happen* 2, AC20, AC21, AC23, `design.md` and `context.md` named Q15 to Q18 as open or as "recommended option". Fixed in Q26.
- `AGENTS.md` *Shipping*, the wiki: `docs/wiki/product/stories/04-dictation.md` line 57 says the switch "is greyed out with "Not available for this model"", and `README.md` line 10 doesn't say when the switch shows; `design.md` *Docs* and `context.md` *Wiki pages* had no step for either. Fixed in Q26.
- Words (`context.md`, *Glossary*): "hidden" and "can transcribe while you talk" had no row, and the rows of the two switches didn't say when each shows. Fixed in Q26.

### Notes for the builder

- One expression decides whether the pill's row shows, `(voice.live ?? true) && !!sttPick?.live`, and the same `!!pick?.live` decides the "Transcribe while you talk" row. Both are already reactive on the Settings page (`voice` and `sttActive` are updated by a save and a pick), so the rows follow a change with no reload and no new state.
- The helper `open` of `tests/pill-settings.spec.ts:5` fakes `models_list: () => []`, so the new row is hidden in every existing test of that file. That is what keeps `the pill's rows each take one line` and the preview tests as they are. AC13 to AC15, AC20 and AC22 need a model list with a picked model whose `live` is true; `models(live, active)` in `tests/voice.spec.ts:789` builds one, and `models(true, null)` is "no model picked" for AC21 and AC25.
- Render nothing for a hidden row: not a `disabled` input, not `hidden`, not `display: none`. AC15, AC21 and AC25 look for the switch by role and for the text, and expect neither.
- AC25's "`voice_set` was not called" is how the test reads "the stored value is kept": the page has nothing else that writes `voice_live`.
- The note of cycle 1 that said the new row "is greyed out" under `models_list: () => []` now reads "is hidden"; its other notes hold.
- `docs/factory/518-transcribe-while-you-talk-cut/` is the record of #518 and stays as it is. The wiki page is the place that changes.

## Cycle 1 (full)

Four lens reviews (break, code, states, format), merged. 16 gaps: 14 fixed, 2 asked (Q17 blocking, Q18 non-blocking). Three gaps were found by more than one lens.

### Goal, in my words

- **Goal:** While a dictation records, the person who dictates can read in the pill the last three pieces of what Myna heard, before they stop. A switch in the pill's settings turns this off: Myna then still transcribes during the dictation, and the pill stays as it is today.
- **Problem:** Since #518 Myna transcribes while you talk and sends the last three chunk texts to the pill page, which draws none of them. And there is no way to keep the faster paste with a pill that keeps its size.
- **Not asked:** any motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), VoiceOver reading the lines, a card in the Settings preview, any change to what Myna transcribes or pastes.
- **Unsure:** what the greyed-out switch shows, its stored value or off (Q15, open, non-blocking); whether a model that can't transcribe while you talk greys the row out too (Q16, open, non-blocking).

Differences from `questions.md` Q1: none. Q1 says "while I hold the Shortcut"; the pack also covers a locked and a menu dictation, which its glossary puts under "the hold" and #518 sends lines for.

### Gaps

- Check 10 and check 3, *Must never happen* 2 breaks with no fault: the Settings page reads the look once (`src/routes/settings/+page.ts:33`) and builds `PillLook` again from that copy, so after switching the live text off, a visit to Understand and back shows it on, and the next change of Style stores on. No criterion and no design step. Fixed in Q19 (AC22, A19, `design.md` *One source*). [break] [code]
- Check 11 (one source): `pill_live_text` is in four places and `design.md` named no single point where a change takes effect and no order of the writes. Fixed in Q19 (`design.md`, *One source*). [break]
- Check 10, check 8 and check 2, *Must never happen* 2 after one fault: a failed `pill_look_get` at the pill page's start leaves the default look, card on, with the switch stored off; the item said "Accepted; no criterion" with no answer of the owner behind it. Asked in Q18 (non-blocking; the pack follows the recommended option, no card: AC23). [break] [format] [states]
- Assumption not listed: AC9 needs a change of the emulated Reduce Motion to reach an open page in Playwright's WebKit. Fixed in Q21 (A17, probe needed). [break]
- Check 3, an existing test: `tests/pill-settings.spec.ts:38` compares the arguments of `pill_look_set` with `toEqual` and fails with the new argument; AC13 didn't name the argument. Fixed in Q20. [code]
- Check 3, an existing test: `tests/commands.node-test.mjs:354` lists `PillLook.svelte`'s call in `UNREAD`, and line 386 fails when the call becomes readable; the file was not in `design.md` *Outputs*. Fixed in Q20. [code]
- Check 9 and check 2, the greyed-out row's description: "Needs Transcribe while you talk" is wrong when that switch is on and the row is greyed out because of the model, no picked model or a model list that didn't load. Fixed in Q21 (AC21 and `design.md` carry "Not available for this model"; Q16's option (a) now names the text, and Q16 stays open and non-blocking). [code] [states]
- Check 5 (sized): 19 criteria, now 24, in two groups, and no `Split into` entry. Asked in Q17 (blocking). [format]
- Check 1 (AC5): the one-word line can't have its first word outside the box and its last word inside. Fixed in Q21. [format]
- Check 1 (AC8): "a lines event that … follows a close" allowed two readings. Fixed in Q21: the three events are named. [format]
- Check 1 (AC15): three outcomes under one test name, two of them on open questions. Fixed in Q21: AC15 (Q13), AC20 (Q15), AC21 (Q16). [format]
- Check 1 (AC3): the promise of a 400-point block of lines in the centre of a wider pill was not checked, nor that the case is reached. Fixed in Q21 (AC3, and A18, probe needed). [format]
- Check 8 and words (`context.md`, *Glossary*): "badge", "trace", "Settings preview" and "stage" had no row. Fixed in Q22. [format] [states]
- Check 8 (`questions.md`, Q11): "Nothing new is stored" stood beside Q14's new key with no tag. Fixed in Q22: ` [superseded by Q14]`. [format]
- Words (`spec.md`, *When there is no card*): "a locked dictation's last 30 s" named the wrong dictation; only a menu dictation has a time limit. Fixed in Q22. [states]
- Check 2, two states *What changes* promises with no criterion: the card in the row of the last 30 s, and the card of a dictation that starts while a meeting's Recording pill shows, with `hits: []`. Fixed in Q22 (AC24). [states]

### Notes for the builder

- The helper `open` of `tests/pill-settings.spec.ts:5` fakes `models_list: () => []`, so `sttPick` is undefined and the new row is greyed out in every existing test of that file. AC13 to AC15, AC20 and AC22 need a fake with a voice typing model whose `live` is true, as `tests/voice.spec.ts:789` builds one.
- For AC23, `openPill` puts `o.more` after its own `pill_look_get` (`tests/pill-fixture.ts:28`), so a `pill_look_get` that throws can be passed there.
- A fake look with no `live_text` must still send a boolean `liveText` to `pill_look_set` on a change of Style (`look.live_text !== false`), or the call lacks a required argument.
- AC13 and AC14 read the arguments of `pill_look_set`. The page's argument is `liveText`; `PillLook.svelte` today passes the whole look object (`src/lib/PillLook.svelte:18`), whose field would be `live_text`.
- The page keeps `dict` as the last `listening` payload after `idle` (`src/routes/pill/+page.svelte:156`), and `draw` keeps the last state while the pill fades. Decide the card from `cur`, as `design.md` says, never from `dict` or `draw`: otherwise a late lines event draws a card on a pill that is going (AC6).
- AC7's "the pill has the height of the row" after `idle` can't be read from `.spot.on .hud`: the spot is no longer `.on`. Read `.hud`.
- The doc comment of `pill::lines` (`src-tauri/src/pill.rs:478`, "which doesn't draw them yet") and the header comment of `src/lib/Pill.svelte:1` ("one row of five slots") go stale with this job.
- The existing look tests in `src-tauri/src/pill.rs` (lines 569, 589, 628) compare with `Look { … }` literals: each gets `live_text: true`, the missing-row default, so what they assert stays the same.
- All line references of A3 to A16 match the code on this branch.
- Q8 to Q11 end their answers with `(from #576)`, as the packs of #577 and #581 do, where `formats/questions.md` names only `(user)` and `(enrich)`. Left as it is.
