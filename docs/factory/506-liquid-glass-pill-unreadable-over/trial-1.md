## Tier

Low. No row of `risk.md` in *High* or *Medium* matched: the diff changes CSS in one route (`src/routes/pill/+page.svelte`), two tests, a wiki page and the pack. Nothing stored, no command, event or shared `src/lib` module.

- Roster *Low*: architecture, security, evidence.
- ui and ux added: the diff touches `src/routes/` and a `.svelte` file.
- standards added: `CODE_STANDARDS.md` has rules. Matching rules for `src/routes/pill/+page.svelte`: R1, R3, R4, R6, R9.
- Precedent matched by paths: P4 (`**`).

## Testimony: author

From `build.md` Round 1, *Oath*.

1. **Architecture:** only CSS in the pill window's page changed. `look.ts` still sets `--frost` (0 to 1) and `html[data-liquid]` from the `look` setting; the two Liquid Glass rules in `src/routes/pill/+page.svelte` read `--frost` into the alpha of the `.hud` and `.ask` fill. The native `NSGlassEffectView` (`src-tauri/src/look.rs`, `glass()`) sits behind the page as before, unchanged. No command, event or stored value changed.
2. **Why this approach:** the formula comes from Q1 (a) and Q4 (a). Regular glass (Q1 b) measured 2.06:1 over white; dark words (c) need Screen Recording; raising only the default (d) leaves saved values of 50 or below unreadable. `--hud-bg` was not reused because it is a fixed 0.74 and turns solid without `backdrop-filter` (Q10). The key rule lives in the pill page rather than `Pill.svelte` so Settings' previews don't change (Q6).
3. **Assumptions:** that the native glass never makes the backdrop lighter than white. The test models the glass as letting white through unchanged, the worst case; if the real glass brightened it, words could fall under their bar. That WebKit in the app evaluates `calc()` inside `rgba()` alpha the same as Playwright's WebKit, as the old formula already relied on.
4. **Races & failure:** none: it is a stylesheet rule. A change of Glass opacity re-evaluates the custom property at once, as before. Nothing is stored, so an older or newer Myna reads the same `frost` value and simply draws its own fill.
5. **Proof:** `pnpm exec playwright test tests/pill-glass-contrast.spec.ts`: 28 passed (before the fix: 21 failed, 7 passed, every Liquid Glass case red). At frost 0 the main words log 4.54, grey words 3.2, button words 3.43, the key 3.43. `pnpm exec playwright test tests/look.spec.ts`: passes unchanged (AC12). `pnpm gate`: all seven checks pass, 462 UI tests.
6. **Blast radius:** only the pill window with Liquid Glass on: every pill state and the ask bar get darker. The pill without Liquid Glass keeps `--hud-bg` (the control asserts 0.74). The Settings window's own Liquid Glass rules and its pill previews are untouched. `tests/pill.spec.ts` had one assertion of the old clear fill, updated.
7. **Not tested:** the hand check on macOS 26 over a real white window was not done; the native glass's real effect (H5 of the diagnosis) stays unmeasured. Dictation styles other than capsule (orb, wave, card) and sub-states (writing, paused, failed) are not their own cases; they share the same fill rule.


## Testimony: fresh witness

1. **Architecture:** CSS only in `src/routes/pill/+page.svelte`, a new `tests/pill-glass-contrast.spec.ts`, one assertion in `tests/pill.spec.ts`, wiki lines. Before: `applyLook` (`src/lib/look.ts`) sets `html[data-liquid]` and `--frost`; the `.spot .hud` and `.ask` rules used alpha `max(0, frost-.5)*.9` (0 at 50 or below, 0.45 at 100), with only the Clear NSGlassEffectView behind. After: alpha `.63 + frost*.27` (0.63, 0.765, 0.9), and a new `html[data-liquid] .spot kbd { color: var(--hud-fg) }`. No new entry points; Rust unchanged.
2. **Why this approach:** smallest fix, nothing stored changes. Regular glass 2.06:1; dark words need Screen Recording; a higher default leaves saved values unreadable. Don't know whether a text shadow or a theme-dependent tint was weighed.
3. **Assumptions:** native glass modelled as passing white unchanged (worst case), never measured. White stands in for any window; a mid-grey or coloured window could do worse, though white is likely the worst for white text. Dots logged, not held. `--frost` out of 0–1 would put alpha out of range; the slider is 0–100. The floor assumes `--hud-fg` is 245,245,247; a theme or accent change to it would shift the numbers.
4. **Races & failure:** none, static CSS. Nothing new stored; an older build shows the clear pill. Test timing risk: `open()` waits for exactly 13 `plugin:event|listen` calls, which breaks when a listener is added or removed.
5. **Proof:** `pnpm exec playwright test tests/pill-glass-contrast.spec.ts` (28 pass), `tests/pill.spec.ts`, `tests/look.spec.ts`, `pnpm check`, `pnpm gate`. AC10 needs a manual run on macOS 26 over a white page. Ran none.
6. **Blast radius:** the pill route's Liquid Glass mode only: every `.hud` state and `.ask`. The `kbd` rule is scoped to `.spot` under `data-liquid`; Settings previews and the non-glass pill untouched. Intended side effect: a darker pill at every slider position.
7. **Not tested:** the real native glass; non-white, busy and dark backgrounds (the pill may look heavy over dark); orb, wave, card styles and writing, paused, failed sub-states as own cases; dots; AC10 on a real Mac; accent colours.

## Leads

1. Architecture: agree.
2. Why this approach: agree. Lead L1: whether a text shadow was weighed (fresh witness doesn't know); the pack's questions record the options the owner chose from.
3. Assumptions: lead L2: a backdrop other than white (coloured, mid-grey) being worse than white. Lead L3: `--hud-fg` changed by theme or accent shifts the floor. Lead L4: `--frost` out of range.
4. Races & failure: lead L5: the test's fixed count of 13 `listen` calls is brittle.
5. Proof: agree.
6. Blast radius: agree.
7. Not tested (both witnesses): L6: the real native glass over a white window (AC10, manual). L7: orb, wave, card and sub-states not their own cases. L8: dots not held to a bar. L9: the pill looks heavy over dark windows now (ux).
