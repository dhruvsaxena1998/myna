---
frozen: 79d2bc36329eb846a9e139b04e869dfd50f56d77
signed: owner
---

# Tests

49 `[test]` criteria: 35 tests are red, 14 are `already true`, none needs the owner. The 7 `[reading]`, 3 `[screenshot]` and 3 `[after apply]` criteria have no test.

The tests start from the draft of slice 1 (`factory/517-tests-wip`, commit `153523ef`), fitted to this spec. The draft's tests of the motion (AC21 to AC25, AC65, AC66) and of the glass (AC37, AC63, AC64) are not here. `AC27` and `AC28` are red on the stub of `shown()`; every other Playwright test is red on a missing element, a wrong value or the old look.

Two Rust tests outside the table follow the shorter texts of AC80 (a `[reading]` criterion): `meeting_session::tests::a_detected_call_that_cant_start_says_why_on_the_pill` expects "Couldn’t start notes", and `session::tests::no_words_heard_says_so_with_a_hint_for_the_shortcut_or_the_menu` expects "Talk, then stop it in the menu". Both are red today.

The helper `tests/pill-fixture.ts` holds the fixture and the worst-case fixture as rows; `tests/pill-frame.ts` lost its glass helpers.

## Changed after the build (Q27)

The owner ruled three frozen tests wrong; they are fixed and pass on the build:

- AC57 and AC8/AC75 (`tests/pill-glass-contrast.spec.ts`): the Listening keycap colour line runs for Capsule only, as Waveform has no keycaps.
- AC49 (`tests/calls.spec.ts`, the Endpoint default test): the second question is sent with `{ default: "endpoint", off: false }`, so "Whisper, default" is right.
- AC26 (`tests/pill.spec.ts`, the fallback stays up): `runFor(2300)` after `settle()` (about 212 ms), so the pill is still up at 2.5 s and gone past 2.6 s.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `src-tauri/src/pill.rs`, `a_stored_orb_or_card_reads_as_capsule` | `STYLES` still holds orb and card, so `look` returns the stored `orb` |
| AC2 | [test] | `src-tauri/src/pill.rs`, `set_look_refuses_orb_and_card` | `set_look` accepts `orb` |
| AC3 | [test] | `src-tauri/src/pill.rs`, `a_new_position_after_orb_stores_capsule` | `look` returns `orb`, and saving it back stores `orb` |
| AC4 | [test] | `tests/pill-settings.spec.ts`, `the Style menu offers Capsule and Waveform` | the menu has four options |
| AC5 | [test] | `tests/pill.spec.ts`, `a look of orb or card draws as Capsule` | the page draws `.hud.orb`, not `.hud.capsule` |
| AC6 | [reading] | – | – |
| AC7 | [test] | `tests/pill-states.spec.ts`, `capsule: each state shows the table's slots` | the page has no `data-slot` or `data-kind` |
| AC8 | [test] | `tests/pill-states.spec.ts`, `wave: the voice states show the badge and the trace` | no `.badge` and no `.trace` in a row of five slots |
| AC9 | [test] | `tests/pill-states.spec.ts`, `wave: the other states show the table's slots` | the page has no `data-slot` or `data-kind` |
| AC10 | [test] | `tests/pill-states.spec.ts`, `wave: the trace stays in place from Listening to Writing` | there is no `.trace` element, only the bars of today's wave |
| AC11 | [test] | `tests/pill-states.spec.ts`, `the longest payloads stay inside the pill` | the long Error row runs past the pill's edge |
| AC12 | [test] | `tests/pill-states.spec.ts`, `no state is wider than 480 points` | Added without cleanup with the long reason is wider than 480 points |
| AC13 | [test] | `tests/pill-states.spec.ts`, `long text ends in an ellipsis` | no `[data-slot]` to find the cut text in |
| AC14 | [test] | `tests/pill-states.spec.ts`, `one row height per style` | the Hidden row is an upright bubble, not 40 points high |
| AC15 | [test] | `tests/pill-states.spec.ts`, `a trailing button sits at the style's inset` | the thumbs buttons are outside the pill: no buttons slot |
| AC16 | [test] | `tests/pill-states.spec.ts`, `icons, never emoji` | the status marks have no `data-kind` and no `svg` |
| AC17 | [test] | `tests/meeting.spec.ts`, `the hidden pill is a row-height pill with the glyph, and a click opens it` | no glyph slot: the hidden pill is an upright bubble |
| AC18 | [test] | `tests/pill-states.spec.ts`, `each button calls today's command` | the provider's button has no Off Mac chip in its name |
| AC19 | [screenshot] | – | – |
| AC20 | [screenshot] | – | – |
| AC26 | [test] | `tests/pill.spec.ts`, `the pill hides after the same times as today` | already true |
| AC27 | [test] | `tests/pill-state.node-test.mjs`, `each pair of a dictation state and a meeting state` | `shown` is a stub (`throw new Error("not built")`) |
| AC28 | [test] | `tests/pill-state.node-test.mjs`, `showPill off hides the recording and keeps the call ending and the question` | `shown` is a stub |
| AC29 | [reading] | – | – |
| AC30 | [test] | `tests/pill.spec.ts`, `the thumbs buttons are inside the click rects` | after a fallback with the long reason the thumbs buttons sit outside the window |
| AC31 | [test] | `tests/pill-states.spec.ts`, `a meeting pill's click rect is the pill` | already true |
| AC32 | [test] | `tests/meeting.spec.ts`, `the click rect follows the clock from 9:59 to 10:00` | no `data-kind=clock` |
| AC33 | [test] | `tests/pill.spec.ts`, `no click rect when the pill has no buttons or has gone` | already true |
| AC34 | [test] | `tests/meeting.spec.ts`, `the rects are layout coordinates, not moved by the slide, Liquid Glass off` and `…, Liquid Glass on` | already true |
| AC35 | [test] | `tests/meeting.spec.ts`, `one pill_frame per animation frame at most` | already true |
| AC36 | [test] | `tests/pill.spec.ts`, `Liquid Glass: the pill page sends no glass rects` | the `glass` of each `pill_frame` holds the pill's rect |
| AC38 | [test] | `tests/pill.spec.ts`, `the pill page reports only pill_frame` | already true |
| AC45 | [after apply] | – | – |
| AC46 | [after apply] | – | – |
| AC47 | [test] | `tests/pill-states.spec.ts`, `the status element says each state's words` | the page has two `role="status"` elements that hold the whole pill |
| AC48 | [test] | `tests/pill-states.spec.ts`, `the status text does not change with the clock` | two `role="status"` elements, each with the clock in it |
| AC49 | [test] | `tests/pill-states.spec.ts`, `the shell is not a live region and its buttons are named` | the shell is a `role="status"` live region |
| AC50 | [after apply] | – | – |
| AC51 | [test] | `tests/pill-settings.spec.ts`, `the preview draws the same as the pill` | the preview is not the pill's width and fill |
| AC52 | [test] | `tests/pill-settings.spec.ts`, `the Waveform preview shows a still sample trace` | already true |
| AC53 | [screenshot] | – | – |
| AC54 | [test] | `tests/pill.spec.ts`, `sits against the edges of its position, in both styles` | already true |
| AC55 | [test] | `tests/meeting.spec.ts`, `a drag on a meeting pill moves the window as today` | already true |
| AC56 | [test] | `tests/onboarding.spec.ts`, `a listening event marks the key test as heard` | already true |
| AC57 | [test] | `tests/pill-glass-contrast.spec.ts`, `<style>, <setting>: the <state> pill reads over a white desktop` | the fill's alpha follows Glass opacity (0.63 to 0.9, not 0.765), the Listening keys are grey with Liquid Glass off, and the Off Mac chip's words are under 4.5:1 |
| AC58 | [test] | `tests/pill.spec.ts`, `AC91: right ⌥ shows its R on the pill, and a key with no side none (Q51)` | already true |
| AC59 | [reading] | – | – |
| AC60 | [reading] | – | – |
| AC61 | [reading] | – | – |
| AC62 | [test] | `tests/pill.spec.ts`, `the rects follow a new Position and a new style` | already true |
| AC67 | [test] | `tests/pill-states.spec.ts`, `only the detail gives way at 480 points` | no `[data-slot]` to find the detail in |
| AC68 | [test] | `tests/pill-states.spec.ts`, `a pressed thumbs button takes no second press` | already true |
| AC69 | [test] | `tests/pill-states.spec.ts`, `hide, the first stop and close call no command` | the Hidden row has no glyph `data-kind` |
| AC70 | [test] | `tests/pill.spec.ts`, `a quick run of states ends with the thumbs buttons inside the click rects` | the Ask's slots are not there: the thumbs buttons sit outside the pill |
| AC71 | [test] | `tests/meeting.spec.ts`, `a dictation over a recording takes the click rect away and gives it back` | no `data-slot=label` to tell Listening from Recording |
| AC74 | [reading] | – | – |
| AC75 | [test] | `tests/pill-glass-contrast.spec.ts`, `<style>: the pill draws the same with Liquid Glass on or off` | the fill is 0.63 at Glass opacity 0, not 0.765 |
| AC76 | [test] | `tests/look.spec.ts`, `Liquid Glass: a switch in Experimental features, off by default, that saves and marks the page` | the description still names the pill |
| AC77 | [test] | `tests/pill-states.spec.ts`, `a pill that goes shows no button` | already true |
| AC78 | [test] | `tests/pill-states.spec.ts`, `the buttons keep today's tooltips` | the thumbs buttons are outside the pill's `.hud`, so the row holds no button to read a `title` from |
| AC79 | [test] | `tests/pill-states.spec.ts`, `Myna's own error and warning texts show in full` | no `[data-slot=label]` to read the title in |
| AC80 | [reading] | – | – |

## Stubs

- `src/lib/pillState.ts`: the types `Style`, `Place`, `Look`, `Shown` and the constants `STYLES`, `PLACES`, `WAVE`, with their final values; and `style(value: unknown): Style`, `shown(input: Record<string, unknown>): Shown | null`, `slots(state: Shown, style: Style): unknown` and `words(state: Shown | null): string`, each with a body of `throw new Error("not built")`.
