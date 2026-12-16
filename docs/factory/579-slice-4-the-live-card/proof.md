5 probe-needed items: 2 probed, 3 carried; 5 hold, 0 wrong, 0 unproven. Nothing needs the owner. A15 and A18, rewritten after Run 1 (Q28, Q29), now hold.

## Run 2

### A1: The cut to the last two rows can be drawn in WKWebView with CSS only

**Result:** holds (carried from Run 1, unchanged)

### A2: Three lines of two rows each in Waveform make a pill 170 points high

**Result:** holds (carried from Run 1, unchanged)

### A15: The existing pill tests keep passing when `.hud` stays the outer box and the row moves into an element inside it with the class `strip`

**Result:** holds

- Probe: step 2 of `design.md` applied to `src/lib/Pill.svelte`, then reverted. The five slots, the trace and the end space moved into `<div class="strip">` inside `.hud`. `.hud` became `flex-direction: column; align-items: center; overflow: hidden` and kept its fill, edge, `max-width: 480px`, font and corner radius (20 px Capsule, 14 px Waveform). `.strip` took `display: flex; align-items: center; align-self: stretch; white-space: nowrap`, the height (40 px, Waveform 44 px) and the paddings (`0 6px 0 12px`, Waveform `0 7px 0 14px`).
- Command: `pnpm exec playwright test tests/pill.spec.ts tests/pill-states.spec.ts tests/pill-window.spec.ts tests/pill-settings.spec.ts tests/pill-buttons.spec.ts tests/pill-glass-contrast.spec.ts tests/meeting.spec.ts tests/calls.spec.ts --reporter=line`
- Output: `198 passed (4.2m)`, exit 0. Per file: `pill.spec.ts` 31, `pill-states.spec.ts` 21, `pill-window.spec.ts` 6, `pill-settings.spec.ts` 7 (with `:57 › the preview draws the same as the pill`, the test that failed in Run 1), `pill-buttons.spec.ts` 4, `pill-glass-contrast.spec.ts` 66, `meeting.spec.ts` 46, `calls.spec.ts` 17. `meeting.spec.ts` and `calls.spec.ts` also read `.spot.on .hud`, and they pass too.

### A17: A change of the emulated Reduce Motion reaches a page that is already open in Playwright's WebKit

**Result:** holds (carried from Run 1, unchanged)

### A18: In Capsule the row of a menu dictation with the fixture's longest Shortcut is wider than 400 points and no wider than 480

**Result:** holds

- Probe: a scratch spec under `tests/`. It calls `openPill(page, { style })`, plays "Listening, menu" and then "Listening, hold" of `rows({ worst: true })`, and then emits AC3's exact payload `dictation { state: "listening", hold: false, key: "LCtrl+RAlt+LShift+Space", limit: 300, id: 7 }`. After each one it waits with `settle` and prints the width of `box(page)`. It ran in Capsule and Waveform, once with step 2 of `design.md` applied (`.strip`) and twice on the code as it is.
- Command: `pnpm exec playwright test tests/zz-probe-a18.spec.ts --reporter=line`
- Output, the same in all three runs:
  - `A18 capsule row="Listening, menu" width=411.609375 text="Listening Press ⌃L⌥R⇧LSpace again to paste 0:00"`
  - `A18 capsule row="Listening, hold" width=389.109375`
  - `A18 capsule AC3-payload width=411.609375`
  - `A18 wave … width=246.125` for all three
- The menu row and AC3's payload are 411.6 points wide in Capsule: more than 400 and no more than 480. The held row is 389.1 points, as the assumption says. Adding `id: 7` to the payload doesn't change the width.

## Run 1

### A1: The cut to the last two rows can be drawn in WKWebView with CSS only

**Result:** holds

- Probe: a Node script using Playwright's WebKit (`webkit-2370`) with Reduce Motion on. It draws the design's `.card` rules (400 px wide, `padding: 12px 16px 0`, so each line's box is 368 px wide, `13px/18px -apple-system`). One `p` has `max-height: 36px`, `overflow: hidden` and is a flex column with `justify-content: flex-end`. Its one `span` has `flex: none` and `overflow-wrap: anywhere`, and holds four rows of words followed by the inline-flex `.dots` (three 4 px dots, `vertical-align: middle`). A second `p` holds one word of 200 letters followed by the dots.
- Command: `node .scratch/probes/A1/probe.mjs`, run twice with the same output.
- Output, four rows of words: `box {top:12,bottom:48,h:36}`, `textRows:4`, `first {top:-22.7,bottom:-7.3}` (above the box, so it is cut), `last {top:31.3,bottom:46.7,right:333.1}` (inside the box), `dots {top:38.5,bottom:42.5,left:338.1,right:356.1}` (inside the box, on the last row, after the last word).
- Output, the 200-letter word: `longBox {top:60,bottom:96,h:36}`, `longRows:4`, `longFirst {top:25.3,bottom:40.6}` (above the box, so it is cut), `longLast {top:79.3,bottom:94.6,right:328.6}` (inside), `longDots {top:86.5,bottom:90.5,left:333.6,right:351.6}` (inside, after the last letter).

### A2: Three lines of two rows each in Waveform make a pill 170 points high

**Result:** holds

- Probe: the same script as A1. A `.card` holds three such `p` elements, `gap: 3px`, with 12 px of top padding. It is drawn once with the dots on every line and once with no dots.
- Command: `node .scratch/probes/A1/probe.mjs`
- Output: `WITH DOTS … "column":126,"lineH":[36,36,36]` and `NO DOTS … "column":126,"lineH":[36,36,36]`. The dots add no height: a line with four rows of text is 36 px, and the block is 126 px, so the pill is 44 + 126 = 170 px. This probe measured the block alone, not a built pill: AC3's test measures the drawn pill.

### A15: The pill tests keep passing when `.hud` stays the outer box and the row moves into an element inside it

**Result:** wrong

- Probe: step 2 of `design.md` applied to `src/lib/Pill.svelte` as written, then reverted. The five slots, the trace and the end space moved into `<div class="row">`. `.hud` became `flex-direction: column; align-items: center; overflow: hidden` and kept its fill, edge, `max-width: 480px`, font and corner radius. The row rules, the 40 px or 44 px heights and the paddings moved to `.row`, `.capsule .row` and `.wave .row`.
- Command: `pnpm exec playwright test tests/pill-states.spec.ts tests/pill-window.spec.ts tests/pill-settings.spec.ts tests/pill.spec.ts --reporter=line`
- Output: `1 failed — tests/pill-settings.spec.ts:57:1 › the preview draws the same as the pill — Error: capsule width — Expected: <= 1, Received: 60`, `64 passed (4.0m)`.
- Cause: a scratch spec measured both pills. The preview in Settings was 385.2 px wide in Capsule and 318.1 px in Waveform. The pill was 325 px and 246 px, the same as on `main`. Each slot had the same width in both, so the preview's row had 60 px (72 px in Waveform) of empty space. `design/tokens.css:301` has the global rule `.prefs .row { display: grid; gap: var(--sp-3); padding: var(--sp-3) var(--sp-4); min-height: 60px; … }`. The preview sits inside `.prefs`, so that rule also styles the pill's new `.row`.
- Second run, the same step 2 with the inner element named `strip` instead of `row`: the preview was 325.2 px in Capsule and 246.1 px in Waveform, the same as the pill. The same four specs gave `65 passed (4.0m)`.
- What is true instead: `.hud` can stay the outer box with the row inside it, and every test passes, but only if the inner element has a class that the Settings page's global CSS doesn't style. `row` is styled there. This changes `design.md` *`Pill.svelte`: the markup*, *`Pill.svelte`: the CSS* (the `.row` rules), *Selectors the tests use* (`.hud .row`), and any criterion or test that names `.hud .row`. It also touches AC16, the preview that draws no card, and the preview test of #581's AC51, which must keep passing.

### A17: A change of the emulated Reduce Motion reaches a page that is already open in Playwright's WebKit

**Result:** holds

- Probe: the same script as A1. With the page open and `@media (prefers-reduced-motion: reduce) { .dots i { animation: none; } }` loaded, it calls `page.emulateMedia` three times with no reload and reads `getComputedStyle(.dots i).animationName` after each call.
- Command: `node .scratch/probes/A1/probe.mjs`, run twice with the same output.
- Output: `A17 start(reduce): none`, `A17 after no-preference: dot`, `A17 after reduce: none`, `A17 after no-preference again: dot`.

### A18: In Capsule the Listening row with the fixture's longest Shortcut is wider than 400 points

**Result:** wrong

- Probe: a scratch spec under `tests/`. It calls `openPill(page, { style })`, plays a row of `rows({ worst: true })`, waits with `settle`, and prints the size of `box(page)`. It ran for Capsule and Waveform, for each of the three Listening rows.
- Command: `pnpm exec playwright test tests/zz-probe-a18.spec.ts --reporter=line`, with `ROW` set to each row's name.
- Output:
  - `Listening, hold`: `A18 capsule width=389.109375`, `A18 wave width=246.125`
  - `Listening, menu`: `A18 capsule width=411.609375`, `A18 wave width=246.125`
  - `Listening, last 30 s`: `A18 capsule width=206.453125`, `A18 wave width=244.546875`
- What is true instead: the row the assumption names, "Listening, hold" ("Release … to paste"), is 389 points wide in Capsule, under 400, so it doesn't reach a row wider than the card. "Listening, menu" ("Press … again to paste") with the same Shortcut is 412 points wide in Capsule, so it does. This touches AC3's Capsule case: the row is not named there, and its test must play "Listening, menu" (or `hold: false`) to reach a pill wider than 400 points. The test writer needs this before writing AC3's test.
