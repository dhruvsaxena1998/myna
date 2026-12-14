# Context

## Decisions and ADRs

- [Q28](questions.md): the goal the owner confirmed for slice 1a, and what #581 owns.
- [Q27](questions.md): the split of slice 1. This job is slice 1a, on today's pill and styles. The tests written for all of slice 1 are on the branch `factory/517-tests-wip`, for #581.
- [Q13](questions.md): the glass takes a wider pill's width at once and follows a narrower pill. Today's pill changes width in one frame, so the glass rect is the pill's box on every frame (AC64). The rule for a width spring is #581's.
- [Q18](questions.md): the rects follow a new Position and a new style, and a `look` event always sends a `pill_frame` (AC62, AC63).
- [Q19](questions.md): after a quick run of states the click rects are the last state's (AC70). Its other half, the slots of the row, is #581's.
- [Q21](questions.md): `pill_frame` gets an ADR, and the assumptions A9 and A10.
- [Q29](questions.md): the thumbs segment beside a very wide pill stays as today until #581.
- [Q35](questions.md): the glass rects keep fractions (`getBoundingClientRect` with the slide's `translate` taken out) and are compared within 0.25 points; the click rects stay whole points. `proof.md` run 2 found that a glass rect in whole points leaves a line of glass beside the pill.
- [proof.md](proof.md): A3, A9 and A10 hold. A11 was wrong and A13 replaced it (Q35). A10 holds for a command with no `async`, which is why `pill_frame` must stay one. A4 there is #581's.
- [#517](https://github.com/dhruvsaxena1998/myna/issues/517): the full design of the rebuild, written before slicing. Its `pill_frame` rules are this job's source.
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576): the slices. [#581](https://github.com/dhruvsaxena1998/myna/issues/581) is slice 1b and is blocked by this job.
- [Job 506](../506-liquid-glass-pill-unreadable-over/spec.md): the pill's flat tint over the native glass. This job doesn't change the tint; `tests/pill-glass-contrast.spec.ts` must still pass.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: this job stores nothing new and changes no stored value (AC59).
- [`AGENTS.md`](../../../AGENTS.md), *Tests*: a test never holds a lock while it calls code that takes the same lock. The poll's pure functions are tested with no thread and no window.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*: the pill never takes focus. This job keeps the window's setup as it is.
- [`01-app-shell.md`](../../wiki/product/stories/01-app-shell.md), *Decisions*: Liquid Glass puts its own `NSGlassEffectView` behind each area a page asks for, and a pill that isn't showing hides its glass. `look::glass` keeps both.

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md#ai) and [Meeting session](../../../GLOSSARY.md#ai): they send the events the pill draws. This job doesn't change them.

## Code

- `src/routes/pill/+page.svelte`: the pill window's page. `hit` (line 115), `slid` (line 121) and `syncGlass` (line 190) with their effects become one `measure()` and a reporter. The two spots (lines 221 and 240), the thumbs segment (line 226) and the CSS stay.
- `src/lib/Pill.svelte`: the component with four styles. Unchanged; its `.hud` is what the page measures.
- `src/lib/look.ts`: `glassOn`, which decides whether the page sends glass rects. `syncGlass` there is Settings' and stays.
- `src-tauri/src/pill.rs`: `HIT`, `pill_hit` and its poll (lines 113 to 141), `inside` (line 144), and the tests at the end.
- `src-tauri/src/look.rs`: `Glass` (line 120), `glass_on` (line 47), `tint` (line 57), `get` (line 68), and `glass` (line 137), which removes every view when the count changes (line 147).
- `src-tauri/src/lib.rs`: `look_set` (line 535), `glass_set` (line 545), `generate_handler!` (line 1699), and the setup that reads the look (line 1768).
- `src-tauri/tauri.conf.json` (line 114): the pill window, 720 × 100. Unchanged.
- `design/tokens.css`: the corner radii the glass takes (`--r-lg` 14, `--r-xl` 18, `--r-full`), and the durations that Reduce Motion sets to 0 (line 404).
- `tests/tauri.ts`: the faked backend, its `__emit` and `__calls`, and its default answers by command name (line 22 answers `pill_hit`).
- `tests/pill.spec.ts` (the glass tests from line 189, the Ask test at line 222), `tests/meeting.spec.ts` (the drag tests near line 262): today's tests of the click rect and the glass, the prior art for the new ones.
- `tests/commands.node-test.mjs`: fails when the page calls a command that is not registered, or `tests/tauri.ts` answers one that doesn't exist.
- `playwright.config.ts` (line 6): WebKit, with Reduce Motion on by default.

## New ADR

- The pill page reports its rects in one message per frame: `pill_frame` carries the click rects and the glass rects together, measured in layout coordinates, and Rust takes the look from memory, not the database. It replaces `pill_hit` and the page's `glass_set`, because two messages measured at different times, and only when a hand-kept list changed, left buttons that took no click (Q21).

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: the **Code:** line gets `src/lib/pillFrame.ts`; *How it works today* says the pill's buttons take clicks at every size and the window lets clicks through elsewhere; *Decisions* gets "the page reports its click and glass rects in one message, in layout coordinates", with a link to the ADR.
- `docs/wiki/product/stories/01-app-shell.md`: *How it works today* says the glass behind the pill stays when the thumbs buttons or a meeting pill appear; the decision on `NSGlassEffectView` says the pill page asks through `pill_frame` and Settings through `glass_set`.
- `docs/wiki/testing/coverage.md`: the `pill.rs` row names `pill_frame` in place of `pill_hit`.

## Glossary

| Word | Meaning |
|---|---|
| Pill | The small floating panel that shows what Myna does during a dictation or a meeting. It lives in its own window, which never takes focus and lets clicks through outside its buttons. |
| Style | Here, the pill's look: Capsule, Orb, Waveform or Card, stored under `pill_style`. Not `GLOSSARY.md`'s Style, which is a dictation cleanup prompt. |
| Position | Where the pill sits on the screen: `bottom`, `top`, `bottom-right` or `top-right`, stored under `pill_place`. |
| Dictation pill | The pill in the page's first spot. It draws the dictation states in the picked style. |
| Meeting pill | The pill in the page's second spot. It draws the meeting states, always as Capsule, and steps aside while a dictation state or the Ask shows. |
| Ask | The state after a dictation with Rating prompt on: the dictation pill keeps its words, and the thumbs segment shows beside it. |
| Thumbs segment | The small panel beside the dictation pill with the thumbs up and thumbs down buttons, and Fix it after thumbs down. |
| Hidden | The recording pill after its hide button: an upright bubble, 34 × 54 points, with the Myna glyph. It still shows and takes clicks. |
| Gone | No pill shows. The opposite of Hidden for the click rects: a pill that has gone has none. |
| `pill_frame` | The message from the pill page to Rust with `hits`, the rects that take clicks, and `glass`, the rects the native glass goes behind. |
| Click rect | A rect of `hits`, as `[x, y, w, h]` in whole points: the window takes the mouse only while the pointer is over one. |
| Glass list | The `glass` of a `pill_frame` with Liquid Glass on: three rects, for the dictation pill, the thumbs segment and the meeting pill, in that order. Each is `{ x, y, w, h, radius, shown }`, with fractions of a point kept. |
| Poll | The Rust thread that checks every 40 ms whether the pointer is over a click rect, and tells the page with `pill-hover` when that changes. |
| Layout coordinates | An element's place in the window in CSS pixels, as it is with no slide running: a slide doesn't change it. A click rect takes it from the element's offsets summed up to the window, in whole points. A glass rect takes it from `getBoundingClientRect` with the slide's `translate` taken out, and keeps the fractions ([Q35](questions.md)). |
| Liquid Glass | macOS 26's native glass, an Experimental switch. With it on, Rust puts a glass view behind the pill. |
| Look | Two things in the code. The pill's look is its style and Position (`pill::Look`, the `pill-look` event). The app's look is the theme, the highlight colour and Liquid Glass (`look::Look`, the `look` event); "the look in memory" is this one. |
