## Open

### Q37: Skip A13's probe and cycle 7, and keep cycle 6's fixes?

**Blocking:** yes — it decides whether the job goes to the tests now or after another dev-build probe and a full review cycle
**Impact:** a glass line or a moving glass rect that only a probe would catch shows in the build's check by eye instead — the builder — rare — one round

Cycle 6 carried Q35 (Q36, `(enrich)`: the 0.25-point glass tolerance, `glassRect` in design.md, A13 in place of A11, and AC45 now names the conditions that show a line: Clear glass, a white window, three dictation lengths). It found that with Liquid Glass on today's CSS runs no slide (`src/routes/pill/+page.svelte:332`), so the glass rect the app sends is today's `getBoundingClientRect`, which proof run 2 already showed with no line at five widths. The only new case, Liquid Glass turned on mid-slide, is rare.

- (a) Mark A13 settled by proof run 2 and the CSS line, run no cycle 7, keep cycle 6's fixes, and go to the tests. The builder's check by eye and AC45 still look for a line.
- (b) Run A13's probe (a dev build, about 12 minutes) and cycle 7 (a full check), as the stage rules say.

**Recommendation:** (a). The probe would mostly repeat run 2's control, and the review limit was already reached at cycle 5 (Q33).

## Answered

### Q36: Q35 carried into the pack, and A13 in place of A11

**Answer:** The glass rects keep fractions and the click rects stay whole points. AC36, AC37, AC62 and AC64 compare a glass rect with the box within 0.25 points. AC45 names the conditions that show a line of glass. `design.md` has `glassRect()` beside `rect()`. A11 is gone and A13, `probe needed`, takes its place. (enrich)

Q35 is the owner's answer; this entry records where it went.

- `spec.md`: the line above the criteria says which rect is compared at which tolerance. The click rects of AC31, AC34, AC35, AC62 and AC71 stay within 1 point. AC45 is checked with Glass opacity at its clear end over a white window, after dictations of three lengths, because the line came and went with the pill's width.
- `design.md`: `glassRect(el, slides)` is `getBoundingClientRect()` less the computed `translate` of the `.spot`, never rounded. `rect()` is for click rects only. The radius comes from the glass rect's own width and height. The existing glass test compares within 0.25 points. The check by eye names A13.
- `context.md`: the glossary's Layout coordinates, Click rect and Glass list say which rect has fractions, and *Decisions and ADRs* lists Q35.
- A13 has three parts the code settles and one probe. With Liquid Glass on, today's CSS runs no slide (`src/routes/pill/+page.svelte:332`), so the translate taken out is 0 whenever the app sends a glass rect, and the glass rect is the same `getBoundingClientRect` as today's. The step guards the frame after a `look` event that turns Liquid Glass on in the middle of a slide, and #581's page. No criterion tests it: that frame is rare, and the probe covers it.
- Risk, the count of criteria (28) and the ADR don't change. The ADR's "layout coordinates" now reads by the glossary's new line.

### Q35: The glass rect when whole-point offsets leave a line of glass

**Answer:** (a) The glass rect keeps fractions: `getBoundingClientRect` with the slide's own translate taken out; click rects stay whole points; the glass criteria's tolerance drops to 0.25 points. Recommendation taken. (user)

The probe (proof.md, A11): WebKit rounds `offsetLeft` and `offsetWidth` each on its own, so a rect made of them can sit up to 0.75 points outside the pill. At widths 300.5 to 300.875 and 301.5 a 1-pixel line of glass showed past the pill over white, the same mark as a control rect made 1 point wider on purpose. `getBoundingClientRect` showed no line at any width. Today's Listening (300.0625 wide) shows none either way. The tests' 1-point tolerance passes with the line showing.

- (a) The glass rect keeps fractions: `getBoundingClientRect` with the slide's own translate taken out (the page knows it), so the rect is exact and still doesn't move while the pill slides. Click rects can stay whole points, since half a point doesn't matter for a click. The glass criteria's tolerance drops to 0.25 points.
- (b) Round the glass rect inward so it never passes the pill's edge. The pill's edge may then have up to 0.75 points with no glass behind it; whether that shows needs another probe.
- (c) Keep whole points, and accept the line as a known risk in *Risk*.

**Recommendation:** (a). It's the one the probe showed with no line, and it keeps AC34's rule that a slide doesn't move the rects.

### Q34: Keep the spec review's fixes (cycle 5)?

**Answer:** Keep them all. Recommendation taken. (user)

Q30: AC34 compares the frames sent while the pill slides in with the settled pill's box, and asks for at least one frame. Q31: new AC73 [reading], the poll's thread uses the tested functions and its last pass makes the window ignore the mouse. Q32: the pack no longer calls Q29 open.

**Recommendation:** keep them all.

### Q33: Stop the spec review here?

**Answer:** (a) Stop here; the fixes stand. Recommendation taken. (user)

Cycle 5 found three gaps and fixed all three itself (Q30 to Q32); none is open. The factory stops at the cycle limit and asks.

- (a) Stop here. The fixes stand, and the builder takes any remaining gap as a note.
- (b) Run more cycles.

**Recommendation:** (a). Nothing is open, and the three fixes are small.

### Q32: The pack still called Q29 open

**Answer:** `spec.md` *Out of scope* and `context.md` *Decisions and ADRs* no longer call Q29 open. Nothing else changed for it. (enrich)

The owner took option (a) of Q29 while cycle 5 ran. The spec was already built on (a).

### Q31: Nothing checked what the poll's thread does on its last pass

**Answer:** AC73, by reading: the thread decides with `pass`, `over` and `hover` only, and on the pass that finds no rect it makes the window ignore the mouse, sends `pill-hover` with `false` when the window was taking the mouse, and ends. *Must never happen* 2 lists the state "the pill goes while the pointer is over a button". (enrich)

AC39, AC40 and AC41 test the pure functions, and no criterion said the thread uses them. The most common end of the Ask is a click on a thumbs button, and 1.2 s later the pill goes with the pointer still over the click rect. A thread that ended there without the last step would leave the whole 720 × 100 window taking the mouse, and every test would still pass. Today's thread does this step (`src-tauri/src/pill.rs:129` to `138`), and `design.md` already told the builder to keep it. Now 28 criteria.

### Q30: AC34 compared with a `pill_frame` that is never sent

**Answer:** AC34 compares every `pill_frame` sent during the slide with the settled meeting pill's box, asks for at least one, and says that none has to follow the end of the slide. (enrich)

AC34 named "the one sent after the pill settled". The design removes `slid` and its `ontransitionend`, and the reporter sends only a frame that differs from the last one. The rect is in layout coordinates, so it is the same before and after the slide, and no frame follows the slide's end. A test that waited for one would fail on a correct build.

### Q29: The thumbs buttons beside a pill so wide that they leave the window

**Answer:** (a) Leave it to #581; slice 1a doesn't change where the thumbs segment sits. Recommendation taken. (user)

Q27 says slice 1a fixes "the thumbs buttons outside the window". Q28, the goal, says every button that shows takes clicks, on today's pill, and leaves the row to #581. On today's pill the thumbs segment sits beside the pill. At a centred Position it leaves the 720-point window when the pill is wider than about 500 points, which only a long reason after Added without cleanup reaches.

- (a) Leave it to #581. Slice 1a doesn't change where the thumbs segment sits or how wide the pill gets.
- (b) Slice 1a keeps the thumbs segment inside the window, by a limit on the width of today's pill or a new place for the segment.

Recommendation: (a). It is what Q28 says, and (b) changes the layout of a component that #581 replaces. The spec is built on (a): *Out of scope*.

### Q28: The goal, in my words (slice 1a)

**Answer:** Confirmed as written. (user)

In every state of today's pill, in each of today's styles, every button that shows takes clicks, also after the clock gets a new digit, and the window lets clicks through everywhere else. The page reports its click rects and its glass rect in one message per frame (`pill_frame`), measured in layout coordinates, and the Liquid Glass behind the pill doesn't fade when buttons appear or the pill changes size. Not in this slice: the two new styles, the five-slot row, `shown()`, the VoiceOver status element, the Settings preview and the `orb`/`card` change (#581).

### Q27: Split slice 1 into 1a and 1b

**Answer:** Split. This job builds slice 1a, the click area and the glass, on today's pill and styles. Slice 1b, the two styles and the row, is #581, blocked by this job. (user)

At the tests stage the spec had 69 criteria, about four times the factory's limit, and the format lens had flagged it in cycle 1; the foreman had waved it off as settled by Q2. The click area and the glass (AC30 to AC46, AC62 to AC64) depend on no part of the new row on the Rust side, and the page's measuring works on any component, so it builds first and fixes Stop after 10:00, the thumbs buttons outside the window and the glass fade. The tests written so far for all of slice 1 are on branch `factory/517-tests-wip` (`153523ef`) for #581 to reuse. Q4's goal is narrowed by Q28.

### Q26: `context.md` still called Q10 to Q14 open

**Answer:** `context.md` *Decisions and ADRs* now says the owner answered Q10 to Q14 with the recommended options, and lists Q25. Nothing else in the pack changed. (enrich)

The final cycle read every answered entry against `spec.md`, `design.md` and `context.md`. The spec and the design were already built on the recommended options of Q10 to Q14 (the three rows of the Ask after a fallback and AC27, AC67, AC13, AC64, and the order of the Transcribe buttons), and on Q15 to Q24 as Q22 and Q24 amend them. Only the status line in `context.md` was out of date.

### Q25: Keep the spec review's fixes?

**Answer:** Keep them all. Recommendation taken. (user)

The spec review settled Q15 to Q24 itself, as `(enrich)`. The owner names any to overturn.

**Recommendation:** keep them all.

### Q14: The order of the Local and provider buttons on the Transcribe question

**Answer:** (a) The default's button comes first and is the primary button. Recommendation taken. (user)

The table has the rows "Local first" and "provider first", and nothing said what picks one. Today the order is fixed, Local then the provider, and the default is only highlighted. In the prototype's two samples the first button is the primary one.

- (a) The default's button comes first and is the primary button.
- (b) A fixed order, Local then the provider, as today; the default is the primary button wherever it sits.

Recommendation: (a). It is what the table's two rows and the prototype show, and the countdown's choice is where the eye lands first. The spec is built on (a).

### Q13: The glass while the pill gets narrower

**Answer:** (a) Wider: the glass takes the new width at once. Narrower: the glass follows the pill's width on each frame. Recommendation taken. (user)

The design kept the glass at the larger of the old and the new width until the springs settle. On a change to a wider pill that puts the glass there before the pill arrives. On a change to a narrower one it leaves bare glass beside the pill, and the builder's check by eye says to stop when that shows.

- (a) Wider: the glass takes the new width at once, as designed. Narrower: the glass follows the pill's own width on each frame.
- (b) Keep the larger width in both directions, and accept the bare glass while the pill gets narrower.

Recommendation: (a). A3's probe already checks that the glass takes a new frame on every animation frame. The spec is built on (a): AC64.

### Q12: A long Shortcut in the Listening hint

**Answer:** (a) Capsule's Listening hint has no 200-point maximum. Recommendation taken. (user)

"Press ⌥Space again to paste" is already about 198 points wide, and a detail is cut at 200.

- (a) Capsule's Listening hint has no 200-point maximum. Listening has no buttons, so the row stays far under 480 points with the longest Shortcut.
- (b) The hint is cut at 200 points like any detail.

Recommendation: (a). A hint cut before "paste" doesn't say what the keys do. The spec is built on (a): AC13, and the worst-case fixture has a long Shortcut. Waveform's Listening shows no hint (Q17).

### Q11: Which slot gives way when a row would pass 480 points

**Answer:** (a) The pill is at most 480 points wide and the detail gets the width that is left; the label, the time and the buttons are never cut. Recommendation taken. (user)

With every slot at its maximum, three rows are wider than 480 points by the code lens's estimate: Notes failed with a long reason (about 510), Stop? with long mic words and a clock past 10:00 (about 490), Call detected with a long detail (about 495). The Ask after a fallback (Q10) is a fourth. The prototype has no rule for this.

- (a) The pill is at most 480 points wide, and the detail gets the width that is left: it ends in "…" sooner. The label, the time and the buttons are never cut.
- (b) A smaller fixed maximum for the detail in every row with buttons, such as 140 points.

Recommendation: (a). It cuts only when it must, and only the text that matters least. The spec is built on (a): AC67.

### Q10: What the pill shows when the thumbs buttons follow "Added without cleanup"

**Answer:** (a) As today: the warning, "Added without cleanup", the reason, and the thumbs buttons. Recommendation taken. (user)

The backend sends `dictation-ask` after a fallback too (`src-tauri/src/session.rs:866` to `874`). Today the pill keeps "Added without cleanup" and the reason, and the thumbs buttons appear beside it. The spec's table had one Ask row: check, "Added".

- (a) As today: the warning, "Added without cleanup", the reason, and the thumbs buttons. After a thumbs press the row keeps them.
- (b) As the table had it: the check and "Added" replace the warning once the thumbs buttons show.

Recommendation: (a). The user should still see that the cleanup didn't count, and why. The spec is built on (a): the row "Ask, after Added without cleanup", AC27.

### Q24: The name of the Transcribe question's default button, with the chip and for Now

**Answer:** The provider's name, then ", default" when it is the default, then the chip's "Sends audio off this Mac". Now keeps `aria-label="Transcribe now, default"`. `design.md` *Outputs* lists the ADR. (enrich)

AC49 gave two readings for an off-device provider that is the default: the chip's name before or after ", default". `tests/calls.spec.ts:89` finds the button by "Whisper, default" with an off-device fixture, and `design.md` says that name stays, so ", default" comes right after the provider's name. `design.md` put ", default" in hidden text for every default button, which would name Now "Now, default", against AC49's "Transcribe now, default": Now has no chip and keeps its `aria-label`. The same file's exact-name locators for "Whisper" (lines 69, 104, 120) change, because the chip is now inside the button. The ADR that `context.md` *New ADR* asks for was in no row of `design.md` *Outputs*.

### Q23: The rows after a thumbs press that follows a fallback, and two criteria that didn't check what they are linked for

**Answer:** The table has the two rows "After thumbs up, after Added without cleanup" and "After thumbs down, after Added without cleanup", so the fixtures play them. AC65 also checks the click rects. AC67 compares the label, the time and the buttons with the same row with a short detail. (enrich)

- Q10's option (a) keeps the warning and the reason after a thumbs press, but only as a sentence: no row, so no fixture played the widest dictation state (the label, an 80-character reason, the pressed thumbs button and Fix it), which *Must never happen* 4 is about.
- *Must never happen* 1 links "several states faster than the springs" to AC65, which checked the slots and not the `hits`.
- AC67 said the label "shows in full", but the worst-case fixture's Error row has a title of 80 characters, which AC13 cuts at 160 points. AC67 now says what Q11 means: the 480-point limit cuts no slot but the detail.

### Q22: A recording that is muted and paused

**Answer:** A paused recording is drawn as the Paused row, whether or not the call is muted. Muted combines only with Stop?. A recording is muted when the `meeting` event's `mic` is `muted`. (enrich)

Q15 said paused, muted and Stop? combine "as today", and *What changes* promised "Muted" on a paused recording. The backend can't say both: while a recording is paused, the `meeting` event has `mic: "paused"` and the words "Paused" in place of the mute (`src-tauri/src/meeting_session.rs:446` to `452`), and this job doesn't change the Meeting session. Today's pill draws a paused recording as "Paused" with no mic words (`src/lib/Pill.svelte:80`). The page holds both only for the moment between a press on pause and the backend's answer; Paused wins there too, so the row doesn't change twice. The pack also never said what makes a recording muted: it is the `mic` field, not the mic words. `shown()` still returns the flags it is given (AC27); the drawing rule is in `slots()` and AC8.

### Q21: An ADR for `pill_frame`, and two assumptions nobody listed

**Answer:** `context.md` *New ADR* now lists the `pill_frame` decision, and `spec.md` has A9 and A10 as `probe needed`. (enrich)

`pill_frame` changes how the pill page and Rust talk: one message per frame with the click rects and the glass rect, in layout coordinates, with the look from memory. It passes the three tests of `adr.md`: a later change touches both sides, a reader will ask why offsets and not `getBoundingClientRect`, and the two-message design it replaces was a real alternative. A9: `requestAnimationFrame` and `Spring` run in the real pill panel while another app is in front; A4's probe runs in an ordinary window. A10: `pill_frame` calls reach Rust in the order sent.

### Q20: Words and criteria the test writer could read two ways

**Answer:** Fixed in the pack, from the pack's own text and today's code. (enrich)

- "Trace" in `context.md`'s glossary now says it is not `GLOSSARY.md`'s Trace. "Locked", "Hidden", "Gone", "Glyph", "Off Mac chip" and "Worst-case fixture" have entries. AC33 and AC36 say "gone" for a pill that shows nothing, so it can't be read as the Hidden row.
- The table says which rows are dictation rows and which are meeting rows (AC31, AC33). The Error row is a dictation row.
- AC19 and AC20 except the points under *Where the prototype is not the source*.
- AC47 states the status text in full, with no pointer to Q9.
- `context.md` no longer calls Q7 to Q9 open.
- `design.md` *Existing tests that change* lists `tests/select-menu.spec.ts`, the `orb` and `card` fixtures of `tests/pill-settings.spec.ts`, the tint test of `tests/pill.spec.ts` and the default names in `tests/calls.spec.ts`.

### Q19: A quick run of states, and the pill while it goes

**Answer:** After a quick run of states the settled pill shows only the last one (AC65). While the pill goes it keeps the last state's content and width, as today (AC66). (enrich)

A normal dictation changes state faster than the 170 ms cross-fade. Today's page keeps the last state for the fade (`src/routes/pill/+page.svelte:19`), and *What stays* covers how each state hides. Without AC66, `shown()` returning nothing would empty the slots and shrink the pill during every hide.

### Q18: The rects after a change of Position, style or tint while the pill shows

**Answer:** The click rect and the glass rect follow a new Position and a new style (AC62), and a `look` event always sends a `pill_frame`, also when no rect changed (AC63). (enrich)

A recording pill shows for a whole meeting, so a change in Settings while it shows is normal use. A new Position moves the pill without resizing it, so no `ResizeObserver` fires. The payload holds no tint, so "skip a send that equals the last one" would have left the old tint on the glass; today the page sends again on every `look` event, and `tests/pill.spec.ts` holds that.

### Q17: Waveform's detail in the rows about the voice, and the status text

**Answer:** In Waveform, Listening, Locked, Recording and Paused have no detail, as the prototype's `quiet` rule draws them; a muted recording shows "Muted". The status element says the table's label and detail in both styles. (enrich)

The table gave these rows a detail and `design.md` told the builder to copy the prototype, where they have none. Q3 says the prototype wins and the spec records the difference: it is now in *What changes*, AC8 and `design.md`'s table of differences. AC58's keycaps are Capsule's. Q9's option (c) already says a label that isn't drawn is still said; the same now holds for a detail, and `words()` takes no style.

### Q16: The accessible name of the Transcribe question's default button

**Answer:** It keeps ", default", as today: "Local, default", "<provider>, default", "Transcribe now, default". A provider's button with the Off Mac chip also has "Sends audio off this Mac" in its name. (enrich)

AC49 said the buttons keep today's names and also that a button with words is named by its words; today the default's name is not its words (`src/routes/pill/+page.svelte:255` to `258`), and `tests/calls.spec.ts` finds the buttons by these names. The ", default" comes from hidden text in the button, not an `aria-label`, so the chip's name is still heard, as Q8's option (a) says.

### Q15: Recording states that combine, a pressed thumbs button, and the buttons that call no command

**Answer:** As today: Paused, muted and Stop? combine (the row "Paused, Stop?", AC8, AC27); a pressed thumbs button is disabled (AC68); hide, the first press on stop and close do what they do today (AC69). (enrich)

Stop is on the Paused row, so Paused with Stop? is normal use, and the prototype's flat table has no such state. Today's page shows the grey dot, "Paused", and hide, resume, Stop?; a rated thumbs button is `disabled` (`+page.svelte:228`); hide, the first stop and close call no backend command, so AC18 didn't cover them. *What changes* promises that what each button does stays.

### Q9: What the hidden status element says

**Answer:** (c) The label and the detail, without the details that lead into a countdown; unlabelled states still say their label; keys said by name. Recommendation taken. (user)

The issue says the status element "holds only the state's words", and that the clock, the countdown and the trace are not announced. Two details lead into a countdown: "Adding in" before "12 s", and "Stopping in" before "30 s".

- (a) The label and the detail, as drawn.
- (b) The label only.
- (c) The label and the detail, without the two details that lead into a countdown ("Adding in", "Stopping in"). A state with no drawn label (Waveform's Listening, Recording and Paused, and the hidden pill) still says its label; the hidden pill says "Recording" or "Recording paused", as today. The shortcut's keys are said by name ("Release Option Space to paste").

Recommendation: (c). An error's hint and a fallback's reason are worth hearing, and a half sentence is not.

### Q8: The Off Mac chip on the Transcribe question

**Answer:** (a) The chip on the provider's button whenever the Endpoint is off-device, in either order; no mark for one on this Mac. Recommendation taken. (user)

Today the provider's button is followed by an icon in both orders: a cloud named "Sends audio off this Mac" for an [Endpoint](../../../GLOSSARY.md#ai) that is off-device, a laptop named "Stays on this Mac" for one on this Mac (#478). The prototype draws a text chip, "Off Mac", inside the provider's button, and only in its sample with the provider first. Its sample with Local first has a short provider name and no chip. The issue's table has the same two rows.

- (a) The chip is on the provider's button whenever the Endpoint is off-device, in either order. An Endpoint on this Mac gets no mark. The chip keeps the name "Sends audio off this Mac" for screen readers.
- (b) As the prototype's two samples: the chip only when the provider is first.
- (c) As (a), and an Endpoint on this Mac keeps today's laptop icon, "Stays on this Mac".

Recommendation: (a). `GLOSSARY.md` says an off-device feature carries its mark, and the worst case still fits in 480 points, because the order of the buttons doesn't change their total width.

### Q7: The prototype's greys and green against the readable-over-white rule of #506

**Answer:** (a) Keep #506's rule; use the prototype's colours where they pass, else the nearest colour that passes. Recommendation taken. (user)

Job #506 set a rule that `tests/pill-glass-contrast.spec.ts` enforces: over a white desktop the pill's main words read at 4.5:1, and every other word and icon at 3:1, also at the clear end of Glass opacity (fill 0.63). By a rough calculation, three of the prototype's colours fall under 3:1 there: the grey of the detail and the time (`rgba(245,245,247,.62)`, about 2.8:1; today's `--hud-2` at .72 gives about 3.2:1), the green check (`#30d158`, about 2.5:1) and the words of the Off Mac chip (about 3.0:1). Q3 says the prototype wins over the issue. It doesn't say the prototype wins over #506.

- (a) Keep #506's rule. Use the prototype's colours where they pass. Where one fails, use the nearest colour that passes: `--hud-2` for the grey words, and a lighter green and chip text picked by the contrast spec.
- (b) Use the prototype's colours as they are, and lower the contrast spec's floors to what they reach.

Recommendation: (a). #506 was a bug the owner reported, and the change from .62 to .72 is hard to see beside the prototype.

### Q5: What the Waveform preview in Settings shows

**Answer:** 1. A fixed sample trace that doesn't move, as today's preview. Recommendation taken. (user)

Settings has no microphone input, so the Waveform preview of Listening needs levels from somewhere.

1. A fixed sample trace that doesn't move, as today's preview (`WAVE` in `src/lib/Pill.svelte`).
2. A simulated trace that moves like a voice, as in the prototype.

**Recommendation:** 1. A still sample trace: the preview shows the look, and a moving trace in Settings draws the eye away from the controls.

### Q4: The goal, in my words (slice 1) [superseded by Q28]

**Answer:** Confirmed as written. (user)

- **Goal:** In every state, the pill draws inside today's window and every button on it takes clicks, also after the clock gets a new digit. It changes state on springs with no jump in size. It comes in two styles, Capsule and Waveform, built the same as the approved prototype on `prototype/pill-motion`, with line icons and no emoji. The Settings preview is the same component as the real pill.
- **Problem:** Long text is cut off, the thumbs buttons can fall outside the window, Stop can stop taking clicks after 10:00, the glass fades when buttons appear, Card's meeting pill shows only a warning icon, the preview doesn't look like the pill, and a state change swaps the whole pill at once.
- **Not asked (later slices):** the 480 × 170 window and anchoring per Position (#577), the focused screen and placing again on a Position or screen change (#577), the drag and its lift (#578; a meeting pill drags as today), and the live card with its lines (#579).
- **Unsure:** none.

### Q6: Coverage topics for slice 1

**Answer:** None applies beyond what the issue settles; each ruled out in one line below. (user)

- Empty, loading, error and first-run states: every one is a row of the issue's state table.
- Partial failure, crash or quit partway: the pill draws state only; a quit works as today.
- Data an older Myna wrote: a stored `orb` or `card` reads as `capsule`; keys and values `capsule`, `wave` stay; no database change.
- A second press or run while busy: nothing new can be pressed or be in progress; the states come from the same events as today.
- New states: none beyond the table's rows, which the issue and the prototype define in full.

### Q3: Build the same design as the prototype, with icons

**Answer:** The design to build is the approved prototype on `prototype/pill-motion` (route `/prototype-pill`): the same sizes, corners, type, colours, icons, springs and fades. Don't use emoji; use icons. (user)

The prototype draws every button and status mark as a line SVG icon (thumbs up, thumbs down, hide, pause, play, stop, close, check, warning), so "icons, not emoji" matches it. Where the prototype and the issue disagree, the prototype wins and the spec records the difference. Recorded in #576's *Shared decisions*.

### Q2: Slice into tickets?

**Answer:** These four slices; this job builds slice 1. (user)

Parent #576. Slice 1: the styles and the row (#517, this job). Slice 2: the window and placement (#577). Slice 3: the drag (#578). Slice 4: the live card and its lines (#579, which takes #542's slice 3). The signals: several outcomes that ship on their own, well over 10 acceptance criteria, and high-risk parts mixed with medium ones.

### Q1: The goal, in my words [superseded by Q4]

**Answer:** Confirmed without changes, then narrowed to slice 1 by Q2. (user)

- **Goal:** In every state, the pill fits inside its window and every button on it takes clicks. It changes size smoothly between states, comes in two clearly different styles, shows on the screen I work on, and can grow a card for the live lines of #280.
- **Problem:** as listed in the issue's *Problem Statement*.
- **Not asked:** one state source in Rust, snapping to edges, keeping a dragged spot, two windows, live meeting notes.
- **Unsure:** whether this job draws #518's lines; read as yes from the issue's comment. Now slice 4 (#579).
