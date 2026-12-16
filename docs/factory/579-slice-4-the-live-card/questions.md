## Open

### Q1: The goal, in my words

**Blocking:** yes — the spec is written from the confirmed goal.

**Impact:** the spec builds the wrong thing — the owner — normal use — a new spec.

While I hold the Shortcut with "Transcribe while you talk" on, the pill grows a card that shows the last three chunks of my words, so I can read what Myna heard before I release. The card sits above the row, or below it at a top Position. With lines the card is 400 points wide, the row stretches to that width, the time sits at the right edge, and Waveform's trace fills the row. The newest line is bright and older lines are dim. Three dots end the last line while more text is coming. The page draws the `dictation-lines` event of #518 only when its id is the id of the dictation the pill shows.

The problem: #518 sends the lines and the pill draws none of them.

Out: the chunks and the lines event (#518, done), the springs of the row's slots (#586), the drag (#578), Liquid Glass (#587), live text for meetings (#267).

### Q2: Does this slice build the card's motion, with #586 still open?

**Blocking:** yes — it decides whether the card moves at all in this slice, and two of the issue's criteria.

**Impact:** the card jumps open and shut, or this slice builds motion that #586 then has to fit — the user — normal use — a change to one component.

#586 (the springs, the cross-fade, Reduce Motion followed live) is not built, so on `main` every state change is instant. The issue asks for a card that "grows", and for Reduce Motion to turn its motion and the dots off.

- (a) This slice gives the card its own spring (the prototype's stiffness 0.11 and damping 0.86) on its height and width and on the row's stretch, the line's fade-in, and the dots. It reads Reduce Motion live for these. The row's slots stay instant until #586.
- (b) The card opens and closes at once, as every state change does today. Only the dots move, and Reduce Motion stops them. #586 adds the card's spring.
- (c) Build #586 first, then this slice.

Recommendation: (a). It is what the issue's criteria describe, it is one spring on one element, and #586 keeps the slots.

### Q3: A line longer than two rows: its first two rows, or its last two?

**Blocking:** yes — it changes which words the user reads.

**Impact:** a long chunk shows its start and hides its newest words and the dots — the user — normal use — a change to one style rule and its test.

The issue and #517 say each line is "cut to its last two rows". The prototype cuts to the first two rows and ends them in "…" (`-webkit-line-clamp: 2`), which also cuts the three dots off a long last line. The prototype's sample lines are all two rows or shorter, so it never showed this case.

- (a) The last two rows: the end of the chunk shows, its start is cut with no "…", and the dots always show.
- (b) The first two rows, ending in "…", as the prototype's code does. The dots don't show after a long last line.

Recommendation: (a). The issue says it twice, and the prototype never drew a long line, so nothing approved by eye is lost.

### Q4: When does the card close?

**Blocking:** no — the prototype plays it this way.

**Impact:** the lines go at the release, while Myna still writes — the user — normal use — one condition.

- (a) When the pill leaves Listening (the release, Esc, an error): the card closes and its lines are dropped. The prototype plays it so.
- (b) The lines stay through Writing and close at Added.

Recommendation: (a).

### Q5: Speech is heard and no text is back yet (`lines` empty, `more` true): a card?

**Blocking:** no — a small detail of the first second.

**Impact:** the pill shows a card with only dots before the first words — the user — normal use — one condition.

- (a) No card until the first text. The prototype has no card without a line.
- (b) A card that holds only the three dots.

Recommendation: (a).

### Q6: Does VoiceOver read the lines?

**Blocking:** no — #517 already keeps everything but the state's words silent.

**Impact:** VoiceOver talks over the user's own dictation — the user — normal use — one attribute.

- (a) No. The card is hidden from VoiceOver, as the clock and the trace are (#517, *Accessibility*).
- (b) Yes, each new line is announced.

Recommendation: (a).

### Q7: Does the Settings preview's stage grow to 200 px in this slice?

**Blocking:** no — the preview draws Listening only, with no card.

**Impact:** the preview's stage is taller with nothing in the new space — the user — normal use — one number.

#517 grows the stage to 200 px "so the card fits", and #581 left that to this slice. The preview shows no lines.

- (a) Leave the stage as it is. The preview draws no card, so it needs no room for one.
- (b) Grow it to 200 px now.

Recommendation: (a).

## Answered

### Q8: The design to build is the approved prototype

**Answer:** The card is built as the prototype draws it: branch `prototype/pill-motion`, route `/prototype-pill`. Where the prototype and an issue disagree, the prototype wins and the slice records the difference. (from #576)

### Q9: The pill's fill

**Answer:** The card has the row's flat fill, with no Liquid Glass, no CSS blur behind it and no shadow. The page sends no glass rect until #587. (from #576)

### Q10: The window and the Position

**Answer:** The window stays 480 × 170 points plus its margin and never resizes; the three-line card in Waveform is the size it was made for. At a bottom Position the pill sits against the bottom edge and the card grows up; at a top Position it grows down. At the right Positions the right edge stays and the pill grows left. (from #576, built in #577)

### Q11: Stored data

**Answer:** Nothing new is stored. The `pill_style` and `pill_place` keys keep their names and values, and there is no database change. (from #576)
