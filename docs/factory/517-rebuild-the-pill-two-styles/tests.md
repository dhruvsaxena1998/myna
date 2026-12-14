---
frozen: 655818143af452a4568cd0d3b5b4e8ed390715c0
signed: owner
---

# Tests

Slice 1a has 18 `[test]` criteria. 17 tests are red and 1 is `already true` (AC55). The 8 `[reading]` and 2 `[after apply]` criteria get no test. No row needs the owner.

Three existing tests changed with the code, as `design.md` (*Existing tests that change*) says: the Ask test in `tests/pill.spec.ts` and the notes test in `tests/meeting.spec.ts` now read `pill_frame` and fail until the build, and the two Liquid Glass tests became the AC36 and AC63 rows. The helpers of the new tests are in `tests/pill-frame.ts`. A throwaway page that measures as `design.md` says made all of `tests/pill.spec.ts` and `tests/meeting.spec.ts` pass, and a version that reads `getBoundingClientRect` for the click rects failed AC34; that page is not in the commit.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC30 | [test] | `tests/pill.spec.ts`, `the thumbs buttons are inside the click rects` | the page sends no `pill_frame` |
| AC31 | [test] | `tests/meeting.spec.ts`, `a meeting pill's click rect is the pill` | the page sends no `pill_frame` |
| AC32 | [test] | `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00` | the page sends no `pill_frame` |
| AC33 | [test] | `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone` | the page sends no `pill_frame`, so the last one has no empty `hits` |
| AC34 | [test] | `tests/meeting.spec.ts`, `the rects are layout coordinates, not moved by the slide` | the page sends no `pill_frame` during the slide |
| AC35 | [test] | `tests/meeting.spec.ts`, `one pill_frame per animation frame at most` | the page sends no `pill_frame` |
| AC36 | [test] | `tests/pill.spec.ts`, `Liquid Glass: the glass rects are the pill, the thumbs segment and the meeting pill` | the page sends `glass_set`, not `pill_frame` |
| AC37 | [test] | `tests/pill.spec.ts`, `Liquid Glass: the pill's glass rect stays when the thumbs buttons appear` | the page sends no `pill_frame` |
| AC38 | [test] | `tests/pill.spec.ts`, `the pill page reports only pill_frame` | the page sends `pill_hit` and `glass_set`, and no `pill_frame` |
| AC62 | [test] | `tests/pill.spec.ts`, `the rects follow a new Position and a new style` | the page sends no `pill_frame` |
| AC63 | [test] | `tests/pill.spec.ts`, `Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away` | a `look` event sends `glass_set`, not `pill_frame` |
| AC64 | [test] | `tests/meeting.spec.ts`, `Liquid Glass: the glass takes a wider and a narrower pill at once` | the page sends no `pill_frame` with a glass rect |
| AC70 | [test] | `tests/pill.spec.ts`, `a quick run of states ends with the thumbs buttons inside the click rects` | the page sends no `pill_frame` |
| AC71 | [test] | `tests/meeting.spec.ts`, `a dictation over a recording takes the click rect away and gives it back` | the page sends no `pill_frame` |
| AC39 | [test] | `src-tauri/src/pill.rs`, `the_pointer_is_over_any_of_several_rects` | `over` is a stub (`todo!()`) |
| AC40 | [test] | `src-tauri/src/pill.rs`, `pill_hover_is_sent_only_when_the_window_starts_or_stops_taking_the_mouse` | `hover` is a stub |
| AC41 | [test] | `src-tauri/src/pill.rs`, `the_poll_starts_once_and_ends_when_no_rect_is_set` | `set` and `pass` are stubs |
| AC73 | [reading] | – | – |
| AC42 | [reading] | – | – |
| AC43 | [reading] | – | – |
| AC44 | [reading] | – | – |
| AC45 | [after apply] | – | – |
| AC46 | [after apply] | – | – |
| AC55 | [test] | `tests/meeting.spec.ts`, `a drag on a meeting pill moves the window as today` | already true |
| AC59 | [reading] | – | – |
| AC60 | [reading] | – | – |
| AC61 | [reading] | – | – |
| AC72 | [reading] | – | – |

## Stubs

- `src-tauri/src/pill.rs`: `pub fn pill_frame(_app: AppHandle, _hits: Vec<[f64; 4]>, _glass: Vec<crate::look::Glass>)` (a command, `todo!()`)
- `src-tauri/src/pill.rs`: `pub fn over(_rects: &[[f64; 4]], _at: NSPoint, _frame: NSRect) -> bool` (`todo!()`)
- `src-tauri/src/pill.rs`: `pub fn hover(_ignoring: bool, _over: bool) -> Option<bool>` (`todo!()`)
- `src-tauri/src/pill.rs`: `pub fn set(_rects: Vec<[f64; 4]>) -> bool` (`todo!()`)
- `src-tauri/src/pill.rs`: `pub fn pass() -> Option<Vec<[f64; 4]>>` (`todo!()`)
- `src-tauri/src/lib.rs`: `pill::pill_frame` added to `generate_handler!` next to `pill::pill_hit`; `tests/tauri.ts`: `pill_frame` has a default answer.
