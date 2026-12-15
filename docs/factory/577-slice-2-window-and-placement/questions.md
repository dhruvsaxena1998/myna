# Questions

## Open

## Answered

### Q1: The goal, in my words

**Answer:** Yes. (user)

The pill's window becomes one fixed 480 × 170 window with an 8-point margin on each side. The pill sits inside it by Position and keeps today's gaps to the visible frame. It shows on the focused window's screen, or the main screen on any failure. Rust places it again on a Position change and on a screen change. This is slice 2 of #576, built on the merged slice 1b (#581).

### Q2: Is the meeting-pill drag in this slice?

**Answer:** No. Keep today's drag. This slice only moves a dragged pill back on screen when screens change. Recommendation taken. (user)

The drag (lift, `pill_drag`, `pill-drop`) is the riskiest part of #517, and this slice's acceptance criteria don't cover it. It goes to a later slice.

### Q3: Is the click-area report in this slice?

**Answer:** Yes. `pill_frame { hits, glass }` replaces the hand-kept click lists, as #517 *The window* says. Recommendation taken. (user)

A fixed window needs it, and it fixes the Stop button after 10:00.
