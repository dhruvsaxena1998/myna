# Design

The window gets one size in `tauri.conf.json`, the page anchors the pill 8 points inside it, and `pill.rs` gets the placement: pure functions for every decision, and thin AppKit and Accessibility code around them. Words are defined in [context.md](context.md#glossary).

Keep the new concurrency to what this file names: one short thread per placement for the focused-window read, and one new lock. The tier is high because of them (`spec.md`, *Risk*). The poll keeps its loop and its hover test, and its main-thread closure gets one call, `away` (*The screen change*). `pill_frame`, `look::glass`, `src/lib/pillFrame.ts` and `src/lib/Pill.svelte` stay as they are.

## Outputs

| File | What |
|---|---|
| `src-tauri/tauri.conf.json` | The `pill` window: `width` 496, `height` 186. Every other field stays. |
| `src/routes/pill/+page.svelte` | The `.spot` rules: 8 points from the window's edge in place of 24 and 12. Nothing else. |
| `src-tauri/src/pill.rs` | The constants, the pure functions, the focused-window read, the new `place`, the screen-change observer in `setup`, the dragged flag in the poll, and the tests. |
| `src-tauri/src/lib.rs` | `pill_look_set` calls `pill::place` after `set_look` succeeds, when the Position changed (AC26). |
| `tests/pill-window.node-test.mjs` | New. Reads `src-tauri/tauri.conf.json` (AC1). `pnpm test:unit` runs it. |
| `tests/pill-window.spec.ts` | New. AC4 to AC9, in a 496 × 186 viewport, with the helpers of `tests/pill-fixture.ts` and `tests/pill-frame.ts`. |
| `tests/pill.spec.ts`, `tests/pill-states.spec.ts`, `tests/calls.spec.ts` | Each `setViewportSize({ width: 720, height: 100 })` becomes 496 × 186 (`tests/pill.spec.ts:354`, `tests/pill-states.spec.ts:128` to `475`, `tests/calls.spec.ts:190`), and each bound that names 720, 100, 24 or 12 as the window's follows (AC14). The test `sits against the edges of its position, in both styles` expects 8 points. `tests/meeting.spec.ts` sets no 720 × 100 viewport: change it only where a bound names the old window. |
| Docs | The wiki page of `context.md`, and `README.md`'s pill line: it shows on the screen you type on, a new Position moves it at once, and it stays on a screen when the screens change. |

`src-tauri/src/session.rs`, `src-tauri/src/meeting_session.rs`, `src-tauri/src/storage.rs`, `src-tauri/src/look.rs`, `src/lib/` and `src-tauri/capabilities/` don't change.

## Order of steps

1. The window and the page. Set the size in `tauri.conf.json`, change the `.spot` rules, and move the specs to the new viewport. Done when: AC1 and AC4 to AC14 pass.
2. The pure placement in `pill.rs`: `frame`, `flip`, `screen_of`. Done when: `cargo test pill::` passes AC2 and AC15 to AC21.
3. The focused-window read and the new `place`, with the ticket. Done when: AC27 passes, AC22, AC23, AC43 and AC45 hold on a reading, and in `pnpm tauri dev` a dictation on a second screen shows the pill there.
4. `pill_look_set` calls `place`. Done when: AC26 holds on a reading, and in `pnpm tauri dev` a new Position moves a meeting pill.
5. The screen change: the dragged flag in the poll, `after_screens`, `clamp`, and the observer in `setup`. Done when: `cargo test pill::` passes AC28 to AC34, and AC35 holds on a reading.
6. The docs. Done when: AC42 holds on a reading.
7. The checks under *Checks before the builder reports*.

## The page

Today `.spot` is `position: fixed` with `bottom: var(--sp-5)`, `top: var(--sp-3)` and `right: var(--sp-5)` (`src/routes/pill/+page.svelte:239` to `243`). The gaps move to Rust, so the page keeps only the margin:

- `.bottom, .bottom-right { bottom: 8px; }`, `.top, .top-right { top: 8px; }`, `.bottom-right, .top-right { right: 8px; }`.
- `.bottom, .top` keep `left: 0; right: 0; justify-content: center`.
- The slide (`translate: 0 8px`, and `0 -8px` at the top) stays. It runs inside the margin.

The pill's `max-width: 480px` (`src/lib/Pill.svelte:132`) is the inner area's width, so no state reaches the margin. `rect()` sums offsets up to the window, so the click rects need no change.

## `pill.rs`: constants and pure functions

All of these take and return plain rects and points, with no window, so the tests need no AppKit object. Name them as below, or keep the test names of `spec.md` if a name changes.

- `MARGIN` is 8. `GAP_BOTTOM` and `GAP_RIGHT` are 24. `GAP_TOP` is 12. The page's 8 px and `MARGIN` are the same number: say so in a comment at both.
- `frame(visible: NSRect, place: &str, size: NSSize) -> NSRect`: the window's frame, with `size` unchanged. AppKit's y grows upward.
  - x, centred: `visible.x + (visible.w − size.w) / 2`. x, right: `visible.x + visible.w − GAP_RIGHT + MARGIN − size.w`.
  - y, bottom: `visible.y + GAP_BOTTOM − MARGIN`. y, top: `visible.y + visible.h − GAP_TOP + MARGIN − size.h`.
  - A `place` that ends in `right` is a right Position, one that starts with `top` is a top Position, and anything else is `bottom`, as today (`src-tauri/src/pill.rs:83`).
- `flip(at: NSPoint, first_height: f64) -> NSPoint`: `(at.x, first_height − at.y)`. The first screen is `NSScreen::screens()[0]`, the one with the menu bar.
- `screen_of(centre: Option<NSPoint>, frames: &[NSRect], main: usize) -> usize`: the index of the first frame that holds `centre`, else `main`.
- `clamp(pill: NSRect, visible: NSRect) -> (f64, f64)`: the smallest move, per axis, that puts `pill` inside `visible`; `(0, 0)` when it is inside. When `pill` is wider or taller than `visible`, its left or bottom edge goes to `visible`'s.
- `after_screens(window: NSRect, placed: Option<Placed>, dragged: bool, hit: Option<[f64; 4]>, screens: &[(NSRect, NSRect)]) -> Move`, where a screen is its frame and its visible frame, and `Move` is `Place(String)`, `By(f64, f64)` or `Stay`:
  - no placement was asked for since launch (`want` is none): `Stay` (AC29).
  - not `dragged`: `Place(want)` (AC28). `want` is the Position of the newest placement asked for (*One source: the Position*); pass it in beside `placed`.
  - `dragged`, and `hit` is none: `Place` (AC33).
  - `dragged`, with a `hit`: turn the click rect into screen coordinates with `window` (the reverse of `inside`, `src-tauri/src/pill.rs:184`). Its centre is in no screen's frame: `Place` (AC32). Else `By(clamp(...))` on that screen's visible frame, or `Stay` when the move is zero (AC30, AC31).
- `hit` is the first click rect. A meeting pill has one, its whole shell (`src/routes/pill/+page.svelte:209`), and only a meeting pill is dragged.

## `pill.rs`: the state

One new static beside `POLL`, under one lock:

```rust
struct Placing {
    ticket: u64,            // the newest placement asked for
    want: Option<String>,   // its Position
    placed: Option<Placed>, // the last placement applied: the window's origin
    dragged: bool,          // the poll saw the window away from `placed`
}
```

- `ask(place) -> u64` raises `ticket`, stores `place` in `want` and returns the ticket. `newest(t) -> bool` is true only for the newest ticket. AC27's test asks twice and checks that only the second ticket is the newest.
- `applied(origin)` stores `placed` and clears `dragged`.
- `away(origin) -> bool` is true when `origin` is more than 0.5 points from `placed`'s origin on either axis; it sets `dragged` when true. With no `placed` it is false. AC34's test calls `applied`, `away` with a far origin, then `applied` again.
- Hold this lock for the read or the write only. Never hold it across `run_on_main_thread`, an Accessibility call or the `POLL` lock.

### One source: the Position

The Position is kept in three places: the database (`pill_place`), the page (`look.place`, from `pill-look`) and Rust's memory (`Placing.want`).

- **The single point** where a new Position takes effect is `set_look`'s write of `pill_place`. A start reads the Position from the database (`src-tauri/src/session.rs:627`), and `pill_look_set` passes on the value it just saved.
- **The order** in `pill_look_set`: save, emit `pill-look`, `place`. `place` stores `want` in `ask`, in the same call, before the read starts. So `want` is always the Position of the newest placement asked for, and a screen change places with `want`, never with a Position kept from an applied placement.
- **The save is refused:** the `?` returns before the emit and the `place`. All three places hold the old Position.
- **A placement is superseded by a newer ticket:** the newer `ask` already stored its own Position in `want`, and that placement is the one applied.
- **A placement returns early with no screen:** `applied` isn't called, and `want` already holds the new Position. A later screen change places at it, where the page draws.
- **A style-only save** (AC26) emits and doesn't place: the Position is the same in all three places.

## `pill.rs`: the focused-window read

`focused_centre() -> Option<NSPoint>`, in Accessibility's coordinates (from the top left of the first screen). It runs off the main thread only.

1. The frontmost app's pid: `NSWorkspace::sharedWorkspace().frontmostApplication()`, as `src-tauri/src/session.rs:1367` reads it.
2. `AXUIElementCreateApplication(pid)`, then `AXUIElementSetMessagingTimeout(app, 0.1)` before any read.
3. `AXUIElementCopyAttributeValue(app, "AXFocusedWindow")`, then `AXUIElementSetMessagingTimeout(window, 0.1)`: the timeout is per element (AC22). Then `AXPosition` and `AXSize` of that window, each through `AXValueGetValue` (a `CGPoint` and a `CGSize`).
4. The centre is the position plus half the size.

Any step that returns no value, an error or a value of another type gives `None`. Release every Core Foundation value the function copies. Declare the functions in an `extern "C"` block in `pill.rs`, the way `src-tauri/src/permissions.rs:121` declares `AXIsProcessTrusted`; the framework is already linked. Don't call `AXIsProcessTrusted` first: without the permission the read fails, and that is the same `None`.

## `pill.rs`: `place`

`place(app, place)` keeps its signature, so `session.rs` and `meeting_session.rs` don't change.

1. `let t = ask(place.clone());`
2. Spawn a thread. In it: `let centre = focused_centre();`, then `app.run_on_main_thread(...)`.
3. On the main thread: return when `!newest(t)`. Read `NSScreen::screens(mtm)` and `NSScreen::mainScreen(mtm)`; with no screen, return. Flip `centre` with the first screen's height, pick the screen with `screen_of` (its `main` is the main screen's index, or 0), compute `frame(screen.visibleFrame(), &place, ns.frame().size)`, call `ns.setFrameOrigin(...)`, then `applied(origin)`.

Only the origin is set: the size is the config's (AC2, AC3). Nothing here makes the window key, orders it to the front or activates Myna (AC43). The thread lives for one read, at most 0.3 s (three reads of 0.1 s), and owns nothing but the `AppHandle` clone and the Position.

## `pill.rs`: the screen change

- **The dragged flag.** In the poll's main-thread closure (`src-tauri/src/pill.rs:166`), after the hover test, call `away(ns.frame().origin)`. The poll runs while a click rect is set, which covers every meeting pill.
- **The observer.** In `setup`, on `NSNotificationCenter::defaultCenter()`, add one observer for `NSApplicationDidChangeScreenParametersNotification` with a block, on the main queue, and `std::mem::forget` it, as `src-tauri/src/fnkey.rs:254` to `266` does for the wake notifications. `setup` needs the `AppHandle` for it: take it from the window (`w.app_handle()`).
- **The block,** on the main thread: read the window's frame, the `Placing` state, the first click rect from `POLL` and the screens, and call `after_screens`. `Place(p)` calls `place(app, p)`. `By(dx, dy)` calls `setFrameOrigin` with the moved origin, in one step with no animation, and leaves `dragged` set. `Stay` does nothing.
- Take the `POLL` lock and the `Placing` lock one after the other, never one inside the other.

A known limit, accepted as [Q8](questions.md)'s recommended option and carried in `spec.md` *Out of scope*: macOS may move the window itself between the screen change and the notification. If a poll pass runs in that gap, a pill at its Position counts as dragged and is clamped where macOS put it. It is still on a screen, and the next dictation or recording places it. A5's probe measures whether a pass can land in that gap.

## `lib.rs`

In `pill_look_set` (`src-tauri/src/lib.rs:523`), read the saved Position with `pill::look` before `set_look(...)?`. After the save and the `pill-look` emit, call `pill::place(&app, place)` only when the new Position differs from the saved one ([Q7](questions.md)). Clone `place` for the emit. The `?` already returns before both when the save is refused (AC26).

## Tests

- **Rust,** in `pill.rs`'s `tests` module: the test names of `spec.md`. Build rects with `NSRect::new`, as the existing tests do (`src-tauri/src/pill.rs:244`). The tests of `Placing` share one static with each other, as the poll's test does with `POLL`: put every step that touches it in one test function per criterion and make each test start from `applied(...)`, or give the functions a `&mut Placing` and keep the static only in the callers. The second form is safer under `cargo test`'s threads: prefer it.
- **A test never holds a lock while it calls code that takes the same lock** (`AGENTS.md`, *Tests*).
- **Playwright:** the viewport stands for the window. Measure the pill with `box(page)` of `tests/pill-fixture.ts`, play rows with `rows({ worst: true })`, and read frames with `lastFrame(page)`.
- **Node:** `tests/pill-window.node-test.mjs` reads the JSON with `node:fs`, finds the window by `label`, and asserts the three fields.

## Checks before the builder reports

1. The gate of `.claude/factory/config.md`, every row, each with its time limit.
2. `grep -rn "720" tests/pill*.ts tests/calls.spec.ts tests/meeting.spec.ts src/routes/pill src-tauri/src/pill.rs` shows no 720 that means the window (AC14). The existing tests of `pill.rs` (lines 243 to 256) build 720 × 100 frames: move them to 496 × 186.
3. `grep -rn "setFrame\b\|setContentSize\|set_size" src-tauri/src` shows no call on the pill's window (AC3). `look.rs`'s `setFrame` is on a glass view.
4. In `pnpm tauri dev`, by hand, with the results in `build.md`: each Position with a dictation (the gaps look as before); a new Position during a meeting; a dictation on a second screen when one is at hand; a drag of the meeting pill still works. Stop the dev app afterwards and list no process as left running.
5. The criteria marked `[after apply]` are the owner's: list them in `build.md` as not run.
