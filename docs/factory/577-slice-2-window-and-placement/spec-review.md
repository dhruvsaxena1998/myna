# Spec review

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
