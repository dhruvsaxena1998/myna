---
id: 577
title: "Slice 2: The window and placement"
issue: https://github.com/dhruvsaxena1998/myna/issues/577
created: 2026-12-15
---

## Summary

Slice 2a of #577 ([Q23](questions.md), [slices.md](slices.md)). The [pill](context.md#glossary)'s window becomes one fixed size, 496 × 186 points, and the pill sits in it by [Position](context.md#glossary) and keeps today's [gaps](context.md#glossary) on the [main screen](context.md#glossary).
Out of scope: slice 2b (the focused screen, placing again, the clamp of a dragged pill, a call's offer placed), the drag's lift (#578, [Q2](questions.md)), the springs (#586), the live card (#579), Liquid Glass on the pill (#587).
Risk tier: low ([Q24](questions.md)), by the table of `risk.md`: no thread, no lock, no command, no stored data.
24 criteria: 16 by test, 8 by reading. The 22 criteria of slice 2b keep their ids and are listed under *Out of scope*.
Open questions: none.

## Problem

The pill is the small panel that shows what Myna does while someone dictates or records a meeting. After slices 1a and 1b (#517, #581) its window is still 720 × 100 points (`src-tauri/tauri.conf.json:117`), and that blocks the next slices ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), *The window*):

- A pill that grows a card (#579) needs 170 points of height. A transparent window that resizes while the page repaints flickers, so the window must have its final size before the card is built.
- The drag's lift (#578) scales the pill a little, and it needs room around the largest pill: the [margin](context.md#glossary).
- The gaps to the screen are kept by the page (`src/routes/pill/+page.svelte:239`), and the window lies flush against the [visible frame](context.md#glossary) (`src-tauri/src/pill.rs:83`). With a margin in the window, the page can't keep the gaps alone: Rust must place the window so that the pill keeps them.

The other faults that [Q1](questions.md) names (the pill shows on the main screen whichever screen the user types on, a new Position doesn't move the window, a screen change can leave the pill off every screen) stay as they are in this slice. They are slice 2b's.

## What changes

How: [design.md](design.md).

- **One window size.** The pill's window is 496 × 186 points: 480 × 170 for the largest pill, plus an 8-point margin on each side. It never resizes.
- **The pill sits in the window by Position.** `bottom` and `top`: centred, and a wider pill grows to both sides. `bottom-right` and `top-right`: the right edge stays and the pill grows to the left. The bottom Positions put the pill against the bottom of the window's [inner area](context.md#glossary), the top Positions against its top.
- **The gaps to the screen stay as today.** The pill is 24 points above the bottom of the main screen's visible frame, 24 points from its right edge, or 12 points below its top. Rust places the window so that the pill, not the window, keeps these gaps. To the user the pill is where it is today.
- **The click area follows.** The [click rects](context.md#glossary) that `pill_frame` reports match the buttons in the new window at every Position ([Q3](questions.md)). The message itself is on `main` since slice 1a and keeps its shape (A1).

What stays: the two styles and every state of the row (no new visible state), the pill's fill, the screen the pill shows on (the main screen), when the window is placed (a dictation's start and a meeting's start), the drag of a meeting pill as it is today ([Q2](questions.md)) except how high it reaches ([Q9](questions.md), *Out of scope*), the commands and events, the keys `pill_style` and `pill_place` with their values, and the database.

## Must never happen

No item is of class security or data loss: this slice stores nothing, and a crash during a [placement](context.md#glossary) leaves nothing to recover. So no fault matrix is asked for. The slice reads no other app and starts no thread, so the only failure a placement can meet is a missing main screen, and it survives that by moving nothing.

1. **The window never changes size** ([Q23](questions.md)).
   - The config lets the user or the system resize it: AC1.
   - A placement at any Position: AC2.
   - Code that sets a size: AC3.
2. **A placed pill is never partly outside the main screen's visible frame, and never outside the window** ([Q23](questions.md)).
   - Each Position: AC15.
   - A screen whose origin is not zero: AC16.
   - A Position value that is none of the four: AC17.
   - The widest and tallest states: AC5.
   - There is no main screen: AC23.
3. **A button never loses its clicks, and the window takes no click outside the pill's click rects** ([Q3](questions.md)).
   - Each Position in the new window: AC8, AC9.
   - A new Position while a pill shows: AC10.
   - The pill gets wider: AC11.
   - No pill shows, or the pill has no button: AC13.
4. **A placement never takes focus** ([`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*).
   - A placement makes the window key or activates Myna: AC43.
5. **Nothing an older build reads changes** (`AGENTS.md`, *Compatibility*).
   - A new settings key, a renamed value or a migration: AC40.

## Acceptance criteria

Words are defined in [context.md](context.md#glossary). The criteria proved by `tests/pill-window.spec.ts` (AC4 to AC9) run the pill page in a 496 × 186 viewport, which stands for the window. The existing tests that prove AC10 to AC13 and AC46 set no viewport today and stay so ([Q27](questions.md)): what they prove doesn't depend on the window's size. "Both styles" is Capsule and Waveform; "each Position" is `bottom`, `top`, `bottom-right` and `top-right`. The ids are those of the spec review's cycle 1: the ids missing here are slice 2b's (*Out of scope*).

### The window

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | In `src-tauri/tauri.conf.json` the window with the label `pill` has `width` 496, `height` 186 and `resizable` false. Proved by: `tests/pill-window.node-test.mjs`, `the pill window is 496 by 186 and not resizable`. |
| AC2 | [test] | For each Position, the frame that the placement function returns has the size it was given, 496 × 186. Proved by: `src-tauri/src/pill.rs`, `the_window_keeps_its_size_at_every_position`. |
| AC3 | [reading] | No code in `src-tauri/src/` or `src/` sets the size of the pill's window. `pill.rs` moves the window only by its origin. |
| AC4 | [test] | With Listening shown, in both styles and at each Position, the pill's box is 8 points from the window's bottom edge at the bottom Positions, 8 points from its top edge at the top Positions, 8 points from its right edge at `bottom-right` and `top-right`, and centred in the window within 1 point at `bottom` and `top`. Proved by: `tests/pill-window.spec.ts`, `the pill sits 8 points inside the window at each Position`. |
| AC5 | [test] | For every row of the [worst-case fixture](context.md#glossary), in both styles and at each Position, the pill's box is inside the window's inner area: x from 8 to 488 and y from 8 to 178. Proved by: `tests/pill-window.spec.ts`, `every state is inside the window's inner area`. |
| AC6 | [test] | At `bottom-right` and at `top-right`, in both styles, when the pill goes from Recording to Call ended and gets wider, its right edge is within 1 point of where it was. Proved by: `tests/pill-window.spec.ts`, `a wider pill keeps its right edge at the right Positions`. |
| AC7 | [test] | At `bottom` and at `top`, in both styles, when the pill goes from Recording to Call ended and gets wider, its horizontal centre is within 1 point of where it was. Proved by: `tests/pill-window.spec.ts`, `a wider pill keeps its centre at the centred Positions`. |

### The click area

| AC | Check | Criterion |
|---|---|---|
| AC8 | [test] | With Recording shown, in both styles and at each Position, the last `pill_frame` has one click rect, and it is the pill's box within 1 point on every side. Proved by: `tests/pill-window.spec.ts`, `the meeting pill's click rect is its box at each Position`. |
| AC9 | [test] | With the [Ask](context.md#glossary) shown, in both styles and at each Position, the thumbs up and thumbs down buttons are inside the window and inside a click rect of the last `pill_frame`, within 1 point. Proved by: `tests/pill-window.spec.ts`, `the thumbs buttons are inside the click rects at each Position`. |
| AC10 | [test] | With Recording shown at `bottom`, a `pill-look` event with `top-right` is followed by a `pill_frame` whose click rect is the pill's new box within 1 point. Proved by: `tests/pill.spec.ts`, `the rects follow a new Position and a new style`. |
| AC11 | [test] | When the meeting clock goes from 9:59 to 10:00, a later `pill_frame` has a wider click rect with the Stop button inside it. Proved by: `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00`. |
| AC12 | [test] | The pill page calls no rect command other than `pill_frame`. Proved by: `tests/pill.spec.ts`, `the pill page reports only pill_frame`. |
| AC46 | [test] | Every `pill_frame` the pill page sends has an empty `glass`, also when Liquid Glass is turned on while Recording shows. Proved by: `tests/pill.spec.ts`, `Liquid Glass: the pill page sends no glass rects`. |
| AC13 | [test] | A pill with no button (Listening) and a pill that has [gone](context.md#glossary) report no click rect. Proved by: `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone`. |
| AC14 | [reading] | Every Playwright spec that sets a viewport for the pill page sets 496 × 186. No spec sets 720 × 100 for it. |

### Placement

| AC | Check | Criterion |
|---|---|---|
| AC15 | [test] | For a visible frame V and a 496 × 186 window, the window's frame puts its inner area as follows. `bottom`: 24 points above V's bottom, centred on V. `top`: 12 points below V's top, centred on V. `bottom-right`: 24 points above V's bottom, its right edge 24 points from V's right edge. `top-right`: 12 points below V's top, its right edge 24 points from V's right edge. Proved by: `src-tauri/src/pill.rs`, `the_pill_keeps_todays_gaps_at_each_position`. |
| AC16 | [test] | AC15 holds for a visible frame whose origin is not zero: x of −1920 and y of 200. Proved by: `src-tauri/src/pill.rs`, `the_gaps_hold_on_a_screen_left_of_the_first`. |
| AC17 | [test] | A Position that is none of the four is placed as `bottom`. Proved by: `src-tauri/src/pill.rs`, `an_unknown_position_is_placed_at_the_bottom`. |
| AC23 | [reading] | With no main screen, a placement moves nothing and doesn't panic. |
| AC36 | [reading] | A dictation's start and a meeting's start still call `place` (`src-tauri/src/session.rs:629`, `src-tauri/src/meeting_session.rs:126`), and `place` passes the visible frame of `NSScreen::mainScreen` to the placement function. So the pill shows on the same screen as today, and a dragged pill goes back to its Position for the next dictation, as today. |
| AC43 | [reading] | A placement moves the window only with `setFrameOrigin`. It calls nothing that makes the window key, orders it to the front, or activates Myna. |

### What stays

| AC | Check | Criterion |
|---|---|---|
| AC40 | [reading] | The diff changes nothing in `src-tauri/src/storage.rs`, adds no settings key, and leaves `pill_style`, `pill_place`, `STYLES` and `PLACES` as they are. |
| AC41 | [reading] | A drag of a meeting pill still calls `startDragging()` from the page, as today. The diff adds no `pill_drag` command, no `pill-drop` event and no lift. It adds no thread and no lock, changes no `#[tauri::command]`, and doesn't change `src-tauri/src/lib.rs`. |
| AC42 | [reading] | The wiki page of [context.md](context.md#wiki-pages) says that the pill's window has one size, and its *Decisions* gives the reason. The diff adds no line to that page or to `README.md` that says the pill follows the focused window's screen, that a new Position moves a pill that shows, or that the pill stays on a screen when the screens change: those are slice 2b's. The page's line "at one of four places on the screen you type on" (`docs/wiki/product/stories/04-dictation.md:31`) is on `main` today and stays as it is ([Q26](questions.md)). |

## Out of scope

Slice 2b ([slices.md](slices.md)) holds the rest of [Q1](questions.md)'s goal. Its criteria keep the ids and the text of the spec review's cycle 1 (this file's history, and [spec-review.md](spec-review.md)), and its answers [Q4](questions.md) to [Q8](questions.md) and [Q10](questions.md) stay final:

- AC18, the flip of an Accessibility point to AppKit's coordinates: belongs to slice 2b.
- AC19, the screen that holds the focused window's centre is picked: belongs to slice 2b.
- AC20, a failed read picks the main screen: belongs to slice 2b.
- AC21, a centre on no screen picks the main screen: belongs to slice 2b.
- AC22, the focused-window read with its 0.1 s timeout, off the main thread: belongs to slice 2b.
- AC24, a dictation on a second screen shows the pill there: belongs to slice 2b.
- AC25, a dictation with no focused window shows the pill on the main screen: belongs to slice 2b.
- AC26, `pill_look_set` places the window when the Position changed: belongs to slice 2b.
- AC27, the later of two placements wins: belongs to slice 2b.
- AC28, a screen change places a pill at its Position again: belongs to slice 2b.
- AC29, a screen change before any placement moves nothing: belongs to slice 2b.
- AC30, a dragged pill partly off its screen moves fully inside: belongs to slice 2b.
- AC31, a dragged pill inside its screen stays: belongs to slice 2b.
- AC32, a dragged pill on no screen goes to its Position: belongs to slice 2b.
- AC33, a dragged window with no pill goes to its Position: belongs to slice 2b.
- AC34, a window away from its last placement counts as dragged: belongs to slice 2b.
- AC35, the observer for the screen-change notification: belongs to slice 2b.
- AC37, an unplugged monitor leaves the whole pill on a screen: belongs to slice 2b.
- AC38, a new Position during a meeting moves the pill at once: belongs to slice 2b.
- AC39, the pill is not seen on the old screen first: belongs to slice 2b.
- AC44, a resolution change leaves the whole pill on its screen: belongs to slice 2b.
- AC45, a placement whose ticket is not the newest moves nothing: belongs to slice 2b.
- The parts of AC23, AC36, AC42 and AC43 that name a screen list, the focused screen or the screen-change block: belong to slice 2b. This slice keeps the parts that the window itself needs.
- A call's offer placed at launch and when it shows ([Q5](questions.md)): belongs to slice 2b. Until then a pill that shows before any placement since launch is at the window's default spot, as today.
- Assumptions A4 to A8, A11 and A12, with their probes: belong to slice 2b. This slice relies on none of them.

What this slice leaves as it is, or accepts:

- A new Position saved while a pill shows. The page moves the pill inside the window and the window stays, as today, so the pill is at a wrong place on the screen until the next dictation or recording places the window. Slice 2b fixes it (AC26, AC38).
- How high today's drag reaches. A window drag stops the window's top edge at the menu bar, and at a bottom Position the pill sits at the bottom of a 186-point window (100 today). Until #578 a dragged meeting pill can't reach about the top 130 points of the screen, where today it reaches to about 35 points below the menu bar ([Q9](questions.md)).
- The meeting-pill drag of #517: `pill_drag`, the lift, `pill-drop` and its clamps. They are #578 ([Q2](questions.md)). Today's drag stays.
- The meeting pill at the window's top edge, which #517 asks for so that a drag reaches the menu bar. It belongs to the drag, #578.
- Glass rects. The page sends an empty `glass` until #587 ([#581 Q10](../581-slice-1b-the-two-styles/questions.md)).
- The springs (#586) and the live card (#579). The window has the card's height; nothing draws it yet.
- New visible states. This slice adds none: the state table of #517 was built in slices 1a and 1b.
- Stored data. No new settings key and no database change. `pill_style` and `pill_place` keep their names and values, so no data written by an older build is affected.
- Recovery after a crash. A placement stores nothing, so a crash during one leaves nothing to recover.
- Keeping a dragged spot across dictations, and snapping to an edge ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), *Out of scope*).

## Risk

Tier: **low**, by the table of `.claude/skills/factory-review/risk.md`. No High row and no Medium row matches the lines this slice changes:

- **Concurrency:** no match. `pill::place` keeps its one `run_on_main_thread` call, and the diff adds no `spawn`, no `thread::`, no channel and no `.lock()`. `session.rs` and `meeting_session.rs` don't change (AC41).
- **IPC:** no match. `pill_frame` and `pill_look_set` keep their names, arguments and results, and no event changes (AC41).
- **Stored data, Names a build looks up:** no match (AC40).
- **Permissions & signing:** no match. `src-tauri/tauri.conf.json` changes only the `pill` window's `width` and `height`; no plist, capability or `permissions.rs` line changes.
- **Shared frontend state:** no match. `src/lib/` doesn't change.

What the diff does touch is Low: the styling of one page, one window's size in the config, pure functions in `pill.rs`, tests and docs.

The owner confirmed the tier in [Q24](questions.md), and [slices.md](slices.md) says low. The review sets the tier from the real diff: a build that adds a lock, a thread or a command against `design.md` raises it.

## Assumptions

- A1: `pill_frame { hits, glass }` and its reporter are already on `main`, so [Q3](questions.md) needs no new command, only rects that are right in the new window. settled: `src-tauri/src/pill.rs:151`, `src/routes/pill/+page.svelte:207`
- A2: The pill window's size is set in `src-tauri/tauri.conf.json`, and nothing else sets it. settled: `src-tauri/tauri.conf.json:117`, `src-tauri/src/pill.rs:82`
- A3: Today's gaps are 24 points at the bottom and right and 12 at the top. settled: `src/routes/pill/+page.svelte:239`, `design/tokens.css:24`, `src-tauri/src/pill.rs:83`
- A9: This slice introduces no new visible state, no settings key and no database change, and a crash during a placement leaves nothing stored. settled: `src-tauri/src/pill.rs:77`
- A13: `place` already reads the main screen and returns when there is none, and it moves the window only with `setFrameOrigin`, so AC23 and AC43 ask for no new code path. settled: `src-tauri/src/pill.rs:81`, `src-tauri/src/pill.rs:85`
- A14: At every Position the placed window is inside the visible frame, as today, so a placement never asks AppKit for a frame under the menu bar or the Dock. Each gap is larger than the 8-point margin: the window's edge is 16 points inside the visible frame at the bottom and at the right (24 less 8), and 4 points below its top at a top Position (12 less 8). Today the window lies flush against the visible frame. No probe is needed ([Q30](questions.md)). settled: `src-tauri/src/pill.rs:83`, `src-tauri/src/pill.rs:84`, and `frame` in [design.md](design.md)

A4 to A8, A11 and A12 are slice 2b's (*Out of scope*). A10 was removed in cycle 1 ([Q19](questions.md)).
