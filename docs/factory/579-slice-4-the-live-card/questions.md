## Open

## Answered

### Q30: The pack carries Q28 and Q29

**Answer:** `spec.md`, `design.md` and `context.md` now say what Q28 and Q29 say. The row's element inside `.hud` has the class `strip`: `design.md` (the markup, the CSS, *Selectors the tests use*, step 2) and A15 name it, and the new A22 records that no global rule styles a class the pill adds. AC3's Capsule case sends the `listening` of a menu dictation (`hold: false`) with the longest Shortcut and `id: 7`, and A18 names the row "Listening, menu". A15's probe and step 2 of `design.md` run every existing pill spec. (enrich)

After the owner's answers only `questions.md` and `proof.md` had changed, so the design still built `.row`, the tests would have read `.hud .row`, and AC3 still reached its Capsule case with the default dictation (`hold: true`), whose row is 389 points wide.

- The name `strip` is the one the proof's second run passed with (`proof.md`, A15: 65 passed). The frozen tests read the row by this selector, so the design names it and doesn't leave it to the builder.
- With `.row` the preview was 60 px wider than the pill (`proof.md`: 385.2 against 325 in Capsule). Q28's note says "taller"; the width is what the probe measured.
- AC3 gives the payload and not only the row's name, because the fixture's `listen` helper sends no `id` (`tests/pill-fixture.ts:117`), and a `listening` with no id never matches a lines event.
- A15's probe named three specs and step 2 named four. `tests/pill-buttons.spec.ts` and `tests/pill-glass-contrast.spec.ts` read `.spot.on .hud` too, so both lists now name all six existing pill specs.
- A1, A2 and A17 held and keep their lines. A15 and A18 stay `probe needed` with their new text: the next proof run checks them as written now.

### Q26: The pack carries Q23 to Q25

**Answer:** `spec.md`, `design.md` and `context.md` now say what Q23, Q24 and Q25 say. The pill's switch is hidden and never greyed out: AC15, AC20 and AC21 are rewritten, with their ids kept, and each checks that a save from a hidden row sends the stored value. "Transcribe while you talk" is hidden for a model that can't do it: the new AC25, a design step, and the existing test `tests/voice.spec.ts:787`, which becomes AC25's test (A21). AC19's fifth screenshot shows the row hidden. The wiki and `README.md` steps name both switches. No text names Q15 to Q18 as open. (enrich)

After the owner's answers only `questions.md` had changed, so the criteria and the design still built the greyed-out row with its two extra descriptions, and nothing built Q24. The texts "Needs Transcribe while you talk" and "Not available for this model" are gone from the app. `context.md`'s glossary gets "Hidden (of a switch)" and "Can transcribe while you talk". Q14's note "The row is greyed out while "Transcribe while you talk" is off" is the foreman's and is replaced by Q23; Q14's answer, where the switch sits, stands.

### Q19: Settings keeps the look it shows in step with each save

**Answer:** After a save, the Settings page keeps the saved look, so leaving Listen and coming back with no reload shows the saved switch, Style and Position, and a later save sends them. `design.md`, *One source* names the one point where a change takes effect and the order of the writes. New: AC22, A19, a failure state under *Must never happen* 2. (enrich)

The page reads the look once in its load (`src/routes/settings/+page.ts:33`) and builds `PillLook` again from that copy each time Listen opens (`src/routes/settings/+page.svelte:302`). So: switch the live text off, open Understand, open Listen: the switch shows on, and the next change of Style stores on. That breaks *Must never happen* 2 with no fault. `spec.md` already says Settings shows the stored value, so this is a fix of the design and not a new choice.

### Q20: Two existing tests change with the new argument

**Answer:** `tests/pill-settings.spec.ts:38` gets `liveText: true` in both objects it compares, and the entry for `PillLook.svelte` leaves `UNREAD` in `tests/commands.node-test.mjs:354`. AC13 names the argument `liveText`. `design.md` has both under *Existing tests that change*. New: A20. (enrich)

### Q21: Criteria made testable

**Answer:** AC3 also checks that the Capsule pill with the longest Shortcut is wider than 400 points and that the block of lines is in its centre (A18, probe needed). AC5 gives the one-word line its own outcome. AC8 names its three events. AC15 keeps only Q13's outcome; Q15's is the new AC20 and Q16's is the new AC21, each with its own test and its description text. A17 is the probe for AC9's change of Reduce Motion on an open page. (enrich)

The ids of the other criteria stay. AC20 to AC24 are in a new table, *More states*.

### Q22: The card in the last 30 s and during a meeting, and missing words

**Answer:** AC24 checks the two states that *What changes* promised with no criterion: the card in the row of a menu dictation's last 30 s, and the card of a dictation that starts while a meeting's Recording pill shows, which takes no click. *What changes* said "a locked dictation's last 30 s": a locked dictation has no time limit, and it now says "a menu dictation's". `context.md`'s glossary gets Badge, Trace, Settings preview and Stage. Q11 is marked superseded by Q14 for the stored key. (enrich)

### Q1: The goal, in my words

**Answer:** While I hold the Shortcut with "Transcribe while you talk" and the pill's live text switch (Q12) both on, the pill grows a card that shows the last three chunks of my words, so I can read what Myna heard before I release. The card sits above the row, or below it at a top Position. With lines the card is 400 points wide, the row stretches to that width, the time sits at the right edge, and Waveform's trace fills the row. The newest line is bright and older lines are dim. Three dots end the last line while more text is coming. The page draws the `dictation-lines` event of #518 only when its id is the id of the dictation the pill shows. With the pill's switch off, Myna still transcribes during the hold and the pill stays as today. (user)

The problem: #518 sends the lines and the pill draws none of them.

Out: the chunks and the lines event (#518, done), the springs of the row's slots (#586), the drag (#578), Liquid Glass (#587), live text for meetings (#267).

### Q8: The design to build is the approved prototype

**Answer:** The card is built as the prototype draws it: branch `prototype/pill-motion`, route `/prototype-pill`. Where the prototype and an issue disagree, the prototype wins and the slice records the difference. (from #576)

### Q9: The pill's fill

**Answer:** The card has the row's flat fill, with no Liquid Glass, no CSS blur behind it and no shadow. The page sends no glass rect until #587. (from #576)

### Q10: The window and the Position

**Answer:** The window stays 480 × 170 points plus its margin and never resizes; the three-line card in Waveform is the size it was made for. At a bottom Position the pill sits against the bottom edge and the card grows up; at a top Position it grows down. At the right Positions the right edge stays and the pill grows left. (from #576, built in #577)

### Q11: Stored data [superseded by Q14]

**Answer:** Nothing new is stored. The `pill_style` and `pill_place` keys keep their names and values, and there is no database change. (from #576)

### Q12: A switch for the live text in the pill

**Answer:** A new switch in Settings turns the live text in the pill on or off. With it off and "Transcribe while you talk" on, Myna still transcribes during the hold and the pill never grows a card, as today. The switch changes only what the pill draws. (user)

Added by the owner in the first round: some people want the faster paste and no growing pill.

### Q6: Does VoiceOver read the lines?

**Answer:** No. The card is hidden from VoiceOver, as the clock and the trace are (#517, *Accessibility*). Recommendation taken. (user)

The owner asked why VoiceOver came up at all; the foreman read that as "nothing new for VoiceOver here". The options were (a) not read, and (b) each new line announced.

### Q13: The new switch: on or off by default? [superseded by Q23]

**Answer:** On by default while "Transcribe while you talk" is on. While "Transcribe while you talk" is off, the switch can't be switched on. (user)

- (a) On: the live text shows unless the user switches it off. "Transcribe while you talk" is on by default too.
- (b) Off: the pill stays as today until the user switches the live text on.

Recommendation: (a). The live text is this milestone's first goal, and the switch is there for those who don't want it.

### Q14: Where does the switch sit, and what is it called?

**Answer:** In the pill's settings, beside Style and Position, because the switch changes how the pill is drawn. (user)

The name and the key are the foreman's: "Show your words as you talk", stored as a new key `pill_live_text`. The row is greyed out while "Transcribe while you talk" is off.

- (a) In Settings, right under "Transcribe while you talk", named "Show your words in the pill", greyed out while "Transcribe while you talk" is off. Stored as a new key, `voice_live_text`.
- (b) In the pill's settings, beside Style and Position.

Recommendation: (a). It only does something while "Transcribe while you talk" is on.

### Q4: When does the card close?

**Answer:** (a) The card closes when the pill leaves Listening, and its lines are dropped. Recommendation taken. (user)

Taken by the owner's standing rule for small non-blocking details: the foreman takes the recommendation.

- (a) When the pill leaves Listening (the release, Esc, an error): the card closes and its lines are dropped. The prototype plays it so.
- (b) The lines stay through Writing and close at Added.

Recommendation: (a).

### Q5: Speech is heard and no text is back yet (`lines` empty, `more` true): a card?

**Answer:** (a) No card until the first text. Recommendation taken. (user)

Taken by the owner's standing rule for small non-blocking details: the foreman takes the recommendation.

- (a) No card until the first text. The prototype has no card without a line.
- (b) A card that holds only the three dots.

Recommendation: (a).

### Q7: Does the Settings preview's stage grow to 200 px in this slice?

**Answer:** (a) The stage stays as it is. Recommendation taken. (user)

Taken by the owner's standing rule for small non-blocking details: the foreman takes the recommendation.

#517 grows the stage to 200 px "so the card fits", and #581 left that to this slice. The preview shows no lines.

- (a) Leave the stage as it is. The preview draws no card, so it needs no room for one.
- (b) Grow it to 200 px now.

Recommendation: (a).

### Q3: A line longer than two rows: its first two rows, or its last two?

**Answer:** (a) The last two rows: the end of the chunk shows, its start is cut with no "…", and the dots always show. Recommendation taken. (user)

This differs from the prototype's code, which cuts to the first two rows.

The issue and #517 say each line is "cut to its last two rows". The prototype cuts to the first two rows and ends them in "…" (`-webkit-line-clamp: 2`), which also cuts the three dots off a long last line. The prototype's sample lines are all two rows or shorter, so it never showed this case.

- (a) The last two rows: the end of the chunk shows, its start is cut with no "…", and the dots always show.
- (b) The first two rows, ending in "…", as the prototype's code does. The dots don't show after a long last line.

Recommendation: (a). The issue says it twice, and the prototype never drew a long line, so nothing approved by eye is lost.

### Q2: Does this slice build the card's motion, with #586 still open?

**Answer:** (b) The card opens and closes at once, as every state change does today. Only the dots move, and Reduce Motion stops them. #586 adds the card's spring and the line's fade-in. (user)

The owner wants the live text showing first, and all motion in #586.

#586 (the springs, the cross-fade, Reduce Motion followed live) is not built, so on `main` every state change is instant. The issue asks for a card that "grows", and for Reduce Motion to turn its motion and the dots off.

- (a) This slice gives the card its own spring (the prototype's stiffness 0.11 and damping 0.86) on its height and width and on the row's stretch, the line's fade-in, and the dots. It reads Reduce Motion live for these. The row's slots stay instant until #586.
- (b) The card opens and closes at once, as every state change does today. Only the dots move, and Reduce Motion stops them. #586 adds the card's spring.
- (c) Build #586 first, then this slice.

Recommendation: (a). It is what the issue's criteria describe, it is one spring on one element, and #586 keeps the slots.

### Q17: Split into: the card, then the switch?

**Answer:** (b) Keep one PR. The card ships with its switch. (user)

The owner: "if it's not much we can keep it in a single" PR.

The spec has 24 criteria, more than about 15, in two groups.

- (a) Split. Child 1, the card: AC1 to AC11, AC24 and the three pill screenshots of AC19. It stores nothing, so it is medium risk (IPC, Shared frontend state). Child 2, the switch: AC12 to AC18, AC20 to AC23 and the two Settings screenshots of AC19. It is stacked on child 1 and keeps the high tier.
- (b) Keep one PR. The card ships with its switch, as the owner asked in the interview (Q12).

Recommendation: (b). The two groups are not independent: child 2 needs child 1's code, so it would be a stacked PR, and the card would ship for a while with no way to switch it off. The change stays in about seven source files.

### Q18: What does the pill draw when it can't read the look?

**Answer:** (b) No card until a look arrives. Recommendation taken. (user)

Taken by the owner's standing rule for small non-blocking details. The owner also said the pill shows "as usual" until text is transcribed.

The pill page reads the look once at its start (`pill_look_get`). When the read fails, the page keeps the default look and doesn't try again. Today that means Capsule at Bottom centre. With the new switch the default look would have the card on, also for a user who stored it off: *Must never happen* 2 says the pill never draws a card with the switch off.

- (a) The default look, card on, as the default style is drawn today. *Must never happen* 2 gets this exception in its wording.
- (b) No card until a look arrives (the read's answer, or a `pill-look` event). The pill is then the pill of today.

Recommendation: (b). It keeps the promise with no exception, and what the user gets in the fault is the pill they have today. AC23 and `design.md` follow (b).

### Q15: What does the greyed-out switch show? [superseded by Q23]

**Answer:** Neither. The row is never greyed out: it is hidden (Q23). (user)

While "Transcribe while you talk" is off, "Show your words as you talk" can't be switched on (Q13). The answer doesn't say what the greyed-out switch shows, or what its description says.

- (a) It shows off, and the stored value is kept: when "Transcribe while you talk" goes on again, the switch shows what was stored. Description: "Needs Transcribe while you talk". With the switch usable: "Shows the last lines in the pill while you hold the keys."
- (b) It shows its stored value, greyed out, as "Transcribe while you talk" does for a model that can't do it (#518, Q33).

Recommendation: (a). The owner's words were "we can't even switch on the new switch", which reads as a switch that is off. The spec's AC20 and `design.md` follow (a).

### Q16: A speech model that can't transcribe while you talk: is the new row greyed out too? [superseded by Q23]

**Answer:** Neither. The row is never greyed out: it is hidden (Q23). (user)

With a voice typing model other than Parakeet TDT v3 (GGUF), "Transcribe while you talk" is greyed out and keeps its stored value, which may be on. No lines are sent then.

- (a) Greyed out too: the row can be used only when "Transcribe while you talk" is on and the model can do it. Its description then says "Not available for this model", the text the "Transcribe while you talk" row shows in the same case. The same holds while no voice typing model is picked or the model list didn't load.
- (b) Greyed out only when the stored "Transcribe while you talk" is off.

Recommendation: (a). The row should look usable only when it does something. AC21 and `design.md` follow (a).

### Q23: The pill's switch is hidden, never greyed out

**Answer:** "Show your words as you talk" shows in the pill's settings only while "Transcribe while you talk" is on and the voice typing model can do it. Otherwise the row is not shown at all. There is no greyed-out state: when the row shows, it can be switched on or off. It is on by default, and a hidden row keeps its stored value. (user)

This replaces Q13's "can't be switched on", and Q15 and Q16, which asked what a greyed-out row shows. The owner: "no greyed out switch … it can just be enabled or disabled".

### Q24: "Transcribe while you talk" is hidden for a model that can't do it

**Answer:** The "Transcribe while you talk" switch shows only when the voice typing model can transcribe while you talk. With another model the switch is not shown, where #518 (Q33) greys it out. Its stored value is kept. This job adds it with its own acceptance criteria. (user)

The owner asked for the same rule as Q23 on the model's switch: a switch that can do nothing is not shown.

### Q25: The pill is the usual row until the first text

**Answer:** A dictation starts with the usual pill. The card shows once the first text is back, and the pill changes from the row to the card then. The motion of that change is #586's (Q2). (user)

This confirms Q5.

### Q27: Keep the spec review's fixes?

**Answer:** (a) Keep them all: Q19, Q20, Q21, Q22 and Q26. Recommendation taken. (user)

### Q28: The proof found A15 wrong: the inner row can't be named `.row`

**Answer:** The row's element inside `.hud` gets a class name that no page styles, not `.row`. A15 is rewritten to say so. Recommendation taken. (user)

Taken by the owner's standing rule for small details that only the builder notices. The probe (`proof.md`, A15): with the class `.row`, the Settings page's rule `.prefs .row` (`design/tokens.css:301`) made the preview 60 points taller and `tests/pill-settings.spec.ts:57` failed. With another class name all 65 tests of the three pill specs passed. The options were another class name, or a change to the Settings rule.

### Q29: The proof found A18 wrong: which Capsule row is wider than 400 points

**Answer:** AC3's Capsule case plays the row "Listening, menu" with the fixture's longest Shortcut, which is 412 points wide. A18 names that row. Recommendation taken. (user)

Taken by the owner's standing rule for small details that only the builder notices. The probe (`proof.md`, A18): "Listening, hold" with the longest Shortcut is 389 points wide, not over 400; "Listening, menu" is 412. The options were the menu row, or dropping the wider-than-the-card case from AC3.
