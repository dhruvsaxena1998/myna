# Context

## Decisions and ADRs

- [Q1](questions.md): the goal the owner confirmed: the fixed window, the pill by Position with today's gaps, the focused screen with the main screen on any failure, and placing again on a Position change and a screen change.
- [Q2](questions.md): the meeting-pill drag is not in this slice. Only the move back on screen after a screen change is.
- [Q3](questions.md): the click-area report is in. It is already on `main` (slice 1a), so this job keeps its rects right in the new window.
- [Q4](questions.md), open and not blocking: how Rust tells a dragged pill and its screen. The spec follows its recommended option.
- [Q5](questions.md), open and blocking: a pill that shows before any placement since launch (a detected call's offer).
- [Q6](questions.md), open and blocking: which screen a new Position and a screen change place the pill on.
- [Q7](questions.md) to [Q10](questions.md), open and not blocking, each followed at its recommended option: a style-only save places nothing; the limit when macOS moves the window before the notification; the shorter reach of today's drag until #578; the pill's one move when the read is slow.
- [Q11](questions.md), open and blocking: a split into three jobs.
- [Q12](questions.md) to [Q21](questions.md): what the spec review of cycle 1 fixed.
- [#517](https://github.com/dhruvsaxena1998/myna/issues/517), *The window* and *Placement*: the source of the sizes, the anchoring, the gaps, the focused-window read and the two triggers for placing again. *Dragging a meeting pill* is #578's.
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576): the slices. #578 is the drag, #579 the live card, #586 the motion, #587 Liquid Glass on the pill.
- [ADR 0008](../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md): the page reports its click rects in one `pill_frame` per frame, in layout coordinates, and the command is sync so calls arrive in order. This job relies on it and doesn't change it.
- [ADR 0004](../../adr/0004-software-factory.md): the factory this job runs in.
- [Slice 1a's pack](../517-rebuild-the-pill-two-styles/spec.md) and [slice 1b's pack](../581-slice-1b-the-two-styles/spec.md): `pill_frame`, the reporter, the poll, the row and the two styles, which this job reuses unchanged. [#581 Q10](../581-slice-1b-the-two-styles/questions.md): the page sends no glass rects until #587.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys keep their names and values. This job writes none.
- [`AGENTS.md`](../../../AGENTS.md), *Tests*: a test never holds a lock while it calls code that takes the same lock. The new `Placing` state has a lock.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*: the pill sits at a fixed place and not under the text cursor, and it never takes focus. This job keeps both: it picks the screen, not a spot near the cursor.
- [`.claude/skills/factory-review/risk.md`](../../../.claude/skills/factory-review/risk.md): the Concurrency and IPC rows the change matches.

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md#ai) and [Meeting session](../../../GLOSSARY.md#ai): each calls `place` when it starts. This job doesn't change them.

`GLOSSARY.md` has no entry for the pill, its Position or its window. The words below are this job's.

## Code

- `src-tauri/tauri.conf.json` (line 113): the `pill` window, 720 × 100 today, not resizable, transparent, with no decorations.
- `src-tauri/src/pill.rs`: `place` (line 77) puts the window flush against the main screen's visible frame; `setup` (line 47) runs once on the main thread; `POLL`, `set` and `pass` (lines 114 to 145) hold the click rects; `pill_frame` (line 151); the poll (line 161), whose main-thread closure reads the window's frame every 40 ms; `inside` (line 184), which turns a click rect and the window's frame into screen coordinates; the tests (line 236).
- `src-tauri/src/lib.rs`: `pill_look_set` (line 523) saves the look and emits `pill-look`, and places nothing today. `pill::setup` is called at line 1900. `watch_calls` (line 1117) shows a detected call's pill with an emit and no `place`.
- `src-tauri/src/session.rs` (line 629) and `src-tauri/src/meeting_session.rs` (line 126): the two callers of `place`, through their `World` traits (lines 1345 and 729). Line 1367 of `session.rs` reads the frontmost app.
- `src-tauri/src/fnkey.rs` (lines 254 to 266): how an observer with a block is added to a notification centre and kept for the app's run.
- `src-tauri/src/permissions.rs` (line 121): the `extern "C"` block for `AXIsProcessTrusted`. The Accessibility framework is linked; no code reads an `AXUIElement` yet.
- `src-tauri/Cargo.toml` (lines 34 to 40): `objc2-app-kit` with `NSScreen`, `NSApplication`, `NSWorkspace` and `NSRunningApplication`; `core-foundation`, `block2`.
- `src/routes/pill/+page.svelte`: the `.spot` rules (lines 235 to 243) set the pill 24 or 12 points inside the window; `measure()` and the reporter (lines 207 to 220); `meeting` (line 52), true for every pill that is not a dictation's; the drag with `startDragging()` (lines 55 to 67), which stays.
- `src/lib/Pill.svelte` (line 132): `max-width: 480px`. Unchanged.
- `src/lib/pillFrame.ts`: `rect()` sums offsets up to the window. Unchanged.
- `src/lib/PillLook.svelte` (line 18): Settings calls `pill_look_set` with the style and the Position together, on a change of either. Unchanged.
- `design/tokens.css` (lines 24 and 25): `--sp-3` is 12 px and `--sp-5` is 24 px, today's gaps.
- `tests/pill-fixture.ts` and `tests/pill-frame.ts`: `openPill`, `fresh`, `rows`, `box`, `lastFrame`, `settle`, `STYLES`, `PLACES`.
- `tests/pill.spec.ts` (lines 162, 287, 313, 334, 353, 378), `tests/pill-states.spec.ts` (lines 128 to 475) and `tests/meeting.spec.ts` (line 631): today's tests of the pill's place and click rects. The 720 × 100 viewports are at `tests/pill.spec.ts:354`, `tests/pill-states.spec.ts:128`, `134`, `141`, `186` and `475`, and `tests/calls.spec.ts:190`. `tests/meeting.spec.ts` sets none.
- `package.json` (line 16): `pnpm test:unit` runs `tests/*.node-test.mjs`.

## New ADR

None.

The window's size and the placement are cheap to change: one config value and pure functions. Reading the screen from the focused window is #517's decision, and it is not hard to reverse: on any failure the code already uses the main screen. ADR 0008 is unchanged.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: *How it works today* says the pill shows on the screen of the frontmost app's focused window (the main screen when Myna can't read it), that a new Position moves a pill that shows at once, that the pill stays on a screen when the screens change, and that its window has one size; *Decisions* gets the fixed window size with its reason (a transparent window that resizes flickers). Each line links this pack.

## Glossary

| Word | Meaning |
|---|---|
| Pill | The small floating panel that shows what Myna does during a dictation or a meeting. It lives in its own window, which never takes focus and lets clicks through outside its click rects. |
| Position | Where the pill sits on the screen: `bottom`, `top`, `bottom-right` or `top-right`, stored under `pill_place`. The bottom Positions are `bottom` and `bottom-right`, the top Positions `top` and `top-right`, the right Positions `bottom-right` and `top-right`, the centred Positions `bottom` and `top`. |
| Window | Here, the pill's window: the Tauri window with the label `pill`. |
| Margin | The 8 points between the window's edge and its inner area, on each side. #578's lift scales the pill into it. |
| Inner area | The window without its margin: 480 × 170 points, the size of the largest pill. |
| Visible frame | A screen without its menu bar and Dock: AppKit's `visibleFrame`. |
| Gaps | The distances from the pill to the visible frame: 24 points at the bottom, 24 at the right, 12 at the top. |
| Placement | Moving the window so that the pill is at its Position on a screen. `pill::place` does it. The size never changes. |
| Focused window | The window that the frontmost app reports as `AXFocusedWindow` through Accessibility. |
| Focused screen | The screen whose frame holds the centre of the focused window. The main screen when there is no such centre or no such screen. |
| Main screen | AppKit's `NSScreen::mainScreen`, where the pill shows today. AppKit defines it as the screen of the window with keyboard focus. It is not the Mac's main display: that is the first screen. Which screen it names while another app is in front is A12's probe. |
| First screen | The first of `NSScreen::screens`, the one with the menu bar. Accessibility measures from its top left. |
| Screen change | macOS's `NSApplicationDidChangeScreenParametersNotification`: a screen was added or removed, or a resolution or arrangement changed. |
| At its Position | The window is where its last placement put it, within 0.5 points. |
| Dragged pill | A meeting pill whose window the user moved with today's drag, so the window is away from its last placement. |
| Clamp | To move a rect by the smallest distance that puts it inside another rect. |
| Meeting pill | A pill that is not a dictation's (`meeting`, `src/routes/pill/+page.svelte:52`): the recording, a detected call's offer and its other call states, the Local or Endpoint question, and the notes. Its whole shell is one click rect, and a drag moves the window. |
| `pill_frame` | The message from the pill page to Rust with `hits`, the click rects, and `glass`, which the page sends empty until #587. |
| Click rect | A rect of `hits`, as `[x, y, w, h]` in points from the window's top left. The window takes the mouse only while the pointer is over one. |
| Poll | The Rust thread that checks every 40 ms, while a click rect is set, whether the pointer is over one. |
| Ask | The state after a dictation with Rating prompt on, with the thumbs up and thumbs down buttons. |
| Gone | No pill shows. A pill that has gone has no click rect. |
| Worst-case fixture | The rows of `tests/pill-fixture.ts` with their longest payloads: `rows({ worst: true })`. |
| Ticket | The number a placement takes when it is asked for. Only the newest ticket is applied. |
