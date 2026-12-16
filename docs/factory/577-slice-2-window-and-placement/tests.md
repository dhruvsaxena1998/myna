---
frozen: 29e872a94e47da14e672e7635e51716281df280f
signed: owner
---

14 `[test]` criteria: 14 tests red, 0 `already true`, 21 criteria by reading or after apply with no test. No row needs the owner; the owner checks the tests before the freeze.

All 14 tests are Rust unit tests in `pill.rs`'s `tests` module, on the pure functions and the `Placing` state of `design.md`, with no AppKit object and no lock (AC52). Slice 2a's rows are done (PR #595) and are not repeated. The Rust run: 869 existing tests pass, the 14 new ones fail on a stub's `todo!()`; `pnpm test:unit` passes (152).

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC18 | [test] | `src-tauri/src/pill.rs`, `an_accessibility_point_is_flipped_with_the_first_screens_height` | `flip` is a stub (`todo!()`) |
| AC19 | [test] | `src-tauri/src/pill.rs`, `the_screen_is_the_one_that_holds_the_focused_windows_centre` | `screen_of` is a stub (`todo!()`) |
| AC20 | [test] | `src-tauri/src/pill.rs`, `a_failed_read_picks_the_main_screen` | `screen_of` is a stub (`todo!()`) |
| AC21 | [test] | `src-tauri/src/pill.rs`, `a_centre_on_no_screen_picks_the_main_screen` | `screen_of` is a stub (`todo!()`) |
| AC22 | [reading] | – | – |
| AC23 | [reading] | – | – |
| AC24 | [after apply] | – | – |
| AC25 | [after apply] | – | – |
| AC26 | [reading] | – | – |
| AC27 | [test] | `src-tauri/src/pill.rs`, `a_later_placement_wins_over_a_slower_earlier_one` | `Placing::ask` is a stub (`todo!()`) |
| AC28 | [test] | `src-tauri/src/pill.rs`, `a_screen_change_places_a_pill_at_its_position_again` | `after_screens` is a stub (`todo!()`) |
| AC29 | [test] | `src-tauri/src/pill.rs`, `a_screen_change_before_any_placement_moves_nothing` | `after_screens` is a stub (`todo!()`) |
| AC30 | [test] | `src-tauri/src/pill.rs`, `a_dragged_pill_partly_off_its_screen_moves_fully_inside` | `after_screens` is a stub (`todo!()`) |
| AC31 | [test] | `src-tauri/src/pill.rs`, `a_dragged_pill_inside_its_screen_stays` | `after_screens` is a stub (`todo!()`) |
| AC32 | [test] | `src-tauri/src/pill.rs`, `a_dragged_pill_on_no_screen_goes_to_its_position` | `after_screens` is a stub (`todo!()`) |
| AC33 | [test] | `src-tauri/src/pill.rs`, `a_dragged_window_with_no_pill_goes_to_its_position` | `after_screens` is a stub (`todo!()`) |
| AC34 | [test] | `src-tauri/src/pill.rs`, `a_window_away_from_its_last_placement_is_dragged` | `Placing::applied` is a stub (`todo!()`) |
| AC35 | [reading] | – | – |
| AC36 | [reading] | – | – |
| AC37 | [after apply] | – | – |
| AC38 | [after apply] | – | – |
| AC39 | [after apply] | – | – |
| AC40 | [reading] | – | – |
| AC41 | [reading] | – | – |
| AC42 | [reading] | – | – |
| AC43 | [reading] | – | – |
| AC44 | [after apply] | – | – |
| AC45 | [reading] | – | – |
| AC47 | [test] | `src-tauri/src/pill.rs`, `placing_again_keeps_the_pill_on_its_own_screen` | `pick` is a stub (`todo!()`) |
| AC48 | [test] | `src-tauri/src/pill.rs`, `a_pill_whose_screen_is_gone_goes_to_the_focused_screen` | `pick` is a stub (`todo!()`) |
| AC49 | [reading] | – | – |
| AC50 | [reading] | – | – |
| AC51 | [after apply] | – | – |
| AC52 | [reading] | – | – |
| AC53 | [after apply] | – | – |

## Stubs

All in `src-tauri/src/pill.rs`, each with `#[allow(dead_code)]` for the builder to remove, and a body of `todo!()`:

- `enum Which { Main, Focused, Own }` and `enum Move { Stay, By(f64, f64), Place(String, Which) }`, both `Debug` and `PartialEq`: no behaviour.
- `struct Placing { ticket, want, placed, dragged }` with `Default`, and `fn ask(&mut self, _place: String) -> u64`, `fn newest(&self, _t: u64) -> bool`, `fn applied(&mut self, _origin: (f64, f64))`, `fn away(&mut self, _origin: (f64, f64)) -> bool`.
- `fn flip(_at: NSPoint, _first_height: f64) -> NSPoint`.
- `fn screen_of(_centre: Option<NSPoint>, _frames: &[NSRect], _main: usize) -> usize`.
- `fn pick(_which: Which, _window: NSPoint, _focused: Option<NSPoint>, _frames: &[NSRect], _main: usize) -> usize`.
- `fn clamp(_pill: NSRect, _visible: NSRect) -> (f64, f64)`.
- `fn after_screens(_window: NSRect, _want: Option<&str>, _dragged: bool, _hit: Option<[f64; 4]>, _screens: &[(NSRect, NSRect)]) -> Move`.
