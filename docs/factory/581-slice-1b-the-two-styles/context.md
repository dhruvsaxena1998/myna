# Context

## Decisions and ADRs

- [Q1](questions.md): the goal the owner confirmed for slice 1b, and what the later slices own.
- [Q9](questions.md): this job is the new pill with instant state changes; the motion is #586.
- [Q10](questions.md): the pill drops Liquid Glass until #587. The page sends an empty `glass`, and Settings keeps its own glass.
- [Q11](questions.md): the Liquid Glass switch's description names only the Settings window, and Glass opacity changes only Settings.
- [Q12](questions.md): the pill's one fill is `rgba(28, 28, 30, 0.765)` for everyone.
- [Q13](questions.md) to [Q20](questions.md): the fixes of spec review cycle 1: a going pill shows no button, `pillState.ts` imports nothing, the tooltips stay, the contrast rows and the chip's floor, the names of the Listening rows, the longest Shortcut, the mockups.
- [Q21](questions.md): Myna's own error and warning texts show in full in both styles; the meeting warning becomes "Can’t hear the call" and "Allow System Audio in Settings".
- [Q22](questions.md): the other texts of Myna's own that are cut today, and their new words. [Q23](questions.md): a hint that carries a model's name or an error from outside is cut like any detail.
- [Q25](questions.md) and [proof.md](proof.md): A17 and A18 hold. The Talk hint was cut and takes Q22's shorter words; `pill::ALLOW` fits and keeps its words. A16 (VoiceOver speaks the hidden status element) is unproven and accepted as a known risk, which AC50 checks after apply.
- [Q2](questions.md), [Q3](questions.md), [Q5](questions.md): from #576's shared decisions: build the prototype, line icons and no emoji, and no database change.
- [Q6](questions.md): the answers Q3 to Q25 of #517 hold, and the slice 1 spec at commit `e9785105` is the starting point.
- [#517's questions](../517-rebuild-the-pill-two-styles/questions.md), the answers this job builds on: Q5 (a still sample trace in the preview), Q6 (no new failure state; a stored `orb` or `card` reads as `capsule`), Q7 (#506's contrast floors stay), Q8 (the Off Mac chip), Q9 (what the status element says), Q10 and Q23 (the Ask after a fallback), Q11 (the detail gives way at 480 points), Q12 (Capsule's Listening hint has no maximum), Q14 (the default's button comes first), Q15 and Q22 (the recording's states that combine), Q16 and Q24 (the names of the Transcribe buttons), Q17 (Waveform's rows about the voice), Q29 (the thumbs buttons beside a very wide pill, fixed here).
- [#517's Q13 and Q35](../517-rebuild-the-pill-two-styles/questions.md), on the glass rects: they don't apply while the page sends no glass. They are #587's.
- [Slice 1a's spec](../517-rebuild-the-pill-two-styles/spec.md) and [design](../517-rebuild-the-pill-two-styles/design.md): `pill_frame`, the click rects, the reporter and the poll, which this job reuses unchanged.
- [Slice 1a's proof](../517-rebuild-the-pill-two-styles/proof.md): `requestAnimationFrame` runs in the pill's panel (A9), and a sync `pill_frame` reaches Rust in order (A10). Both hold for code this job doesn't change.
- [ADR 0008](../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md): the page reports its rects in one message per frame. This job keeps it, and its consequence on the three glass rects no longer holds: the builder updates that line.
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576): the slices and the shared decisions. [#586](https://github.com/dhruvsaxena1998/myna/issues/586) is the motion, blocked by this job. [#587](https://github.com/dhruvsaxena1998/myna/issues/587) brings Liquid Glass back.
- The prototype: `origin/prototype/pill-motion`, `src/routes/prototype-pill/+page.svelte` and `Morph.svelte`. The source of the look.
- The draft tests: branch `factory/517-tests-wip`, commit `153523ef`, with `tests-draft-rows.md`. `design.md`, *Draft tests to reuse*, says which to take.
- [Job 506](../506-liquid-glass-pill-unreadable-over/spec.md): the pill's flat tint and the contrast floors over a white desktop that `tests/pill-glass-contrast.spec.ts` holds. The floors stay; the tint no longer follows Glass opacity.
- [Job 478](../478-pick-local-or-cloud-transcription/spec.md): the Transcribe question, its default, Skip and the off-device badge.
- [Job 505](../505-modifier-only-shortcuts-for-voice/spec.md): a sided modifier shows its L or R on the pill's keycaps, through `Keys.svelte`.
- [Job 518](../518-transcribe-while-you-talk-cut/spec.md): the `dictation-lines` event. This job still doesn't draw it.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys keep their names and meanings, and an older build must keep working on data this build wrote. This build writes only `capsule` and `wave`, which every build knows.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *Decisions*: the pill has no Done button and never takes focus. This job keeps the window's setup as it is.
- [`01-app-shell.md`](../../wiki/product/stories/01-app-shell.md), *Decisions*: Liquid Glass behind the pill, and the dark tint at the clear end of Glass opacity. This job changes both lines.

## GLOSSARY.md terms

- [Endpoint](../../../GLOSSARY.md#ai): the provider on the Transcribe question's second button.
- [Off-device](../../../GLOSSARY.md#ai): when the provider's button carries the Off Mac chip.
- [Dictation session](../../../GLOSSARY.md#ai) and [Meeting session](../../../GLOSSARY.md#ai): they send the events the pill draws. This job doesn't change them.
- [Shortcut](../../../GLOSSARY.md#shortcuts): its keys show in the Listening detail.

## Code

- `src/routes/pill/+page.svelte`: the pill window's page. Its `shown` and `meeting` values (lines 42 to 52) become `shown()`; the two spots (lines 207 and 226), the `.ask` segment (line 212) and the `actions` snippet (line 229) become one pill; `measure()` (line 186) gets the new elements and an empty `glass`; the rules that read `--frost` and `html[data-liquid]` (lines 305, 318, 322, 324) go.
- `src/lib/Pill.svelte`: the component with four styles, and the home of `Style`, `Shown`, `STYLES`, `PLACES` and `WAVE` today.
- `src/lib/pillFrame.ts`: `rect()` and `reporter()`, used as they are. `glassRect()` stays for #587.
- `src/lib/PillLook.svelte`: Settings › Voice typing › Pill, with the preview and its still `wave` sample (line 10).
- `src/lib/Experimental.svelte` (line 26): the Liquid Glass switch's description. Line 34: the Glass opacity slider, disabled while Liquid Glass is off.
- `src/lib/look.ts`: `applyLook` (line 16) sets `data-liquid` and `--frost` on every page, the pill's too; `glassOn` and `syncGlass` are Settings' and stay.
- `src/routes/+layout.ts` (line 14) and `src/routes/+layout.svelte` (line 11): they call `applyLook` for the pill window, on load and on each `look` event. They stay; the pill's CSS stops reading what they set.
- `design/tokens.css`: `[data-liquid]` (lines 221 to 223) changes only `--mat-sidebar`, `--bg-content` and `--bg-inset`; Reduce Motion (lines 403 to 406) sets the durations to 0 and stops CSS animations; `.sr-only` (line 275).
- `src/lib/Keys.svelte` and `src/lib/shortcut.ts`: the keycaps and `spoken()`, the keys' names for the status element.
- `src/lib/HostPill.svelte`: today's off-device icon on the Transcribe question, which the chip replaces on the pill. Settings still uses it.
- `src/lib/meetings.ts`: `SttAsk`, the Transcribe question's payload, and `left`, the seconds to a time.
- `src-tauri/src/pill.rs`: `STYLES` (line 15), `look` and `set_look` (lines 26 to 39), `pill_frame` (line 151) and the poll, unchanged, and the look tests at the end (line 303).
- `src-tauri/src/storage.rs`, `read_choice` (line 141): a stored value that is not a listed choice reads as the default. This is why `orb` and `card` read as `capsule` once they leave `STYLES`.
- `src-tauri/src/look.rs`, `glass` (line 145): with no rects it removes every glass view (line 156). Unchanged.
- `src-tauri/src/meeting_session.rs`, `start_from` (lines 154 and 155) and `clock` (line 170): the pill's two meeting warnings, sent with `pill_warning`, which calls `pill::error` (line 638). Their words change (AC80).
- `src-tauri/src/session.rs`: the dictation's errors for the pill (lines 487, 489, 639 to 645, 789, 869, 870), with `HOLD` (line 19) and `pill::ALLOW` (`src-tauri/src/pill.rs:18`). `active_for` (line 569) writes the "No speech model" hint with the model's name.
- `src-tauri/src/meeting_session.rs`, `mic_word` (line 451): the `meeting` event's `mic` is `paused` while the recording is paused, else `live` or `muted`, else null.
- `src-tauri/src/lib.rs`: `pill_look_get` and `pill_look_set` (lines 517 to 526), which call `pill::look` and `pill::set_look`. Unchanged.
- `src-tauri/tauri.conf.json` (line 114): the pill window, 720 × 100. Unchanged.
- `src/routes/onboarding/+page.svelte` (line 47): the key test listens for `dictation` with `state: "listening"`.
- `tests/tauri.ts`: the faked backend, its `__emit` and `__calls`, and its default answers by command name.
- `tests/pill-frame.ts`: slice 1a's helpers for the frames and the rects.
- `tests/pill.spec.ts`, `tests/pill-settings.spec.ts`, `tests/pill-glass-contrast.spec.ts`, `tests/meeting.spec.ts`, `tests/calls.spec.ts`, `tests/select-menu.spec.ts`, `tests/look.spec.ts`: today's tests of the pill, its settings and the switch.
- `tests/meetings.node-test.mjs`: how a Node test imports a `.ts` file from `src/lib/`.
- `playwright.config.ts` (line 15): WebKit, with Reduce Motion on by default.

## New ADR

None.

The two styles and the prototype's look are cheap to change. Dropping Liquid Glass from the pill is not hard to reverse: the Rust that draws it stays, and #587 brings it back. ADR 0008 is updated, not replaced.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: the **Code:** line gets `src/lib/pillState.ts`, `src/lib/PillSlot.svelte`, `tests/pill-states.spec.ts` and `tests/pill-state.node-test.mjs`; *How it works today* says two styles, the row of slots, text that ends in "…", the 480-point limit, the thumbs buttons in the row as icons and the status element, in place of "one of four styles" and "👍 and 👎"; *Decisions* gets "two styles, built from one row of slots", and the `pill_frame` line says the page sends no glass rects until #587.
- `docs/wiki/product/stories/05-meeting-capture.md`: the pill's wording for the Transcribe question and the notes states, the Off Mac chip in place of the cloud icon, the row-height hidden pill, and that both styles draw every meeting state.
- `docs/wiki/product/stories/01-app-shell.md`: Liquid Glass is behind the Settings window only; the pill has one flat fill that Glass opacity doesn't change; the lines on the glass behind the pill and on its tint at the clear end say they don't apply until #587.

## Glossary

| Word | Meaning |
|---|---|
| Pill | The small floating panel that shows what Myna does during a dictation or a meeting. It lives in its own window, which never takes focus and lets clicks through outside its buttons. |
| Style | Here, the pill's look: Capsule or Waveform, stored under `pill_style` as `capsule` or `wave`. Not `GLOSSARY.md`'s Style, which is a dictation cleanup prompt. |
| Capsule | The style with fully round ends, 40 points high. |
| Waveform | The style with 14-point corners, 44 points high, whose indicator in the states about the voice is a badge and a trace. |
| Position | Where the pill sits on the screen: `bottom`, `top`, `bottom-right` or `top-right`, stored under `pill_place`. |
| Row | The one line every state is drawn on. |
| Slot | One of the row's five places, in this order: indicator, label, detail, time, buttons. |
| Indicator | The first slot: level bars, a spinner, a check, a warning, a dot or the glyph; in Waveform's states about the voice, the badge. |
| Badge | Waveform's round 24-point mark: red with a mic while dictating, red with a dot while recording, grey when paused, muted or writing. |
| Trace | Here, Waveform's bars of the last mic levels, newest on the right, between the detail and the time. Not `GLOSSARY.md`'s Trace, the record of one dictation, which `feedback_set` and the Ask's `trace` id name. |
| Last 30 s | The row "Listening, last 30 s": a dictation started from the menu bar's Start dictation, in the last 30 seconds of its time limit, with the countdown. Before that it is the row "Listening, menu". The prototype calls this state Locked. It is not `04-dictation.md`'s locked dictation, a double tap that keeps the row "Listening, hold" and has no time limit. |
| Dictation row, meeting row | A row of the state table. The dictation rows run from Listening to After thumbs down, after Added without cleanup; the meeting rows from Call detected to the end. |
| Meeting pill | The pill while it draws a meeting row. Its whole shell takes clicks, and a drag moves the window. |
| Hidden | The recording pill after its hide button: the rows Hidden and Hidden, paused, drawn as the glyph. It still shows and takes clicks. |
| Gone | No pill shows: `shown()` returns nothing. The opposite of Hidden for the click rects: a pill that has gone has none. |
| Glyph | The Myna mark, the only content of the two Hidden rows. |
| Off Mac chip | The text chip "Off Mac" inside the provider's button on the Transcribe question, named "Sends audio off this Mac" for screen readers. |
| Shell | The pill's outer element: its fill, corners and size. |
| Prototype | The approved design on the branch `prototype/pill-motion`, route `/prototype-pill`. |
| `shown()` | The pure function in `src/lib/pillState.ts` that picks which state the pill draws. |
| `pill_frame` | The message from the pill page to Rust with `hits`, the rects that take clicks, and `glass`, which this job always sends empty. |
| Click rect | A rect of `hits`, as `[x, y, w, h]` in whole points: the window takes the mouse only while the pointer is over one. |
| Poll | The Rust thread that checks every 40 ms whether the pointer is over a click rect, and tells the page with `pill-hover` when that changes. |
| Layout coordinates | An element's place in the window in CSS pixels, as it is with no slide running. A click rect takes it from the element's offsets summed up to the window. |
| Status element | The visually hidden `role="status"` element that holds the shown state's words for VoiceOver. |
| Liquid Glass | macOS 26's native glass, an Experimental switch. After this job it is behind the Settings window only. |
| Glass opacity | The slider under the Liquid Glass switch. After this job it changes only Settings' frosted fills. |
| Look | Two things in the code. The pill's look is its style and Position (`pill::Look`, the `pill-look` event). The app's look is the theme, the highlight colour and Liquid Glass (`look::Look`, the `look` event), which the pill page no longer reads. |
| Ask | The state after a dictation with Rating prompt on: Added, or Added without cleanup with its reason, with the thumbs up and thumbs down buttons. |
| Mic words | How a meeting's mic is, in words from the backend, such as "Mic live" or "Muted · mirrored from Google Meet". |
| Fixture | The state table of `spec.md`, each row in each style, as the Playwright specs play it. |
| Worst-case fixture | The fixture's rows with the longest payloads: mic words of 60 characters, a provider name of 40 characters with Skip and the Off Mac chip, a clock past 60:00, a title, hint and reason of 80 characters each, and the longest Shortcut the recorder saves: four modifiers and a key drawn by its raw code, `Ctrl+Alt+Shift+Super+NumpadSubtract` in its stored form (`src/lib/shortcut.ts:6` to `42`). |
