# Questions

## Open

### Q1: The goal, in my words

**Blocking:** yes — the goal sets what the job builds, so it is confirmed first.

**Impact:** the build could cover the wrong part of #517 — the owner — normal use — a whole slice of rework.

The restatement is on the spec pack once confirmed. Draft: the pill's window becomes one fixed 480 × 170 window with an 8-point margin, the pill sits in it by Position, keeps today's gaps to the visible frame, shows on the focused window's screen (main screen on any failure), and Rust places it again on a Position change and on a screen change. This is slice 2 of #576, built on the merged slice 1b (#581).

### Q2: Is the meeting-pill drag in this slice?

**Blocking:** yes — it changes scope and adds a risky part (the release signal, the menu-bar limit).

**Impact:** a half-built lift or drop reaches users — the user — normal use — a later slice reworks the drag.

- (a) Not in this slice: keep today's drag. This slice only clamps a dragged pill back on screen when screens change.
- (b) In this slice: build the whole *Dragging a meeting pill* section of #517 (`pill_drag`, lift, `pill-drop`).

Recommendation: (a). The drag is the one risky part of #517, and the acceptance criteria here don't cover it.

### Q3: Is the click-area report in this slice?

**Blocking:** yes — with a fixed window, the window must pass clicks through everywhere except the pill.

**Impact:** the buttons stop taking clicks (the 👍/👎 and the meeting Stop) — the user — normal use — a rewrite of the click area.

- (a) Yes: `pill_frame { hits, glass }` replaces the hand-kept lists, as #517 *The window* says.
- (b) No: keep the current click-area code and only resize the window.

Recommendation: (a). The fixed window needs it, and it fixes the Stop button after 10:00.
