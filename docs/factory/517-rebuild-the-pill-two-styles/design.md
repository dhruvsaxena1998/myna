# Design

Change how the pill page measures and reports, and how Rust applies the report. Leave what the pill draws as it is: `src/lib/Pill.svelte` is not touched (AC72). Words are defined in [context.md](context.md#glossary).

The measuring knows nothing about the component it measures. It takes elements and returns their rects in [layout coordinates](context.md#glossary), and it sends at most once per animation frame. #581 replaces the component and the page's markup, and reuses `src/lib/pillFrame.ts` and the whole Rust side unchanged.

## Outputs

| File | What |
|---|---|
| `src/lib/pillFrame.ts` | New. `rect()`, the whole-point rect of an element for a click rect, `glassRect()`, its rect with fractions for the glass, and `reporter()`, which joins requests into one send per animation frame. No Svelte import, no Tauri import, no selector. |
| `src/routes/pill/+page.svelte` | `hit`, `slid`, `syncGlass` and their three effects go. One `measure()` and one reporter take their place. The markup, the CSS, the events and the timers stay (AC72). |
| `src-tauri/src/pill.rs` | `pill_frame` replaces `pill_hit`. The poll's state and its pure functions. The look in memory. |
| `src-tauri/src/look.rs` | `glass` keeps the views that stay when the number of rects changes. |
| `src-tauri/src/lib.rs` | `pill::pill_frame` in `generate_handler!` in place of `pill::pill_hit`. Setup fills the look in memory, and `look_set` refreshes it. |
| `tests/tauri.ts` | The default answer for `pill_frame` in place of `pill_hit`. `tests/commands.node-test.mjs` fails on a default answer that is not a command. |
| Docs | The wiki pages of `context.md`, and the ADR of `context.md` *New ADR* as `docs/adr/0008-<slug>.md`. `README.md` doesn't change: no feature is added or changed. |

## Order of steps

1. Rust: the poll's pure functions and their tests. Done when: `cargo test pill::` passes AC39, AC40 and AC41.
2. Rust: the look in memory, `pill_frame`, and `look::glass` keeping its views. Remove `pill_hit`. Done when: AC42, AC43, AC44 and AC73 hold on a reading, and clippy gives no new warning.
3. `src/lib/pillFrame.ts`. Done when: `pnpm check` passes.
4. The pill page: `measure()`, the reporter, and what asks for a send. Remove `hit`, `slid` and `syncGlass`. Done when: the Playwright tests of AC30 to AC38, AC55, AC62 to AC64, AC70 and AC71 pass, with the rest of `tests/pill.spec.ts`, `tests/meeting.spec.ts`, `tests/calls.spec.ts` and `tests/pill-glass-contrast.spec.ts`.
5. The docs. Done when: AC61 holds.
6. The checks under *Checks before the builder reports*.

## `src/lib/pillFrame.ts`

```ts
export type Rect = [x: number, y: number, w: number, h: number];
export type Glass = { x: number; y: number; w: number; h: number; radius: number; shown: boolean };
export type Frame = { hits: Rect[]; glass: Glass[] };
export function rect(el: HTMLElement): Rect;
export function glassRect(el: HTMLElement, slides: HTMLElement): Rect;
export function reporter(measure: () => Frame, send: (frame: Frame) => void): { request(force?: boolean): void };
```

- `rect(el)`, for click rects only: `x` and `y` are `offsetLeft` and `offsetTop` summed up the `offsetParent` chain. `w` and `h` are `offsetWidth` and `offsetHeight`. Never `getBoundingClientRect` here: a slide moves its numbers, and it doesn't move these (AC34, A12). The numbers are whole points, up to 0.75 points off the element's edge, which doesn't matter for a click.
- `glassRect(el, slides)`, for glass rects only ([Q35](questions.md), A13): the `getBoundingClientRect()` of `el`, with the `translate` that `slides` has at that moment taken out of `x` and `y`. `slides` is the element the page slides, the `.spot` around `el`; its `translate` at that moment is the computed one, which also holds the value in the middle of a transition. The numbers keep their fractions and are never rounded: a rect in whole points leaves a line of glass beside the pill (`proof.md`, run 2). With Liquid Glass on today's CSS runs no slide (`html[data-liquid] .spot { translate: none }`), so the translate taken out is 0 in every frame the app sends today. The step is there so the rect also holds in the frame after a `look` event turns Liquid Glass on in the middle of a slide, and for #581's page.
- `reporter(measure, send)`: `request()` asks for a send. The first request of an animation frame calls `requestAnimationFrame` once; later ones in the same frame do nothing more. In that callback the reporter calls `measure()`, and calls `send` when the frame differs from the last one sent or a request since the last send had `force` set (AC35, AC63). Compare frames by their JSON.
- `measure()` runs inside the animation frame, after Svelte has updated the DOM, so a frame always holds the layout of the moment it is sent.
- The file has no state but the reporter's own: the pending flag, the force flag and the last frame sent.

## The pill page

`measure()` builds the frame from today's three elements: the dictation pill (the `.hud` in the first spot), the thumbs segment (`askEl`) and the meeting pill (the `.hud` in the second spot, when drawn).

- `hits`, by today's rule: `[rect(askEl)]` while the Ask shows; else `[rect(meeting pill)]` while `meeting` is true and the meeting pill is drawn; else `[]`.
- `glass`: `[]` when `appearance` is null or `glassOn(appearance)` is false. Else the glass list, always three rects in this order (AC36):
  1. the dictation pill, `shown: on`;
  2. the thumbs segment, `shown: on` while the Ask shows;
  3. the meeting pill, `shown: meeting`.
- A glass rect is the element's `glassRect()`, with the `.spot` around it as `slides`, and `radius`: the smallest of the element's computed `border-top-left-radius`, half the rect's width and half its height. This gives today's numbers for each style and for the upright hidden pill.
- An element that is not drawn gets `{ x: 0, y: 0, w: 0, h: 0, radius: 0, shown: false }`. The list keeps its length, so Rust never adds or removes a glass view while Liquid Glass is on, and a view never changes which element it is behind.
- `send` is `(frame) => invoke("pill_frame", frame)`.

What asks for a send:

- One `ResizeObserver` on the dictation pill, on the thumbs segment while it is drawn and on the meeting pill while it is drawn. An effect observes an element when it is added and stops when it is removed. This replaces the hand-kept list: a new digit on the clock, Stop?, a new provider name or new mic words change a size, and the observer sees it (AC32).
- An effect that reads what moves or shows an element without resizing it: `on`, `meeting`, whether the Ask shows and `ask.rated`, `look.place`, `look.style`, and whether the meeting pill is drawn (AC62, AC71).
- The `look` event's listener calls `request(true)`: the frame holds no tint, and Rust applies the new one only on a call (AC63, [Q18](questions.md)).
- One request when the page mounts, so Rust has the first frame.

Every request re-measures the whole frame. The thumbs segment moves when the pill beside it changes width, and no observer of the segment sees that.

Remove `hit` and its effect, `slid` and the two `ontransitionend={slid}` attributes, and `syncGlass` with its two effects. The page calls neither `pill_hit` nor `glass_set` (AC38). The 13 listeners stay 13.

The rule of [Q13](questions.md) for a pill on a width spring (the glass runs ahead to the wider width) is #581's. It goes in that page's `measure()`, which may widen a glass rect before it returns the frame. `pillFrame.ts` doesn't change for it.

## Rust

- `pill_frame(app: AppHandle, hits: Vec<[f64; 4]>, glass: Vec<look::Glass>)`, in `pill.rs`:
  1. Store `hits`. Start the poll when the rule below says so.
  2. Take the look from memory. Call `look::glass(&app, "pill", glass, look::tint(&look))`, with an empty list when the look is not there or `look::glass_on` is false.
- Keep `pill_frame` a command with no `async`. Tauri then runs it on the main thread in the order the page called it (`proof.md`, A10). The proof doesn't cover an `async` command.
- The look in memory is one `Mutex<Option<look::Look>>`, a static in `pill.rs` with a setter. Setup fills it from the `look::get` it already runs (`lib.rs`, near line 1768). `look_set` sets it after `look::set` succeeds and before it emits `look`, to what `look::get` returns then, so a macOS that can't draw Liquid Glass still reads as off.
- Hold each lock only to copy or replace its value. Never hold one across `run_on_main_thread`, an `emit`, or the other lock, and never hold the look's lock and the database lock together.
- The poll's state is one value under one `Mutex`: the rects and a flag, `polling`. Keep the decisions in pure functions so the tests need no window:
  - `set(rects) -> bool`: stores the rects. It returns true, and sets `polling`, only when the rects are not empty and `polling` is false. The caller spawns the poll thread on true (AC41).
  - `pass() -> Option<Vec<[f64; 4]>>`: what the thread calls each 40 ms. With rects it returns them. With none it clears `polling` and returns `None`; the thread then makes the window ignore the mouse once more, emits `pill-hover` with `false` when the window was taking the mouse, and ends (AC41, AC73, *Must never happen* 2).
  - `over(rects, pointer, frame) -> bool`: today's `inside`, true for any rect, false for none (AC39).
  - `hover(ignoring, over) -> Option<bool>`: `Some(over)` when the window must flip, else `None`. The thread sets `ignoresMouseEvents` and emits `pill-hover` only on `Some` (AC40, AC73).
- `look::glass`: when the number of views differs from the number of rects, keep the first views, remove only the extra ones from the end, and add only the missing ones. A new view starts at alpha 0 and fades in, as today. A view that stays keeps its alpha (AC43).
- `glass_set` is unchanged (AC44). Settings still calls it through `syncGlass` of `src/lib/look.ts`.
- The Rust test `the_pointer_is_inside_only_over_the_buttons` uses `inside`; it changes with the code. The two look tests stay as they are.

## Selectors the tests use

All are today's.

- The two positioned elements have the class `spot`, the Position as a class, and `on` while their pill shows. The first holds the dictation pill and the thumbs segment. The second holds the meeting pill.
- A pill has the class `hud`, with the style as a second class (`capsule`, `orb`, `wave`, `card`). The hidden recording pill also has `mini`.
- The thumbs segment has the class `ask`. Its buttons are named Good dictation, Bad dictation and Fix it.
- The recording's buttons are named Hide recording pill, Pause recording, Resume recording, Stop recording and Stop recording now.
- In a `pill_frame` with Liquid Glass on, `glass[0]` is the dictation pill, `glass[1]` the thumbs segment and `glass[2]` the meeting pill.

## Existing tests that change

The test writer changes these expectations with the new tests. Each follows from a criterion.

- `tests/pill.spec.ts`, "Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows": `lastGlass` reads `pill_frame`, and a box is compared within 0.25 points, because a glass rect keeps the box's fractions (AC36, [Q35](questions.md)).
- `tests/pill.spec.ts`, "Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away": it counts `pill_frame` calls, and "off" is a `pill_frame` with an empty `glass` (AC63).
- `tests/pill.spec.ts`, "Ask how it went: …": `pill_hit` with a rect becomes a `pill_frame` with one rect in `hits`, and `{ rect: null }` becomes empty `hits`.
- `tests/meeting.spec.ts`, "while the notes are being written the pill takes the mouse and a drag moves it": it waits for a `pill_frame` with one rect in `hits`.
- `tests/commands.node-test.mjs` keeps `pill_hit` in the Rust and page samples it writes itself. They are sample text, not the app's commands.
- A test of the slide calls `emulateMedia({ reducedMotion: "no-preference" })` first (A6).
- To count sends per animation frame (AC35), a test gives `fakeTauri` a `pill_frame` handler that records a frame counter, which an init script raises in a `requestAnimationFrame` loop.

## Checks before the builder reports

- Rust tests with a time limit, `pnpm check`, clippy with no new warning, and the Playwright specs named in `spec.md` and in step 4.
- By eye in `pnpm tauri dev` with Liquid Glass on: the glass doesn't fade when the thumbs buttons appear, when a meeting pill appears or at Stop?, and no glass edge shows past the pill once it has settled, with Glass opacity at its clear end over a white window (A13). When an edge shows, stop and report it in `build.md`. Don't pick another way to measure.
