# Questions

## Open

### Q23: Is the goal for slice 2a right?

**Blocking:** yes — the goal sets what the slice builds.

**Impact:** the slice builds the wrong part of the window work — the owner — normal use — a rework of the slice.

Draft: the pill's window becomes one fixed 480 × 170 window with an 8-point margin on each side. The pill sits inside it by Position and keeps today's gaps to the main screen's visible frame (24 points at the bottom and right, 12 at the top). The page reports its click rects and glass rect in one `pill_frame { hits, glass }` message, and Rust applies them. Placement on the focused screen and placing again are slice 2b, not this one.

- (a) Yes, as written.
- (b) Change the draft, and say what.

Recommendation: (a).

## Answered

### Q4: How does Rust know a pill was dragged, and which screen is its screen?

**Answer:** (a) Recommendation taken. (user)

[Q2](#q2-is-the-meeting-pill-drag-in-this-slice) keeps today's drag, where the page starts the drag and Rust is told nothing. #517 says "a dragged pill is clamped if its screen still exists, else it goes to its Position on the focused screen", and it relies on the drop signal of #578 to know the pill was dragged.

- (a) The poll that already runs every 40 ms while a meeting pill shows notes when the window is more than 0.5 points away from its last placement. That pill counts as dragged. Its screen is the screen that holds the centre of its click rect after the change. On a screen: the click rect is moved inside that screen's visible frame in one step, with no animation. On no screen, or with no click rect: the window goes to its Position on the focused screen.
- (b) Rust compares the window with its last placement only when the screens change. macOS may move the window itself before the notification, and a pill at its Position would then count as dragged.
- (c) The page tells Rust when a drag starts, with a new command. That is the start of #578's `pill_drag`, which Q2 moved out.

Recommendation: (a). It adds no command, and it reads the state from before the screens changed. The spec's AC28 to AC34 are written for (a).

### Q5: Is a pill that shows with no dictation or meeting start placed?

**Answer:** (b) As (a), and a call's offer is also placed when it shows, at its Position on the focused screen. Recommendation taken. (user)

Only a dictation's start and a meeting's start place the window (`src-tauri/src/session.rs:629`, `src-tauri/src/meeting_session.rs:126`). `setup` places nothing, and a detected call's offer shows with an emit and no placement (`src-tauri/src/lib.rs:1117`). So before the first placement since launch the offer shows at the window's default spot, and later it shows at the last placement's spot, on that screen and not on the focused one. That pill can be dragged, the poll never counts it as dragged, and AC29 moves nothing for it on a screen change.

- (a) `setup` places the window once at launch, at the saved Position on the main screen. A pill is then never unplaced. A call's offer shows at the last placement's spot.
- (b) As (a), and a detected call's offer is also placed when it shows, at the Position on the focused screen, as a start is. The later call states during a meeting place nothing, so a dragged pill stays.
- (c) As today: nothing places it. *Must never happen* 1 then says "a pill that was placed", and *Out of scope* names the call's offer.

Recommendation: (b). It is Q1's goal for every pill that shows from nothing: on the focused screen, at its Position.

### Q6: Which screen does the pill go to on a new Position and on a screen change?

**Answer:** (a) A start uses the focused screen; a new Position or a screen change keeps the pill on its own screen while that screen exists. Recommendation taken. (user)

`design.md`'s `place` reads the focused window at every placement. At a save in Settings the focused window is Myna's Settings window. At a screen change it is whatever the user works in then. #517 names "its Position on the focused screen" only for a dragged pill whose screen is gone.

- (a) A start uses the focused screen. A new Position and a screen change keep the pill on its own screen (the screen that holds the window's centre) while that screen exists, and use the focused screen only when it is gone.
- (b) Every placement uses the focused screen at that moment. A meeting pill then moves to the screen of Settings on a save, and to the screen the user works on when any screen changes.

Recommendation: (a). The pill moves to another screen only when the user starts something there, or when its screen is gone.

### Q7: Does a save that changes only the style place the pill?

**Answer:** (a) Recommendation taken. (user)

Settings sends the style and the Position together on a change of either (`src/lib/PillLook.svelte:18`). *What changes* promises a placement for "a new Position".

- (a) `pill_look_set` places only when the Position differs from the saved one.
- (b) Every save that succeeds places. A style change then moves a dragged meeting pill back to its Position.

Recommendation: (a). It keeps today's drag as it is. AC26 is written for (a).

### Q8: Is the limit accepted when macOS moves the window before the screen-change notification?

**Answer:** (a) Recommendation taken. (user)

[Q4](#q4-how-does-rust-know-a-pill-was-dragged-and-which-screen-is-its-screen) (a) lets the poll note a drag every 40 ms. macOS may move the window itself when a screen goes away, before the notification. A poll pass in that gap counts a pill at its Position as dragged.

- (a) Accept it. The pill is on a screen, and the next start places it. `spec.md` *Out of scope* names the limit.
- (b) Remove it: the poll doesn't count a move as a drag while the screens differ from the ones at the last placement. One more value in the placement state, and one more test.

Recommendation: (a), and (b) only if A5's probe shows the case happens on most unplugs.

### Q9: Is the shorter reach of today's drag accepted until #578?

**Answer:** (a) Recommendation taken. (user)

A window drag stops the window's top edge at the menu bar. The window grows from 100 to 186 points, and at a bottom Position the pill sits at its bottom.

- (a) Accept it until #578. `spec.md` *Out of scope* says what the user loses.
- (b) Put the meeting pill at the window's top edge in this slice. The pill then moves inside the window when a meeting starts, and the placement must correct for it. That is part of #578's drag.

Recommendation: (a).

### Q10: What does the user see when the focused-window read is slow?

**Answer:** (a) Recommendation taken. (user)

The `listening` event is sent when the dictation starts, and the placement applies when the read ends. AC22 allows 0.1 s for each of three reads.

- (a) Accept the one move. For an app that answers, the read takes under 50 ms (A7's bound, about three frames), so the pill is not seen at the old spot (AC39).
- (b) The pill shows only after the window moved: a start waits for the placement before it sends `listening`. The pill then shows up to 0.3 s late for an app that doesn't answer, and `session.rs` changes.

Recommendation: (a). It leaves the dictation's start as it is.

### Q11: Split into: the window, then the placement? [superseded by Q22]

**Answer:** (a) Two jobs: the window, then the placement. (user)

`spec.md` has 46 criteria, where about 15 is the size of one PR. The window and the click area add no thread and no lock, and no open question touches them. The focused screen and placing again share `place`, the ticket, and Q5 and Q6.

- (a) Two jobs. First, the window: the fixed size, the margin, today's gaps on the main screen and the click area (AC1 to AC17, AC40, AC41, AC46, and AC42's line on the window). Second, the placement: the focused screen and placing again (AC18 to AC39, AC43 to AC45, and the rest of AC42).
- (b) Three jobs: the window as in (a); the focused screen (AC18 to AC25, AC27, AC39, AC43, AC45); placing again (AC26, AC28 to AC38, AC44).
- (c) One job, as it is.

Recommendation: (a). The first job is not high risk and can be built now. The second holds all of the concurrency and both blocking questions.
### Q1: The goal, in my words

**Answer:** Yes. (user)

The pill's window becomes one fixed 480 × 170 window with an 8-point margin on each side. The pill sits inside it by Position and keeps today's gaps to the visible frame. It shows on the focused window's screen, or the main screen on any failure. Rust places it again on a Position change and on a screen change. This is slice 2 of #576, built on the merged slice 1b (#581).

### Q2: Is the meeting-pill drag in this slice?

**Answer:** No. Keep today's drag. This slice only moves a dragged pill back on screen when screens change. Recommendation taken. (user)

The drag (lift, `pill_drag`, `pill-drop`) is the riskiest part of #517, and this slice's acceptance criteria don't cover it. It goes to a later slice.

### Q3: Is the click-area report in this slice?

**Answer:** Yes. `pill_frame { hits, glass }` replaces the hand-kept click lists, as #517 *The window* says. Recommendation taken. (user)

A fixed window needs it, and it fixes the Stop button after 10:00.

### Q12: Which criterion checks that a placement never takes focus?

**Answer:** AC43, a new reading criterion: a placement and the screen-change block move the window only with `setFrameOrigin`, and call nothing that makes the window key, orders it to the front or activates Myna. *Must never happen* 4 links it. (enrich)

The second half of item 4 had no criterion (lenses break and format).

### Q13: Where does a new Position take effect, when it is kept in three places?

**Answer:** At `set_look`'s write of `pill_place`. `design.md` has the note *One source: the Position*: the order is save, emit, place; `ask` stores the Position of the newest placement asked for, and a screen change places with that one. (enrich)

Before, the screen-change path used the Position of the last placement applied, which stays old when a placement returns early with no screen (lens break, check 11).

### Q14: Does the pill's panel show on a screen that is not the main screen?

**Answer:** Not settled by the code: the window only ever goes to the main screen today. It is assumption A11 in `spec.md`, `probe needed`. (enrich)

### Q15: On which elements is the 0.1 s Accessibility timeout set?

**Answer:** On each element that is read: the app's element and the focused window's element. AC22, `design.md` and A4 say so, and A4's probe has a fourth case, a frontmost app that doesn't answer. (enrich)

Apple sets the messaging timeout per element, so a timeout on the app's element alone may leave the reads of `AXPosition` and `AXSize` on the system default (lens code).

### Q16: Which test files change their viewport, and does the poll change?

**Answer:** `tests/pill.spec.ts`, `tests/pill-states.spec.ts` and `tests/calls.spec.ts` (line 190) set 720 × 100 today and move to 496 × 186; `tests/meeting.spec.ts` sets none. The poll keeps its loop and gets one call, `away`. `design.md` *Outputs*, its opening and its `grep` check say so. (enrich)

`design.md` left out `tests/calls.spec.ts`, so a builder who followed it failed AC14, and it said both that the poll stays and that it changes (lens code).

### Q17: Which tests prove AC12?

**Answer:** Two tests, so two criteria. AC12 keeps "no rect command other than `pill_frame`" with `the pill page reports only pill_frame`. The new AC46 takes "every `glass` is empty" with `Liquid Glass: the pill page sends no glass rects` (`tests/pill.spec.ts:313`). (enrich)

### Q18: Can AC27 and AC37 each pass or fail as one outcome?

**Answer:** Each is split. AC27 keeps what its test proves (only the later ticket is the newest), and the new AC45, by reading, says the main-thread closure moves nothing when its ticket is not the newest. AC37 keeps the unplugged monitor, and the new AC44 takes the resolution change. (enrich)

### Q19: Is A10 an assumption?

**Answer:** No. It is removed: no probe can settle an owner's answer. Q4 is open and not blocking, so the pack follows its recommended option, as `context.md` says. (enrich)

### Q20: What do "main screen" and "meeting pill" mean?

**Answer:** The main screen is AppKit's `NSScreen::mainScreen`, which is not the Mac's main display (that is the first screen). The meeting pill is every pill that is not a dictation's: the recording, a detected call's states, the Local or Endpoint question and the notes (`src/routes/pill/+page.svelte:52`). `context.md`'s glossary says both. A12's probe shows which screen `mainScreen` names, and AC25 says how to judge it. (enrich)

### Q21: Does a pill that shows follow the focus to another screen?

**Answer:** No. The screen is picked when the window is placed. Q1 names the placements: a start, a Position change and a screen change. *What changes* and *Out of scope* say so. (enrich)

### Q22: Where do the slices live once the job is split?

**Answer:** In this one ticket and its pack, as `slices.md`. No new issue per slice. Slice 2a builds first on this job. (user)

The owner's rule from this point on: one ticket carries all of an effort's phases and their status in its documentation, so GitHub is not filled with tickets.
