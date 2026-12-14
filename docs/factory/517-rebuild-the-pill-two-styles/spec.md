---
id: 517
title: "Slice 1a: The click area and the glass"
issue: https://github.com/dhruvsaxena1998/myna/issues/517
created: 2026-12-14
---

## Summary

Slice 1a of #576 ([Q27](questions.md), [Q28](questions.md)). On today's [pill](context.md#glossary), in today's four [styles](context.md#glossary), every button that shows takes clicks, also after the clock gets a new digit, and the window lets clicks through everywhere else. The page reports its [click rects](context.md#glossary) and its glass rects in one message, [`pill_frame`](context.md#glossary), and the Liquid Glass behind the pill no longer fades when buttons appear.
Out of scope: the two new styles, the row of slots and everything else of slice 1 (#581), the window (#577), the drag (#578), the live card (#579).
Risk tier: high. 28 criteria: 18 by test, 8 by reading, 2 after apply.

## Problem

The pill is the small panel that shows what Myna does while someone dictates or records a meeting. Three things break for its user today ([#517](https://github.com/dhruvsaxena1998/myna/issues/517), [Q28](questions.md)):

- After the meeting clock goes from 9:59 to 10:00 the Stop button can stop taking clicks. The page measures the click area only when a hand-kept list of values changes (`src/routes/pill/+page.svelte`, `hit`), and the clock is not in the list.
- A change of [Position](context.md#glossary) in Settings while a meeting pill shows moves the pill, and the click area stays at the old place, for the same reason.
- With Liquid Glass on, the glass fades out and in when the thumbs buttons or a meeting pill appear, because Rust removes and recreates every glass view when their number changes (`src-tauri/src/look.rs`, `glass`).

Two more faults are in the code and have the same cause, two messages measured at different times:

- The page measures with `getBoundingClientRect`, which a slide moves. It measures again when the slide ends, and a measure taken in between is 8 points off the buttons.
- In Rust, when the click rect is cleared and set again before the [poll](context.md#glossary) has seen the clear, a second poll thread starts (`src-tauri/src/pill.rs`, `pill_hit`).

## What changes

How: [design.md](design.md).

- **Every button takes clicks, at every size of the pill.** The click area follows the pill whenever its size or place changes: a new digit on the clock, Stop?, the thumbs buttons, Fix it, a new Position or style while the pill shows.
- **The window lets clicks through everywhere else:** when no pill shows, and while a dictation state with no buttons shows, also over a recording.
- **With Liquid Glass on, the glass stays behind the pill.** It doesn't fade when the thumbs buttons or a meeting pill appear, it takes a new size at once, and it takes a new tint at once.
- **The pill looks and behaves as today.** The four styles (Capsule, Orb, Waveform, Card), every state and its words, the [thumbs segment](context.md#glossary) beside the pill, the [meeting pill](context.md#glossary) drawn as Capsule, the times after which each state hides, what each button does, the drag of a meeting pill, the Settings preview, the window (720 × 100 points) and the pill's place in it all stay.

## Must never happen

Neither item is of class security or data loss: the pill draws state, and this job stores nothing. So no item needs a fault matrix.

1. **A button that shows on the pill doesn't take a click** ([Q28](questions.md), [#517](https://github.com/dhruvsaxena1998/myna/issues/517)). Failure states:
   - the clock gets a new digit, 9:59 to 10:00: [AC32](#the-click-area-and-the-glass)
   - the thumbs buttons appear, or Fix it appears after thumbs down: [AC30](#the-click-area-and-the-glass)
   - a meeting pill changes state or width (Stop?, Call ended, Transcribe): [AC31](#the-click-area-and-the-glass)
   - several changes land in one animation frame: [AC35](#the-click-area-and-the-glass)
   - the pill is sliding in when it is measured: [AC34](#the-click-area-and-the-glass)
   - the Position or the style changes while a pill shows ([Q18](questions.md)): [AC62](#the-click-area-and-the-glass)
   - several states follow each other within 200 ms ([Q19](questions.md)): [AC70](#the-click-area-and-the-glass)
   - a dictation shows over a recording and then goes: [AC71](#the-click-area-and-the-glass)
   - the pointer moves from one click rect to another: [AC39](#the-click-area-and-the-glass), [AC40](#the-click-area-and-the-glass)
   - rects are cleared and set again before the poll has seen the clear: [AC41](#the-click-area-and-the-glass)
2. **The pill's window blocks a click on the app underneath, where no button and no meeting pill is drawn** ([Q28](questions.md), [#517](https://github.com/dhruvsaxena1998/myna/issues/517)). Failure states:
   - the pill has gone: [AC33](#the-click-area-and-the-glass)
   - a dictation state with no buttons shows: [AC33](#the-click-area-and-the-glass)
   - a dictation state with no buttons shows over a recording: [AC71](#the-click-area-and-the-glass)
   - no rect is set while the poll's last pass runs: [AC39](#the-click-area-and-the-glass), [AC41](#the-click-area-and-the-glass)
   - the pill goes while the pointer is over a button, so the window is taking the mouse: [AC73](#the-click-area-and-the-glass)

## Acceptance criteria

Words: [context.md](context.md#glossary). A pill that has [gone](context.md#glossary) is one that shows nothing; the [hidden](context.md#glossary) recording pill still shows and takes clicks. An element's box is its `getBoundingClientRect()` once it has settled, with no slide running. A click rect is in whole points, so it is compared with the box within 1 point. A glass rect keeps the box's fractions, so it is compared within 0.25 points ([Q35](questions.md)). The selectors are in [design.md](design.md#selectors-the-tests-use).

- **Today's dictation states with no buttons:** Listening, Writing, Cleaning up, Added, Added without cleanup, Error.
- **Today's meeting states:** Call detected; Recording; Stop?; Paused; Paused with Stop?; Hidden; Hidden, paused; Call ended; Transcribe with Local and a provider; Transcribe now; Writing up notes; Notes saved; Notes failed with Try again; Notes failed with an unread pick.

### The click area and the glass

| AC | Check | Criterion |
|---|---|---|
| AC30 | [test] | In each of the four styles, while the Ask shows, the `hits` of the last `pill_frame` contain the box of each thumbs button. After thumbs down they contain the pressed button and Fix it. Proved by: `tests/pill.spec.ts`, `the thumbs buttons are inside the click rects`. |
| AC31 | [test] | In each of today's meeting states, once the pill has settled, the `hits` of the last `pill_frame` are one rect equal to the meeting pill's box, within 1 point. The same holds for Recording with each of the four styles stored. Proved by: `tests/meeting.spec.ts`, `a meeting pill's click rect is the pill`. |
| AC32 | [test] | When the recording's clock goes from 9:59 to 10:00 and the pill gets wider, a later `pill_frame` has the rect of the wider pill, and the Stop button's box is inside it. Proved by: `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00`. |
| AC33 | [test] | The `hits` of the last `pill_frame` are empty once the pill has gone, and in each of today's dictation states with no buttons, in each of the four styles. Proved by: `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone`. |
| AC34 | [test] | With Reduce Motion off and Liquid Glass off, at least one `pill_frame` with a click rect is sent between the `meeting` event that starts a Recording pill's slide and the moment the pill has settled, and in every one of them the click rect's `y` and `h` are those of the settled meeting pill's box, within 1 point. No `pill_frame` has to follow the end of the slide. Proved by: `tests/meeting.spec.ts`, `the rects are layout coordinates, not moved by the slide`. |
| AC35 | [test] | The page sends at most one `pill_frame` per animation frame: when a `meeting` event, a `pill-look` event with a new Position and a `look` event arrive in the same task while Recording shows, no two `pill_frame` calls fall in one animation frame, and the click rect of the last one equals the meeting pill's box, within 1 point. Proved by: `tests/meeting.spec.ts`, `one pill_frame per animation frame at most`. |
| AC36 | [test] | With Liquid Glass on, the `glass` of every `pill_frame` is the [glass list](context.md#glossary): three rects, for the dictation pill, the thumbs segment and the meeting pill, in that order. Each element that is drawn has its box, within 0.25 points, and as `radius` the smallest of its corner radius, half its width and half its height: 20 for the Capsule pill, 16 for Orb, 14 for Waveform, 18 for Card, 17 for the hidden recording pill. `shown` is true for the dictation pill while a dictation state or the Ask shows, for the thumbs segment while the Ask shows, and for the meeting pill while it shows; else it is false, also for an element that is not drawn. With Liquid Glass off, `glass` is empty. Proved by: `tests/pill.spec.ts`, `Liquid Glass: the glass rects are the pill, the thumbs segment and the meeting pill`. |
| AC37 | [test] | With Liquid Glass on, on the change from Added to the Ask, the dictation pill's glass rect is the same in every `pill_frame` from before the change to after it, within 0.25 points, with `shown` true throughout, and the `glass` has three rects throughout. Proved by: `tests/pill.spec.ts`, `Liquid Glass: the pill's glass rect stays when the thumbs buttons appear`. |
| AC38 | [test] | The pill page never calls `pill_hit` or `glass_set`. Proved by: `tests/pill.spec.ts`, `the pill page reports only pill_frame`. |
| AC62 | [test] | While Recording shows, after a `pill-look` event with a new Position the `hits` of the last `pill_frame` are the meeting pill's box at its new place, within 1 point. While the Ask shows, after a `pill-look` event that changes the style from Capsule to Card the `hits` contain the box of each thumbs button at its new place, and with Liquid Glass on the glass rects of the dictation pill and the thumbs segment have the new boxes, within 0.25 points, and the radius 18. Proved by: `tests/pill.spec.ts`, `the rects follow a new Position and a new style`. |
| AC63 | [test] | With Liquid Glass on and the pill showing, a `look` event that changes only the highlight colour, with every rect unchanged, makes the page send one more `pill_frame`. A `look` event that turns Liquid Glass off sends one with an empty `glass`. Proved by: `tests/pill.spec.ts`, `Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away`. |
| AC64 | [test] | With Liquid Glass on, after the change from Recording to Stop?, a change to a wider pill, and after the change back, a change to a narrower pill, every `pill_frame` sent after each change has the meeting pill's new box as its glass rect, within 0.25 points: the glass takes each new width at once ([Q13](questions.md)). Proved by: `tests/meeting.spec.ts`, `Liquid Glass: the glass takes a wider and a narrower pill at once`. |
| AC70 | [test] | After Listening, Writing, Added and the Ask are sent 50 ms apart, the `hits` of the last `pill_frame` contain the box of each thumbs button ([Q19](questions.md)). Proved by: `tests/pill.spec.ts`, `a quick run of states ends with the thumbs buttons inside the click rects`. |
| AC71 | [test] | While Recording shows, a Listening that starts makes the `hits` of the last `pill_frame` empty. Once the dictation has gone, they are one rect equal to the meeting pill's box, within 1 point. Proved by: `tests/meeting.spec.ts`, `a dictation over a recording takes the click rect away and gives it back`. |
| AC39 | [test] | In Rust, the pointer counts as over the pill when it is inside any one of several rects, and never when no rect is set. Proved by: `src-tauri/src/pill.rs`, `the_pointer_is_over_any_of_several_rects`. |
| AC40 | [test] | In Rust, `pill-hover` is due only when the window starts or stops taking the mouse: a pointer that moves from one rect to another gives no event. Proved by: `src-tauri/src/pill.rs`, `pill_hover_is_sent_only_when_the_window_starts_or_stops_taking_the_mouse`. |
| AC41 | [test] | In Rust, the poll starts when rects are set and no poll runs, doesn't start again while one runs (also when the rects were cleared and set again before the poll's next pass), and ends on the pass that finds no rect. Proved by: `src-tauri/src/pill.rs`, `the_poll_starts_once_and_ends_when_no_rect_is_set`. |
| AC73 | [reading] | The poll's thread takes the rects of each pass from `pass`, and decides with `over` and `hover`: it has no other test of the pointer. On the pass that finds no rect it makes the window ignore the mouse, sends `pill-hover` with `false` when the window was taking the mouse, and then ends. |
| AC42 | [reading] | `pill_frame` applies the click rects and the glass in the one call. It is a command with no `async`. It takes the look from memory and never locks the database. `look_set` refreshes that look before it sends `look`, and the app's setup fills it once. |
| AC43 | [reading] | In `look::glass`, a change in the number of rects keeps the glass views that stay: it removes only the extra views and adds only the missing ones. |
| AC44 | [reading] | `glass_set` and Settings' use of it are unchanged. `pill_hit` is gone from Rust, from `generate_handler!` and from `tests/tauri.ts`. |
| AC45 | [after apply] | In the installed app with Liquid Glass on: when the thumbs buttons appear after a dictation, when a meeting pill appears, and when a recording pill shows Stop?, the glass behind the pill doesn't fade out and in, and no glass shows past the pill's edge once it has settled. The edge is checked with Glass opacity at its clear end, over a white window, at the three moments above and after dictations of three different lengths, since a line of glass comes and goes with the pill's width ([Q35](questions.md), A13). |
| AC46 | [after apply] | In the installed app: with each of the four styles picked, a click on thumbs up after a dictation rates it. During a recording a click on hide, pause and stop each works. |

### What stays as it is

| AC | Check | Criterion |
|---|---|---|
| AC55 | [test] | A press and a move of 4 points or more on a meeting pill, outside its buttons, calls `plugin:window\|start_dragging` once. Proved by: `tests/meeting.spec.ts`, `a drag on a meeting pill moves the window as today`. |
| AC59 | [reading] | The change has no database migration and adds or renames no `setting` key. `STYLES` in `src-tauri/src/pill.rs` keeps its four values, `tauri.conf.json` keeps the pill window at 720 × 100, and `pill::place` is unchanged. |
| AC60 | [reading] | The change has no `src/routes/prototype-pill/` folder and no `pill_drag` command. |
| AC61 | [reading] | The pages under `## Wiki pages` of [context.md](context.md#wiki-pages) say what the pill does after this change, the **Code:** line of `04-dictation.md` has `src/lib/pillFrame.ts`, and `docs/adr/` has the ADR of [context.md](context.md#new-adr). |
| AC72 | [reading] | `src/lib/Pill.svelte`, `src/lib/PillLook.svelte` and `src/lib/look.ts` are unchanged. In `src/routes/pill/+page.svelte` the markup and the CSS change only where the measuring needs an element reference or loses its `ontransitionend` handler: the two spots, the thumbs segment, the buttons, the events and the timers stay. |

## Out of scope

- The rest of slice 1, which is AC1 to AC29, AC47 to AC54, AC56 to AC58 and AC65 to AC69 of the slice 1 spec (this pack at commit `e9785105`): #581.
- A wide pill that pushes the thumbs segment out of the window. The thumbs segment stays beside the pill, so a pill wider than about 500 points still does that until #581 puts the buttons in the row ([Q29](questions.md)).
- A glass rect that runs ahead of a pill on a width spring. Today's pill changes width in one frame, so the glass rect is the pill's box on every frame. The rule for a spring ([Q13](questions.md)) is #581's.
- The fixed 480 × 170 window, placing per Position and screen: #577. The drag's lift and `pill_drag`: #578. The live card and its lines: #579.

## Risk

Tier: **high**.

- High, *Concurrency*: the poll's `thread::spawn` and its `Mutex` move from `pill_hit` to `pill_frame`, and a new lock holds the look in memory.
- Medium, *IPC*: the command `pill_frame` is added and `pill_hit` is removed.

No row of *Stored data* matches: `STYLES` and the `setting` keys stay as they are (AC59). `src/lib/pillFrame.ts` is used by one route, so *Shared frontend state* doesn't match.

## Assumptions

The ids are those of the slice 1 spec, so `proof.md` still names them. A1, A4, A5, A7 and A8 were about #581's parts and are gone.

- A2: A click rect in layout coordinates (offsets summed up to the window, unscaled) is what Rust's inside test expects: CSS pixels from the window's top left. settled: `src-tauri/src/pill.rs:144`. The page never scrolls and the window is never zoomed, so the two are the same numbers.
- A3: The native Liquid Glass view takes a new frame on every animation frame, and a change from one rect to none and back, without a flicker. probe needed: on macOS 26 with Liquid Glass on, in a dev build, call `look::glass` for the pill window 60 times a second for 2 s with one rect whose width changes from 200 to 320 points, then with the rect's `shown` going false and true, and watch a screen recording for a flicker or a fade. (`proof.md`, run 1: holds.)
- A6: Playwright runs every spec in WebKit with Reduce Motion on, which sets the slide's duration to 0, so a test of the slide must turn it off first. settled: `playwright.config.ts:6`, `design/tokens.css:404`.
- A9: `requestAnimationFrame` runs on every frame in the real pill window: a panel that never becomes key, ignores the mouse and shows while another app is in front. Every `pill_frame` is sent from a `requestAnimationFrame`. probe needed: in a dev build, start a dictation with another app in front, and log from the pill page the number of `requestAnimationFrame` callbacks per second for 3 s while Listening shows; it must stay at 55 or more. (`proof.md`, run 1: holds.)
- A10: `pill_frame` calls reach Rust in the order the page sent them, so a late older call can't leave a stale click rect. probe needed: in a dev build, send a counter with each call of a sync command shaped like `pill_frame`, 5 calls per animation frame for 6 s, log it in the command, and check it never goes down. (`proof.md`, run 1: holds, for a command with no `async`.)
- A11 said that a glass rect in whole points leaves no glass edge to see. It is wrong (`proof.md`, run 2) and is gone: A13 takes its place ([Q35](questions.md)).
- A12: The offsets of today's elements sum to their place in the window: `.hud` and `.ask` inside `.anchor` (`position: relative`), inside `.spot` (`position: fixed`), and the meeting pill's `.hud` inside its `.spot`. settled: `src/routes/pill/+page.svelte:297` (`.anchor`), `:304` (`.ask`, `position: absolute`), `:322` (`.spot`). The slide is the `translate` property on `.spot` (`:323`), which offsets don't include.
- A13: A glass rect that keeps fractions, the element's `getBoundingClientRect` with the slide's `translate` taken out, leaves no line of glass beside the settled pill at any width, and doesn't move while the pill slides. Three parts are settled. `look::Glass` takes fractions (`src-tauri/src/look.rs:120`). `.spot` is the only element around the pill and the thumbs segment with a `translate`, and none has a `transform` (`src/routes/pill/+page.svelte:323`). With Liquid Glass on the CSS runs no slide at all (`:332`, set by `applyLook`, `src/lib/look.ts:19`), so in the app the translate taken out is 0 whenever a glass rect is sent, and the rect is today's. `proof.md` run 2 saw no line with `getBoundingClientRect` at five widths, as its control and not as its subject. probe needed: in a dev build on macOS 26 with Liquid Glass on and Glass opacity at its clear end, show Listening in Capsule at the bottom Position over a white window, with the glass rect measured as `design.md` *`glassRect`* says; set the pill's width to 300.25, 300.5, 300.75, 301.5 and 320.875 points in turn, take a screenshot of each at the screen's 2x scale, and check that no lighter line shows along the pill's left or right edge. Then remove `data-liquid` from `<html>` so the slide runs, show a Recording pill with Reduce Motion off, log the meeting pill's glass rect on every animation frame of the slide, and check that `y` is the same in each, within 0.25 points, and equal to the settled pill's.
