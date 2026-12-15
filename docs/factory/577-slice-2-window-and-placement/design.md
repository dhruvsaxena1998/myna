# Design

Slice 2a: the window gets one size in `tauri.conf.json`, the page anchors the pill 8 points inside it, and `pill::place` computes the window's frame with one pure function, so that the pill keeps today's gaps on the main screen. Words are defined in [context.md](context.md#glossary).

Add no thread, no lock, no command and no event. The tier is low because of that (`spec.md`, *Risk*), and a build that adds one raises it. `pill_frame`, the poll, `POLL`, `setup`, `look::glass`, `src/lib/pillFrame.ts` and `src/lib/Pill.svelte` stay as they are.

## Not in this slice

These belong to slice 2b ([slices.md](slices.md)). Build none of them, and leave no stub, flag or unused function for them:

- The focused-window read through Accessibility, `flip`, `screen_of`, and a placement on any screen but the main screen.
- Placing again: `pill_look_set` calling `place`, the ticket, the `Placing` state and its lock.
- The screen change: the observer for `NSApplicationDidChangeScreenParametersNotification`, the dragged flag in the poll, `after_screens` and `clamp`.
- A call's offer placed at launch and when it shows.

## Outputs

| File | What |
|---|---|
| `src-tauri/tauri.conf.json` | The `pill` window: `width` 496, `height` 186. Every other field stays. |
| `src/routes/pill/+page.svelte` | The `.spot` rules: 8 points from the window's edge in place of 24 and 12. Nothing else. |
| `src-tauri/src/pill.rs` | The constants, the pure function `frame`, `place` calling it, and the tests. |
| `tests/pill-window.node-test.mjs` | New. Reads `src-tauri/tauri.conf.json` (AC1). `pnpm test:unit` runs it. |
| `tests/pill-window.spec.ts` | New. AC4 to AC9, in a 496 × 186 viewport, with the helpers of `tests/pill-fixture.ts` and `tests/pill-frame.ts`. |
| `tests/pill.spec.ts`, `tests/pill-states.spec.ts`, `tests/calls.spec.ts` | Each `setViewportSize({ width: 720, height: 100 })` becomes 496 × 186 (`tests/pill.spec.ts:354`, `tests/pill-states.spec.ts:128`, `134`, `141`, `186` and `475`, `tests/calls.spec.ts:190`), and each bound that names 720, 100, 24 or 12 as the window's follows (`tests/pill.spec.ts:366`; AC14). The test `sits against the edges of its position, in both styles` (`tests/pill.spec.ts:162`) expects 8 points. `tests/meeting.spec.ts` sets no 720 × 100 viewport: change it only where a bound names the old window. |
| Docs | The wiki page of `context.md`: the window has one size, and why (AC42). `README.md` doesn't change: the user sees the pill where it is today. |

`src-tauri/src/lib.rs`, `src-tauri/src/session.rs`, `src-tauri/src/meeting_session.rs`, `src-tauri/src/storage.rs`, `src-tauri/src/look.rs`, `src/lib/` and `src-tauri/capabilities/` don't change.

## Order of steps

1. The window and the page. Set the size in `tauri.conf.json`, change the `.spot` rules, and move the specs to the new viewport. Done when: AC1 and AC4 to AC14 and AC46 pass.
2. The placement in `pill.rs`: the constants, `frame`, and `place` calling it. Done when: `cargo test pill::` passes AC2 and AC15 to AC17, and AC3, AC23, AC36 and AC43 hold on a reading.
3. The docs. Done when: AC42 holds on a reading.
4. The checks under *Checks before the builder reports*.

Steps 1 and 2 go in one commit: with only one of them the pill's gaps on the screen are wrong (8 points with step 1 alone; 40 at the bottom and right and 16 at the top with step 2 alone).

## The page

Today `.spot` is `position: fixed` with `bottom: var(--sp-5)`, `top: var(--sp-3)` and `right: var(--sp-5)` (`src/routes/pill/+page.svelte:239` to `243`). The gaps move to Rust, so the page keeps only the margin:

- `.bottom, .bottom-right { bottom: 8px; }`, `.top, .top-right { top: 8px; }`, `.bottom-right, .top-right { right: 8px; }`.
- `.bottom, .top` keep `left: 0; right: 0; justify-content: center`.
- The slide (`translate: 0 8px`, and `0 -8px` at the top) stays. It runs inside the margin.

The pill's `max-width: 480px` (`src/lib/Pill.svelte:132`) is the inner area's width, so no state reaches the margin. `rect()` sums offsets up to the window, so the click rects need no change.

## `pill.rs`: constants and the pure function

`frame` takes and returns plain rects, with no window, so the tests need no AppKit object. Name it as below, or keep the test names of `spec.md` if a name changes.

- `MARGIN` is 8. `GAP_BOTTOM` and `GAP_RIGHT` are 24. `GAP_TOP` is 12. The page's 8 px and `MARGIN` are the same number: say so in a comment at both.
- `frame(visible: NSRect, place: &str, size: NSSize) -> NSRect`: the window's frame, with `size` unchanged. AppKit's y grows upward.
  - x, centred: `visible.x + (visible.w − size.w) / 2`. x, right: `visible.x + visible.w − GAP_RIGHT + MARGIN − size.w`.
  - y, bottom: `visible.y + GAP_BOTTOM − MARGIN`. y, top: `visible.y + visible.h − GAP_TOP + MARGIN − size.h`.
  - A `place` that ends in `right` is a right Position, one that starts with `top` is a top Position, and anything else is `bottom`, as today (`src-tauri/src/pill.rs:83`).

The inner area of AC15 is the returned frame shrunk by `MARGIN` on each side. For `bottom` its bottom edge is `visible.y + GAP_BOTTOM`, 24 points above the visible frame's bottom.

## `pill.rs`: `place`

`place(app, place)` keeps its signature and its shape (`src-tauri/src/pill.rs:77` to `87`), so `session.rs` and `meeting_session.rs` don't change. Only the two lines that compute x and y change:

1. As today: get the `pill` window, and in one `run_on_main_thread` closure read `NSScreen::mainScreen(mtm)`. With no main screen, return (AC23).
2. `let to = frame(screen.visibleFrame(), &place, ns.frame().size);`
3. `ns.setFrameOrigin(to.origin);`

The window stays inside the visible frame at every Position, as today: its edge is 16 points inside at the bottom and at the right, and 4 points below the visible frame's top at a top Position (`spec.md`, A14).

Only the origin is set: the size is the config's (AC2, AC3). Nothing here makes the window key, orders it to the front or activates Myna (AC43). Correct the doc comment of `place`: it places the window on the main screen, and the page sets the pill 8 points inside the window.

## Tests

- **Rust,** in `pill.rs`'s `tests` module: the four test names of `spec.md` (AC2, AC15, AC16 and AC17). Build rects with `NSRect::new`, as the existing tests do (`src-tauri/src/pill.rs:244`). They call `frame` only, and take no lock.
- **Playwright:** the viewport stands for the window. Measure the pill with `box(page)` of `tests/pill-fixture.ts`, play rows with `rows({ worst: true })`, and read frames with `lastFrame(page)`.
- **Node:** `tests/pill-window.node-test.mjs` reads the JSON with `node:fs`, finds the window by `label`, and asserts the three fields.
- AC10 to AC13 and AC46 are proved by tests that exist (`tests/pill.spec.ts:287`, `313`, `334` and `378`, `tests/meeting.spec.ts:631`). They set no viewport and get none (`spec.md`, *Acceptance criteria*, [Q27](questions.md)); change them only where a bound names the old window.

## Checks before the builder reports

1. The gate of `.claude/factory/config.md`, every row, each with its time limit.
2. `grep -rn "720" tests/pill*.ts tests/calls.spec.ts tests/meeting.spec.ts src/routes/pill src-tauri/src/pill.rs` shows no 720 that means the window (AC14). The existing tests of `pill.rs` (lines 243 to 256) build 720 × 100 frames: move them to 496 × 186, with points that still fall inside and outside the rects.
3. `grep -rn "setFrame\b\|setContentSize\|set_size" src-tauri/src` shows no call on the pill's window (AC3). `look.rs`'s `setFrame` is on a glass view.
4. `git diff main --stat` lists no file of *Not in this slice*: no `src-tauri/src/lib.rs`, `session.rs`, `meeting_session.rs` or `storage.rs` (AC40, AC41). `git diff main -- src-tauri/src/pill.rs | grep -n "spawn\|thread::\|Mutex\|\.lock()"` shows no added line.
5. In `pnpm tauri dev`, by hand, with the results in `build.md`: each Position with a dictation (the pill is where it was before this change, with the same gaps); a meeting pill's Stop button takes a click at each Position; a drag of the meeting pill still works. Stop the dev app afterwards and list no process as left running.
