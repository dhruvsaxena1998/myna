---
id: 577
title: "Slice 2: The window and placement"
issue: https://github.com/dhruvsaxena1998/myna/issues/577
created: 2026-12-15
---

## Summary

Slice 2b of #577 ([Q32](questions.md), [slices.md](slices.md)). The [pill](context.md#glossary) shows on the [focused screen](context.md#glossary), a new [Position](context.md#glossary) and a [screen change](context.md#glossary) place it again on its [own screen](context.md#glossary), a [dragged pill](context.md#glossary) is clamped on screen, and a [call's offer](context.md#glossary) is placed.
Out of scope: the fixed window (done in 2a, PR #595), the drag's lift (#578, [Q2](questions.md)), the springs (#586), the live card (#579), Liquid Glass on the pill (#587).
Risk tier: high, by the table of `risk.md`: one new thread per [placement](context.md#glossary) and one new lock in `pill.rs`.
35 criteria: 14 by test, 13 by reading, 8 after apply.
Open questions: none. Known risks, accepted by the owner: one move of the pill on a slow read ([Q41](questions.md)), and A5, A11 and A12, which no probe could prove on one screen and which the owner checks by hand before the merge ([Q42](questions.md), *Risk*).

## Problem

The pill is the small panel that shows what Myna does while someone dictates or records a meeting. Slice 2a (PR #595) gave its window one size and placed it on the [main screen](context.md#glossary). These faults are left for its user ([Q1](questions.md), [Q32](questions.md), [#517](https://github.com/dhruvsaxena1998/myna/issues/517), *Placement*):

- The pill shows on AppKit's main screen, whichever screen the user types on (`src-tauri/src/pill.rs:81`).
- A new Position saved in Settings moves the pill inside its window, and the window stays where it was (`src-tauri/src/lib.rs:523`). During a meeting the pill then sits at a wrong place on the screen until the next dictation or recording places the window.
- When a monitor is unplugged or the resolution changes during a meeting, nothing places the window again, and the pill can be off every screen.
- A detected call's offer shows with no placement (`src-tauri/src/lib.rs:1117`), and nothing places the window at launch. Before the first dictation or recording since launch the offer shows at the window's default spot, and later it shows where the last placement put the window, on that screen and not on the one the user works on ([Q5](questions.md)).

## What changes

How: [design.md](design.md).

- **A start shows the pill on the focused screen.** A dictation's start and a meeting's start place the window at its Position on the screen that holds the centre of the [focused window](context.md#glossary) of the frontmost app. When Myna can't read that window, for any reason, the pill shows on the main screen, as today ([Q6](questions.md)).
- **A call's offer is placed as a start is.** When a detected call's offer shows, the window is placed at its Position on the focused screen. The other call states place nothing, so a dragged pill stays where it is during a meeting ([Q5](questions.md)).
- **The window is placed once at launch,** at the saved Position on the main screen, so no pill ever shows in a window that was never placed ([Q5](questions.md)).
- **A new Position moves the pill at once.** Saving a new Position in Settings places the window again, also while a [meeting pill](context.md#glossary) shows. The pill stays on its own screen: the screen that holds the window's centre. When that screen is gone, it goes to the focused screen ([Q6](questions.md)). A save that leaves the Position as it was (a new style only) places nothing ([Q7](questions.md)).
- **A screen change keeps the pill on a screen.** A pill [at its Position](context.md#glossary) is placed again at that Position on its own screen, or on the focused screen when its own screen is gone ([Q6](questions.md)). A dragged pill that is partly off its screen moves back inside that screen's [visible frame](context.md#glossary) in one step, where its screen is the one that holds the centre of its [click rect](context.md#glossary). A dragged pill inside its screen stays. A dragged pill on no screen, and a dragged window with no pill, go to the Position on the focused screen ([Q4](questions.md)). A smaller resolution is no special case: a pill whose centre the change leaves on no screen goes to the focused screen, which can be another screen than the one it was on ([Q33](questions.md)).
- **The screen is picked when the window is placed.** A pill that shows doesn't follow the focus to another screen ([Q21](questions.md)).

What stays: the window's size and the pill's place in it, the [gaps](context.md#glossary) to the screen, the click area, the two styles and every state of the row, the drag of a meeting pill as it is today ([Q2](questions.md)), the commands and events with their names and payloads, the keys `pill_style` and `pill_place` with their values, and the database.

## Must never happen

No item is of class security or data loss: this slice stores nothing, and a crash during a placement leaves nothing to recover. So no fault matrix is asked for. The failure model is [Q32](questions.md)'s: a placement survives every failure of the focused-window read by using the main screen, and it survives a screen that goes away. With no screen at all it does nothing.

1. **The pill is never left off every screen** ([Q32](questions.md)).
   - A screen goes away while the pill is at its Position: AC28, AC37, AC48.
   - A screen goes away or shrinks while the pill is dragged: AC30, AC32, AC33, AC44.
   - A resolution change leaves the centre of a pill at its Position on no screen: AC48, AC44.
   - The focused-window read fails or times out: AC20, AC22, AC25.
   - The focused window's centre is on no screen: AC21.
   - There is no screen at all: AC23.
   - A pill shows before any start since launch (a call's offer): AC49, AC50.
   - A screen change before any placement since launch: AC29.
2. **A placement never blocks the main thread on another app, and never takes focus** ([Q32](questions.md), [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*).
   - The frontmost app doesn't answer: AC22.
   - Two placements close together, the first one slow: AC27, AC45.
   - The lock of the placement state is held while another lock or another app is waited for: AC52.
   - A placement or a screen-change move makes the window key or activates Myna: AC43.
3. **A dragged meeting pill is moved only by a start, a call's offer, a new Position, or a screen change while it is partly outside its screen's visible frame or on no screen** ([Q2](questions.md), [Q4](questions.md), [Q7](questions.md)).
   - A save that changes only the style: AC26.
   - A screen change while the dragged pill is inside its screen: AC31.
   - A call state other than the offer, during a meeting: AC50.
   - The drag itself is changed or replaced: AC41.
4. **The window never changes size** (slice 2a, [Q23](questions.md)).
   - A placement or a clamp sets more than the window's origin: AC43.
   - A placement moves the window to a screen of another scale factor, and the window library sets its size again: AC53 ([Q34](questions.md)). A11 is unproven, so the hand check of *Risk* looks at it before the merge ([Q42](questions.md)).
5. **Nothing an older build reads changes** (`AGENTS.md`, *Compatibility*).
   - A new settings key, a renamed value or a migration: AC40.

## Acceptance criteria

Words are defined in [context.md](context.md#glossary). The ids are those of the spec review's cycle 1, and none is renumbered. AC1 to AC17 and AC46 are slice 2a's (*Out of scope*). AC47 to AC52 are new: they carry the owner's answers [Q5](questions.md) and [Q6](questions.md), which came after cycle 1, and the rule for the new lock. AC53 is new in slice 2b's spec review ([Q34](questions.md)). AC23, AC36 and AC40 to AC43 were proved for slice 2a's diff in their 2a wording, and are proved again here for this slice's diff.

### The screen

| AC | Check | Criterion |
|---|---|---|
| AC18 | [test] | A point that Accessibility gives as (x, y) from the top left of the [first screen](context.md#glossary) becomes (x, H − y) in AppKit's coordinates, where H is the height of the first screen. Proved by: `src-tauri/src/pill.rs`, `an_accessibility_point_is_flipped_with_the_first_screens_height`. |
| AC19 | [test] | With two screens, a focused window whose centre is inside the second screen's frame picks the second screen. Proved by: `src-tauri/src/pill.rs`, `the_screen_is_the_one_that_holds_the_focused_windows_centre`. |
| AC20 | [test] | With no focused window's centre (the read failed), the main screen is picked. Proved by: `src-tauri/src/pill.rs`, `a_failed_read_picks_the_main_screen`. |
| AC21 | [test] | With a centre that is inside no screen's frame, the main screen is picked. Proved by: `src-tauri/src/pill.rs`, `a_centre_on_no_screen_picks_the_main_screen`. |
| AC22 | [reading] | The focused-window read takes `AXFocusedWindow` of the frontmost app, sets a messaging timeout of 0.1 s on each element it reads (the app's element and the focused window's element) before the first read from it, and never runs on the main thread. Each of these gives no centre: Accessibility isn't allowed, there is no frontmost app, the app has no focused window, a call returns an error or times out, a value is not a point or a size. |
| AC23 | [reading] | With no screen (an empty screen list and no main screen), a placement moves nothing and doesn't panic. |
| AC24 | [after apply] | With two screens, a dictation started in a window on the second screen shows the pill on the second screen, at its Position. |
| AC25 | [after apply] | On a Mac with two screens, a dictation started while the frontmost app has no window (Finder, with every Finder window closed) shows the whole pill on one screen, at its Position with its gaps. That screen is the one that the hand check of A12 (*Risk*, [Q42](questions.md)) recorded in the PR for this case: Finder in front with no window, after work on the same screen as in the check. |
| AC47 | [test] | For a placement on the pill's own screen (a new Position, or a screen change with the pill at its Position), with two screens, a window whose centre is inside the second screen's frame picks the second screen, also when the focused window's centre is on the first screen. Proved by: `src-tauri/src/pill.rs`, `placing_again_keeps_the_pill_on_its_own_screen`. |
| AC48 | [test] | For a placement on the pill's own screen (a new Position, or a screen change with the pill at its Position), a window whose centre is inside no screen's frame picks the focused screen: the screen that holds the focused window's centre, and the main screen when there is no such centre. Proved by: `src-tauri/src/pill.rs`, `a_pill_whose_screen_is_gone_goes_to_the_focused_screen`. |

### A call's offer and the launch

| AC | Check | Criterion |
|---|---|---|
| AC49 | [reading] | At launch, right after `pill::setup` (`src-tauri/src/lib.rs:1900`), the window is placed once at the saved Position on the main screen, with no focused-window read. When the [saved look](context.md#glossary) can't be read, nothing is placed, as at a start (`src-tauri/src/session.rs:628`). |
| AC50 | [reading] | In `watch_calls`, the `Do::Offer` arm (`src-tauri/src/lib.rs:1090`) calls `pill::place` with the saved Position before the `call` event is sent, so the offer is placed on the focused screen as a start is. No other arm of that `match` places the window: `Do::Fresh`, `Do::Back`, `Do::Countdown`, `Do::Cancel`, `Do::Live`, `Do::Withdraw`, `Do::Expire` and `Do::Stop` place nothing. |
| AC51 | [after apply] | With two screens and no meeting recording, a call that starts while the focused window is on the second screen shows the offer on the second screen, at its Position. |

### Placing again

| AC | Check | Criterion |
|---|---|---|
| AC26 | [reading] | `pill_look_set` reads the saved Position before `set_look`, and after `set_look` succeeds it asks for a placement at the new Position on the pill's own screen, only when the two Positions differ. When `set_look` refuses the choice, or the Position is the saved one (only the style changed), it places nothing ([Q7](questions.md)). |
| AC27 | [test] | Of two placements asked for, only the later one's [ticket](context.md#glossary) is the newest, whichever read finishes last. Proved by: `src-tauri/src/pill.rs`, `a_later_placement_wins_over_a_slower_earlier_one`. |
| AC28 | [test] | After a screen change, a pill that is at its Position is placed again at that Position, on its own screen. Proved by: `src-tauri/src/pill.rs`, `a_screen_change_places_a_pill_at_its_position_again`. |
| AC29 | [test] | After a screen change, when no placement has been asked for since launch, nothing moves. Proved by: `src-tauri/src/pill.rs`, `a_screen_change_before_any_placement_moves_nothing`. |
| AC30 | [test] | After a screen change, a dragged pill whose click rect has its centre on a screen and is partly outside that screen's visible frame moves by the smallest distance that puts the whole click rect inside the visible frame. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_partly_off_its_screen_moves_fully_inside`. |
| AC31 | [test] | After a screen change, a dragged pill whose click rect is fully inside its screen's visible frame doesn't move. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_inside_its_screen_stays`. |
| AC32 | [test] | After a screen change, a dragged pill whose click rect has its centre on no screen is placed at its Position on the focused screen. Proved by: `src-tauri/src/pill.rs`, `a_dragged_pill_on_no_screen_goes_to_its_position`. |
| AC33 | [test] | After a screen change, a dragged window with no click rect (no pill shows) is placed at its Position on the focused screen. Proved by: `src-tauri/src/pill.rs`, `a_dragged_window_with_no_pill_goes_to_its_position`. |
| AC34 | [test] | A window whose origin is more than 0.5 points from the origin of its last placement counts as dragged, and a placement makes it count as at its Position again. Proved by: `src-tauri/src/pill.rs`, `a_window_away_from_its_last_placement_is_dragged`. |
| AC35 | [reading] | `pill::setup` registers one observer for `NSApplicationDidChangeScreenParametersNotification`, for the app's whole run. Its block, the [screen-change block](context.md#glossary), runs the decision of AC28 to AC33 on the main thread. |
| AC36 | [reading] | A dictation's start and a meeting's start still call `place` (`src-tauri/src/session.rs:629`, `src-tauri/src/meeting_session.rs:126`), so a dragged pill goes back to its Position for the next dictation, as today. |
| AC37 | [after apply] | During a meeting with the pill on a second monitor, unplugging that monitor shows the whole pill on the screen that is left. |
| AC38 | [after apply] | During a meeting, a new Position saved in Settings moves the pill to that Position at once, with its gaps. |
| AC39 | [after apply] | A dictation started on a second screen, after one on the first screen, in an app that answers (TextEdit): the pill shows on the second screen. It is seen on the first screen for at most 150 ms (about nine frames), and it moves at most once ([Q41](questions.md)). |
| AC43 | [reading] | A placement and the screen-change block move the window only with `setFrameOrigin`. Neither calls anything that makes the window key, orders it to the front, or activates Myna. |
| AC44 | [after apply] | During a meeting, changing the resolution of the pill's screen to a smaller one leaves the whole pill on a screen. With one screen, or with the focused window on the pill's screen, it is that screen ([Q33](questions.md)). |
| AC45 | [reading] | The main-thread closure of a placement returns before it reads a screen or moves the window when its ticket is not the newest. |
| AC53 | [after apply] | With a Retina screen and a screen of scale factor 1, a dictation started on each in turn shows the whole pill each time, with nothing cut off, at its Position with its gaps ([Q34](questions.md)). |
| AC52 | [reading] | The lock of the [placement state](context.md#glossary) is held only for one read or one write of that state. No code holds it across `run_on_main_thread`, an Accessibility call, a `POLL` lock or a database lock, and no test holds it while it calls code that takes it. |

### What stays

| AC | Check | Criterion |
|---|---|---|
| AC40 | [reading] | The diff changes nothing in `src-tauri/src/storage.rs`, adds no settings key, and leaves `pill_style`, `pill_place`, `STYLES` and `PLACES` as they are. |
| AC41 | [reading] | A drag of a meeting pill still calls `startDragging()` from the page, as today. The diff adds no `pill_drag` command, no `pill-drop` event and no lift. |
| AC42 | [reading] | `docs/wiki/product/stories/04-dictation.md` and `README.md` each say that the pill shows on the screen of the focused window, that a new Position moves it at once and that it stays on a screen when the screens change. `docs/wiki/product/stories/05-meeting-capture.md` says, in its line on a call's offer, that the offer shows at the pill's Position on the screen of the focused window. No line of `04-dictation.md` still says that the window is always placed on the main screen. |

## Out of scope

Done in slice 2a:

- The window's one size, 496 × 186 points, and the pill 8 points inside it by Position (AC1 to AC7): done in 2a, PR #595.
- The click area in the new window (AC8 to AC14, AC46): done in 2a, PR #595.
- The pure placement function with today's gaps (AC15 to AC17): done in 2a, PR #595. This slice calls it with the visible frame of the screen it picks.
- The 2a wording of AC23, AC36 and AC40 to AC43, for the main screen only: done in 2a, PR #595.
- Assumptions A1 to A3 and A13: done in 2a, PR #595.

What this slice leaves as it is, or accepts:

- The meeting-pill drag of #517: `pill_drag`, the lift, `pill-drop`, the clamp at the drop and the clamp on each new rect report while the pill is away from its Position. They are #578 ([Q2](questions.md)). Today's drag stays.
- How high today's drag reaches. A window drag stops the window's top edge at the menu bar, and at a bottom Position the pill sits at the bottom of the 186-point window. Until #578 a dragged meeting pill can't reach about the top 130 points of the screen ([Q9](questions.md)).
- Following the focus. The screen is picked when the window is placed, so a meeting pill stays on its screen while the user works on another one ([Q21](questions.md)). A dictation started on another screen during a meeting moves the one window there, and the meeting pill stays there afterwards, as a dictation puts a dragged pill back today (AC36).
- A pill at its Position that macOS moves before the screen-change notification. If a [poll](context.md#glossary) pass runs in between, the pill counts as dragged and is moved inside the visible frame where macOS put it, not placed at its Position. It is on a screen, and the next dictation or recording places it ([Q8](questions.md)). Whether it can happen is not known: A5 is unproven ([Q42](questions.md)).
- A slow focused-window read. When the frontmost app doesn't answer, the read ends after at most 0.3 s (three reads of 0.1 s), and the pill shows at the last placement's spot until then, then moves once ([Q10](questions.md)). An app that answers can be slow too: one read in 47 took 114.5 ms (`proof.md`, *Run 2*, A7). The pill is then seen at the last placement's spot for up to 150 ms and moves once ([Q41](questions.md)).
- A call state other than the offer. `fresh`, `back` and `ending` show during or right after a recording and place nothing ([Q5](questions.md)).
- A pill that shows with no start and is not a call's offer: "Needs Input Monitoring" (`src-tauri/src/session.rs:489`), and the notes pill after Try again, Transcribe again or a launch (`src-tauri/src/meeting_session.rs:800`). It shows where the last placement put the window, on that screen, as today. The launch placement means it is never in an unplaced window ([Q5](questions.md)).
- A meeting started from the pill's own button (Start on a call's offer, New recording). It is a start, so the window is placed on the focused screen. When the focus went to another screen after the offer showed, the pill moves from under the pointer to that screen ([Q6](questions.md), [Q35](questions.md)).
- A smaller resolution with two screens. A pill whose centre the change leaves on no screen goes to the focused screen, not back to the screen it was on ([Q33](questions.md)).
- Glass rects, the springs (#586) and the live card (#579). The page sends an empty `glass` until #587.
- New visible states. This slice adds none.
- Stored data. No new settings key and no database change. `pill_style` and `pill_place` keep their names and values, so no data written by an older build is affected.
- Recovery after a crash. A placement stores nothing, so a crash during one leaves nothing to recover.
- Keeping a dragged spot across dictations, and snapping to an edge ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), *Out of scope*).

## Risk

Tier: **high**, by the table of `.claude/skills/factory-review/risk.md`. The tier is the highest row that matches:

- **Concurrency (high):** matches. A placement starts a thread for the focused-window read (`spawn`), and `pill.rs` gets a new `Mutex` for the placement state with new `.lock()` calls, one of them in the poll's main-thread closure. `watch_calls`, the thread that shows a call's offer for the meeting session, gets a call to `pill::place`.
- **IPC (medium):** matches. The `#[tauri::command]` `pill_look_set` now also asks for a placement. Its name, arguments and result stay, and no event changes.
- **Stored data, Names a build looks up:** no match (AC40).
- **Permissions & signing:** no match. The read uses the Accessibility permission Myna already has, and no plist, capability or `permissions.rs` line changes.
- **Agent sandbox, User data loss, Background work, Browser extension, Shared frontend state:** no match. `src/lib/` and `src/routes/` don't change.

Known risks, accepted by the owner ([Q42](questions.md)). The probes of A5, A11 and A12 need a second screen, so `proof.md` has them as unproven. The owner checks them by hand before the merge, in `pnpm tauri dev` on a Mac with two screens, and the PR lists the check with its results. A check that fails stops the merge.

- **A5, the screen-change notification:** during a meeting with the pill on the second screen, unplug that screen; then change the resolution of the pill's screen. The whole pill is on a screen each time (AC37, AC44).
- **A11, the window on a screen that is not the main one:** start a dictation in a window on the second screen, once with a normal window in front there and once over a full-screen app. The pill is seen there each time, whole, at its Position. With a Retina screen and a screen of scale factor 1, do it on each in turn (AC24, AC53).
- **A12, the screen `NSScreen::mainScreen` names:** with Finder in front and every Finder window closed, start a dictation after work on the first screen, then after work on the second. Write down which screen the pill shows on each time. The whole pill is on one screen, at its Position (AC25 compares with this record).

One more known limit, also accepted ([Q41](questions.md)): a slow read of an app that answers shows the pill at the last placement's spot for up to 150 ms before it moves (A7, AC39).

[slices.md](slices.md) says high for slice 2b. The review sets the tier from the real diff. A high-risk change needs a review with no blocking findings, and it waits for `/factory approve 577`.

## Assumptions

The ids are those of cycle 1. A1 to A3 and A13 were slice 2a's, and A10 was removed in cycle 1 ([Q19](questions.md)). A15 to A19 are new.

- A4: A read of the frontmost app's `AXFocusedWindow`, with its position and size, works from a thread that is not the main thread, with a 0.1 s messaging timeout, in this app: for another app's window, for Myna's own Settings window, for an app with no window, and for an app that doesn't answer. The timeout is set on each element that is read: Apple documents it per element. probe needed: in a dev build, a spawned thread reads the focused window's centre in those four cases (the fourth: the frontmost app stopped with `kill -STOP`) and prints the result and the time each read took. It passes when the fourth case gives no centre within 0.35 s. A fifth case: the same read with Accessibility turned off for the dev build, as on a first run or for a user who only records meetings. It passes when the read gives no centre within 0.35 s and macOS shows no prompt ([Q37](questions.md)).
- A5: `NSApplicationDidChangeScreenParametersNotification` reaches an observer that Rust registers on the default notification centre, the way `src-tauri/src/fnkey.rs:264` registers its wake observers. probe needed: in a dev build, register the observer, change the display's resolution in System Settings, and print each notification with the screens' frames. Also print the pill window's frame every 40 ms on the main thread and at each notification, once for a resolution change and once for an unplugged monitor: this shows whether macOS moves the window before the notification, where it puts it, and whether a 40 ms pass lands in between ([Q8](questions.md)). Also print at each notification whether it runs on the main thread ([Q37](questions.md)). Unproven in `proof.md`, *Run 2*: a known risk, checked by hand before the merge ([Q42](questions.md), *Risk*). `design.md` doesn't rely on the thread: it passes the main queue to the observer ([Q43](questions.md)).
- A6: A sync command runs on the main thread, so `pill_look_set` can't do the focused-window read inline and a placement must hand it to another thread. settled: `src-tauri/src/pill.rs:164`
- A7: For an app that answers, the whole read (the three Accessibility reads) takes under 150 ms, about nine frames ([Q41](questions.md)). The first bound, 50 ms, was wrong. probe needed: the probe of A4 prints the time of each read. Probed in `proof.md`, *Run 2*: one read in 47 took 114.5 ms, the first read of the first run, and the other 46 took under 27 ms. A known limit, accepted: on such a read the pill is seen at the last placement's spot, then moves once. No code holds the read to 150 ms: the only limit in the code is the 0.1 s timeout of each read (AC22). AC39 checks the result by eye after apply.
- A8: The poll sees a drag before a screen change does: it runs every 40 ms while a meeting pill shows, and a drag only happens on a meeting pill. Every window was placed, because the launch places it (AC49). settled: `src-tauri/src/pill.rs:176`, `src/routes/pill/+page.svelte:52`, `src/routes/pill/+page.svelte:209`
- A9: This slice introduces no new visible state, no settings key and no database change, and a crash during a placement leaves nothing stored. settled: `src-tauri/src/pill.rs:77`
- A11: `setFrameOrigin` to a point on a screen that is not the main screen shows the pill's panel there: with "Displays have separate Spaces" on, and over a full-screen app on that screen. Today the window only ever goes to the main screen (`src-tauri/src/pill.rs:81`), so the code can't settle it. probe needed: in a dev build with two screens, move the pill window to the second screen's visible frame with `setFrameOrigin` while a pill shows, once with a normal window in front there and once with a full-screen app there, and say whether the pill is seen. Run it once more with two screens of different scale factors (a Retina screen and a screen of scale factor 1) and print the window's frame after the move, in both directions: `tao` handles a scale change of a window itself and may set the size again. It passes when the size is still 496 × 186 points and the whole pill is drawn ([Q34](questions.md)). Unproven in `proof.md`, *Run 2*: a known risk, checked by hand before the merge ([Q42](questions.md), *Risk*).
- A12: `NSScreen::mainScreen`, read in Myna while another app is in front, names one screen in a stable way, and it is the screen the pill shows on before this change. AppKit defines it as the screen of the window with keyboard focus, not the screen with the menu bar, so it can differ from the first screen. probe needed: the probe of A4 also prints the frame of `NSScreen::mainScreen` and of the first screen in each case, with the frontmost app once on each screen. Unproven in `proof.md`, *Run 2*: a known risk, checked by hand before the merge ([Q42](questions.md), *Risk*). The hand check records the screen for AC25.
- A14: At every Position the placed window is inside the visible frame of the screen it is placed on, because each gap is larger than the 8-point margin. So a placement never asks AppKit for a frame under the menu bar or the Dock, on any screen ([Q30](questions.md)). settled: `src-tauri/src/pill.rs:89`, `src-tauri/src/pill.rs:97`
- A15: `Do::Offer` is the only call state that shows a pill when no meeting records. `Do::Fresh` shows a second offer while a recording goes on, and `Do::Back` and `Do::Countdown` follow a recording. So "a call's offer" in [Q5](questions.md) is the `Do::Offer` arm, and the other arms are its "later call states during a meeting". settled: `src-tauri/src/calls.rs:108`, `src-tauri/src/calls.rs:123`, `src-tauri/src/lib.rs:1090`
- A16: `watch_calls` runs on its own thread and holds no lock at the `Do::Offer` arm, so it can read the saved look and call `pill::place` there. settled: `src-tauri/src/lib.rs:1066`, `src-tauri/src/lib.rs:1085`
- A17: `pill::setup` runs on the main thread during the app's setup, after the database is open, so the launch placement can read the saved look right after it. settled: `src-tauri/src/lib.rs:1900`, `src-tauri/src/lib.rs:1902`
- A18: `objc2-app-kit` gives `NSApplicationDidChangeScreenParametersNotification` with the `NSApplication` feature that `src-tauri/Cargo.toml:37` already turns on, so the observer needs no new crate or feature. settled: `src-tauri/Cargo.toml:37`
- A19: The frontmost app's pid can be read with no new feature. The typed `NSRunningApplication::processIdentifier` needs the `libc` feature of `objc2-app-kit`, which `src-tauri/Cargo.toml:37` doesn't turn on, so the read sends the message itself: `objc2::msg_send![&app, processIdentifier]`, an `i32`, as `pill.rs` already sends messages. settled: `src-tauri/Cargo.toml:37`, `src-tauri/src/pill.rs:61`
