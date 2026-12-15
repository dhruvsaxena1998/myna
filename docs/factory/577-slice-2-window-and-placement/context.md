# Context

## Decisions and ADRs

- [Q32](questions.md): the goal the owner confirmed for this job, slice 2b: the focused screen with the main screen on a failed read, placing again on a new Position and on a screen change, the clamp of a dragged meeting pill, and a call's offer placed.
- [Q1](questions.md): the goal of the whole of #577. Slice 2a built the window (PR #595), and this job builds the rest.
- [Q22](questions.md) and [slices.md](slices.md): the slices live in this pack. Slice 2a is merged.
- [Q2](questions.md): the meeting-pill drag is not in #577. It is #578, and today's drag stays.
- [Q3](questions.md): the click-area report. Done in 2a, PR #595. This job reads the first click rect it stores.
- [Q4](questions.md): the poll notes a drag, and a dragged pill's screen is the one that holds the centre of its click rect. AC30 to AC34 follow it.
- [Q5](questions.md): the window is placed once at launch on the main screen, and a call's offer is placed on the focused screen when it shows. AC49 to AC51 follow it.
- [Q6](questions.md): a start uses the focused screen, and a new Position or a screen change keeps the pill on its own screen while that screen exists. AC28, AC47 and AC48 follow it.
- [Q7](questions.md): a save that changes only the style places nothing. AC26 follows it.
- [Q8](questions.md): the limit when macOS moves the window before the notification is accepted. `spec.md` *Out of scope* carries it.
- [Q9](questions.md): the shorter reach of today's drag is accepted until #578.
- [Q10](questions.md): one move of the pill on a slow focused-window read is accepted. [Q41](questions.md) replaces its bound: the move may be seen for up to 150 ms also for an app that answers. AC39 and A7 follow Q41.
- [Q12](questions.md) to [Q21](questions.md): what the spec review of cycle 1 fixed. The criteria keep the ids of that cycle. [Q13](questions.md) is the one-source note for the Position, [Q15](questions.md) the timeout per element, [Q20](questions.md) the meanings of main screen and meeting pill, [Q21](questions.md) that the pill doesn't follow the focus.
- [Q33](questions.md) to [Q35](questions.md): answered, the recommended option of each. Q33: a pill whose centre a smaller resolution leaves on no screen goes to the focused screen (AC44). Q34: the window is 496 × 186 points on a screen of any scale factor (AC53, A11). Q35: a meeting started from the pill's own button is a start, on the focused screen.
- [Q36](questions.md) to [Q40](questions.md): what the spec review of slice 2b's cycle 1 fixed.
- [Q42](questions.md): A5, A11 and A12 are unproven in `proof.md` and accepted as known risks. The owner checks them by hand on two screens before the merge, and the PR lists the check. `spec.md` *Risk* carries it.
- [Q43](questions.md): what follows from Q41 and Q42 in the pack. The observer gets the main queue, and AC25 compares with the hand check's record.
- [Q23](questions.md) to [Q31](questions.md): slice 2a's goal, tier and spec review. [Q30](questions.md) still matters here: the placed window is inside the visible frame at every Position (A14).
- [spec-review.md](spec-review.md), *Cycle 1*, *Notes for the builder*: the notes on `applied`, on several notifications in a row and on the observer's queue. `design.md` carries them.
- [#517](https://github.com/dhruvsaxena1998/myna/issues/517), *Placement*: the source of the focused-window read and the two triggers for placing again. *Dragging a meeting pill* is #578's.
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576): the slices. #578 is the drag, #579 the live card, #586 the motion, #587 Liquid Glass on the pill.
- [ADR 0008](../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md): the page reports its click rects in one `pill_frame` per frame, and the command is sync, so it runs on the main thread. This job relies on it and doesn't change it.
- [ADR 0004](../../adr/0004-software-factory.md): the factory this job runs in.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys keep their names and values. This job writes none.
- [`AGENTS.md`](../../../AGENTS.md), *Tests*: a test never holds a lock while it calls code that takes the same lock. The new `PLACING` state has a lock (AC52).
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions* (line 90): the pill sits at a fixed place and not under the text cursor, and it never takes focus. This job keeps both: it picks the screen, not a spot near the cursor.
- [`.claude/skills/factory-review/risk.md`](../../../.claude/skills/factory-review/risk.md): the Concurrency row (high) and the IPC row (medium) match the change, so the tier is high.

## GLOSSARY.md terms

- [Dictation session](../../../GLOSSARY.md#ai) and [Meeting session](../../../GLOSSARY.md#ai): each calls `place` when it starts. This job doesn't change them.

`GLOSSARY.md` has no entry for the pill, its Position or its window. The words below are this job's.

## Code

- `src-tauri/src/pill.rs`: `place` (line 77) puts the window on the main screen with `frame` (line 97) and the gap constants (lines 89 to 93), all from slice 2a; `setup` (line 47) runs once on the main thread; `ask` (line 123) is the thumbs question, so the name is taken; `POLL`, `set` and `pass` (lines 129 to 160) hold the click rects; `pill_frame` (line 166) is a sync command; the poll (line 176), whose main-thread closure (line 181) reads the window's frame every 40 ms; `inside` (line 199) turns a click rect and the window's frame into screen coordinates; the tests of slice 2a (line 383).
- `src-tauri/src/lib.rs`: `pill_look_set` (line 523) saves the look and emits `pill-look`, and places nothing today. `pill::setup` is called at line 1900, and the database is read right after it (line 1902). `watch_calls` (line 1065) runs on its own thread; its `Do::Offer` arm is at line 1090, and it sends the `call` event at line 1117 with no placement.
- `src-tauri/src/calls.rs` (lines 106 to 126): the call states. `Do::Offer` is the offer; `Do::Fresh` is a second offer during a recording. Unchanged.
- `src-tauri/src/session.rs` (line 629) and `src-tauri/src/meeting_session.rs` (line 126): the two callers of `place` at a start, through their `World` traits (lines 1345 and 729), with test doubles at lines 1798 and 925. Unchanged. Line 1367 of `session.rs` reads the frontmost app.
- `src-tauri/src/fnkey.rs` (lines 254 to 266): how an observer with a block is added to a notification centre and kept for the app's run.
- `src-tauri/src/permissions.rs` (lines 119 to 122): the `extern "C"` block for `AXIsProcessTrusted`. The framework is linked. No Rust code reads an `AXUIElement` yet; the Swift code does (`src-tauri/swift/Sources/MynaSwift/GatherBar.swift:68` sets a messaging timeout).
- `src-tauri/Cargo.toml` (lines 33 to 39): `objc2-app-kit` with `NSScreen`, `NSApplication`, `NSWorkspace` and `NSRunningApplication`; `core-foundation`, `core-graphics`, `block2`.
- `src/routes/pill/+page.svelte`: `meeting` (line 52), true for every pill that is not a dictation's; the drag with `startDragging()` (line 62); the click rects (line 209), one for a meeting pill's whole shell. Unchanged.
- `src/lib/PillLook.svelte` (line 18): Settings calls `pill_look_set` with the style and the Position together, on a change of either. Unchanged.
- `README.md` (line 11): the pill's line under what works today.

## New ADR

None.

No decision of this job passes the three tests of `.claude/skills/factory-domain/adr.md`. Which screen a placement picks ([Q5](questions.md), [Q6](questions.md)) is one pure function and cheap to change, and it changes one feature. The wiki page's *Decisions* records it. ADR 0008 is unchanged.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: *How it works today* says that the pill shows on the screen of the frontmost app's focused window (the main screen when Myna can't read it), that a new Position moves a pill that shows at once and keeps it on its screen, and that the pill stays on a screen when the screens change. Line 33's "on the main screen" is corrected, and line 31's "on the screen you type on" stays one line. *Decisions* gets one entry: a start picks the focused screen, and a new Position or a screen change keeps the pill on its own screen, because at a save the focused window is Myna's Settings window ([Q6](questions.md)). Each line links this pack.
- `docs/wiki/product/stories/05-meeting-capture.md`: the line on a call's offer (line 21) says that the offer shows at the pill's Position on the screen of the focused window ([Q5](questions.md)).

## Glossary

| Word | Meaning |
|---|---|
| Pill | The small floating panel that shows what Myna does during a dictation or a meeting. It lives in its own window, which never takes focus and lets clicks through outside its click rects. |
| Position | Where the pill sits on the screen: `bottom`, `top`, `bottom-right` or `top-right`, stored under `pill_place`. |
| Window | Here, the pill's window: the Tauri window with the label `pill`. It is 496 × 186 points and never resizes (slice 2a). |
| Margin | The 8 points between the window's edge and the largest pill, on each side. |
| Visible frame | A screen without its menu bar and Dock: AppKit's `visibleFrame`. |
| Gaps | The distances from the pill to the visible frame: 24 points at the bottom, 24 at the right, 12 at the top. |
| Placement | Moving the window so that the pill is at its Position on a screen. `pill::place` and `pill::place_on` do it. Only the window's origin changes. |
| Start | A dictation's start or a meeting's start. Each asks for a placement on the focused screen. |
| Call's offer | The pill that offers to start notes when Myna detects a call and no meeting records: the `offer` state of the `call` event, from `Do::Offer`. |
| Focused window | The window that the frontmost app reports as `AXFocusedWindow` through Accessibility. |
| Focused screen | The screen whose frame holds the centre of the focused window. The main screen when there is no such centre or no such screen. |
| Own screen | The pill's own screen: the screen whose frame holds the centre of the pill's window. It is gone when no screen's frame holds that centre. |
| Main screen | AppKit's `NSScreen::mainScreen`, where the pill showed before this job. AppKit defines it as the screen of the window with keyboard focus. It is not the Mac's main display: that is the first screen. Which screen it names while another app is in front is A12's probe. |
| First screen | The first of `NSScreen::screens`, the one with the menu bar. Accessibility measures from its top left. |
| Screen change | macOS's `NSApplicationDidChangeScreenParametersNotification`: a screen was added or removed, or a resolution or arrangement changed. |
| At its Position | The window is where its last placement put it, within 0.5 points. |
| Dragged pill | A meeting pill whose window the user moved with today's drag, so the window is away from its last placement. Its screen is the one that holds the centre of its click rect. |
| Clamp | To move a rect by the smallest distance that puts it inside another rect. |
| Meeting pill | A pill that is not a dictation's (`meeting`, `src/routes/pill/+page.svelte:52`): the recording, a call's offer and the other call states, the Local or Endpoint question, and the notes. Its whole shell is one click rect, and a drag moves the window. |
| Click rect | A rect of `pill_frame`'s `hits`, as `[x, y, w, h]` in points from the window's top left. The window takes the mouse only while the pointer is over one. |
| Poll | The Rust thread that checks every 40 ms, while a click rect is set, whether the pointer is over one. |
| Ticket | The number a placement takes when it is asked for. Only the newest ticket is applied. |
| Placement state | What Rust keeps in memory about placements, under one lock (`PLACING`): the newest ticket, its Position, the origin of the last placement applied, and whether the poll saw the window dragged. Nothing of it is stored. |
| Saved look | The pill's style and Position as the database holds them (`pill_style`, `pill_place`), read with `pill::look`. |
| Screen-change block | The code that the screen-change observer runs at each screen change, on the main thread. It decides whether the window stays, is clamped or is placed again. |
