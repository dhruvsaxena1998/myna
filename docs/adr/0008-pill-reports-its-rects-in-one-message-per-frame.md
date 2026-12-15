---
status: accepted
---

# The pill page reports its rects in one message per frame

The pill page told Rust where its buttons were with `pill_hit` and where the glass goes with `glass_set`, two messages measured at different times and sent only when a hand-kept list of values changed, so a new digit on the meeting clock could leave the Stop button without clicks. Now `pill_frame` carries the click rects and the glass rects together. The page measures in layout coordinates (offsets for the click rects, `getBoundingClientRect` with the slide's `translate` taken out for the glass, which keeps its fractions), a `ResizeObserver` and an effect ask for a send, and a reporter sends at most one per animation frame, and only a frame that differs from the last. Rust takes the look from memory, never the database, so the command stays a sync command that Tauri runs in the order the page sent it (#517, Q21, Q35).

## Considered options

- **Keep two messages and add the clock to the list:** the next value that changes a size would break the buttons again.
- **An `async` command:** its calls can reach Rust out of order, and a late older call would leave a stale click rect.
- **Measure with `getBoundingClientRect` for the click rects too:** a slide moves it, so a measure taken mid-slide was 8 points off the buttons.

## Consequences

- The glass list holds three rects, in the order of the dictation pill, the thumbs segment and the meeting pill, so a glass view never changes which element it is behind. An element that isn't drawn gets a rect of zeros with `shown` false. Until #587 brings Liquid Glass back to the pill, the page sends an empty `glass` (#581), and the Rust that draws it stays.
- `look_set` refreshes the look in memory before it emits `look`, and the page sends a new frame on that event, because the frame holds no tint.
