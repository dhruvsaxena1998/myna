# Questions

## Open

### Q4: How does Rust know a pill was dragged, and which screen is its screen?

**Blocking:** no — it only changes where a dragged pill lands after a screen change, and the rule is one pure function.

**Impact:** after a monitor is unplugged during a meeting, a dragged pill lands at its Position when it could have stayed where it was dropped, or the other way round — the user — after one fault — one function and its tests.

[Q2](#q2-is-the-meeting-pill-drag-in-this-slice) keeps today's drag, where the page starts the drag and Rust is told nothing. #517 says "a dragged pill is clamped if its screen still exists, else it goes to its Position on the focused screen", and it relies on the drop signal of #578 to know the pill was dragged.

- (a) The poll that already runs every 40 ms while a meeting pill shows notes when the window is more than 0.5 points away from its last placement. That pill counts as dragged. Its screen is the screen that holds the centre of its click rect after the change. On a screen: the click rect is moved inside that screen's visible frame in one step, with no animation. On no screen, or with no click rect: the window goes to its Position on the focused screen.
- (b) Rust compares the window with its last placement only when the screens change. macOS may move the window itself before the notification, and a pill at its Position would then count as dragged.
- (c) The page tells Rust when a drag starts, with a new command. That is the start of #578's `pill_drag`, which Q2 moved out.

Recommendation: (a). It adds no command, and it reads the state from before the screens changed. The spec's AC28 to AC34 are written for (a).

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
