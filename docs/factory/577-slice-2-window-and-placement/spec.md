---
id: 577
title: "Slice 2: The window and placement"
issue: https://github.com/dhruvsaxena1998/myna/issues/577
created: 2026-12-15
---

## Summary

Slice 2 of #576 ([Q1](questions.md)). The [pill](context.md#glossary)'s window becomes one fixed size, 496 × 186 points, the pill sits in it by [Position](context.md#glossary) with today's [gaps](context.md#glossary), it shows on the [focused screen](context.md#glossary), and Rust places it again on a Position change and on a [screen change](context.md#glossary).
Out of scope: the drag's lift, `pill_drag` and `pill-drop` (#578, [Q2](questions.md)), the springs (#586), the live card (#579), Liquid Glass on the pill (#587).
Risk tier: high (a new thread and a new lock in `pill.rs`). 46 criteria: 28 by test, 12 by reading, 6 after apply.
Open questions: [Q5](questions.md), [Q6](questions.md) and [Q11](questions.md) block the build. [Q4](questions.md) and [Q7](questions.md) to [Q10](questions.md) don't: the spec follows their recommended options.

## Problem

The pill is the small panel that shows what Myna does while someone dictates or records a meeting. After slices 1a and 1b (#517, #581) these faults are left for its user ([Q1](questions.md), [#517](https://github.com/dhruvsaxena1998/myna/issues/517)):

- The pill shows on AppKit's [main screen](context.md#glossary), whichever screen the user types on (`src-tauri/src/pill.rs:81`). A12's probe shows which screen that is on a Mac with two screens.
- A new Position in Settings moves the pill inside its window, and the window stays where it was. During a meeting the pill then sits at a wrong place on the screen, until the next dictation or recording places the window (`src-tauri/src/lib.rs:523`).
- When a monitor is unplugged or the resolution changes during a meeting, nothing places the window again, and the pill can be off every screen.
- The window is 720 × 100 points. A pill that grows a card (#579) needs 170 points of height, and a window that resizes while the page repaints flickers ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), *The window*).

## What changes

How: [design.md](design.md).

- **One window size.** The pill's window is 496 × 186 points: 480 × 170 for the largest pill, plus an 8-point [margin](context.md#glossary) on each side. It never resizes.
- **The pill sits in the window by Position.** `bottom` and `top`: centred, and a wider pill grows to both sides. `bottom-right` and `top-right`: the right edge stays and the pill grows to the left. The bottom Positions put the pill against the bottom of the window's [inner area](context.md#glossary), the top Positions against its top.
- **The gaps to the screen stay as today.** The pill is 24 points above the bottom of the screen's [visible frame](context.md#glossary), 24 points from its right edge, or 12 points below its top. Rust places the window so that the pill, not the window, keeps these gaps.
- **The pill shows on the focused screen:** the screen that holds the centre of the focused window of the frontmost app. When Myna can't read that window, for any reason, the pill shows on the main screen, as today. The screen is picked when the window is placed: a pill that shows doesn't follow the focus to another screen ([Q21](questions.md)).
- **A new Position moves the pill at once.** Saving a new Position in Settings places the window again, also while a meeting pill shows. A save that leaves the Position as it was (a new style only) places nothing ([Q7](questions.md)). Which screen the pill goes to is open: [Q6](questions.md).
- **A screen change keeps the pill on a screen.** A pill at its Position is placed again. A [dragged pill](context.md#glossary) that is partly off its screen moves back inside the visible frame. A dragged pill whose screen is gone goes to its Position on the focused screen. Which screen a pill at its Position is placed on is open: [Q6](questions.md). One limit is accepted ([Q8](questions.md), *Out of scope*).
- **The click area follows.** The [click rects](context.md#glossary) that `pill_frame` reports match the buttons in the new window at every Position ([Q3](questions.md)). The message itself is on `main` since slice 1a and keeps its shape (A1).

What stays: the two styles and every state of the row (no new visible state), the pill's fill, the drag of a meeting pill as it is today ([Q2](questions.md)) except how high it reaches ([Q9](questions.md), *Out of scope*), the keys `pill_style` and `pill_place` with their values, and the database.

## Must never happen

No item is of class security or data loss: this job stores nothing, and a crash during a placement leaves nothing to recover. So no fault matrix is asked for. The failure model is [Q1](questions.md)'s: the placement survives every failure of the focused-window read by using the main screen, and it survives a screen that goes away.

1. **The pill is never left off every screen** ([Q1](questions.md)).
   - A screen goes away while the pill is at its Position: AC28, AC37.
   - A screen goes away or shrinks while the pill is dragged: AC30, AC32, AC33.
   - The focused-window read fails or times out: AC20, AC22, AC25.
   - The focused window's centre is on no screen: AC21.
   - There is no screen at all: AC23.
   - A pill shows before any placement since launch (a detected call's offer): no criterion yet, [Q5](questions.md).
2. **The window never changes size** ([Q1](questions.md)).
   - A placement at any Position: AC2.
   - Code that sets a size: AC3.
3. **A button never loses its clicks, and the window takes no click outside the pill's click rects** ([Q3](questions.md)).
   - A new Position: AC8, AC10.
   - The pill gets wider: AC11.
   - No pill shows: AC13.
4. **A placement never blocks the main thread on another app, and never takes focus** ([Q1](questions.md)).
   - The frontmost app doesn't answer: AC22 (off the main thread, 0.1 s).
   - Two placements close together, the first one slow: AC27, AC45.
   - A placement or a screen-change move makes the window key or activates Myna: AC43.
5. **Nothing an older build reads changes** (`AGENTS.md`, *Compatibility*).
   - A new settings key, a renamed value or a migration: AC40.

## Acceptance criteria

Words are defined in [context.md](context.md#glossary). The Playwright criteria run the pill page in a 496 × 186 viewport, which stands for the window. "Both styles" is Capsule and Waveform; "each Position" is `bottom`, `top`, `bottom-right` and `top-right`.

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

### The screen

| AC | Check | Criterion |
|---|---|---|
| AC18 | [test] | A point that Accessibility gives as (x, y) from the top left of the first screen becomes (x, H − y) in AppKit's coordinates, where H is the height of the first screen. Proved by: `src-tauri/src/pill.rs`, `an_accessibility_point_is_flipped_with_the_first_screens_height`. |
| AC19 | [test] | With two screens, a focused window whose centre is inside the second screen's frame picks the second screen. Proved by: `src-tauri/src/pill.rs`, `the_screen_is_the_one_that_holds_the_focused_windows_centre`. |
| AC20 | [test] | With no focused window's centre (the read failed), the main screen is picked. Proved by: `src-tauri/src/pill.rs`, `a_failed_read_picks_the_main_screen`. |
| AC21 | [test] | With a centre that is inside no screen's frame, the main screen is picked. Proved by: `src-tauri/src/pill.rs`, `a_centre_on_no_screen_picks_the_main_screen`. |
| AC22 | [reading] | The focused-window read takes `AXFocusedWindow` of the frontmost app, sets a messaging timeout of 0.1 s on each element it reads (the app's element and the focused window's element) before the first read from it, and never runs on the main thread. Each of these gives no centre: Accessibility isn't allowed, there is no frontmost app, the app has no focused window, a call returns an error or times out, a value is not a point or a size. |
| AC23 | [reading] | With no screen (an empty screen list and no main screen), a placement moves nothing and doesn't panic. |
| AC24 | [after apply] | With two screens, a dictation started in a window on the second screen shows the pill on the second screen, at its Position. |
| AC25 | [after apply] | On a Mac with two screens, a dictation started while the frontmost app has no window (Finder, with every Finder window closed) shows the whole pill on one screen, at its Position with its gaps. That screen is AppKit's main screen, the one the pill showed on in this case before this change (A12). |

### Placing again

| AC | Check | Criterion |
|---|---|---|
| AC26 | [reading] | `pill_look_set` reads the saved Position before `set_look`, and calls `pill::place` with the new Position after `set_look` succeeds, only when the two differ. When `set_look` refuses the choice, or the Position is the saved one (only the style changed), it places nothing ([Q7](questions.md)). |
| AC27 | [test] | Of two placements asked for, only the later one's ticket is the newest, whichever read finishes last. Proved by: `src-tauri/src/pill.rs`, `a_later_placement_wins_over_a_slower_earlier_one`. |
| AC28 | [test] | After a screen change, a pill that is at its Position is placed again at that Position. Proved by: `src-tauri/src/pill.rs`, `a_screen_change_places_a_pill_at_its_position_again`. |
| AC29 | [test] | After a screen change, when no placement has happened since launch, nothing moves. Proved by: `src-tauri/src/pill.rs`, `a_screen_change_before_any_placement_moves_nothing`. |
| AC30 | [test] | After a screen change, a dragged pill whose click rect has its centre on a screen and is partly outside that screen's visible frame moves by the smallest distance that puts the whole click rect inside the visible frame. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_partly_off_its_screen_moves_fully_inside`. |
| AC31 | [test] | After a screen change, a dragged pill whose click rect is fully inside its screen's visible frame doesn't move. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_inside_its_screen_stays`. |
| AC32 | [test] | After a screen change, a dragged pill whose click rect has its centre on no screen is placed at its Position. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_on_no_screen_goes_to_its_position`. |
| AC33 | [test] | After a screen change, a dragged window with no click rect (no pill shows) is placed at its Position. Proved by: `src-tauri/src/pill.rs`, `a_dragged_window_with_no_pill_goes_to_its_position`. |
| AC34 | [test] | A window whose origin is more than 0.5 points from the origin of its last placement counts as dragged, and a placement makes it count as at its Position again. Proved by: `src-tauri/src/pill.rs`, `a_window_away_from_its_last_placement_is_dragged`. |
| AC35 | [reading] | `pill::setup` registers one observer for `NSApplicationDidChangeScreenParametersNotification`, for the app's whole run. The observer runs the screen-change decision of AC28 to AC33 on the main thread. |
| AC36 | [reading] | A dictation's start and a meeting's start still call `place` (`src-tauri/src/session.rs:629`, `src-tauri/src/meeting_session.rs:126`), so a dragged pill goes back to its Position for the next dictation, as today. |
| AC37 | [after apply] | During a meeting with the pill on a second monitor, unplugging that monitor shows the whole pill on the screen that is left. |
| AC38 | [after apply] | During a meeting, a new Position saved in Settings moves the pill to that Position at once, with its gaps. |
| AC39 | [after apply] | A dictation started on a second screen, after one on the first screen, in an app that answers (TextEdit): the pill is not seen on the first screen at any time ([Q10](questions.md)). |
| AC43 | [reading] | A placement and the screen-change block move the window only with `setFrameOrigin`. Neither calls anything that makes the window key, orders it to the front, or activates Myna. |
| AC44 | [after apply] | During a meeting, changing the resolution of the pill's screen leaves the whole pill on that screen. |
| AC45 | [reading] | The main-thread closure of `pill::place` returns before it reads a screen or moves the window when its ticket is not the newest. |

### What stays

| AC | Check | Criterion |
|---|---|---|
| AC40 | [reading] | The diff changes nothing in `src-tauri/src/storage.rs`, adds no settings key, and leaves `pill_style`, `pill_place`, `STYLES` and `PLACES` as they are. |
| AC41 | [reading] | A drag of a meeting pill still calls `startDragging()` from the page, as today. The diff adds no `pill_drag` command, no `pill-drop` event and no lift. |
| AC42 | [reading] | The wiki page of [context.md](context.md#wiki-pages) and `README.md` say that the pill shows on the screen of the focused window, that a new Position moves it at once and that it stays on a screen when the screens change. |

## Out of scope

- The meeting-pill drag of #517: `pill_drag`, the lift, `pill-drop`, the clamp at the drop and the clamp on each new rect report while the pill is away from its Position. They are #578 ([Q2](questions.md)). Today's drag stays.
- The meeting pill at the window's top edge, which #517 asks for so that a drag reaches the menu bar. It belongs to the drag, #578.
- Glass rects. The page sends an empty `glass` until #587 ([#581 Q10](../581-slice-1b-the-two-styles/questions.md)), so #517's rule for the glass rect during a size spring has nothing to apply to here.
- A report when the show and lift springs settle. This slice has no spring: the springs are #586.
- The live card (#579). The window has its height; nothing draws it yet.
- New visible states. This slice adds none: the state table of #517 was built in slices 1a and 1b.
- Stored data. No new settings key and no database change. `pill_style` and `pill_place` keep their names and values, so no data written by an older build is affected.
- Recovery after a crash. A placement stores nothing, so a crash during one leaves nothing to recover.
- Following the focus. The screen is picked when the window is placed (a start, a new Position, a screen change), so a meeting pill stays on its screen while the user works on another one ([Q21](questions.md)). A dictation started on another screen during a meeting moves the one window there, and the meeting pill stays there afterwards, as a dictation puts a dragged pill back today (AC36).
- How high today's drag reaches. A window drag stops the window's top edge at the menu bar, and at a bottom Position the pill sits at the bottom of a 186-point window (100 today). Until #578 a dragged meeting pill can't reach about the top 130 points of the screen, where today it reaches to about 35 points below the menu bar ([Q9](questions.md)).
- A pill at its Position that macOS moves before the screen-change notification. If a poll pass runs in between, the pill counts as dragged and is moved inside the visible frame where macOS put it, not placed at its Position. It is on a screen, and the next dictation or recording places it ([Q8](questions.md); A5's probe measures whether it can happen).
- A slow focused-window read. When the frontmost app doesn't answer, the read ends after at most 0.3 s (three reads of 0.1 s), and the pill shows at the last placement's spot until then, then moves once ([Q10](questions.md)).
- Keeping a dragged spot across dictations, and snapping to an edge ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), *Out of scope*).

## Risk

Tier: **high**.

- **Concurrency (high):** `pill::place` starts a thread for the focused-window read, and `pill.rs` gets a new lock for the last placement.
- **IPC (medium):** `pill_look_set` now also places the window. Its name, arguments and result stay.

No row of Stored data, Names a build looks up, or Permissions & signing matches: the read uses the Accessibility permission Myna already has, and no plist or capability changes.

## Assumptions

- A1: `pill_frame { hits, glass }` and its reporter are already on `main`, so [Q3](questions.md) needs no new command, only rects that are right in the new window. settled: `src-tauri/src/pill.rs:151`, `src/routes/pill/+page.svelte:207`
- A2: The pill window's size is set in `src-tauri/tauri.conf.json`, and nothing else sets it. settled: `src-tauri/tauri.conf.json:113`, `src-tauri/src/pill.rs:82`
- A3: Today's gaps are 24 points at the bottom and right and 12 at the top. settled: `src/routes/pill/+page.svelte:239`, `design/tokens.css:24`, `src-tauri/src/pill.rs:83`
- A4: A read of the frontmost app's `AXFocusedWindow`, with its position and size, works from a thread that is not the main thread, with a 0.1 s messaging timeout, in this app: for another app's window, for Myna's own Settings window, for an app with no window, and for an app that doesn't answer. The timeout is set on each element that is read: Apple documents it per element. probe needed: in a dev build, a spawned thread reads the focused window's centre in those four cases (the fourth: the frontmost app stopped with `kill -STOP`) and prints the result and the time each read took. It passes when the fourth case gives no centre within 0.35 s.
- A5: `NSApplicationDidChangeScreenParametersNotification` reaches an observer that Rust registers on the default notification centre, the way `src-tauri/src/fnkey.rs:254` registers its wake observers. probe needed: in a dev build, register the observer, change the display's resolution in System Settings, and print each notification with the screens' frames. Also print the pill window's frame every 40 ms on the main thread and at each notification, once for a resolution change and once for an unplugged monitor: this shows whether macOS moves the window before the notification, where it puts it, and whether a 40 ms pass lands in between ([Q8](questions.md)).
- A6: A sync command runs on the main thread, so `pill_look_set` can't do the focused-window read inline and `place` must hand it to another thread. settled: `src-tauri/src/pill.rs:147`
- A7: For an app that answers, the whole read (the three Accessibility reads) takes under 50 ms, about three frames, so the pill is not seen at the last placement's spot before the window moves ([Q10](questions.md)). probe needed: the probe of A4 prints the time of each read; it passes when the first three cases each take under 50 ms. AC39 checks the result by eye after apply.
- A8: The poll sees a drag before a screen change does: it runs every 40 ms while a [meeting pill](context.md#glossary) shows, and a drag only happens on a meeting pill. It holds for a window that was placed; a pill that shows before any placement is [Q5](questions.md). settled: `src-tauri/src/pill.rs:160`, `src/routes/pill/+page.svelte:52`
- A9: This slice introduces no new visible state, no settings key and no database change, and a crash during a placement leaves nothing stored. settled: `src-tauri/src/pill.rs:77`
- A11: `setFrameOrigin` to a point on a screen that is not the main screen shows the pill's panel there: with "Displays have separate Spaces" on, and over a full-screen app on that screen. Today the window only ever goes to the main screen (`src-tauri/src/pill.rs:81`), so the code can't settle it. probe needed: in a dev build with two screens, move the pill window to the second screen's visible frame with `setFrameOrigin` while a pill shows, once with a normal window in front there and once with a full-screen app there, and say whether the pill is seen.
- A12: `NSScreen::mainScreen`, read in Myna while another app is in front, names one screen in a stable way, and it is the screen today's pill shows on. AppKit defines it as the screen of the window with keyboard focus, not the screen with the menu bar, so it can differ from the [first screen](context.md#glossary). probe needed: the probe of A4 also prints the frame of `NSScreen::mainScreen` and of the first screen in each case, with the frontmost app once on each screen.
