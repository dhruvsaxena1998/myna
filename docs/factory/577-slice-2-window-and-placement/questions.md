# Questions

## Open

## Answered

### Q35: Does a meeting started from the pill's own button move the pill to the focused screen?

**Answer:** (a) Yes, a start on the focused screen. Recommendation taken. (user)

A meeting's start places the window on the focused screen (AC36, [Q6](#q6-which-screen-does-the-pill-go-to-on-a-new-position-and-on-a-screen-change)). The pill never takes focus, so a click on it leaves the frontmost app as it was. When the user's focused window is on another screen than the pill, the start moves the pill there. On the same screen it only puts a dragged pill back at its Position, as today.

 One rule for every start, and `meeting_session.rs` stays unchanged. `spec.md` *Out of scope* names the case.

### Q34: Is the window 496 × 186 points on a screen of another scale factor?

**Answer:** (a) It stays 496 × 186 points. Recommendation taken. (user)

A placement now moves the window between screens, and before this slice it only went to the main screen. `tao` handles a window's scale change itself and may set its size again. AC43 only proves that Myna's own code sets nothing but the origin.

 The fixed size is slice 2a's promise ([Q23](#q23-the-goal-in-my-words-superseded-by-q32)), and the page's layout relies on it. `spec.md` (AC53, A11, *Must never happen* 4) is written for (a).

### Q33: Where does a pill go when a smaller resolution leaves its centre on no screen?

**Answer:** (a) It goes to the focused screen. Recommendation taken. (user)

AC44 said that a resolution change "leaves the whole pill on that screen". A smaller resolution can leave the centre of the window (a pill at its Position, [Q6](#q6-which-screen-does-the-pill-go-to-on-a-new-position-and-on-a-screen-change)) or of the click rect (a dragged pill, [Q4](#q4-how-does-rust-know-a-pill-was-dragged-and-which-screen-is-its-screen)) outside every screen's frame, when macOS doesn't move the window itself first (A5's probe measures that). By Q4 and Q6 that pill's screen is then gone, and it goes to its Position on the focused screen, which can be the other screen. With one screen, or with the focus on the pill's screen, nothing differs.

 It is one rule for every screen change, the pill is whole and on a screen either way, and it is where the user works. `spec.md` (AC44, *What changes*, *Out of scope*) is written for (a).

### Q36: Which entry is the confirmed goal of slice 2b?

**Answer:** Q32. Its title is now `The goal, in my words`, as `formats/questions.md` asks of an entry that narrows the goal to one slice, and Q23's heading says it is superseded by Q32. Both answers and texts are unchanged. (enrich)

With the title "Is the goal for slice 2b right?" the newest `The goal, in my words` entry was Q23, slice 2a's goal, which says that the focused screen and placing again are not its part (lens format). The same fix as [Q28](#q28-which-entry-is-the-confirmed-goal-of-this-job) made for slice 2a.

### Q37: Which assumptions did the design rely on without listing them?

**Answer:** Three. A4's probe gets a fifth case, the read with Accessibility turned off: no centre within 0.35 s and no system prompt. A5's probe also prints whether each screen-change notification runs on the main thread, and `design.md` says to pass the main queue when one doesn't. The new A19, settled, says how the frontmost app's pid is read with no new feature: `objc2::msg_send![&app, processIdentifier]`, and `design.md`'s read names it. (enrich)

A user on a first run, or one who only records meetings, has not allowed Accessibility, and each meeting start and call's offer now makes the read; a prompt there would be a new visible state. The screen-change block returns when it is not on the main thread, so a notification on another thread would silently place nothing (lens break). The typed `NSRunningApplication::processIdentifier` needs the `libc` feature of `objc2-app-kit`, which `src-tauri/Cargo.toml:37` doesn't turn on, while `design.md` says `Cargo.toml` doesn't change (lens code).

### Q38: Which criteria and words allowed two readings?

**Answer:** Five places, each reworded with no change of behaviour. AC42 names what each page says, with the offer line of `05-meeting-capture.md`. AC25 names the screen to compare with: the one A12's probe recorded in `proof.md`. AC47 and AC48 say "a placement on the pill's own screen (a new Position, or a screen change with the pill at its Position)" in place of "a placement that is not a start". *Must never happen* 3 uses AC30's words: a screen change moves a dragged pill "while it is partly outside its screen's visible frame or on no screen", as [Q4](#q4-how-does-rust-know-a-pill-was-dragged-and-which-screen-is-its-screen) (a) says. `context.md`'s glossary defines "placement state", "saved look" and "screen-change block". (enrich)

A call's offer, the launch and a screen change with a dragged pill are also placements that are not a start, and they don't pick the own screen (lens states). The other four are from lens format and lens states.

### Q39: Is a pill that shows with no start, and is not a call's offer, placed?

**Answer:** No. "Needs Input Monitoring" and the notes pill after Try again, Transcribe again or a launch show where the last placement put the window, as today. [Q5](#q5-is-a-pill-that-shows-with-no-dictation-or-meeting-start-placed) decided it: its option (b) is (a), the launch placement so that no pill is ever unplaced, plus the placement of a call's offer, and of nothing else. `spec.md` *Out of scope* now names these pills. (enrich)

*What changes* and *Out of scope* named only the call's offer (lens states).

### Q40: Which new `.lock()` lines does the builder's check allow?

**Answer:** Those of `PLACING`, the database locks of the three `lib.rs` changes, and one `POLL.lock()` in the screen-change block, which reads the first click rect. `design.md`'s check 3 names it. Its check 4 says which lines its `grep` matches today, and its `place_on` says why the `PLACING` guard of step 1 must be dropped before `run_on_main_thread`. (enrich)

Check 3 listed no `POLL` lock, while the block can't read the click rect through `pass()`, which ends the poll when there is no rect (lens code).

### Q41: A7 is wrong: a read of an app that answers took 114.5 ms. What does the user see?

**Answer:** (a) Accept one visible move on a slow read, and raise AC39's bound from 50 ms to 150 ms. (user)

The proof stage (`proof.md`, *Run 2*) timed 47 reads of an app that answers. One took 114.5 ms, the first read of the first run, and the other 46 took under 27 ms. So A7's bound of 50 ms is wrong, and AC39 ("the pill is not seen on the first screen at any time") can fail on such a read. No *Must never happen* item breaks: the pill still lands on the right screen.

[Q10](#q10-what-does-the-user-see-when-the-focused-window-read-is-slow-superseded-by-q41) stands in its choice: the start is not delayed, and one move is accepted. Its bound and its "not seen at the old spot" are replaced. `spec.md` carries it in AC39, A7 (a known limit), *Out of scope* and *Risk*.

### Q42: A5, A11 and A12 are unproven: they need a second screen. Build without them?

**Answer:** Accept them as known risks. Check them by hand on a two-screen setup with `pnpm tauri dev` before the merge, and list that check in the PR. (user)

The proof Mac has one screen, and the probes may not change system settings (`proof.md`, *Run 2*). A5 is the screen-change notification, A11 the window on a screen that is not the main one and on another scale factor, A12 the screen that `NSScreen::mainScreen` names. `spec.md` *Risk* names the three with what the hand check does for each. `proof.md` keeps them as unproven.

### Q43: What follows from Q41 and Q42 in the pack?

**Answer:** Two fixes. `design.md` passes the main queue to the screen-change observer, where it passed no queue and relied on A5's probe for the thread. AC25 compares with the screen that the hand check of A12 records in the PR, where it named a record in `proof.md` that doesn't exist. (enrich)

With no queue, a notification that AppKit posts on another thread makes the block return, and nothing is placed: the pill can be left off every screen (*Must never happen* 1). `design.md` already named the main queue as the way out, and `proof.md` says it stands. It costs one argument and no new crate feature (`src-tauri/Cargo.toml:36`). A12 stays unproven in `proof.md` ([Q42](#q42-a5-a11-and-a12-are-unproven-they-need-a-second-screen-build-without-them)), so AC25 as written could not be judged.

The lines that named a probe's result before the build now say that the assumption is unproven: *Must never happen* 4, the Q8 limit in *Out of scope* and in `design.md`, and A5, A11 and A12.

### Q32: The goal, in my words

**Answer:** (a) Yes, as written. (user)

Draft: the pill shows on the screen of the focused window of the frontmost app, read with a 0.1 s timeout, and on the main screen when that read fails. A new Position, and a screen change, place the pill on its own screen while that screen exists, and on the focused screen when it is gone. A dragged meeting pill is clamped on screen (the drag itself is #578). A call's offer is placed at launch and when it shows. Slice 2a's window is already in place (merged, PR #595).

### Q24: What risk tier is slice 2a?

**Answer:** (a) Low: a reviewer agent signs off the tests and the job merges itself. Recommendation taken. (user)

`spec.md` *Risk* says low, and [slices.md](slices.md) says medium. By the table of `.claude/skills/factory-review/risk.md` no High or Medium row matches what slice 2a changes: two numbers of one window in `src-tauri/tauri.conf.json`, the `.spot` rules of `src/routes/pill/+page.svelte`, one pure function and two lines of `place` in `src-tauri/src/pill.rs`, tests and one wiki page. It adds no thread, lock, command or event, stores nothing, and changes no file under `src/lib/`. `slices.md` gave medium before the slice was specified, when the click-area report looked like new work; that report is on `main` since slice 1a.

- (a) Low, as the table says. A fresh reviewer agent signs off the tests, and after a review with no blocking finding the job merges itself (`.claude/factory/config.md`, `auto_merge: [low]`). `slices.md`'s row for 2a becomes low.
- (b) Medium, set by the owner above the table. The owner signs off `tests.md` and merges with `/factory approve 577`. `spec.md` (*Summary*, *Risk*), `design.md` and `context.md` say medium, set by the owner.

Recommendation: (a). The table is the rule and the review sets the tier from the real diff in any case. What can go wrong is the pill's place on screen: AC15 to AC17 test the arithmetic, A14's probe runs on a real window before the build, and the builder checks each Position by hand (`design.md`, *Checks before the builder reports*). Pick (b) to see the pill yourself before the merge.

### Q25: Does AppKit leave the window where `place` puts it at a top Position? [superseded by Q30]

**Answer:** Not settled by the code. It is assumption A14 in `spec.md`, `probe needed`, and `design.md`'s `place` section names it. (enrich)

At `top` and `top-right` the new window's top edge is 4 points above the visible frame's top, under the menu bar: the gap of 12 points less the margin of 8. Today the window lies flush against the visible frame (`src-tauri/src/pill.rs:84`) and never passes it. If AppKit pushed the panel back below the menu bar, the top gap would be 16 points, against *What changes* ("the gaps to the screen stay as today"), and no test would see it: AC15 tests the pure function only.

### Q26: Does AC42 ask the builder to remove the wiki's "on the screen you type on"?

**Answer:** No. AC42 now says the diff adds no line about the focused screen, a new Position or a screen change, and that the line at `docs/wiki/product/stories/04-dictation.md:31`, on `main` today, stays as it is. Slice 2b words it. (enrich)

AC42 said the page doesn't say that the pill follows the focused window's screen, and the page already says "at one of four places on the screen you type on". A reading of AC42 failed on today's text, or made the builder change a line that is slice 2b's.

### Q27: Do the existing tests of AC10 to AC13 and AC46 run in a 496 × 186 viewport?

**Answer:** No. They set no viewport today (`tests/pill.spec.ts:287`, `313`, `334` and `378`, `tests/meeting.spec.ts:631`) and stay so. The 496 × 186 viewport is for the criteria of `tests/pill-window.spec.ts`, AC4 to AC9. `spec.md`'s line above the criteria and `design.md` *Tests* say so. (enrich)

`spec.md` said every Playwright criterion runs in a 496 × 186 viewport, and `design.md` said these tests "must pass in the new viewport", while AC14 only asks for 496 × 186 where a spec sets a viewport. What the five tests prove (the rects follow a change, only `pill_frame` is called, `glass` is empty) doesn't depend on the window's size, and AC8 and AC9 prove the rects in the new window at each Position.

### Q28: Which entry is the confirmed goal of this job?

**Answer:** Q23. Its title is now `The goal, in my words`, as `formats/questions.md` asks of an entry that narrows the goal to one slice. Its answer and text are unchanged. Q1 stays the goal of the whole of #577. (enrich)

With the title "Is the goal for slice 2a right?" the newest `The goal, in my words` entry was Q1, and `spec.md` differs from Q1 on purpose (no focused screen, no placing again).

### Q29: Is Q24's answer carried into the pack?

**Answer:** Now it is. `spec.md` *Summary* says the tier is low by Q24 and that no question is open, `spec.md` *Risk* says the owner confirmed the tier and that `slices.md` says low, and `context.md` names Q24 as answered. (enrich)

After the owner's answer, `slices.md` said low, while `spec.md` still said "`slices.md` estimated medium" and "Open questions: Q24, blocking", and `context.md` still said Q24 was open and blocking.

### Q30: Is the window's top edge above the visible frame at a top Position?

**Answer:** No. It is 4 points below the visible frame's top, inside it. A14 now says that the window is inside the visible frame at every Position, `settled`, and needs no probe. `design.md`'s `place` section and its note on the one commit say the same. (enrich)

A14 and Q25 said the top edge is 4 points above the visible frame's top, under the menu bar. `frame` gives the window's top as the visible frame's top less `GAP_TOP` plus `MARGIN`, in AppKit's coordinates where y grows upward: 12 less 8 is 4 points lower. AC15 says the same: the inner area's top is 12 points below the visible frame's top, and the window's top is 8 points above the inner area's. Every gap (24, 24, 12) is larger than the margin (8), so the window is inside the visible frame on each side, and AppKit has no frame to push back. `design.md` also gave the top gap with step 2 alone as 28 points; it is 16.

### Q31: How many Rust tests does `design.md` ask for?

**Answer:** Four, one for each of AC2, AC15, AC16 and AC17, with the names `spec.md` gives. `design.md` *Tests* said three. (enrich)

### Q23: The goal, in my words [superseded by Q32]

**Answer:** (a) Yes, as written. (user)

Draft: the pill's window becomes one fixed 480 × 170 window with an 8-point margin on each side. The pill sits inside it by Position and keeps today's gaps to the main screen's visible frame (24 points at the bottom and right, 12 at the top). The page reports its click rects and glass rect in one `pill_frame { hits, glass }` message, and Rust applies them. Placement on the focused screen and placing again are slice 2b, not this one.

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

### Q10: What does the user see when the focused-window read is slow? [superseded by Q41]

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
