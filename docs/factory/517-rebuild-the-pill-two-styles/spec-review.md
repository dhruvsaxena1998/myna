# Spec review

## Cycle 6 (focused)

Focused on Q35, which the owner answered after `proof.md` run 2 found A11 wrong, and on what the change touches. The pack didn't carry the answer yet, so the cycle found gaps and stops here, with no full check. Step 1 was skipped: *Summary* and *What changes* are unchanged. Size is settled by Q2 and Q27.

### Gaps

- Consistent, AC36, AC37, AC62 and AC64 against Q35: they compared a glass rect with the box within 1 point, which passes with a line of glass showing. Now 0.25 points. fixed in Q36
- Design, `rect(el)` against Q35: it gave the glass rects whole-point offsets. `glassRect()` now keeps `getBoundingClientRect`'s fractions with the slide's `translate` taken out, and `rect()` is for click rects only. fixed in Q36
- Assumptions, A11: wrong by `proof.md` run 2, and still listed. A13 replaces it, `probe needed`. fixed in Q36
- Testable, AC45: "no glass shows past the pill's edge" named no condition, and the line shows only with Glass opacity at Clear, over a light window, at some widths. It now names them. fixed in Q36
- Consistent, `context.md`: the glossary defined layout coordinates by offsets alone, and the existing-test note in `design.md` said the glass rects are whole points. fixed in Q36

What the change touches, read against the code with no further gap:

- The click rects (AC30 to AC35, AC62, AC70, AC71) and both *Must never happen* items don't change: they use `rect()`, as before.
- `look::Glass` has `f64` fields (`src-tauri/src/look.rs:120`), and today's page already sends fractions, so Rust needs no change for Q35.
- With Liquid Glass on, `html[data-liquid] .spot { translate: none }` (`src/routes/pill/+page.svelte:332`) outranks `.spot.on` and the Position classes, and `applyLook` sets `data-liquid` from the same `glassOn` the page uses (`src/lib/look.ts:19`). So no slide runs while glass rects are sent, and the translate taken out is 0. A glass rect sent during a slide needs a `look` event inside the slide's 180 ms: rare, so it gets no criterion. A13's probe covers it.
- No ancestor of the three measured elements has a `transform`; the scales in `src/lib/Pill.svelte` (lines 62 and 159) are on parts inside the pill. So `getBoundingClientRect` less the translate is the element's layout box.
- The radii of AC36 hold with fractions: they are the smallest of the corner radius and half of each side, and the sides that set them are fixed (40, 32, 34 points) or larger than the corner radius.
- A settled test compares a glass rect with Playwright's `boundingBox()`, which is the same `getBoundingClientRect`, so 0.25 points is reachable.

### Notes for the builder

- Read the slide with `getComputedStyle(slides).translate`. It is `none` with Liquid Glass on, and a value such as `0px 3.2px` in the middle of a transition. Treat `none` as 0.
- When the translate is 0, return `getBoundingClientRect`'s numbers as they are, with no subtraction, so a settled glass rect equals the box exactly and the reporter doesn't send a frame for a difference in the last decimal.
- The notes of cycle 5 still apply, except the one on A11: A13 now has the open probe.

## Cycle 5 (full)

A full check of the pack as narrowed to slice 1a (Q27, Q28).

### Goal, in my words

From `spec.md`, `design.md` and `context.md` alone:

- **Goal:** On today's pill, in its four styles, every button that shows takes a click at every size and place of the pill, also after the clock gets a new digit or the Position changes, and the window lets clicks through everywhere else. With Liquid Glass on, the glass stays behind the pill: it doesn't fade when the thumbs buttons or a meeting pill appear, and it takes a new size and a new tint at once. The pill looks and behaves as today.
- **Problem:** For someone who dictates or records a meeting: Stop can stop taking clicks once the clock reaches 10:00, a new Position moves a meeting pill and leaves the click area behind, and the glass fades out and in when the thumbs buttons or a meeting pill appear. Two more faults in the code have the same cause: a measure taken during the slide is 8 points off, and a second poll thread can start.
- **Not asked:** the two new styles and the row of slots (#581), the 480 × 170 window and placement (#577), the drag's lift (#578), the live card (#579), a fix for a very wide pill that pushes the thumbs segment out of the window, a change to the tint or to Settings' glass.
- **Unsure:** none.

Differences from `Q28` (the confirmed goal): none. `Q28` names one glass rect and the spec has three, one per element, and the spec adds that a new tint shows at once (Q18); neither changes what `Q28` says. Q27's "the thumbs buttons outside the window" is left to #581 by Q29, which the owner answered with (a) while this cycle ran.

### Gaps

- Testable, AC34: it compared the frames of the slide with "the one sent after the pill settled", and by the design no frame is sent then (`slid` goes, and the reporter skips a frame equal to the last). fixed in Q30
- *Must never happen* 2, the pill goes while the pointer is over a button (normal use: a click on a thumbs button, then the pill goes): no criterion said the poll's thread uses the tested functions, or that its last pass makes the window ignore the mouse. fixed in Q31
- Consistent: `spec.md` *Out of scope* and `context.md` called Q29 open after the owner answered it. fixed in Q32

What the full check read against the code, with no gap:

- The problem's five faults are in the code: `hit`'s list has no clock and no Position (`src/routes/pill/+page.svelte:123`), `pill_look_set` moves only the pill inside the window (`src-tauri/src/lib.rs:522`), `look::glass` removes every view when the count changes (`src-tauri/src/look.rs:147`), and `pill_hit` starts a second thread after a clear and a set (`src-tauri/src/pill.rs:119`).
- One source, the look in memory: `look_set` is the only caller of `look::set` (`src-tauri/src/lib.rs:536`), and the other writes of `experimental` are in tests (`src-tauri/src/ai.rs`, after line 1046). `design.md` names the point and the order.
- AC36's radii: Capsule is 40 points high, Orb 32, Waveform has `--r-lg` 14, Card `--r-xl` 18, the hidden pill is 34 wide (`src/lib/Pill.svelte:125` to `156`, `design/tokens.css:31` to `37`).
- *Existing tests that change* names every test that reads `pill_hit` or the page's `glass_set`: `tests/pill.spec.ts:195`, `:212`, `:234`, `:237` and `tests/meeting.spec.ts:280`. `tests/look.spec.ts:156` reads Settings' `glass_set`, which stays.
- The line numbers in `context.md` *Code* and in A2 and A12 are right. `docs/adr/` ends at 0007, so the ADR is 0008. The three wiki pages exist.
- Size: 28 criteria in one group, settled by Q2 and Q27. No split question.

### Notes for the builder

- Playwright's `page.clock.install()` also replaces `requestAnimationFrame` (`tests/pill.spec.ts:9`, `tests/meeting.spec.ts:240`). A test that pauses the clock must run it on (`runFor`) before a `pill_frame` is sent, and AC35's frame counter then counts the fake frames, which is what the reporter uses too.
- Keep the poll's state in a struct with `set` and `pass` as methods, and put one instance in the static. Tests then make their own value and can't disturb each other in a parallel `cargo test`.
- `send` should end in `.catch(() => {})`, as the page's other `invoke` calls do, so a refused call is not an unhandled rejection.
- A11 has no run in `proof.md` yet. A3, A9 and A10 hold from run 1.
- `docs/wiki/testing/coverage.md` gives `pill.rs` the risk "Medium: IPC (`pill_hit`)". With the poll's thread and locks moved, write the row's risk as this job's: High, Concurrency.

## Cycle 4 (final)

No review. The owner took the recommended option of Q10 to Q14 and kept every fix of Q15 to Q24 (Q25). Each answered entry was read against `spec.md`, `design.md` and `context.md`:

- Q10: the rows "Ask, after Added without cleanup" and its two rows after a thumbs press, and AC27. Carried.
- Q11: *What changes*, AC67 and `design.md` *`PillSlot.svelte` and `Pill.svelte`*. Carried.
- Q12: *What changes*, AC13 and the worst-case fixture's Shortcut. Carried.
- Q13: AC37, AC64 and `design.md` *`pill_frame`*. Carried.
- Q14: the two Transcribe rows, *How to read the table* and `design.md`. Carried.
- Q15 to Q24: carried, with Q22 over Q15 (a paused recording is the Paused row, and muted combines only with Stop?) and Q24 over Q16 (Now keeps its `aria-label`).
- `context.md` *Decisions and ADRs* still called Q10 to Q14 open. Fixed in Q26.

`spec.md` and `design.md` are unchanged: 69 criteria, risk tier high. `## Open` is empty.

## Cycle 3 (focused, then full)

Focused on what cycle 2's fix changed (Q22 to Q24) and what those lines touch. The fix and its record are one commit (`d228cc0b`), so the diff read is that commit's. It found no gap, so a full check of the whole pack ran in the same cycle. It found no gap either. Nothing in the pack was changed.

### Goal, in my words

From `spec.md`, `design.md` and `context.md` alone:

- **Goal:** In every dictation and meeting state the pill is drawn inside today's 720 × 100 window, never wider than 480 points, with long text ending in "…" and every button in its row, and every button takes clicks at every width, also after the clock gets a new digit. It comes in two styles, Capsule and Waveform, with the look and motion of the approved prototype, line icons and no emoji, and a state change glides with no jump in size. The Settings preview is the same component as the pill.
- **Problem:** Long text runs past the window, the thumbs buttons can fall outside it, Stop can stop taking clicks after 10:00, the glass fades when buttons appear, Card's meeting pill shows only a warning icon, the preview doesn't look like the pill, and a state change swaps the whole pill at once.
- **Not asked:** the 480 × 170 window and placement (#577), the drag and its lift (#578), the live card and its lines (#579), a picker of states in the preview, one state source in Rust, a tooltip on cut text.
- **Unsure:** none. The five points the pack leaves to the owner are Q10 to Q14, open and non-blocking, and the pack is built on their recommended options.

Differences from `Q4` (the confirmed goal): none. VoiceOver, Reduce Motion and the glass are in the spec and not in `Q4`'s goal line; they come from #517 and don't change what `Q4` says.

### Gaps

No gaps.

What the focused check read against the code:

- Q22: `src-tauri/src/meeting_session.rs:446` to `452` send `mic: "paused"` and the words "Paused" while a recording is paused, and `src/lib/Pill.svelte:80` draws a paused recording with no mic words. The table, *What changes*, AC8, AC27 and `design.md` now agree.
- Q23: the two new rows are in the table, so in the fixture and the worst-case fixture (AC7, AC11, AC12, AC67). AC30 and AC65 check their click rects' kind. AC67 holds on the Error row, whose title AC13 cuts.
- Q24: `tests/calls.spec.ts:89` finds "Whisper, default" by a name that is not exact, so it still finds "Whisper, default Sends audio off this Mac". The locators with the exact name "Whisper" are at lines 69, 104, 105 and 120, and `design.md` *Existing tests that change* covers them.

What the full check read: the 13 checks, each *Must never happen* item and each stored value (`pill_style`, `pill_place`, the look in memory) against the code. `look::set` has one caller (`src-tauri/src/lib.rs:536`), so the look in memory has one point of change. The widest row with no detail to give way, Transcribe with the provider first, is about 466 points in Capsule and 469 in Waveform from the prototype's CSS, under 480.

### Notes for the builder

- AC30 checks that the click rects contain the thumbs buttons, not that they are no larger. Send the buttons slot for the Ask rows, as `design.md` *`pill_frame`* says, and not the shell: the rest of a dictation pill must let clicks through (*Must never happen* 2).
- AC49: a button's name from its content joins inline children with no space between them. Put no whitespace before the hidden ", default" and whitespace between it and the chip, so the name is "Whisper, default Sends audio off this Mac".
- AC67: "the detail is 200 points wide" has no tolerance. Compare within 1 point, as the rest of the criterion does.
- A recording that is hidden and muted, or hidden with Stop? set, is the Hidden row with the normal glyph: the table has only Hidden and Hidden, paused.
- Layout coordinates don't include a CSS `translate`. Keep the pill centred by flex, as today's `.spot` is (`src/routes/pill/+page.svelte:329`), not by `left: 50%` with `translate: -50%` as `PillLook.svelte`'s `.at` is, or the summed offsets are half a pill off.
- `questions.md`: Q22 replaces the "Paused, muted and Stop? combine" part of Q15's answer, and Q24 replaces the "hidden text in every default button" part of Q16's. Neither heading has a superseded tag, because the rest of each answer still holds. Read Q22 and Q24 as the newer word.

## Cycle 2 (focused)

Focused on what cycle 1's fix changed (Q10 to Q21) and what those lines touch. The fix and its record are one commit (`d9b1035c`), so the diff read is that commit's. 7 gaps, all fixed from the code and the recorded answers; no new question. No full check ran, because the focused check found gaps.

### Gaps

- Consistent (check 3), a muted recording that is paused: *What changes* and Q15 promised "Muted" on a paused recording, but the backend sends `mic: "paused"` in place of the mute (`src-tauri/src/meeting_session.rs:451`), so the real pill can't show it. fixed in Q22
- Complete, what makes a recording muted: no line said it is the `meeting` event's `mic`, not the mic words, so AC8's test had no payload to send. fixed in Q22
- *Must never happen* 4, the Ask after a fallback, after thumbs down: the widest dictation state (the reason, the pressed button and Fix it) was a sentence and no row, so no fixture played it. fixed in Q23
- *Must never happen* 1, a quick run of states: its failure state links AC65, which checked the slots and not the click rects. fixed in Q23
- Consistent, AC67 with AC13: "the label shows in full" fails on the worst-case fixture's Error row, whose 80-character title is cut at 160 points. fixed in Q23
- Testable, AC49: two readings of the name of a default provider's button with the Off Mac chip, and one of them breaks the name `tests/calls.spec.ts:89` uses. fixed in Q24
- Design (check 9), AC49: ", default" as hidden text in every default button names Now "Now, default", not "Transcribe now, default"; and the ADR of *New ADR* was in no row of *Outputs*. fixed in Q24

### Notes for the builder

- AC37: a send asked for by the state change can run in a `requestAnimationFrame` before the slots' `ResizeObserver` has set the new targets. Read the targets after the slots measured (or measure the new content in the same pass), or the first frame after the change carries the old, narrower glass.
- AC64: "never wider" has no tolerance. The spring from rest doesn't overshoot at stiffness 0.11 and damping 0.86, but a retarget in flight can by a fraction of a point; compare widths within 1 point, as AC31 does.
- Paused wins over muted in `slots()`, not in `shown()`: `shown()` passes the flags through (AC27), and the page sets `muted` from `mic === "muted"` on each `meeting` event, so it is false again once the backend confirms the pause.
- The Off Mac chip sits inside a `button`. Check that `getByRole("img", { name: "Sends audio off this Mac" })` still finds it there (`tests/calls.spec.ts:72`); when it doesn't, the test reads the button's name.
- `tests/calls.spec.ts:93` expects "Stays on this Mac" on the pill: it goes with the badge (Q8), as `design.md` *Existing tests that change* says.

## Cycle 1 (full)

Four lenses, then one fix. 26 gaps after the duplicates were merged: 20 fixed, 5 asked (all non-blocking, the pack is built on their recommended options), 1 not asked.

### Goal, in my words

From `spec.md`, `design.md` and `context.md` alone:

- **Goal:** In every dictation and meeting state the pill is drawn inside today's window, no wider than 480 points, with its text cut by "…" and every button inside it, and every button takes clicks at every width. It comes in two styles, Capsule and Waveform, that look and move as the approved prototype does, and a state change glides with no jump in size. The Settings preview is the same component as the pill.
- **Problem:** Long text runs past the window, the thumbs buttons can fall outside it, Stop can stop taking clicks after 10:00, the glass fades when buttons appear, Card's meeting pill shows only a warning icon, the preview doesn't look like the pill, and a state change swaps the whole pill at once.
- **Not asked:** the 480 × 170 window and placement (#577), the drag and its lift (#578), the live card and its lines (#579), a picker of states in the preview, one state source in Rust.
- **Unsure:**
  - What the pill shows when the thumbs buttons come after "Added without cleanup" (now Q10).
  - What decides the order of the Transcribe buttons (now Q14).

Differences from `Q4` (the confirmed goal): none. VoiceOver, Reduce Motion and the glass are in the spec and not in `Q4`'s goal line; they come from #517 and don't change what `Q4` says.

### Gaps

- Complete, the Ask after "Added without cleanup": the backend sends `dictation-ask` after a fallback too, and no row or criterion said whether the warning and the reason stay. asked in Q10 [code] [states]
- Design (check 9), AC12 can't be met as designed: three rows pass 480 points with every slot at its maximum, and nothing said which slot gives way. asked in Q11 [code]
- *Must never happen* 4, the longest Shortcut: the worst-case fixture had no long Shortcut, and the Listening hint is cut at 200 points with any Shortcut longer than the default. asked in Q12 [break]
- Design (check 9), the glass on a narrower pill: the "larger width" rule leaves bare glass past the pill on every change to a narrower pill, and the builder's check by eye says to stop when that shows. asked in Q13 [break]
- Complete, the Transcribe rows: nothing said what picks "Local first" or "provider first", or which button is the primary one. asked in Q14 [states]
- Complete, Paused with Stop?, and a muted recording with Stop?: no row or criterion, and the prototype's table is flat. fixed in Q15 [states]
- A second press on a pressed thumbs button: the table didn't say it is disabled, so a second click could send `feedback_set` again and restart the hide time. fixed in Q15 [break] [states]
- Testable, AC18: the buttons that call no command (hide, the first stop, close on the notes rows) had no criterion. fixed in Q15 [format]
- Consistent and testable, AC49 with AC7: the default Transcribe button's name is not its words today, and the chip's name inside the provider's button was not stated. fixed in Q16 [break] [code] [states] [format]
- Design (check 9), the detail slot of Waveform's Listening and Locked: the table and the prototype's `quiet` rule disagreed. fixed in Q17 [code]
- Testable, AC8 with AC47: Waveform's detail for a recording with mic words, and the status text for that row, were not stated. fixed in Q17 [format]
- *Must never happen* 1, a new Position or style while a meeting pill shows: the pill moves and keeps its size, no `ResizeObserver` fires, and no criterion checked the rects. fixed in Q18 [break] [states]
- Check 11 and consistent, a new tint: "skip a send that equals the last one" left the old tint on the glass after a `look` event, against today's behaviour and an existing test. fixed in Q18 [break] [code]
- Complete, a second change while the first is busy: no criterion for a run of states faster than the cross-fade. fixed in Q19 [states]
- Complete, the pill while it goes: `shown()` returns nothing during the fade, so the slots would empty and the pill shrink. fixed in Q19 [states]
- Words, "trace": two meanings, with no "not `GLOSSARY.md`'s Trace" line. fixed in Q20 [states]
- Words, "Locked": in no glossary, and readable as the whole of tap mode. fixed in Q20 [states]
- Words, "hidden": used for the Hidden row and for a pill that has gone, which need opposite click rects. fixed in Q20 [states]
- Testable, AC31 and AC33: "meeting rows" and "dictation rows" were not defined. fixed in Q20 [format]
- Testable, AC19 and AC20: "the same colours" as the prototype can't pass where the pack differs on purpose. fixed in Q20 [format]
- Format, AC47: the expected text pointed to `questions.md`. fixed in Q20 [format]
- Format, `context.md` line 10 called Q7 to Q9 open. fixed in Q20 [format]
- Format, words: the worst-case fixture was defined inline, and the Off Mac chip and the glyph had no glossary entry. fixed in Q20 [format]
- Consistent, existing tests missing from `design.md`: `tests/select-menu.spec.ts`, the `orb` and `card` fixtures of `tests/pill-settings.spec.ts`, the tint test, the default names in `tests/calls.spec.ts`. fixed in Q20 [code]
- ADR (check 12), and step 3's assumptions: *New ADR* said `None.` without testing the `pill_frame` decision; nobody listed that `requestAnimationFrame` runs in the real pill panel, or that `pill_frame` calls arrive in order. fixed in Q21 [format] [break]
- Sized (check 5): 61 criteria, now 69. Not asked: Q2 is the job's size check, where the owner sliced #576 into four jobs (foreman's note). [format]

### Notes for the builder

- Read `ignoring` from the window on each pass (`ns.ignoresMouseEvents()`, as `src-tauri/src/pill.rs:130` does today), not from a value the thread keeps. A poll that ends can set "ignore" just after a new poll set "take the mouse"; reading the window puts that right on the next pass.
- Make `set`, `pass`, `over` and `hover` work on a state value the caller owns, with the static `Mutex` only around it, so the Rust tests of AC39 to AC41 don't share one static across `cargo test`'s threads.
- In `PillSlot.svelte`, the content that fades out stays in the DOM for 170 ms: give it `pointer-events: none` (or `inert`), so a click never lands on a button of the state that is leaving.
- `PillSlot` renders the outgoing content with the key it was made with, but the buttons read live values (`choice`, `notes`): keep what a fading button shows from going empty when its value is cleared on the click.
- `pill_frame` with no look in memory yet (setup fills it only when the database opened, `src-tauri/src/lib.rs:1768`): treat `None` as Liquid Glass off, apply no glass, still apply the click rects, and don't fall back to a database read.
- Send one `pill_frame` when the page loads, also with nothing to show, so a reloaded page clears the rects Rust still holds.
- AC43's change to `look::glass` has no caller that needs more than 0 or 1 views after this job. Keep it small, and leave `let new = have.is_empty()` meaning "this view was just added" per view, or a view that stays would fade in again.
- `design.md` *Selectors the tests use* puts the class `trace` on the bars' element. In the prototype `.trace` is the badge's wrapper, and the bars are `.grow.wavebars .barsin`. Rename on the port, so AC10's "same DOM element" is the bars' element.
- `tests/pill-glass-contrast.spec.ts` finds the main words by the colour `rgb(245, 245, 247)` with no fill between the word and the pill. Keep the slots' wrappers without a fill of their own.
- The prototype's `Stop?` button is `#f5f5f7` on `#ff453a`, about 3.1:1. It is not one of AC57's states; check it by eye with the contrast spec's function when you record the changed colours in `build.md`.
- The meeting's level history: clear it when a new recording starts, as the page clears `wave` on `listening`, or the first 6 s of a recording show the last meeting's trace.
- AC16: "emoji character" has no definition. `\p{Extended_Pictographic}` is a test that the keycap symbols (⌥, ⌘, ⇧), "…" and "’" pass.
- AC15: 6 and 7 points have no tolerance. A sub-pixel layout may need the "within 1 point" of AC31.
- AC38: "never" can only be shown over what the test plays. Play every row of the fixture and a hide before reading `__calls`.
- AC57: "today's opacity for that setting" is 0.63, 0.765 and 0.9 at Glass opacity 0, 50 and 100, and 0.765 with Liquid Glass off (`tests/pill-glass-contrast.spec.ts`, `src/routes/pill/+page.svelte:336`).
