# Spec review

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
