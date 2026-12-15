# Design

Port the prototype's look; don't redesign it. The source is on the branch `prototype/pill-motion`: read it with `git show origin/prototype/pill-motion:src/routes/prototype-pill/+page.svelte` and `git show origin/prototype/pill-motion:src/routes/prototype-pill/Morph.svelte`. Take the markup of the row and its CSS from there as they are, and wire them to the real events. Leave the motion out: *What waits for #586* says which parts. Words are defined in [context.md](context.md#glossary). "#517 Q<n>" is an answer in `../517-rebuild-the-pill-two-styles/questions.md`.

Where the prototype and this file disagree on a size, a corner, a type size, a colour or an icon, the prototype is right ([Q2](questions.md)), except for the points under *Where the prototype is not the source*.

The measuring and the Rust side of the click area are slice 1a's and stay as they are: `src/lib/pillFrame.ts`, `pill_frame`, the poll and `look::glass` (AC74). This job replaces the component and the page's markup, and gives `measure()` the new elements.

## Outputs

| File | What |
|---|---|
| `src/lib/pillState.ts` | New. The types `Style`, `Place`, `Look`, `Shown`; `STYLES`, `PLACES`, `WAVE`; `style()`, `shown()`, `slots()`, `words()`. Erasable types only, no Svelte import and no value imported from another file, so Node runs it (A5). |
| `src/lib/PillSlot.svelte` | New. One slot of the row: it draws its content at the content's own width, and is 0 points wide when its key is empty. #586 adds the spring and the cross-fade inside this file. |
| `src/lib/Pill.svelte` | Rewritten. The shell and the row of five slots, in both styles, with the fill. It draws only: the pill page and the Settings preview feed it. |
| `src/routes/pill/+page.svelte` | Rewritten around one pill: the events and timers of today, `shown()`, the status element, the place in the window, and `measure()` for the new row. |
| `src/lib/PillLook.svelte` | The two styles, and the preview as the same component with a still sample trace. |
| `src/routes/settings/+page.ts`, `src/routes/settings/+page.svelte` | Import the types from `pillState.ts`. |
| `src/lib/Experimental.svelte` | The Liquid Glass switch's description and its `title`: "Uses macOS’s own glass for the Settings window." ([Q11](questions.md)). |
| `src-tauri/src/pill.rs` | `STYLES` is `["capsule", "wave"]`, and the tests of `look` and `set_look`. Nothing else: `ALLOW` fits and keeps its words (A18, AC74). |
| `src-tauri/src/meeting_session.rs` | The words of the pill's two warnings (lines 154, 155 and 170), as `spec.md`'s table *Myna's own error and warning texts* has them, and the test that names the title (line 1335). The notification at line 130 keeps its words. |
| `src-tauri/src/session.rs` | The hint "Talk, then stop it from the menu bar" (line 789) becomes "Talk, then stop it in the menu", and the test that names it (line 2158) follows: the proof found today's words cut (A18). |
| Docs | The wiki pages of `context.md`; `README.md` (the pill's two styles, and that Liquid Glass is for the Settings window); `DESIGN.md`'s *HUD pill* entry and its Liquid Glass paragraph; ADR 0008's consequence on the glass list (the page sends an empty `glass` until #587); in the mockups `docs/index.html` and `docs/settings.html`, the switch's description; in `docs/settings.html` also `STYLES` with the two styles, and the `.hud.orb` and `.hud.card` rules and the `orb` and `card` bodies removed (AC61). The mockups' drawn pill is not redrawn as the prototype. |

`src/routes/prototype-pill/` is not added (AC60). `src-tauri/src/lib.rs`, `src-tauri/src/look.rs`, `src/lib/pillFrame.ts` and `tests/tauri.ts`'s default answers don't change. `active_for`'s "Download … in Settings › …" texts (`src-tauri/src/session.rs:576`) don't change either ([Q23](questions.md)).

## Order of steps

1. Rust: `STYLES` and the style tests, and the shorter warning texts. Done when: `cargo test pill::` passes AC1 to AC3 and the three poll tests of AC74, `cargo test meeting_session::` passes with the new title, and `cargo test session::` passes with the new Talk hint.
2. `pillState.ts`: the types, `style()`, `shown()`, `slots()`, `words()`. Done when: `pnpm test:unit` passes `tests/pill-state.node-test.mjs` (AC27, AC28).
3. `PillSlot.svelte` and `Pill.svelte`, ported from the prototype, drawn by the pill page for every row of the table. Done when: `tests/pill-states.spec.ts` passes AC7 to AC16, AC18, AC67 to AC69, AC78 and AC79.
4. The pill page: one pill, the status element, the place in the window, the timers, the drag. Done when: AC5, AC17, AC26, AC47 to AC49, AC54, AC55 and AC58 pass.
5. `measure()` on the new row, with an empty `glass`. Done when: AC30 to AC36, AC38, AC62, AC70, AC71 and AC77 pass.
6. The fill in the component, with no rule that reads `--frost` or `html[data-liquid]`. Done when: AC57 and AC75 pass.
7. `PillLook.svelte` and `Experimental.svelte`. Done when: AC4, AC51, AC52 and AC76 pass.
8. Remove what is left of Orb, Card, the `.ask` segment, the second spot and the page's `look` listener. Update the docs. Done when: AC6, AC29, AC59 to AC61, AC74 and AC80 hold on a reading.
9. The checks under *Checks before the builder reports*.

## `pillState.ts`

- `Style` is `"capsule" | "wave"`. `STYLES` is `[["capsule", "Capsule"], ["wave", "Waveform"]]`. `PLACES` and `WAVE` (48) move here from `Pill.svelte` unchanged.
- `style(value)` returns `"wave"` for `"wave"` and `"capsule"` for anything else. The pill page passes every look it receives through it (AC5).
- `Shown` is today's union from `Pill.svelte`, with these changes: `listening` gets `left: number | null`, the seconds left once 30 or fewer are left of a limit, else null, which the page derives as it derives `left` today (`src/routes/pill/+page.svelte:126`) and puts on the state it passes to `shown()`; a new `{ state: "ask"; rated: "up" | "down" | null }`, which also carries the fallback's reason when it follows Added without cleanup (#517 Q10); `recording` gets `muted?: boolean` and `stopAsk?: boolean`, which combine with `paused` and `mini` as today's flags do; `stt-ask` carries what the buttons need (`name`, `default`, `off`, `skip`) and `at` in place of `left`; `ending` carries `at` in place of `left`; `notes-failed` gets `pick?: boolean` for the unread pick.
- `shown(input)` takes one object: `dictation` (today's `pill` while `on`, else null), `ask`, `meeting` (`{ started, words, muted }` or null; `muted` is the `meeting` event's `mic === "muted"`), `call`, `choice`, `notes`, `showPill`, `mini`, `paused`, `stopAsk`. It returns a `Shown` or null, by the order of AC27, which is today's order in the page's `shown` and `meeting` values (`src/routes/pill/+page.svelte:42` to `52`). It reads no clock: the page turns `at` into seconds.
- `slots(state, style)` returns the key of each slot, as the prototype's `kLead`, `kLabel`, `kSub`, `kTime` and `kActs` do, with the trace mode. Copy the prototype's table `T` and its `traceMode` and `quiet` rules. `T` is flat and has no row for the states that combine: add Paused with Stop? (Paused's row with the Stop? button), a muted recording with Stop? (it keeps "Muted", the grey badge and the flat trace), and the Ask after a fallback with its two rows after a thumbs press (the Ask's buttons on the row of Added without cleanup). Paused wins over muted: a recording with both set is Paused's row (#517 Q22). The row Listening, last 30 s (the prototype's Locked) is a `listening` state whose `left` is not null: `slots()` and `words()` tell it by that, and read no clock. By the `quiet` rule, Waveform's Listening, its last 30 s, Recording and Paused have no detail; a muted recording's is "Muted" (AC8). Leave out the prototype's `lines1` to `lines3` rows (#579).
- `words(state, keys)` returns the status element's text (#517 Q9, option (c)). It takes no style, so the text is the same in both styles: the state table's label and detail joined by one space, also where Waveform draws neither, without "Adding in" and "Stopping in"; "Recording" or "Recording paused" for the hidden pill; the Shortcut by `keys`, its spoken form, which the page gets from `spoken()` in `src/lib/shortcut.ts` and passes in: `pillState.ts` itself imports no value from another file (A5, [Q14](questions.md)). For Listening, last 30 s it returns "Listening". Empty for null.

## `PillSlot.svelte` and `Pill.svelte`

- `PillSlot.svelte` takes `k` (the slot's key), `pad`, `end` and a `children` snippet, as `Morph.svelte` does, and has the `data-slot` attribute. It renders the content for the current `k` and nothing for an empty `k`, with `padding-left: pad` only when `k` is not empty. Its width is its content's width. It has no `Spring`, no list of outgoing items and no fade: `Pill.svelte` is then written once, and #586 changes only this file.
- `Pill.svelte` takes: `style`, `state` (a `Shown`), `levels` (the last mic levels, oldest first), `secs`, `now`, `still` (the preview: no moving trace), and `onact(name)` for a button press. It renders the buttons itself, so the preview and the pill are the same markup. The page's `actions` snippet goes.
- Copy from the prototype: the shell, the row and its padding (`0 6px 0 12px`, Waveform `0 7px 0 14px`), the five slots with their pads (8, 6, 8, 10), the flexible space with the trace, the end slot (6 points, Waveform 7), the indicator box, the badge and its marks, the icons, the buttons, the chip, the progress bar, and every CSS rule of those. Leave out the card (`.card`, `.lines`, `lh`, `lw`), the drag (`pos`, `dock`, `lift`, `physics`), the controls panel and the sample data.
- One addition the prototype doesn't have: the shell is at most 480 points wide, and the detail is the only slot that shrinks when the row would pass it (#517 Q11, AC67). Capsule's Listening detail has no 200-point maximum (#517 Q12), and gives way at 480 points like any detail, so the longest Shortcut is cut there (AC11, AC12).
- The row is 40 points high in Capsule with a 20-point corner, and 44 in Waveform with a 14-point corner, set in CSS by the style's class.
- The trace keeps its element across the voice states (AC10): render it once, outside any `{#if}` or `{#key}` on the state.
- The shortcut in the Listening detail is `<Keys accel={key} named={false} />`, styled as the prototype's `kbd` (AC58). The keys' letters are `--hud-fg` in every case (AC75).
- The fill is in the component: `background: rgba(28, 28, 30, 0.765)`, no `backdrop-filter`, no outer shadow, and the prototype's inner hairline. No rule of `Pill.svelte`, `PillSlot.svelte` or the pill page reads `--frost`, `html[data-liquid]`, `--mat-sidebar`, `--bg-content` or `--bg-inset` (A14, [Q12](questions.md)).
- The shell has no `role` and no `aria-live`. Each button keeps today's accessible name (AC49). On the Transcribe question, the default Local or provider button gets its ", default" from visually hidden text inside the button, right after its words and before the chip, not from an `aria-label` on it, so the chip's name inside the provider's button is still heard. Now has no chip and keeps `aria-label="Transcribe now, default"` (#517 Q24). A pressed thumbs button is `disabled`, as today (AC68). Each button that has a `title` today keeps it, and the provider's button keeps the provider's full name as its `title` (AC78). On the Transcribe question the default's button is drawn first and is the primary one (#517 Q14). The Off Mac chip has `role="img"` and `aria-label="Sends audio off this Mac"` (#517 Q8, option (a)).

## The pill page

- One positioned element holds one `Pill`. Today's second spot for the meeting pill and the `.ask` segment go: `shown()` picks what to draw (AC29).
- The page keeps the last state `shown()` returned and draws that one while the pill goes, as today's page keeps `pill` for the fade, but with an empty buttons slot: today the thumbs buttons and a meeting pill's buttons are removed at once (`src/routes/pill/+page.svelte:210`, `:227`), and a going pill has no click rect, so a button there would take no click (AC77, [Q13](questions.md)). The positioned element has the class `on` only while `shown()` returns a state. Beyond AC77, no criterion of this job checks the pill while it goes: #586's AC66 does.
- Events, timers and button handlers stay as today (AC18, AC26, AC69): the `dictation`, `meeting`, `meeting-stt-ask`, `meeting-notes`, `call`, `dictation-ask`, `pill-hover`, `dictation-level`, `meeting-level`, `pill-look` and `meeting-show` listeners. The `look` listener and `appearance` go: the page reads nothing of the app's look. That leaves 12 listeners with the layout's. `dictation-lines` gets no listener (#579).
- The recording's trace in Waveform needs a history: keep the last `WAVE` values of `meeting-level`, as the page does for `dictation-level`.
- The place in the window is today's: 24 points from the bottom at the bottom Positions, 12 from the top at the top ones, 24 from the right at the right ones, centred at the others (AC54). At the right Positions the pill grows to the left.
- The show and the hide are today's CSS on the positioned element: the fade and the 8-point `translate`, with their durations (`src/routes/pill/+page.svelte:308` to `316`). The rule `html[data-liquid] .spot { translate: none }` goes, so the pill slides the same with Liquid Glass on (AC75).
- The status element is `<span class="sr-only" role="status">{words(...)}</span>`, a sibling of the pill, with nothing else in it. It gets the state `shown()` returns now, not the kept one, so it is empty once the pill starts to go (AC47).
- The drag is today's code: `down`, `drag`, `up` and `getCurrentWindow().startDragging()`, live while a meeting row shows (AC55). A click with no drag on the hidden pill clears `mini` (AC17).

### `measure()`

`pillFrame.ts` and its `reporter` are used as they are. `measure()` returns `{ hits, glass: [] }`:

- `hits`: for a meeting row, the two Hidden rows included, one rect: `rect()` of the shell. For the Ask rows, one rect: `rect()` of the buttons slot. For every other state, and when `shown()` returns nothing, an empty list.
- `glass`: always an empty list (AC36). The page calls neither `glassRect()` nor `glassOn()`.

What asks for a send:

- One `ResizeObserver` on the shell and on the buttons slot. Both elements stay in the DOM in every state, so the observer is set once.
- An effect that reads what moves or shows the pill without resizing it: the state `shown()` returns, `ask.rated`, `look.place` and `look.style` (AC62, AC71).
- One request when the page mounts, so Rust has the first frame.

The page calls neither `pill_hit` nor `glass_set` (AC38).

## Rust

- `STYLES` is `["capsule", "wave"]`. `storage::read_choice` then reads a stored `orb`, `card` or unknown value as the first choice, `capsule` (AC1), and `set_look` refuses `orb` and `card` with its existing check (AC2). No migration, and no write on read: a stored `orb` stays until the user saves a choice (AC3, AC59).
- The test `look_defaults_to_capsule_at_the_bottom_and_saves_only_listed_choices` saves `card`; it saves `wave` instead.
- With an empty `glass`, `pill_frame` calls `look::glass` with no rects, which leaves no glass view in the pill's window (A14). No Rust changes for that.
- The Error row's texts ([Q21](questions.md), [Q22](questions.md)): change only the string literals that `spec.md`'s table *Myna's own error and warning texts* gives new words, in `MeetingSession::start_from` and `clock` (`src-tauri/src/meeting_session.rs:154`, `:155`, `:170`), and the Talk hint (`src-tauri/src/session.rs:789`), which the proof found cut (`proof.md`, A18). `ALLOW` fits and keeps its words, so the "Needs the Microphone" notification that uses it (`src-tauri/src/meeting_session.rs:118`) doesn't change. No other code changes for the texts: the pill cuts nothing that fits.

## What waits for #586

Build none of these. A state change takes its new content and size in one step.

- `Spring` and `Tween` from `svelte/motion`: the slots' widths, the prototype's `h`, `r` and `show` springs (AC60).
- The cross-fade of `Morph.svelte` (opacity, blur, scale) and the badge marks' `markIn`.
- The CSS transition on the trace's space (`min-width` and opacity).
- Code that reads `prefers-reduced-motion`. `design/tokens.css:403` to `406` already sets the durations to 0 and stops every CSS animation under Reduce Motion, so the pulses and the spinner stop there today. The Writing wave, which script drives, moves until #586.

Keep the CSS keyframe animations (the pulse, the ring, the spinner, the dots) and the transitions inside one state (a button's hover, the level bars, the progress bar's fill).

## Where the prototype and the issue differ

The prototype wins on each ([Q2](questions.md)).

| Point | The issue | The prototype, which is built |
|---|---|---|
| The buttons slot | A maximum of 200 points | No maximum. Transcribe with the provider first is about 310 points of buttons. The 110-point provider name keeps the pill under 480 (AC12). |
| The time slot | A maximum of 64 points | No maximum. Writing up notes has a 64-point bar, a gap and "100%". |
| Text that ends the row | "A small end space" | An end slot of 6 points (Waveform 7) plus the row's padding: 12 points to the edge (Waveform 14). |
| The primary button | Not said | Blue (`#0A84FF`) with light words, in place of today's white button. |
| The mic words in Waveform | "Muted" for a muted recording | The same, and no detail for a recording that is not muted. Capsule shows the mic words as they come. |
| Waveform's Listening and its last 30 s | The hint, and "Adding in" before the seconds | No detail: Listening shows no hint, and its last 30 s show only "n s". Capsule shows both details. |

## Where the prototype is not the source

- **The fill.** `rgba(28, 28, 30, 0.765)`, today's fill at the default Glass opacity ([Q12](questions.md)). The prototype's `.76` is the same value rounded.
- **Colours that fail #506's contrast floors** (#517 Q7, option (a)): use `--hud-2` for the detail and the time, and for the check and the chip's words the nearest colour that passes `tests/pill-glass-contrast.spec.ts`. The chip's words keep 4.5:1, on the grey button and on the blue primary one, where the prototype's chip is about 2.5:1 (AC57, [Q16](questions.md)). Record each changed value in `build.md`.
- **The shortcut's keys** are the real ones, through `Keys.svelte`.
- **The Off Mac chip** shows whenever the Endpoint is off-device (#517 Q8, option (a)).
- **The sample data** (the simulated level, the clock offset, the scenarios) is not built. The Settings preview uses `PillLook.svelte`'s still `wave` sample (#517 Q5).
- **Stop?** keeps the recording's mic words, and Transcribe now offers Skip when the question does (A7, A8).
- **The motion.** See *What waits for #586*.

## Selectors the tests use

- The one positioned element has the class `spot`, the Position as a class, and `on` while the pill shows.
- The shell has the class `hud`, with the style as a second class (`capsule`, `wave`).
- Each slot has `data-slot`: `indicator`, `label`, `detail`, `time`, `buttons`. The indicator's content has `data-kind`: `bars`, `spin`, `check`, `warn`, `rec`, `still`, `live`, `glyph`, `glyph-still` or `trace`. The time's content has `data-kind`: `clock`, `left` or `pct`.
- The trace's bars are in an element with the class `trace`; the badge has the class `badge`.
- The status element is the page's only `[role="status"]`.

## Draft tests to reuse

Failing tests for all of slice 1, not frozen, are on the branch `factory/517-tests-wip` (commit `153523ef`), with the draft table `docs/factory/517-rebuild-the-pill-two-styles/tests-draft-rows.md` there. Read a file with `git show 153523ef:<path>`. The test writer starts from them ([Q6](questions.md)); this file writes no test.

- **Take as they are, then fit to this spec:** `tests/pill-fixture.ts` (the fixture and the worst-case fixture as rows, `openPill`, `settle`, `readSlot`, `buttonNames`), `tests/pill-states.spec.ts`, `tests/pill-state.node-test.mjs`, and the stub `src/lib/pillState.ts`.
- **Port row by row onto `main`'s file:** `tests/pill.spec.ts`, `tests/meeting.spec.ts`, `tests/calls.spec.ts`, `tests/pill-settings.spec.ts`, `tests/pill-glass-contrast.spec.ts`, `tests/select-menu.spec.ts`, `tests/onboarding.spec.ts` and the tests in `src-tauri/src/pill.rs`. Slice 1a changed these files after the draft was cut, so start from `main` and bring over the draft's test for each criterion of this spec.
- **Don't bring over:** the draft's tests of AC21 to AC25, AC65 and AC66 (#586); of AC37, AC63 and AC64 (the glass); its AC35, which tests a width spring (`main`'s test of AC35 is the one to keep); its stubs of `over`, `hover`, `set` and `pass` in `pill.rs` and its change to `src-tauri/src/lib.rs` and `tests/tauri.ts`, which slice 1a built.
- **Fit to this spec:** the draft's `load()` waits for 13 listeners and now waits for 12. Its `glass` option of `openPill` stays, for AC34, AC36, AC57 and AC75. A draft test that expected a glass rect expects an empty `glass`. `tests/pill-frame.ts` on `main` keeps `frames`, `lastFrame`, `box`, `rectIs` and `rectHolds`; its `dictationPill`, `thumbs` and `meetingPill` locators become one locator for the pill, and `glassIs` goes when nothing uses it.

## Existing tests that change

The test writer changes these expectations with the new tests. Each follows from a criterion.

- `tests/pill.spec.ts`: "Added where you were typing" becomes "Added"; the loops over four styles become two; `.hud.card` and `.ask` go; a locator that used `getByRole("status")` for the pill uses `.hud` or `.spot`, and one that read its text reads the status element.
- `tests/pill.spec.ts:329`, which expects the pill's `x` and width not to change after thumbs up: the row loses a button, so the pill gets narrower. The test expects the pill's centre not to move, within 1 point, at the Position `bottom`.
- `tests/pill.spec.ts`, the three Liquid Glass tests of slice 1a ("the glass rects are the pill, the thumbs segment and the meeting pill", "the pill's glass rect stays when the thumbs buttons appear", "a new tint re-dresses the glass, and turning it off takes the glass away"): removed. AC36's test takes their place.
- `tests/meeting.spec.ts`, "Liquid Glass: the glass takes a wider and a narrower pill at once": removed. "a meeting pill's click rect is the pill": removed there; AC31's test in `tests/pill-states.spec.ts` plays every meeting row of the fixture.
- `tests/meeting.spec.ts`, `tests/calls.spec.ts`: "Writing up your notes…" becomes "Writing up notes", "Couldn’t write up your notes" becomes "Couldn’t write up notes", "Transcribe:" becomes "Transcribe"; the hidden pill is row-height; the "Stays on this Mac" badge on the pill goes and the off-device badge is the chip (#517 Q8).
- `tests/calls.spec.ts`: the names "Local, default", "<provider>, default" and "Transcribe now, default" stay (AC49). Its fixture's provider is off-device, so a locator with the exact name "Whisper" uses the name with the chip, "Whisper Sends audio off this Mac". A test that relied on Local always coming first follows the new order (#517 Q14). The provider's `title` at line 158 stays (AC78). The test at lines 196 to 221 (job 478) keeps its 4.5:1 floor over a white and a black desktop and reads the chip's words; its check that the badge is level with the buttons becomes a check that the chip is inside the provider's button.
- `tests/pill-glass-contrast.spec.ts`: the `.ask` selector goes, both styles run, the fill is 0.765 at every setting, and the keys' letters are light with Liquid Glass on or off.
- `tests/pill-settings.spec.ts`: the Style options. Its fixtures that answer `pill_look_get` with `orb` and save `card` change to `capsule` and `wave`, with "Preview: Capsule pill" and "Preview: Waveform pill": Rust can't answer `orb` after AC1.
- `tests/select-menu.spec.ts`: the same change. It fakes `pill_look_get` as `orb`, expects the ticked option "Orb" and picks "Card"; it uses `capsule` and "Waveform" in their place.
- `tests/look.spec.ts`: the switch's description (AC76).
- `src-tauri/src/meeting_session.rs:1335` expects the warning "Couldn’t start meeting notes"; it expects "Couldn’t start notes". `src-tauri/src/session.rs:2158` expects the new Talk hint, "Talk, then stop it in the menu". The tests that name `ALLOW` or write its words out (`src-tauri/src/session.rs:2669`) don't change. The Playwright tests that fake an error with today's words (`tests/pill.spec.ts:59`, `:73`, `:124`) send their own payload and may keep it.
- The polls that wait for 13 listeners on the pill page (`tests/calls.spec.ts:9`, `tests/meeting.spec.ts`) wait for 12.
- A test of the slide calls `emulateMedia({ reducedMotion: "no-preference" })` first (A6).

## Checks before the builder reports

- Rust tests with a time limit, `pnpm check`, clippy with no new warning, `pnpm test:unit`, and the Playwright specs named in `spec.md` with the rest of `tests/pill.spec.ts`, `tests/meeting.spec.ts`, `tests/calls.spec.ts` and `tests/select-menu.spec.ts`.
- By eye in `pnpm tauri dev`, in each style: a dictation from Listening to the Ask, and a recording with Stop?, hide and pause, beside the prototype's same states, which run at `/prototype-pill` on a checkout of `origin/prototype/pill-motion` (AC19, AC20). Then the same with Liquid Glass on: the pill looks the same and no glass shows behind it. When something differs from the prototype outside *Where the prototype is not the source*, report it in `build.md`; don't pick a new look.
- The screenshots of AC19, AC20 and AC53 go in `exhibits/`.
