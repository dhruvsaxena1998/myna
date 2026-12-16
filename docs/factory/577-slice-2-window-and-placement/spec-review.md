# Spec review

## Cycle 4 (full)

Slice 2b, a full check of the whole pack: cycle 3 fixed five gaps and ran no full check. The pack was read as if no cycle had run. Q1 to Q43 are final and were not asked again. `proof.md` is still *Run 2*; its rerun for the 150 ms bound of Q41 is the foreman's next step and is not a gap.

### Goal, in my words

Written from `spec.md`, `design.md` and `context.md` alone, before `questions.md` was read.

- **Goal:** The pill shows on the screen the user works on when a dictation, a meeting or a detected call's offer brings it up. A new Position saved in Settings moves a pill that shows at once, on the screen it is on. When a monitor goes away or a resolution changes, the whole pill is still on a screen, also when the user dragged it.
- **Problem:** Today the pill shows on AppKit's main screen, whichever screen the user types on. A new Position moves the pill inside its window while the window stays, so during a meeting the pill sits at a wrong place. Nothing places the window after a screen change, so the pill can be off every screen. A call's offer shows with no placement, at the default spot or on the screen of the last placement. It is wrong for anyone with two screens, and for anyone who changes the Position or the screens during a meeting.
- **Not asked:** the new drag with its lift (#578); a pill that follows the focus to another screen while it shows; keeping a dragged spot across dictations; the springs, the live card and Liquid Glass; a change to the window's size, the gaps, the styles, the stored keys or the database; a placement for a call state other than the offer.
- **Unsure:** none. The three files allow one reading of each point.

Against Q32, the confirmed goal of slice 2b: no difference. Q32 also names the 0.1 s timeout of the read and the main screen on a failed read, which the restatement leaves to the design; `spec.md` carries both (AC20, AC22). Q32's "a call's offer is placed at launch and when it shows" is Q5 (b) in short: the window is placed once at launch, and the offer when it shows (AC49, AC50).

### Gaps

No gaps.

What the full check covered:

- **The 13 checks hold.** The counts of *Summary* match the tables: 35 criteria, 14 by test, 13 by reading, 8 after apply. Each `[test]` criterion names its test. Every *Must never happen* state names a criterion. No item is of class security or data loss, so no fault matrix is due. The job writes no script. `## Open` is empty. Both wiki pages exist, and `## New ADR` says `None.` with its reason. A `Split into` entry exists (Q11), so the size check proposes none.
- **The code agrees with the pack,** read line by line: `pill.rs` (`place` at 77, `frame` at 97, the poll at 176 and its closure at 181, `inside` at 199), `lib.rs` (`pill_look_set` at 523, `watch_calls` at 1065 with `Do::Offer` at 1090 and the emit at 1117, `pill::setup` at 1900), `session.rs:628`, `meeting_session.rs:125`, `calls.rs:107`, `fnkey.rs:254` and `src/routes/pill/+page.svelte:52`, `62` and `209`.
- **The likely ways to break each item, and the criterion for each.** Item 1: a screen goes away (AC28, AC30, AC32, AC33, AC48), the read fails or times out (AC20, AC22), the centre is on no screen (AC21), there is no screen (AC23), a pill shows before any start (AC49, AC50), a screen change before any placement (AC29). Item 2: an app that doesn't answer (AC22), a second placement while the first reads (AC27, AC45), the lock held across a wait (AC52), focus taken (AC43). Item 3: a style-only save (AC26), a dragged pill inside its screen (AC31), another call state (AC50), the drag replaced (AC41). Item 4: AC43, and AC53 with the hand check of A11. Item 5: AC40.
- **The Position, kept in three places:** `design.md`, *One source: the Position*, names the single point and the order of the writes for a refused save, a superseded placement, a placement with no screen and a style-only save. The placement state is in memory only, so a crash leaves nothing.
- **The assumptions the design relies on are listed or settled.** Checked in the crates on this Mac: `NSOperationQueue::mainQueue` is in the default features of `objc2-foundation` 0.3.2, `NSApplicationDidChangeScreenParametersNotification` is under the `NSApplication` feature (A18), the typed `processIdentifier` returns `libc::pid_t` (A19), and Tauri runs a `run_on_main_thread` closure at once on the main thread (`tauri-runtime-wry` 2.12.3, `send_user_message`). A5, A11 and A12 stay unproven and accepted (Q42). `proof.md` is still *Run 2*: its rerun for A7's 150 ms bound is the foreman's next step.

### Notes for the builder

- The observer's block must be sendable (`addObserverForName_object_queue_usingBlock`, safety note). It keeps only the `AppHandle` clone, which is `Send` and `Sync`.
- `calls.rs:298` gives `Do::Offer` once per call, while `offered` is none. So the offer's placement runs once, and a dragged offer pill isn't placed again while the same offer shows. Don't place on any repeat of the `call` event.
- A dictation started from the menu bar item runs `Session::toggle` on the main thread (`src-tauri/src/lib.rs:1962`). The placement's main-thread closure then runs after the menu handler returns. Don't wait for the read's thread there.
- `design.md` gives the tests of slice 2a at `src-tauri/src/pill.rs:387`. Their helpers (`inner`, `visible`, `WINDOW`) start at line 383.

## Cycle 3 (focused)

Slice 2b, after the proof stage. `proof.md`, *Run 2*, found A7 wrong and A5, A11 and A12 unproven, and the owner answered both (Q41, Q42). This cycle read only the lines those answers change and what they touch: AC25, AC35, AC39, *Must never happen* 1, 2 and 4, the limits of Q8 and Q10 in *Out of scope*, *Risk*, A5, A7, A11, A12, and `design.md`'s observer. Step 1 didn't run: *Summary* changed only in its line on open questions. No full check ran: the cycle found gaps.

### Gaps

- Step 3, A7 is wrong: a read of an app that answers took 114.5 ms, once in 47 reads, so AC39 could fail with no fault. AC39's bound is now 150 ms with at most one move, and A7 is a known limit. Fixed in Q41.
- Step 3, A5, A11 and A12 are unproven: each needs a second screen. *Risk* names them as known risks with the owner's hand check before the merge, and the PR lists it. Fixed in Q42.
- Check 9, the observer's queue: `design.md` passed no queue and relied on A5's probe for the thread, while the block returns when it is not on the main thread (*Must never happen* 1, AC35). It now passes the main queue. Fixed in Q43.
- Check 1, AC25: it compared with a record of A12 in `proof.md`, which has none and keeps none. It now compares with the record of the hand check, in the PR. Fixed in Q43.
- Check 3, lines that named a probe before the build: *Must never happen* 4, the Q8 limit (`spec.md` and `design.md`), A5, A11 and A12 now say unproven. *Summary* and `context.md` said Q33 to Q35 were open; they are answered. Fixed in Q43.

**What the changed lines touch.**

- *Must never happen* 1: the block now runs on the main thread whichever thread posts the notification (AC35). The other ways keep their criteria. That macOS posts the notification at all rests on A5, and the hand check unplugs a monitor (AC37).
- *Must never happen* 2: the 150 ms is time on the read's own thread, not on the main thread. AC22, AC27 and AC45 are unchanged.
- *Must never happen* 4: AC43 and AC53 are unchanged. A11's scale part is in the hand check.
- Counts: 35 criteria, 14 by test, 13 by reading, 8 after apply, as before. No criterion was added or removed.
- Check 13: `## Open` is empty.
- Check 5 and the rule for cycle 3: the job was split once (Q11, Q22), so no split or cut is proposed.

### Notes for the builder

- Nothing in the code holds a read to 150 ms, and nothing should: AC39's bound is what the owner sees, and the only limit is the 0.1 s timeout per read (AC22). Add no timer for it.
- `NSOperationQueue::mainQueue()` is in `objc2-foundation` 0.3 with its default features (`NSOperation.rs:460`). With a queue, the block may run a turn of the run loop after the notification, not inside the post. The block reads the window and the screens when it runs, so that changes nothing.
- Keep the `MainThreadMarker::new()` guard in the block. With the main queue it always passes.
- The hand check of *Risk* and the `[after apply]` criteria AC24, AC25, AC37, AC44 and AC53 need the same two screens. `build.md` lists both as not run.
- `proof.md` still says "the pass rule `spec.md` gives (the first three cases each under 50 ms)". That is the rule as it was when the probe ran.

## Cycle 2 (focused, then full)

Slice 2b. The focused check read what cycle 1 changed in `spec.md`, `design.md`, `context.md` and `questions.md` (the diff against `42bf3a89`), and found no gap. The full check then read the whole pack as if no cycle had run.

### Goal, in my words

Written from `spec.md`, `design.md` and `context.md`.

- **Goal:** At a dictation's start, a meeting's start and a call's offer, the pill shows at its Position on the screen that holds the centre of the frontmost app's focused window, and on the main screen when Myna can't read that window. The window is placed once at launch. A new Position saved in Settings moves the pill at once, on the screen it is on. When a monitor goes away or a resolution changes, the pill is still whole on a screen: a pill at its Position is placed again on its own screen, or on the focused screen when its own is gone, and a dragged meeting pill moves back inside its screen or goes to its Position.
- **Problem:** The window is placed only at a start, and always on AppKit's main screen. A new Position moves the pill inside a window that stays, a screen change places nothing, and a call's offer shows where the window last was. A user with two screens, or one who unplugs a monitor or changes the resolution during a meeting, sees the pill on the wrong screen, at a wrong place or not at all.
- **Not asked:** the window's size and the click area (slice 2a), the new drag with its lift (#578), the springs (#586), the live card (#579), Liquid Glass on the pill (#587), a pill that follows the focus while it shows, a dragged spot kept across dictations, a placement for "Needs Input Monitoring" and the notes pill, and any stored data.
- **Unsure:** none. Q33 to Q35 are open and not blocking, and the pack is read with the recommended option of each.

Differences from the confirmed goal (Q32): none. Q32's "a call's offer is placed at launch and when it shows" is the launch placement of AC49 plus the offer's placement of AC50, as Q5 decided.

### Gaps

No gaps.

**Focused: what cycle 1 changed.**

- Counts: `spec.md` has 35 criteria, 14 by test, 13 by reading and 8 after apply, as *Summary* says. `design.md` names the same 14 tests, 13 readings and 8 after-apply criteria.
- AC44, AC48, *What changes*, *Must never happen* 1, *Out of scope* and `pick`'s `Own` branch say the same thing for a smaller resolution (Q33, option (a)).
- AC53, *Must never happen* 4 and A11's probe agree (Q34, option (a)). AC43 still proves that Myna's own code sets only the origin.
- AC42 against the pages: `04-dictation.md` line 31 says "on the screen you type on" and line 33 "on the main screen"; `05-meeting-capture.md` line 21 is the line on a call's offer; `README.md` line 11 is the pill's line. Each page exists.
- AC47, AC48 and *Must never happen* 3 use the words of `context.md`'s glossary, and the three new glossary rows match `design.md` (`PLACING`, `pill::look`, the observer's block).
- A19: `processIdentifier` returns `libc::pid_t` (`objc2-app-kit-0.3.2`, `NSRunningApplication.rs:161`), `src-tauri/Cargo.toml:37` has no `libc` feature, and `src-tauri/src/pill.rs:61` already uses `objc2::msg_send!`.
- `design.md`, `place_on` step 1: `tauri-runtime-wry`'s `send_user_message` (line 264) runs the task at once on the main thread, so the guard must be a temporary. The design says so.
- `design.md`, check 4: the `grep` matches lines 57, 71 and 72 of `src-tauri/src/pill.rs` today, as written.
- *Out of scope*, the pills with no start: `src-tauri/src/session.rs:489` and `src-tauri/src/meeting_session.rs:800` are the lines named.
- Q36: Q32 is the newest `The goal, in my words` entry that is not superseded, and Q23's heading names it.

**Full: the 13 checks.** Each holds. Check 5: the job was split once (Q11, Q22), so no second split is proposed. Check 7: the job writes no script. Check 12: no decision passes the three tests; the screen a placement picks is one pure function. Check 13: Q33 to Q35 each have a label, an impact line and one recommended option.

**Full: the likely ways each item breaks, and the criterion for each.**

- *Must never happen* 1, the pill off every screen:
  - A monitor is unplugged, pill at its Position: AC28, AC48, AC37.
  - A monitor is unplugged, pill dragged: AC30, AC32, AC33.
  - A resolution change, centre still on its screen: AC28 (at its Position), AC30 and AC31 (dragged), AC44.
  - A resolution change, centre on no screen: AC48, AC32, AC44.
  - The read fails, times out or Accessibility is off: AC20, AC22, A4's fifth case.
  - The focused window's centre is on no screen: AC21.
  - No screen at all (lid closed, displays asleep): AC23. The next notification places again (AC35).
  - A pill before any start since launch: AC49, AC50.
  - The saved look can't be read at launch, then a screen change: AC29. The next start or offer places.
- *Must never happen* 2, the main thread and the focus:
  - The frontmost app hangs: AC22, at most 0.3 s on a thread of its own.
  - The frontmost app is Myna (a save in Settings, a screen change): `place_on` returns right after the spawn, so the main thread answers the read. A4's second case probes it.
  - Two placements, the first slow: AC27, AC45.
  - The launch placement runs its closure inside `place_on`: AC52, and `design.md` step 1.
  - A move takes focus: AC43.
- *Must never happen* 3, a dragged pill moved by something else:
  - A style-only save: AC26.
  - A screen change with the pill inside its screen: AC31.
  - A call state other than the offer: AC50.
  - The clamp counts as a placement: `By` takes no ticket and doesn't call `applied` (`design.md`), so the pill still counts as dragged; AC30 and AC34.
- *Must never happen* 4, the window's size: AC43, and AC53 with A11's probe for a screen of another scale factor.
- *Must never happen* 5, what an older build reads: AC40.
- The Position, kept in three places: `design.md`, *One source*, names the single point (`set_look`'s write) and the order (save, emit, ask), with each failure state. A refused save returns before the emit and the placement (`src-tauri/src/lib.rs:524`).

**Assumptions.** A4, A5, A7, A11 and A12 need a probe, and each says what passes. A6, A8, A9 and A14 to A19 are settled, and the lines they name hold. A18: `NSApplicationDidChangeScreenParametersNotification` is in `objc2-app-kit-0.3.2`, `NSApplication.rs:1883`. No assumption is missing.

### Notes for the builder

- `context.md` line 21 points to "*Cycle 1*, *Notes for the builder*" for the notes on `applied` and the observer's queue. That is slice 2a's first cycle, the last `## Cycle 1 (full)` of this file, not slice 2b's above it. `design.md` carries both notes.
- `src-tauri/src/fnkey.rs:256` adds its observers to `NSWorkspace`'s notification centre. The screen-change observer goes on `NSNotificationCenter::defaultCenter()`, as `design.md` says: copy the call's form from `fnkey.rs`, not the centre.
- `src-tauri/src/session.rs:1367` reads the frontmost app on a session thread already, so the same call in `focused_centre` is nothing new off the main thread.
- A resolution change with the pill's centre still on its screen is `Place(want, Own)` on the same screen (AC28). No test needs a case of its own for it.
- AC25 reads `proof.md`, which is still slice 2a's ("Nothing to probe."). The proof stage writes A12's result there before the build.

## Cycle 1 (full)

Slice 2b, the placement. The cycles below this one are slice 2a's. Four lenses, then this fix: the gaps are the lenses', merged, with no new review.

### Goal, in my words

Written by lens states from `spec.md`, `design.md` and `context.md` alone.

- **Goal:** The pill shows on the screen the user works on: the one that holds the centre of the frontmost app's focused window, at a dictation's start, a meeting's start and a call's offer. When Myna can't find that screen, the pill shows on the main screen. A new Position moves a pill that shows at once, on the screen it is on. The pill is never left off every screen when a monitor goes away or a resolution changes: a pill at its Position is placed again on its own screen, and a dragged meeting pill is moved back inside its screen.
- **Problem:** Today the window is placed only at a start, and always on AppKit's main screen. A new Position moves the pill inside a window that stays, a screen change places nothing, and a call's offer shows wherever the window last was, or at the window's default spot before any start since launch. The user of a Mac with two screens, or one who unplugs a monitor during a meeting, sees the pill on the wrong screen, at a wrong place or not at all.
- **Not asked:** the window's size and the click area (slice 2a), the new drag with its lift and drop (#578), the springs (#586), the live card (#579), Liquid Glass (#587), a pill that follows the focus while it shows, a dragged spot kept across dictations, and any stored data.
- **Unsure:** where the pill goes after a resolution change of its screen (the first gap below), and whether a pill that shows with no start and is not a call's offer is placed (the eighth).

Differences from the confirmed goal (Q32): none. Q32's "a call's offer is placed at launch and when it shows" is read with Q5: the window is placed at launch, and the offer when it shows.

### Gaps

- Check 10 and check 2, AC44 against AC32 and AC48: a smaller resolution can leave the pill's centre on no screen, and the pill then goes to the focused screen, which can be another one than "that screen". AC44 now says "on a screen", and *What changes*, *Must never happen* 1 and *Out of scope* name the case. Asked in Q33, not blocking. [break] [code] [states]
- *Must never happen* 4, a screen of another scale factor: a placement now moves the window between screens, and the window library may set its size again, with no criterion and no assumption. A11's probe runs with two scale factors, and the new AC53 checks it after apply. Asked in Q34, not blocking. [break]
- Check 2, a meeting started from the pill's own button: the start places the window on the focused screen, so the pill can move from under the pointer to another screen, and no criterion or *Out of scope* line said so. *Out of scope* names it. Asked in Q35, not blocking. [states]
- Check 8, the confirmed goal: Q32 was not titled `The goal, in my words`, so the confirmed goal was still slice 2a's Q23. Fixed in Q36. [format]
- Step 3, an assumption not listed, the thread of the screen-change notification: the block returns when it is not on the main thread, so a notification on another thread places nothing. A5's probe prints the thread, and `design.md` names the main queue as the way out. Fixed in Q37. [break]
- Step 3, an assumption not listed, the read without the Accessibility permission: nothing showed that it fails at once with no system prompt. A4's probe gets a fifth case. Fixed in Q37. [break]
- Check 9, the frontmost app's pid: the typed `processIdentifier` needs the `libc` feature that `src-tauri/Cargo.toml:37` doesn't turn on, while `design.md` says `Cargo.toml` doesn't change. `design.md` names `msg_send`, and A19 is settled. Fixed in Q37. [code]
- Check 2, a pill that shows with no start and is not a call's offer ("Needs Input Monitoring", the notes pill): neither *What changes* nor *Out of scope* named it. Q5 decided it, and *Out of scope* now carries it. Fixed in Q39. [states]
- Check 1, AC42 allowed two readings of which page says what, and no criterion asked for the offer line of `05-meeting-capture.md`. Fixed in Q38. [format]
- Check 1, AC25 could not be judged by eye: the owner can't see which screen `NSScreen::mainScreen` names. It now names the screen A12's probe recorded. Fixed in Q38. [format]
- Words, AC47 and AC48: "a placement that is not a start" also covers a call's offer, the launch and a dragged pill's screen change, which don't pick the own screen. Fixed in Q38. [states]
- Words, *Must never happen* 3 against AC30: the item said a screen change moves a dragged pill only when the change "leaves it" off its screen, while AC30 moves it whenever it is partly outside the visible frame. Fixed in Q38. [states]
- Check 8, three words of `spec.md` with no glossary row: "placement state", "saved look", "screen-change block". Fixed in Q38. [format]
- Check 3, `design.md` against itself: check 3 of *Checks before the builder reports* allowed no `POLL.lock()`, and the screen-change block needs one. Fixed in Q40. [code]

Checked by the fixer in the code, as the code lens's facts: the typed `processIdentifier` returns `libc::pid_t` (`objc2-app-kit-0.3.2`, `NSRunningApplication.rs:161`) and `Cargo.toml:37` has no `libc` feature; `objc2::msg_send!` is already used at `src-tauri/src/pill.rs:61`; `tauri-runtime-wry-2.12.3/src/lib.rs:264` runs the task at once when the caller is on the main thread.

### Notes for the builder

- The `PLACING` guard of `place_on`'s step 1 must be a temporary of its own statement. The launch placement (`Which::Main`) runs the main-thread closure inside `place_on`, so a guard kept in a `let` deadlocks the launch. `design.md` now says so.
- Several notifications in a row: an early one may see a dragged pill's click rect on no screen while the screens settle and ask for `Place(want, Focused)`, and a later one may return `Stay`. The `Place` still holds the newest ticket and applies. When A5's probe shows such passing states, let `Stay` and `By` for a dragged pill raise the ticket too (one line). Without that evidence, keep the design.
- `Do::Offer` is sent once per offer, and again after a dictation withdrew it (`src-tauri/src/calls.rs:293` to `299`), so the offer arm places once per offer, not on every 500 ms pass.
- `measure()` (`src/routes/pill/+page.svelte:209`) also sends the buttons' rect for the thumbs question of a dictation, so `hit` can be set while the pill is not a meeting pill. `dragged` is false then, and `after_screens` doesn't read `hit`. In Q8's accepted case that pill can count as dragged and is clamped by the buttons' rect only: rare, and the next start places it.
- `Which::Own` runs the focused read also when the own screen exists. The closure could skip the read when the window's centre is on a screen, and move the window a few frames sooner.
- No main screen while the screen list has screens: `design.md` picks index 0. Rare; keep it.
- `addObserverForName_object_queue_usingBlock` needs no new feature: `objc2-foundation` has its default features, and `fnkey.rs:264` uses it.
- `tests.md`, `proof.md`, `build.md`, `review-1.md` and `ledger.md` in the pack are slice 2a's records.

## Cycle 4 (full)

### Goal, in my words

Written from `spec.md`, `design.md` and `context.md` alone, before any other file was read.

- **Goal:** The pill's window has one size that never changes, 496 × 186 points: the largest pill of the later slices, 480 × 170, with 8 points of room on each side. At each of the four Positions the user sees the pill where it is today on the main screen, at the same distances from the screen's edges (24 points at the bottom and right, 12 at the top), and every button of the pill still takes its clicks.
- **Problem:** The window is 720 × 100 points today. That is too low for the card a later slice draws and leaves no room for the drag's lift, and a transparent window that changes size flickers, so the window needs its final size before those slices. Once the window has room around the pill, the page can't keep the distances to the screen alone, so Rust must place the window for them.
- **Not asked:** The pill on the screen the user types on. Moving a pill that shows when a new Position is saved. Keeping the pill on a screen when the screens change. A call's offer placed at launch. The new drag with its lift, the springs, the live card, Liquid Glass on the pill. Any new visible state, settings key, command, event or database change.
- **Unsure:** none.

Differences from the confirmed goal (Q23): none. Q23's "480 × 170 window with an 8-point margin on each side" is the 496 × 186 window of `spec.md`. Q23 says the page "reports its click rects and glass rect"; the report is on `main` since slice 1a and `glass` stays empty until #587, as *What changes* and *Out of scope* say.

### Gaps

No gaps.

A full check of the whole pack at tier low: the 13 checks, and each *Must never happen* item against the main path and its one-fault ways. No pack file other than this one changed, and no question is open.

Checked and holding:

- **The geometry (A14).** `frame` gives the window's top as the visible frame's top less 12 plus 8, so 4 points below it. Its bottom is 16 points above the visible frame's bottom and its right edge 16 points inside the right (24 less 8). Each gap (24, 24, 12) is larger than the margin (8), so the window is inside the visible frame at every Position. A14 is settled with no probe.
- **The gaps the user sees.** The page's 8 points (AC4) plus the window's offset (AC15) give 24, 24 and 12, as today (`src/routes/pill/+page.svelte:239` to `243`, `src-tauri/src/pill.rs:83` and `84`). `design.md`'s numbers for one step alone (8; 40 and 16) are right.
- **Must never happen.** 1: AC1 to AC3; nothing in `src-tauri/src/` sets the window's size today. 2: AC5 and AC15 to AC17, and AC23 for no main screen; a stored Position that is none of the four reads as `bottom` before `place` gets it (`src-tauri/src/pill.rs:28`). 3: AC8 to AC11 and AC13; the poll and `pill_frame` don't change. 4: AC43. 5: AC40.
- **The counts of *Summary*:** 24 criteria, 16 by test and 8 by reading, and 22 of slice 2b.
- **The line numbers** that `spec.md`, `design.md` and `context.md` cite, in `pill.rs`, `tauri.conf.json`, the pill page, `Pill.svelte`, `session.rs`, `meeting_session.rs`, `lib.rs` and the four spec files. The seven 720 × 100 viewports that `design.md` lists are all the specs set for the pill page.
- **The test names** of AC10 to AC13 and AC46 exist (`tests/pill.spec.ts:287`, `313`, `334`, `378`, `tests/meeting.spec.ts:631`).
- **The premise of AC6 and AC7,** measured on the pill page in a 496 × 186 viewport: with the fixture's default rows Call ended is wider than Recording in both styles (433 against 297 points in Capsule, 436 against 347 in Waveform).
- **Risk:** no High or Medium row of `risk.md` matches (Q24). **ADR:** none needed. **Network calls:** the job writes no script. **Size:** a split entry exists (Q11, Q22), so no `Split into` or `Cut scope` entry is added.

### Notes for the builder

- AC6 and AC7: play the fixture's default rows, not `rows({ worst: true })`. With the worst-case payloads Capsule's Recording is 459 points wide, wider than Call ended (433), so the pill would get narrower.
- AC17: test a value such as `middle`. `frame` keeps today's rule (a value that starts with `top` or ends in `right` is placed there), and `place` only ever gets one of the four (`src-tauri/src/pill.rs:28`).
- `tests/pill-fixture.ts` and `tests/pill-frame.ts` each export a `box` and a `lastFrame`. `design.md` means the ones of `tests/pill-fixture.ts`, which take the page.
- `docs/wiki/product/stories/01-app-shell.md:109` names 720×100 in the plan of an old ticket. It is history: leave it.
- Check 5 of `design.md` needs the dev app on a screen. If it can't be run or seen, say so in `build.md` and don't report the check as done.

## Cycle 3 (focused)

Focused on the edits of cycle 2 and the owner's answer to Q24: `spec.md` (*Summary*, the line above the criteria, AC42, A14), `design.md` (the `place` section and *Tests*), `context.md` (the decisions) and `questions.md` (Q24 to Q28), with each criterion and design step they name. *Summary* changed, so step 1 ran again. 3 gaps, all fixed (Q29 to Q31). No question is open. The focused check found gaps, so no full check ran in this cycle.

### Goal, in my words

Written from `spec.md`, `design.md` and `context.md`.

- **Goal:** The pill's window gets one size that never changes, 496 × 186 points: room for the largest pill of the later slices and 8 points around it. The user sees the pill where it is today at each Position on the main screen, with the same distances to the screen's edges, and every button still takes its clicks.
- **Problem:** The window is too low for a later slice's card and has no room for the drag's lift, and a transparent window that resizes flickers. So it needs its final size now. With room around the pill, the page alone can't keep the distances to the screen's edges, so Rust must place the window for them.
- **Not asked:** The pill on the screen the user works on. Moving a pill that shows when a new Position is saved. Keeping the pill on a screen when the screens change. A call's offer placed. The new drag, the springs, the live card, Liquid Glass on the pill. Any new visible state, settings key or database change.
- **Unsure:** none.

Differences from the confirmed goal (Q23): none. Q23 says the page "reports its click rects and glass rect"; the report is on `main` since slice 1a and `glass` stays empty until #587, as `spec.md` *What changes* and *Out of scope* say.

### Gaps

- Check 3, Q24's answer against the pack: `slices.md` says low and Q24 is answered, while `spec.md` *Summary* and *Risk* still said `slices.md` gives medium and that Q24 is open and blocking, and `context.md` said Q24 is open. Fixed in Q29.
- Check 3 and step 3, A14 against `frame`'s arithmetic and AC15: A14, Q25 and `design.md` said the window's top edge is 4 points above the visible frame's top, under the menu bar. It is 4 points below it: every gap is larger than the margin, so the window is inside the visible frame at every Position. The assumption was false and its probe had nothing to measure. `design.md`'s "28 points with step 2 alone" was the same slip (16). Fixed in Q30: A14 is `settled`, with no probe for the proof stage.
- Check 9, `design.md` *Tests*: "the three test names" for AC2 and AC15 to AC17, which name four tests. Fixed in Q31.

Checked and holding: the counts of *Summary* (24 criteria, 16 by test, 8 by reading, 22 of slice 2b); AC42 against `docs/wiki/product/stories/04-dictation.md:31` and the page's *How it works today* and *Decisions* sections; the tests of AC10 to AC13 and AC46 set no viewport (`tests/pill.spec.ts:287`, `313`, `334`, `378`, `tests/meeting.spec.ts:631`); the seven 720 × 100 viewports that `design.md` lists are all there are for the pill page; `pnpm test:unit` is a row of the gate; Q23 has the title of a goal entry; a split entry exists (Q11, Q22), so no `Split into` or `Cut scope` entry is added.

### Notes for the builder

- A14 needs no probe. Cycle 2's note "A14's probe needs a real window" no longer holds. The builder's check 5 at `top` and `top-right` still shows the 12-point gap by eye.
- Q24's text names A14's probe as one of three safeguards. The owner's answer stands without it: AC15 to AC17 and check 5 remain, and the case the probe guarded against can't happen.
- A comment at `MARGIN` can say that every gap must stay larger than the margin: that is what keeps the window inside the visible frame.

## Cycle 2 (focused)

Focused on the change since cycle 1: the pack was narrowed to slice 2a ([Q23](questions.md)). *Summary* and *What changes* changed, so step 1 ran again. The change rewrote `spec.md`, `design.md` and `context.md`, so every criterion, *Must never happen* item, design step and assumption of slice 2a was checked. 5 gaps: 4 fixed (Q25 to Q28), 1 asked (Q24, blocking).

### Goal, in my words

Written from `spec.md`, `design.md` and `context.md`.

- **Goal:** The pill's window has one size that never changes, big enough for the largest pill of the later slices with room around it. To the user the pill is where it is today at each Position, with the same distances to the screen's edges, and every button still takes its clicks.
- **Problem:** The window is too low for the card of a later slice and has no room for the drag's lift, and a transparent window that resizes flickers. So the window needs its final size now. Once the window has room around the pill, the page alone can't keep the distances to the screen's edges.
- **Not asked:** The pill on the screen the user works on. Moving a pill that shows when a new Position is saved. Keeping the pill on a screen when the screens change. A call's offer placed. The new drag, the springs, the live card, Liquid Glass on the pill. Any new visible state, settings key or database change.
- **Unsure:** none.

Differences from the confirmed goal: none in content. The entry that narrows the goal to slice 2a, Q23, did not have the title `The goal, in my words`, so by `formats/questions.md` the confirmed goal was still Q1, which also names the focused screen and placing again. Fixed in Q28.

### Gaps

- Check 3 and check 6, the tier: `spec.md` *Risk* says low and `slices.md` says medium. By `risk.md` no High or Medium row matches the lines slice 2a changes, and the tier sets who signs off the tests and whether the job merges itself. Asked in Q24.
- Step 3, an assumption nobody listed: at a top Position the window's top edge is 4 points above the visible frame's top, under the menu bar, where today's window never is. If AppKit pushes the panel back, the top gap is 16 points and no test sees it. Fixed in Q25 (A14, `probe needed`).
- Check 3, AC42 against the wiki page as it is on `main`: the page already says "on the screen you type on" (`docs/wiki/product/stories/04-dictation.md:31`), so a reading of AC42 failed on today's text. Fixed in Q26.
- Check 1 and check 9, the viewport of the tests of AC10 to AC13 and AC46: `spec.md` and `design.md` said they run in 496 × 186, the tests set no viewport, and AC14 only covers a spec that sets one. Two readings for the test writer. Fixed in Q27.
- Step 1 and check 8, the confirmed goal: Q23 did not have the title of a goal entry. Fixed in Q28.

Checked and holding: the counts of *Summary* (24 criteria, 16 by test, 8 by reading, 22 of slice 2b); `frame`'s arithmetic against AC15 to AC17 and the gaps of `src/routes/pill/+page.svelte:239` to `243`; the window is inside the visible frame at every Position but for those 4 points at the top; no window-state plugin restores an old size; nothing but `tauri.conf.json` sets the window's size; `tests/*.node-test.mjs` runs in the gate; a split entry exists (Q11, Q22), so no new one.

### Notes for the builder

- The comment above `.spot` (`src/routes/pill/+page.svelte:223`) says the window sits against the same screen edges. It is wrong after this change: correct it with the comment on the 8-point margin. *Outputs* says "nothing else" of the page's rules, not of its comments.
- `tests/pill.spec.ts:162`, `sits against the edges of its position, in both styles`, expects 24 and 12 and becomes red with the new rules. It belongs with the tests written first, with 8 points, as do the viewport changes in the existing specs (AC14).
- AC6 and AC7 rely on Call ended being wider than Recording in both styles. If it is not in one style, the test writer says so before the freeze.
- The existing tests of `pill.rs` (lines 243 to 256) don't depend on the frame's size. Moving them to 496 × 186 keeps their comments true and serves no criterion: keep the change small.
- `docs/wiki/product/stories/01-app-shell.md:109` names 720×100 in an old ticket's plan. It is history: leave it.
- A14's probe needs a real window. If it can't run before the build, the builder's check 5 at `top` and `top-right` is the proof: the gap below the menu bar is 12 points, not 16.
- The cycle 1 note "Only their viewport changes (AC14)" for AC10 to AC13 and AC46 no longer holds: those tests set no viewport and get none (Q27).

## Cycle 1 (full)

Four lenses (break, code, states, format), then one fix pass. 23 gaps after merging: 15 fixed (Q12 to Q21), 8 asked in 7 new open questions (Q5 to Q11), 3 of them blocking.

### Goal, in my words

Written by the states lens from `spec.md`, `design.md` and `context.md` only, before `questions.md`.

- **Goal:** The pill's window has one size that never changes. The pill keeps today's distances to the screen's edges at each Position, and it shows on the screen the user works on. When the user saves a new Position, or when the screens change, the pill moves to the right place at once and is never left off every screen.
- **Problem:** Today the pill always shows on the main screen, also when the user types on another one. A new Position saved during a meeting doesn't move the pill until the next dictation or recording. A monitor unplugged or a resolution change during a meeting can leave the pill off every screen. The window is too low for the card of a later slice, and a window that resizes flickers.
- **Not asked:** The new drag of the meeting pill (lift, drop, clamp at the drop). Springs and motion. The live card. Liquid Glass on the pill. Any new visible state, settings key or database change. Keeping a dragged spot across dictations.
- **Unsure:**
  - "Shows on the focused screen": (a) the screen is picked only when the window is placed; (b) a pill that shows follows the focus to another screen. The pack did (a) and never said so.
  - "A new Position moves the pill at once", on which screen: (a) the screen the pill is on; (b) the focused screen at the save, which is the screen of Myna's Settings window. The design did (b) and no criterion said which.

Differences from `questions.md` Q1: none. Q1 is silent on both Unsure points: the first is fixed in Q21, the second is asked in Q6.

### Gaps

- *Must never happen* 1, normal use, a pill that shows before any placement since launch: a detected call's offer shows with no `place` (`src-tauri/src/lib.rs:1117`), `setup` places nothing, and AC29 moves nothing for it on a screen change, so it can be left off every screen with no criterion. Asked in Q5. [break] [code] [states]
- Check 2 and check 3, the screen of a placement that is not a start: AC28, AC32, AC33 and AC38 name no screen, and the design uses the focused screen, which at a save is the screen of Myna's Settings window. Two readings. Asked in Q6. [break] [code] [states]
- Check 10, AC26 against "today's drag stays": a save that changes only the style placed the window and put a dragged pill back. Asked in Q7; AC26 and `design.md` follow its recommended option. [break] [code] [states]
- Check 2, a screen change while a meeting pill shows at its Position: `design.md` accepted a limit (macOS moves the window before the notification, the poll counts it as dragged) that `spec.md` didn't carry and no owner answer accepted. Asked in Q8; the limit is in *Out of scope*, and A5's probe measures it. [break] [code] [states]
- Check 2, today's drag in the taller window: the reach of a dragged pill shrinks by about 95 points until #578, and *What stays* said the drag is as today. Asked in Q9; *Out of scope* says what the user loses. [break] [states]
- Check 2, the read is slow (one fault): the pill shows at the last placement's spot for up to 0.3 s, then moves, and no criterion or *Out of scope* line said so. Asked in Q10. [break] [states]
- Check 1, A7 and AC39: "fast enough" and "for a moment" had no number. Asked in Q10; A7 has a bound of 50 ms and AC39 one outcome by eye. [format]
- Check 5, sized: 46 criteria, no `Split into` or `Cut scope` entry. Asked in Q11. [format]
- *Must never happen* 4, "never takes focus": no criterion was linked or checked it. Fixed in Q12 (AC43). [break] [format]
- Check 11, the Position in three places: `design.md` had no one-source note, and the screen-change path used a copy that stays old after a placement with no screen. Fixed in Q13. [break]
- Step 3, an assumption nobody listed: `setFrameOrigin` to a screen that is not the main one shows the panel there. Fixed in Q14 (A11, `probe needed`). [break]
- Check 9, the messaging timeout: it was set on the app's element only, and Apple sets it per element. Fixed in Q15 (AC22, A4). [code]
- Check 9, `tests/calls.spec.ts:190` sets 720 × 100 and `design.md` left the file out; `tests/meeting.spec.ts` sets none, against *Outputs*. Fixed in Q16. [code]
- Check 9, the poll: `design.md` said both that the poll stays and that it gets the `away` call. Fixed in Q16. [code]
- Check 3, AC12's test: one test was named for two outcomes that two tests prove. Fixed in Q17 (AC12, AC46). [code]
- Check 1, AC27: its test proves the ticket rule, not "it moves nothing". Fixed in Q18 (AC45, by reading). [format]
- Check 1, AC37: two actions and two outcomes in one criterion. Fixed in Q18 (AC44). [format]
- Check 8, A10: not an assumption a probe can settle. Fixed in Q19 (removed). [format]
- Words, "main screen": `NSScreen::mainScreen` is not the Mac's main display, so AC25 couldn't be judged by eye. Fixed in Q20 (glossary, AC25, A12). [states]
- Words, "meeting pill": "meeting state" was defined nowhere, and the code's meaning is every pill that is not a dictation's. Fixed in Q20. [states]
- Check 2, the focus moves to another screen while a pill shows: the pack never said the pill stays. Fixed in Q21. [states]
- Check 3, a dictation on another screen during a meeting moves the one window, and the meeting pill stays there. Fixed in Q21 (*Out of scope*, as AC36 does today for a dragged pill). [code]
- Check 9, A8: it assumed every pill that shows was placed. Fixed with Q5's reference in A8; the state itself is asked in Q5. [code]

### Notes for the builder

- `applied`: store the origin read back from `ns.frame().origin` after `setFrameOrigin`, not the computed one. A centred x can end in .5, AppKit may round it, and that sits on the 0.5-point limit of `away`.
- A screen change comes as several notifications in a row. A `By` move takes no ticket; don't make it raise one. An earlier `Place` that is still reading then applies and clears `dragged`, which ends at the Position.
- `src-tauri/src/fnkey.rs:264` passes no queue (`None`), so its block runs on the posting thread. AppKit posts the screen notification on the main thread, so `None` works here too.
- If A5's probe shows that macOS moves the window and posts the notification in one pass of the main run loop, the limit of Q8 can't happen: the poll's closure also runs on the main thread.
- The test doubles of `place` (`src-tauri/src/session.rs:1798`, `src-tauri/src/meeting_session.rs:925`) need no change: `place` keeps its signature.
- `tests/pill.spec.ts:387` expects the pill's y under 30 at `top-right`. It is 8 in the new window, so the line still holds.
- AC10 to AC13 and AC46 name tests that exist on `main` and pass today. They prove what stays: the test writer should not expect them to fail first. Only their viewport changes (AC14).
- The `## Wiki pages` entry of `context.md` asks for more than AC42 checks: also that the window has one size, and a *Decisions* line for the fixed size. Write all of it.
- `docs/wiki/product/stories/04-dictation.md:31` already says "on the screen you type on". Keep one line for it, with this pack's link.
- `design.md` step 3's "Done when" needs a second screen. With one screen, record the second-screen check in `build.md` as not run.
