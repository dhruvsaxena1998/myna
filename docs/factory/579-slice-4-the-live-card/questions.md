## Open

### Q15: What does the greyed-out switch show?

**Blocking:** no — a small UI detail of one Settings row, and a later change is one line.

**Impact:** the greyed-out row reads a little differently from what the owner pictured — the user — normal use — one line in `PillLook.svelte`.

While "Transcribe while you talk" is off, "Show your words as you talk" can't be switched on (Q13). The answer doesn't say what the greyed-out switch shows, or what its description says.

- (a) It shows off, and the stored value is kept: when "Transcribe while you talk" goes on again, the switch shows what was stored. Description: "Needs Transcribe while you talk". With the switch usable: "Shows the last lines in the pill while you hold the keys."
- (b) It shows its stored value, greyed out, as "Transcribe while you talk" does for a model that can't do it (#518, Q33).

Recommendation: (a). The owner's words were "we can't even switch on the new switch", which reads as a switch that is off. The spec's AC15 and `design.md` follow (a).

### Q16: A speech model that can't transcribe while you talk: is the new row greyed out too?

**Blocking:** no — a small UI detail; the pill draws no card in this case whatever the row shows.

**Impact:** with another voice typing model, the row looks usable and does nothing — the user — normal use — one expression in the Settings page.

With a voice typing model other than Parakeet TDT v3 (GGUF), "Transcribe while you talk" is greyed out and keeps its stored value, which may be on. No lines are sent then.

- (a) Greyed out too: the row can be used only when "Transcribe while you talk" is on and the model can do it.
- (b) Greyed out only when the stored "Transcribe while you talk" is off.

Recommendation: (a). The row should look usable only when it does something. AC15 and `design.md` follow (a).

## Answered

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

### Q11: Stored data

**Answer:** Nothing new is stored. The `pill_style` and `pill_place` keys keep their names and values, and there is no database change. (from #576)

### Q12: A switch for the live text in the pill

**Answer:** A new switch in Settings turns the live text in the pill on or off. With it off and "Transcribe while you talk" on, Myna still transcribes during the hold and the pill never grows a card, as today. The switch changes only what the pill draws. (user)

Added by the owner in the first round: some people want the faster paste and no growing pill.

### Q6: Does VoiceOver read the lines?

**Answer:** No. The card is hidden from VoiceOver, as the clock and the trace are (#517, *Accessibility*). Recommendation taken. (user)

The owner asked why VoiceOver came up at all; the foreman read that as "nothing new for VoiceOver here". The options were (a) not read, and (b) each new line announced.

### Q13: The new switch: on or off by default?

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
