# Spec review

## Cycle 5 (focused, then full)

Focused: the pack has no change after cycle 4's commit (`aecd79d9`), so the changed part is cycle 4's own fix, Q26: the two rows of the table *Myna's own error and warning texts*, AC74, the known risk under *Risk*, A16 to A18, and `design.md`'s rows, step 1 and changed tests for the Talk hint and `ALLOW`. Each was read against `proof.md` and against the code that sends the texts (`src-tauri/src/session.rs:789`, `:2158`, `:2669`, `src-tauri/src/meeting_session.rs:118`, `src-tauri/src/pill.rs:18`). No gap, so the full check ran in the same cycle.

### Goal, in my words

- **Goal:** The pill is one component in two styles, Capsule and Waveform, that looks like the approved prototype. Every state is one row of five slots, every button is in the row and takes a click, long text ends in "…", no pill is wider than 480 points, and each error or warning that Myna itself writes shows in full. A state change is instant, VoiceOver hears a state's words once, the Settings preview is the same pill, and the pill has one flat fill with no Liquid Glass.
- **Problem:** Today, for the person who dictates or records a meeting: long text runs past the pill's window, the thumbs buttons sit beside the pill where a click can miss them, a meeting pill in the Card style shows no words, the Settings preview doesn't match the real pill, sizes change between states, and VoiceOver hears the clock. For the developer, four styles and a glass view have to be kept working.
- **Not asked:** the springs, the cross-fade and Reduce Motion (#586); the new window and its placing (#577); the new drag (#578); the live card (#579); Liquid Glass on the pill (#587); a database change; shorter words for a text that carries a name or an error from outside Myna; a tooltip on a cut label or detail.
- **Unsure:** nothing.

Compared with `questions.md` Q1: no difference in the goal. Myna's own texts showing in full is not in Q1: the owner added it in Q21.

### Gaps

No gaps.

The 13 checks hold. The summary's counts match the tables (62 criteria: 49 by test, 7 by reading, 3 by screenshot, 3 after apply). Each *Must never happen* item's likely ways name a criterion, and no item is of class security or data loss, so none needs a fault matrix. The code under `src/`, `src-tauri/`, `tests/` and `design/` is as on `main` at `26c7442f`, and the lines the pack cites were read there. The table of Myna's own texts holds every text that reaches the Error row: `src-tauri/src/session.rs` builds an error at lines 487, 489, 645, 790, 869 and 870, and `src-tauri/src/meeting_session.rs` sends a warning at lines 155 and 170. `## Open` is empty. A16's line has neither `settled` nor `probe needed`, as Q25 decided: the owner accepted it unproven, and AC50 checks it after apply.

### Notes for the builder

- The status text of Writing up notes is "Writing up notes", with no percentage: the percentage is in the time slot, which `words()` leaves out. So VoiceOver doesn't hear the bar fill.
- The Settings page builds its own Listening state for the preview (`src/routes/settings/+page.svelte:302`). When `listening` gets `left`, that state needs `left: null`, or `pnpm check` fails.

## Cycle 4 (full)

### Goal, in my words

- **Goal:** The pill is one component drawn in two styles, Capsule and Waveform, and looks like the approved prototype. Every state is one row of five slots, every button is inside the pill and takes a click, long text ends in "…", and no pill is wider than 480 points. A state change is instant, and the pill has one flat fill with no Liquid Glass.
- **Problem:** Today long text runs past the pill's window, the thumbs buttons sit beside the pill where a click can miss them, a meeting pill in the Card style shows no words, the Settings preview doesn't match the real pill, sizes change between states, VoiceOver hears the clock, and four styles and a glass view have to be kept working.
- **Not asked:** The springs, the cross-fade and Reduce Motion (#586); the new window and its placing (#577); the new drag (#578); the live card (#579); Liquid Glass on the pill (#587); a database change; shorter words for a text that carries a name or an error from outside Myna.
- **Unsure:** Nothing.

Compared with `questions.md` Q1: no difference in the goal. Myna's own texts showing in full is not in Q1: the owner added it in Q21.

### Gaps

- Check 3, the pack against `proof.md`: A17 and A18 were still `probe needed`, the table of Myna's own texts kept two "if cut" lines, and AC74 and `design.md` changed the Talk hint and `ALLOW` only "when A18 finds them cut", though the proof settled both. Fixed in Q26.
- Step 4, Q25's answer not carried: *Risk* did not name A16 as a known risk, and A16 was still `probe needed`. Fixed in Q26.

The other checks hold. The code under `src/`, `src-tauri/`, `tests/` and `design/` is as on `main` at `26c7442f`, and the lines the pack cites for the Error row's texts, the look and the pill page were read there. The summary's counts match the tables (62 criteria: 49 by test, 7 by reading, 3 by screenshot, 3 after apply). Each *Must never happen* item's likely ways name a criterion. `## Open` is empty. No `Cut scope` question is written: both gaps carry results already decided, and Q9 settled the split.

### Notes for the builder

- `pill::ALLOW` fits its 200-point slot by half a point (199.5, `proof.md` A18). Port the prototype's detail type as it is: 13 px, regular weight, no letter spacing. Any change there cuts the hint and fails AC79.
- Capsule's Listening hint is 218 points wide with `Ctrl+Alt+Shift+Space` and 241 in the menu row (`proof.md` A17). The detail's 200-point maximum must not apply to it, or AC13 fails.
- If AC50 finds VoiceOver silent, `proof.md` A16 names the two ways out: move the status element to a part of the panel VoiceOver watches, or announce from the native side. That is a follow-up, not this build (Q25).
- At 30 seconds left, the status text of a dictation from the menu bar changes once, from "Listening Press … again to paste" to "Listening", so VoiceOver may say "Listening" one more time. AC48 holds: it is one change, not one per second.

## Cycle 3 (focused, then full)

Focused: the pack has no change after cycle 2's commit (`27c8b435`), so the changed part is cycle 2's own fixes, Q22 and Q23: the table *Myna's own error and warning texts*, AC79, AC80, A18, AC74, *Risk*, and `design.md`'s rows and tests for the new words. Each was read against the code that sends the Error row's texts. No gap, so the full check ran in the same cycle.

### Goal, in my words

- **Goal:** The pill has two styles, Capsule and Waveform, drawn as the approved prototype draws them. Every state is one row, every button is inside the pill and takes clicks, long text ends in "…", no pill is wider than 480 points, and each error or warning that Myna itself writes shows in full. VoiceOver hears a state's words once, the Settings preview is the same pill, a state change is instant, and the pill has no Liquid Glass.
- **Problem:** Today long text runs past the pill's window, the thumbs buttons can sit outside the window where no click reaches them, a Card meeting pill shows no words, the Settings preview differs from the real pill, sizes change between states, VoiceOver hears the clock, and four styles plus the glass view are costly to keep working. The person who dictates or records a meeting meets these.
- **Not asked:** the springs, the cross-fade and Reduce Motion (#586); the window's size and screen (#577); the drag (#578); the live card (#579); Liquid Glass on the pill (#587); a migration of the stored style; shorter words for a text that carries a name or an error from outside Myna; a tooltip on a cut label or detail.
- **Unsure:** nothing.

Compared with `questions.md` Q1: no difference in the goal. Myna's own texts showing in full is not in Q1: the owner added it in Q21.

### Gaps

No gaps.

The 13 checks hold. The summary's counts match the tables (62 criteria: 49 by test, 7 by reading, 3 by screenshot, 3 after apply). Each *Must never happen* item's likely ways name a criterion. The code under `src/` and `src-tauri/` is as on `main` at `26c7442f`, and every line the pack cites was read there. `## Open` is empty.

### Notes for the builder

- The row "No speech model" of the table of Myna's own texts covers every hint `active_for` writes, also the ones with no model's name, such as "No speech-to-text model runs on this Mac" (`src-tauri/src/session.rs:572`). AC80 reads that row and the row "Couldn’t add your words" by their titles: their hints keep today's words.
- AC79's test plays, for the two rows with "if cut" words, the words `proof.md` settles for A18.
- `tests/meeting.spec.ts:654` loops over the four styles with `orb` and `card` as the look. It becomes two styles, as the loops of `tests/pill.spec.ts` do.

## Cycle 2 (focused)

Read: what changed in the pack since cycle 1 (`c3c6c027`), which is Q21's answer, and what it touches: *Must never happen* 4, AC11 to AC13, the Error row, AC74, and the code that sends the Error row's texts.

### Gaps

- Step 4, Q21's answer not carried: `spec.md` had no criterion that Myna's own error and warning texts show in full, the meeting warning kept its long words, and `context.md` called Q21 open. Fixed in Q22 (AC79, AC80, the table *Myna's own error and warning texts*).
- Check 2, *Must never happen* 4 in normal use: a second warning of Myna's own is cut every time, "Couldn’t start meeting notes" with either of its hints (`src-tauri/src/meeting_session.rs:154`), and Q21 named no words for it. Fixed in Q22.
- Step 3, assumption not listed: whether "Talk, then stop it from the menu bar" and "Allow it in Settings › Voice typing" fit in 200 points can't be told from the code. Fixed in Q22 (A18, `probe needed`).
- Check 1, Q21's criterion allowed two readings: whether "each text Myna sends" holds a hint that carries a model's name or an outside error. Fixed in Q23.
- Check 3, AC74 and *Risk*: AC74 let `pill.rs` change only in `STYLES`, and *Risk* named no change in the session files, against Q21's two strings in Rust. Fixed in Q22.
- Check 9, `design.md`: no output, step or changed test for the new words (`src-tauri/src/meeting_session.rs:1335`, `src-tauri/src/session.rs:2158`). Fixed in Q22.

### Notes for the builder

- `pill::ALLOW` is also the body of the "Needs the Microphone" notification (`src-tauri/src/meeting_session.rs:118`): if A18 finds it cut and its words change, the notification changes with it.
- The notification "Couldn’t start meeting notes" (`src-tauri/src/meeting_session.rs:130`) keeps its words: only the `pill_warning` calls change.
- AC79's "not cut" is the same reading as AC13's: the content's width against its box, since the "…" is CSS.
- The mic words "Mic live · mirrored from Google Meet" (`src-tauri/src/meeting_session.rs:585`) are near 200 points and may end in "…" in Capsule's Recording row. That is AC13 working, not a fault.

## Cycle 1 (full)

### Goal, in my words

- **Goal:** The pill has two styles, Capsule and Waveform, that look like the approved prototype. Every state is one row, every button is inside the pill and takes clicks, long text ends in "…" and no pill is wider than 480 points, the marks are icons, VoiceOver hears a state's words once, and the Settings preview is the same pill. A state change is instant, and the pill has no Liquid Glass.
- **Problem:** Today long text runs past the pill's window, the thumbs buttons can fall outside the window where no click reaches them, a Card meeting pill shows no words, the Settings preview differs from the real pill, sizes change between states, VoiceOver hears the clock, and four styles plus the glass view are costly to keep working. It is the person who dictates or records a meeting who meets these.
- **Not asked:** the springs, the cross-fade and Reduce Motion (#586); the window's size and screen (#577); the drag (#578); the live card (#579); Liquid Glass on the pill (#587); a migration of the stored style.

Compared with `questions.md` Q1: no difference in the goal. Q1's "the fill it has today with Liquid Glass off" is one fixed value in the pack; Q12 records that choice.

### Gaps

- *Must never happen* 1, on every hide of a row with buttons: the design drew the kept state's buttons while the pill fades, with no click rect and no criterion. Fixed in Q13 (AC77). [break]
- Check 9, AC7, AC8 and AC47 for the row of the last 30 s: `slots()` and `words()` had no seconds left to tell it by. Fixed in Q14. [code]
- Check 3 and step 3, A5: `pillState.ts` imported `spoken()` from `./shortcut.ts`, which A5's proof doesn't cover. Fixed in Q14. [break] [code]
- Check 3, the buttons' tooltips: the pack allowed two readings, stay or go. Fixed in Q15 (AC78). [code]
- Check 3, AC57: Transcribe with the provider first, where the chip sits on the blue button, was not played. Fixed in Q16. [code]
- Check 3, *Existing tests that change*: the chip's contrast floor against `tests/calls.spec.ts:196` was not said. Fixed in Q16. [code]
- Check 3, *Existing tests that change*: `tests/pill.spec.ts:329` (the pill's `x` and width after thumbs up) was not listed. Fixed in Q20. [code]
- Check 2 and 3, words against `GLOSSARY.md` and `04-dictation.md`: "Listening, tap" and "Locked" named a mode that is gone and a lock that shows another row. Fixed in Q17. [states]
- Check 2, *Must never happen* 4: the worst-case Shortcut was not the longest, and two readings of what shows when the hint doesn't fit. Fixed in Q18 (A17). [states]
- Check 9, the mockups: an output with no criterion, and the four styles left in them. Fixed in Q19. [break] [code]
- Check 1, AC19 and AC20: no pass or fail for the rows the prototype has no state for, and no source for the prototype's half. Fixed in Q20. [format]
- Check 1, AC75: the keycap clause can't be checked in Waveform. Fixed in Q20. [format]
- Checks 3, 8 and 13, Q12: `context.md` and A15 called it open, and its answer ended with `(foreman)`. Fixed in Q20. [format] [states]
- Check 8, the note on ids: slice 1a's AC72 was not accounted for. Fixed in Q20. [format]
- Step 3, assumption not listed: VoiceOver announces the hidden status span in the pill's panel. Fixed in Q20 (A16). [break]
- Check 2, *Must never happen* 4 in normal use: Myna's own meeting warning is longer than the label's and the detail's maximums, so its hint is always cut. Asked in Q21. [states]

Checks 4 (compatible), 5 (sized), 6 (risk), 7 (network calls) and 12 (ADR) hold.

### Notes for the builder

- Make the buttons inert as the pill starts to go: for up to 40 ms the poll still takes the mouse, and `callDo` has no guard (`src/routes/pill/+page.svelte:83`).
- After a press on resume and before the backend's answer, the page still holds the words "Paused" (`src-tauri/src/meeting_session.rs:446`). Drop the held words on that press, or Capsule draws "Recording" with the detail "Paused".
- `pill::set_look` writes the two keys one after the other, with no transaction (`src-tauri/src/pill.rs:35`). AC2 is about a refused style, which writes nothing; it is no promise about a write that fails on the second key.
- `Keys.svelte` colours a sided modifier's small L or R with `--text-2`, a theme colour; today `Pill.svelte:164` overrides it with `.hud :global(kbd .side) { color: inherit }`. Keep that rule, or the mark can fail AC57.
- Before the first state there is no kept state: give the pill a first state to draw (today's page starts `pill` as Listening), so the `ResizeObserver` has its two elements at mount.
- `WAVE` stays 48: 48 bars of 2.5 points with 2-point gaps fill the prototype's 142-point space.
- The prototype's class `trace` is the badge's wrapper in the indicator slot, and its bars are in `.grow.wavebars .barsin`. `design.md`'s selectors give `trace` to the bars' element: rename when you port, and keep the bars' element outside any `{#if}` on the state (AC10).
- The Writing wave in Waveform is driven by the prototype's frame loop (`wt`). The component draws only, so the page owns the timer, and the Settings preview passes `still`.
- Comments that go stale: `src/lib/look.ts:15` ("data-liquid drops the pill's CSS glass") can be fixed, since AC74 names only `glassOn` and `syncGlass` there. Leave `src-tauri/src/lib.rs:544` and say so in `build.md`.
- A stored Shortcut is `Ctrl+…`, not `Control+…`, and a side is `RAlt` (`src/lib/shortcut.ts:6` to `11`).
- AC57's test name is a pattern: today's tests in `tests/pill-glass-contrast.spec.ts:62` carry a prefix before it. `tests.md` lists the real names.
- AC54 renames today's test at `tests/pill.spec.ts:146`. Keep its check that the pill moves when the setting changes.
- AC13's "ends in …" is CSS (`text-overflow: ellipsis`), so the DOM text has no "…": the test reads the computed style, and that the content is wider than its box.
- Notes failed with no `error` in the event: keep today's default "Something went wrong." in `shown()` (`src/routes/pill/+page.svelte:50`).
- `words()` joins the label and the detail with one space: with an empty detail, leave no space at the end.
- Clear the recording's trace history when a `meeting` event starts a new recording, as the page clears `wave` on `listening`.
- `04-dictation.md` line 59 says the pill "doesn’t draw them yet (#517)" for `dictation-lines`: the issue that draws them is now #579.
