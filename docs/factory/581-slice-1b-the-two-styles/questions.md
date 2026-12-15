## Open

### Q7: Slice 1b again?

**Blocking:** yes — it changes the scope of this job.

**Impact:** one job of about 50 criteria runs long and stops partway, as slice 1 did at 69 (#517, Q27) — the owner — normal use — a split later throws away spec and test work.

The size check found three signals: the issue names about 50 criteria (AC1 to AC29, AC47 to AC61, AC65 to AC69 of the slice 1 spec), five times the factory's limit of about 10. It mixes a high-risk part, the stored style (`STYLES` and the `pill_style` values), with medium and low parts. And it has more than one outcome that could ship on its own.

- (a) Three slices, in this order:
  1. **1b: The row, in Capsule** (this job, high). One component, five slots, every state of the table, the thumbs buttons in the row, text that ends in "…", no pill wider than 480 points, line icons, `shown()`, the hidden status element, and a stored `orb` or `card` read as `capsule` (Settings offers Capsule and today's Waveform). State changes are instant. About 30 criteria.
  2. **1c: Waveform on the row and the Settings preview** (medium). The badge and the trace, the muted recording, one height per style, and the preview as the same component with its still trace. About 10 criteria. Blocked by 1b.
  3. **1d: The springs** (medium). Slot widths on springs, the 170 ms cross-fade, Reduce Motion followed live, a quick run of states settling, and the glass on a width spring (#517's Q13). About 10 criteria. Blocked by 1b.
- (b) Two slices: 1b as in (a) together with 1c, then 1d. About 40 and 10 criteria.
- (c) One job, as the issue says.

Slices 2 to 4 (#577 to #579) stay blocked by the last of these.

Recommendation: (a). Each slice stays in reach of one build session, and only the first carries the high-risk stored-data change.

### Q8: The glass list once the thumbs buttons are in the row

**Blocking:** no — the builder can take the recommendation, and the list is internal to the page and `pill_frame`.

**Impact:** with Liquid Glass on, a glass view is kept for a thumbs segment that no longer exists — nobody — normal use — one list and its test.

Slice 1a sends three glass rects with Liquid Glass on: the dictation pill, the thumbs segment and the meeting pill (#517, AC36). In this slice the thumbs buttons move into the row, so the thumbs segment goes.

- (a) Two rects, the dictation pill then the meeting pill. `look::glass` keeps the views that stay (#517, AC43), so the change from three to two shows no fade.
- (b) Keep three rects, with the thumbs rect always `shown: false`.

Recommendation: (a). It sends only what is drawn, and the count stays fixed at two from then on.

## Answered

### Q6: Answers Q3 to Q25 of the slice 1 spec hold

**Answer:** The answers Q3 to Q25 in `docs/factory/517-rebuild-the-pill-two-styles/questions.md` hold for this slice, and the reviewed and proved slice 1 spec (that pack at commit `e9785105`) is its starting point. Criteria that relied on today's thumbs segment or four styles are reworded for the row. (from #581)

The failing tests written for all of slice 1, not frozen, are on branch `factory/517-tests-wip` (commit `153523ef`), with the draft table in `tests-draft-rows.md`. The test writer starts from them.

### Q5: No database change

**Answer:** The `pill_style` and `pill_place` keys keep their names and the values `capsule` and `wave`. No database change. (from #576)

### Q4: The pill's material

**Answer:** The pill keeps today's material: the flat tint that the opacity slider sets, or the native Liquid Glass. No CSS blur or shadow (#506). (from #576)

### Q3: Line icons, never emoji

**Answer:** The pill uses the prototype's line icons for every button and status mark, never emoji: thumbs up and thumbs down, hide, pause, play, stop, close, check and warning. (from #576)

### Q2: Build the approved prototype

**Answer:** The design to build is the approved prototype: branch `prototype/pill-motion`, route `/prototype-pill` in a dev build. Each slice builds the same look and motion: the same sizes, corners, type, colours, icons, springs and fades. Where the prototype and an issue disagree, the prototype wins and the slice records the difference. (from #576)
