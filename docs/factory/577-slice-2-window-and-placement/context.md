# Context

## Decisions and ADRs

- [Q23](questions.md): the goal the owner confirmed for this job, slice 2a: the fixed window, the pill by Position with today's gaps on the main screen, and the click area from `pill_frame`. Placement on the focused screen and placing again are slice 2b.
- [Q22](questions.md) and [slices.md](slices.md): the slices live in this pack. Slice 2b is planned there, after 2a.
- [Q1](questions.md): the goal of the whole of #577. This job builds the part Q23 names.
- [Q2](questions.md): the meeting-pill drag is not in #577. Today's drag stays.
- [Q3](questions.md): the click-area report is in. It is already on `main` (slice 1a), so this job keeps its rects right in the new window.
- [Q9](questions.md): the shorter reach of today's drag in the taller window is accepted until #578.
- [Q4](questions.md) to [Q8](questions.md) and [Q10](questions.md): answered, and slice 2b's. This job builds nothing from them.
- [Q12](questions.md) to [Q21](questions.md): what the spec review of cycle 1 fixed. The criteria keep the ids of that cycle.
- [Q24](questions.md): the owner confirmed that slice 2a is low risk. A reviewer agent signs off the tests and the job merges itself.
- [Q25](questions.md) to [Q28](questions.md): what the spec review of cycle 2 fixed: assumption A14, AC42's wording, the viewport of the existing tests, and Q23's title.
- [Q29](questions.md) to [Q31](questions.md): what the spec review of cycle 3 fixed: Q24's answer carried into `spec.md` and this file, A14 corrected (the window stays inside the visible frame, so Q25's probe is not needed), and the count of Rust tests in `design.md`.
- [#517](https://github.com/dhruvsaxena1998/myna/issues/517), *The window*: the source of the sizes, the anchoring and the gaps. *Placement* is slice 2b's, and *Dragging a meeting pill* is #578's.
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576): the slices. #578 is the drag, #579 the live card, #586 the motion, #587 Liquid Glass on the pill.
- [ADR 0008](../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md): the page reports its click rects in one `pill_frame` per frame, in layout coordinates, and the command is sync so calls arrive in order. This job relies on it and doesn't change it.
- [ADR 0004](../../adr/0004-software-factory.md): the factory this job runs in.
- [Slice 1a's pack](../517-rebuild-the-pill-two-styles/spec.md) and [slice 1b's pack](../581-slice-1b-the-two-styles/spec.md): `pill_frame`, the reporter, the poll, the row and the two styles, which this job reuses unchanged. [#581 Q10](../581-slice-1b-the-two-styles/questions.md): the page sends no glass rects until #587.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys keep their names and values. This job writes none.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*: the pill sits at a fixed place and not under the text cursor, and it never takes focus. This job keeps both.
- [`.claude/skills/factory-review/risk.md`](../../../.claude/skills/factory-review/risk.md): no High or Medium row matches the change, so the tier is low by the table (confirmed by the owner in [Q24](questions.md)).

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md#ai) and [Meeting session](../../../GLOSSARY.md#ai): each calls `place` when it starts. This job doesn't change them.

`GLOSSARY.md` has no entry for the pill, its Position or its window. The words below are this job's.

## Code

- `src-tauri/tauri.conf.json` (line 113): the `pill` window, 720 × 100 today (lines 117 and 118), not resizable, transparent, with no decorations.
- `src-tauri/src/pill.rs`: `place` (line 77) puts the window flush against the main screen's visible frame, and this job changes how it computes the origin; `setup` (line 47), `POLL`, `pill_frame` (line 151) and the poll stay as they are; `inside` (line 184) turns a click rect and the window's frame into screen coordinates; the tests (line 236) build 720 × 100 frames.
- `src-tauri/src/session.rs` (line 629) and `src-tauri/src/meeting_session.rs` (line 126): the two callers of `place`. Unchanged.
- `src-tauri/src/lib.rs`: `pill_look_set` (line 523) saves the look and emits `pill-look`, and places nothing. Unchanged in this job.
- `src/routes/pill/+page.svelte`: the `.spot` rules (lines 235 to 243) set the pill 24 or 12 points inside the window, and this job sets 8; `measure()` and the reporter (lines 207 to 220); the drag with `startDragging()` (lines 55 to 67), which stays.
- `src/lib/Pill.svelte` (line 132): `max-width: 480px`. Unchanged.
- `src/lib/pillFrame.ts`: `rect()` sums offsets up to the window. Unchanged.
- `design/tokens.css` (lines 24 and 25): `--sp-3` is 12 px and `--sp-5` is 24 px, today's gaps.
- `tests/pill-fixture.ts` and `tests/pill-frame.ts`: `openPill`, `fresh`, `rows`, `box`, `lastFrame`, `settle`, `STYLES`, `PLACES`.
- `tests/pill.spec.ts` (lines 162, 287, 313, 334, 353, 378), `tests/pill-states.spec.ts` (lines 128 to 475) and `tests/meeting.spec.ts` (line 631): today's tests of the pill's place and click rects. The 720 × 100 viewports are at `tests/pill.spec.ts:354`, `tests/pill-states.spec.ts:128`, `134`, `141`, `186` and `475`, and `tests/calls.spec.ts:190`. `tests/meeting.spec.ts` sets none.
- `package.json` (line 16): `pnpm test:unit` runs `tests/*.node-test.mjs`.

## New ADR

None.

The window's size and the gaps are cheap to change: one config value and one pure function. ADR 0008 is unchanged.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: *How it works today* says the pill's window has one size, 496 × 186 points, and that Rust places it so that the pill keeps its gaps; *Decisions* gets the fixed window size with its reason (a transparent window that resizes flickers). Each line links this pack. The lines on the focused screen, a new Position and a screen change wait for slice 2b.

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
| Placement | Moving the window so that the pill is at its Position on the main screen. `pill::place` does it, at a dictation's start and a meeting's start. The size never changes. |
| Main screen | AppKit's `NSScreen::mainScreen`, where the pill shows today and after this job. AppKit defines it as the screen of the window with keyboard focus, so it is not always the screen with the menu bar. |
| Dragged pill | A meeting pill whose window the user moved with today's drag. The next placement puts it back at its Position. |
| Meeting pill | A pill that is not a dictation's (`meeting`, `src/routes/pill/+page.svelte:52`): the recording, a detected call's offer and its other call states, the Local or Endpoint question, and the notes. Its whole shell is one click rect, and a drag moves the window. |
| `pill_frame` | The message from the pill page to Rust with `hits`, the click rects, and `glass`, which the page sends empty until #587. |
| Click rect | A rect of `hits`, as `[x, y, w, h]` in points from the window's top left. The window takes the mouse only while the pointer is over one: a Rust thread checks every 40 ms. |
| Ask | The state after a dictation with Rating prompt on, with the thumbs up and thumbs down buttons. |
| Gone | No pill shows. A pill that has gone has no click rect. |
| Worst-case fixture | The rows of `tests/pill-fixture.ts` with their longest payloads: `rows({ worst: true })`. |
