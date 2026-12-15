## Open

## Answered

### Q12: The pill's one fill, for someone who had moved Glass opacity

**Answer:** (a) One fill for everyone, `rgba(28, 28, 30, 0.765)`. Recommendation taken by the foreman: a basic non-blocking question, which the owner asked the foreman to settle itself (2026-12-15). (foreman)

Q1 says the pill draws the fill it has today with Liquid Glass off, and Q11 says Glass opacity changes only Settings. Today the stored Glass opacity sets the pill's fill also while Liquid Glass is off: the slider is disabled then, and its last value still applies (`src/routes/pill/+page.svelte:322`, `src/lib/Experimental.svelte:34`). With the slider at its default, 50, the fill is `rgba(28, 28, 30, 0.765)`, which is also the prototype's fill.

- (a) One fill for everyone: `rgba(28, 28, 30, 0.765)`. The stored Glass opacity no longer reaches the pill.
- (b) The pill keeps reading the stored Glass opacity, so the slider still changes the pill while Liquid Glass is on.

Recommendation: (a). It is what Q11 says, and it is the prototype's fill. The spec is built on (a): AC75, A15.

### Q1: The goal, in my words (slice 1b)

**Answer:** Confirmed as written. (user)

In both styles, Capsule and Waveform, every state of the pill is one row of five slots (indicator, label, detail, time, buttons), drawn as the approved prototype draws it, with line icons. The thumbs buttons are in the row, so they are always inside the pill and the window. Long text ends in "…" and no pill is wider than 480 points. Each style has one row height. A stored `orb` or `card` shows as Capsule, and Settings offers only Capsule and Waveform. `shown()` in `src/lib/pillState.ts` picks the state to draw. VoiceOver hears each state's words once, from a hidden status element, never the clock. The Settings preview is the same component as the pill. The pill always draws the fill it has today with Liquid Glass off, and the page sends no glass rects. Slice 1a's click rects keep working on the new row. State changes are instant: the springs, the cross-fade and Reduce Motion are #586. Not in this slice: the window and placement (#577), the drag (#578), the live card (#579), Liquid Glass on the pill (#587).

### Q11: The Liquid Glass switch's description, and the opacity slider

**Answer:** (a) The description becomes "Uses macOS's own glass for the Settings window." Glass opacity changes only Settings. Recommendation taken. (user)

Today the switch under Settings › Experimental says "Uses macOS's own glass for the pill and the Settings window", and Glass opacity changes the pill's fill with Liquid Glass on (`src/lib/Experimental.svelte:26`, `src/lib/look.ts:8`). After Q10 neither touches the pill.

- (a) The description becomes "Uses macOS's own glass for the Settings window." Glass opacity stays as it is and changes only Settings.
- (b) Leave the words, and fix them in #587.

Recommendation: (a). The words should say what the switch does.

### Q10: Drop Liquid Glass from the pill in this slice?

**Answer:** (a) Drop it for now: one less thing to build towards, and today's pill looks much the same in both materials. Liquid Glass comes back once the whole rework is done (#587). #576's shared decision is changed to match. (user)

#576's *Shared decisions* say the pill keeps today's material, the flat tint or the native Liquid Glass (Q4 here), and slice 1a (#517) built the glass rects into `pill_frame` for it. The owner understood the pill would go without glass for now.

- (a) Drop it. The pill always draws the flat tint the opacity slider sets, whatever the Liquid Glass switch says; the page sends an empty `glass` in `pill_frame`; Settings' own glass stays. #576's shared decision changes, and a new issue, "Liquid Glass on the rebuilt pill", is filed for later.
- (b) Keep it, as #576 says: the glass follows the new row.

Recommendation: (a). The glass is what made the springs and the rects hard (Q13 and Q35 of #517); without it slice 1b has no native view to keep in step.

### Q9: Slice 1b into two, by outcome

**Answer:** (a) Two slices: this job is 1b, the new pill; the motion is 1c, #586. Recommendation taken. (user)

The cut is by what ships, not by a count of criteria: one new issue only.

- (a) Two slices:
  1. **1b: The new pill** (this job, #581, high). Both styles on the five-slot row, every state of the table, the thumbs buttons in the row, "…", the 480-point limit, icons, `shown()`, the VoiceOver status element, the Settings preview as the same component, and `orb`/`card` read as `capsule`. State changes are instant, as today. About 40 criteria.
  2. **1c: The motion** (new issue, medium). Slot widths on springs, the 170 ms cross-fade, Reduce Motion followed live, a quick run of states settling, and the pill keeping its state while it goes. About 8 criteria. Blocked by 1b. #577 to #579 don't wait for it.
- (b) One job, as the issue says: (a)'s two together, about 48 criteria.

Recommendation: (a). The motion is the part most likely to need fix rounds; on its own it can't hold up the window and the drag.

### Q8: The glass list once the thumbs buttons are in the row [superseded by Q10]

**Answer:** The owner understood the pill would drop Liquid Glass for now, so that it can be reworked later in a structured way, with no patches, and the pill is easier to build. Asked again as Q10, since #576 recorded the opposite. (user)

Slice 1a sends three glass rects with Liquid Glass on: the dictation pill, the thumbs segment and the meeting pill (#517, AC36). In this slice the thumbs buttons move into the row, so the thumbs segment goes.

- (a) Two rects, the dictation pill then the meeting pill. `look::glass` keeps the views that stay (#517, AC43), so the change from three to two shows no fade.
- (b) Keep three rects, with the thumbs rect always `shown: false`.

Recommendation: (a). It sends only what is drawn, and the count stays fixed at two from then on.

### Q7: Slice 1b again? [superseded by Q9]

**Answer:** Split, but not into this many issues: come back with better slices. The limit of about 10 criteria per issue only bloats the issue count on GitHub; the work needs a better rule. (user)

The size check found three signals: the issue names about 50 criteria (AC1 to AC29, AC47 to AC61, AC65 to AC69 of the slice 1 spec), five times the factory's limit of about 10. It mixes a high-risk part, the stored style (`STYLES` and the `pill_style` values), with medium and low parts. And it has more than one outcome that could ship on its own.

- (a) Three slices, in this order:
  1. **1b: The row, in Capsule** (this job, high). One component, five slots, every state of the table, the thumbs buttons in the row, text that ends in "…", no pill wider than 480 points, line icons, `shown()`, the hidden status element, and a stored `orb` or `card` read as `capsule` (Settings offers Capsule and today's Waveform). State changes are instant. About 30 criteria.
  2. **1c: Waveform on the row and the Settings preview** (medium). The badge and the trace, the muted recording, one height per style, and the preview as the same component with its still trace. About 10 criteria. Blocked by 1b.
  3. **1d: The springs** (medium). Slot widths on springs, the 170 ms cross-fade, Reduce Motion followed live, a quick run of states settling, and the glass on a width spring (#517's Q13). About 10 criteria. Blocked by 1b.
- (b) Two slices: 1b as in (a) together with 1c, then 1d. About 40 and 10 criteria.
- (c) One job, as the issue says.

Slices 2 to 4 (#577 to #579) stay blocked by the last of these.

Recommendation: (a). Each slice stays in reach of one build session, and only the first carries the high-risk stored-data change.

### Q6: Answers Q3 to Q25 of the slice 1 spec hold

**Answer:** The answers Q3 to Q25 in `docs/factory/517-rebuild-the-pill-two-styles/questions.md` hold for this slice, and the reviewed and proved slice 1 spec (that pack at commit `e9785105`) is its starting point. Criteria that relied on today's thumbs segment or four styles are reworded for the row. (from #581)

The failing tests written for all of slice 1, not frozen, are on branch `factory/517-tests-wip` (commit `153523ef`), with the draft table in `tests-draft-rows.md`. The test writer starts from them.

### Q5: No database change

**Answer:** The `pill_style` and `pill_place` keys keep their names and the values `capsule` and `wave`. No database change. (from #576)

### Q4: The pill's material [superseded by Q10]

**Answer:** The pill keeps today's material: the flat tint that the opacity slider sets, or the native Liquid Glass. No CSS blur or shadow (#506). (from #576)

### Q3: Line icons, never emoji

**Answer:** The pill uses the prototype's line icons for every button and status mark, never emoji: thumbs up and thumbs down, hide, pause, play, stop, close, check and warning. (from #576)

### Q2: Build the approved prototype

**Answer:** The design to build is the approved prototype: branch `prototype/pill-motion`, route `/prototype-pill` in a dev build. Each slice builds the same look and motion: the same sizes, corners, type, colours, icons, springs and fades. Where the prototype and an issue disagree, the prototype wins and the slice records the difference. (from #576)
