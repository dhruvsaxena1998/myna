---
id: 581
title: "Slice 1b: The new pill"
issue: https://github.com/dhruvsaxena1998/myna/issues/581
created: 2026-12-14
---

## Summary

Slice 1b of #576 ([Q1](questions.md), [Q9](questions.md)). The [pill](context.md#glossary) is rebuilt as one component in two [styles](context.md#glossary), Capsule and Waveform, with the look of the approved [prototype](context.md#glossary): one [row](context.md#glossary) of five [slots](context.md#glossary), the thumbs buttons in the row, text that ends in "…", no pill wider than 480 points, line icons. State changes are instant. The pill has no Liquid Glass ([Q10](questions.md)).
Out of scope: the springs, the cross-fade and Reduce Motion (#586), the window (#577), the drag (#578), the live card (#579), Liquid Glass on the pill (#587).
Risk tier: high. 62 criteria: 49 by test, 7 by reading, 3 by screenshot, 3 after apply.

## Problem

The pill is the small panel that shows what Myna does while someone dictates or records a meeting. After slice 1a (#517) every button takes clicks, and these faults are left for its user ([Q1](questions.md), [#576](https://github.com/dhruvsaxena1998/myna/issues/576)):

- Long text is cut off: a long error, fallback reason or failed write-up runs past the pill's window.
- The thumbs buttons sit beside the pill, not in it. Beside a pill wider than about 500 points they fall outside the window, where no click reaches them ([#517 Q29][517Q]).
- With the Card style a meeting pill shows a warning icon and no words. Meeting states are drawn as Capsule whatever style is picked.
- The Settings preview doesn't look like the real pill: the pill's fill is set on the pill page, not in the component.
- Text, icons and buttons change size and weight between states, and the hidden recording pill is an upright bubble of another height.
- VoiceOver hears the whole pill as a live region, the clock included.
- The pill has four styles to keep working, and the Liquid Glass behind it needs a native view kept in step with every change of the pill ([Q10](questions.md)).

## What changes

How: [design.md](design.md). The look is the prototype's ([Q2](questions.md)); `design.md` lists each point where the prototype and the issue differ. The answers Q3 to Q25 of #517 hold ([Q6](questions.md)); they are linked below as "#517 Q<n>".

- **Two styles.** Settings › Voice typing › Pill offers Capsule and Waveform. Orb and Card are gone. A stored `orb` or `card` shows as Capsule. Saving any choice in Settings then stores `capsule`. The keys `pill_style` and `pill_place` and the values `capsule` and `wave` stay as they are ([Q5](questions.md)).
- **One row of five slots.** Every state is the same row: indicator, label, detail, time, buttons, in that order. A state change is instant: the pill takes its new content and size in one step. The springs and the cross-fade are #586.
- **One size per style.** The row is 40 points high in Capsule and 44 in Waveform, in every state. Text is 13 px. Buttons are 28 points high in Capsule and 30 in Waveform. A button that ends the row sits 6 points from the pill's edge in Capsule and 7 in Waveform.
- **A pill is never wider than 480 points.** A label longer than 160 points, a detail longer than 200 points and a provider name longer than 110 points end in "…". When a row with every slot at its maximum would still pass 480 points, the detail gives way: it gets the width that is left and ends in "…" sooner, and no other slot is cut ([#517 Q11][517Q]). Capsule's Listening hint has no 200-point maximum, so a [Shortcut](../../../GLOSSARY.md#shortcuts) of three modifiers and a key shows in full ([#517 Q12][517Q]). It gives way at 480 points like any detail, so the longest Shortcut the recorder saves is cut and not drawn past the pill's edge ([Q18](questions.md)).
- **Myna's own error and warning texts show in full** ([Q21](questions.md), [Q22](questions.md)). Each title and hint that Myna itself writes for the Error row fits its slot, 160 points for a title and 200 for a hint, in both styles. The texts that are longer today are shortened: the table *Myna's own error and warning texts* below lists every one. A hint that carries a model's name or an error from outside Myna is cut like any detail ([Q23](questions.md)).
- **Every button is in the row,** the thumbs buttons included, so it is inside the pill and inside the window. The [click rects](context.md#glossary) of slice 1a follow the new row.
- **Icons, not emoji** ([Q3](questions.md)). Every button without words and every status mark is one of the prototype's line icons: thumbs up, thumbs down, hide, pause, play, stop, close, check, warning.
- **Waveform.** In the states about the voice (Listening, its [last 30 s](context.md#glossary), Recording, Paused, Writing, Cleaning up) the indicator is a round [badge](context.md#glossary), and a [trace](context.md#glossary) of the last mic levels fills the space up to the time. Listening, its last 30 s, Recording and Paused have no label and no detail, as in the prototype: Listening shows no hint, its last 30 s show only "n s", and a recording shows no mic words. Writing and Cleaning up keep their label. A muted recording shows "Muted" as its detail, a grey badge with a slashed mic and a flat trace, also while Stop? shows. A recording is muted when the `meeting` event's `mic` is `muted`. A paused recording is drawn as Paused, whether or not the call is muted ([#517 Q22][517Q]). Every other state is drawn as in Capsule, at Waveform's sizes.
- **Both styles draw every meeting state.** The hidden recording pill is a row-height pill with the Myna [glyph](context.md#glossary), in place of today's upright bubble.
- **No Liquid Glass on the pill** ([Q10](questions.md)). The pill draws one fill, `rgba(28, 28, 30, 0.765)`, whatever the Liquid Glass switch and the Glass opacity slider say ([Q12](questions.md)). No glass view sits behind it. The Settings window keeps its glass. The switch's description under Settings › Experimental says "Uses macOS's own glass for the Settings window." ([Q11](questions.md)).
- **VoiceOver** hears a state's words once, from a hidden [status element](context.md#glossary), and never the clock, a countdown or the trace ([#517 Q9][517Q]).
- **The Settings preview** is the same component as the pill, with the same fill, in both styles. It shows Listening with a still sample trace ([#517 Q5][517Q]).
- **What stays:** the window (720 × 100 points), the pill's place in it at each [Position](context.md#glossary), the events that show and hide each state and their times, the show and hide (a fade with an 8-point slide), what each button does, each button's tooltip ([Q15](questions.md)), and the drag of a meeting pill. A button also goes as today: it is removed as soon as its pill starts to go, so no button shows on a fading pill ([Q13](questions.md)).

The states, slot by slot. "—" is an empty slot. This table is the contract, and [the fixture](context.md#glossary) is this table.

| State | Indicator | Label | Detail | Time | Buttons |
|---|---|---|---|---|---|
| Listening, hold | level bars | Listening | Release ⌥Space to paste | clock | — |
| Listening, menu | level bars | Listening | Press ⌥Space again to paste | clock | — |
| Listening, last 30 s | level bars | Listening | Adding in | n s | — |
| Writing | spinner | Writing… | — | — | — |
| Cleaning up | spinner | Cleaning up… | — | — | — |
| Added | check | Added | — | — | — |
| Added without cleanup | warning | Added without cleanup | the reason, such as Timed out | — | — |
| Error, and meeting warnings | warning | the title | the hint | — | — |
| Ask | check | Added | — | — | thumbs up, thumbs down |
| After thumbs up | check | Added | — | — | thumbs up, pressed |
| After thumbs down | check | Added | — | — | thumbs down, pressed; Fix it |
| Ask, after Added without cleanup | warning | Added without cleanup | the reason | — | thumbs up, thumbs down |
| After thumbs up, after Added without cleanup | warning | Added without cleanup | the reason | — | thumbs up, pressed |
| After thumbs down, after Added without cleanup | warning | Added without cleanup | the reason | — | thumbs down, pressed; Fix it |
| Call detected | live dot | Meeting detected or Huddle detected | what it is, such as Chrome | — | Start notes, close |
| Recording | record dot | Recording | the mic words when there are any | clock | hide, pause, stop |
| Stop? | record dot | Recording | the mic words when there are any | clock | hide, pause, Stop? |
| Paused | grey dot | Paused | — | clock | hide, resume, stop |
| Paused, Stop? | grey dot | Paused | — | clock | hide, resume, Stop? |
| Hidden | glyph | — | — | — | — |
| Hidden, paused | grey glyph | — | — | — | — |
| Call ended | record dot | Call ended | Stopping in | n s | Keep recording, Stop now |
| Transcribe, Local first | live dot | Transcribe | — | n s | Local, the provider, Skip if offered |
| Transcribe, provider first | live dot | Transcribe | — | n s | the provider, Local, Skip if offered |
| Transcribe now (no saved [Endpoint](../../../GLOSSARY.md#ai)) | live dot | Transcribe | — | n s | Now, Skip if offered |
| Writing up notes | spinner | Writing up notes | — | progress bar and n % | — |
| Notes saved | check | Notes saved | — | — | Open, close |
| Notes failed | warning | Couldn’t write up notes | the reason | — | Try again, close |
| Notes failed, unread pick | warning | Couldn’t write up notes | the reason | — | Open, close |

The provider's button carries the [Off Mac chip](context.md#glossary) when the Endpoint is [off-device](../../../GLOSSARY.md#ai), in either order ([#517 Q8][517Q]).

How to read the table:

- **Dictation rows and meeting rows.** The rows from Listening to After thumbs down, after Added without cleanup are the dictation rows. The Error row is one of them: a meeting warning comes through the same state. The rows from Call detected to the end are the meeting rows, the two Hidden rows included.
- **Which dictation shows which Listening row** ([Q17](questions.md)). A dictation held on the Shortcut shows Listening, hold. So does one locked by a double tap: it keeps the hold row and has no time limit (`04-dictation.md`). Only a dictation started from the menu bar's Start dictation, which has a time limit, shows Listening, menu, and then Listening, last 30 s once 30 seconds or less are left.
- **The Ask after a fallback** ([#517 Q10][517Q]). When the thumbs buttons follow Added without cleanup, the pill keeps the warning, the label and the reason, as today. After thumbs up and after thumbs down it keeps them too: the two rows that follow it in the table ([#517 Q23][517Q]).
- **A pressed thumbs button is disabled,** as today: a second press does nothing.
- **A recording's states combine.** Stop? holds together with Paused and with a muted recording, as today: Stop? only changes the stop button, and it goes back to stop after 3 s with no second press. Paused and muted don't show together ([#517 Q22][517Q]): while a recording is paused the backend sends `mic: "paused"` in place of the mute, so a paused recording is the Paused row. The same holds for the moment between a press on pause and the backend's answer, when the page still holds the mute.
- **The Transcribe question's order** ([#517 Q14][517Q]). The button of the question's default comes first and is the primary button: Local first when the default is Local, the provider first when it is the provider. Now is the primary button of its row.
- **In Waveform** the rows about the voice differ as *Waveform* above says. The status element says the table's label and detail in both styles (AC47).

### Myna's own error and warning texts

Every text that reaches the Error row with words written in Myna's code. "—" is a text this job doesn't change. The proof measured each one (A18).

| When | Title | Hint | Today, when it changes |
|---|---|---|---|
| A dictation hears nothing | Didn’t hear anything | Hold the keys while you talk | — |
| A dictation from the menu bar hears nothing | Didn’t hear anything | Talk, then stop it in the menu | "Talk, then stop it from the menu bar" |
| Input Monitoring is missing | Needs Input Monitoring | Allow it in Settings › Voice typing | — |
| The Microphone is denied | Needs the Microphone | the same hint | — |
| Accessibility is missing | Needs Accessibility | the same hint | — |
| No speech model is downloaded | No speech model | carries the model's name: not held to 200 points ([Q23](questions.md)) | — |
| The words can't be added | Couldn’t add your words | the error from outside: not held to 200 points | — |
| Meeting notes can't start, the Microphone allowed | Couldn’t start notes | Try the shortcut or the menu | "Couldn’t start meeting notes", "Try the Recording shortcut, or Start in the menu." |
| Meeting notes can't start, the Microphone not allowed | Couldn’t start notes | Allow Microphone in Settings | "Couldn’t start meeting notes", "Allow the Microphone in Settings › Meeting notes." |
| Myna can't hear the call's other side | Can’t hear the call | Allow System Audio in Settings | "Myna can’t hear the other people on the call", "Your mic is still recording. Allow System Audio in Settings › Meeting notes." |

The notification "Couldn’t start meeting notes" (`src-tauri/src/meeting_session.rs:130`) is not a pill text and keeps its words.

## Must never happen

None of these is of class security or data loss: the pill draws state and stores nothing but the two look keys ([#517 Q6][517Q]). So no item needs a fault matrix.

1. **A button that shows on the pill doesn't take a click** ([Q1](questions.md), [#517 Q28][517Q]). Failure states:
   - the thumbs buttons appear, or Fix it appears after thumbs down: [AC30](#the-click-area)
   - the thumbs buttons follow a fallback with a very long reason ([#517 Q29][517Q]): [AC30](#the-click-area), [AC11](#every-state-slot-by-slot)
   - a meeting pill changes state or width (Stop?, Call ended, Transcribe): [AC31](#the-click-area)
   - the clock gets a new digit, 9:59 to 10:00: [AC32](#the-click-area)
   - the pill is sliding in when it is measured: [AC34](#the-click-area)
   - several changes land in one animation frame: [AC35](#the-click-area)
   - the Position or the style changes while a pill shows: [AC62](#the-click-area)
   - several states follow each other within 200 ms: [AC70](#the-click-area)
   - a dictation shows over a recording and then goes: [AC71](#the-click-area)
   - the pill starts to go from a row with buttons (the Ask after 4 s, Notes saved after 8 s, close, a call that goes): [AC77](#the-click-area)
   - the pointer moves between click rects, or rects are cleared and set again before the [poll](context.md#glossary) has seen the clear: [AC74](#the-click-area)
2. **The pill's window blocks a click on the app underneath, where no button and no meeting pill is drawn** ([#517 Q28][517Q]). Failure states:
   - the pill has gone: [AC33](#the-click-area)
   - a dictation state with no buttons shows: [AC33](#the-click-area)
   - a dictation state with no buttons shows over a recording: [AC71](#the-click-area)
   - the pill goes while the pointer is over a button: [AC74](#the-click-area)
3. **A stored pill style breaks the pill, in this build or an older one** ([Q5](questions.md); `AGENTS.md`, *Compatibility*). Failure states:
   - `orb` or `card` is stored, from an older build: [AC1](#the-two-styles), [AC5](#the-two-styles)
   - an unknown value is stored: [AC1](#the-two-styles)
   - a caller saves `orb` or `card`: [AC2](#the-two-styles)
   - the user had Orb or Card and changes only the Position: [AC3](#the-two-styles)
   - an older build opens the data this build wrote: [AC2](#the-two-styles), [AC59](#what-stays-as-it-is)
4. **Text or a button is drawn past the pill's edge, or the pill is wider than 480 points** ([Q1](questions.md)). Failure states:
   - the longest payloads in every state: [AC11](#every-state-slot-by-slot), [AC12](#every-state-slot-by-slot)
   - a label, a detail or a provider name past its maximum: [AC13](#every-state-slot-by-slot)
   - a row whose slots at their maximums pass 480 points (Notes failed, Stop?, Call detected, the Ask after a fallback and its two rows after a thumbs press): [AC12](#every-state-slot-by-slot), [AC67](#every-state-slot-by-slot)
   - the longest Shortcut the recorder saves, in the Listening hint: [AC11](#every-state-slot-by-slot), [AC12](#every-state-slot-by-slot)
   - an error or a warning text of Myna's own is longer than its slot's maximum, so the part that says what to do is cut ([Q21](questions.md)): [AC79](#every-state-slot-by-slot), [AC80](#every-state-slot-by-slot)
5. **VoiceOver announces the clock or a countdown each second** ([#517 Q9][517Q]). Failure states:
   - the clock ticks while Listening or Recording shows: [AC48](#voiceover)
   - a countdown runs in the last 30 s of Listening, in Call ended or in Transcribe: [AC48](#voiceover)
   - the shell is a live region: [AC49](#voiceover)
6. **The Liquid Glass switch or the Glass opacity slider changes the pill** ([Q10](questions.md), [Q11](questions.md)). Failure states:
   - Liquid Glass is on when the pill shows: [AC36](#no-glass-on-the-pill), [AC75](#no-glass-on-the-pill)
   - Liquid Glass is turned on, or the slider moves, while the pill shows: [AC36](#no-glass-on-the-pill), [AC75](#no-glass-on-the-pill)

## Acceptance criteria

Words: [context.md](context.md#glossary). [The fixture](context.md#glossary) and [the worst-case fixture](context.md#glossary) are defined there. A pill that has [gone](context.md#glossary) is one that shows nothing; the [Hidden](context.md#glossary) rows are the recording pill drawn as the glyph. An element's box is its `getBoundingClientRect()` with no slide running. A click rect is in whole points, so it is compared with a box within 1 point. The page's selectors are in [design.md](design.md#selectors-the-tests-use).

The ids are those of the slice 1 spec (#517's pack at commit `e9785105`) and of slice 1a, so the draft tests and #586 name the same criteria. AC21 to AC25, AC65 and AC66 are #586's. AC37, AC39 to AC44, AC63, AC64 and AC73 are not here: see *No glass on the pill* and AC74. Slice 1a's AC72 (`src/lib/Pill.svelte`, `src/lib/PillLook.svelte` and `src/lib/look.ts` unchanged) is gone: this job rewrites the first two, and AC74 says what stays of `look.ts`. AC74 to AC80 are new.

### The two styles

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | With `pill_style` stored as `orb`, as `card` or as an unknown value, `pill::look` returns the style `capsule` and the stored Position. Proved by: `src-tauri/src/pill.rs`, `a_stored_orb_or_card_reads_as_capsule`. |
| AC2 | [test] | `pill::set_look` returns an error for the style `orb` and for `card`, and the stored `pill_style` and `pill_place` stay as they were. It saves `capsule` and `wave`. Proved by: `src-tauri/src/pill.rs`, `set_look_refuses_orb_and_card`. |
| AC3 | [test] | With `pill_style` stored as `orb`, reading the look and saving it back with a new Position leaves `capsule` in the `setting` table's `pill_style` row. Proved by: `src-tauri/src/pill.rs`, `a_new_position_after_orb_stores_capsule`. |
| AC4 | [test] | In Settings › Voice typing › Pill, the Style menu has two options, Capsule then Waveform. Proved by: `tests/pill-settings.spec.ts`, `the Style menu offers Capsule and Waveform`. |
| AC5 | [test] | When `pill_look_get` or a `pill-look` event gives the style `orb` or `card`, the pill page draws Capsule. Proved by: `tests/pill.spec.ts`, `a look of orb or card draws as Capsule`. |
| AC6 | [reading] | The type `Style` is `"capsule" \| "wave"`, `STYLES` in Rust and in the UI lists `capsule` then `wave`, and no markup or CSS for Orb or Card is left in `src/lib/Pill.svelte`, `src/lib/PillSlot.svelte`, `src/lib/PillLook.svelte`, `src/lib/pillState.ts` or `src/routes/pill/`. |

### Every state, slot by slot

| AC | Check | Criterion |
|---|---|---|
| AC7 | [test] | In Capsule, each row of the fixture shows what the table says in each slot: the indicator's kind, the label's text, the detail's text, the time's kind, and the buttons by their accessible names (AC49) in the table's order. A slot the table leaves empty is 0 points wide. Proved by: `tests/pill-states.spec.ts`, `capsule: each state shows the table's slots`. |
| AC8 | [test] | In Waveform, the rows Listening (hold and menu), Listening, last 30 s, Recording, Stop?, Paused and Paused, Stop? show the badge and the trace and have an empty label slot and an empty detail slot, also for a recording with mic words such as "Mic live". Listening, last 30 s keeps its time, "n s". Writing and Cleaning up show the badge, the trace and their label. A muted recording (a `meeting` event with `mic: "muted"`) has the detail "Muted", a grey badge, and every bar of its trace 3 points high, also while Stop? shows. After a press on pause it is drawn as the Paused row, with no detail. Proved by: `tests/pill-states.spec.ts`, `wave: the voice states show the badge and the trace`. |
| AC9 | [test] | In Waveform, every other row of the fixture shows the same slots as in Capsule, with the small indicator, no badge and no trace. Proved by: `tests/pill-states.spec.ts`, `wave: the other states show the table's slots`. |
| AC10 | [test] | In Waveform, the trace is the same DOM element from Listening to Writing to Cleaning up. Proved by: `tests/pill-states.spec.ts`, `wave: the trace stays in place from Listening to Writing`. |
| AC11 | [test] | For each row of the worst-case fixture in each style, every text and every button is inside the pill, at least 3 points from its left and right edges, and nothing is drawn outside the window. Proved by: `tests/pill-states.spec.ts`, `the longest payloads stay inside the pill`. |
| AC12 | [test] | For each row of the worst-case fixture in each style, the pill is at most 480 points wide. Proved by: `tests/pill-states.spec.ts`, `no state is wider than 480 points`. |
| AC13 | [test] | A label wider than 160 points, a detail wider than 200 points and a provider name wider than 110 points are cut to that width and end in "…". The Off Mac chip of a cut provider name still shows in full. Capsule's Listening hint is not cut at 200 points: with the Shortcut `Ctrl+Alt+Shift+Space` it shows in full, keycaps included (A17). The worst-case fixture's longer Shortcut is AC11's and AC12's: its hint shows in full or is cut where the pill reaches 480 points. Proved by: `tests/pill-states.spec.ts`, `long text ends in an ellipsis`. |
| AC14 | [test] | The pill is 40 points high in every row of the fixture in Capsule, and 44 points high in every row in Waveform, the two Hidden rows included. Proved by: `tests/pill-states.spec.ts`, `one row height per style`. |
| AC15 | [test] | In each row of the fixture that has buttons, the right edge of the last button is 6 points from the pill's right edge in Capsule and 7 points in Waveform. Proved by: `tests/pill-states.spec.ts`, `a trailing button sits at the style's inset`. |
| AC16 | [test] | In every row of the fixture in each style, the pill's text holds no emoji character, and each button with no words holds one `svg` icon. Proved by: `tests/pill-states.spec.ts`, `icons, never emoji`. |
| AC17 | [test] | The hidden recording pill shows only the glyph and has no button. A click on it with no drag shows Recording again. Proved by: `tests/meeting.spec.ts`, `the hidden pill is a row-height pill with the glyph, and a click opens it`. |
| AC18 | [test] | Each button of the fixture that calls a backend command today calls it with the same arguments: thumbs up and thumbs down `feedback_set`, Fix it `dictation_fix`, Start notes `call_start`, close on Call detected `call_dismiss`, pause and resume `meeting_pause`, Stop? `call_stop`, Keep recording `call_keep`, Stop now `call_stop`, Local, the provider and Now `meeting_stt_choose`, Skip `meeting_stt_skip`, Open `meeting_open`, Try again `meeting_retry`. Proved by: `tests/pill-states.spec.ts`, `each button calls today's command`. |
| AC67 | [test] | In each row of the worst-case fixture in each style whose detail is longer than the width it gets, the pill is 480 points wide within 1 point or the detail is 200 points wide, the detail ends in "…", and the label, the time and the buttons slot are each as wide, within 1 point, as in the same row with a detail of one word: the 480-point limit cuts no slot but the detail. A label or a provider name past its own maximum is still cut there (AC13). Proved by: `tests/pill-states.spec.ts`, `only the detail gives way at 480 points`. |
| AC68 | [test] | A pressed thumbs button is disabled: after thumbs up, and after thumbs down, a second click on the pressed button sends no `feedback_set`. Proved by: `tests/pill-states.spec.ts`, `a pressed thumbs button takes no second press`. |
| AC69 | [test] | The buttons that call no backend command do what they do today. Hide shows the Hidden row. The first press on stop shows Stop? and calls nothing, and with no second press the row shows stop again after 3 s, also while paused. Close on Notes saved and on Notes failed makes the pill go. Proved by: `tests/pill-states.spec.ts`, `hide, the first stop and close call no command`. |
| AC79 | [test] | In each style, for each row of the table *Myna's own error and warning texts*, a `dictation` event with `state: "error"` and the row's title and hint shows the title in the label slot and the hint in the detail slot, and neither is cut: the text's content is no wider than its box. The rows whose hint is not held to 200 points are played for their title only. Proved by: `tests/pill-states.spec.ts`, `Myna's own error and warning texts show in full`. |
| AC80 | [reading] | Every title and hint that reaches `pill::error` with words written in Myna's code (`src-tauri/src/session.rs`, `src-tauri/src/meeting_session.rs`, `pill::ALLOW`) is a text of the table *Myna's own error and warning texts*, letter for letter, and the list AC79's test plays is that table. |
| AC19 | [screenshot] | Capsule in each row of the fixture, beside the prototype's same state: the same sizes, corners, type, colours and icons, except the points under [*Where the prototype is not the source*](design.md#where-the-prototype-is-not-the-source). The prototype's half is a screenshot of `/prototype-pill` on a checkout of `origin/prototype/pill-motion`, which is not this branch (AC60). A row the prototype has no state for (Paused with Stop?, a muted recording with Stop?, the three rows of the Ask after Added without cleanup, and any other the builder finds) is shown alone, and passes when its sizes, corners, type, colours and icons are those of the rows it is built from. |
| AC20 | [screenshot] | Waveform in each row of the fixture, beside the prototype's same state: the same sizes, corners, type, colours and icons, except the points under [*Where the prototype is not the source*](design.md#where-the-prototype-is-not-the-source). The prototype's half is a screenshot of `/prototype-pill` on a checkout of `origin/prototype/pill-motion`, which is not this branch (AC60). A row the prototype has no state for (Paused with Stop?, a muted recording with Stop?, the three rows of the Ask after Added without cleanup, and any other the builder finds) is shown alone, and passes when its sizes, corners, type, colours and icons are those of the rows it is built from. |

### Which state shows

| AC | Check | Criterion |
|---|---|---|
| AC27 | [test] | `shown()` returns the dictation state whenever a dictation state or the Ask shows, whatever the meeting state is. With no dictation state it returns, in this order: Call ended for a recording whose call is ending; the recording's state (Recording, Stop?, Paused, Hidden, Hidden paused); Call detected; Transcribe; the notes' state; nothing. One case for each pair of a dictation state (none, Listening, Writing, Cleaning up, Added, Added without cleanup, Error, Ask, Ask after Added without cleanup) and a meeting state (none, Call detected, Recording, Stop?, Paused, Hidden, Call ended, Transcribe, Writing up notes, Notes saved, Notes failed). The Ask after Added without cleanup carries the fallback's reason. The recording's flags pass through as they are given: one more case has paused, muted and Stop? all set and returns a recording with all three. Which row that draws is AC8's. Proved by: `tests/pill-state.node-test.mjs`, `each pair of a dictation state and a meeting state`. |
| AC28 | [test] | With `showPill` off, `shown()` returns nothing for a recording, Call ended for a recording whose call is ending, and Transcribe for a question. Proved by: `tests/pill-state.node-test.mjs`, `showPill off hides the recording and keeps the call ending and the question`. |
| AC29 | [reading] | `src/routes/pill/+page.svelte` picks the state to draw only by calling `shown()` from `src/lib/pillState.ts`. `shown()` reads no clock and nothing outside its arguments. |

### The click area

| AC | Check | Criterion |
|---|---|---|
| AC30 | [test] | In each style, while the Ask shows, the `hits` of the last [`pill_frame`](context.md#glossary) contain the box of each thumbs button. After thumbs down they contain the pressed button and Fix it. The same holds for the Ask after Added without cleanup with the worst-case fixture's reason, where each of these buttons is also inside the window. Proved by: `tests/pill.spec.ts`, `the thumbs buttons are inside the click rects`. |
| AC31 | [test] | In each meeting row of the fixture in each style, the `hits` of the last `pill_frame` are one rect equal to the pill's box, within 1 point. Proved by: `tests/pill-states.spec.ts`, `a meeting pill's click rect is the pill`. |
| AC32 | [test] | When the recording's clock goes from 9:59 to 10:00 and the pill gets wider, a later `pill_frame` has the rect of the wider pill, and the Stop button's box is inside it. Proved by: `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00`. |
| AC33 | [test] | The `hits` of the last `pill_frame` are empty once the pill has gone, and in each dictation row of the fixture that has no buttons, in each style. Proved by: `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone`. |
| AC34 | [test] | With Reduce Motion off, with Liquid Glass off and with it on, at least one `pill_frame` with a click rect is sent between the `meeting` event that starts a Recording pill's slide and the moment the pill has settled, and in every one of them the click rect's `y` and `h` are those of the settled pill's box, within 1 point. No `pill_frame` has to follow the end of the slide. Proved by: `tests/meeting.spec.ts`, `the rects are layout coordinates, not moved by the slide`. |
| AC35 | [test] | The page sends at most one `pill_frame` per animation frame: when a `meeting` event and a `pill-look` event with a new Position arrive in the same task while Recording shows, no two `pill_frame` calls fall in one animation frame, and the click rect of the last one equals the pill's box, within 1 point. Proved by: `tests/meeting.spec.ts`, `one pill_frame per animation frame at most`. |
| AC38 | [test] | The pill page never calls `pill_hit` or `glass_set`. Proved by: `tests/pill.spec.ts`, `the pill page reports only pill_frame`. |
| AC62 | [test] | While Recording shows, after a `pill-look` event with a new Position the `hits` of the last `pill_frame` are the pill's box at its new place, within 1 point. While the Ask shows, after a `pill-look` event that changes the style from Capsule to Waveform the `hits` contain the box of each thumbs button at its new place. Proved by: `tests/pill.spec.ts`, `the rects follow a new Position and a new style`. |
| AC70 | [test] | After Listening, Writing, Added and the Ask are sent 50 ms apart, the pill shows only the Ask row's slots, and the `hits` of the last `pill_frame` contain the box of each thumbs button. Proved by: `tests/pill.spec.ts`, `a quick run of states ends with the thumbs buttons inside the click rects`. |
| AC71 | [test] | While Recording shows, a Listening that starts makes the `hits` of the last `pill_frame` empty. Once the dictation has gone, they are one rect equal to the pill's box, within 1 point. Proved by: `tests/meeting.spec.ts`, `a dictation over a recording takes the click rect away and gives it back`. |
| AC74 | [reading] | The Rust side of the click area is slice 1a's, unchanged. In `src-tauri/src/pill.rs` the change touches only `STYLES` and the tests of `look` and `set_look`: `ALLOW`, `pill_frame`, `poll`, `set`, `pass`, `over`, `hover` and the tests `the_pointer_is_over_any_of_several_rects`, `pill_hover_is_sent_only_when_the_window_starts_or_stops_taking_the_mouse` and `the_poll_starts_once_and_ends_when_no_rect_is_set` are as on `main`. `src-tauri/src/look.rs` and `src/lib/pillFrame.ts` are unchanged. `glass_set` in `src-tauri/src/lib.rs`, and `glassOn` and `syncGlass` in `src/lib/look.ts`, are unchanged. |
| AC77 | [test] | In each style, as soon as the pill starts to go from a row with buttons, the pill holds no `button` element, and the `hits` of the last `pill_frame` are empty: after the Ask's 4 s, after Notes saved's 8 s, after close on Call detected and on Notes failed, and when a `call` event takes Call detected away. Proved by: `tests/pill-states.spec.ts`, `a pill that goes shows no button`. |
| AC46 | [after apply] | In the installed app, in each style: a click on thumbs up after a dictation rates it, and during a recording a click on hide, pause and stop each works. |

### No glass on the pill

Slice 1a's AC36 changes to the criterion below. Its AC37, AC63 and AC64 are gone with the glass: they were about a glass rect that stays, takes a new tint or takes a new width. AC43 is still true of `look::glass` and is no criterion of this job (AC74 says the file is unchanged). AC45 changes to the check below.

| AC | Check | Criterion |
|---|---|---|
| AC36 | [test] | With Liquid Glass on, the `glass` of every `pill_frame` is empty: while Listening, the Ask and Recording show, once the pill has gone, and after a `look` event turns Liquid Glass on while Recording shows. Proved by: `tests/pill.spec.ts`, `Liquid Glass: the pill page sends no glass rects`. |
| AC75 | [test] | In each style, with Liquid Glass off, and with it on at Glass opacity 0, 50 and 100, the pill looks the same: the shell's background is `rgba(28, 28, 30, 0.765)` and it has no `backdrop-filter`; in Capsule, the letters of the Listening hint's keycaps have one colour; and while no pill shows, the positioned element's `translate` is the same, so the pill slides in with Liquid Glass on as with it off. A `look` event that moves Glass opacity from 50 to 0 while Listening shows leaves the shell's background as it was. Proved by: `tests/pill-glass-contrast.spec.ts`, `the pill draws the same with Liquid Glass on or off`. |
| AC76 | [test] | Under Settings › Experimental, the Liquid Glass switch's description is "Uses macOS’s own glass for the Settings window." Proved by: `tests/look.spec.ts`, `Liquid Glass: a switch in Experimental features, off by default, that saves and marks the page`. |
| AC45 | [after apply] | In the installed app with Liquid Glass on: no glass shows behind or beside the pill while Listening, the Ask and a recording show, the pill looks as it does with Liquid Glass off, and the Settings window still has its glass. |

### VoiceOver

| AC | Check | Criterion |
|---|---|---|
| AC47 | [test] | The pill page has one element with `role="status"`. It is visually hidden, and for each row of the fixture its text is the row's label and detail from the table, joined by one space, and the same in both styles, also where Waveform draws no label or detail. Three exceptions: the details "Adding in" and "Stopping in" are left out; the two Hidden rows say "Recording" and "Recording paused"; the Shortcut's keys are said by name, as in "Release Option Space to paste". It is empty when no pill shows. Proved by: `tests/pill-states.spec.ts`, `the status element says each state's words`. |
| AC48 | [test] | The status element's text doesn't change across 3 s of clock ticks in Listening, Listening, last 30 s, Recording, Call ended and Transcribe. Proved by: `tests/pill-states.spec.ts`, `the status text does not change with the clock`. |
| AC49 | [test] | The pill's [shell](context.md#glossary) has no `role="status"` and no `aria-live`. Its buttons keep today's accessible names: Good dictation, Bad dictation, Fix it, Hide recording pill, Pause recording, Resume recording, Stop recording, Stop recording now, Dismiss, and the words of each button that has words. The default button of the Transcribe question keeps ", default" at the end of its name, as today: "Local, default", "Transcribe now, default" and, for the provider, its name then ", default". A provider's button with the Off Mac chip also has "Sends audio off this Mac" at the end of its name: "Whisper Sends audio off this Mac", and "Whisper, default Sends audio off this Mac" when it is the default ([#517 Q24][517Q]). Proved by: `tests/pill-states.spec.ts`, `the shell is not a live region and its buttons are named`. |
| AC78 | [test] | The buttons keep today's tooltips (`title`): "Good dictation", "Bad dictation", "Hide (click it to bring it back)", "Pause", "Resume", "Stop", and on the provider's button the provider's full name, also when the name is cut at 110 points. Proved by: `tests/pill-states.spec.ts`, `the buttons keep today's tooltips`. |
| AC50 | [after apply] | In the installed app with VoiceOver on, a dictation from Listening to Added is announced once per state, and the clock is not announced. |

### The Settings preview

| AC | Check | Criterion |
|---|---|---|
| AC51 | [test] | In each style, the Settings preview and the pill page's Listening (hold, the same shortcut) have the same width and height within 1 point, the same corner radius, the same background colour, the same font size and the same slots filled. Proved by: `tests/pill-settings.spec.ts`, `the preview draws the same as the pill`. |
| AC52 | [test] | The Waveform preview's trace is a still sample: its bars are not all one height, and their heights are the same 1 s later. Proved by: `tests/pill-settings.spec.ts`, `the Waveform preview shows a still sample trace`. |
| AC53 | [screenshot] | Settings › Voice typing › Pill with the preview in Capsule and in Waveform, light and dark. |

### What stays as it is

| AC | Check | Criterion |
|---|---|---|
| AC26 | [test] | The pill hides after the same times as today: Added after 1.6 s, Added without cleanup after 2.6 s, an error after 4 s, Ask after 4 s, 1.2 s after thumbs up, 4 s after thumbs down, at most 8 s while the pointer is over the buttons and 1.5 s after it leaves, and Notes saved after 8 s. Proved by: `tests/pill.spec.ts`, `the pill hides after the same times as today`. |
| AC54 | [test] | In each style and at each Position, the pill keeps today's gaps inside the 720 × 100 window: 24 points to the bottom edge at the bottom Positions, 12 to the top edge at the top Positions, 24 to the right edge at the right Positions, and centred at the others. Proved by: `tests/pill.spec.ts`, `sits against the edges of its position, in both styles`. |
| AC55 | [test] | A press and a move of 4 points or more on a meeting pill, outside its buttons, calls `plugin:window\|start_dragging` once, and the page never calls `pill_drag`. Proved by: `tests/meeting.spec.ts`, `a drag on a meeting pill moves the window as today`. |
| AC56 | [test] | In onboarding, a `dictation` event with `{ state: "listening" }` marks the key test as heard. Proved by: `tests/onboarding.spec.ts`, `a listening event marks the key test as heard`. |
| AC57 | [test] | With Liquid Glass off, and with it on at Glass opacity 0, 50 and 100, the pill's main words read at 4.5:1 over a white desktop and every other word and icon at 3:1, in each style, for Listening, Recording, Call detected, Call ended, Notes saved, Ask, and Transcribe with Local first and with the provider first, the Endpoint off-device in both ([#517 Q7][517Q]). The Off Mac chip's words read at 4.5:1 in both orders, the floor job 478 set for the off-device badge ([Q16](questions.md)). Proved by: `tests/pill-glass-contrast.spec.ts`, `the <state> pill reads over a white desktop`. |
| AC58 | [test] | In Capsule, the Listening detail draws the shortcut's keycaps, and a sided modifier keeps its small L or R. Proved by: `tests/pill.spec.ts`, `AC91: right ⌥ shows its R on the pill, and a key with no side none (Q51)`. |
| AC59 | [reading] | The change has no database migration and adds or renames no `setting` key. `tauri.conf.json` keeps the pill window at 720 × 100, and `pill::place` is unchanged. |
| AC60 | [reading] | The change has no `src/routes/prototype-pill/` folder, no `pill_drag` command, and no `Spring` or `Tween` from `svelte/motion` in the pill's files. |
| AC61 | [reading] | The pages under `## Wiki pages` of [context.md](context.md#wiki-pages), `README.md`, `DESIGN.md`'s *HUD pill* entry and its Liquid Glass paragraph, and ADR 0008's line on the glass list say what the pill does after this change. In the mockups `docs/index.html` and `docs/settings.html`, the Liquid Glass switch's description names only the Settings window, and `docs/settings.html` offers the two styles, with no Orb or Card option, rule or body ([Q19](questions.md)). The **Code:** line of `04-dictation.md` has the new files. |

## Out of scope

- Slot widths on springs, the 170 ms cross-fade, the prototype's show spring, Reduce Motion followed live and for the new moving parts, a quick run of states settling mid-spring, and the criterion that the pill keeps its state while it goes: #586 (AC21 to AC25, AC65, AC66 of the slice 1 spec). In this job a pill that goes shows no button (AC77).
- Liquid Glass on the pill: #587. The Rust that draws it (`look::glass`, the `glass` of `pill_frame`) stays for that job.
- The fixed 480 × 170 window, anchoring per Position, the pill on the screen of the focused window, and placing again on a Position or screen change: #577.
- `pill_drag`, the lift, the release poll and the clamp on drop: #578. A meeting pill drags as today.
- The live card, its lines and the "Live lines" row of the issue's table: #579. The pill still doesn't draw `dictation-lines`.
- The Settings preview's stage growing to 200 px: it grows for the card, so it goes with #579. The stage keeps its height.
- A picker of states in the Settings preview.
- One state source in Rust for the pill, snapping to edges, keeping a dragged spot, two windows, live meeting notes (#517, *Out of Scope*).
- The prototype's route and its controls. They stay on `prototype/pill-motion`.
- A tooltip on a cut label or detail: the window takes the mouse only over buttons (#517). The buttons keep their tooltips (AC78).
- Shorter words for a text that carries a name or an error from outside Myna: the "No speech model" hint ("Download <model> in Settings › Understand"), the "Couldn’t add your words" hint, a fallback's reason, the reason of Notes failed, and the mic words. Each is cut at its slot's maximum like any detail ([Q23](questions.md)). The words of notifications and of Settings don't change.
- The pill drawn in the mockups `docs/index.html` and `docs/settings.html`: it is not redrawn as the prototype. Only their words and the Style options change (AC61).

## Risk

Tier: **high**.

- High, *Stored data*: `STYLES` changes which values of the `setting` key `pill_style` are read as they are and which are saved.
- Medium, *IPC*: `pill_look_set` refuses two values it took before, and the `glass` of `pill_frame` is always empty.
- Medium, *Shared frontend state*: `src/lib/pillState.ts` is used by the pill and the Settings routes.

No row of *Concurrency* matches: the poll, its `Mutex` and `pill_frame` are unchanged (AC74). In `src-tauri/src/meeting_session.rs` and `src-tauri/src/session.rs` the change touches only the words of string literals and the tests that name them (AC80): no lock, thread or order of steps.

Known risk, accepted ([Q25](questions.md)): A16 is unproven. The proof found the hidden status element in WebKit's accessibility tree, with its new text after each change (`proof.md`, A16). Whether VoiceOver speaks it from the pill's panel, which never takes focus, can only be heard in a build. AC50 checks it after apply. If VoiceOver says nothing there, the fix is a follow-up, and until then VoiceOver users hear no state of the pill.

## Assumptions

A1 and A5 to A8 keep their ids from the slice 1 spec; each was checked again on `main` at `26c7442f`. A4 (the springs in WebKit) is #586's. A2, A3 and A9 to A13 were slice 1a's and rely on code this job doesn't change. A16 to A18 are new, and `proof.md` has their probes.

- A1: Waveform's 44-point row, with the 24-point gap below it or the 12-point gap above it, and a 480-point pill with the 24-point gap at the right, fit inside the 720 × 100 window at each Position. settled: `src-tauri/tauri.conf.json:117` (720 × 100), `src/routes/pill/+page.svelte:312` (the gaps, lines 312 to 316: `--sp-5` is 24 and `--sp-3` is 12, `design/tokens.css:24`), `src/lib/Pill.svelte:147` (today's Waveform is already 44 points high there).
- A5: Node runs `src/lib/pillState.ts` in `pnpm test:unit` with no build step, as long as the file has only erasable types and imports no value from another file: no Svelte import, and no relative import, which Node resolves only with a `.ts` ending that `pnpm check` may refuse. So `words()` gets the spoken keys from the page ([Q14](questions.md)). settled: `tests/meetings.node-test.mjs:4` (it imports `../src/lib/meetings.ts`, which imports nothing, the same way).
- A6: Playwright runs every spec in WebKit with Reduce Motion on, which sets the slide's duration to 0, so a test of the slide must turn it off first. settled: `playwright.config.ts:15`, `design/tokens.css:404`.
- A7: Stop? keeps the recording's mic words in the detail slot, though the issue's table shows "—" there. settled: `src/routes/pill/+page.svelte:235` (today Stop? changes only the button), `src/lib/Pill.svelte:81` (the words stay).
- A8: The Transcribe now row also offers Skip when the question offers it, though the issue's table lists only Now. settled: `src/routes/pill/+page.svelte:247` (today Skip shows whenever `choice.skip` is set, with or without a saved Endpoint).
- A14: Once the pill's CSS reads neither `--frost` nor `html[data-liquid]`, and the page sends an empty `glass`, nothing else makes the pill differ with Liquid Glass on. settled: `src/lib/look.ts:19` (`applyLook` only sets the `data-liquid` attribute and the `--frost` property); `src/routes/pill/+page.svelte:305` (the four rules that read them are lines 305, 318, 322 and 324; `src/lib/Pill.svelte` reads neither); `design/tokens.css:221` (`[data-liquid]` changes only `--mat-sidebar`, `--bg-content` and `--bg-inset`, which no pill file uses); `src-tauri/src/pill.rs:157` and `src-tauri/src/look.rs:156` (an empty `glass` leaves no glass view in the pill's window).
- A15: "The fill the pill has today with Liquid Glass off" ([Q1](questions.md)) is the alpha 0.765: today's formula at the default Glass opacity, 50. Today the stored Glass opacity also sets the fill while Liquid Glass is off, and Q11 says the slider no longer touches the pill, so the fill is that one value for everyone ([Q12](questions.md), option (a)). settled: `src/routes/pill/+page.svelte:322` (`.63 + --frost × .27`), `src/lib/look.ts:10` (`frost: 50`), `src/lib/Experimental.svelte:34` (the slider is disabled while Liquid Glass is off), `tests/pill-glass-contrast.spec.ts:76` (0.765 at 50).
- A16: VoiceOver announces a change of the visually hidden `role="status"` span (`.sr-only`, `design/tokens.css:275`) in the pill's panel, which never takes focus, as it announces today's visible `.spot[role="status"]` (`src/routes/pill/+page.svelte:207`). Unproven, and accepted as a known risk ([Q25](questions.md), *Risk*): `docs/factory/581-slice-1b-the-two-styles/proof.md:7` (the span is in WebKit's accessibility tree as a status, with its new text; only VoiceOver on a build can show that it is spoken). AC50 checks it after apply. No probe is needed again.
- A17: In Capsule, the Listening row with the Shortcut `Ctrl+Alt+Shift+Space` is narrower than 480 points, so its hint shows in full (AC13; #517 Q12 says "far under" with no number). settled: `docs/factory/581-slice-1b-the-two-styles/proof.md:24` (the hold row is 367 points wide and the menu row 390; the hint itself is 218 and 241 points, so it shows in full only because it has no 200-point maximum).
- A18: At 13 px in the pill's font, each title of the table *Myna's own error and warning texts* is at most 160 points wide and each hint held to 200 points is at most 200 wide. settled: `docs/factory/581-slice-1b-the-two-styles/proof.md:37` (every title and hint of the table fits; "Talk, then stop it from the menu bar" was 215.7 points and cut, so the table has "Talk, then stop it in the menu", 174.8 points; `pill::ALLOW`, "Allow it in Settings › Voice typing", fits at 199.5 points and keeps its words).

[517Q]: ../517-rebuild-the-pill-two-styles/questions.md
