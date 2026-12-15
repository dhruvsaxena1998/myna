# Design

Slice 2b: `pill.rs` picks the screen of a placement, places the window again on a new Position and on a screen change, and clamps a dragged pill. `lib.rs` places the window at launch and when a call's offer shows. Every decision is a pure function, with thin AppKit and Accessibility code around it. Words are defined in [context.md](context.md#glossary).

Keep the new concurrency to what this file names: one short thread per placement that reads the focused window, and one new lock, `PLACING`. The tier is high because of them (`spec.md`, *Risk*). The poll keeps its loop and its hover test, and its main-thread closure gets one call, `away` (*The screen change*).

## What slice 2a built, and stays

Done in 2a, PR #595. Use these as they are, and change none of them:

- The window's size in `src-tauri/tauri.conf.json`, and the `.spot` rules of `src/routes/pill/+page.svelte`.
- `MARGIN`, `GAP_BOTTOM`, `GAP_RIGHT`, `GAP_TOP` and the pure function `frame(visible, place, size)` (`src-tauri/src/pill.rs:89` to `102`). This slice calls `frame` with the visible frame of the screen it picks.
- `pill_frame`, `POLL`, `set`, `pass`, `inside`, `over`, `hover`, `look::glass`, `src/lib/` and every Playwright spec.

## Outputs

| File | What |
|---|---|
| `src-tauri/src/pill.rs` | The pure functions `flip`, `screen_of`, `pick`, `clamp` and `after_screens`; the `Placing` state and its lock; the focused-window read; `place_on` and the new body of `place`; the screen-change observer in `setup`; the `away` call in the poll; the tests. |
| `src-tauri/src/lib.rs` | `pill_look_set` asks for a placement when the Position changed (AC26). The launch placement after `pill::setup` (AC49). The `Do::Offer` arm of `watch_calls` calls `pill::place` (AC50). |
| Docs | `04-dictation.md` and `README.md`'s pill line (line 11): the pill shows on the screen you type on, a new Position moves it at once, and it stays on a screen when the screens change. `05-meeting-capture.md`'s line on a call's offer: the offer shows at the Position on the screen of the focused window (AC42, `context.md` *Wiki pages*). |

`src-tauri/src/session.rs`, `src-tauri/src/meeting_session.rs`, `src-tauri/src/storage.rs`, `src-tauri/src/look.rs`, `src-tauri/src/calls.rs`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/`, `src/` and `tests/` don't change.

## Order of steps

1. The pure functions `flip`, `screen_of` and `pick`. Done when: `cargo test pill::` passes AC18 to AC21, AC47 and AC48.
2. The `Placing` state, the focused-window read, `place_on` and `place`. Done when: AC27 and AC34 pass, and AC22, AC23, AC36, AC43, AC45 and AC52 hold on a reading.
3. `lib.rs`: `pill_look_set`, the launch placement and the offer. Done when: AC26, AC49 and AC50 hold on a reading.
4. The screen change: `clamp`, `after_screens`, the `away` call in the poll, and the observer in `setup`. Done when: `cargo test pill::` passes AC28 to AC33, and AC35 holds on a reading.
5. The docs. Done when: AC42 holds on a reading.
6. The checks under *Checks before the builder reports*.

## `pill.rs`: the pure functions

All of these take and return plain rects, points and indexes, with no window and no lock, so the tests need no AppKit object. Name them as below, or keep the test names of `spec.md` if a name changes. A rect holds a point when `x ≤ px < x + w` and `y ≤ py < y + h`.

- `flip(at: NSPoint, first_height: f64) -> NSPoint`: `(at.x, first_height − at.y)`. The first screen is `NSScreen::screens()[0]`, the one with the menu bar (AC18).
- `screen_of(centre: Option<NSPoint>, frames: &[NSRect], main: usize) -> usize`: the index of the first frame that holds `centre`, else `main` (AC19, AC20, AC21). `centre` is already in AppKit's coordinates.
- `Which` is `Main`, `Focused` or `Own`: the screen a placement asks for.
- `pick(which: Which, window: NSPoint, focused: Option<NSPoint>, frames: &[NSRect], main: usize) -> usize`, where `window` is the centre of the pill's window:
  - `Main`: `main`.
  - `Focused`: `screen_of(focused, frames, main)`.
  - `Own`: the index of the first frame that holds `window` (AC47), else `screen_of(focused, frames, main)` (AC48). A smaller resolution that leaves `window` in no frame is this second case, with no rule of its own ([Q33](questions.md)).
- `clamp(pill: NSRect, visible: NSRect) -> (f64, f64)`: the smallest move, per axis, that puts `pill` inside `visible`; `(0, 0)` when it is inside. When `pill` is wider or taller than `visible`, its left or bottom edge goes to `visible`'s.
- `Move` is `Stay`, `By(f64, f64)` or `Place(String, Which)`.
- `after_screens(window: NSRect, want: Option<&str>, dragged: bool, hit: Option<[f64; 4]>, screens: &[(NSRect, NSRect)]) -> Move`, where a screen is its frame and its visible frame:
  - `want` is none (no placement was asked for since launch): `Stay` (AC29).
  - not `dragged`: `Place(want, Own)` (AC28, [Q6](questions.md)).
  - `dragged`, and `hit` is none: `Place(want, Focused)` (AC33, [Q4](questions.md)).
  - `dragged`, with a `hit`: turn the click rect into screen coordinates with `window`, the reverse of `inside` (`src-tauri/src/pill.rs:199`): x is `window.x + hit[0]`, y is `window.y + window.h − hit[1] − hit[3]`, with the size `hit[2]` × `hit[3]`. Its centre is in no screen's frame: `Place(want, Focused)` (AC32). Else `clamp` it on that screen's visible frame: `By(dx, dy)` (AC30), or `Stay` when the move is `(0, 0)` (AC31).
- `hit` is the first click rect. A meeting pill has one, its whole shell (`src/routes/pill/+page.svelte:209`), and only a meeting pill is dragged.

The two rules for "its screen" differ on purpose. A dragged pill's screen holds the centre of its click rect ([Q4](questions.md)). A pill at its Position has its own screen, which holds the centre of the window ([Q6](questions.md)).

## `pill.rs`: the state

One new static beside `POLL`, under one lock: `static PLACING: Mutex<Placing>`.

```rust
struct Placing {
    ticket: u64,                 // the newest placement asked for
    want: Option<String>,        // its Position
    placed: Option<(f64, f64)>,  // the last placement applied: the window's origin
    dragged: bool,               // the poll saw the window away from `placed`
}
```

The functions are methods of `Placing` that take `&mut self` or `&self`, so each test builds its own `Placing` and never touches the static. `pill.rs` already has a free function `ask` (`src-tauri/src/pill.rs:123`, the thumbs question): don't add a second one.

- `Placing::ask(&mut self, place: String) -> u64` raises `ticket`, stores `place` in `want` and returns the ticket. `Placing::newest(&self, t: u64) -> bool` is true only for the newest ticket. AC27's test asks twice and checks that only the second ticket is the newest.
- `Placing::applied(&mut self, origin)` stores `placed` and clears `dragged`.
- `Placing::away(&mut self, origin) -> bool` is true when `origin` is more than 0.5 points from `placed` on either axis; it sets `dragged` when true. With no `placed` it is false. AC34's test calls `applied`, `away` with a far origin, then `applied` again.
- **The lock rule (AC52).** Take `PLACING` for one call of one method, in a statement of its own, so the guard is dropped at the end of that statement. Never hold it across `run_on_main_thread`, an Accessibility call, a `POLL` lock or the database lock. Take `POLL` and `PLACING` one after the other, never one inside the other.

### One source: the Position

The Position is kept in three places: the database (`pill_place`), the page (`look.place`, from `pill-look`) and Rust's memory (`Placing.want`).

- **The single point** where a new Position takes effect is `set_look`'s write of `pill_place` (`src-tauri/src/pill.rs:31`). A start, the launch and a call's offer read the Position from the database, and `pill_look_set` passes on the value it just saved.
- **The order** in `pill_look_set`: save, emit `pill-look`, ask for the placement. `place_on` stores `want` in `Placing::ask`, in the same call, before the read starts. So `want` is always the Position of the newest placement asked for, and a screen change places with `want`, never with a Position kept from an applied placement ([Q13](questions.md)).
- **The save is refused:** the `?` returns before the emit and the placement. All three places hold the old Position.
- **A placement is superseded by a newer ticket:** the newer `ask` already stored its own Position in `want`, and that placement is the one applied.
- **A placement returns early with no screen:** `applied` isn't called, and `want` already holds the new Position. A later screen change places at it, where the page draws.
- **A style-only save** (AC26) emits and doesn't place: the Position is the same in all three places.

## `pill.rs`: the focused-window read

`focused_centre() -> Option<NSPoint>`, in Accessibility's coordinates (from the top left of the first screen, y downward). It runs off the main thread only (AC22).

1. The frontmost app: `NSWorkspace::sharedWorkspace().frontmostApplication()`, as `src-tauri/src/session.rs:1367` reads it. Its pid: `let pid: i32 = objc2::msg_send![&app, processIdentifier];`. The typed `processIdentifier` needs the `libc` feature of `objc2-app-kit`, which `src-tauri/Cargo.toml:37` doesn't turn on, and `Cargo.toml` doesn't change (A19). A pid of −1 (an app with no pid) gives `None`.
2. `AXUIElementCreateApplication(pid)`, then `AXUIElementSetMessagingTimeout(app, 0.1)` before any read.
3. `AXUIElementCopyAttributeValue(app, "AXFocusedWindow")`, then `AXUIElementSetMessagingTimeout(window, 0.1)`: the timeout is per element ([Q15](questions.md)). Then `AXPosition` and `AXSize` of that window, each through `AXValueGetValue` (a `CGPoint` and a `CGSize`).
4. The centre is the position plus half the size.

Any step that returns no value, an error or a value of another type gives `None`. Release every Core Foundation value the function copies, on every path. Declare the functions in an `extern "C"` block in `pill.rs`, the way `src-tauri/src/permissions.rs:119` to `122` declares `AXIsProcessTrusted`; the framework is already linked. Don't call `AXIsProcessTrusted` first: without the permission the read fails, and that is the same `None`.

## `pill.rs`: `place` and `place_on`

`place(app, place)` keeps its signature (`src-tauri/src/pill.rs:77`), so `session.rs`, `meeting_session.rs` and their test doubles don't change (AC36). Its body becomes `place_on(app, place, Which::Focused)`.

`pub fn place_on(app: &AppHandle, place: String, which: Which)`:

1. Get the `pill` window, or return. `let t = PLACING.lock().unwrap().ask(place.clone());`, as one statement, so the guard is dropped before step 3. Tauri runs a `run_on_main_thread` closure at once when the caller is on the main thread (`tauri-runtime-wry`, `send_user_message`), so the launch placement runs step 3's closure inside `place_on`: a guard kept in a `let` deadlocks the launch.
2. `Which::Main`: no read. Go to step 3 with no centre.
   `Which::Focused` and `Which::Own`: spawn a thread. In it: `let centre = focused_centre();`, then step 3. `Own` runs the read too, so that both have one path; `pick` uses the centre only when the pill's own screen is gone.
3. `app.run_on_main_thread(...)`. In the closure, in this order:
   1. Return when `!PLACING.lock().unwrap().newest(t)` (AC45). Nothing is read or moved before this check.
   2. Get the `NSWindow` and the `MainThreadMarker`. Read `NSScreen::screens(mtm)`. With an empty list, return (AC23).
   3. `main` is the index of the screen whose frame equals `NSScreen::mainScreen(mtm)`'s frame, or 0 when there is no main screen or no match.
   4. Flip `centre` with the first screen's height. `window` is the centre of `ns.frame()`. `let i = pick(which, window, centre, &frames, main);`
   5. `let to = frame(screens[i].visibleFrame(), &place, ns.frame().size);` then `ns.setFrameOrigin(to.origin);`
   6. `PLACING.lock().unwrap().applied(...)` with the origin read back from `ns.frame().origin`, not the computed one. A centred x can end in .5, AppKit may round it, and that sits on the 0.5-point limit of `away`.

Only the origin is set (AC43). Nothing here makes the window key, orders it to the front or activates Myna. The thread lives for one read, at most 0.3 s (three reads of 0.1 s), and owns nothing but the `AppHandle` clone, the Position and `which`. No code waits for it: the caller returns right after the spawn. This matters for `pill_look_set` and the screen-change block, which run on the main thread while the read may ask Myna's own Settings window.

Correct the doc comment of `place`: it places the window on the focused screen, and on the main screen when the read fails.

## `pill.rs`: the screen change

- **The dragged flag.** In the poll's main-thread closure (`src-tauri/src/pill.rs:181`), after the hover test, call `PLACING.lock().unwrap().away(...)` with `ns.frame().origin`. The poll runs while a click rect is set, which covers every meeting pill. The `POLL` lock is not held there: `pass()` returned before the closure was made.
- **The observer (AC35).** In `setup`, on `NSNotificationCenter::defaultCenter()`, add one observer for `NSApplicationDidChangeScreenParametersNotification` with a block, and `std::mem::forget` it, as `src-tauri/src/fnkey.rs:254` to `266` does for the wake notifications. Pass `Some(&NSOperationQueue::mainQueue())` as the queue, where `fnkey.rs:264` passes `None`: A5 is unproven, so nothing shows on which thread AppKit posts this notification, and with the main queue the block runs on the main thread either way ([Q43](questions.md)). `objc2-foundation` has `NSOperationQueue` with its default features (`src-tauri/Cargo.toml:36`), so `Cargo.toml` doesn't change. `setup` needs the `AppHandle` for the block: take it from the window (`w.app_handle()`).
- **The block,** on the main thread. Return when `MainThreadMarker::new()` gives none. Read, one after the other: the window's frame; `want` and `dragged` from `PLACING`; the first click rect from `POLL`; the screens as frame and visible frame. Call `after_screens`.
  - `Stay` does nothing.
  - `Place(p, which)` calls `place_on(&app, p, which)`.
  - `By(dx, dy)` calls `setFrameOrigin` with the moved origin, in one step with no animation. It takes no ticket and doesn't call `applied`, so the pill still counts as dragged.
- A screen change comes as several notifications in a row. Each `Place` takes a new ticket, and the last one is applied. An earlier `Place` that is still reading when a `By` runs applies afterwards and clears `dragged`: the pill ends at its Position, on a screen.

A known limit, accepted in [Q8](questions.md) and carried in `spec.md` *Out of scope*: macOS may move the window itself between the screen change and the notification. If a poll pass runs in that gap, a pill at its Position counts as dragged and is clamped where macOS put it. It is still on a screen, and the next dictation or recording places it. Whether it can happen is not known: A5 is unproven ([Q42](questions.md)).

## `lib.rs`

- **`pill_look_set`** (line 523, AC26). Read the saved Position with `pill::look` and call `set_look(...)?` under one database lock, in a block that ends before the emit. After the `pill-look` emit, call `pill::place_on(&app, place, pill::Which::Own)` only when the new Position differs from the saved one ([Q7](questions.md)). When the read of the saved look failed and the save succeeded, the Position counts as changed. Clone `place` for the emit. The `?` already returns before the emit and the placement when the save is refused.
- **The launch** (line 1900, AC49). Right after `pill::setup(&w)`, inside the same `if let`: read `pill::look` from the database, and on `Ok` call `pill::place_on(app.handle(), look.place, pill::Which::Main)`. On an error place nothing, as a start does (`src-tauri/src/session.rs:628`). Drop the database lock before `place_on`.
- **A call's offer** (line 1090, AC50). In the `Do::Offer(o)` arm, after `s.give_way()`: read `pill::look` from the database, and on `Ok` call `pill::place(&app, look.place)`. The `call` event is sent after the `match`, at line 1117, so the placement is asked for before the offer shows. Add nothing to any other arm.

## Tests

- **Rust,** in `pill.rs`'s `tests` module: the 14 test names of `spec.md` (AC18 to AC21, AC27 to AC34, AC47 and AC48). Build rects with `NSRect::new`, as the tests of slice 2a do (`src-tauri/src/pill.rs:387`). Two screens for AC19, AC47 and AC48: a first screen at the origin and a second one beside it, for example 1440 × 900 at (0, 0) and 1920 × 1080 at (1440, 0).
- The tests of AC27 and AC34 build a local `Placing` and call its methods. No test takes `PLACING`, `POLL` or a database lock (AC52; `AGENTS.md`, *Tests*).
- The tests of AC28 to AC33 call `after_screens` and compare the `Move` it returns: derive `Debug` and `PartialEq` on `Move` and `Which`.
- AC22, AC23, AC26, AC35, AC36, AC40 to AC43, AC45, AC49, AC50 and AC52 are readings: they need AppKit, Accessibility or a running app. Write no test for them.
- No Playwright or Node test changes: the page doesn't change.

## Checks before the builder reports

1. The gate of `.claude/factory/config.md`, every row, each with its time limit.
2. `git diff main --stat` lists only `src-tauri/src/pill.rs`, `src-tauri/src/lib.rs`, `README.md`, the wiki pages of `context.md` and this pack (AC40, AC41).
3. `git diff main -- src-tauri/src | grep -n "^+.*\(spawn\|Mutex\|\.lock()\)"` shows only: the one `spawn` of `place_on`, the `PLACING` static, its `.lock()` calls, the one `POLL.lock()` of the screen-change block (it reads the first click rect), and the database locks of the three `lib.rs` changes. Read each `.lock()` line against the lock rule (AC52).
4. `grep -n "makeKey\|orderFront\|activate\|setFrame\b\|setContentSize" src-tauri/src/pill.rs` shows no new line: today's matches are all in `setup` (lines 57, 71 and 72), and only `orderFrontRegardless` is a call that orders the window (AC43).
5. In `pnpm tauri dev`, by hand, with the results in `build.md`: a dictation at each Position (the gaps look as before); a new Position during a meeting moves the pill at once; a style-only change leaves a dragged meeting pill where it is; a drag of the meeting pill still works; with a second screen at hand, a dictation there shows the pill there. Stop the dev app afterwards and list no process as left running. Record each check that needs a second screen or a real call as not run when it can't be run.
6. The criteria marked `[after apply]` (AC24, AC25, AC37, AC38, AC39, AC44, AC51, AC53) are the owner's: list them in `build.md` as not run.
7. The hand check of `spec.md` *Risk* (A5, A11 and A12, on two screens) is the owner's too, before the merge ([Q42](questions.md)). List its three parts in `build.md` as not run, so that the PR body carries them as a check to do before the merge.
