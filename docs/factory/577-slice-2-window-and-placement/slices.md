# Slices

One ticket (#577) carries the whole effort. Each slice's status lives here, not in a new issue.

Goal: the pill's window is one fixed size, and the pill is placed by its Position on the focused screen (#517, *The window* and *Placement*).

| Slice | What it makes work | Risk | Blocked by | Status |
|---|---|---|---|---|
| 2a | The fixed pill window: one 480 × 170 window with an 8-point margin, the pill placed by Position on the main screen with today's gaps, and the click area from `pill_frame { hits, glass }` | low (Q24) | none | merged (PR #595) |
| 2b | Placement on the focused screen: the focused-screen read, placing again on a Position or screen change, the clamp of a dragged meeting pill, the call offer placed at launch and when it shows | high | 2a | planned |

## Shared decisions

The answers in `questions.md` that hold for every slice: Q1 (the goal), Q2 (the drag is out, it is #578's), Q3 (the click area report is in), Q4 to Q10 (the recommendations taken at cycle 1), and Q22 (slices live in this pack).
