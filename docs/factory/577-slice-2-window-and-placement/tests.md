---
frozen: 1c1d4373e7ef0491ef247384cf3f0f814fbd4000
signed: reviewer
---

16 `[test]` criteria: 7 tests red, 9 `already true`, 8 criteria by reading with no test. No row needs the owner.

AC6 to AC9 pass on the page today: the pill's right edge, centre, click rect and thumbs buttons already follow the box in a 496 × 186 viewport, and the new tests keep them true after the page's offsets change to 8 points. AC10 to AC13 and AC46 are proved by tests that exist and pass.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `tests/pill-window.node-test.mjs`, `the pill window is 496 by 186 and not resizable` | the config says 720 × 100 |
| AC2 | [test] | `src-tauri/src/pill.rs`, `the_window_keeps_its_size_at_every_position` | `frame` is a stub (`todo!()`) |
| AC3 | [reading] | – | – |
| AC4 | [test] | `tests/pill-window.spec.ts`, `the pill sits 8 points inside the window at each Position` | the page sits 24 and 12 points from the edges, not 8 |
| AC5 | [test] | `tests/pill-window.spec.ts`, `every state is inside the window's inner area` | at the right Positions the page's 24-point right gap pushes a wide pill's left edge below x of 8 |
| AC6 | [test] | `tests/pill-window.spec.ts`, `a wider pill keeps its right edge at the right Positions` | already true |
| AC7 | [test] | `tests/pill-window.spec.ts`, `a wider pill keeps its centre at the centred Positions` | already true |
| AC8 | [test] | `tests/pill-window.spec.ts`, `the meeting pill's click rect is its box at each Position` | already true |
| AC9 | [test] | `tests/pill-window.spec.ts`, `the thumbs buttons are inside the click rects at each Position` | already true |
| AC10 | [test] | `tests/pill.spec.ts`, `the rects follow a new Position and a new style` | already true |
| AC11 | [test] | `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00` | already true |
| AC12 | [test] | `tests/pill.spec.ts`, `the pill page reports only pill_frame` | already true |
| AC46 | [test] | `tests/pill.spec.ts`, `Liquid Glass: the pill page sends no glass rects` | already true |
| AC13 | [test] | `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone` | already true |
| AC14 | [reading] | – | – |
| AC15 | [test] | `src-tauri/src/pill.rs`, `the_pill_keeps_todays_gaps_at_each_position` | `frame` is a stub (`todo!()`) |
| AC16 | [test] | `src-tauri/src/pill.rs`, `the_gaps_hold_on_a_screen_left_of_the_first` | `frame` is a stub (`todo!()`) |
| AC17 | [test] | `src-tauri/src/pill.rs`, `an_unknown_position_is_placed_at_the_bottom` (the value `middle`) | `frame` is a stub (`todo!()`) |
| AC23 | [reading] | – | – |
| AC36 | [reading] | – | – |
| AC43 | [reading] | – | – |
| AC40 | [reading] | – | – |
| AC41 | [reading] | – | – |
| AC42 | [reading] | – | – |

## Stubs

- `src-tauri/src/pill.rs`: `fn frame(_visible: NSRect, _place: &str, _size: NSSize) -> NSRect { todo!() }`, with `#[allow(dead_code)]` until `place` calls it; the builder removes the attribute. The `use` line gains `NSRect` and `NSSize`.
